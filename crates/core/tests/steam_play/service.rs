//! STEAM-1 slice 3: Play through Steam, with a fake Steam host and fake game processes (tech
//! design 10, row "Service"; spec section 10 item 6 and 7). No Wine, no Steam, no disk.

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use vuretro_core::ports::SteamHost;
use vuretro_core::steam::{IssueKind, SteamIssue, SteamState, SteamStatus};
use vuretro_core::steam_library::SteamGame;
use vuretro_core::steam_play::{Clock, WatchStep};

const KEY: &str = "steam:570";

/// What the fake Steam does and what was asked of it.
#[derive(Default)]
struct SteamWorld {
    /// The state `status` gives instead of the one the processes say (`None`: set up, and
    /// `ready` or `stopped` by `steam_running`).
    state: Option<SteamState>,
    /// What `setup` answers (default: signed out).
    setup_state: Option<SteamState>,
    /// The games Steam has installed.
    games: Vec<SteamGame>,
    /// What `launch` answers instead of a game.
    launch_err: Option<SteamIssue>,
    /// `launch` waits until this is set (or the stop flag is) before it goes on.
    hold: Option<Arc<AtomicBool>>,
    /// How long the game ran by its own processes, and after how many polls it ends by itself
    /// (`None`: it runs until stopped).
    ran_for: Duration,
    ends_after_polls: Option<usize>,
    /// Everything asked of Steam and of the game, in order.
    calls: Vec<String>,
    /// Steam's own process runs.
    steam_running: bool,
    /// What the signed-in check answers, and how often it was asked.
    signed_in: Option<bool>,
    asked_signed_in: usize,
    /// `launch` panics (S5: the slot must still be freed).
    panic_on_launch: bool,
    /// The game's first poll fails (S6: an error after the launch ran).
    poll_err: bool,
    /// App IDs Steam was asked to uninstall; how often Steam was removed.
    uninstalls: Vec<u32>,
    removed: usize,
}

#[derive(Clone, Default)]
struct FakeSteam(Arc<Mutex<SteamWorld>>);

struct FakeSteamGame {
    world: Arc<Mutex<SteamWorld>>,
    polls: usize,
    stopped: bool,
}

impl GameProcess for FakeSteamGame {
    fn poll(&mut self) -> Result<Option<Exit>, String> {
        self.polls += 1;
        if self.world.lock().unwrap().poll_err {
            return Err("the process list could not be read".into());
        }
        let ends = self.world.lock().unwrap().ends_after_polls;
        let ended = self.stopped || ends.is_some_and(|n| self.polls > n);
        Ok(ended.then(|| Exit {
            success: true,
            code: None,
            detail: String::new(),
        }))
    }
    fn wait(&mut self) {}
    fn stop(&mut self) {
        // the game's PIDs only: Steam's process is not touched
        self.world
            .lock()
            .unwrap()
            .calls
            .push("stop the game".into());
        self.stopped = true;
    }
    fn ran_for(&self) -> Option<Duration> {
        Some(self.world.lock().unwrap().ran_for)
    }
}

impl SteamHost for FakeSteam {
    fn status(&self) -> SteamStatus {
        let w = self.0.lock().unwrap();
        let state = w.state.unwrap_or(if w.steam_running {
            SteamState::SignedOut
        } else {
            SteamState::Stopped
        });
        SteamStatus {
            available: true,
            state,
            games: 0,
        }
    }
    fn setup(
        &self,
        _cancel: &AtomicBool,
        _progress: &(dyn Fn(vuretro_core::steam::SetupStep, Option<u8>) + Sync),
    ) -> Result<SteamStatus, SteamIssue> {
        let mut w = self.0.lock().unwrap();
        w.steam_running = true;
        Ok(SteamStatus {
            available: true,
            state: w.setup_state.unwrap_or(SteamState::SignedOut),
            games: 0,
        })
    }
    fn games(&self) -> Vec<SteamGame> {
        self.0.lock().unwrap().games.clone()
    }
    fn uninstall(&self, app_id: u32) -> Result<(), SteamIssue> {
        self.0.lock().unwrap().uninstalls.push(app_id);
        Ok(())
    }
    fn remove(&self) -> Result<u64, SteamIssue> {
        self.0.lock().unwrap().removed += 1;
        Ok(7)
    }
    fn signed_in(&self) -> Option<bool> {
        let mut w = self.0.lock().unwrap();
        w.asked_signed_in += 1;
        w.signed_in
    }
    fn launch(
        &self,
        game: &SteamGame,
        stop: &AtomicBool,
        log: &dyn Fn(&str),
    ) -> Result<Box<dyn GameProcess>, SteamIssue> {
        let hold = {
            let mut w = self.0.lock().unwrap();
            w.calls.push(format!("launch {}", game.app_id));
            w.steam_running = true;
            if w.panic_on_launch {
                drop(w);
                panic!("a bug in the launch");
            }
            w.hold.clone()
        };
        log("Starting Steam");
        if let Some(hold) = hold {
            while !hold.load(Ordering::SeqCst) {
                if stop.load(Ordering::SeqCst) {
                    return Err(SteamIssue::new(IssueKind::Cancelled));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        if let Some(e) = self.0.lock().unwrap().launch_err.clone() {
            return Err(e);
        }
        log("Starting the game through Steam");
        Ok(Box::new(FakeSteamGame {
            world: self.0.clone(),
            polls: 0,
            stopped: false,
        }))
    }
}

fn dota() -> SteamGame {
    SteamGame {
        app_id: 570,
        name: "Dota 2".into(),
        install_dir: PathBuf::from(
            "/data/native/steam/prefix/drive_c/Program Files (x86)/Steam/steamapps/common/dota 2 beta",
        ),
        size: 1,
        installed: true,
    }
}

fn steam_world() -> (Fake, FakeSteam) {
    let f = ready_world();
    let s = FakeSteam::default();
    {
        let mut w = s.0.lock().unwrap();
        w.games.push(dota());
        w.ran_for = Duration::from_secs(1800);
        w.ends_after_polls = Some(2);
    }
    (f, s)
}

fn steam_app(f: &Fake, s: &FakeSteam) -> App {
    app(f).with_steam(Box::new(s.clone()))
}

fn play(a: &App) -> Result<Option<vuretro_core::service::Running>, SteamIssue> {
    let lines = Mutex::new(Vec::new());
    a.play_steam_game(KEY, &|l| lines.lock().unwrap().push(l.to_string()))
}

/// `a` with a Steam that has one game; its launch waits for `hold` (for `data_work`).
pub fn with_a_steam_game(a: App, hold: Option<Arc<AtomicBool>>) -> App {
    let (_, s) = steam_world();
    s.0.lock().unwrap().hold = hold;
    a.with_steam(Box::new(s))
}

/// Play that game to its end.
pub fn play_the_steam_game(a: &App) -> Result<(), IssueKind> {
    let running = play(a).map_err(|e| e.kind)?;
    if let Some(running) = running {
        a.wait_for_exit(running);
    }
    Ok(())
}

fn play_secs(f: &Fake, key: &str) -> u64 {
    f.0.lock().unwrap().meta.get(key).map_or(0, |m| m.play_secs)
}

#[test]
fn steam_play_time_is_the_games_own_and_steam_alone_adds_none() {
    let (f, s) = steam_world();
    let a = steam_app(&f, &s);
    // Steam idle in the background: no open game, nothing counted, any game can be played
    s.0.lock().unwrap().steam_running = true;
    assert!(!a.stop_game(), "Steam alone is not an open game");
    let console = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .expect("a console game plays while Steam idles");
    a.wait_for_exit(console);
    assert_eq!(play_secs(&f, KEY), 0);

    // then the game runs 30 min by its own processes
    let running = play(&a).unwrap().expect("running");
    let ended = a.watch(running, |_| {});
    assert!(ended.quick_exit.is_none());
    assert_eq!(play_secs(&f, KEY), 1800, "30 min to the game");
    assert!(f.0.lock().unwrap().meta[KEY].last_played > 0);
}

#[test]
fn a_launcher_that_ends_at_once_does_not_end_the_game_it_handed_over() {
    // the hand-off process ended at 1 s; the game's own processes ran 20 min
    let (f, s) = steam_world();
    s.0.lock().unwrap().ran_for = Duration::from_secs(1200);
    let a = steam_app(&f, &s);
    let running = play(&a).unwrap().expect("running");
    // the lock stays the whole time
    assert!(a.launch_game("/data/roms/snes/a.sfc".into(), None).is_err());
    let ended = a.watch(running, |_| {});
    assert!(ended.quick_exit.is_none(), "no quick-exit card");
    assert_eq!(play_secs(&f, KEY), 1200);
    // game-exited once (one Ended per watch), and the lock lifts
    assert!(a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .is_some());
}

#[test]
fn the_lock_is_held_from_play_through_the_wait_for_steam() {
    let (f, s) = steam_world();
    let release = Arc::new(AtomicBool::new(false));
    s.0.lock().unwrap().hold = Some(release.clone());
    let a = Arc::new(steam_app(&f, &s));
    let a2 = a.clone();
    let t = std::thread::spawn(move || play(&a2).map(|r| r.is_some()));
    // wait until the launch is in its wait for Steam
    for _ in 0..500 {
        if !s.0.lock().unwrap().calls.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let err = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .err()
        .expect("locked while Steam is awaited");
    assert!(err.starts_with("Dota 2 is already open"), "{err}");
    release.store(true, Ordering::SeqCst);
    let _ = t.join().unwrap();
}

#[test]
fn stop_waiting_cancels_the_launch_and_lifts_the_lock_with_nothing_counted() {
    let (f, s) = steam_world();
    let release = Arc::new(AtomicBool::new(false));
    s.0.lock().unwrap().hold = Some(release);
    let a = Arc::new(steam_app(&f, &s));
    let a2 = a.clone();
    let t = std::thread::spawn(move || play(&a2).err().map(|e| e.kind));
    for _ in 0..500 {
        if !s.0.lock().unwrap().calls.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(a.stop_game(), "the waiting Steam game is the open one");
    assert_eq!(t.join().unwrap(), Some(IssueKind::Cancelled));
    assert_eq!(play_secs(&f, KEY), 0);
    assert!(a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .is_some());
}

#[test]
fn stop_ends_the_game_and_leaves_steam_running() {
    let (f, s) = steam_world();
    s.0.lock().unwrap().ends_after_polls = None;
    s.0.lock().unwrap().ran_for = Duration::from_secs(60);
    let a = steam_app(&f, &s);
    let running = play(&a).unwrap().expect("running");
    assert!(a.stop_game());
    let ended = a.watch(running, |_| {});
    assert!(ended.quick_exit.is_none(), "a stop is never a quick exit");
    let w = s.0.lock().unwrap();
    assert_eq!(w.calls, vec!["launch 570", "stop the game"]);
    assert!(w.steam_running, "Steam keeps running after Stop");
    drop(w);
    assert_eq!(play_secs(&f, KEY), 60);
}

#[test]
fn a_steam_game_that_ends_by_itself_at_4_s_is_a_quick_exit_of_its_key() {
    let (f, s) = steam_world();
    s.0.lock().unwrap().ran_for = Duration::from_secs(4);
    let a = steam_app(&f, &s);
    let running = play(&a).unwrap().expect("running");
    let ended = a.watch(running, |_| {});
    let q = ended.quick_exit.expect("a quick exit");
    assert_eq!(q.game, KEY);
    assert_eq!(q.run_secs, 4);
    assert_eq!(play_secs(&f, KEY), 4);
}

#[test]
fn not_ready_lifts_the_lock_and_gives_the_issue_with_its_log() {
    let (f, s) = steam_world();
    s.0.lock().unwrap().launch_err =
        Some(SteamIssue::new(IssueKind::NotReady).with_log("/data/logs/steam.log"));
    let a = steam_app(&f, &s);
    let e = play(&a).err().expect("not ready");
    assert_eq!(e.kind, IssueKind::NotReady);
    assert_eq!(e.log.as_deref(), Some("/data/logs/steam.log"));
    assert!(a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .is_some());
    assert_eq!(play_secs(&f, KEY), 0);
}

#[test]
fn what_is_refused_before_the_slot_is_taken() {
    let (f, s) = steam_world();
    // no Steam in this build
    let plain = app(&f);
    assert_eq!(
        plain.play_steam_game(KEY, &|_| {}).err().unwrap().kind,
        IssueKind::NotMac
    );
    let a = steam_app(&f, &s);
    // not a Steam key
    assert_eq!(
        a.play_steam_game("/data/roms/snes/a.sfc", &|_| {})
            .err()
            .unwrap()
            .kind,
        IssueKind::Other
    );
    // a game Steam no longer has
    assert_eq!(
        a.play_steam_game("steam:10", &|_| {}).err().unwrap().kind,
        IssueKind::NotInstalled
    );
    // a game Steam is updating: refused here, not only by the page (TA conformance slice 2, row 4)
    s.0.lock().unwrap().games[0].installed = false;
    assert_eq!(play(&a).err().unwrap().kind, IssueKind::Busy);
    s.0.lock().unwrap().games[0].installed = true;
    // Steam not set up, or its setup not complete (from `status`, seam 2)
    for state in [SteamState::NotSetUp, SteamState::Incomplete] {
        s.0.lock().unwrap().state = Some(state);
        assert_eq!(
            play(&a).err().unwrap().kind,
            IssueKind::NotSetUp,
            "{state:?}"
        );
    }
    // nothing was asked of Steam, and the slot is free
    assert!(s.0.lock().unwrap().calls.is_empty());
    assert!(!a.stop_game());
}

#[test]
fn a_second_play_while_one_is_open_is_refused_without_asking_steam() {
    let (f, s) = steam_world();
    s.0.lock().unwrap().ends_after_polls = None;
    let a = steam_app(&f, &s);
    let console = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .expect("running");
    let e = play(&a).err().expect("refused");
    assert_eq!(e.kind, IssueKind::Busy);
    assert!(s.0.lock().unwrap().calls.is_empty());
    assert!(!a.steam_game_open(KEY));
    a.wait_for_exit(console);
}

#[test]
fn the_steam_game_that_is_open_is_known_by_its_key() {
    // for `steam_uninstall_game` (slice 2) to answer busy for it (TA conformance slice 2, row 5)
    let (f, s) = steam_world();
    let a = steam_app(&f, &s);
    assert!(!a.steam_game_open(KEY));
    let running = play(&a).unwrap().expect("running");
    assert!(a.steam_game_open(KEY));
    assert!(!a.steam_game_open("steam:10"));
    a.watch(running, |_| {});
    assert!(!a.steam_game_open(KEY));
    // a failed start leaves nothing open
    s.0.lock().unwrap().launch_err = Some(SteamIssue::new(IssueKind::NotReady));
    assert!(play(&a).is_err());
    assert!(!a.steam_game_open(KEY));
    // another game open afterwards is not this Steam game
    let console = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .expect("running");
    assert!(!a.steam_game_open(KEY));
    a.wait_for_exit(console);
}

#[derive(Default)]
struct TestClock(Mutex<Duration>);
impl Clock for TestClock {
    fn now(&self) -> Duration {
        *self.0.lock().unwrap()
    }
    fn sleep(&self, d: Duration) {
        *self.0.lock().unwrap() += d;
    }
}

#[test]
fn after_setup_the_sign_in_watch_finds_the_sign_in_then_stops_asking() {
    // revision 2026-12-22, 4.4: opened when setup resolves signedOut, asked each tick
    let (f, s) = steam_world();
    let clock = Arc::new(TestClock::default());
    let a = steam_app(&f, &s).with_steam_clock(Box::new(SharedClock(clock.clone())));
    // never opened: a tick asks nothing (no reg query while idle)
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Closed);
    assert_eq!(s.0.lock().unwrap().asked_signed_in, 0);
    a.open_sign_in_watch();
    s.0.lock().unwrap().signed_in = Some(false);
    clock.sleep(Duration::from_secs(10));
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Waiting);
    s.0.lock().unwrap().signed_in = Some(true);
    clock.sleep(Duration::from_secs(10));
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Ready);
    clock.sleep(Duration::from_secs(10));
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Closed);
    assert_eq!(s.0.lock().unwrap().asked_signed_in, 2);
    // closed when Steam is gone, and 600 s after it was opened
    a.open_sign_in_watch();
    assert_eq!(a.steam_sign_in_tick(false), WatchStep::Closed);
    s.0.lock().unwrap().signed_in = Some(false);
    a.open_sign_in_watch();
    clock.sleep(Duration::from_secs(600));
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Closed);
    assert_eq!(s.0.lock().unwrap().asked_signed_in, 2);
    // a build without Steam: nothing to watch
    assert_eq!(app(&f).steam_sign_in_tick(true), WatchStep::Closed);
}

struct SharedClock(Arc<TestClock>);
impl Clock for SharedClock {
    fn now(&self) -> Duration {
        self.0.now()
    }
    fn sleep(&self, d: Duration) {
        self.0.sleep(d)
    }
}

#[test]
fn a_seen_sign_in_sticks_until_steam_is_gone() {
    // TA conformance slice 3, seam 8 a: the next tick must not fall back from ready to signedOut
    let (f, s) = steam_world();
    let clock = Arc::new(TestClock::default());
    let a = steam_app(&f, &s).with_steam_clock(Box::new(SharedClock(clock.clone())));
    assert!(!a.steam_signed_in_seen());
    a.open_sign_in_watch();
    s.0.lock().unwrap().signed_in = Some(true);
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Ready);
    assert!(a.steam_signed_in_seen());
    // the watch is closed: later ticks ask nothing and the sign-in stays known
    clock.sleep(Duration::from_secs(10));
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Closed);
    assert!(a.steam_signed_in_seen());
    assert_eq!(s.0.lock().unwrap().asked_signed_in, 1);
    // Steam's process gone: forgotten
    assert_eq!(a.steam_sign_in_tick(false), WatchStep::Closed);
    assert!(!a.steam_signed_in_seen());
    // a Play that got through the wait saw Steam ready
    let running = play(&a).unwrap().expect("running");
    assert!(a.steam_signed_in_seen());
    a.watch(running, |_| {});
}

#[test]
fn launch_game_refuses_a_steam_key_before_anything_runs() {
    // TA conformance slice 3, M4: a Steam game is played through Steam only
    let (f, s) = steam_world();
    let a = steam_app(&f, &s);
    for key in ["steam:570", "steam:abc", "steam:"] {
        let e = a
            .launch_game(key.into(), None)
            .err()
            .unwrap_or_else(|| panic!("{key} was launched"));
        assert!(e.contains("through Steam"), "{key}: {e}");
    }
    let w = f.0.lock().unwrap();
    assert!(w.spawned.is_empty() && w.native_spawned.is_empty());
    assert!(s.0.lock().unwrap().calls.is_empty());
}

#[test]
fn a_panic_in_the_wait_still_frees_the_playing_slot() {
    // TA conformance slice 3, S5
    let (f, s) = steam_world();
    s.0.lock().unwrap().panic_on_launch = true;
    let a = steam_app(&f, &s);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(&a)));
    assert!(r.is_err(), "the launch panicked");
    assert!(!a.steam_game_open(KEY));
    s.0.lock().unwrap().panic_on_launch = false;
    let running = play(&a)
        .expect("not busy: the slot was freed")
        .expect("running");
    a.watch(running, |_| {});
}

#[test]
fn an_error_after_the_launch_ran_is_other_and_forgets_the_open_game() {
    // TA conformance slice 3, S6: never `busy` for a failure of our own, and no key left behind
    let (f, s) = steam_world();
    s.0.lock().unwrap().poll_err = true;
    let a = steam_app(&f, &s);
    let e = play(&a).err().expect("the poll failed");
    assert_eq!(e.kind, IssueKind::Other);
    assert!(!a.steam_game_open(KEY));
    assert!(a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .is_some());
}

// ---- Tester round 1 on 61e1e1b (DEF-STEAM3-04 and the Tester's extra cases, adapted) ----

struct PanicSteam;
impl SteamHost for PanicSteam {
    fn status(&self) -> SteamStatus {
        SteamStatus {
            available: true,
            state: SteamState::Ready,
            games: 0,
        }
    }
    fn games(&self) -> Vec<SteamGame> {
        vec![dota()]
    }
    fn launch(
        &self,
        _game: &SteamGame,
        _stop: &AtomicBool,
        _log: &dyn Fn(&str),
    ) -> Result<Box<dyn GameProcess>, SteamIssue> {
        panic!("adapter bug while waiting for Steam")
    }
}

#[test]
fn a_panic_in_the_adapter_does_not_keep_the_lock_or_the_open_key() {
    let f = ready_world();
    let a = app(&f).with_steam(Box::new(PanicSteam));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(&a)));
    assert!(r.is_err());
    assert!(!a.stop_game(), "the slot is free");
    assert!(!a.steam_game_open(KEY));
    assert!(a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .is_some());
}

#[test]
fn the_quick_exit_boundary_reads_the_games_own_time() {
    for (ms, quick) in [
        (14_999u64, true),
        (15_000, false),
        (13_000, true),
        (17_000, false),
    ] {
        let (f, s) = steam_world();
        s.0.lock().unwrap().ran_for = Duration::from_millis(ms);
        let a = steam_app(&f, &s);
        let running = play(&a).unwrap().expect("running");
        let ended = a.watch(running, |_| {});
        assert_eq!(ended.quick_exit.is_some(), quick, "{ms} ms");
        if let Some(q) = ended.quick_exit {
            assert_eq!(q.game, KEY);
        }
    }
}

#[test]
fn bad_keys_never_reach_steam() {
    let (f, s) = steam_world();
    let a = steam_app(&f, &s);
    for k in [
        "steam:",
        "steam:0",
        "steam:01",
        "steam:570 ",
        "/roms/steam:570",
        "STEAM:570",
    ] {
        let e = a.play_steam_game(k, &|_| {}).err();
        assert_eq!(e.map(|e| e.kind), Some(IssueKind::Other), "{k}");
    }
    assert!(s.0.lock().unwrap().calls.is_empty());
}

// ---- r6: the seams folded into slice 1's and slice 2's use cases (TA conformance slice 3, 3 and 7) ----

#[test]
fn a_setup_that_ends_signed_out_opens_the_sign_in_watch_and_only_then() {
    // seam 7
    let (f, s) = steam_world();
    let a = steam_app(&f, &s);
    s.0.lock().unwrap().setup_state = Some(SteamState::Ready);
    a.setup_steam(&|_, _| {}).unwrap();
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Closed);
    assert_eq!(s.0.lock().unwrap().asked_signed_in, 0);
    s.0.lock().unwrap().setup_state = Some(SteamState::SignedOut);
    a.setup_steam(&|_, _| {}).unwrap();
    s.0.lock().unwrap().signed_in = Some(false);
    assert_eq!(a.steam_sign_in_tick(true), WatchStep::Waiting);
    assert_eq!(s.0.lock().unwrap().asked_signed_in, 1);
}

#[test]
fn the_supervisors_look_reports_ready_once_signed_in_and_it_stays_ready() {
    // seam 8 a and b: one look drives the watch; `ready` does not fall back to `signedOut`
    let (f, s) = steam_world();
    let a = steam_app(&f, &s);
    a.setup_steam(&|_, _| {}).unwrap();
    s.0.lock().unwrap().signed_in = Some(false);
    assert_eq!(a.steam_tick().map(|t| t.state), Some(SteamState::SignedOut));
    s.0.lock().unwrap().signed_in = Some(true);
    assert_eq!(a.steam_tick().map(|t| t.state), Some(SteamState::Ready));
    assert_eq!(a.steam_status().state, SteamState::Ready);
    assert_eq!(a.steam_tick(), None, "no change: still ready");
    let asked = s.0.lock().unwrap().asked_signed_in;
    assert_eq!(a.steam_tick(), None);
    assert_eq!(
        s.0.lock().unwrap().asked_signed_in,
        asked,
        "closed: no more checks"
    );
    // Steam's process gone: stopped, and the sign-in is forgotten
    s.0.lock().unwrap().steam_running = false;
    assert_eq!(a.steam_tick().map(|t| t.state), Some(SteamState::Stopped));
    assert!(!a.steam_signed_in_seen());
    s.0.lock().unwrap().steam_running = true;
    assert_eq!(a.steam_tick().map(|t| t.state), Some(SteamState::SignedOut));
}

#[test]
fn remove_steam_is_busy_while_a_steam_game_waits_or_runs() {
    // seam 9, INTERFACE-SPEC 2.8: the prefix the launch is probing is never deleted under it
    let (f, s) = steam_world();
    let go = Arc::new(AtomicBool::new(false));
    {
        let mut w = s.0.lock().unwrap();
        w.hold = Some(go.clone());
        w.ends_after_polls = None;
    }
    let a = Arc::new(steam_app(&f, &s));
    let player = {
        let a = a.clone();
        std::thread::spawn(move || play(&a))
    };
    while s.0.lock().unwrap().calls.is_empty() {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(a.steam_game_in_slot());
    assert_eq!(a.remove_steam().unwrap_err().kind, IssueKind::Busy);
    go.store(true, Ordering::SeqCst);
    let running = player.join().unwrap().unwrap().expect("running");
    assert_eq!(a.remove_steam().unwrap_err().kind, IssueKind::Busy);
    assert!(a.stop_game());
    a.watch(running, |_| {});
    assert!(!a.steam_game_in_slot());
    assert_eq!(a.remove_steam().unwrap(), 7);
    assert_eq!(s.0.lock().unwrap().removed, 1);
}

#[test]
fn a_console_game_in_the_slot_does_not_make_remove_steam_busy() {
    let (f, s) = steam_world();
    let a = steam_app(&f, &s);
    let console = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .expect("running");
    assert!(!a.steam_game_in_slot());
    assert_eq!(a.remove_steam().unwrap(), 7);
    a.wait_for_exit(console);
}

#[test]
fn uninstall_is_busy_for_the_game_that_is_open_and_not_for_another() {
    // seam 9 (slice 2's uninstall)
    let (f, s) = steam_world();
    {
        let mut w = s.0.lock().unwrap();
        w.ends_after_polls = None;
        let mut portal = dota();
        portal.app_id = 620;
        portal.name = "Portal 2".into();
        w.games.push(portal);
    }
    let a = steam_app(&f, &s);
    let running = play(&a).unwrap().expect("running");
    assert_eq!(
        a.steam_uninstall_game(KEY).unwrap_err().kind,
        IssueKind::Busy
    );
    a.steam_uninstall_game("steam:620").unwrap();
    assert!(a.stop_game());
    a.watch(running, |_| {});
    a.steam_uninstall_game(KEY).unwrap();
    assert_eq!(s.0.lock().unwrap().uninstalls, vec![620, 570]);
}

#[test]
fn uninstall_is_busy_while_steam_is_being_set_up_and_never_starts_steam() {
    // Tester slice 2 r4: like Open Steam, so steam.exe is never started mid-setup (T5d)
    let steam = super::FakeSteam::default();
    steam.0.lock().unwrap().hold = true;
    let a = Arc::new(super::steam_app(&steam));
    let runner = {
        let a = a.clone();
        std::thread::spawn(move || a.setup_steam(&|_, _| {}))
    };
    while steam.0.lock().unwrap().setup_calls == 0 {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(
        a.steam_uninstall_game("steam:620").unwrap_err().kind,
        IssueKind::Busy
    );
    assert_eq!(a.open_steam().unwrap_err().kind, IssueKind::Busy);
    steam.0.lock().unwrap().hold = false;
    runner.join().unwrap().unwrap();
    assert_eq!(steam.0.lock().unwrap().opened, 0);
}

#[test]
fn uninstall_and_open_steam_both_answer_not_set_up_on_an_incomplete_setup() {
    // Tester slice 2 r4 (T13): the two agree
    let (f, s) = steam_world();
    let a = steam_app(&f, &s);
    for state in [SteamState::Incomplete, SteamState::NotSetUp] {
        s.0.lock().unwrap().state = Some(state);
        assert_eq!(
            a.steam_uninstall_game(KEY).unwrap_err().kind,
            IssueKind::NotSetUp,
            "{state:?}"
        );
        assert_eq!(
            a.open_steam().unwrap_err().kind,
            IssueKind::NotSetUp,
            "{state:?}"
        );
    }
    assert!(s.0.lock().unwrap().uninstalls.is_empty());
}

#[test]
fn play_is_busy_while_steam_is_being_set_up() {
    let steam = super::FakeSteam::default();
    steam.0.lock().unwrap().hold = true;
    let a = Arc::new(super::steam_app(&steam));
    let runner = {
        let a = a.clone();
        std::thread::spawn(move || a.setup_steam(&|_, _| {}))
    };
    while steam.0.lock().unwrap().setup_calls == 0 {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(play(&a).err().unwrap().kind, IssueKind::Busy);
    steam.0.lock().unwrap().hold = false;
    runner.join().unwrap().unwrap();
    assert!(!a.stop_game());
}

// ---------- PLAY-LOCK-01: the overview says which game is starting or open ----------

/// Play on a thread, held in its wait for Steam; back once the launch is in that wait.
fn play_held(
    a: &Arc<App>,
    s: &FakeSteam,
) -> (
    Arc<AtomicBool>,
    std::thread::JoinHandle<Result<Option<vuretro_core::service::Running>, SteamIssue>>,
) {
    let release = Arc::new(AtomicBool::new(false));
    s.0.lock().unwrap().hold = Some(release.clone());
    let a = a.clone();
    let pressed = std::thread::spawn(move || play(&a));
    for _ in 0..500 {
        if !s.0.lock().unwrap().calls.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    (release, pressed)
}

#[test]
fn the_overview_tells_a_steam_game_that_is_awaited_from_one_that_is_open() {
    let (f, s) = steam_world();
    let a = Arc::new(steam_app(&f, &s));
    let (release, pressed) = play_held(&a, &s);
    assert_eq!(
        play_lock::playing(&a),
        serde_json::json!({"title": "Dota 2", "key": KEY, "open": false}),
        "it is starting"
    );
    release.store(true, Ordering::SeqCst);
    let running = pressed.join().unwrap().unwrap().expect("running");
    assert_eq!(
        play_lock::playing(&a),
        serde_json::json!({"title": "Dota 2", "key": KEY, "open": true})
    );
    a.watch(running, |_| {});
    assert!(play_lock::playing(&a).is_null(), "it ended");
}

#[test]
fn the_overview_names_no_game_after_a_steam_start_that_was_cancelled_or_failed() {
    let (f, s) = steam_world();
    let a = Arc::new(steam_app(&f, &s));
    let (_release, pressed) = play_held(&a, &s);
    assert_eq!(play_lock::playing(&a)["open"], false);
    assert!(a.stop_game());
    let e = pressed.join().unwrap().err().expect("cancelled");
    assert_eq!(e.kind, IssueKind::Cancelled);
    assert!(play_lock::playing(&a).is_null(), "cancelled");

    s.0.lock().unwrap().hold = None;
    s.0.lock().unwrap().launch_err = Some(SteamIssue::new(IssueKind::NotReady));
    assert!(play(&a).is_err());
    assert!(play_lock::playing(&a).is_null(), "failed");
}
