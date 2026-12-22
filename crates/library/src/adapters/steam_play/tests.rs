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
        Some(Path::new(GAME_DIR)),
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
fn without_its_environment_only_a_unix_program_under_the_prefix_is_ours() {
    // TA conformance slice 3, M3: tied to our prefix only by positive evidence; the Windows form
    // looks the same in every prefix, so it alone never makes a process ours
    let procs = vec![
        p(
            1,
            &[&format!(
                "{PREFIX}/drive_c/Program Files (x86)/Steam/steam.exe"
            )],
            None,
        ),
        p(
            2,
            &[
                "/x/bin/wine64-preloader",
                &format!("{GAME_DIR}/game/bin/win64/dota2.exe"),
            ],
            None,
        ),
        p(3, &[STEAM_WIN], None),
        p(4, &[GAME_WIN], None),
        // our prefix's path as the tail of a longer one
        p(
            5,
            &[&format!(
                "/y{PREFIX}/drive_c/Program Files (x86)/Steam/steam.exe"
            )],
            None,
        ),
        // a sibling folder whose name only starts like the prefix
        p(
            6,
            &[&format!(
                "{PREFIX}-old/drive_c/Program Files (x86)/Steam/steam.exe"
            )],
            None,
        ),
        // the prefix named only as an argument of another program
        p(7, &["/x/bin/wineserver", &format!("{PREFIX}/")], None),
        p(8, &[STEAM_WIN], Some(PREFIX)),
        p(
            9,
            &[STEAM_WIN],
            Some("/Users/me/Applications/Porting Kit/Steam/pfx"),
        ),
    ];
    let ours: Vec<u32> = OurPrefix
        .of_prefix(&procs, Path::new(PREFIX))
        .iter()
        .map(|p| p.pid)
        .collect();
    assert_eq!(ours, vec![1, 2, 8]);
}

#[test]
fn another_prefixs_steam_and_game_in_windows_form_are_neither_steam_nor_the_game() {
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(|_| vec![p(300, &[STEAM_WIN], None), p(301, &[GAME_WIN], None)]),
    ));
    let a = adapter(sys.clone(), clock.clone());
    assert!(!a.steam_running());
    let mut g = SteamGameProcess::new(
        sys.clone(),
        Arc::new(OurPrefix),
        clock,
        PathBuf::from(PREFIX),
        PathBuf::from(GAME_DIR),
        Duration::ZERO,
        &limits(),
    );
    g.stop();
    assert!(sys.calls.lock().unwrap().is_empty(), "nothing signalled");
}

#[test]
fn steam_in_unix_form_with_no_game_is_steam() {
    // TA conformance slice 3, M1: the probe without a game must not take every program for it
    let steam_unix = format!("{PREFIX}/drive_c/Program Files (x86)/Steam/steam.exe");
    let helper_unix = format!(
        "{PREFIX}/drive_c/Program Files (x86)/Steam/bin/cef/cef.win7x64/steamwebhelper.exe"
    );
    let pr = p(1, &[&steam_unix], Some(PREFIX));
    assert_eq!(classify(&pr, Path::new(PREFIX), None), Kind::Steam);
    let ph = p(2, &[&helper_unix], Some(PREFIX));
    assert_eq!(classify(&ph, Path::new(PREFIX), None), Kind::Helper);
    let pg = p(
        3,
        &[&format!("{GAME_DIR}/game/bin/win64/dota2.exe")],
        Some(PREFIX),
    );
    assert_eq!(classify(&pg, Path::new(PREFIX), None), Kind::Other);
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(move |_| vec![p(100, &[&steam_unix, "-silent"], Some(PREFIX))]),
    ));
    let a = adapter(sys, clock);
    assert!(a.steam_running());
}

#[test]
fn only_a_named_wine_loader_hands_its_first_argument_on() {
    // TA conformance slice 3, S3: a game program whose name starts with "wine" is the program
    let own = r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta\winestarter.exe";
    assert_eq!(kind_of(&[own, STEAM_WIN]), Kind::Game);
    for loader in [
        "wine",
        "wine64",
        "wine-preloader",
        "wine64-preloader",
        "wineloader",
    ] {
        assert_eq!(
            kind_of(&[&format!("/opt/w/bin/{loader}"), GAME_WIN]),
            Kind::Game,
            "{loader}"
        );
    }
}

#[test]
fn processes_of_an_unknown_user_are_never_kept() {
    // TA conformance slice 3, M3: fail closed
    assert!(!real::keep_user(None::<&u32>, Some(&501)));
    assert!(!real::keep_user(None::<&u32>, None));
    assert!(real::keep_user(Some(&501u32), Some(&501)));
    assert!(!real::keep_user(Some(&501u32), Some(&502)));
    assert!(!real::keep_user(Some(&501u32), None));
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
    /// What `start_steam` answers instead of starting.
    start_err: Option<String>,
    /// The prefix's `dosdevices` links: letter and where each leads.
    drives: Vec<(char, PathBuf)>,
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
            start_err: None,
            drives: Vec::new(),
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
        match &self.start_err {
            Some(e) => Err(e.clone()),
            None => Ok(()),
        }
    }
    fn drive_links(&self, _prefix: &Path) -> Vec<(char, PathBuf)> {
        self.drives.clone()
    }
    fn processes_of(&self, pids: &[u32]) -> Vec<ProcInfo> {
        // a look at these PIDs only: not counted as a full look
        let gone = self.gone.lock().unwrap().clone();
        (self.procs)(self.t())
            .into_iter()
            .filter(|p| pids.contains(&p.pid) && !gone.contains(&p.pid))
            .collect()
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
    let before = *sys.probes.lock().unwrap();
    g.stop();
    // S1: during the 3 s grace only the signalled PIDs are looked at, not every process
    let full = *sys.probes.lock().unwrap() - before;
    assert!(full <= 2, "{full} full looks during Stop");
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
        // TA conformance slice 3, M2: Steam's own folders are never "the game"
        format!("{PREFIX}/drive_c/Program Files (x86)/Steam"),
        format!("{PREFIX}/drive_c/Program Files (x86)/Steam/steamapps/common"),
        format!("{PREFIX}/drive_c/Program Files (x86)"),
        format!("{PREFIX}/drive_c/windows"),
        format!("{PREFIX}/drive_c/Program Files (x86)/Steam/steamapps/x/dota 2 beta"),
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

#[test]
fn a_game_folder_of_any_case_under_steamapps_common_is_accepted() {
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = steam_procs();
            if t >= 4.0 {
                v.push(p(
                    200,
                    &[r"C:\Games\SteamLibrary\SteamApps\Common\Portal 2\portal2.exe"],
                    Some(PREFIX),
                ));
            }
            v
        }),
    ));
    let a = adapter(sys, clock);
    let game = PlayGame {
        install_dir: PathBuf::from(format!(
            "{PREFIX}/drive_c/Games/SteamLibrary/SteamApps/Common/Portal 2"
        )),
        ..dota()
    };
    let stop = AtomicBool::new(false);
    assert!(a.launch(&game, &stop, &|_| {}).is_ok());
}

#[test]
fn a_failed_start_or_hand_off_is_written_to_steams_log_not_shown() {
    // TA conformance slice 3, S4: the app's own error text goes to steam.log
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(clock.clone(), Box::new(|_| Vec::new()));
    sys.start_err = Some("spawn failed: dyld: Library not loaded".into());
    let sys = Arc::new(sys);
    let a = adapter(sys.clone(), clock);
    let stop = AtomicBool::new(false);
    let e = a.launch(&dota(), &stop, &|_| {}).err().expect("no Steam");
    assert_eq!(e.kind, IssueKind::SteamDidNotStart);
    let notes = sys.notes.lock().unwrap().join("\n");
    assert!(notes.contains("dyld: Library not loaded"), "{notes}");
    assert!(!format!("{e:?}").contains("dyld"));
}

#[cfg(unix)]
#[test]
fn the_active_user_query_is_read_in_memory_and_never_written_to_steams_log() {
    // TA conformance slice 3, seam 4: a stub program stands in for Wine (no Wine is run)
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let stub = dir.path().join("wine");
    std::fs::write(
        &stub,
        "#!/bin/sh\necho 'HKEY_CURRENT_USER\\Software\\Valve\\Steam\\ActiveProcess'\necho '    ActiveUser    REG_DWORD    0x00bc614e'\necho 'stub: a warning on stderr' >&2\n",
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let paths = Paths::new(dir.path().join("data"));
    let sys = Arc::new(RealPlaySys::new(paths.clone()).with_reg_query(stub.clone()));
    let a = SteamPlayAdapter::with_sys(paths.clone(), sys, Box::new(PendingSource));
    assert_eq!(a.signed_in(), Some(true));
    let log = std::fs::read_to_string(a.steam_log()).unwrap_or_default();
    assert!(!log.to_lowercase().contains("bc614e"), "{log}");
    assert!(
        log.contains("stub: a warning on stderr"),
        "errors go to the log: {log}"
    );

    // a query that hangs is ended at its bound and answers nothing
    let hang = dir.path().join("hang");
    std::fs::write(&hang, "#!/bin/sh\nsleep 30\n").unwrap();
    std::fs::set_permissions(&hang, std::fs::Permissions::from_mode(0o755)).unwrap();
    let sys = RealPlaySys::new(paths)
        .with_reg_query(hang)
        .with_reg_timeout(Duration::from_millis(300));
    let at = std::time::Instant::now();
    assert_eq!(sys.active_user(), None);
    assert!(at.elapsed() < Duration::from_secs(5), "{:?}", at.elapsed());
}

// ---- Tester round 1 on 61e1e1b (DEF-STEAM3-01..03; the Tester's extra cases, adapted) ----

fn signed_in_steam_sys(clock: Arc<FakeClock>, canon: CanonScript) -> Arc<FakeSys> {
    let mut sys = FakeSys::new(clock, Box::new(|_| steam_procs()));
    sys.canon = canon;
    Arc::new(sys)
}

#[test]
fn an_install_folder_above_or_linked_to_steam_never_makes_steam_the_game() {
    // DEF-STEAM3-01 (and TA M2)
    let cases: Vec<(String, CanonScript)> = vec![
        (
            format!("{PREFIX}/drive_c/Program Files (x86)"),
            Box::new(|p: &Path| Some(p.to_path_buf())),
        ),
        (
            format!("{PREFIX}/drive_c/Program Files (x86)/Steam"),
            Box::new(|p: &Path| Some(p.to_path_buf())),
        ),
        (
            format!("{PREFIX}/drive_c/Program Files (x86)/Steam/steamapps/common/linked"),
            Box::new(|p: &Path| {
                Some(if p.to_string_lossy().ends_with("linked") {
                    PathBuf::from(format!("{PREFIX}/drive_c/Program Files (x86)/Steam"))
                } else {
                    p.to_path_buf()
                })
            }),
        ),
        // `steamapps/common` linked to Steam's folder and an installdir `bin`: Steam's UI
        (
            format!("{PREFIX}/drive_c/Program Files (x86)/Steam/steamapps/common/bin"),
            Box::new(|p: &Path| {
                Some(if p.to_string_lossy().ends_with("common/bin") {
                    PathBuf::from(format!("{PREFIX}/drive_c/Program Files (x86)/Steam/bin"))
                } else {
                    p.to_path_buf()
                })
            }),
        ),
    ];
    for (dir, canon) in cases {
        let clock = Arc::new(FakeClock::default());
        let sys = signed_in_steam_sys(clock.clone(), canon);
        let a = adapter(sys.clone(), clock);
        let stop = AtomicBool::new(false);
        let game = PlayGame {
            install_dir: PathBuf::from(&dir),
            ..dota()
        };
        if let Ok(mut g) = a.launch(&game, &stop, &|_| {}) {
            g.stop();
            panic!("{dir}: accepted; calls {:?}", sys.calls.lock().unwrap());
        }
        assert!(
            !sys.calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.starts_with("SIG")),
            "{dir}"
        );
    }
}

#[test]
fn steam_and_its_ui_are_told_by_name_before_the_game_folder() {
    // DEF-STEAM3-01, case B: whatever the folder, steam.exe is Steam and its UI is its UI
    let dir = format!("{PREFIX}/drive_c/Program Files (x86)/Steam");
    let k = classify(
        &p(1, &[STEAM_WIN], Some(PREFIX)),
        Path::new(PREFIX),
        Some(Path::new(&dir)),
    );
    assert_eq!(k, Kind::Steam);
    let k = classify(
        &p(2, &[HELPER_WIN], Some(PREFIX)),
        Path::new(PREFIX),
        Some(Path::new(&dir)),
    );
    assert_eq!(k, Kind::Helper);
}

#[test]
fn a_game_on_another_drive_letter_inside_the_prefix_is_seen() {
    // DEF-STEAM3-02: every dosdevices drive that leads inside the prefix, as slice 2 lists them
    let prefix = Path::new(PREFIX);
    let drives = Drives::new(
        prefix,
        vec![
            ('c', prefix.join("drive_c")),
            ('d', prefix.join("drive_c/Games")),
            ('e', prefix.join("libs")),
        ],
    );
    let dir = prefix.join("drive_c/Games/steamapps/common/Hades");
    // D: leads to drive_c/Games, so D:\steamapps\common\Hades is the same folder as C:\Games\...
    for (pid, exe) in [
        (300, r"D:\steamapps\common\Hades\Hades.exe"),
        (301, r"C:\Games\steamapps\common\Hades\Hades.exe"),
    ] {
        let g = p(pid, &[exe], Some(PREFIX));
        assert_eq!(
            classify_in(&g, prefix, &drives, Some(&dir)),
            Kind::Game,
            "{exe}"
        );
    }
    for (pid, exe) in [
        (302, r"D:\Games\steamapps\common\Hades\Hades.exe"),
        (303, r"E:\steamapps\common\Hades\Hades.exe"),
    ] {
        let g = p(pid, &[exe], Some(PREFIX));
        assert_eq!(
            classify_in(&g, prefix, &drives, Some(&dir)),
            Kind::Other,
            "{exe}"
        );
    }
    let dir_e = prefix.join("libs/SteamLibrary/steamapps/common/Hades");
    let g = p(
        302,
        &[r"E:\SteamLibrary\steamapps\common\Hades\Hades.exe"],
        Some(PREFIX),
    );
    assert_eq!(classify_in(&g, prefix, &drives, Some(&dir_e)), Kind::Game);
    let g = p(
        303,
        &[&format!("{}/Hades.exe", dir_e.display())],
        Some(PREFIX),
    );
    assert_eq!(classify_in(&g, prefix, &drives, Some(&dir_e)), Kind::Game);
}

#[test]
fn play_follows_a_game_on_another_drive_and_ignores_drives_that_lead_out() {
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = steam_procs();
            if t >= 4.0 {
                v.push(p(
                    200,
                    &[r"E:\SteamLibrary\steamapps\common\Hades\Hades.exe"],
                    Some(PREFIX),
                ));
                // the same path on a drive that leads out of the prefix is not the game
                v.push(p(
                    201,
                    &[r"Z:\SteamLibrary\steamapps\common\Hades\Hades.exe"],
                    Some(PREFIX),
                ));
            }
            v
        }),
    );
    sys.drives = vec![
        ('c', PathBuf::from(format!("{PREFIX}/drive_c"))),
        ('e', PathBuf::from(format!("{PREFIX}/libs"))),
        ('z', PathBuf::from("/")),
    ];
    sys.stubborn = vec![];
    let sys = Arc::new(sys);
    let a = adapter(sys.clone(), clock);
    let game = PlayGame {
        install_dir: PathBuf::from(format!("{PREFIX}/libs/SteamLibrary/steamapps/common/Hades")),
        ..dota()
    };
    let stop = AtomicBool::new(false);
    let mut g = a.launch(&game, &stop, &|_| {}).expect("seen on E:");
    g.stop();
    let sig: Vec<String> = sys
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c.starts_with("SIG"))
        .cloned()
        .collect();
    assert_eq!(sig, vec!["SIGTERM 200"]);
}

#[test]
fn a_game_program_named_wine_something_is_the_game() {
    // DEF-STEAM3-03
    let exe = r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta\WineryTycoon.exe";
    assert_eq!(kind_of(&[exe]), Kind::Game);
}

#[test]
fn a_pid_that_is_no_longer_the_game_before_the_kill_is_not_killed() {
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = steam_procs();
            if t < 1.0 {
                v.push(game_proc(200));
            } else {
                v.push(p(200, &[r"C:\windows\system32\notepad.exe"], Some(PREFIX)));
            }
            v
        }),
    );
    sys.stubborn = vec![200];
    let sys = Arc::new(sys);
    let mut g = process(sys.clone(), clock.clone(), 0.0);
    g.stop();
    assert_eq!(*sys.calls.lock().unwrap(), vec!["SIGTERM 200"]);
}

#[test]
fn the_probe_runs_at_most_every_two_seconds_and_the_debounce_edges_hold() {
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(|_| {
            let mut v = steam_procs();
            v.push(game_proc(200));
            v
        }),
    ));
    let mut g = process(sys.clone(), clock.clone(), 0.0);
    for _ in 0..200 {
        advance(&clock, 0.1);
        assert!(g.poll().unwrap().is_none());
    }
    let n = *sys.probes.lock().unwrap();
    assert!(n <= 10, "{n} probes in 20 s");
    // a gap shorter than the debounce less one probe is never an end, whatever the probes' phase
    // (a 4.5 s gap can be seen as 6 s with looks every 2 s, so it is not used here)
    for (gap, ends) in [(2.5f64, false), (12.0, true)] {
        let clock = Arc::new(FakeClock::default());
        let sys = Arc::new(FakeSys::new(
            clock.clone(),
            Box::new(move |t| {
                let mut v = steam_procs();
                if !(10.0..10.0 + gap).contains(&t) {
                    v.push(game_proc(200));
                }
                v
            }),
        ));
        let mut g = process(sys, clock.clone(), 0.0);
        let mut ended = false;
        while clock.now().as_secs_f64() <= 25.0 {
            advance(&clock, 0.1);
            if g.poll().unwrap().is_some() {
                ended = true;
                break;
            }
        }
        assert_eq!(ended, ends, "gap {gap}");
        if ended {
            let r = g.ran_for().unwrap().as_secs_f64();
            assert!((r - 10.0).abs() < 2.0, "ran_for {r}");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_child_left_holding_the_output_does_not_stretch_the_sign_in_check() {
    // DEF-STEAM3-05 (TA S7): the query prints its answer, leaves a child with the pipe open and
    // exits; the answer must still come within the bound
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let stub = dir.path().join("wine");
    std::fs::write(
        &stub,
        "#!/bin/sh\necho '    ActiveUser    REG_DWORD    0x1'\nsleep 8 &\nexit 0\n",
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let sys = RealPlaySys::new(Paths::new(dir.path().join("data")))
        .with_reg_query(stub)
        .with_reg_timeout(Duration::from_millis(1500));
    let at = std::time::Instant::now();
    let _ = sys.active_user();
    let took = at.elapsed();
    assert!(took < Duration::from_millis(2500), "took {took:?}");
}
