//! STEAM-1 slice 3, the machine side of Play, with a fake machine and a fake clock: no Wine, no
//! Steam, no process is started or signalled.

use super::*;
use std::sync::Mutex;
use std::time::Duration;
use vuretro_core::steam_play::{LINE_STEAM_LAUNCHING, LINE_STEAM_SIGN_IN, LINE_STEAM_STARTING};

const PREFIX: &str = "/data/native/steam/prefix";
const GAME_DIR: &str =
    "/data/native/steam/prefix/drive_c/Program Files (x86)/Steam/steamapps/common/dota 2 beta";
const STEAM_WIN: &str = r"C:\Program Files (x86)\Steam\steam.exe";
const HELPER_WIN: &str = r"C:\Program Files (x86)\Steam\bin\cef\cef.win7x64\steamwebhelper.exe";
const GAME_WIN: &str =
    r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta\game\bin\win64\dota2.exe";

fn p(pid: u32, cmd: &[&str], prefix: Option<&str>) -> ProcInfo {
    ProcInfo {
        pid,
        cmd: cmd.iter().map(|s| s.to_string()).collect(),
        environ: prefix
            .map(|x| vec!["HOME=/Users/me".to_string(), format!("WINEPREFIX={x}")])
            .unwrap_or_default(),
    }
}

fn kind_of(cmd: &[&str]) -> Kind {
    classify(
        &p(1, cmd, Some(PREFIX)),
        Path::new(PREFIX),
        Path::new(GAME_DIR),
    )
}

// ---- classification (tech design 4.2: both forms, any case) ----

#[test]
fn steam_its_ui_and_the_game_are_told_apart_in_both_path_forms() {
    assert_eq!(kind_of(&[STEAM_WIN]), Kind::Steam);
    assert_eq!(kind_of(&[STEAM_WIN, "-silent"]), Kind::Steam);
    assert_eq!(
        kind_of(&[r"c:\PROGRAM FILES (X86)\steam\Steam.EXE"]),
        Kind::Steam
    );
    assert_eq!(
        kind_of(&[&format!(
            "{PREFIX}/drive_c/Program Files (x86)/Steam/steam.exe"
        )]),
        Kind::Steam
    );
    assert_eq!(kind_of(&[HELPER_WIN, "--type=renderer"]), Kind::Helper);
    assert_eq!(kind_of(&[GAME_WIN]), Kind::Game);
    assert_eq!(kind_of(&[&GAME_WIN.to_uppercase()]), Kind::Game);
    assert_eq!(kind_of(&[&GAME_WIN.replace('\\', "/")]), Kind::Game);
    assert_eq!(
        kind_of(&[&format!("{GAME_DIR}/game/bin/win64/dota2.exe")]),
        Kind::Game
    );
    // a Wine loader with the program as its first argument
    assert_eq!(
        kind_of(&["/Applications/X/wine/bin/wine64-preloader", GAME_WIN]),
        Kind::Game
    );
    assert_eq!(
        kind_of(&[
            "/Users/me/vuretro/engines/sikarugir/bin/wine",
            GAME_WIN,
            "-dx11"
        ]),
        Kind::Game
    );
}

#[test]
fn only_what_is_inside_the_install_folder_is_the_game() {
    // a folder whose name only starts like the game's
    assert_eq!(
        kind_of(&[r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta tools\x.exe"]),
        Kind::Other
    );
    // the hand-off process is Steam, not the game
    assert_eq!(kind_of(&[STEAM_WIN, "-applaunch", "570"]), Kind::Steam);
    // the game's folder named as an argument of another program is not the game
    assert_eq!(
        kind_of(&[r"C:\windows\system32\explorer.exe", "/n", GAME_WIN]),
        Kind::Other
    );
    assert_eq!(kind_of(&[r"C:\windows\system32\services.exe"]), Kind::Other);
    assert_eq!(kind_of(&[]), Kind::Other);
}

#[test]
fn the_prefix_is_told_by_its_environment_and_another_wine_steam_is_not_ours() {
    let procs = vec![
        p(1, &[STEAM_WIN], Some(PREFIX)),
        p(
            2,
            &[STEAM_WIN],
            Some("/Users/me/Applications/Porting Kit/Steam/pfx"),
        ),
        p(3, &[GAME_WIN], Some(&format!("{PREFIX}/"))),
        p(4, &[STEAM_WIN], None),
        p(5, &["/bin/zsh"], Some(&format!("{PREFIX}-old"))),
    ];
    let ours: Vec<u32> = EnvPrefix
        .of_prefix(&procs, Path::new(PREFIX))
        .iter()
        .map(|p| p.pid)
        .collect();
    assert_eq!(ours, vec![1, 3]);
}

#[test]
fn the_fallback_needs_the_prefixs_wineserver_then_judges_by_command_line() {
    let mut procs = vec![p(1, &[STEAM_WIN], None), p(3, &[GAME_WIN], None)];
    assert!(ServerCommandLine
        .of_prefix(&procs, Path::new(PREFIX))
        .is_empty());
    // another prefix's server is not ours
    procs.push(p(
        8,
        &["/x/bin/wineserver", "--prefix=/Users/me/other/pfx/"],
        None,
    ));
    assert!(ServerCommandLine
        .of_prefix(&procs, Path::new(PREFIX))
        .is_empty());
    procs.push(p(9, &["/x/bin/wineserver", &format!("{PREFIX}/")], None));
    let ours: Vec<u32> = ServerCommandLine
        .of_prefix(&procs, Path::new(PREFIX))
        .iter()
        .map(|p| p.pid)
        .collect();
    assert!(ours.contains(&1) && ours.contains(&3), "{ours:?}");
}

// ---- signed in (tech design 4.2 step 2; RULE-WINE-29) ----

#[test]
fn active_user_is_compared_with_zero_and_nothing_else_comes_out() {
    let out = |v: &str| {
        format!(
            "\r\nHKEY_CURRENT_USER\\Software\\Valve\\Steam\\ActiveProcess\r\n    ActiveUser    REG_DWORD    {v}\r\n\r\n"
        )
    };
    assert_eq!(parse_active_user(&out("0x0")), Some(false));
    assert_eq!(parse_active_user(&out("0x00000000")), Some(false));
    assert_eq!(parse_active_user(&out("0xbc614e")), Some(true));
    assert_eq!(parse_active_user(&out("0x1")), Some(true));
    assert_eq!(
        parse_active_user("    activeuser    REG_DWORD    0x2a\n"),
        Some(true)
    );
    assert_eq!(parse_active_user(""), None);
    assert_eq!(
        parse_active_user(
            "ERROR: The system was unable to find the specified registry key or value.\n"
        ),
        None
    );
    assert_eq!(
        parse_active_user("    ActiveUser    REG_SZ    hello\n"),
        None
    );
    assert_eq!(parse_active_user("    pid    REG_DWORD    0x1f4\n"), None);
}

// ---- the fake machine ----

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

type ProcScript = Box<dyn Fn(f64) -> Vec<ProcInfo> + Send + Sync>;
type CanonScript = Box<dyn Fn(&Path) -> Option<PathBuf> + Send + Sync>;

struct FakeSys {
    clock: Arc<FakeClock>,
    procs: ProcScript,
    /// The `reg query` output by clock time.
    active: Box<dyn Fn(f64) -> Option<String> + Send + Sync>,
    calls: Mutex<Vec<String>>,
    notes: Mutex<Vec<String>>,
    /// What a path resolves to (links followed); by default itself.
    canon: CanonScript,
    /// PIDs that are gone (a SIGTERM ends a game process at once unless it is listed in `stubborn`).
    gone: Mutex<Vec<u32>>,
    stubborn: Vec<u32>,
    probes: Mutex<usize>,
}

impl FakeSys {
    fn new(clock: Arc<FakeClock>, procs: ProcScript) -> FakeSys {
        FakeSys {
            clock,
            procs,
            active: Box::new(|_| Some("    ActiveUser    REG_DWORD    0x1\n".into())),
            calls: Mutex::new(Vec::new()),
            notes: Mutex::new(Vec::new()),
            canon: Box::new(|p: &Path| Some(p.to_path_buf())),
            gone: Mutex::new(Vec::new()),
            stubborn: Vec::new(),
            probes: Mutex::new(0),
        }
    }
    fn t(&self) -> f64 {
        self.clock.now().as_secs_f64()
    }
}

impl PlaySys for FakeSys {
    fn processes(&self) -> Vec<ProcInfo> {
        *self.probes.lock().unwrap() += 1;
        let gone = self.gone.lock().unwrap().clone();
        (self.procs)(self.t())
            .into_iter()
            .filter(|p| !gone.contains(&p.pid))
            .collect()
    }
    fn start_steam(&self) -> Result<(), String> {
        self.calls.lock().unwrap().push("start -silent".into());
        Ok(())
    }
    fn applaunch(&self, app_id: u32) -> Result<(), String> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("-applaunch {app_id}"));
        Ok(())
    }
    fn active_user(&self) -> Option<String> {
        self.calls.lock().unwrap().push("reg query".into());
        (self.active)(self.t())
    }
    fn signal(&self, pid: u32, kill: bool) {
        self.calls.lock().unwrap().push(format!(
            "{} {pid}",
            if kill { "SIGKILL" } else { "SIGTERM" }
        ));
        if kill || !self.stubborn.contains(&pid) {
            self.gone.lock().unwrap().push(pid);
        }
    }
    fn note(&self, line: &str) {
        self.notes.lock().unwrap().push(line.to_string());
    }
    fn canonical(&self, path: &Path) -> Option<PathBuf> {
        (self.canon)(path)
    }
}

fn steam_procs() -> Vec<ProcInfo> {
    vec![
        p(100, &[STEAM_WIN, "-silent"], Some(PREFIX)),
        p(101, &[HELPER_WIN], Some(PREFIX)),
        p(102, &[r"C:\windows\system32\services.exe"], Some(PREFIX)),
    ]
}

fn game_proc(pid: u32) -> ProcInfo {
    p(pid, &[GAME_WIN], Some(PREFIX))
}

fn limits() -> PlayLimits {
    PlayLimits::default()
}

fn process(sys: Arc<FakeSys>, clock: Arc<FakeClock>, first_seen: f64) -> SteamGameProcess {
    SteamGameProcess::new(
        sys,
        Arc::new(EnvPrefix),
        clock,
        PathBuf::from(PREFIX),
        PathBuf::from(GAME_DIR),
        Duration::from_secs_f64(first_seen),
        &limits(),
    )
}

fn advance(clock: &FakeClock, secs: f64) {
    clock.sleep(Duration::from_secs_f64(secs));
}

// ---- following the game (tech design 6.3) ----

#[test]
fn the_game_is_followed_by_its_own_processes_and_its_time_is_its_own() {
    let clock = Arc::new(FakeClock::default());
    // the launcher process ended at once; the game runs from 0 s to 1200 s, with a 3 s gap
    // at 600 s where it re-executes itself
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = steam_procs();
            if t < 1200.0 && !(600.0..603.0).contains(&t) {
                v.push(game_proc(200));
            }
            v
        }),
    ));
    let mut g = process(sys.clone(), clock.clone(), 0.0);
    let mut end = None;
    for _ in 0..20_000 {
        advance(&clock, 0.1);
        if let Some(exit) = g.poll().unwrap() {
            end = Some((clock.now(), exit));
            break;
        }
    }
    let (at, exit) = end.expect("the game ended");
    assert!(exit.success && exit.code.is_none() && exit.detail.is_empty());
    let at = at.as_secs_f64();
    assert!((1204.0..=1208.0).contains(&at), "ended at {at}");
    // revision 2026-12-22 (D4): the first probe that saw none (1200 s) - the first that saw one (0)
    let ran = g.ran_for().unwrap().as_secs_f64();
    assert!((1200.0..1202.0).contains(&ran), "ran for {ran}");
    // one look every 2 s, not every poll
    let probes = *sys.probes.lock().unwrap();
    assert!((590..=610).contains(&probes), "{probes} looks");
    assert!(sys.calls.lock().unwrap().is_empty(), "nothing signalled");
}

#[test]
fn stop_ends_the_games_pids_only_and_never_steam() {
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(
        clock.clone(),
        Box::new(|_| {
            let mut v = steam_procs();
            v.push(game_proc(200));
            v.push(p(
                201,
                &[r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta\crash.exe"],
                Some(PREFIX),
            ));
            v
        }),
    );
    sys.stubborn = vec![201];
    let sys = Arc::new(sys);
    let mut g = process(sys.clone(), clock.clone(), 0.0);
    advance(&clock, 30.0);
    assert!(g.poll().unwrap().is_none());
    g.stop();
    let calls = sys.calls.lock().unwrap().clone();
    assert_eq!(
        calls,
        vec!["SIGTERM 200", "SIGTERM 201", "SIGKILL 201"],
        "SIGTERM to the game's processes, SIGKILL only to the one still there"
    );
    for c in &calls {
        assert!(!c.ends_with(" 100") && !c.ends_with(" 101") && !c.ends_with(" 102"));
        assert!(!c.contains("wineserver"));
    }
    // seen gone at the end of the stop: it has ended, and ran until then (D4)
    assert!(g.poll().unwrap().is_some());
    let ran = g.ran_for().unwrap().as_secs_f64();
    assert!((30.0..=33.2).contains(&ran), "ran for {ran}");
}

#[test]
fn the_sign_in_watch_checks_steam_and_the_sign_in_without_keeping_the_value() {
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(clock.clone(), Box::new(|_| steam_procs()));
    sys.active = Box::new(|_| Some("    ActiveUser    REG_DWORD    0x00bc614e\n".into()));
    let sys = Arc::new(sys);
    let a = adapter(sys.clone(), clock.clone());
    assert!(a.steam_running());
    assert_eq!(a.signed_in(), Some(true));
    let notes = format!("{:?}", sys.notes.lock().unwrap());
    assert!(!notes.contains("bc614e"), "{notes}");
    let none = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| Vec::new())));
    let b = adapter(none.clone(), clock);
    assert!(!b.steam_running());
}

// ---- the launch (tech design 6.2 3a-3e) ----

struct Source(Vec<PlayGame>);
impl PlaySource for Source {
    fn can_play(&self) -> Result<(), SteamIssue> {
        Ok(())
    }
    fn game(&self, app_id: u32) -> Option<PlayGame> {
        self.0.iter().find(|g| g.app_id == app_id).cloned()
    }
}

fn dota() -> PlayGame {
    PlayGame {
        app_id: 570,
        name: "Dota 2".into(),
        install_dir: PathBuf::from(GAME_DIR),
        playable: true,
    }
}

fn adapter(sys: Arc<FakeSys>, clock: Arc<FakeClock>) -> SteamPlayAdapter {
    SteamPlayAdapter::with_sys(Paths::new("/data"), sys, Box::new(Source(vec![dota()])))
        .with_clock(clock)
}

#[test]
fn play_starts_steam_waits_for_the_sign_in_and_follows_the_game() {
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = Vec::new();
            if t >= 4.0 {
                v.extend(steam_procs());
            }
            if t >= 70.0 {
                v.push(game_proc(200));
            }
            v
        }),
    );
    // the account's ID (a sentinel) once signed in at 40 s
    sys.active = Box::new(|t| {
        Some(format!(
            "    ActiveUser    REG_DWORD    {}\n",
            if t >= 40.0 { "0x00bc614e" } else { "0x0" }
        ))
    });
    let sys = Arc::new(sys);
    let a = adapter(sys.clone(), clock.clone());
    let lines = Mutex::new(Vec::new());
    let stop = AtomicBool::new(false);
    let g = a
        .launch(&dota(), &stop, &|l| {
            lines.lock().unwrap().push(l.to_string())
        })
        .expect("the game runs");
    assert_eq!(
        *lines.lock().unwrap(),
        vec![
            LINE_STEAM_STARTING,
            LINE_STEAM_SIGN_IN,
            LINE_STEAM_LAUNCHING
        ]
    );
    let calls = sys.calls.lock().unwrap().clone();
    assert_eq!(calls.first().map(String::as_str), Some("start -silent"));
    assert!(calls.contains(&"-applaunch 570".to_string()));
    assert_eq!(g.ran_for(), Some(Duration::ZERO));
    // the account's ID is in no line, note or answer
    let everything = format!(
        "{:?}{:?}{:?}",
        lines.lock().unwrap(),
        sys.notes.lock().unwrap(),
        calls
    );
    for needle in ["bc614e", "BC614E", "12345678"] {
        assert!(!everything.contains(needle), "{needle} leaked");
    }
}

#[test]
fn a_steam_that_is_ready_is_not_started_again() {
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = steam_procs();
            if t >= 6.0 {
                v.push(game_proc(200));
            }
            v
        }),
    ));
    let a = adapter(sys.clone(), clock);
    let stop = AtomicBool::new(false);
    assert!(a.launch(&dota(), &stop, &|_| {}).is_ok());
    let calls = sys.calls.lock().unwrap().clone();
    assert!(!calls.contains(&"start -silent".to_string()), "{calls:?}");
}

#[test]
fn failures_point_at_steams_log_and_hold_no_raw_line() {
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(clock.clone(), Box::new(|_| steam_procs()));
    sys.active = Box::new(|_| None);
    let sys = Arc::new(sys);
    let a = adapter(sys.clone(), clock);
    let stop = AtomicBool::new(false);
    let e = a.launch(&dota(), &stop, &|_| {}).err().expect("not ready");
    assert_eq!(e.kind, IssueKind::NotReady);
    assert_eq!(e.log.as_deref(), Some("/data/logs/steam.log"));
    // the log gets the app's own line saying what happened
    assert!(!sys.notes.lock().unwrap().is_empty());

    // the game never appears
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| steam_procs())));
    let a = adapter(sys, clock);
    let e = a.launch(&dota(), &stop, &|_| {}).err().expect("no game");
    assert_eq!(e.kind, IssueKind::GameDidNotStart);

    // stopped while waiting: cancelled, nothing to show
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| steam_procs())));
    let a = adapter(sys, clock);
    let stop = AtomicBool::new(true);
    let e = a.launch(&dota(), &stop, &|_| {}).err().expect("cancelled");
    assert_eq!(e.kind, IssueKind::Cancelled);
    assert_eq!(e.log, None);
}

#[test]
fn an_install_folder_that_leads_out_of_the_prefix_is_refused_before_anything_runs() {
    // Stop ends what runs under the install folder, so it must be inside the prefix once links and
    // `..` are resolved (TA conformance slice 2, seam on install_dir)
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(clock.clone(), Box::new(|_| steam_procs()));
    sys.canon = Box::new(|p: &Path| {
        let s = p.to_string_lossy();
        Some(if s.contains("linked") {
            PathBuf::from("/Users/me/Documents")
        } else {
            p.to_path_buf()
        })
    });
    let sys = Arc::new(sys);
    let a = adapter(sys.clone(), clock);
    let stop = AtomicBool::new(false);
    for dir in [
        format!("{PREFIX}/drive_c/Program Files (x86)/Steam/steamapps/common/linked"),
        "/Users/me/Documents".to_string(),
        format!("{PREFIX}/drive_c/../../../x"),
        format!("{PREFIX}/drive_c"),
    ] {
        let game = PlayGame {
            install_dir: PathBuf::from(&dir),
            ..dota()
        };
        let e = a.launch(&game, &stop, &|_| {}).err().expect(&dir);
        assert_eq!(e.kind, IssueKind::Other, "{dir}");
    }
    assert!(sys.calls.lock().unwrap().is_empty(), "nothing was started");
}

#[test]
fn a_build_without_slices_1_and_2_is_never_set_up() {
    let a = SteamPlayAdapter::with_sys(
        Paths::new("/data"),
        Arc::new(FakeSys::new(
            Arc::new(FakeClock::default()),
            Box::new(|_| Vec::new()),
        )),
        Box::new(PendingSource),
    );
    assert_eq!(a.can_play().unwrap_err().kind, IssueKind::NotSetUp);
    assert!(a.game(570).is_none());
    assert_eq!(prefix_of(&Paths::new("/data")), PathBuf::from(PREFIX));
}
