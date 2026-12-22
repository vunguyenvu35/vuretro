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

/// Our prefix's Wine server directory (`stat` of the prefix as G-1 saw it: dev 16777233, inode
/// 40889451) and another prefix's.
const OUR_SERVER: &str = "/private/tmp/.wine-501/server-1000011-26fec6b";
const OTHER_SERVER: &str = "/private/tmp/.wine-501/server-1000011-77aa01";

fn our_server() -> ServerDir {
    ServerDir::new(501, 16_777_233, 40_889_451)
}

thread_local! {
    /// The file-backed memory regions of each fake PID (the region pass), and how many region
    /// calls were made.
    static MAPS: std::cell::RefCell<std::collections::HashMap<u32, Vec<PathBuf>>> =
        Default::default();
    static REGION_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The fake region walk: one call per region, the bounds of the real one, stops at the first hit.
fn fake_regions(pid: u32, hit: &dyn Fn(&Path) -> bool) -> WalkEnd {
    let maps = MAPS.with(|m| m.borrow().get(&pid).cloned());
    let Some(maps) = maps else {
        REGION_CALLS.with(|c| c.set(c.get() + 1));
        return WalkEnd::Failed;
    };
    for (i, path) in maps.iter().enumerate() {
        REGION_CALLS.with(|c| c.set(c.get() + 1));
        if i as u32 >= REGION_MAX_CALLS {
            return WalkEnd::CallBound;
        }
        if hit(path) {
            return WalkEnd::Hit;
        }
    }
    WalkEnd::Ended
}

fn region_calls() -> usize {
    REGION_CALLS.with(|c| c.get())
}

thread_local! {
    /// What each fake PID holds open: our server directory, another prefix's, or nothing readable.
    static HOLDS: std::cell::RefCell<std::collections::HashMap<u32, Option<Vec<PathBuf>>>> =
        Default::default();
}

/// A process; `prefix` says which Wine server it holds open: ours (`PREFIX`, with or without a
/// trailing `/`), another prefix's (any other value), or none that can be read (`None`).
fn p(pid: u32, cmd: &[&str], prefix: Option<&str>) -> ProcInfo {
    let holds = prefix.map(|x| {
        let server = if x.trim_end_matches('/') == PREFIX {
            OUR_SERVER
        } else {
            OTHER_SERVER
        };
        vec![
            PathBuf::from("/dev/null"),
            PathBuf::from(format!("{server}/tmpmap-1f44cb01")),
        ]
    });
    HOLDS.with(|h| h.borrow_mut().insert(pid, holds));
    ProcInfo {
        pid,
        cmd: cmd.iter().map(|s| s.to_string()).collect(),
        start_time: 0,
    }
}

fn kind_of(cmd: &[&str]) -> Kind {
    classify(
        &p(1, cmd, Some(PREFIX)),
        &Drives::c_only(Path::new(PREFIX)),
        Some(Path::new(GAME_DIR)),
    )
}

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

// ---- which processes, and what each is (ADR-011 T1; tech design revision G-1 B2) ----

#[test]
fn only_a_program_given_in_windows_form_is_a_candidate() {
    for yes in [
        &[STEAM_WIN][..],
        &[r"C:\Program Files (x86)\Steam\steam.exe "],
        &[r#""C:\Program Files (x86)\Steam\steam.exe" -silent"#],
        &[r"z:\x\a.exe"],
    ] {
        assert!(is_candidate(&args(yes)), "{yes:?}");
    }
    for no in [
        &["/Users/me/Library/Application Support/dev.vuvn.vuretro/native/engines/sikarugir-10.0/wswine.bundle/bin/wineserver"][..],
        &["/opt/w/bin/wine64-preloader", GAME_WIN],
        &["wineserver"],
        &[r"C:Program Files\a.exe"],
        &[r"\\server\share\a.exe"],
        &[""],
        &[],
    ] {
        assert!(!is_candidate(&args(no)), "{no:?}");
    }
}

#[test]
fn the_program_is_the_first_argument_up_to_its_exe_in_either_shape() {
    let prog = |v: &[&str]| program_of(&args(v));
    // split arguments, or the whole Windows command line as one string (both shapes, G-1 open)
    assert_eq!(prog(&[STEAM_WIN, "-silent"]).as_deref(), Some(STEAM_WIN));
    assert_eq!(
        prog(&[&format!("{STEAM_WIN} -silent")]).as_deref(),
        Some(STEAM_WIN)
    );
    assert_eq!(
        prog(&[&format!("{STEAM_WIN} ")]).as_deref(),
        Some(STEAM_WIN)
    );
    assert_eq!(
        prog(&[&format!("\"{STEAM_WIN}\" -silent")]).as_deref(),
        Some(STEAM_WIN)
    );
    assert_eq!(
        prog(&[r"C:\Games\x.EXE -a"]).as_deref(),
        Some(r"C:\Games\x.EXE")
    );
    // an `.exe` inside a folder name is not the end of the program
    assert_eq!(
        prog(&[r"C:\Games\a.exe.d\b.exe -x c.exe"]).as_deref(),
        Some(r"C:\Games\a.exe.d\b.exe")
    );
    assert_eq!(prog(&[r"C:\Games\readme.txt"]), None);
    assert_eq!(prog(&[]), None);
}

#[test]
fn the_server_directory_is_named_from_the_prefixs_device_and_inode() {
    let s = our_server();
    assert_eq!(s.uid_dir(), ".wine-501");
    assert_eq!(s.server(), "server-1000011-26fec6b");
    assert_eq!(ServerDir::new(0, 0, 1).server(), "server-0-1");
}

#[test]
fn a_process_is_ours_only_when_it_holds_our_server_directory_by_components() {
    let s = our_server();
    let held = |v: &[&str]| s.held_by(&v.iter().map(PathBuf::from).collect::<Vec<_>>());
    assert!(held(&[&format!("{OUR_SERVER}/tmpmap-1f44cb01")]));
    assert!(held(&["/tmp/.wine-501/server-1000011-26fec6b/socket"]));
    assert!(held(&[OUR_SERVER]));
    // another base folder still works: the two components are what count
    assert!(held(&[
        "/var/folders/9n/x/T/.wine-501/server-1000011-26fec6b/msync"
    ]));
    for not in [
        format!("{OTHER_SERVER}/tmpmap-1"),
        "/tmp/.wine-502/server-1000011-26fec6b/tmpmap-1".into(),
        "/tmp/.wine-501/server-1000011-26fec6bb/tmpmap-1".into(),
        "/tmp/.wine-501/xserver-1000011-26fec6b/tmpmap-1".into(),
        "/tmp/x.wine-501/server-1000011-26fec6b/tmpmap-1".into(),
        "/tmp/server-1000011-26fec6b/.wine-501/tmpmap-1".into(),
        "/tmp/.wine-501/other/server-1000011-26fec6b".into(),
        "/dev/null".into(),
    ] {
        assert!(!held(&[&not]), "{not}");
    }
    assert!(!held(&[]));
}

/// Ties `procs` with descriptors from `HOLDS`, counting the descriptor reads.
fn tie_with(tie: &Tie, procs: &[ProcInfo], now: u64, reads: &std::cell::Cell<usize>) -> Vec<u32> {
    let server = our_server();
    tie.ours(
        procs,
        Some(&server),
        &|pid| {
            reads.set(reads.get() + 1);
            HOLDS.with(|h| h.borrow().get(&pid).cloned().flatten())
        },
        true,
        now,
    )
    .iter()
    .map(|p| p.pid)
    .collect()
}

#[test]
fn ours_are_the_candidates_that_hold_our_server_and_any_failure_is_not_ours() {
    let procs = vec![
        p(1, &[STEAM_WIN], Some(PREFIX)),
        // another app's Steam and game: the same Windows paths, another server
        p(
            2,
            &[STEAM_WIN],
            Some("/Users/me/Applications/Porting Kit/Steam/pfx"),
        ),
        p(3, &[GAME_WIN], Some(&format!("{PREFIX}/"))),
        // descriptors that cannot be read: fail closed
        p(4, &[STEAM_WIN], None),
        // Mac programs are never candidates, so never scanned
        p(5, &["/bin/zsh"], Some(PREFIX)),
        p(6, &["/x/bin/wineserver", "-p0"], Some(PREFIX)),
    ];
    let tie = Tie::default();
    let reads = std::cell::Cell::new(0);
    assert_eq!(tie_with(&tie, &procs, 100, &reads), vec![1, 3]);
    assert_eq!(reads.get(), 4, "only the four Wine programs are scanned");
    // no server directory (the prefix cannot be read): nothing is ours
    let none = tie.ours(&procs, None, &|_| None, true, 100);
    assert!(none.is_empty());
}

#[test]
fn a_verdict_is_kept_per_pid_start_time_and_server_until_the_pid_is_gone() {
    let tie = Tie::default();
    let reads = std::cell::Cell::new(0);
    let mut procs = vec![
        p(1, &[STEAM_WIN], Some(PREFIX)),
        p(2, &[STEAM_WIN], Some("/other/pfx")),
    ];
    assert_eq!(tie_with(&tie, &procs, 100, &reads), vec![1]);
    assert_eq!(reads.get(), 2);
    // the next probe scans nothing new
    assert_eq!(tie_with(&tie, &procs, 102, &reads), vec![1]);
    assert_eq!(reads.get(), 2);
    // the same PID with another start time is another process: scanned again
    procs[0].start_time = 50;
    assert_eq!(tie_with(&tie, &procs, 104, &reads), vec![1]);
    assert_eq!(reads.get(), 3);
    // a PID that went away is forgotten; when it comes back it is scanned
    assert_eq!(tie_with(&tie, &procs[1..], 106, &reads), Vec::<u32>::new());
    assert_eq!(tie_with(&tie, &procs, 108, &reads), vec![1]);
    assert_eq!(reads.get(), 4);
    // another server name (the prefix was made again): every verdict is new
    let server = ServerDir::new(501, 16_777_233, 1);
    let r = tie.ours(
        &procs,
        Some(&server),
        &|_| {
            reads.set(reads.get() + 1);
            None
        },
        true,
        110,
    );
    assert!(r.is_empty());
    assert_eq!(reads.get(), 6);
}

#[test]
fn a_process_too_young_to_have_reached_its_server_is_asked_again() {
    // a Wine process may not hold its server's files in its first moments: "not ours" is kept
    // only for a process that has run a few seconds
    let tie = Tie::default();
    let reads = std::cell::Cell::new(0);
    let mut young = p(7, &[GAME_WIN], None);
    young.start_time = 100;
    assert!(tie_with(&tie, std::slice::from_ref(&young), 101, &reads).is_empty());
    HOLDS.with(|h| {
        h.borrow_mut().insert(
            7,
            Some(vec![PathBuf::from(format!("{OUR_SERVER}/tmpmap-2"))]),
        )
    });
    assert_eq!(
        tie_with(&tie, std::slice::from_ref(&young), 103, &reads),
        vec![7]
    );
    // an old process that is not ours is not asked again
    let mut old = p(8, &[GAME_WIN], Some("/other/pfx"));
    old.start_time = 10;
    let before = reads.get();
    tie_with(&tie, std::slice::from_ref(&old), 103, &reads);
    tie_with(&tie, std::slice::from_ref(&old), 105, &reads);
    assert_eq!(reads.get(), before + 1);
}

#[test]
fn steam_its_ui_and_the_game_are_told_apart_by_the_program_only() {
    assert_eq!(kind_of(&[STEAM_WIN]), Kind::Steam);
    assert_eq!(kind_of(&[STEAM_WIN, "-silent"]), Kind::Steam);
    assert_eq!(kind_of(&[&format!("{STEAM_WIN} -silent")]), Kind::Steam);
    assert_eq!(
        kind_of(&[r"c:\PROGRAM FILES (X86)\steam\Steam.EXE"]),
        Kind::Steam
    );
    assert_eq!(kind_of(&[HELPER_WIN, "--type=renderer"]), Kind::Helper);
    assert_eq!(
        kind_of(&[&format!("{HELPER_WIN} --type=renderer --lang=en-US")]),
        Kind::Helper
    );
    assert_eq!(kind_of(&[GAME_WIN]), Kind::Game);
    assert_eq!(kind_of(&[&GAME_WIN.to_uppercase()]), Kind::Game);
    assert_eq!(kind_of(&[&format!("{GAME_WIN} -dx11 ")]), Kind::Game);
    assert_eq!(kind_of(&[&format!("\"{GAME_WIN}\" -dx11")]), Kind::Game);
}

#[test]
fn the_rows_seen_at_g1_are_classified_by_their_program() {
    // RULE-WINE-40/41 (G-1, Spacewar 480); both shapes of the command line
    let dir = Path::new(PREFIX).join("drive_c/Program Files (x86)/Steam/steamapps/common/Spacewar");
    let drives = Drives::c_only(Path::new(PREFIX));
    let kind = |cmd: &str| {
        let one = classify(&p(1, &[cmd], Some(PREFIX)), &drives, Some(&dir));
        let split: Vec<&str> = cmd.split(' ').collect();
        let joined_first = split
            .iter()
            .position(|a| a.to_lowercase().ends_with(".exe"))
            .map(|i| split[..=i].join(" "));
        if let Some(first) = joined_first {
            let mut v = vec![first.as_str()];
            v.extend(
                split[split
                    .iter()
                    .position(|a| a.to_lowercase().ends_with(".exe"))
                    .unwrap()
                    + 1..]
                    .iter(),
            );
            assert_eq!(
                classify(&p(1, &v, Some(PREFIX)), &drives, Some(&dir)),
                one,
                "{cmd}"
            );
        }
        one
    };
    assert_eq!(
        kind(
            r"C:\Program Files (x86)\Steam\bin\SteamService.exe /installscript C:\Program Files (x86)\Steam\steamapps\common\Spacewar\runasadmin.vdf 480"
        ),
        Kind::Other
    );
    assert_eq!(
        kind(
            r"C:\Program Files (x86)\Steam\gameoverlayui64.exe -pid 404 -steampid 32 -manuallyclearframes 0 -gameid 480 "
        ),
        Kind::Other
    );
    // the program's case differs from the file on disk (SteamworksExample.exe)
    assert_eq!(
        kind(r"C:\Program Files (x86)\Steam\steamapps\common\Spacewar\SteamWorksExample.exe "),
        Kind::Game
    );
    assert_eq!(
        kind(r"C:\Program Files (x86)\Common Files\Steam\steamservice.exe /RunAsService "),
        Kind::Other
    );
    assert_eq!(
        kind(
            r"C:\Program Files (x86)\Steam\bin\cef\cef.win64\steamwebhelper.exe -nocrashdialog -lang=en_US -steampid=32"
        ),
        Kind::Helper
    );
    assert_eq!(
        kind(r"C:\Program Files (x86)\Steam\steam.exe "),
        Kind::Steam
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
fn another_prefixs_steam_and_game_in_windows_form_are_neither_steam_nor_the_game() {
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(|_| {
            vec![
                p(
                    300,
                    &[STEAM_WIN],
                    Some("/Users/me/Applications/Porting Kit/Steam/pfx"),
                ),
                p(
                    301,
                    &[GAME_WIN],
                    Some("/Users/me/Applications/Porting Kit/Steam/pfx"),
                ),
                p(302, &[GAME_WIN], None),
            ]
        }),
    ));
    let a = adapter(sys.clone(), clock.clone());
    assert!(!a.steam_running());
    let mut g = process(sys.clone(), clock, 0.0);
    g.stop();
    assert!(sys.calls.lock().unwrap().is_empty(), "nothing signalled");
}

#[test]
fn the_steam_alone_probe_ties_steam_and_takes_nothing_for_the_game() {
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| steam_procs())));
    let a = adapter(sys.clone(), clock);
    assert!(a.steam_running());
    let drives = Drives::c_only(Path::new(PREFIX));
    assert_eq!(
        classify(&p(3, &[GAME_WIN], Some(PREFIX)), &drives, None),
        Kind::Other
    );
    // the server directory is worked out again at each probe (one stat each)
    assert!(a.steam_running());
    assert_eq!(*sys.server_reads.lock().unwrap(), 2);
}

#[test]
fn a_game_program_whose_name_starts_with_wine_is_the_game() {
    let own = r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta\winestarter.exe";
    assert_eq!(kind_of(&[own, STEAM_WIN]), Kind::Game);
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
    /// How often the server directory was worked out (one `stat` each).
    server_reads: Mutex<usize>,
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
            server_reads: Mutex::new(0),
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
    fn server_dir(&self, prefix: &Path) -> Option<ServerDir> {
        *self.server_reads.lock().unwrap() += 1;
        (prefix == Path::new(PREFIX)).then(our_server)
    }
    fn descriptor_paths(&self, pid: u32) -> Option<Vec<PathBuf>> {
        HOLDS.with(|h| h.borrow().get(&pid).cloned().flatten())
    }
    fn region_walk(&self, pid: u32, hit: &dyn Fn(&Path) -> bool) -> WalkEnd {
        fake_regions(pid, hit)
    }
    fn now_secs(&self) -> u64 {
        self.clock.now().as_secs()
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
        Arc::new(Tie::default()),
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
        &Drives::c_only(Path::new(PREFIX)),
        Some(Path::new(&dir)),
    );
    assert_eq!(k, Kind::Steam);
    let k = classify(
        &p(2, &[HELPER_WIN], Some(PREFIX)),
        &Drives::c_only(Path::new(PREFIX)),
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
        assert_eq!(classify(&g, &drives, Some(&dir)), Kind::Game, "{exe}");
    }
    for (pid, exe) in [
        (302, r"D:\Games\steamapps\common\Hades\Hades.exe"),
        (303, r"E:\steamapps\common\Hades\Hades.exe"),
    ] {
        let g = p(pid, &[exe], Some(PREFIX));
        assert_eq!(classify(&g, &drives, Some(&dir)), Kind::Other, "{exe}");
    }
    let dir_e = prefix.join("libs/SteamLibrary/steamapps/common/Hades");
    let g = p(
        302,
        &[r"E:\SteamLibrary\steamapps\common\Hades\Hades.exe"],
        Some(PREFIX),
    );
    assert_eq!(classify(&g, &drives, Some(&dir_e)), Kind::Game);
    // ADR-011: Wine shows the Windows form only; a Unix-form program is not the game
    let g = p(
        303,
        &[&format!("{}/Hades.exe", dir_e.display())],
        Some(PREFIX),
    );
    assert_eq!(classify(&g, &drives, Some(&dir_e)), Kind::Other);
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

// ---- ADR-011 T1: Stop re-ties, the probe is timed, and the real machine (read-only) ----

#[test]
fn stop_re_ties_a_pid_before_the_kill_and_spares_another_prefixs_process() {
    // the game's PID is reused before SIGKILL by another prefix's copy of the same game
    let clock = Arc::new(FakeClock::default());
    let mut sys = FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = steam_procs();
            if t < 1.0 {
                v.push(game_proc(200));
            } else {
                let mut other = p(200, &[GAME_WIN], Some("/Users/me/Applications/Whisky/pfx"));
                other.start_time = 1;
                v.push(other);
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
fn the_follow_writes_how_long_its_probes_took_without_paths_or_values() {
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = steam_procs();
            if t < 10.0 {
                v.push(game_proc(200));
            }
            v
        }),
    ));
    let mut g = process(sys.clone(), clock.clone(), 0.0);
    while g.poll().unwrap().is_none() {
        advance(&clock, 0.1);
    }
    let notes = sys.notes.lock().unwrap().clone();
    let line = notes
        .iter()
        .find(|l| l.contains("probe"))
        .unwrap_or_else(|| panic!("no probe line in {notes:?}"));
    assert!(line.contains(" ms"), "{line}");
    assert!(!line.contains('/') && !line.contains('\\'), "{line}");
}

/// The real machine, read-only (ADR-011 validation): how long one probe of this Mac's processes
/// takes with a fresh tie (every Wine program scanned) and with a warm one. Run by hand:
/// `cargo test -p vuretro-library real_probe_timing -- --ignored --nocapture`.
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn real_probe_timing() {
    // the G-1 prefix's server when it is there (read-only), so a running Steam is tied with the
    // region pass; otherwise the fake prefix (nothing tied)
    let home = std::env::var("HOME").unwrap();
    let g1 = PathBuf::from(home)
        .join("Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir");
    let sys = RealPlaySys::new(Paths::new(
        std::env::temp_dir().join("vuretro-g1-read-only"),
    ));
    let prefix = if g1.is_dir() {
        g1
    } else {
        PathBuf::from(PREFIX)
    };
    let tie = Tie::default();
    for round in ["cold", "warm"] {
        let at = std::time::Instant::now();
        let procs = sys.processes();
        let ours = tied(&sys, &tie, &prefix, &procs, true);
        println!(
            "{round}: {} processes, {} tied, {:?}; regions {:?}",
            procs.len(),
            ours.len(),
            at.elapsed(),
            tie.region_stats()
        );
    }
}

/// The G-1 test prefix, read-only (ADR-011 brief item 9): when its Steam runs, every one of its
/// Wine processes holds the prefix's server directory, read through `proc_pidinfo`. Nothing is
/// started, stopped or signalled, and no file of the prefix is opened (only `stat` of its folder).
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn real_tie_on_the_g1_prefix() {
    let home = std::env::var("HOME").unwrap();
    let prefix = PathBuf::from(home)
        .join("Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir");
    let dir = tempfile::tempdir().unwrap();
    let sys = RealPlaySys::new(Paths::new(dir.path()));
    let server = sys.server_dir(&prefix).expect("the G-1 prefix");
    println!("server directory: {}/{}", server.uid_dir(), server.server());
    let procs = sys.processes();
    let wine: Vec<&ProcInfo> = procs.iter().filter(|p| is_candidate(&p.cmd)).collect();
    let tie = Tie::default();
    let at = std::time::Instant::now();
    let ours = tie.ours(
        &procs,
        Some(&server),
        &|pid| sys.descriptor_paths(pid),
        true,
        sys.now_secs(),
    );
    println!(
        "{} Wine programs, {} tied, scan {:?}",
        wine.len(),
        ours.len(),
        at.elapsed()
    );
    let drives = Drives::c_only(&prefix);
    for p in &ours {
        println!("  {} {:?}", p.pid, classify(p, &drives, None));
    }
    assert!(
        ours.iter()
            .any(|p| classify(p, &drives, None) == Kind::Steam),
        "steam.exe tied"
    );
    let at = std::time::Instant::now();
    let again = tie.ours(
        &procs,
        Some(&server),
        &|pid| sys.descriptor_paths(pid),
        true,
        sys.now_secs(),
    );
    println!("warm: {} tied, {:?}", again.len(), at.elapsed());
}

/// The descriptor reader against this test's own process (macOS, read-only): a file held open in
/// a folder named like a Wine server directory is listed with its path, so the tie can see it.
#[cfg(target_os = "macos")]
#[test]
fn the_descriptor_reader_lists_a_file_this_process_holds_open() {
    let dir = tempfile::tempdir().unwrap();
    let server = dir.path().join(".wine-501").join("server-1000011-26fec6b");
    std::fs::create_dir_all(&server).unwrap();
    let file = server.join("tmpmap-1f44cb01");
    let held = std::fs::File::create(&file).unwrap();
    let sys = RealPlaySys::new(Paths::new(dir.path().join("data")));
    let paths = sys
        .descriptor_paths(std::process::id())
        .expect("this process's descriptors");
    let real = std::fs::canonicalize(&file).unwrap();
    assert!(
        paths.contains(&real),
        "{real:?} not in {} paths",
        paths.len()
    );
    assert!(our_server().held_by(&paths));
    drop(held);
    // a PID that does not exist: not readable, so not ours
    assert_eq!(sys.descriptor_paths(u32::MAX - 1), None);
    // the server directory of a folder is its device and inode in hex
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::metadata(dir.path()).unwrap();
    let s = sys.server_dir(dir.path()).unwrap();
    assert_eq!(
        s.server(),
        format!("server-{:x}-{:x}", meta.dev(), meta.ino())
    );
    assert!(s.uid_dir().starts_with(".wine-"));
}

// ---- r5: the mapped-region pass (TA r4 addendum, ruling 1; tech design G-1 B2 item 2) ----

fn tie_with_regions(tie: &Tie, procs: &[ProcInfo], now: u64) -> Vec<u32> {
    let server = our_server();
    tie.ours_with_regions(
        procs,
        Some(&server),
        &|pid| HOLDS.with(|h| h.borrow().get(&pid).cloned().flatten()),
        &fake_regions,
        true,
        now,
    )
    .iter()
    .map(|p| p.pid)
    .collect()
}

/// A Wine process that holds its server files only as mappings (the storage-service webhelper).
fn mapping_only(pid: u32, cmd: &[&str], server: &str, regions_before: usize) -> ProcInfo {
    let pr = p(pid, cmd, None);
    HOLDS.with(|h| {
        h.borrow_mut()
            .insert(pid, Some(vec![PathBuf::from("/dev/null")]))
    });
    let mut maps: Vec<PathBuf> = (0..regions_before)
        .map(|i| PathBuf::from(format!("/usr/lib/lib{i}.dylib")))
        .collect();
    maps.push(PathBuf::from(format!("{server}/tmpmap-99c6590f")));
    MAPS.with(|m| m.borrow_mut().insert(pid, maps));
    pr
}

#[test]
fn a_process_that_only_maps_its_server_files_is_tied_by_the_region_pass() {
    let storage = r"C:\Program Files (x86)\Steam\bin\cef\cef.win64\steamwebhelper.exe --type=utility --utility-sub-type=storage.mojom.StorageService";
    let procs = vec![
        mapping_only(11, &[storage], OUR_SERVER, 30),
        // another prefix's mapping-only service: not ours
        mapping_only(12, &[r"C:\windows\system32\services.exe"], OTHER_SERVER, 3),
    ];
    let tie = Tie::default();
    assert_eq!(tie_with_regions(&tie, &procs, 100), vec![11]);
    // it stopped at the first hit: 31 calls for 11, 4 for 12
    assert_eq!(region_calls(), 35);
    let stats = tie.region_stats();
    assert_eq!((stats.walks, stats.hits), (2, 1));
    let drives = Drives::c_only(Path::new(PREFIX));
    assert_eq!(classify(&procs[0], &drives, None), Kind::Helper);
}

#[test]
fn the_region_pass_runs_only_for_an_untied_uncached_candidate() {
    let procs = vec![
        // tied by its descriptors: no region pass
        p(21, &[STEAM_WIN], Some(PREFIX)),
        // a Mac program: never a candidate, never walked
        mapping_only(22, &["/bin/zsh"], OUR_SERVER, 0),
        mapping_only(23, &[GAME_WIN], OUR_SERVER, 2),
    ];
    MAPS.with(|m| {
        m.borrow_mut()
            .insert(21, vec![PathBuf::from(format!("{OUR_SERVER}/tmpmap-1"))])
    });
    let tie = Tie::default();
    assert_eq!(tie_with_regions(&tie, &procs, 100), vec![21, 23]);
    assert_eq!(region_calls(), 3, "only 23 was walked");
    // the warm probe never calls the region pass
    assert_eq!(tie_with_regions(&tie, &procs, 102), vec![21, 23]);
    assert_eq!(region_calls(), 3);
}

#[test]
fn a_walk_past_its_bound_or_that_fails_is_not_ours() {
    let tie = Tie::default();
    // the server file is region 5000: past the 4096-call bound
    let mut far = mapping_only(31, &[GAME_WIN], OUR_SERVER, 5000);
    far.start_time = 10;
    // its regions cannot be read
    let mut broken = p(32, &[GAME_WIN], None);
    broken.start_time = 10;
    assert!(tie_with_regions(&tie, &[far.clone(), broken.clone()], 100).is_empty());
    assert_eq!(region_calls(), REGION_MAX_CALLS as usize + 1 + 1);
    let stats = tie.region_stats();
    assert_eq!(
        (stats.walks, stats.hits, stats.call_bound, stats.failed),
        (2, 0, 1, 1)
    );
    // both are old enough: "not ours" is kept, so they are not walked again
    assert!(tie_with_regions(&tie, &[far, broken], 102).is_empty());
    assert_eq!(region_calls(), REGION_MAX_CALLS as usize + 2);
}

#[test]
fn the_bounds_are_the_tech_designs() {
    assert_eq!(REGION_MAX_CALLS, 4096);
    assert_eq!(REGION_MAX_TIME, Duration::from_millis(10));
}

#[test]
fn the_command_line_shape_seen_on_the_real_mac_is_the_game() {
    // DE tie check: argv[0] the unquoted path with spaces, argv[1] = ""
    let cmd = [
        r"C:\Program Files (x86)\Steam\steamapps\common\Spacewar\SteamWorksExample.exe",
        "",
    ];
    assert!(is_candidate(&args(&cmd)));
    assert_eq!(program_of(&args(&cmd)).as_deref(), Some(cmd[0]));
    let dir = Path::new(PREFIX).join("drive_c/Program Files (x86)/Steam/steamapps/common/Spacewar");
    let drives = Drives::c_only(Path::new(PREFIX));
    assert_eq!(
        classify(&p(1, &cmd, Some(PREFIX)), &drives, Some(&dir)),
        Kind::Game
    );
    let steam = [r"C:\Program Files (x86)\Steam\steam.exe", ""];
    assert_eq!(
        classify(&p(2, &steam, Some(PREFIX)), &drives, Some(&dir)),
        Kind::Steam
    );
}

#[test]
fn the_follow_tells_steams_log_how_the_region_pass_went_in_numbers_only() {
    let clock = Arc::new(FakeClock::default());
    let sys = Arc::new(FakeSys::new(
        clock.clone(),
        Box::new(|t| {
            let mut v = steam_procs();
            if t < 10.0 {
                let mut g = mapping_only(200, &[GAME_WIN], OUR_SERVER, 1);
                g.start_time = 0;
                v.push(g);
            }
            v
        }),
    ));
    let mut g = process(sys.clone(), clock.clone(), 0.0);
    while g.poll().unwrap().is_none() {
        advance(&clock, 0.1);
    }
    let notes = sys.notes.lock().unwrap().clone();
    let line = notes
        .iter()
        .find(|l| l.contains("region pass"))
        .unwrap_or_else(|| panic!("no region line in {notes:?}"));
    assert!(line.contains("1 tied"), "{line}");
    assert!(
        line.contains("over the call bound") && line.contains("over the time bound"),
        "{line}"
    );
    assert!(!line.contains('/') && !line.contains('\\'), "{line}");
}

/// The region reader against this test's own process (macOS, read-only): a file mapped and then
/// closed (no descriptor left) is found by the region pass, and not by the descriptor pass.
#[cfg(target_os = "macos")]
#[test]
fn the_region_reader_finds_a_file_this_process_only_maps() {
    use std::os::unix::io::AsRawFd;
    let dir = tempfile::tempdir().unwrap();
    let server = dir.path().join(".wine-501").join("server-1000011-26fec6b");
    std::fs::create_dir_all(&server).unwrap();
    let file = server.join("tmpmap-99c6590f");
    std::fs::write(&file, vec![7u8; 4096]).unwrap();
    let f = std::fs::File::open(&file).unwrap();
    // SAFETY: a read-only shared mapping of a 4096-byte file this test owns, unmapped below.
    let addr = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            4096,
            libc::PROT_READ,
            libc::MAP_SHARED,
            f.as_raw_fd(),
            0,
        )
    };
    assert_ne!(addr, libc::MAP_FAILED);
    drop(f);
    let sys = RealPlaySys::new(Paths::new(dir.path().join("data")));
    let me = std::process::id();
    let fds = sys.descriptor_paths(me).unwrap();
    assert!(!our_server().held_by(&fds), "no descriptor left");
    let at = std::time::Instant::now();
    let end = sys.region_walk(me, &|path| our_server().held_by(&[path.to_path_buf()]));
    let took = at.elapsed();
    // SAFETY: the mapping made above.
    unsafe { libc::munmap(addr, 4096) };
    assert_eq!(end, WalkEnd::Hit, "after {took:?}");
    // a PID that does not exist: the walk fails at once
    assert_eq!(sys.region_walk(u32::MAX - 1, &|_| true), WalkEnd::Failed);
}

/// G-1 prefix, read-only, with Steam and a game running (the Domain expert starts them): the tie
/// finds the game under `VURETRO_TEST_GAME_DIR` (its Mac install folder). Run by exact name:
/// `cargo test -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam_play::tests::real_tie_classifies_the_running_game`
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn real_tie_classifies_the_running_game() {
    let (sys, prefix, server) = g1();
    let dir = PathBuf::from(std::env::var("VURETRO_TEST_GAME_DIR").expect("VURETRO_TEST_GAME_DIR"));
    let procs = sys.processes();
    let tie = Tie::default();
    let at = std::time::Instant::now();
    let ours = tied_on(&sys, &tie, &procs, &server);
    println!("cold probe with regions: {:?}", at.elapsed());
    let drives = Drives::c_only(&prefix);
    let kinds: Vec<(u32, Kind)> = ours
        .iter()
        .map(|p| (p.pid, classify(p, &drives, Some(&dir))))
        .collect();
    println!("tied: {kinds:?}; regions {:?}", tie.region_stats());
    assert!(kinds.iter().any(|(_, k)| *k == Kind::Steam), "steam.exe");
    assert!(kinds.iter().any(|(_, k)| *k == Kind::Game), "the game");
    let at = std::time::Instant::now();
    let before = tie.region_stats().walks;
    tied_on(&sys, &tie, &procs, &server);
    println!("warm probe: {:?}", at.elapsed());
    assert_eq!(
        tie.region_stats().walks,
        before,
        "the warm probe walks no region"
    );
}

/// G-1 prefix, read-only, with Steam running: the storage-service webhelper, which holds its server
/// files only as mappings, is tied by the region pass and not by its descriptors.
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn real_tie_with_regions_ties_the_mapping_only_webhelper() {
    let (sys, _prefix, server) = g1();
    let procs = sys.processes();
    let storage: Vec<&ProcInfo> = procs
        .iter()
        .filter(|p| {
            is_candidate(&p.cmd) && p.cmd.join(" ").contains("storage.mojom.StorageService")
        })
        .collect();
    assert!(!storage.is_empty(), "Steam's storage service runs");
    for p in storage {
        let fds = sys.descriptor_paths(p.pid).unwrap_or_default();
        println!("{}: descriptors tie it: {}", p.pid, server.held_by(&fds));
        let at = std::time::Instant::now();
        let end = sys.region_walk(p.pid, &|path| server.held_by(&[path.to_path_buf()]));
        println!("{}: region walk {:?} in {:?}", p.pid, end, at.elapsed());
        assert_eq!(end, WalkEnd::Hit);
    }
}

/// Whether `sysinfo` reads `WINEPREFIX` from a Wine process's environment (yes/no only; nothing
/// of any environment is printed or kept; never used by the product, ADR-011 ruling 2).
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn real_sysinfo_environ_has_wineprefix() {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let mut s = System::new();
    s.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cmd(UpdateKind::Always)
            .with_environ(UpdateKind::Always),
    );
    let (mut wine, mut with) = (0, 0);
    for p in s.processes().values() {
        let cmd: Vec<String> = p
            .cmd()
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        if is_candidate(&cmd) {
            wine += 1;
            if p.environ()
                .iter()
                .any(|e| e.to_string_lossy().starts_with("WINEPREFIX="))
            {
                with += 1;
            }
        }
    }
    println!(
        "Wine programs: {wine}; WINEPREFIX readable: {}",
        if with > 0 { "yes" } else { "no" }
    );
    println!("({with} of {wine})");
}

#[cfg(target_os = "macos")]
fn g1() -> (RealPlaySys, PathBuf, ServerDir) {
    let home = std::env::var("HOME").unwrap();
    let prefix = PathBuf::from(home)
        .join("Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir");
    // a data folder that is never written: these tests note nothing
    let sys = RealPlaySys::new(Paths::new(
        std::env::temp_dir().join("vuretro-g1-read-only"),
    ));
    let server = sys.server_dir(&prefix).expect("the G-1 prefix");
    (sys, prefix, server)
}

#[cfg(target_os = "macos")]
fn tied_on<'a>(
    sys: &RealPlaySys,
    tie: &Tie,
    procs: &'a [ProcInfo],
    server: &ServerDir,
) -> Vec<&'a ProcInfo> {
    tie.ours_with_regions(
        procs,
        Some(server),
        &|pid| sys.descriptor_paths(pid),
        &|pid, hit| sys.region_walk(pid, hit),
        true,
        sys.now_secs(),
    )
}
