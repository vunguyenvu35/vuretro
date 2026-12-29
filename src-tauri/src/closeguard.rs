//! The close guard (REQ-WIZA-44): closing the window or quitting while an archive is being
//! unpacked asks once, and then Steam is closed (REQ-STEAM-26). The decisions are pure and tested
//! here; `main.rs` carries them out.
//! The strings are the Designer's (screen spec, S14); `strings_equal_the_screen_spec` pins them.

use std::sync::atomic::{AtomicBool, Ordering};

pub const TITLE: &str = "Quit while unpacking?";
pub const MESSAGE: &str = "An archive is still being unpacked. Quit and discard the partial files?";
pub const KEEP_LABEL: &str = "Keep working";
pub const QUIT_LABEL: &str = "Quit";

/// What to do with a request to close or quit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Let it close.
    Allow,
    /// Stop it and ask the person.
    Ask,
    /// Stop it; the question is already on the screen (no second one).
    Hold,
}

/// How far closing Steam for the quit has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamQuit {
    /// Not begun.
    Idle,
    /// It is being closed now.
    Closing,
    /// It was closed: the next request passes.
    Closed,
}

/// What the app does with a request to quit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// Quit now.
    Allow,
    /// Stay, and ask nothing: Steam is being closed, or the question is on the screen.
    Hold,
    /// Stay and ask about the unpack.
    Ask,
    /// Stay, hide the windows, close Steam on a thread, then quit.
    CloseSteam,
}

/// The order at quitting (tech-design 11f, 2): the question can be taken back, closing Steam
/// cannot, so the question comes first and `steam_runs` is looked at only when it lets the quit
/// pass. A `restart` (an update) is never held by the question.
pub fn on_exit(
    steam: SteamQuit,
    restart: bool,
    unpack: impl FnOnce() -> Verdict,
    steam_runs: impl FnOnce() -> bool,
) -> Exit {
    match steam {
        SteamQuit::Closing => return Exit::Hold,
        SteamQuit::Closed => return Exit::Allow,
        SteamQuit::Idle => {}
    }
    if !restart {
        match unpack() {
            Verdict::Ask => return Exit::Ask,
            Verdict::Hold => return Exit::Hold,
            Verdict::Allow => {}
        }
    }
    if steam_runs() {
        Exit::CloseSteam
    } else {
        Exit::Allow
    }
}

#[derive(Default)]
pub struct CloseGuard {
    confirmed: AtomicBool,
    asking: AtomicBool,
}

impl CloseGuard {
    pub fn new() -> CloseGuard {
        CloseGuard::default()
    }

    /// A window close or a quit was requested; `running` says whether an unpack runs now.
    pub fn request(&self, running: bool) -> Verdict {
        if !running || self.confirmed.load(Ordering::SeqCst) {
            return Verdict::Allow;
        }
        if self.asking.swap(true, Ordering::SeqCst) {
            Verdict::Hold
        } else {
            Verdict::Ask
        }
    }

    /// The person chose "Quit": later requests are allowed (the partial files go at the next
    /// start).
    pub fn quit_chosen(&self) {
        self.confirmed.store(true, Ordering::SeqCst);
    }

    /// The person chose "Keep working".
    pub fn keep_chosen(&self) {
        self.asking.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_running_closes_without_a_question() {
        let g = CloseGuard::new();
        assert_eq!(g.request(false), Verdict::Allow);
        assert_eq!(g.request(false), Verdict::Allow);
    }

    #[test]
    fn a_running_unpack_asks_once_and_a_second_request_waits_for_the_answer() {
        let g = CloseGuard::new();
        assert_eq!(g.request(true), Verdict::Ask);
        assert_eq!(g.request(true), Verdict::Hold);
        assert_eq!(g.request(true), Verdict::Hold);
    }

    #[test]
    fn keep_working_does_nothing_and_the_next_close_asks_again() {
        let g = CloseGuard::new();
        assert_eq!(g.request(true), Verdict::Ask);
        g.keep_chosen();
        assert_eq!(g.request(true), Verdict::Ask);
    }

    #[test]
    fn quit_lets_the_close_through() {
        let g = CloseGuard::new();
        assert_eq!(g.request(true), Verdict::Ask);
        g.quit_chosen();
        assert_eq!(g.request(true), Verdict::Allow);
        assert_eq!(g.request(false), Verdict::Allow);
    }

    #[test]
    fn when_the_unpack_ends_while_the_question_is_open_the_next_request_closes() {
        let g = CloseGuard::new();
        assert_eq!(g.request(true), Verdict::Ask);
        g.keep_chosen();
        assert_eq!(g.request(false), Verdict::Allow);
    }

    fn never<T>(what: &'static str) -> impl FnOnce() -> T {
        move || panic!("{what} must not be looked at here")
    }

    #[test]
    fn q1_the_unpack_question_comes_before_steam_is_looked_at() {
        let g = CloseGuard::new();
        let got = on_exit(SteamQuit::Idle, false, || g.request(true), never("Steam"));
        assert_eq!(got, Exit::Ask);
        // a second Cmd+Q while the question is open: no second question, Steam is left alone
        let got = on_exit(SteamQuit::Idle, false, || g.request(true), never("Steam"));
        assert_eq!(got, Exit::Hold);
    }

    #[test]
    fn q2_quit_goes_on_to_steam_and_keep_working_ends_the_quit() {
        let g = CloseGuard::new();
        let ask = || on_exit(SteamQuit::Idle, false, || g.request(true), || true);
        assert_eq!(ask(), Exit::Ask);
        g.keep_chosen();
        assert_eq!(ask(), Exit::Ask, "keep working: the next quit asks again");
        g.quit_chosen();
        assert_eq!(ask(), Exit::CloseSteam);
        let last = on_exit(SteamQuit::Closed, false, || g.request(true), || true);
        assert_eq!(last, Exit::Allow);
    }

    #[test]
    fn q3_while_steam_is_closing_nothing_is_asked() {
        for restart in [false, true] {
            let got = on_exit(
                SteamQuit::Closing,
                restart,
                never("the unpack"),
                never("Steam"),
            );
            assert_eq!(got, Exit::Hold);
        }
    }

    #[test]
    fn q4_a_restart_is_never_held_by_the_question() {
        let restart =
            |steam_runs| on_exit(SteamQuit::Idle, true, never("the unpack"), || steam_runs);
        assert_eq!(restart(false), Exit::Allow);
        assert_eq!(restart(true), Exit::CloseSteam);
        // the quit after Steam was closed for a restart has an ordinary code: with the windows
        // hidden nobody could answer a question any more
        let after = on_exit(SteamQuit::Closed, false, never("the unpack"), || true);
        assert_eq!(after, Exit::Allow);
    }

    #[test]
    fn q5_without_an_unpack_steam_is_closed_first_only_once_and_only_when_it_runs() {
        let quit = |steam, runs| on_exit(steam, false, || Verdict::Allow, || runs);
        assert_eq!(quit(SteamQuit::Idle, false), Exit::Allow);
        assert_eq!(quit(SteamQuit::Idle, true), Exit::CloseSteam);
        assert_eq!(
            quit(SteamQuit::Closed, true),
            Exit::Allow,
            "the second request passes"
        );
        assert_eq!(quit(SteamQuit::Closed, false), Exit::Allow);
    }

    #[test]
    fn strings_equal_the_screen_spec() {
        let spec = include_str!("../../docs/03-design/WIZ-ARCHIVE/screen-spec.md");
        let line = spec
            .lines()
            .find(|l| l.contains("S14 close during unpack"))
            .expect("the spec has the S14 line");
        for (what, text) in [
            ("title", TITLE),
            ("message", MESSAGE),
            ("cancel label", KEEP_LABEL),
            ("confirm label", QUIT_LABEL),
        ] {
            assert!(
                line.contains(&format!("{what} \"{text}\"")),
                "{what}: {text:?} is not in {line}"
            );
        }
    }
}
