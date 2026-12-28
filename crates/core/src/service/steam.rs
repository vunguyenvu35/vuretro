//! Use cases of Steam (STEAM-1 slice 1): status, setup, Open Steam, space, Remove Steam and the
//! shutdown on quit. One Steam action at a time holds the claim `steam`.

use super::{App, Busy};
use crate::ports::SteamHost;
use crate::steam::{IssueKind, SetupStep, SteamIssue, SteamState, SteamStatus};
use crate::steam_opening::{
    Due, OpenAction, OpeningTick, Press, Started, SteamPageStatus, SteamSign, SteamSigns,
    WindowLook,
};
use crate::steam_play::WatchStep;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, MutexGuard};

/// The claim every Steam action that changes the setup holds.
const CLAIM: &str = "steam";

/// A look at the machine, `None` when it panicked: a bug in a look must not keep an opening from
/// its limits.
fn looked<T>(look: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(look)).ok()
}

impl App {
    /// Let the app set up and run Steam (macOS builds).
    pub fn with_steam(mut self, steam: Box<dyn SteamHost>) -> Self {
        self.steam = Some(steam);
        self
    }

    /// The state the supervisor last saw (`steam_news_of`), if it looked yet.
    pub fn steam_last_state(&self) -> Option<SteamState> {
        self.steam_last.lock().unwrap().as_ref().map(|s| s.state)
    }

    /// Whether this build has a Steam (no probe, nothing read).
    pub fn has_steam(&self) -> bool {
        self.steam.is_some()
    }

    fn steam_host(&self) -> Result<&dyn SteamHost, SteamIssue> {
        self.steam
            .as_deref()
            .ok_or_else(|| SteamIssue::new(IssueKind::NotMac))
    }

    pub(super) fn steam_claimed(&self) -> bool {
        self.installing.lock().unwrap().contains(CLAIM)
    }

    /// The state of Steam now (one look at its processes).
    pub fn steam_status(&self) -> SteamPageStatus {
        self.numbered_status(|| self.steam_look())
    }

    /// The status for the page: `look` and the signs of the same moment, with the next number.
    fn numbered_status(&self, look: impl FnOnce() -> SteamStatus) -> SteamPageStatus {
        let mut seq = self.steam_seq.lock().unwrap_or_else(|e| e.into_inner());
        let steam = look();
        *seq += 1;
        let signs = self.steam_signs();
        SteamPageStatus {
            steam,
            seq: *seq,
            opening: signs.opening(),
            open_end: signs.end().cloned(),
            engine_notice: signs.notice(),
        }
    }

    pub(super) fn steam_signs(&self) -> MutexGuard<'_, SteamSigns> {
        self.steam_signs.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn steam_look(&self) -> SteamStatus {
        let Ok(host) = self.steam_host() else {
            return SteamStatus::unavailable();
        };
        let mut status = host.status();
        // TD 7.1: the Steam games the library lists (slice 2), each app once
        status.games = self.steam_games().len() as u32;
        // a sign-in seen on this Steam keeps it `ready` until its process is gone (seam 8 a)
        match status.state {
            SteamState::SignedOut if self.steam_signed_in_seen() => {
                status.state = SteamState::Ready;
            }
            SteamState::Starting
            | SteamState::SignedOut
            | SteamState::Ready
            | SteamState::Stopping => {}
            _ => self.forget_signed_in(),
        }
        if self.steam_claimed() && self.steam_cancel.lock().unwrap().is_some() {
            status.state = SteamState::SettingUp;
        }
        status
    }

    /// Set Steam up, or finish a setup that stopped (long: run it on a thread). A second call
    /// while one runs is `busy`.
    pub fn setup_steam(
        &self,
        progress: &(dyn Fn(SetupStep, Option<u8>) + Sync),
    ) -> Result<SteamPageStatus, SteamIssue> {
        let host = self.steam_host()?;
        let Some(_busy) = Busy::claim(&self.installing, CLAIM) else {
            return Err(SteamIssue::new(IssueKind::Busy));
        };
        let cancel = Arc::new(AtomicBool::new(false));
        *self.steam_cancel.lock().unwrap() = Some(cancel.clone());
        let done = host.setup(&cancel, progress);
        *self.steam_cancel.lock().unwrap() = None;
        // Steam's sign-in window is up: watch for the sign-in (seam 7)
        if done
            .as_ref()
            .is_ok_and(|s| s.state == SteamState::SignedOut)
        {
            self.open_sign_in_watch();
        }
        done.map(|steam| self.numbered_status(|| steam))
    }

    /// Stop the setup that runs at the next step boundary (what was done stays).
    pub fn cancel_steam_setup(&self) {
        if let Some(flag) = self.steam_cancel.lock().unwrap().as_ref() {
            flag.store(true, Ordering::SeqCst);
        }
    }

    /// Start Steam with its window, or bring the running one forward.
    pub fn open_steam(&self) -> Result<(), SteamIssue> {
        let host = self.steam_host()?;
        let checks = || {
            if self.steam_claimed() {
                return Err(SteamIssue::new(IssueKind::Busy));
            }
            match host.status().state {
                SteamState::NotSetUp | SteamState::Incomplete | SteamState::Unavailable => {
                    Err(SteamIssue::new(IssueKind::NotSetUp))
                }
                state => Ok((state, ())),
            }
        };
        self.steam_press(host, OpenAction::Open, checks, |()| host.open_started())
    }

    /// A press that opens Steam: the opening begins (or is joined) before anything else, then
    /// `checks` (the state of Steam and what to ask for), then `ask`. A panic counts as a start
    /// that failed.
    pub(super) fn steam_press<T>(
        &self,
        host: &dyn SteamHost,
        action: OpenAction,
        checks: impl FnOnce() -> Result<(SteamState, T), SteamIssue>,
        ask: impl FnOnce(T) -> Result<Started, SteamIssue>,
    ) -> Result<(), SteamIssue> {
        struct Pressed<'a> {
            app: &'a App,
            press: Press,
            log: Option<String>,
            answered: bool,
        }
        impl Pressed<'_> {
            fn failed(&mut self, kind: IssueKind, log: Option<String>) {
                self.answered = true;
                let log = log.or_else(|| self.log.take());
                let change = |s: &mut SteamSigns| s.failed(&self.press, kind, log);
                if std::thread::panicking() {
                    // whoever catches the panic tells it
                    self.app.change_signs(change);
                } else {
                    self.app.change_and_tell(change);
                }
            }
        }
        impl Drop for Pressed<'_> {
            fn drop(&mut self) {
                if !self.answered {
                    self.failed(IssueKind::Other, None);
                }
            }
        }
        let stopped = self.steam_last_state() == Some(SteamState::Stopped);
        let now = self.steam_now();
        let mut begun = None;
        let news = self.change_signs(|s| begun = Some(s.begin(now, action, stopped)));
        let mut pressed = Pressed {
            app: self,
            press: begun.expect("a press was begun"),
            log: None,
            answered: false,
        };
        // from here on a panic ends the opening
        if news {
            self.tell_news();
        }
        pressed.log = host.log_path();
        let asked = checks().and_then(|(state, what)| {
            let stopped = state == SteamState::Stopped;
            self.change_and_tell(|s| s.passed(&mut pressed.press, stopped));
            ask(what)
        });
        match asked {
            Ok(started) => {
                pressed.answered = true;
                let now = self.steam_now();
                self.change_and_tell(|s| s.handed_over(now, &pressed.press, started));
                Ok(())
            }
            Err(e) => {
                pressed.failed(e.kind, e.log.clone());
                Err(e)
            }
        }
    }

    /// The bytes the Steam setup takes, games included (slow).
    pub fn steam_space(&self) -> u64 {
        self.steam_host().map(|h| h.space()).unwrap_or(0)
    }

    /// Close Steam and delete its whole setup; refused while it is being set up, and while a
    /// Steam game is starting or running (seam 9).
    pub fn remove_steam(&self) -> Result<u64, SteamIssue> {
        let host = self.steam_host()?;
        if self.steam_game_in_slot() {
            return Err(SteamIssue::new(IssueKind::Busy));
        }
        let Some(_busy) = Busy::claim(&self.installing, CLAIM) else {
            return Err(SteamIssue::new(IssueKind::Busy));
        };
        self.change_and_tell(|s| s.closing());
        host.remove()
    }

    /// Whether quitting must close Steam first (a process of its prefix runs).
    pub fn steam_needs_shutdown(&self) -> bool {
        // a setup that runs is stopped too, even before its first Wine process
        self.steam_host()
            .is_ok_and(|h| self.steam_claimed() || h.has_processes())
    }

    /// Close Steam when the app quits: a setup that runs is stopped, then Steam's own shutdown,
    /// then the prefix's server (bounded by the adapter).
    pub fn steam_shutdown(&self) {
        self.change_and_tell(|s| s.closing());
        let was_setting_up = self.steam_cancel.lock().unwrap().is_some();
        self.cancel_steam_setup();
        if was_setting_up {
            // the setup lets go of its claim when its step has ended (within its stop bounds)
            let since = std::time::Instant::now();
            while self.steam_claimed() && since.elapsed() < crate::steam::limits::SHUTDOWN_SETUP {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
        if let Ok(host) = self.steam_host() {
            host.shutdown();
        }
    }

    /// The supervisor's two steps in one, for tests: the status when it changed since the last
    /// look, else `None`. The supervisor itself calls `steam_watched_look` and `steam_news_of`.
    pub fn steam_tick(&self) -> Option<SteamPageStatus> {
        self.steam_news_of(self.steam_watched_look()?)
    }

    /// The look of the supervisor; it can take seconds, so no lock is held around it. It also
    /// drives the sign-in watch (one probe per look, seam 8 b): when it sees the sign-in, the
    /// status is `ready` at once.
    pub fn steam_watched_look(&self) -> Option<SteamPageStatus> {
        self.steam.as_ref()?;
        let mut now = self.steam_status();
        let runs = match now.state {
            SteamState::Starting | SteamState::SignedOut | SteamState::Ready => Some(true),
            // closing or being set up: the watch is left as it is
            SteamState::Stopping | SteamState::SettingUp => None,
            _ => Some(false),
        };
        if let Some(runs) = runs {
            if self.steam_sign_in_tick(runs) == WatchStep::Ready
                && now.state == SteamState::SignedOut
            {
                now.steam.state = SteamState::Ready;
            }
        }
        Some(now)
    }

    /// Call `tell` as soon as a press, a Play, a closing of Steam or the page changed the signs, on
    /// the thread that did it: the page hears of a press before Steam is asked. Once only.
    pub fn on_steam_news(&self, tell: impl Fn() + Send + Sync + 'static) {
        let _ = self.steam_news.set(Box::new(tell));
    }

    /// Change the signs, and tell it when the page has news.
    pub(super) fn change_and_tell(&self, change: impl FnOnce(&mut SteamSigns)) {
        if self.change_signs(change) {
            self.tell_news();
        }
    }

    fn tell_news(&self) {
        if let Some(tell) = self.steam_news.get() {
            tell();
        }
    }

    /// The status now, when the page was not told it yet. Whoever sends it to the page holds one
    /// lock over this call and the sending.
    pub fn steam_news(&self) -> Option<SteamPageStatus> {
        self.steam.as_ref()?;
        self.not_told_yet(self.steam_status())
    }

    /// The same with `seen`, a look made before. When a status was made after it, an answer or an
    /// event, the page would drop `seen` for good: it is made again.
    pub fn steam_news_of(&self, seen: SteamPageStatus) -> Option<SteamPageStatus> {
        let newest = *self.steam_seq.lock().unwrap_or_else(|e| e.into_inner());
        if newest != seen.seq {
            return self.steam_news();
        }
        self.not_told_yet(seen)
    }

    fn not_told_yet(&self, now: SteamPageStatus) -> Option<SteamPageStatus> {
        let mut last = self.steam_last.lock().unwrap();
        if last.as_ref().is_some_and(|l| l.says_the_same(&now)) {
            return None;
        }
        *last = Some(now.clone());
        Some(now)
    }

    /// One step of the watch over an opening and over a Steam that runs without the fix: what is
    /// due is looked at, nothing else. One thread at a time calls it.
    pub fn steam_opening_tick(&self) -> OpeningTick {
        let Ok(host) = self.steam_host() else {
            return OpeningTick {
                changed: false,
                next: None,
            };
        };
        let at = self.steam_now();
        let due = self.steam_signs().due(at);
        let changed = match due {
            Due::Nothing => false,
            Due::Window(ask) => {
                let look = looked(|| host.window_look(&ask)).unwrap_or(WindowLook::FAILED);
                let log = looked(|| host.log_path()).flatten();
                self.change_signs(|s| s.looked(ask.id, at, &look, log))
            }
            Due::Run { missing } => {
                // a look that failed says nothing: Steam is taken to run still
                let look = || (!missing && host.steam_alive()) || host.steam_there();
                let steam = looked(look).unwrap_or(true);
                self.change_signs(|s| s.run_looked(at, steam))
            }
        };
        OpeningTick {
            changed,
            next: self.steam_signs().next(self.steam_now()),
        }
    }

    /// Whether `change` changed something the page is told.
    fn change_signs(&self, change: impl FnOnce(&mut SteamSigns)) -> bool {
        let mut signs = self.steam_signs();
        let told = |s: &SteamSigns| (s.opening(), s.end().cloned(), s.notice());
        let before = told(&signs);
        change(&mut signs);
        told(&signs) != before
    }

    /// The page says that a sign was drawn (the notice; its `id` is not read), or closed or
    /// replaced (the failure of opening `id`).
    pub fn steam_sign_shown(&self, sign: SteamSign, id: Option<u64>) {
        self.change_and_tell(|s| s.shown(sign, id));
    }
}
