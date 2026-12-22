//! STEAM-1 slice 3: Play through Steam, with a fake Steam host and fake game processes (tech
//! design 10, row "Service"; spec section 10 item 6 and 7). No Wine, no Steam, no disk.

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use vuretro_core::steam_play::{Clock, IssueKind, PlayGame, SteamIssue, SteamPlayHost, WatchStep};

const KEY: &str = "steam:570";

/// What the fake Steam does and what was asked of it.
#[derive(Default)]
struct SteamWorld {
    /// What `can_play` answers (`None`: set up).
    not_playable: Option<IssueKind>,
    /// The games Steam has installed.
    games: Vec<PlayGame>,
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

impl SteamPlayHost for FakeSteam {
    fn steam_running(&self) -> bool {
        self.0.lock().unwrap().steam_running
    }
    fn signed_in(&self) -> Option<bool> {
        let mut w = self.0.lock().unwrap();
        w.asked_signed_in += 1;
        w.signed_in
    }
    fn can_play(&self) -> Result<(), SteamIssue> {
        match self.0.lock().unwrap().not_playable {
            Some(kind) => Err(SteamIssue::new(kind)),
            None => Ok(()),
        }
    }
    fn game(&self, app_id: u32) -> Option<PlayGame> {
        let w = self.0.lock().unwrap();
        w.games.iter().find(|g| g.app_id == app_id).cloned()
    }
    fn launch(
        &self,
        game: &PlayGame,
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

fn dota() -> PlayGame {
    PlayGame {
        app_id: 570,
        name: "Dota 2".into(),
        install_dir: PathBuf::from(
            "/data/native/steam/prefix/drive_c/Program Files (x86)/Steam/steamapps/common/dota 2 beta",
        ),
        playable: true,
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
    app(f).with_steam_play(Box::new(s.clone()))
}

fn play(a: &App) -> Result<Option<vuretro_core::service::Running>, SteamIssue> {
    let lines = Mutex::new(Vec::new());
    a.play_steam_game(KEY, &|l| lines.lock().unwrap().push(l.to_string()))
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
    s.0.lock().unwrap().games[0].playable = false;
    assert_eq!(play(&a).err().unwrap().kind, IssueKind::Busy);
    s.0.lock().unwrap().games[0].playable = true;
    // Steam not set up
    s.0.lock().unwrap().not_playable = Some(IssueKind::NotSetUp);
    assert_eq!(play(&a).err().unwrap().kind, IssueKind::NotSetUp);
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
impl SteamPlayHost for PanicSteam {
    fn can_play(&self) -> Result<(), SteamIssue> {
        Ok(())
    }
    fn game(&self, _app_id: u32) -> Option<PlayGame> {
        Some(dota())
    }
    fn launch(
        &self,
        _game: &PlayGame,
        _stop: &AtomicBool,
        _log: &dyn Fn(&str),
    ) -> Result<Box<dyn GameProcess>, SteamIssue> {
        panic!("adapter bug while waiting for Steam")
    }
}

#[test]
fn a_panic_in_the_adapter_does_not_keep_the_lock_or_the_open_key() {
    let f = ready_world();
    let a = app(&f).with_steam_play(Box::new(PanicSteam));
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
