//! Playing a Steam game (STEAM-1 slice 3; ADR-010 K1 + F1 + I1; tech design 6, 6.5, 7.3): the
//! rules that need no disk, process or network. The wait for Steam and the hand-off of the game
//! (`-applaunch`), the sign-in watch after setup, and the rules that follow the game's own
//! processes (its play time, its end, its quick exit). The Steam adapter
//! (`vuretro-library::adapters::steam`) looks at the processes and runs the commands; these
//! functions only decide. The key `steam:<appid>` is `steam_library`'s; the issues and limits are
//! `steam`'s; Play goes through the one Steam port, `ports::SteamHost` (`launch`, `signed_in`).

use crate::steam::{limits, IssueKind, SteamIssue};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// `pc-preparing` line: Steam is not running and is being started (screen spec L1 -> W1).
pub const LINE_STEAM_STARTING: &str = "Starting Steam";
/// `pc-preparing` line: Steam runs and nobody is signed in (L2 -> W2).
pub const LINE_STEAM_SIGN_IN: &str = "Waiting for Steam sign-in";
/// `pc-preparing` line: Steam was asked to start the game; its process is not up yet (L3 -> W3).
pub const LINE_STEAM_LAUNCHING: &str = "Starting the game through Steam";

/// The time limits of Play (tech design 6.5); tests make them short.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayLimits {
    /// Start to Ready with a saved login (DE Q-23: 90 s warm + 120 s for a self-update).
    pub ready: Duration,
    /// Waiting for the person to sign in, from the moment that wait began.
    pub sign_in: Duration,
    /// After `-applaunch`, until a process of the game is seen.
    pub game_start: Duration,
    /// Steam not seen this long after its start (twice in a row) counts as "did not start".
    pub early_end: Duration,
    /// How often a wait looks at Steam (processes; `reg query` once Steam is up).
    pub poll: Duration,
    /// How often the game's processes are looked at while it plays.
    pub follow_probe: Duration,
    /// The game has ended when none of its processes was seen for this long.
    pub end_debounce: Duration,
    /// Stop: SIGTERM, then SIGKILL after this long.
    pub stop_grace: Duration,
    /// The `-applaunch` hand-off process is ended after this long.
    pub hand_off: Duration,
    /// The sign-in check (`reg query`) is ended after this long.
    pub sign_in_check: Duration,
}

impl Default for PlayLimits {
    fn default() -> Self {
        PlayLimits {
            ready: limits::READY,
            sign_in: limits::SIGN_IN,
            game_start: limits::GAME_START,
            early_end: limits::EARLY_END,
            poll: limits::POLL,
            follow_probe: limits::FOLLOW_PROBE,
            end_debounce: limits::END_DEBOUNCE,
            stop_grace: limits::STOP_GRACE,
            hand_off: limits::HAND_OFF,
            sign_in_check: limits::SIGN_IN_CHECK,
        }
    }
}

/// Time for the waits: the real one sleeps; a test's one only moves its hands.
pub trait Clock: Send + Sync {
    /// Time since an origin of the clock's own.
    fn now(&self) -> Duration;
    fn sleep(&self, d: Duration);
}

/// The real clock.
pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    pub fn new() -> SystemClock {
        SystemClock {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        SystemClock::new()
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }
    fn sleep(&self, d: Duration) {
        std::thread::sleep(d)
    }
}

/// The `steam.exe` this launch started (revision 2026-12-23, ruling 3): the app's own child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamChild {
    /// None was started (Steam already ran, or was started elsewhere).
    None,
    /// It still runs: it is Steam, tied or not yet.
    Running,
    /// It has ended (a hand-off to a Steam already there, a self-update, or a crash).
    Exited,
}

/// What one launch needs from the machine (the adapter's probe and commands).
pub trait LaunchOps {
    /// Steam's own `steam.exe` runs in the Steam prefix.
    fn steam_running(&self) -> bool;
    /// Whether someone is signed in to Steam (`ActiveUser` non-zero); `None` when it cannot be
    /// told (the query failed). The value itself never leaves the adapter.
    fn signed_in(&self) -> Option<bool>;
    /// Start Steam with `-silent` (not waited for).
    fn start_steam(&self) -> Result<(), String>;
    /// Hand `-applaunch <app_id>` to the running Steam (bounded).
    fn applaunch(&self, app_id: u32) -> Result<(), String>;
    /// A process whose program is under the game's install folder runs.
    fn game_running(&self) -> bool;
    /// The `steam.exe` started by `start_steam`, if any, now.
    fn child(&self) -> SteamChild {
        SteamChild::None
    }
    /// Anything of the Steam prefix is seen: a tied process or the prefix's own wineserver.
    fn prefix_seen(&self) -> bool {
        self.steam_running()
    }
}

/// Wait until Steam is Ready (starting it if it is not running), ask it to start the game, and
/// wait until the game's own process is seen (tech design 6.2, 3a-3d). `log` gets the lines
/// L1-L3, each at most once. Every wait looks at `stop` (Stop waiting: `cancelled`). Gives the
/// clock time at which the game was first seen.
pub fn wait_and_launch(
    ops: &dyn LaunchOps,
    clock: &dyn Clock,
    app_id: u32,
    stop: &AtomicBool,
    log: &dyn Fn(&str),
    limits: &PlayLimits,
) -> Result<Duration, SteamIssue> {
    let cancelled = || SteamIssue::new(IssueKind::Cancelled);
    if stop.load(Ordering::SeqCst) {
        return Err(cancelled());
    }
    // a. Steam not running: start it in the tray
    let mut started = clock.now();
    if !ops.steam_running() {
        log(LINE_STEAM_STARTING);
        ops.start_steam()
            .map_err(|_| SteamIssue::new(IssueKind::SteamDidNotStart))?;
        started = clock.now();
    }
    // b. wait for Ready: Steam up and someone signed in
    let mut deadline = started + limits.ready;
    let mut signing_in = false;
    // revision 2026-12-23, ruling 4 (replaces 4.3 for a Steam the app started): while the
    // spawned steam.exe runs, Play waits (READY stays the bound). Otherwise it fails only when
    // nothing of the prefix (a tied process, its wineserver) has been seen for EARLY_END in a
    // row, counted from the child's end when there was one: a self-update re-executes Steam and
    // may leave a gap of several looks
    let mut last_seen: Option<Duration> = None;
    let mut child_ended: Option<Duration> = None;
    loop {
        if stop.load(Ordering::SeqCst) {
            return Err(cancelled());
        }
        let now = clock.now();
        let child = ops.child();
        if ops.steam_running() || child == SteamChild::Running {
            last_seen = Some(now);
            match ops.signed_in() {
                Some(true) => break,
                Some(false) if !signing_in => {
                    signing_in = true;
                    log(LINE_STEAM_SIGN_IN);
                    deadline = now + limits.sign_in;
                }
                _ => {}
            }
        } else {
            if ops.prefix_seen() {
                last_seen = Some(now);
            }
            if child == SteamChild::Exited {
                child_ended.get_or_insert(now);
            }
            let from = last_seen
                .unwrap_or(started)
                .max(child_ended.unwrap_or(started));
            if now.saturating_sub(from) >= limits.early_end {
                return Err(SteamIssue::new(IssueKind::SteamDidNotStart));
            }
        }
        if now >= deadline {
            let kind = if signing_in {
                IssueKind::NotSignedIn
            } else {
                IssueKind::NotReady
            };
            return Err(SteamIssue::new(kind));
        }
        nap(clock, stop, limits.poll);
    }
    // c. hand the game to Steam
    if stop.load(Ordering::SeqCst) {
        return Err(cancelled());
    }
    log(LINE_STEAM_LAUNCHING);
    ops.applaunch(app_id)
        .map_err(|_| SteamIssue::new(IssueKind::Other))?;
    // d. wait for the game's own process
    let asked = clock.now();
    loop {
        if stop.load(Ordering::SeqCst) {
            return Err(cancelled());
        }
        if ops.game_running() {
            return Ok(clock.now());
        }
        if clock.now().saturating_sub(asked) >= limits.game_start {
            return Err(SteamIssue::new(IssueKind::GameDidNotStart));
        }
        nap(clock, stop, limits.poll);
    }
}

/// Sleep `total`, in slices short enough that Stop waiting is seen within a tenth of a second.
fn nap(clock: &dyn Clock, stop: &AtomicBool, total: Duration) {
    const SLICE: Duration = Duration::from_millis(100);
    let mut left = total;
    while !left.is_zero() && !stop.load(Ordering::SeqCst) {
        let step = left.min(SLICE);
        clock.sleep(step);
        left -= step;
    }
}

/// The follow rules (tech design 6.3): the game is alive while one of its processes is seen; it
/// has ended when none was seen for `end_debounce` (a launcher that re-executes the game is not
/// an end), or at once when none is seen after Stop. Probes at most every `follow_probe`.
#[derive(Debug, Clone)]
pub struct Follow {
    first_seen: Duration,
    last_seen: Duration,
    /// The first probe that saw none of the game's processes since one was last seen.
    first_unseen: Option<Duration>,
    last_probe: Duration,
    stopped: bool,
    /// Stop was asked and no look has been taken since: the next poll looks at once.
    stop_look: bool,
    probe: Duration,
    debounce: Duration,
}

impl Follow {
    /// The game was first seen at `first_seen` (clock time).
    pub fn new(first_seen: Duration, limits: &PlayLimits) -> Follow {
        Follow {
            first_seen,
            last_seen: first_seen,
            first_unseen: None,
            last_probe: first_seen,
            stopped: false,
            stop_look: false,
            probe: limits.follow_probe,
            debounce: limits.end_debounce,
        }
    }

    /// Whether it is time to look at the processes again.
    pub fn due(&self, now: Duration) -> bool {
        // after Stop one look at once, then the usual cadence (TA conformance slice 3, S1)
        self.stop_look || now.saturating_sub(self.last_probe) >= self.probe
    }

    /// What a look at `now` saw; `true` when the game has ended.
    pub fn observe(&mut self, now: Duration, seen: bool) -> bool {
        self.last_probe = now;
        self.stop_look = false;
        if seen {
            self.last_seen = now;
            self.first_unseen = None;
            return false;
        }
        self.first_unseen.get_or_insert(now);
        self.stopped || now.saturating_sub(self.last_seen) >= self.debounce
    }

    /// The person asked the game to stop: the next look that sees none of its processes ends it.
    pub fn stopped(&mut self) {
        self.stopped = true;
        self.stop_look = true;
    }

    /// How long the game ran (revision 2026-12-22, D4): the first probe that saw none of its
    /// processes (at the start of the debounce that ended it) - the first probe that saw one. Both
    /// ends are late by less than one probe, so the error is under `follow_probe`; the debounce adds
    /// nothing. While it still runs: up to the last probe that saw it.
    pub fn ran_for(&self) -> Duration {
        self.first_unseen
            .unwrap_or(self.last_seen)
            .saturating_sub(self.first_seen)
    }
}

/// The sign-in watch after setup (tech design 4.4, revision 2026-12-22): opened when the setup
/// resolves `signedOut`; while open, each supervisor tick asks whether someone signed in, so the
/// setup dialog can move to "ready" by itself. Closed on "signed in", when Steam no longer runs,
/// or `sign_in` after it was opened. Never asks while closed (no `reg query` while idle, 4.2).
#[derive(Debug, Clone, Default)]
pub struct SignInWatch {
    opened: Option<Duration>,
}

/// What one tick of the sign-in watch found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchStep {
    /// Not open (or just closed without a sign-in): nothing to tell.
    Closed,
    /// Still open: nobody signed in yet.
    Waiting,
    /// Someone signed in: the state is `ready` now (the watch closed).
    Ready,
}

impl SignInWatch {
    /// Open the watch at clock time `now` (setup resolved `signedOut`).
    pub fn open(&mut self, now: Duration) {
        self.opened = Some(now);
    }

    pub fn is_open(&self) -> bool {
        self.opened.is_some()
    }

    /// One tick at `now`: `steam_running` from the probe; `signed_in` is asked only when the watch
    /// is open, Steam runs and the limit has not passed.
    pub fn step(
        &mut self,
        now: Duration,
        steam_running: bool,
        signed_in: impl FnOnce() -> Option<bool>,
        limits: &PlayLimits,
    ) -> WatchStep {
        let Some(opened) = self.opened else {
            return WatchStep::Closed;
        };
        if !steam_running || now.saturating_sub(opened) >= limits.sign_in {
            self.opened = None;
            return WatchStep::Closed;
        }
        if signed_in() == Some(true) {
            self.opened = None;
            return WatchStep::Ready;
        }
        WatchStep::Waiting
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::sync::Mutex;

    // ---- the key (tech design 10, row "Key"): slice 2's, with Play's cases ----

    #[test]
    fn a_key_round_trips_and_only_a_real_app_id_is_one() {
        use crate::steam_library::{key as steam_key, parse_key as parse_steam_key};
        assert_eq!(steam_key(1234560), "steam:1234560");
        assert_eq!(parse_steam_key("steam:1234560"), Some(1234560));
        assert_eq!(parse_steam_key(&steam_key(7)), Some(7));
        assert_eq!(parse_steam_key(&steam_key(u32::MAX)), Some(u32::MAX));
        for bad in [
            "steam:",
            "steam:0",
            "steam:abc",
            "steam:99999999999",
            "steam: 1",
            "steam:1 ",
            "steam:+1",
            "steam:-1",
            "steam:01",
            "Steam:1",
            "native:1",
            "/roms/pc/steam:1",
            "",
        ] {
            assert_eq!(parse_steam_key(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn issues_serialise_as_the_contract_says() {
        let json = serde_json::to_value(SteamIssue::new(IssueKind::GameDidNotStart)).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"kind": "gameDidNotStart", "log": null, "logShown": null})
        );
        let json = serde_json::to_value(
            SteamIssue::new(IssueKind::SteamDidNotStart).with_log("/d/logs/steam.log"),
        )
        .unwrap();
        assert_eq!(json["kind"], "steamDidNotStart");
        assert_eq!(json["log"], "/d/logs/steam.log");
    }

    #[test]
    fn the_limits_are_the_tech_designs() {
        let l = PlayLimits::default();
        assert_eq!(l.ready, Duration::from_secs(210));
        assert_eq!(l.sign_in, Duration::from_secs(600));
        assert_eq!(l.game_start, Duration::from_secs(180));
        assert_eq!(l.early_end, Duration::from_secs(10));
        assert_eq!(l.follow_probe, Duration::from_secs(2));
        assert_eq!(l.end_debounce, Duration::from_secs(5));
        assert_eq!(l.stop_grace, Duration::from_secs(3));
        assert_eq!(l.poll, Duration::from_secs(2));
        assert_eq!(l.hand_off, Duration::from_secs(30));
        assert_eq!(l.sign_in_check, Duration::from_secs(5));
    }

    #[test]
    fn the_lines_are_the_screen_specs_and_none_reads_as_a_generic_step() {
        assert_eq!(LINE_STEAM_STARTING, "Starting Steam");
        assert_eq!(LINE_STEAM_SIGN_IN, "Waiting for Steam sign-in");
        assert_eq!(LINE_STEAM_LAUNCHING, "Starting the game through Steam");
    }

    // ---- the waits (tech design 10, row "Follow rules": not Ready, signed out then in, stop) ----

    /// A clock whose hands move only when something sleeps.
    #[derive(Default)]
    struct FakeClock(Mutex<Duration>);
    impl Clock for FakeClock {
        fn now(&self) -> Duration {
            *self.0.lock().unwrap()
        }
        fn sleep(&self, d: Duration) {
            *self.0.lock().unwrap() += d;
        }
    }

    /// A scripted Steam: each answer is a function of the clock time (seconds).
    struct Script<'a> {
        clock: &'a FakeClock,
        steam: Box<dyn Fn(f64) -> bool + 'a>,
        signed: Box<dyn Fn(f64) -> Option<bool> + 'a>,
        game: Box<dyn Fn(f64) -> bool + 'a>,
        start_ok: bool,
        launch_ok: bool,
        calls: RefCell<Vec<String>>,
        starts_steam_at: Cell<Option<f64>>,
        stop_at: Option<(f64, &'a AtomicBool)>,
        /// The `steam.exe` this launch spawned, by clock time (revision 2026-12-23, ruling 4).
        child: Box<dyn Fn(f64) -> SteamChild + 'a>,
        /// Anything of the prefix (a tied process or its wineserver) is seen; `None`: as `steam`.
        prefix: Option<Box<dyn Fn(f64) -> bool + 'a>>,
    }
    impl<'a> Script<'a> {
        fn new(clock: &'a FakeClock) -> Script<'a> {
            Script {
                clock,
                steam: Box::new(|_| true),
                signed: Box::new(|_| Some(true)),
                game: Box::new(|_| true),
                start_ok: true,
                launch_ok: true,
                calls: RefCell::new(Vec::new()),
                starts_steam_at: Cell::new(None),
                stop_at: None,
                child: Box::new(|_| SteamChild::None),
                prefix: None,
            }
        }
        fn t(&self) -> f64 {
            let t = self.clock.now().as_secs_f64();
            if let Some((at, flag)) = self.stop_at {
                if t >= at {
                    flag.store(true, Ordering::SeqCst);
                }
            }
            t
        }
    }
    impl LaunchOps for Script<'_> {
        fn steam_running(&self) -> bool {
            let t = self.t();
            (self.steam)(t)
        }
        fn signed_in(&self) -> Option<bool> {
            let t = self.t();
            self.calls.borrow_mut().push("reg".into());
            (self.signed)(t)
        }
        fn start_steam(&self) -> Result<(), String> {
            let t = self.t();
            self.calls.borrow_mut().push("start -silent".into());
            self.starts_steam_at.set(Some(t));
            if self.start_ok {
                Ok(())
            } else {
                Err("spawn failed: dyld".into())
            }
        }
        fn applaunch(&self, app_id: u32) -> Result<(), String> {
            let _ = self.t();
            self.calls.borrow_mut().push(format!("-applaunch {app_id}"));
            if self.launch_ok {
                Ok(())
            } else {
                Err("hand-off failed".into())
            }
        }
        fn game_running(&self) -> bool {
            let t = self.t();
            (self.game)(t)
        }
        fn child(&self) -> SteamChild {
            let t = self.t();
            (self.child)(t)
        }
        fn prefix_seen(&self) -> bool {
            let t = self.t();
            match &self.prefix {
                Some(f) => f(t),
                None => (self.steam)(t),
            }
        }
    }

    fn run(s: &Script, stop: &AtomicBool) -> (Result<Duration, SteamIssue>, Vec<String>) {
        let lines = RefCell::new(Vec::new());
        let log = |l: &str| lines.borrow_mut().push(l.to_string());
        let r = wait_and_launch(s, s.clock, 570, stop, &log, &PlayLimits::default());
        (r, lines.into_inner())
    }

    fn kind(r: &Result<Duration, SteamIssue>) -> Option<IssueKind> {
        r.as_ref().err().map(|e| e.kind)
    }

    #[test]
    fn a_ready_steam_gets_the_game_at_once_with_only_the_launching_line() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.game = Box::new(|t| t >= 6.0);
        let stop = AtomicBool::new(false);
        let (r, lines) = run(&s, &stop);
        let first = r.expect("the game starts");
        assert!(first >= Duration::from_secs(6) && first <= Duration::from_secs(9));
        assert_eq!(lines, vec![LINE_STEAM_LAUNCHING]);
        assert!(s.calls.borrow().contains(&"-applaunch 570".to_string()));
        assert!(!s.calls.borrow().iter().any(|c| c == "start -silent"));
    }

    #[test]
    fn a_stopped_steam_is_started_silent_and_the_game_follows_once_it_is_ready() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|t| t >= 3.0);
        s.signed = Box::new(|t| Some(t >= 40.0));
        s.game = Box::new(|t| t >= 50.0);
        let stop = AtomicBool::new(false);
        let (r, lines) = run(&s, &stop);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(s.starts_steam_at.get(), Some(0.0));
        assert_eq!(lines[0], LINE_STEAM_STARTING);
        assert_eq!(lines.last().unwrap(), LINE_STEAM_LAUNCHING);
        let calls = s.calls.borrow();
        let launch = calls
            .iter()
            .position(|c| c.starts_with("-applaunch"))
            .unwrap();
        assert_eq!(
            calls[launch - 1],
            "reg",
            "the game is asked for only after a signed-in answer"
        );
    }

    #[test]
    fn signed_out_says_so_once_then_proceeds_when_the_person_signs_in() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.signed = Box::new(|t| Some(t >= 300.0)); // past READY: the sign-in wait has its own limit
        let stop = AtomicBool::new(false);
        let (r, lines) = run(&s, &stop);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(lines, vec![LINE_STEAM_SIGN_IN, LINE_STEAM_LAUNCHING]);
    }

    #[test]
    fn nobody_signing_in_ends_with_not_signed_in_after_the_sign_in_limit() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.signed = Box::new(|_| Some(false));
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::NotSignedIn));
        let t = clock.now().as_secs();
        assert!((600..=604).contains(&t), "gave up at {t} s");
        assert!(!s.calls.borrow().iter().any(|c| c.starts_with("-applaunch")));
    }

    #[test]
    fn a_steam_that_never_answers_is_not_ready_after_the_ready_limit() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.signed = Box::new(|_| None);
        let stop = AtomicBool::new(false);
        let (r, lines) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::NotReady));
        let t = clock.now().as_secs();
        assert!((210..=214).contains(&t), "gave up at {t} s");
        assert!(lines.is_empty(), "{lines:?}");
    }

    #[test]
    fn steam_that_does_not_come_up_or_cannot_be_spawned_did_not_start() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|_| false);
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::SteamDidNotStart));
        assert!(clock.now() < Duration::from_secs(20), "{:?}", clock.now());

        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|_| false);
        s.start_ok = false;
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::SteamDidNotStart));
    }

    #[test]
    fn steam_restarting_itself_for_an_update_is_not_a_failed_start() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        // up, gone for one look (the updater re-executes it), up again
        s.steam = Box::new(|t| (2.0..9.0).contains(&t) || t >= 11.0);
        s.signed = Box::new(|t| Some(t >= 30.0));
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert!(r.is_ok(), "{r:?}");
    }

    #[test]
    fn steam_ending_after_it_was_up_is_reported_as_steam_did_not_start() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|t| t < 20.0);
        s.signed = Box::new(|_| Some(false));
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::SteamDidNotStart));
        assert!(clock.now() < Duration::from_secs(30));
    }

    #[test]
    fn a_game_that_never_shows_up_did_not_start_after_the_game_start_limit() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.game = Box::new(|_| false);
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::GameDidNotStart));
        let t = clock.now().as_secs();
        assert!((180..=184).contains(&t), "gave up at {t} s");
    }

    #[test]
    fn a_failed_hand_off_is_other_and_says_nothing_raw() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.launch_ok = false;
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        let e = r.unwrap_err();
        assert_eq!(e.kind, IssueKind::Other);
        let json = serde_json::to_string(&e).unwrap();
        assert!(!json.contains("hand-off failed"), "{json}");
    }

    #[test]
    fn stop_waiting_cancels_every_wait_quickly() {
        // while Steam starts, while signed out, while the game is awaited
        for (steam_up, signed_at, game_at) in [(1e9, 0.0, 0.0), (0.0, 1e9, 0.0), (0.0, 0.0, 1e9)] {
            let clock = FakeClock::default();
            let stop = AtomicBool::new(false);
            let mut s = Script::new(&clock);
            s.steam = Box::new(move |t| t >= steam_up);
            s.signed = Box::new(move |t| Some(t >= signed_at));
            s.game = Box::new(move |t| t >= game_at);
            s.stop_at = Some((5.0, &stop));
            let (r, _) = run(&s, &stop);
            assert_eq!(kind(&r), Some(IssueKind::Cancelled));
            assert!(
                clock.now() < Duration::from_secs(8),
                "the stop was seen late: {:?}",
                clock.now()
            );
        }
        // asked before anything ran: nothing is started
        let clock = FakeClock::default();
        let s = Script::new(&clock);
        let stop = AtomicBool::new(true);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::Cancelled));
        assert!(s.calls.borrow().is_empty());
    }

    // ---- following the game ----

    #[test]
    fn a_game_is_alive_while_seen_and_ends_after_the_debounce() {
        let l = PlayLimits::default();
        let s = Duration::from_secs;
        let mut f = Follow::new(s(10), &l);
        assert!(!f.due(s(11)));
        assert!(f.due(s(12)));
        assert!(!f.observe(s(12), true));
        // a launcher that re-executes the game: unseen for 4 s is not an end
        assert!(!f.observe(s(14), false));
        assert!(!f.observe(s(16), false));
        assert!(!f.observe(s(18), true));
        // 20 min later it ends: 5 s unseen
        assert!(!f.observe(s(1210), true));
        assert!(!f.observe(s(1212), false));
        assert!(!f.observe(s(1214), false));
        assert!(f.observe(s(1216), false));
        // revision 2026-12-22 (D4): first probe that saw none - first probe that saw one
        assert_eq!(f.ran_for(), s(1202));
    }

    #[test]
    fn after_stop_the_first_look_without_the_game_ends_it() {
        let l = PlayLimits::default();
        let s = Duration::from_secs;
        let mut f = Follow::new(s(0), &l);
        assert!(!f.observe(s(30), true));
        f.stopped();
        assert!(f.due(s(30)), "looked at again at once");
        assert!(f.observe(s(31), false));
        assert_eq!(f.ran_for(), s(31));
    }

    #[test]
    fn a_game_that_dies_at_4_s_ran_for_less_than_the_quick_exit_time() {
        let l = PlayLimits::default();
        let s = Duration::from_secs;
        let mut f = Follow::new(s(100), &l);
        assert!(!f.observe(s(102), true));
        assert!(!f.observe(s(104), true));
        assert!(!f.observe(s(106), false));
        assert!(!f.observe(s(108), false));
        assert!(f.observe(s(110), false));
        assert_eq!(f.ran_for(), s(6));
        assert!(f.ran_for() < crate::quickexit::QUICK_EXIT);
    }

    #[test]
    fn ran_for_is_first_unseen_minus_first_seen() {
        // the tech design's example (revision 2026-12-22, D4): seen at 0, 2, ..., 14 s, none at
        // 16 s -> 16 s
        let l = PlayLimits::default();
        let s = Duration::from_secs;
        let mut f = Follow::new(s(0), &l);
        for t in (2..=14).step_by(2) {
            assert!(!f.observe(s(t), true));
        }
        assert!(!f.observe(s(16), false));
        assert!(!f.observe(s(18), false));
        assert!(f.observe(s(22), false));
        assert_eq!(f.ran_for(), s(16));
        // a process that reappears within the debounce clears the first unseen probe
        let mut f = Follow::new(s(0), &l);
        assert!(!f.observe(s(2), true));
        assert!(!f.observe(s(4), false));
        assert!(!f.observe(s(6), true));
        assert!(!f.observe(s(8), false));
        assert!(!f.observe(s(10), false));
        assert!(f.observe(s(13), false));
        assert_eq!(f.ran_for(), s(8));
    }

    // ---- the sign-in watch after setup (revision 2026-12-22, 4.4) ----

    #[test]
    fn the_sign_in_watch_asks_only_while_open_and_closes_on_ready_on_steam_gone_or_late() {
        let l = PlayLimits::default();
        let s = Duration::from_secs;
        let asked = Cell::new(0);
        let ask = |answer: Option<bool>| {
            asked.set(asked.get() + 1);
            answer
        };
        // closed: nothing is asked
        let mut w = SignInWatch::default();
        assert_eq!(
            w.step(s(5), true, || ask(Some(true)), &l),
            WatchStep::Closed
        );
        assert_eq!(asked.get(), 0);
        // opened when setup resolved signedOut; asks each tick while Steam runs
        w.open(s(100));
        assert!(w.is_open());
        assert_eq!(
            w.step(s(110), true, || ask(Some(false)), &l),
            WatchStep::Waiting
        );
        assert_eq!(w.step(s(120), true, || ask(None), &l), WatchStep::Waiting);
        assert_eq!(
            w.step(s(130), true, || ask(Some(true)), &l),
            WatchStep::Ready
        );
        assert!(!w.is_open(), "closed on ready");
        assert_eq!(asked.get(), 3);
        assert_eq!(
            w.step(s(140), true, || ask(Some(true)), &l),
            WatchStep::Closed
        );
        assert_eq!(asked.get(), 3);
        // Steam not running: closed without asking
        w.open(s(200));
        assert_eq!(
            w.step(s(210), false, || ask(Some(true)), &l),
            WatchStep::Closed
        );
        assert_eq!(asked.get(), 3);
        // 600 s after setup ended: closed without asking
        w.open(s(1000));
        assert_eq!(
            w.step(s(1599), true, || ask(Some(false)), &l),
            WatchStep::Waiting
        );
        assert_eq!(
            w.step(s(1600), true, || ask(Some(true)), &l),
            WatchStep::Closed
        );
        assert_eq!(asked.get(), 4);
    }

    #[test]
    fn steam_gone_longer_than_one_look_during_a_self_update_is_not_a_failed_start() {
        // TA conformance slice 3, S2 (tech design 4.3): after Steam was seen, Play gives up only
        // when it has been unseen for EARLY_END in a row, not after two looks
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|t| (2.0..9.0).contains(&t) || t >= 17.0);
        s.signed = Box::new(|t| Some(t >= 30.0));
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert!(r.is_ok(), "{r:?}");
    }

    #[test]
    fn a_steam_never_seen_did_not_start_ten_seconds_after_it_was_started() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|_| false);
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::SteamDidNotStart));
        let t = clock.now().as_secs_f64();
        assert!((10.0..12.1).contains(&t), "gave up at {t} s");
    }

    // ---- revision 2026-12-23, ruling 4: EARLY_END for a Steam the app started ----

    #[test]
    fn a_spawned_steam_alive_but_not_yet_tied_is_waited_for_until_the_ready_limit() {
        // the first real Play: steam.exe ran (the app's own child) but was never tied
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|_| false);
        s.signed = Box::new(|_| None);
        s.child = Box::new(|t| {
            if t > 0.0 {
                SteamChild::Running
            } else {
                SteamChild::None
            }
        });
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::NotReady));
        let t = clock.now().as_secs();
        assert!((210..=214).contains(&t), "gave up at {t} s");
    }

    #[test]
    fn a_spawned_steam_tied_after_a_minute_proceeds_once_signed_in() {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|t| t >= 60.0);
        s.signed = Box::new(|t| if t >= 70.0 { Some(true) } else { None });
        s.game = Box::new(|t| t >= 90.0);
        s.child = Box::new(|t| {
            if t > 0.0 {
                SteamChild::Running
            } else {
                SteamChild::None
            }
        });
        let stop = AtomicBool::new(false);
        let (r, lines) = run(&s, &stop);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(lines.first().map(String::as_str), Some(LINE_STEAM_STARTING));
    }

    #[test]
    fn a_spawned_steam_that_exits_with_nothing_of_the_prefix_left_did_not_start_ten_seconds_later()
    {
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|_| false);
        s.signed = Box::new(|_| None);
        s.child = Box::new(|t| match t {
            t if t <= 0.0 => SteamChild::None,
            t if t < 3.0 => SteamChild::Running,
            _ => SteamChild::Exited,
        });
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::SteamDidNotStart));
        let t = clock.now().as_secs_f64();
        assert!((13.0..16.1).contains(&t), "gave up at {t} s");
    }

    #[test]
    fn a_spawned_steam_that_exits_while_its_prefix_server_lives_is_waited_for() {
        // a self-update re-executes Steam: the child ends, the prefix's wineserver stays
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|_| false);
        s.signed = Box::new(|_| None);
        s.prefix = Some(Box::new(|_| true));
        s.child = Box::new(|t| match t {
            t if t <= 0.0 => SteamChild::None,
            t if t < 3.0 => SteamChild::Running,
            _ => SteamChild::Exited,
        });
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::NotReady));
        assert!(clock.now() >= Duration::from_secs(210));
    }

    #[test]
    fn without_a_child_nothing_of_the_prefix_for_ten_seconds_did_not_start() {
        // Steam started elsewhere (no child): the prefix's server alone keeps the wait going
        let clock = FakeClock::default();
        let mut s = Script::new(&clock);
        s.steam = Box::new(|t| t < 2.0);
        s.signed = Box::new(|_| None);
        s.prefix = Some(Box::new(|t| t < 30.0));
        let stop = AtomicBool::new(false);
        let (r, _) = run(&s, &stop);
        assert_eq!(kind(&r), Some(IssueKind::SteamDidNotStart));
        let t = clock.now().as_secs_f64();
        // the last look that saw it was at 28 s (one every 2 s)
        assert!((38.0..42.1).contains(&t), "gave up at {t} s");
    }

    #[test]
    fn after_stop_one_look_is_taken_at_once_then_the_probe_cadence_again() {
        // TA conformance slice 3, S1: a game that outlives SIGKILL is not looked at ten times a second
        let l = PlayLimits::default();
        let s = |x: f64| Duration::from_secs_f64(x);
        let mut f = Follow::new(s(0.0), &l);
        assert!(!f.due(s(1.0)));
        f.stopped();
        assert!(f.due(s(1.0)));
        assert!(!f.observe(s(1.0), true));
        assert!(!f.due(s(1.1)));
        assert!(!f.due(s(2.9)));
        assert!(f.due(s(3.0)));
        assert!(f.observe(s(3.0), false));
    }

    #[test]
    fn a_build_without_steam_answers_not_mac() {
        struct None_;
        use crate::ports::SteamHost;
        impl SteamHost for None_ {}
        let h = None_;
        assert_eq!(h.signed_in(), None);
        let game = crate::steam_library::SteamGame {
            app_id: 1,
            name: "x".into(),
            install_dir: "/x".into(),
            size: 0,
            installed: true,
        };
        let stop = AtomicBool::new(false);
        let e = h.launch(&game, &stop, &|_| {}).err().unwrap();
        assert_eq!(e.kind, IssueKind::NotMac);
    }
}
