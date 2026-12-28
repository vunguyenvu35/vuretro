//! Steam's window in the Mac's list of windows (STEAM-STARTING-1, tech design section 2). A window
//! is Steam's when it is a normal one of a large enough size and belongs to `steamwebhelper.exe`
//! of the Steam prefix (ADR-011). The list gives owner, layer, size and visibility; titles and
//! pictures are never asked for. The rule is here, without the machine; the list itself comes from
//! `window_macos`.

use super::probe::{self, Look};
use super::{ChildSeen, Drives, Kind, ProcInfo, SteamAdapter};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// One window of the list. No title, and no owner's name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MacWindow {
    pub pid: u32,
    /// 0 for a normal window; menus, floating windows and menu-bar items have others.
    pub layer: i32,
    pub width: f64,
    pub height: f64,
    /// 0 is fully transparent.
    pub alpha: f64,
    /// Not minimised, not hidden, and on the Space that is shown.
    pub on_screen: bool,
}

/// Which of Steam's programs owns a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowOwner {
    /// `steam.exe`.
    Steam,
    /// `steamwebhelper.exe`, Steam's UI.
    Helper,
}

/// What the person asked for: how large Steam's window is at least.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowFor {
    Open,
    /// Steam may show only its small question.
    Uninstall,
}

impl WindowFor {
    /// The smallest width and height, in points.
    fn least(self) -> (f64, f64) {
        match self {
            WindowFor::Open => (480.0, 300.0),
            WindowFor::Uninstall => (240.0, 120.0),
        }
    }
}

/// Whether Steam's window is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowThere {
    Yes,
    No,
    /// The list could not be read.
    CannotTell,
}

/// What one look saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSeen {
    pub there: WindowThere,
    /// `steamwebhelper.exe` runs.
    pub helper: bool,
    /// Steam's own update window is on screen: one of `steam.exe` while its UI does not run.
    pub update: bool,
    /// Steam's UI runs, and a window of Steam is on screen that does not fit the rule.
    pub odd: bool,
}

/// How long a window that is not on screen has to be there before it counts.
const OFF_SCREEN_STAYS: Duration = Duration::from_secs(1);
/// The size of a hidden window that macOS gives many apps, Wine's among them (seen 2026-12-28): off
/// screen it says nothing about Steam.
const APPS_OWN_HIDDEN: (f64, f64) = (500.0, 500.0);
/// The most window lines one opening writes to `steam.log`.
pub const WINDOW_LINES: usize = 20;

/// A kind of window, as the log tells it: owner, width, height, layer, on screen.
type Shape = (WindowOwner, i64, i64, i32, bool);

/// The looks of one opening.
#[derive(Debug, Default)]
pub struct WindowWatch {
    /// Since when each process has had a fitting window off screen while being a Dock app.
    off_screen: HashMap<u32, Duration>,
    told: HashSet<Shape>,
}

/// A window that can be seen: not fully transparent, of the layer of normal windows.
fn normal(w: &MacWindow) -> bool {
    w.layer == 0 && w.alpha > 0.0
}

impl WindowWatch {
    /// One look, `now` after the press. `windows`: the Mac's list (`None`: it could not be read);
    /// `owners`: Steam's processes of our prefix; `in_dock`: whether a process is a Dock app.
    /// `off_screen_counts`: a window that is minimised or on another Space counts too (not for a
    /// Steam that already ran on the stock engine, which stays a Dock app for good).
    pub fn look(
        &mut self,
        now: Duration,
        windows: Option<&[MacWindow]>,
        owners: &HashMap<u32, WindowOwner>,
        wanted: WindowFor,
        off_screen_counts: bool,
        in_dock: &dyn Fn(u32) -> bool,
    ) -> WindowSeen {
        let helper = owners.values().any(|o| *o == WindowOwner::Helper);
        let mut seen = WindowSeen {
            there: WindowThere::CannotTell,
            helper,
            update: false,
            odd: false,
        };
        let Some(windows) = windows else {
            self.off_screen.clear();
            return seen;
        };
        seen.there = WindowThere::No;
        let (width, height) = wanted.least();
        let mut hidden = HashSet::new();
        for w in windows.iter().filter(|w| normal(w)) {
            let Some(owner) = owners.get(&w.pid) else {
                continue;
            };
            let fits = *owner == WindowOwner::Helper && w.width >= width && w.height >= height;
            match (fits, w.on_screen) {
                (true, true) => seen.there = WindowThere::Yes,
                (true, false) if (w.width, w.height) != APPS_OWN_HIDDEN => {
                    hidden.insert(w.pid);
                }
                (false, true) if helper => seen.odd = true,
                (false, true) => seen.update = true,
                (_, false) => {}
            }
        }
        hidden.retain(|pid| off_screen_counts && in_dock(*pid));
        self.off_screen.retain(|pid, _| hidden.contains(pid));
        for pid in hidden {
            let since = *self.off_screen.entry(pid).or_insert(now);
            if now.saturating_sub(since) >= OFF_SCREEN_STAYS {
                seen.there = WindowThere::Yes;
            }
        }
        seen
    }

    /// The lines for `steam.log`: each new kind of window of Steam, at most `WINDOW_LINES`.
    pub fn new_lines(
        &mut self,
        now: Duration,
        windows: &[MacWindow],
        owners: &HashMap<u32, WindowOwner>,
    ) -> Vec<String> {
        let mut lines = Vec::new();
        for w in windows.iter().filter(|w| w.alpha > 0.0) {
            let Some(owner) = owners.get(&w.pid) else {
                continue;
            };
            let (width, height) = (w.width.round() as i64, w.height.round() as i64);
            let shape = (*owner, width, height, w.layer, w.on_screen);
            if self.told.len() >= WINDOW_LINES || !self.told.insert(shape) {
                continue;
            }
            lines.push(format!(
                "window of {}: {width} x {height}, layer {}, {}, {:.1} s after the press",
                match owner {
                    WindowOwner::Steam => "steam",
                    WindowOwner::Helper => "helper",
                },
                w.layer,
                if w.on_screen {
                    "on screen"
                } else {
                    "not on screen"
                },
                now.as_secs_f64(),
            ));
        }
        lines
    }
}

impl SteamAdapter {
    /// Steam's processes of our prefix among `procs`, the one the app started included.
    fn window_owners(&self, procs: &[ProcInfo]) -> HashMap<u32, WindowOwner> {
        let prefix = self.prefix();
        let drives = Drives::c_only(&prefix);
        let look = Look {
            drives: &drives,
            game: None,
            others: false,
        };
        let mut owners: HashMap<u32, WindowOwner> =
            probe::tied(self.sys.as_ref(), &self.tie, &prefix, procs, true, &look)
                .into_iter()
                .filter_map(|p| match super::classify(p, &drives, None) {
                    Kind::Steam => Some((p.pid, WindowOwner::Steam)),
                    Kind::Helper => Some((p.pid, WindowOwner::Helper)),
                    _ => None,
                })
                .collect();
        if let ChildSeen::Running(pid) = self.child_seen(procs) {
            owners.entry(pid).or_insert(WindowOwner::Steam);
        }
        owners
    }

    /// One look for Steam's window, `since` the press, with `procs`, a look at this user's
    /// processes. New kinds of Steam's windows go to `steam.log`.
    pub fn window_look(
        &self,
        watch: &mut WindowWatch,
        procs: &[ProcInfo],
        since: Duration,
        wanted: WindowFor,
        off_screen_counts: bool,
    ) -> WindowSeen {
        let owners = self.window_owners(procs);
        let windows = self.sys.windows();
        for line in watch.new_lines(since, windows.as_deref().unwrap_or_default(), &owners) {
            self.note(&line);
        }
        let in_dock = |pid| self.sys.in_dock(pid);
        watch.look(
            since,
            windows.as_deref(),
            &owners,
            wanted,
            off_screen_counts,
            &in_dock,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEAM: u32 = 10;
    const HELPER: u32 = 20;
    /// A process that is not Steam's of our prefix.
    const STRANGER: u32 = 30;

    fn window(pid: u32, width: f64, height: f64) -> MacWindow {
        MacWindow {
            pid,
            layer: 0,
            width,
            height,
            alpha: 1.0,
            on_screen: true,
        }
    }

    fn off_screen(w: MacWindow) -> MacWindow {
        MacWindow {
            on_screen: false,
            ..w
        }
    }

    fn both() -> HashMap<u32, WindowOwner> {
        HashMap::from([(STEAM, WindowOwner::Steam), (HELPER, WindowOwner::Helper)])
    }

    fn only_steam() -> HashMap<u32, WindowOwner> {
        HashMap::from([(STEAM, WindowOwner::Steam)])
    }

    fn secs(s: f64) -> Duration {
        Duration::from_secs_f64(s)
    }

    /// One first look of an Open Steam, where every process is a Dock app.
    fn first(windows: &[MacWindow], owners: &HashMap<u32, WindowOwner>) -> WindowSeen {
        let mut watch = WindowWatch::default();
        let wanted = WindowFor::Open;
        watch.look(secs(5.0), Some(windows), owners, wanted, true, &|_| true)
    }

    fn seen(there: WindowThere, helper: bool, update: bool, odd: bool) -> WindowSeen {
        WindowSeen {
            there,
            helper,
            update,
            odd,
        }
    }

    use WindowThere::{CannotTell, No, Yes};

    #[test]
    fn the_sign_in_and_the_main_window_count() {
        for (w, h) in [(700.0, 440.0), (1280.0, 800.0), (480.0, 300.0)] {
            let got = first(&[window(HELPER, w, h)], &both());
            assert_eq!(got, seen(Yes, true, false, false), "{w} x {h}");
        }
    }

    #[test]
    fn a_window_of_steam_before_its_ui_runs_is_the_update_window() {
        for (w, h) in [(400.0, 150.0), (700.0, 440.0)] {
            let got = first(&[window(STEAM, w, h)], &only_steam());
            assert_eq!(got, seen(No, false, true, false), "{w} x {h}");
        }
        let hidden = off_screen(window(STEAM, 400.0, 150.0));
        assert_eq!(
            first(&[hidden], &only_steam()),
            seen(No, false, false, false)
        );
    }

    #[test]
    fn a_window_that_does_not_fit_is_noted_as_odd_only_on_screen_and_with_the_ui() {
        let odd = [
            window(HELPER, 479.0, 600.0),
            window(HELPER, 600.0, 299.0),
            window(STEAM, 700.0, 440.0),
        ];
        for w in odd {
            assert_eq!(first(&[w], &both()), seen(No, true, false, true), "{w:?}");
            let hidden = first(&[off_screen(w)], &both());
            assert_eq!(hidden, seen(No, true, false, false), "{w:?}");
        }
    }

    #[test]
    fn a_toast_a_menu_bar_item_and_a_transparent_window_are_no_window_of_steam() {
        let big = window(HELPER, 700.0, 440.0);
        let not_normal = [
            MacWindow { layer: 3, ..big },
            MacWindow {
                layer: 25,
                ..window(STEAM, 30.0, 24.0)
            },
            MacWindow { alpha: 0.0, ..big },
        ];
        for w in not_normal {
            assert_eq!(first(&[w], &both()), seen(No, true, false, false), "{w:?}");
        }
        // a small toast on the normal layer: not Steam's window either
        let toast = first(&[window(HELPER, 300.0, 90.0)], &both());
        assert_eq!(toast.there, No);
    }

    #[test]
    fn a_window_of_a_process_that_is_not_steams_is_nothing() {
        let got = first(&[window(STRANGER, 1280.0, 800.0)], &both());
        assert_eq!(got, seen(No, true, false, false));
    }

    #[test]
    fn a_minimised_window_counts_after_two_looks_one_second_apart() {
        let hidden = [off_screen(window(HELPER, 1280.0, 800.0))];
        let mut watch = WindowWatch::default();
        let mut at = |t: f64, dock: bool| {
            let list = Some(&hidden[..]);
            watch
                .look(secs(t), list, &both(), WindowFor::Open, true, &|_| dock)
                .there
        };
        assert_eq!(at(10.0, true), No);
        assert_eq!(at(10.9, true), No);
        assert_eq!(at(11.0, true), Yes);
        // not a Dock app in between: the time starts again
        assert_eq!(at(11.5, false), No);
        assert_eq!(at(12.0, true), No);
        assert_eq!(at(12.9, true), No);
        assert_eq!(at(13.0, true), Yes);
    }

    #[test]
    fn a_minimised_window_never_counts_when_the_dock_proves_nothing() {
        let hidden = [off_screen(window(HELPER, 1280.0, 800.0))];
        for (counts, dock) in [(false, true), (true, false)] {
            let mut watch = WindowWatch::default();
            for t in [1.0, 5.0, 60.0] {
                let list = Some(&hidden[..]);
                let wanted = WindowFor::Open;
                let got = watch.look(secs(t), list, &both(), wanted, counts, &|_| dock);
                assert_eq!(got, seen(No, true, false, false), "{counts} {dock} {t}");
            }
        }
    }

    // W1: every AppKit app may have this window; it says nothing about Steam
    #[test]
    fn a_hidden_window_of_the_size_every_mac_app_has_never_counts() {
        for wanted in [WindowFor::Open, WindowFor::Uninstall] {
            let at = |w: MacWindow| {
                let mut watch = WindowWatch::default();
                let mut look = |t| {
                    let list = [w];
                    let owners = both();
                    watch.look(secs(t), Some(&list), &owners, wanted, true, &|_| true)
                };
                look(1.0);
                look(60.0)
            };
            let apps_own = window(HELPER, 500.0, 500.0);
            let nothing = seen(No, true, false, false);
            assert_eq!(at(off_screen(apps_own)), nothing, "{wanted:?}");
            assert_eq!(at(apps_own).there, Yes, "on screen, {wanted:?}");
            for (w, h) in [(500.0, 501.0), (501.0, 500.0)] {
                let other = off_screen(window(HELPER, w, h));
                assert_eq!(at(other).there, Yes, "{w} x {h}, {wanted:?}");
            }
        }
    }

    #[test]
    fn an_uninstall_also_takes_steams_small_question() {
        let mut watch = WindowWatch::default();
        let mut at = |w: f64, h: f64, wanted| {
            let list = [window(HELPER, w, h)];
            watch
                .look(secs(5.0), Some(&list), &both(), wanted, true, &|_| true)
                .there
        };
        assert_eq!(at(240.0, 120.0, WindowFor::Uninstall), Yes);
        assert_eq!(at(240.0, 120.0, WindowFor::Open), No);
        assert_eq!(at(239.0, 120.0, WindowFor::Uninstall), No);
        assert_eq!(at(240.0, 119.0, WindowFor::Uninstall), No);
    }

    #[test]
    fn a_list_that_cannot_be_read_says_so_and_whether_the_ui_runs() {
        for (owners, helper) in [(both(), true), (only_steam(), false)] {
            let mut watch = WindowWatch::default();
            let wanted = WindowFor::Open;
            let got = watch.look(secs(5.0), None, &owners, wanted, true, &|_| true);
            assert_eq!(got, seen(CannotTell, helper, false, false));
        }
    }

    #[test]
    fn the_log_tells_each_new_kind_of_steams_windows_once() {
        let mut watch = WindowWatch::default();
        let main = window(HELPER, 1280.4, 800.0);
        let list = [
            main,
            main,
            off_screen(window(STEAM, 400.0, 150.0)),
            window(STRANGER, 900.0, 600.0),
            MacWindow { alpha: 0.0, ..main },
        ];
        assert_eq!(
            watch.new_lines(secs(12.34), &list, &both()),
            [
                "window of helper: 1280 x 800, layer 0, on screen, 12.3 s after the press",
                "window of steam: 400 x 150, layer 0, not on screen, 12.3 s after the press",
            ]
        );
        assert!(watch.new_lines(secs(13.0), &list, &both()).is_empty());
        let again = [off_screen(main)];
        assert_eq!(watch.new_lines(secs(14.0), &again, &both()).len(), 1);
    }

    #[test]
    fn the_log_gets_at_most_twenty_window_lines() {
        let mut watch = WindowWatch::default();
        let mut lines = 0;
        for i in 0..40 {
            let list = [window(HELPER, 500.0 + f64::from(i), 400.0)];
            lines += watch.new_lines(secs(1.0), &list, &both()).len();
        }
        assert_eq!(lines, 20);
    }
}
