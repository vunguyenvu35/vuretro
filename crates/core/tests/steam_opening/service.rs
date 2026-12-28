//! STEAM-STARTING-1 run 1 with DEF-034 slice B: the opening of Steam (S3) and the notice (S4) of the
//! tech design, section 8, and C1 to C5 and C7 of its section 5.1. A fake Steam that follows a
//! timetable, and a clock that only the test moves. No Wine, no Steam, no waiting.

use super::*;
use std::sync::atomic::AtomicBool;
use vuretro_core::ports::SteamHost;
use vuretro_core::steam::{IssueKind, SteamIssue, SteamState, SteamStatus};
use vuretro_core::steam_library::SteamGame;
use vuretro_core::steam_opening::*;
use vuretro_core::steam_play::Clock;

mod news;

const GAME: &str = "steam:570";
const LOG: &str = "/data/logs/steam.log";

/// Nothing of Steam runs.
const GONE: WindowLook = WindowLook {
    there: WindowThere::No,
    helper: false,
    odd: false,
    update: false,
    steam: false,
    server: false,
};
/// `steam.exe` runs, no window, no UI process yet.
const UP: WindowLook = WindowLook {
    steam: true,
    server: true,
    ..GONE
};
const HELPER: WindowLook = WindowLook { helper: true, ..UP };
const WINDOW: WindowLook = WindowLook {
    there: WindowThere::Yes,
    ..HELPER
};
const ODD: WindowLook = WindowLook {
    odd: true,
    ..HELPER
};
const UPDATE: WindowLook = WindowLook { update: true, ..UP };
const BLIND: WindowLook = WindowLook {
    there: WindowThere::CannotTell,
    ..UP
};
const BLIND_HELPER: WindowLook = WindowLook {
    helper: true,
    ..BLIND
};

type Hook = Box<dyn FnOnce() + Send>;

struct Machine {
    now: Duration,
    state: SteamState,
    /// What a look sees from this second on.
    timetable: Vec<(f64, WindowLook)>,
    /// What the next request to Steam answers (default: a cold start with the fix).
    answers: Vec<Result<Started, SteamIssue>>,
    /// Run inside the next request, before it answers.
    during: Option<Hook>,
    panics: bool,
    /// Every look at Steam from this second on panics.
    looks_panic_from: Option<f64>,
    games: Vec<SteamGame>,
    launch_fails: bool,
    asks: Vec<(f64, WindowAsk)>,
    alive: Vec<f64>,
    there: Vec<f64>,
    requests: usize,
}

#[derive(Clone)]
struct Bed {
    m: Arc<Mutex<Machine>>,
    app: Arc<std::sync::OnceLock<Arc<App>>>,
}

struct Host(Arc<Mutex<Machine>>);
struct Hands(Arc<Mutex<Machine>>);

/// A look that panics must not break the machine for the test.
fn lock(m: &Mutex<Machine>) -> std::sync::MutexGuard<'_, Machine> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Clock for Hands {
    fn now(&self) -> Duration {
        lock(&self.0).now
    }
    fn sleep(&self, d: Duration) {
        lock(&self.0).now += d;
    }
}

impl Machine {
    fn secs(&self) -> f64 {
        self.now.as_secs_f64()
    }
    fn look(&self) -> WindowLook {
        let past = self.timetable.iter().rev().find(|(t, _)| *t <= self.secs());
        past.map_or(GONE, |(_, l)| *l)
    }
    fn seen(&self) -> WindowLook {
        let broken = self.looks_panic_from.is_some_and(|t| self.secs() >= t);
        assert!(!broken, "a bug in the look");
        self.look()
    }
}

impl Host {
    fn request(&self) -> Result<Started, SteamIssue> {
        let hook = {
            let mut m = lock(&self.0);
            m.requests += 1;
            m.during.take()
        };
        if let Some(hook) = hook {
            hook();
        }
        let mut m = lock(&self.0);
        if m.panics {
            drop(m);
            panic!("a bug in the start");
        }
        if m.answers.is_empty() {
            return cold(StartEngine::Fine);
        }
        m.answers.remove(0)
    }
}

impl SteamHost for Host {
    fn status(&self) -> SteamStatus {
        SteamStatus {
            available: true,
            state: lock(&self.0).state,
            games: 0,
        }
    }
    fn open_started(&self) -> Result<Started, SteamIssue> {
        self.request()
    }
    fn uninstall_started(&self, _app_id: u32) -> Result<Started, SteamIssue> {
        self.request()
    }
    fn games(&self) -> Vec<SteamGame> {
        lock(&self.0).games.clone()
    }
    fn remove(&self) -> Result<u64, SteamIssue> {
        Ok(1)
    }
    fn launch_started(
        &self,
        _game: &SteamGame,
        _stop: &AtomicBool,
        _log: &dyn Fn(&str),
        started: &dyn Fn(Started),
    ) -> Result<Box<dyn GameProcess>, SteamIssue> {
        let answer = self.request()?;
        if answer.cold {
            started(answer);
        }
        // stopped by the person, after Steam was started
        assert!(lock(&self.0).launch_fails);
        Err(SteamIssue::new(IssueKind::Cancelled))
    }
    fn window_look(&self, ask: &WindowAsk) -> WindowLook {
        let mut m = lock(&self.0);
        let at = m.secs();
        m.asks.push((at, *ask));
        m.seen()
    }
    fn steam_alive(&self) -> bool {
        let mut m = lock(&self.0);
        let at = m.secs();
        m.alive.push(at);
        m.seen().steam
    }
    fn steam_there(&self) -> bool {
        let mut m = lock(&self.0);
        let at = m.secs();
        m.there.push(at);
        m.seen().steam
    }
    fn log_path(&self) -> Option<String> {
        Some(LOG.into())
    }
}

fn cold(engine: StartEngine) -> Result<Started, SteamIssue> {
    Ok(Started { cold: true, engine })
}

fn warm() -> Result<Started, SteamIssue> {
    Ok(Started::HANDED_OVER)
}

fn issue<T>(kind: IssueKind) -> Result<T, SteamIssue> {
    Err(SteamIssue::new(kind))
}

impl Bed {
    /// Steam is set up and does not run; the page and the supervisor know that.
    fn new() -> Bed {
        Bed::known(SteamState::Stopped)
    }

    /// `state` is true, and the last state the supervisor saw.
    fn known(state: SteamState) -> Bed {
        let m = Arc::new(Mutex::new(Machine {
            now: Duration::ZERO,
            state,
            timetable: Vec::new(),
            answers: Vec::new(),
            during: None,
            panics: false,
            looks_panic_from: None,
            games: vec![SteamGame {
                app_id: 570,
                name: "Dota 2".into(),
                install_dir: "/data/native/steam/dota".into(),
                size: 1,
                installed: true,
            }],
            launch_fails: true,
            asks: Vec::new(),
            alive: Vec::new(),
            there: Vec::new(),
            requests: 0,
        }));
        let core = app(&ready_world())
            .with_steam(Box::new(Host(m.clone())))
            .with_steam_clock(Box::new(Hands(m.clone())));
        core.steam_tick();
        let bed = Bed {
            m,
            app: Default::default(),
        };
        assert!(bed.app.set(Arc::new(core)).is_ok());
        bed
    }

    /// A Steam that already runs.
    fn running() -> Bed {
        let bed = Bed::known(SteamState::Ready);
        bed.answers(vec![warm()]);
        bed
    }

    fn a(&self) -> &App {
        self.app.get().unwrap()
    }
    fn m(&self) -> std::sync::MutexGuard<'_, Machine> {
        lock(&self.m)
    }
    fn answers(&self, answers: Vec<Result<Started, SteamIssue>>) {
        self.m().answers = answers;
    }
    fn times(&self, timetable: &[(f64, WindowLook)]) {
        self.m().timetable = timetable.to_vec();
    }
    fn during(&self, hook: impl FnOnce(&Bed) + Send + 'static) {
        let bed = self.clone();
        self.m().during = Some(Box::new(move || hook(&bed)));
    }

    /// Do every tick that is due until `to` (seconds), as the thread of the shell does.
    fn go(&self, to: f64) {
        let to = Duration::from_secs_f64(to);
        loop {
            let next = self.a().steam_opening_tick().next;
            let mut m = self.m();
            match next {
                Some(d) if m.now + d <= to => {
                    assert!(!d.is_zero(), "a tick that asks for no pause");
                    m.now += d;
                }
                _ => {
                    m.now = to;
                    return;
                }
            }
        }
    }

    fn opening(&self) -> Option<Opening> {
        self.a().steam_status().opening
    }
    fn stage(&self) -> Option<OpenStage> {
        self.opening().map(|o| o.stage)
    }
    fn action(&self) -> Option<OpenAction> {
        self.opening().map(|o| o.action)
    }
    fn end(&self) -> Option<OpenEnd> {
        self.a().steam_status().open_end
    }
    /// The result, once the opening is over.
    fn result(&self) -> Option<OpenResult> {
        let end = self.end();
        assert!(end.is_none() || self.opening().is_none(), "both at once");
        end.map(|e| e.result)
    }
    fn notice(&self) -> EngineNotice {
        self.a().steam_status().engine_notice
    }
    fn open(&self) {
        self.a().open_steam().unwrap();
    }
    fn uninstall(&self) -> Result<(), SteamIssue> {
        self.a().steam_uninstall_game(GAME)
    }

    /// Steam was opened without the fix at 0 s and its window came at 1 s.
    fn opened_without_the_fix() -> Bed {
        let bed = Bed::new();
        bed.answers(vec![cold(StartEngine::Leftover)]);
        bed.times(&[(0.0, UP), (1.0, WINDOW)]);
        bed.open();
        bed.go(1.0);
        assert_eq!(bed.notice(), EngineNotice::Leftover);
        bed
    }

    /// F2 at 300 s, without the fix.
    fn no_window() -> Bed {
        let bed = Bed::new();
        bed.answers(vec![cold(StartEngine::Other)]);
        bed.times(&[(0.0, HELPER)]);
        bed.open();
        bed.go(300.0);
        assert_eq!(bed.result(), Some(OpenResult::NoWindow));
        bed
    }
}

// ---- S3: the stages ----

#[test]
fn a_cold_start_is_opening_at_once_before_steam_is_asked() {
    for (action, press) in [(OpenAction::Open, true), (OpenAction::Uninstall, false)] {
        let bed = Bed::new();
        bed.during(move |b| {
            let o = b.opening().expect("announced before the start");
            assert_eq!((o.action, o.stage), (action, OpenStage::Opening));
        });
        if press {
            bed.open();
        } else {
            bed.uninstall().unwrap();
        }
        assert_eq!(bed.m().requests, 1);
        assert_eq!(bed.stage(), Some(OpenStage::Opening));
    }
}

#[test]
fn a_last_known_state_that_is_old_is_corrected_when_the_start_is_cold() {
    let bed = Bed::known(SteamState::Ready);
    bed.m().state = SteamState::Stopped;
    bed.during(|b| assert_eq!(b.stage(), Some(OpenStage::Opening)));
    bed.open();
    assert_eq!(bed.m().requests, 1);
    // and when only the start itself finds out
    let bed = Bed::known(SteamState::Ready);
    bed.during(|b| assert_eq!(b.stage(), Some(OpenStage::Quiet)));
    bed.open();
    assert_eq!(bed.stage(), Some(OpenStage::Opening));
}

#[test]
fn a_running_steam_whose_window_comes_within_3_s_stays_quiet() {
    // 2.95 s: only the look made right at 3 s, before the stage changes, sees it
    for comes in [2.9, 2.95] {
        let bed = Bed::running();
        bed.times(&[(0.0, HELPER), (comes, WINDOW)]);
        bed.open();
        assert_eq!(bed.stage(), Some(OpenStage::Quiet));
        bed.go(2.9);
        assert_ne!(bed.stage(), Some(OpenStage::Opening));
        bed.go(3.0);
        assert_eq!(bed.result(), Some(OpenResult::Window), "{comes}");
        let asks = bed.m().asks.len();
        bed.go(60.0);
        assert_eq!(bed.m().asks.len(), asks, "looked for only while opening");
    }
}

#[test]
fn a_running_steam_without_a_window_at_3_s_is_opening() {
    let bed = Bed::running();
    bed.times(&[(0.0, HELPER)]);
    bed.open();
    bed.go(2.9);
    assert_eq!(bed.stage(), Some(OpenStage::Quiet));
    bed.go(3.0);
    assert_eq!(bed.stage(), Some(OpenStage::Opening));
}

#[test]
fn at_120_s_it_is_slow() {
    for bed in [Bed::new(), Bed::running()] {
        bed.times(&[(0.0, HELPER)]);
        bed.open();
        bed.go(119.9);
        assert_eq!(bed.stage(), Some(OpenStage::Opening));
        bed.go(120.0);
        assert_eq!(bed.stage(), Some(OpenStage::Slow));
    }
}

#[test]
fn the_window_is_looked_for_twice_a_second_with_the_facts_of_the_press() {
    let bed = Bed::new();
    bed.m().now = Duration::from_secs(50);
    bed.times(&[(50.0, UP)]);
    bed.uninstall().unwrap();
    let id = bed.opening().unwrap().id;
    bed.go(60.0);
    let m = bed.m();
    assert!((20..=22).contains(&m.asks.len()), "{}", m.asks.len());
    let (at, ask) = *m.asks.last().unwrap();
    assert_eq!(
        (ask.id, ask.action, ask.cold),
        (id, OpenAction::Uninstall, true)
    );
    assert_eq!(ask.since, Duration::from_secs_f64(at - 50.0));
}

// ---- S3: how it ends ----

#[test]
fn the_window_ends_the_opening() {
    let bed = Bed::new();
    bed.times(&[(0.0, UP), (30.0, HELPER), (55.0, WINDOW)]);
    bed.open();
    let id = bed.opening().unwrap().id;
    bed.go(54.9);
    assert_eq!(bed.result(), None);
    bed.go(55.0);
    let end = bed.end().unwrap();
    assert_eq!(
        (end.id, end.result, end.log),
        (id, OpenResult::Window, None)
    );
    assert_eq!(bed.opening(), None);
}

#[test]
fn a_window_from_before_the_hand_over_does_not_count() {
    // what a dying Steam still shows while the start waits for it
    let bed = Bed::new();
    bed.times(&[(0.0, WINDOW), (8.0, UP)]);
    bed.during(|b| {
        b.go(8.0);
        assert_eq!(b.stage(), Some(OpenStage::Opening));
    });
    bed.open();
    bed.go(100.0);
    assert_eq!(bed.stage(), Some(OpenStage::Opening));
    assert_eq!(bed.result(), None);
}

#[test]
fn what_ran_before_a_cold_start_does_not_count_for_the_60_s() {
    let bed = Bed::new();
    bed.times(&[(0.0, BLIND_HELPER), (9.0, BLIND)]);
    bed.during(|b| b.go(9.0));
    bed.open();
    bed.go(100.0);
    assert_eq!(bed.result(), None);
}

#[test]
fn no_window_for_300_s_is_a_failure_with_the_log() {
    let bed = Bed::new();
    bed.times(&[(0.0, UP), (20.0, HELPER)]);
    bed.open();
    let id = bed.opening().unwrap().id;
    bed.go(299.9);
    assert_eq!(bed.stage(), Some(OpenStage::Slow));
    bed.go(300.0);
    let end = bed.end().unwrap();
    assert_eq!((end.id, end.result), (id, OpenResult::NoWindow));
    assert_eq!(end.log.as_deref(), Some(LOG));
}

#[test]
fn a_gap_of_9_s_is_a_restart_and_one_of_10_s_a_closed_steam() {
    let bed = Bed::new();
    bed.times(&[(0.0, UP), (40.0, GONE), (49.0, UP), (60.0, GONE)]);
    bed.open();
    bed.go(69.9);
    assert_eq!(bed.result(), None);
    bed.go(70.0);
    let end = bed.end().unwrap();
    assert_eq!(end.result, OpenResult::Closed);
    assert_eq!(end.log.as_deref(), Some(LOG));
}

#[test]
fn a_wine_server_that_runs_is_not_a_closed_steam() {
    let server = WindowLook {
        server: true,
        ..GONE
    };
    let bed = Bed::new();
    bed.times(&[(0.0, UP), (40.0, server)]);
    bed.open();
    bed.go(100.0);
    assert_eq!(bed.result(), None);
}

#[test]
fn a_gap_before_the_hand_over_is_not_a_closed_steam() {
    let bed = Bed::new();
    bed.times(&[(0.0, GONE), (13.0, UP)]);
    bed.during(|b| b.go(12.0));
    bed.open();
    bed.go(14.0);
    assert_eq!(bed.result(), None);
}

#[test]
fn a_start_that_failed_is_closed_with_its_log() {
    for kind in [IssueKind::SteamDidNotStart, IssueKind::Other] {
        let bed = Bed::new();
        let e = SteamIssue::new(kind).with_log("/data/logs/other.log");
        bed.answers(vec![Err(e.clone())]);
        assert_eq!(bed.a().open_steam(), Err(e), "the call still says it");
        let end = bed.end().unwrap();
        assert_eq!(end.result, OpenResult::Closed);
        assert_eq!(end.log.as_deref(), Some("/data/logs/other.log"));
        assert_eq!(bed.opening(), None);
    }
}

#[test]
fn a_start_that_panicked_is_closed() {
    let bed = Bed::new();
    bed.m().panics = true;
    let call = std::panic::AssertUnwindSafe(|| bed.a().open_steam());
    assert!(std::panic::catch_unwind(call).is_err());
    assert_eq!(bed.result(), Some(OpenResult::Closed));
    // and the next press works
    bed.m().panics = false;
    bed.open();
    assert_eq!(bed.stage(), Some(OpenStage::Opening));
}

#[test]
fn the_300_s_stand_still_while_steam_updates_itself() {
    let bed = Bed::new();
    bed.times(&[(0.0, UPDATE), (340.0, UP)]);
    bed.open();
    bed.go(120.0);
    assert_eq!(bed.stage(), Some(OpenStage::Slow), "S4 still comes");
    bed.go(639.0);
    assert_eq!(bed.result(), None);
    bed.go(640.5);
    assert_eq!(bed.result(), Some(OpenResult::NoWindow));
}

#[test]
fn an_update_without_end_fails_900_s_after_the_press() {
    let bed = Bed::new();
    bed.times(&[(0.0, UPDATE)]);
    bed.open();
    bed.go(899.9);
    assert_eq!(bed.result(), None);
    bed.go(900.0);
    assert_eq!(bed.result(), Some(OpenResult::NoWindow));
}

#[test]
fn an_odd_window_ends_it_only_after_30_s_in_a_row() {
    let bed = Bed::new();
    bed.times(&[
        (0.0, UP),
        (20.0, ODD),
        (49.0, HELPER),
        (60.0, ODD),
        (91.0, HELPER),
    ]);
    bed.open();
    bed.go(89.9);
    assert_eq!(bed.result(), None, "29 s, then 29.9 s");
    bed.go(90.0);
    let end = bed.end().unwrap();
    assert_eq!((end.result, end.log), (OpenResult::Unknown, None));
}

#[test]
fn an_odd_window_at_the_moment_of_the_failure_counts_at_once() {
    let bed = Bed::new();
    bed.times(&[(0.0, HELPER), (290.0, ODD)]);
    bed.open();
    bed.go(299.9);
    assert_eq!(bed.result(), None);
    bed.go(300.0);
    assert_eq!(bed.result(), Some(OpenResult::Unknown));
}

#[test]
fn a_slow_start_without_any_window_is_not_cut_short() {
    let bed = Bed::new();
    bed.times(&[(0.0, UP), (30.0, HELPER), (230.0, WINDOW)]);
    bed.open();
    bed.go(229.9);
    assert_eq!(bed.stage(), Some(OpenStage::Slow));
    bed.go(230.0);
    assert_eq!(bed.result(), Some(OpenResult::Window));
}

#[test]
fn a_list_that_cannot_be_read_and_no_ui_process_fails_only_at_900_s() {
    let bed = Bed::new();
    bed.times(&[(0.0, BLIND)]);
    bed.open();
    bed.go(899.9);
    assert_eq!(bed.result(), None);
    bed.go(900.0);
    assert_eq!(bed.result(), Some(OpenResult::NoWindow));
}

#[test]
fn a_list_that_cannot_be_read_ends_it_60_s_after_the_ui_process_came() {
    for (comes, ends) in [(60.0, 120.0), (870.0, 930.0), (890.0, 950.0)] {
        let bed = Bed::new();
        bed.times(&[(0.0, BLIND), (comes, BLIND_HELPER)]);
        bed.open();
        bed.go(ends - 0.1);
        assert_eq!(bed.result(), None, "{comes}");
        bed.go(ends);
        assert_eq!(bed.result(), Some(OpenResult::Unknown), "{comes}");
    }
}

// ---- S3: the late window (C2) ----

#[test]
fn a_late_window_turns_the_open_failure_into_a_window_and_brings_the_notice() {
    let bed = Bed::no_window();
    let id = bed.end().unwrap().id;
    bed.times(&[(0.0, HELPER), (400.0, WINDOW)]);
    bed.m().asks.clear();
    bed.go(399.0);
    let looks = bed.m().asks.len();
    assert!((48..=51).contains(&looks), "every 2 s: {looks}");
    assert_eq!(bed.notice(), EngineNotice::None);
    bed.go(402.0);
    let end = bed.end().unwrap();
    assert_eq!(
        (end.id, end.result, end.log),
        (id, OpenResult::Window, None)
    );
    assert_eq!(bed.notice(), EngineNotice::Other);
}

#[test]
fn a_late_window_after_the_failure_was_closed_only_brings_the_notice() {
    let bed = Bed::no_window();
    let id = bed.end().unwrap().id;
    bed.a().steam_sign_shown(SteamSign::Failure, Some(id));
    assert_eq!(bed.end(), None);
    bed.times(&[(0.0, HELPER), (400.0, WINDOW)]);
    bed.go(398.0);
    assert_eq!(bed.notice(), EngineNotice::None);
    bed.go(402.0);
    assert_eq!(bed.end(), None, "a closed end is never sent again");
    assert_eq!(bed.notice(), EngineNotice::Other);
}

#[test]
fn the_late_watch_ends_after_30_minutes() {
    let bed = Bed::no_window();
    bed.go(300.0 + 1800.0);
    bed.m().asks.clear();
    bed.times(&[(0.0, WINDOW)]);
    bed.go(2400.0);
    assert!(bed.m().asks.is_empty());
    assert_eq!(bed.result(), Some(OpenResult::NoWindow));
}

// ---- S3: refusals, joined presses, cancelled (C3, C4, C7) ----

/// Make the next press fail with `kind` before Steam is asked.
fn refuse(bed: &Bed, kind: IssueKind) {
    match kind {
        IssueKind::NotSetUp => bed.m().state = SteamState::NotSetUp,
        IssueKind::NotInstalled => bed.m().games.clear(),
        other => bed.answers(vec![issue(other)]),
    }
}

#[test]
fn a_refused_press_leaves_nothing_and_clears_the_old_end() {
    for kind in [
        IssueKind::NotSetUp,
        IssueKind::Busy,
        IssueKind::NotInstalled,
    ] {
        let bed = Bed::no_window();
        refuse(&bed, kind);
        assert_eq!(bed.uninstall().unwrap_err().kind, kind);
        assert_eq!((bed.opening(), bed.end()), (None, None), "{kind:?}");
    }
}

#[test]
fn a_joined_press_keeps_the_number_and_the_time() {
    let bed = Bed::new();
    bed.times(&[(0.0, HELPER)]);
    bed.open();
    let first = bed.opening().unwrap();
    bed.go(100.0);
    bed.m().state = SteamState::SignedOut;
    bed.answers(vec![warm(), warm()]);
    bed.open();
    assert_eq!(bed.opening(), Some(first));
    bed.uninstall().unwrap();
    let joined = Opening {
        action: OpenAction::Uninstall,
        ..first
    };
    assert_eq!(bed.opening(), Some(joined), "S3");
    bed.go(120.0);
    assert_eq!(bed.stage(), Some(OpenStage::Slow), "120 s after the first");
    bed.go(300.0);
    assert_eq!(bed.end().unwrap().id, first.id);
    assert_eq!(bed.result(), Some(OpenResult::NoWindow));
}

#[test]
fn a_joined_press_that_is_refused_changes_nothing() {
    for kind in [
        IssueKind::NotSetUp,
        IssueKind::Busy,
        IssueKind::NotInstalled,
    ] {
        let bed = Bed::new();
        bed.times(&[(0.0, UP)]);
        bed.open();
        let first = bed.opening();
        refuse(&bed, kind);
        assert_eq!(bed.uninstall().unwrap_err().kind, kind);
        assert_eq!((bed.opening(), bed.end()), (first, None), "{kind:?}");
    }
}

#[test]
fn a_joined_uninstall_shows_its_text_once_its_checks_passed_and_until_it_fails() {
    let bed = Bed::new();
    bed.times(&[(0.0, UP)]);
    bed.open();
    bed.answers(vec![issue(IssueKind::SteamDidNotStart)]);
    bed.during(|b| assert_eq!(b.action(), Some(OpenAction::Uninstall)));
    assert!(bed.uninstall().is_err());
    assert_eq!(bed.action(), Some(OpenAction::Open));
    assert_eq!(bed.end(), None, "a joined press never ends it");
    // one that failed does not take the text of another that went well
    bed.answers(vec![warm(), issue(IssueKind::Other)]);
    bed.uninstall().unwrap();
    assert!(bed.uninstall().is_err());
    assert_eq!(bed.action(), Some(OpenAction::Uninstall));
}

#[test]
fn a_press_that_joins_while_the_first_still_starts_keeps_its_number() {
    let bed = Bed::new();
    bed.times(&[(0.0, UP)]);
    bed.answers(vec![warm(), cold(StartEngine::Fine)]);
    bed.during(|b| {
        let first = b.opening();
        b.open();
        assert_eq!(b.opening(), first);
    });
    bed.open();
    assert_eq!(bed.m().requests, 2);
    assert_eq!(bed.stage(), Some(OpenStage::Opening));
}

#[test]
fn the_stage_never_goes_back() {
    let bed = Bed::new();
    bed.times(&[(0.0, HELPER)]);
    bed.open();
    bed.m().state = SteamState::SignedOut;
    bed.a().steam_tick();
    bed.answers(vec![warm(), warm()]);
    bed.open();
    assert_eq!(bed.stage(), Some(OpenStage::Opening), "not quiet");
    bed.go(120.0);
    bed.open();
    bed.go(121.0);
    assert_eq!(bed.stage(), Some(OpenStage::Slow));
}

#[test]
fn a_new_press_after_an_end_is_a_new_opening() {
    let bed = Bed::no_window();
    let old = bed.end().unwrap().id;
    bed.answers(vec![warm()]);
    bed.m().state = SteamState::SignedOut;
    bed.a().steam_tick();
    bed.open();
    let new = bed.opening().unwrap();
    assert!(new.id > old);
    assert_eq!((new.stage, bed.end()), (OpenStage::Quiet, None));
    bed.go(302.9);
    assert_eq!(bed.stage(), Some(OpenStage::Quiet), "its own time");
}

#[test]
fn a_cancelled_start_leaves_nothing() {
    // before `steam.exe` came, and after it
    for look in [GONE, UP] {
        let bed = Bed::new();
        bed.times(&[(0.0, look)]);
        bed.during(|b| b.go(2.0));
        bed.answers(vec![issue(IssueKind::Cancelled)]);
        assert!(bed.a().open_steam().is_err());
        assert_eq!((bed.opening(), bed.end()), (None, None));
        assert_eq!(bed.notice(), EngineNotice::None);
        assert_eq!(bed.a().steam_opening_tick().next, None);
    }
}

#[test]
fn quitting_and_removing_steam_empty_the_opening_and_end_the_run_at_once() {
    for remove in [false, true] {
        let close = |bed: &Bed| {
            if remove {
                bed.a().remove_steam().unwrap();
            } else {
                bed.a().steam_shutdown();
            }
        };
        let bed = Bed::new();
        bed.times(&[(0.0, UP)]);
        bed.open();
        close(&bed);
        assert_eq!((bed.opening(), bed.end()), (None, None));
        assert_eq!(bed.a().steam_opening_tick().next, None);

        let bed = Bed::opened_without_the_fix();
        close(&bed);
        assert_eq!(bed.notice(), EngineNotice::None);
        assert_eq!(bed.a().steam_opening_tick().next, None);
    }
}

// ---- C5: what the page reports ----

#[test]
fn a_failure_goes_only_with_its_own_number() {
    let bed = Bed::no_window();
    let end = bed.end();
    let id = end.as_ref().unwrap().id;
    let a = bed.a();
    a.steam_sign_shown(SteamSign::Failure, None);
    a.steam_sign_shown(SteamSign::Failure, Some(id + 1));
    a.steam_sign_shown(SteamSign::Notice, Some(id));
    assert_eq!(bed.end(), end, "read again, as after a reload: still there");
    a.steam_sign_shown(SteamSign::Failure, Some(id));
    assert_eq!(bed.end(), None);
    a.steam_sign_shown(SteamSign::Failure, Some(id));
    assert_eq!(bed.end(), None);
    // an end that is no failure is not the page's to close
    let bed = Bed::opened_without_the_fix();
    let id = bed.end().unwrap().id;
    bed.a().steam_sign_shown(SteamSign::Failure, Some(id));
    assert_eq!(bed.result(), Some(OpenResult::Window));
}

#[test]
fn the_notice_is_shown_whatever_its_number_and_only_for_a_run_that_has_one() {
    for id in [None, Some(99)] {
        let bed = Bed::opened_without_the_fix();
        bed.a().steam_sign_shown(SteamSign::Notice, id);
        assert_eq!(bed.notice(), EngineNotice::Shown);
        bed.a().steam_sign_shown(SteamSign::Notice, id);
        assert_eq!(bed.notice(), EngineNotice::Shown);
    }
    let bed = Bed::new();
    bed.times(&[(0.0, WINDOW)]);
    bed.a().steam_sign_shown(SteamSign::Notice, None);
    assert_eq!(bed.notice(), EngineNotice::None);
    bed.open();
    bed.go(1.0);
    bed.a().steam_sign_shown(SteamSign::Notice, None);
    assert_eq!(bed.notice(), EngineNotice::None);
}

// ---- S4: the notice ----

#[test]
fn the_reason_of_the_engine_chooses_the_notice() {
    let of = StartEngine::of;
    assert_eq!(of(true, None), StartEngine::Fine);
    assert_eq!(of(false, Some("override")), StartEngine::Fine);
    assert_eq!(of(false, Some("no-copy")), StartEngine::Leftover);
    for reason in [Some("no-copy-on-this-machine"), Some("clone 28"), None] {
        assert_eq!(of(false, reason), StartEngine::Other, "{reason:?}");
    }
}

#[test]
fn each_reason_gives_its_notice_once_the_window_is_there() {
    for (engine, notice) in [
        (StartEngine::Fine, EngineNotice::None),
        (StartEngine::Leftover, EngineNotice::Leftover),
        (StartEngine::Other, EngineNotice::Other),
    ] {
        for uninstall in [false, true] {
            let bed = Bed::new();
            bed.answers(vec![cold(engine)]);
            bed.times(&[(0.0, UP), (40.0, WINDOW)]);
            if uninstall {
                bed.uninstall().unwrap();
            } else {
                bed.open();
            }
            bed.go(39.9);
            assert_eq!(bed.notice(), EngineNotice::None, "held");
            bed.go(40.0);
            assert_eq!(bed.notice(), notice);
        }
    }
}

#[test]
fn the_notice_also_follows_a_window_that_cannot_be_told() {
    let bed = Bed::new();
    bed.answers(vec![cold(StartEngine::Other)]);
    bed.times(&[(0.0, BLIND_HELPER)]);
    bed.open();
    bed.go(60.0);
    assert_eq!(bed.result(), Some(OpenResult::Unknown));
    assert_eq!(bed.notice(), EngineNotice::Other);
}

#[test]
fn a_hand_off_and_a_steam_found_running_give_no_notice() {
    let bed = Bed::running();
    bed.answers(vec![Ok(Started {
        cold: false,
        engine: StartEngine::Leftover,
    })]);
    bed.times(&[(0.0, WINDOW)]);
    assert_eq!(bed.notice(), EngineNotice::None);
    bed.open();
    bed.go(5.0);
    assert_eq!(bed.notice(), EngineNotice::None);
    assert_eq!(bed.a().steam_opening_tick().next, None, "nothing to watch");
}

#[test]
fn a_notice_that_was_drawn_stays_shown_for_the_whole_run() {
    let bed = Bed::opened_without_the_fix();
    bed.a().steam_sign_shown(SteamSign::Notice, None);
    bed.m().state = SteamState::Ready;
    bed.answers(vec![warm()]);
    bed.go(100.0);
    bed.open();
    bed.go(3600.0);
    assert_eq!(bed.notice(), EngineNotice::Shown);
    // long after it was drawn, Steam stops
    bed.times(&[(0.0, WINDOW), (3601.0, GONE)]);
    bed.go(3610.9);
    assert_eq!(bed.notice(), EngineNotice::Shown);
    bed.go(3614.0);
    assert_eq!(bed.notice(), EngineNotice::None);
    assert_eq!(bed.a().steam_opening_tick().next, None);
    // the next run without the fix says it again
    bed.m().state = SteamState::Stopped;
    bed.answers(vec![cold(StartEngine::Other)]);
    bed.times(&[(0.0, WINDOW)]);
    bed.open();
    bed.go(3620.0);
    assert_eq!(bed.notice(), EngineNotice::Other);
}

#[test]
fn a_gap_of_9_s_keeps_the_notice_and_10_s_from_the_first_look_end_it() {
    let bed = Bed::opened_without_the_fix();
    bed.go(20.0);
    // looks at 1, 3, 5 ... s: the first one without Steam is at 21 s
    bed.times(&[(0.0, WINDOW), (20.5, GONE), (29.5, UP), (40.5, GONE)]);
    bed.go(40.0);
    assert_eq!(bed.notice(), EngineNotice::Leftover);
    bed.go(50.4);
    assert_eq!(bed.notice(), EngineNotice::Leftover);
    bed.go(53.5);
    assert_eq!(bed.notice(), EngineNotice::None);
}

#[test]
fn the_wine_server_does_not_keep_the_notice() {
    let bed = Bed::opened_without_the_fix();
    let server = WindowLook {
        server: true,
        ..GONE
    };
    bed.times(&[(0.0, WINDOW), (10.0, server)]);
    bed.go(24.0);
    assert_eq!(bed.notice(), EngineNotice::None);
}

#[test]
fn a_running_steam_costs_one_small_call_every_2_s() {
    let bed = Bed::opened_without_the_fix();
    bed.m().asks.clear();
    bed.times(&[(0.0, WINDOW), (100.5, GONE)]);
    bed.go(100.0);
    {
        let m = bed.m();
        assert!((49..=50).contains(&m.alive.len()), "{}", m.alive.len());
        assert!(m.there.is_empty() && m.asks.is_empty());
    }
    bed.go(120.0);
    let m = bed.m();
    assert_eq!(m.there.first(), Some(&101.0));
    let gaps: Vec<f64> = m.there.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gaps.iter().all(|g| *g == 1.0), "{gaps:?}");
    assert_eq!(m.there.last(), Some(&111.0));
}

#[test]
fn a_failed_opening_holds_the_notice_also_after_a_reload_and_a_refused_press() {
    // C1
    let bed = Bed::no_window();
    let id = bed.end().unwrap().id;
    assert_eq!(bed.notice(), EngineNotice::None);
    bed.a().steam_sign_shown(SteamSign::Failure, Some(id));
    assert_eq!(bed.notice(), EngineNotice::None, "read again");
    refuse(&bed, IssueKind::NotInstalled);
    assert!(bed.uninstall().is_err());
    assert_eq!(bed.notice(), EngineNotice::None);
    // C2 still holds after the refused press: the watch goes on
    bed.times(&[(0.0, HELPER), (400.0, WINDOW)]);
    bed.go(402.0);
    assert_eq!((bed.end(), bed.notice()), (None, EngineNotice::Other));
}

#[test]
fn a_later_good_opening_releases_the_notice() {
    let bed = Bed::no_window();
    bed.answers(vec![warm()]);
    bed.m().state = SteamState::SignedOut;
    bed.times(&[(0.0, HELPER), (310.0, WINDOW)]);
    bed.open();
    bed.go(309.0);
    assert_eq!(bed.notice(), EngineNotice::None);
    bed.go(310.0);
    assert_eq!(bed.notice(), EngineNotice::Other);
}

#[test]
fn a_run_started_by_play_is_due_at_once_and_held_by_a_failed_opening() {
    let bed = Bed::new();
    bed.times(&[(0.0, HELPER)]);
    bed.answers(vec![cold(StartEngine::Leftover)]);
    let kind = bed.a().play_steam_game(GAME, &|_| {}).err().map(|e| e.kind);
    assert_eq!(kind, Some(IssueKind::Cancelled));
    assert_eq!(bed.opening(), None, "Play has its own card");
    assert_eq!(bed.notice(), EngineNotice::Leftover, "Steam was started");
    // Open Steam on that run finds no window
    bed.m().state = SteamState::SignedOut;
    bed.answers(vec![warm()]);
    bed.open();
    assert_eq!(bed.notice(), EngineNotice::Leftover);
    bed.go(300.0);
    assert_eq!(bed.result(), Some(OpenResult::NoWindow));
    assert_eq!(bed.notice(), EngineNotice::None);
}

#[test]
fn a_notice_that_was_drawn_is_never_hidden_by_the_hold() {
    let bed = Bed::opened_without_the_fix();
    bed.a().steam_sign_shown(SteamSign::Notice, None);
    bed.m().state = SteamState::SignedOut;
    bed.answers(vec![warm()]);
    bed.times(&[(0.0, HELPER)]);
    bed.open();
    bed.go(310.0);
    assert_eq!(bed.result(), Some(OpenResult::NoWindow));
    assert_eq!(bed.notice(), EngineNotice::Shown);
}

// ---- the status and the tick ----

#[test]
fn a_tick_says_when_the_page_has_news() {
    let bed = Bed::running();
    bed.times(&[(0.0, HELPER), (5.0, WINDOW)]);
    bed.open();
    let mut news = Vec::new();
    for half in 0..=10 {
        bed.m().now = Duration::from_millis(half * 500);
        if bed.a().steam_opening_tick().changed {
            news.push(half as f64 / 2.0);
        }
    }
    assert_eq!(news, [3.0, 5.0]);
}

#[test]
fn a_status_has_a_growing_number_that_is_no_news_by_itself() {
    let bed = Bed::new();
    let first = bed.a().steam_status().seq;
    assert_eq!(bed.a().steam_tick(), None);
    let second = bed.a().steam_status().seq;
    assert!(second > first);
    bed.open();
    let told = bed.a().steam_tick().expect("an opening is news");
    assert!(told.opening.is_some() && told.seq > second);
    let answer = bed.a().setup_steam(&|_, _| {});
    assert!(answer.is_err(), "this fake sets nothing up");
}

#[test]
fn the_page_gets_the_names_of_the_contract() {
    let bed = Bed::new();
    bed.times(&[(0.0, UP)]);
    let quiet = serde_json::to_value(bed.a().steam_status()).unwrap();
    assert_eq!(quiet["state"], "stopped");
    assert_eq!(quiet["available"], true);
    assert_eq!(quiet["games"], 1);
    assert!(quiet["seq"].is_u64());
    assert!(quiet["opening"].is_null() && quiet["openEnd"].is_null());
    assert_eq!(quiet["engineNotice"], "none");
    bed.uninstall().unwrap();
    let v = serde_json::to_value(bed.a().steam_status()).unwrap();
    let id = v["opening"]["id"].as_u64().unwrap();
    let opening = serde_json::json!({"id": id, "action": "uninstall", "stage": "opening"});
    assert_eq!(v["opening"], opening);
    bed.go(300.0);
    let v = serde_json::to_value(bed.a().steam_status()).unwrap();
    let end = serde_json::json!({"id": id, "result": "noWindow", "log": LOG, "logShown": null});
    assert_eq!(v["openEnd"], end);
    // a build without Steam
    let none = app(&ready_world());
    assert!(none.open_steam().is_err());
    let v = serde_json::to_value(none.steam_status()).unwrap();
    assert!(v["opening"].is_null() && v["openEnd"].is_null());
    assert_eq!(v["engineNotice"], "none");
}

#[test]
fn a_host_that_tells_nothing_still_opens_steam() {
    // the bodies of the port: no notice, and only the 900 s apply
    struct Plain;
    impl SteamHost for Plain {
        fn status(&self) -> SteamStatus {
            SteamStatus {
                available: true,
                state: SteamState::Ready,
                games: 0,
            }
        }
        fn open(&self) -> Result<(), SteamIssue> {
            Ok(())
        }
    }
    let a = app(&ready_world()).with_steam(Box::new(Plain));
    a.open_steam().unwrap();
    assert!(a.steam_opening_tick().next.is_some());
    assert!(a.steam_status().opening.is_some());
    assert_eq!(a.steam_status().engine_notice, EngineNotice::None);
}

// ---- faults found by the test of the Rust side (r1) ----

// T8: no limit may depend on a look that works
#[test]
fn an_opening_whose_looks_always_panic_still_keeps_its_limits() {
    let bed = Bed::new();
    bed.answers(vec![cold(StartEngine::Other)]);
    bed.m().looks_panic_from = Some(0.0);
    bed.open();
    bed.go(120.0);
    assert_eq!(bed.stage(), Some(OpenStage::Slow));
    bed.go(899.0);
    assert_eq!(bed.stage(), Some(OpenStage::Slow), "as an unreadable list");
    bed.go(900.0);
    assert_eq!(
        bed.result(),
        Some(OpenResult::Unknown),
        "nothing is claimed"
    );
    // nothing is looked for any more
    bed.go(900.0 + 31.0 * 60.0);
    let looks = bed.m().asks.len();
    bed.go(900.0 + 40.0 * 60.0);
    assert_eq!(bed.m().asks.len(), looks);
}

// R8: a Wine server that outlives Steam keeps the 10 s rule from ending it
#[test]
fn at_the_limit_a_steam_that_is_gone_is_closed_and_not_running_without_a_window() {
    let bed = Bed::new();
    let server_only = WindowLook {
        server: true,
        ..GONE
    };
    bed.times(&[(0.0, HELPER), (40.0, server_only)]);
    bed.open();
    bed.go(299.9);
    assert_eq!((bed.result(), bed.stage()), (None, Some(OpenStage::Slow)));
    bed.go(300.0);
    assert_eq!(bed.result(), Some(OpenResult::Closed));
    assert_eq!(bed.end().unwrap().log.as_deref(), Some(LOG));
}

#[test]
fn a_look_that_panics_is_no_sign_that_steam_closed_and_hides_no_notice() {
    let bed = Bed::opened_without_the_fix();
    bed.m().looks_panic_from = Some(5.0);
    bed.go(60.0);
    assert_eq!(bed.notice(), EngineNotice::Leftover);
    bed.m().looks_panic_from = None;
    bed.times(&[(0.0, GONE)]);
    bed.go(80.0);
    assert_eq!(bed.notice(), EngineNotice::None);
}

// T6: the window of a Steam that was closing ended the opening while a joined press still waited
#[test]
fn a_joined_press_that_starts_steam_after_the_window_was_seen_is_an_opening_of_its_own() {
    let bed = Bed::running();
    bed.times(&[(0.0, WINDOW)]);
    bed.during(|b| {
        // the second press: handed to the Steam that is closing, whose window is still seen
        b.answers(vec![warm(), cold(StartEngine::Leftover)]);
        b.open();
        b.go(1.0);
        assert_eq!(b.result(), Some(OpenResult::Window));
        b.times(&[(0.0, GONE), (1.5, UP), (20.0, WINDOW)]);
    });
    bed.open();
    let again = bed.opening().expect("Steam is opening again");
    assert_eq!((again.id, again.stage), (2, OpenStage::Opening));
    assert_eq!(bed.end(), None);
    bed.go(19.0);
    assert_eq!(bed.notice(), EngineNotice::None);
    bed.go(21.0);
    assert_eq!(bed.result(), Some(OpenResult::Window));
    assert_eq!(bed.notice(), EngineNotice::Leftover);
}

#[test]
fn a_start_that_ends_after_steam_was_closed_by_vuretro_opens_nothing() {
    let bed = Bed::new();
    bed.during(|b| b.a().steam_shutdown());
    bed.open();
    assert_eq!((bed.opening(), bed.end()), (None, None));
}
