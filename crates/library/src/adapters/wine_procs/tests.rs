//! The rule for games (tech design PC-HANDOFF-1, section 8): H12, H13, H19 and the table half of H18.
//! Steam's rule has its tests in `steam/tests.rs`.

use super::class::{class_of, Class};
use super::matching::{look, ArgvRecheck, ProcTable, Rule, Tie};
use super::real::RealProcs;
use super::{ProcInfo, ProcSys, ServerDir};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// To be held while a test runs processes that look like Windows programs. The app sees those of
/// every test, also of another run on this Mac, and waits at the end of a game for one that has only
/// just started. `alone`: none of the others runs meanwhile, for a test of how fast a session ends.
pub(crate) fn stand_ins(alone: bool) -> std::fs::File {
    let file = std::fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(std::env::temp_dir().join("vuretro-test-stand-ins.lock"))
        .unwrap();
    let locked = if alone {
        file.lock()
    } else {
        file.lock_shared()
    };
    locked.unwrap();
    file
}

const LOADER: &str = "/x/Application Support/engine/bin/wine64-preloader";

fn proc(cmd: &[&str], wine: bool) -> ProcInfo {
    ProcInfo {
        pid: 7,
        cmd: cmd.iter().map(|s| s.to_string()).collect(),
        start_time: 100,
        wine,
    }
}

/// What `cmd` is, long after it started.
fn class(cmd: &[&str]) -> Class {
    class_of(&proc(cmd, true), false)
}

/// Whether a tied process like `p` is found under `rule`.
fn found(rule: Rule, p: &ProcInfo) -> bool {
    let held = PathBuf::from("/private/tmp/.wine-501/server-1-2/tmpmap-1");
    let procs = [p.clone()];
    !Tie::new(rule)
        .ours(
            &procs,
            Some(&ServerDir::new(501, 1, 2)),
            &|_| Some(vec![held.clone()]),
            true,
            1000,
        )
        .is_empty()
}

// ---- H13: which processes are looked at ----

#[test]
fn a_game_is_looked_at_by_its_short_name_or_its_windows_path() {
    for p in [
        proc(&["game.exe"], true),
        proc(&["Game.exe -dx11"], true),
        proc(&[], true),
        proc(&[LOADER, r"C:\Game\game.exe"], true),
        proc(&[r"C:\Game\game.exe"], false),
        proc(&["\"C:\\Game\\game.exe\" -dx11"], false),
    ] {
        assert!(found(Rule::Games, &p), "{p:?}");
    }
    for p in [
        proc(&["/x/bin/wineserver"], false),
        proc(&["/Applications/Notes.app/Contents/MacOS/Notes"], false),
        proc(&["game.exe"], false),
        proc(&[], false),
    ] {
        assert!(!found(Rule::Games, &p), "{p:?}");
    }
}

#[test]
fn the_rule_of_steam_does_not_take_the_short_name() {
    assert!(!found(Rule::Steam, &proc(&["game.exe"], true)));
    assert!(!found(Rule::Steam, &proc(&[], true)));
    assert!(found(Rule::Steam, &proc(&[r"C:\Game\game.exe"], false)));
    assert_eq!(Rule::default(), Rule::Steam);
}

// ---- H12, H19 and section 2: the classes ----

#[test]
fn a_game_named_like_a_helper_is_a_program() {
    for name in [
        "CrashBandicoot.exe",
        "Patchwork.exe",
        "GameConfig.exe",
        "Setup.exe",
        "Installer.exe",
        // a part of a helper's name inside a longer word
        "CubeClient.exe",
        "TribeClient.exe",
        "VibeService.exe",
        "CrashPaddle.exe",
        "SmashCrashPads.exe",
    ] {
        assert_eq!(class(&[&format!(r"C:\Game\{name}")]), Class::Program);
        assert_eq!(class(&[name]), Class::Program, "{name}");
    }
}

#[test]
fn a_game_shown_by_its_bare_name_is_a_program() {
    for line in [
        "game.exe",
        "Game.exe -dx11",
        "\"game.exe\" -dx11",
        "\"My Game.exe\"",
        "My Game.exe -w",
        "game",
    ] {
        assert_eq!(class(&[line]), Class::Program, "{line}");
    }
}

#[test]
fn wines_own_programs_are_passing_also_by_a_bare_name() {
    for line in [
        "cmd",
        "start.exe",
        "CMD.EXE",
        "\"cmd.exe\" /c game.exe",
        "cmd /c game.exe",
        "start.exe /exec C:\\Game\\game.exe",
        "rundll32 setupapi,InstallHinfSection",
        "wineboot",
        "msiexec",
        "winedbg --auto 32 52",
        "conhost",
        "explorer",
        "reg",
        "regedit",
        "regsvr32",
        "winecfg",
        // a service without its folder: it must not keep "Playing" on for ever
        "services.exe",
        "winedevice",
        "plugplay.exe",
        "svchost.exe -k netsvcs",
        "rpcss",
        r"C:\windows\system32\cmd.exe",
        r"C:\Windows\SysWOW64\msiexec.exe",
        "C:/windows/system32/winedbg.exe",
        "\"C:\\windows\\system32\\start.exe\" /exec C:\\Game\\game.exe",
    ] {
        assert_eq!(class(&[line]), Class::Passing, "{line}");
    }
    // a name that only starts like one of them, or that may be a game's name with a space in it
    for line in [
        "command.exe",
        "starter.exe",
        "Start Game.exe",
        r"C:\windowsgame\game.exe",
        r"D:\windows\game.exe",
        r"C:\Game\cmd.exe",
    ] {
        assert_eq!(class(&[line]), Class::Program, "{line}");
    }
}

#[test]
fn crash_reporters_anti_cheat_updaters_and_services_are_told_by_their_file_name() {
    for name in [
        "crashpad_handler.exe",
        "UnityCrashHandler64.exe",
        "CrashReportClient.exe",
        "CrashSender1403.exe",
        "BsSndRpt64.exe",
        "BEService.exe",
        "BEClient.exe",
        "BEService_x64.exe",
        "EasyAntiCheat_EOS.exe",
    ] {
        assert_eq!(class(&[&format!(r"C:\Game\{name}")]), Class::Passing);
    }
    assert_eq!(class(&[r"C:\Game\GameUpdater.exe"]), Class::Updater);
    assert_eq!(class(&["update.exe"]), Class::Updater);
    // the folder's name says nothing
    assert_eq!(class(&[r"C:\Update\crashpad\game.exe"]), Class::Program);
    for name in [
        "services",
        "winedevice",
        "plugplay",
        "svchost",
        "rpcss",
        "explorer",
        "conhost",
    ] {
        let path = format!(r"C:\windows\system32\{name}.exe");
        assert_eq!(class(&[&path]), Class::Service, "{name}");
    }
}

#[test]
fn a_process_without_a_name_yet_is_passing_while_young_and_a_program_after() {
    for cmd in [&[][..], &[""], &[LOADER], &["wine"]] {
        assert_eq!(class_of(&proc(cmd, true), true), Class::Passing, "{cmd:?}");
        assert_eq!(class_of(&proc(cmd, true), false), Class::Program, "{cmd:?}");
    }
    // the loader followed by the program: the program tells, once it is not young
    let service = [LOADER, r"C:\windows\system32\services.exe"];
    assert_eq!(class(&service), Class::Service);
    assert_eq!(class(&[LOADER, r"C:\Game\game.exe"]), Class::Program);
    assert_eq!(
        class_of(&proc(&[LOADER, r"C:\Game\game.exe"], true), true),
        Class::Passing
    );
}

// ---- H18, the table half: arguments are read again ----

/// A table that keeps the first arguments it read, as sysinfo's does.
struct FakeTable {
    truth: fn(u64) -> Vec<&'static str>,
    now: u64,
    known: HashMap<u32, Vec<String>>,
    reads: usize,
}

impl FakeTable {
    fn read(&mut self) {
        let cmd = (self.truth)(self.now);
        self.known
            .insert(7, cmd.iter().map(|s| s.to_string()).collect());
        self.reads += 1;
    }
}

impl ProcTable for FakeTable {
    fn refresh_all(&mut self) {
        if self.known.is_empty() {
            self.read();
        }
    }
    fn reread(&mut self, pids: &[u32]) {
        assert_eq!(pids, [7]);
        self.read();
    }
    fn list(&self) -> Vec<ProcInfo> {
        vec![ProcInfo {
            pid: 7,
            cmd: self.known[&7].clone(),
            start_time: 100,
            wine: true,
        }]
    }
}

/// A process that shows no arguments at first, then its parent's, then its own.
fn new_game() -> FakeTable {
    FakeTable {
        truth: |now| match now {
            100 => vec![],
            101..=103 => vec!["cmd.exe"],
            _ => vec!["game.exe"],
        },
        now: 0,
        known: HashMap::new(),
        reads: 0,
    }
}

/// The first argument at each of the looks at `times`, and the reads made.
fn looks(rule: Rule, times: &[u64]) -> (Vec<String>, usize) {
    let mut table = new_game();
    let mut recheck = ArgvRecheck::new(rule);
    let mut seen = Vec::new();
    for now in times {
        table.now = *now;
        let procs = look(&mut table, &mut recheck, *now);
        seen.push(procs[0].cmd.first().cloned().unwrap_or_default());
    }
    (seen, table.reads)
}

#[test]
fn a_young_process_that_showed_its_parents_arguments_is_read_again() {
    let (seen, reads) = looks(Rule::Games, &[100, 101, 103, 104]);
    assert_eq!(seen, ["", "cmd.exe", "cmd.exe", "game.exe"]);
    assert_eq!(reads, 4);
    // once more after 5 s, however late, and then never again
    let (seen, reads) = looks(Rule::Games, &[102, 160, 161, 162]);
    assert_eq!(seen, ["cmd.exe", "game.exe", "game.exe", "game.exe"]);
    assert_eq!(reads, 2);
    // Steam's rule: an answer is never asked for again
    let (seen, reads) = looks(Rule::Steam, &[101, 103, 104]);
    assert_eq!(seen, ["cmd.exe"; 3]);
    assert_eq!(reads, 1);
}

#[test]
fn a_young_process_first_seen_by_a_look_at_some_processes_is_read_again_too() {
    for (rule, name) in [(Rule::Games, "game.exe"), (Rule::Steam, "cmd.exe")] {
        let mut table = new_game();
        table.now = 101;
        table.refresh_all();
        let mut recheck = ArgvRecheck::new(rule);
        recheck.add(&table.list(), 101);
        table.now = 160;
        assert_eq!(look(&mut table, &mut recheck, 160)[0].cmd, [name]);
    }
}

// ---- the short name, of real processes started by this test ----

const STAND_IN: &str = "VURETRO_TEST_WINE_PROCS_STAND_IN";

/// Not a test of its own: a process that works for two seconds of processor time when it is told
/// to, and then waits, at most 60 s.
#[test]
fn stand_in_with_a_short_name() {
    let Some(what) = std::env::var_os(STAND_IN) else {
        return;
    };
    if what == "works" {
        while own_time() < Duration::from_secs(2) {
            std::hint::black_box((0..10_000u64).sum::<u64>());
        }
        println!("worked");
    }
    std::thread::sleep(Duration::from_secs(60));
}

/// The processor time of this process, as the system tells it to itself.
fn own_time() -> Duration {
    // SAFETY: an all-zero struct of plain integers is valid, and the call fills it.
    let used = unsafe {
        let mut used: libc::rusage = std::mem::zeroed();
        assert_eq!(libc::getrusage(libc::RUSAGE_SELF, &mut used), 0);
        used
    };
    let time = |t: libc::timeval| Duration::new(t.tv_sec as u64, t.tv_usec as u32 * 1_000);
    time(used.ru_utime) + time(used.ru_stime)
}

/// A stand-in, ended and reaped whatever the test does.
struct Child(std::process::Child);
impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start_as(dir: &Path, name: &str) -> Child {
    use std::os::unix::process::CommandExt;
    let program = dir.join(name);
    std::fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
    Child(
        std::process::Command::new(program)
            .arg0("game.exe")
            .args([
                "--exact",
                "adapters::wine_procs::tests::stand_in_with_a_short_name",
            ])
            .env(STAND_IN, "1")
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap(),
    )
}

#[test]
fn a_real_process_is_known_by_the_short_name_of_wines_loader() {
    let _lock = stand_ins(false);
    let dir = std::env::temp_dir().join(format!("vuretro-short-name-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // the longest one does not fit in the kernel's field whole
    let names = ["wine", "wine64-preloader", "wineserver", "wine-tool"];
    let children: Vec<Child> = names.iter().map(|n| start_as(&dir, n)).collect();
    let pids: Vec<u32> = children.iter().map(|c| c.0.id()).collect();
    let wine = |sys: &RealProcs, all: bool| -> Vec<bool> {
        let procs = if all {
            sys.processes()
        } else {
            sys.processes_of(&pids)
        };
        pids.iter()
            .map(|pid| procs.iter().find(|p| p.pid == *pid).unwrap())
            .inspect(|p| assert_eq!(p.cmd[0], "game.exe"))
            .map(|p| p.wine)
            .collect()
    };
    let games = RealProcs::new(Rule::Games);
    let steam = RealProcs::new(Rule::Steam);
    let seen = [
        wine(&games, true),
        wine(&games, true),
        wine(&RealProcs::new(Rule::Games), false),
        wine(&steam, true),
    ];
    drop(children);
    let _ = std::fs::remove_dir_all(&dir);
    let loaders = vec![true, true, false, false];
    assert_eq!(seen[..3], [loaders.clone(), loaders.clone(), loaders]);
    assert_eq!(seen[3], [false; 4], "Steam's rule reads no short name");
}

// I8: the kernel counts in ticks, which are no nanoseconds on Apple silicon
#[test]
fn the_processor_time_of_a_real_process_is_read_in_seconds() {
    use std::io::BufRead;
    let mut child = Child(
        std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "--nocapture",
                "adapters::wine_procs::tests::stand_in_with_a_short_name",
            ])
            .env(STAND_IN, "works")
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let out = std::io::BufReader::new(child.0.stdout.take().unwrap());
    assert!(out.lines().any(|l| l.unwrap().contains("worked")));
    let sys = RealProcs::new(Rule::Games);
    let pid = child.0.id();
    let start = sys.processes_of(&[pid])[0].start_time;
    let used = sys.cpu_time(pid, start).expect("it can be read");
    assert!(
        used >= Duration::from_millis(1_600) && used <= Duration::from_millis(2_400),
        "{used:?}"
    );
    assert_eq!(sys.cpu_time(pid, start + 1), None, "another process");
}

/// The real list of this Mac, read only: windows on screen, by process and size. Run by hand; it
/// needs a session with a screen.
#[test]
#[ignore]
fn the_windows_of_this_mac_by_process_and_size() {
    let at = std::time::Instant::now();
    let all = RealProcs::new(Rule::Games).mac_windows().expect("the list");
    println!("{} windows in {:?}", all.len(), at.elapsed());
    for w in all.iter().filter(|w| w.on_screen) {
        println!("  PID {}: {} x {}", w.pid, w.width, w.height);
    }
}

// ---- WIZ-ARCHIVE-CRASH, C4: whether a program of a prefix may run ----

/// A machine with one Wine server folder; every process has the same files and the same walk.
struct Look {
    procs: Vec<ProcInfo>,
    server: Option<ServerDir>,
    held: Option<Vec<PathBuf>>,
    walk: super::WalkEnd,
}

impl ProcSys for Look {
    fn processes(&self) -> Vec<ProcInfo> {
        self.procs.clone()
    }
    fn server_dir(&self, _: &Path) -> Option<ServerDir> {
        self.server.clone()
    }
    fn descriptor_paths(&self, _: u32) -> Option<Vec<PathBuf>> {
        self.held.clone()
    }
    fn region_walk(
        &self,
        _: u32,
        from: u64,
        _: u32,
        _: Duration,
        _: &dyn Fn(&Path) -> bool,
    ) -> super::WalkStep {
        super::WalkStep {
            end: self.walk,
            ..super::WalkStep::failed(from)
        }
    }
}

fn look_at(cmd: &str) -> Look {
    Look {
        procs: vec![proc(&[cmd], !cmd.starts_with('/'))],
        server: Some(ServerDir::new(501, 1, 2)),
        held: Some(vec!["/private/tmp/.wine-501/server-1-2/tmpmap-1".into()]),
        walk: super::WalkEnd::Ended,
    }
}

#[test]
fn a_prefix_may_run_programs_unless_a_whole_look_finds_only_services() {
    use super::prefix::may_run_programs;
    let dir = tempfile::tempdir().unwrap();
    let prefix = dir.path();
    let may = |look: &Look| may_run_programs(look, prefix);
    const SETUP: &str = r"I:\setup.exe";
    const SERVICE: &str = r"C:\windows\system32\services.exe";
    let elsewhere = || Some(vec![PathBuf::from("/private/tmp/.wine-501/server-1-3/x")]);

    assert!(may(&look_at(SETUP)));
    assert!(may(&look_at("setup.exe")));
    assert!(may(&look_at(r"C:\windows\system32\msiexec.exe")));
    assert!(!may(&look_at(SERVICE)));
    assert!(!may(&look_at("/x/bin/wineserver")));
    assert!(!may(&look_at(
        "/Applications/Notes.app/Contents/MacOS/Notes"
    )));
    // of another prefix
    let mut other = look_at(SETUP);
    other.held = elsewhere();
    assert!(!may(&other));
    // the walk was cut short: it may still be of this one
    other.walk = super::WalkEnd::TimeBound;
    assert!(may(&other));
    // a program, or a Wine server, whose files cannot be read
    for cmd in [SETUP, "/x/bin/wineserver"] {
        let mut unread = look_at(cmd);
        unread.held = None;
        assert!(may(&unread), "{cmd}");
    }
    // no list of processes, or a prefix that cannot be read
    let mut blind = look_at(SERVICE);
    blind.procs.clear();
    assert!(may(&blind));
    let mut blind = look_at(SERVICE);
    blind.server = None;
    assert!(may(&blind));
    // no prefix was made yet
    assert!(!may_run_programs(&blind, &prefix.join("none")));
}
