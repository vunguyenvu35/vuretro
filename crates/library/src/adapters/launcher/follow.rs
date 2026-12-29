//! A Windows game started by a launcher that ends (tech design PC-HANDOFF-1, section 8): real
//! processes, all started here, and no Wine. The stand-in for Wine is a shell script; the one for a
//! Windows program is this test's own binary under a Windows name, which maps a file of the prefix's
//! server folder and closes it, as real Wine processes do.

use super::super::handoff::Handoff;
use super::super::wine_procs::{matching::Rule, real::RealProcs, tests::stand_ins, tie_macos};
use super::super::{FsCatalog, FsLocator, JsonStore};
use super::{ProcessLauncher, Runner, LIMITS};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use vuretro_core::paths::Paths;
use vuretro_core::ports::{Exit, GameProcess, Launcher, NativeInstaller, NativeSpec};
use vuretro_core::service::App;
use vuretro_core::steam_play::Clock;

const MAPS: &str = "VURETRO_TEST_FOLLOW_MAPS";
const GAME: &str = r"C:\Game\game.exe";

/// Not a test of its own: the stand-in for a Windows program. Run with `MAPS` it ignores SIGTERM,
/// maps that file, writes its PID beside it and stays until `<file>.end` is there, at most 60 s.
#[test]
fn stand_in_for_a_windows_program() {
    use std::os::unix::io::AsRawFd;
    let Some(file) = std::env::var_os(MAPS).map(PathBuf::from) else {
        return;
    };
    std::fs::write(&file, vec![7u8; 4096]).unwrap();
    let f = std::fs::File::open(&file).unwrap();
    // SAFETY: SIG_IGN is a valid disposition; the mapping is of a 4096-byte file made above and
    // stays until the process ends.
    unsafe {
        libc::signal(libc::SIGTERM, libc::SIG_IGN);
        let at = libc::mmap(
            std::ptr::null_mut(),
            4096,
            libc::PROT_READ,
            libc::MAP_SHARED,
            f.as_raw_fd(),
            0,
        );
        assert_ne!(at, libc::MAP_FAILED);
    }
    drop(f);
    let part = file.with_extension("part");
    std::fs::write(&part, std::process::id().to_string()).unwrap();
    std::fs::rename(part, file.with_extension("pid")).unwrap();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(60) && !file.with_extension("end").exists() {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A prefix with its server folder, and the programs started in it. Those still there are ended
/// with it, whatever the test does.
struct Bed {
    dir: tempfile::TempDir,
    prefix: PathBuf,
    held: PathBuf,
    /// Given back last, when its programs have ended.
    _lock: Option<std::fs::File>,
}

impl Bed {
    fn new() -> Bed {
        Bed::with(Some(stand_ins(false)))
    }

    /// For how fast a session ends: no stand-in of another test runs meanwhile.
    fn alone() -> Bed {
        Bed::with(Some(stand_ins(true)))
    }

    fn with(lock: Option<std::fs::File>) -> Bed {
        let dir = tempfile::tempdir().unwrap();
        let prefix = dir.path().join("prefix");
        std::fs::create_dir_all(&prefix).unwrap();
        let server = tie_macos::server_dir(&prefix).unwrap();
        let held = dir.path().join(server.uid_dir()).join(server.server());
        std::fs::create_dir_all(&held).unwrap();
        Bed {
            dir,
            prefix,
            held,
            _lock: lock,
        }
    }

    fn file(&self, name: &str, extension: &str) -> PathBuf {
        self.held.join(name).with_extension(extension)
    }

    /// The shell words that start `name` in the background, shown as `shown`, and wait until it is
    /// up. `program`: this test's binary, or a copy of it.
    fn start(&self, name: &str, shown: &str, program: &Path) -> String {
        format!(
            "(export {MAPS}='{}'; exec -a '{shown}' '{}' --exact \
             adapters::launcher::follow::stand_in_for_a_windows_program >/dev/null 2>&1) & \
             while [ ! -e '{}' ]; do sleep 0.02; done; ",
            self.file(name, "map").display(),
            program.display(),
            self.file(name, "pid").display(),
        )
    }

    fn game(&self) -> String {
        self.start("game", GAME, &std::env::current_exe().unwrap())
    }

    /// What Play starts: `script` in the place of Wine, `kill` in the place of `wineserver -k`,
    /// which also leaves a line in a file.
    fn spec(&self, script: &str, kill: &str) -> NativeSpec {
        let ran = self.dir.path().join("server-k");
        NativeSpec {
            exe: "/bin/bash".into(),
            args: vec!["-c".into(), script.into()],
            cwd: None,
            env: vec![("WINEPREFIX".into(), self.prefix.display().to_string())],
            zoom: false,
            centre: false,
            stop: Some(vec![
                "/bin/bash".into(),
                "-c".into(),
                format!("echo ran >> '{}'; {kill}", ran.display()),
            ]),
        }
    }

    /// The `kill` that reaches `name`.
    fn reaches(&self, name: &str) -> String {
        format!("kill -9 $(cat '{}')", self.file(name, "pid").display())
    }

    fn play(&self, spec: &NativeSpec) -> Box<dyn GameProcess> {
        let paths = Paths::new(self.dir.path().join("data"));
        ProcessLauncher::new(paths).spawn_native(spec).unwrap()
    }

    /// How often `wineserver -k` ran.
    fn server_stops(&self) -> usize {
        std::fs::read_to_string(self.dir.path().join("server-k"))
            .map_or(0, |text| text.lines().count())
    }

    /// Whether `name` still runs a moment from now (one that was just killed is there until it is
    /// reaped).
    fn alive(&self, name: &str) -> bool {
        std::thread::sleep(Duration::from_millis(200));
        let pid = std::fs::read_to_string(self.file(name, "pid")).unwrap();
        // SAFETY: signal 0 only asks whether the process is there.
        unsafe { libc::kill(pid.parse().unwrap(), 0) == 0 }
    }

    fn wait_for(&self, name: &str) {
        let start = Instant::now();
        while !self.file(name, "pid").exists() {
            assert!(start.elapsed() < Duration::from_secs(30), "{name} not up");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Bed {
    fn drop(&mut self) {
        for entry in std::fs::read_dir(&self.held)
            .into_iter()
            .flatten()
            .flatten()
        {
            if entry.path().extension().is_some_and(|e| e == "map") {
                // each stand-in ends by itself when it sees this file
                let _ = std::fs::write(entry.path().with_extension("end"), b"");
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Look every 100 ms for `time`, as the app's watch does: the end, when it came.
fn watched(p: &mut dyn GameProcess, time: Duration) -> Option<Exit> {
    let start = Instant::now();
    loop {
        if let Some(exit) = p.poll().unwrap() {
            return Some(exit);
        }
        if start.elapsed() >= time {
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

// H1
#[test]
fn a_game_started_by_a_launcher_that_ends_is_not_stopped() {
    let bed = Bed::new();
    let mut p = bed.play(&bed.spec(&(bed.game() + "exit 0"), &bed.reaches("game")));
    bed.wait_for("game");
    let end = watched(p.as_mut(), Duration::from_secs(2));
    if end.is_some() {
        p.wait(); // as `App::watch` does
    }
    assert!(bed.alive("game"), "the game was stopped");
    assert_eq!(bed.server_stops(), 0);
    assert_eq!(end, None, "the session goes on");
    p.stop();
    p.wait();
}

impl Bed {
    fn end(&self, name: &str) {
        std::fs::write(self.file(name, "end"), b"").unwrap();
    }

    fn log(&self) -> String {
        std::fs::read_to_string(Paths::new(self.dir.path().join("data")).native_log()).unwrap()
    }
}

// H2, H4: whatever the launcher's own status, and however soon it ends
#[test]
fn the_session_ends_with_the_game_and_says_nothing_about_its_exit_status() {
    for status in [0, 1] {
        let bed = Bed::alone();
        // something that still writes to the log while the game runs
        let writes = format!(
            "(while [ ! -e '{}' ]; do sleep 0.02; done; echo 'the last words') & ",
            bed.file("game", "end").display()
        );
        let script = format!("{}{writes}exit {status}", bed.game());
        let start = Instant::now();
        let mut p = bed.play(&bed.spec(&script, "true"));
        bed.wait_for("game");
        assert_eq!(watched(p.as_mut(), Duration::from_millis(800)), None);
        bed.end("game");
        let exit = watched(p.as_mut(), Duration::from_secs(1)).expect("over within a second");
        assert_eq!((exit.success, exit.code), (true, None));
        assert_eq!(exit.detail, "");
        let ran = p.ran_for().expect("its own time");
        assert!(ran >= Duration::from_millis(800) && ran <= start.elapsed());
        assert_eq!(bed.server_stops(), 0, "not before the end is known");
        p.wait();
        assert_eq!(bed.server_stops(), 1);
        let log = bed.log();
        for line in [
            "[vuretro] the launcher ended; following 1 programs",
            "the last words",
            "[vuretro] the session ended: no program left",
        ] {
            assert!(log.lines().any(|l| l == line), "{line:?} in {log:?}");
        }
    }
}

// `App::wait_for_exit` waits without asking first
#[test]
fn waiting_alone_waits_for_the_game_too() {
    let bed = Bed::new();
    let mut p = bed.play(&bed.spec(&(bed.game() + "exit 0"), "true"));
    bed.wait_for("game");
    std::thread::scope(|scope| {
        let later = scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(1_500));
            let before_its_end = (bed.alive("game"), bed.server_stops());
            bed.end("game");
            before_its_end
        });
        let start = Instant::now();
        p.wait();
        assert!(start.elapsed() >= Duration::from_millis(1_400));
        assert_eq!(later.join().unwrap(), (true, 0), "it ran on untouched");
    });
    assert_eq!(bed.server_stops(), 1);
}

// H3, H17: a game that `wineserver -k` and SIGTERM do not reach, also shown by its bare name
#[test]
fn stop_ends_a_game_that_was_handed_off_and_nothing_of_another_prefix() {
    for bare in [false, true] {
        let (bed, other) = (Bed::new(), Bed::with(None));
        let mut elsewhere = other.play(&other.spec(&(other.game() + "exit 0"), "true"));
        other.wait_for("game");
        let start_game = if bare {
            // known by its short name only
            let wine = bed.dir.path().join("wine");
            std::fs::copy(std::env::current_exe().unwrap(), &wine).unwrap();
            bed.start("game", "game.exe", &wine)
        } else {
            bed.game()
        };
        let mut p = bed.play(&bed.spec(&(start_game + "exit 0"), "true"));
        bed.wait_for("game");
        // the launcher has ended by itself, however busy the Mac is
        let start = Instant::now();
        while !bed.log().contains("the launcher ended; following") {
            assert!(start.elapsed() < Duration::from_secs(30), "no hand-off");
            assert_eq!(watched(p.as_mut(), Duration::from_millis(100)), None);
        }
        assert_eq!(watched(p.as_mut(), Duration::from_millis(500)), None);
        let start = Instant::now();
        p.stop();
        assert!(p.poll().unwrap().is_some(), "at once");
        p.wait();
        let took = start.elapsed();
        assert!(took < Duration::from_millis(3_500), "{took:?}");
        assert!(!bed.alive("game"), "bare name: {bare}");
        assert_eq!(bed.server_stops(), 1);
        assert!(other.alive("game"));
        assert_eq!(elsewhere.poll().unwrap(), None);
        elsewhere.stop();
        elsewhere.wait();
    }
}

// H20: services that a server left behind, some of them from before Play
#[test]
fn leftover_services_keep_nothing_open_and_are_gone_after_the_end() {
    let bed = Bed::alone();
    let names = ["services", "winedevice", "plugplay", "svchost", "rpcss"];
    let test = std::env::current_exe().unwrap();
    let start = |names: &[&str]| -> String {
        let shown = |n: &str| format!(r"C:\windows\system32\{n}.exe");
        names
            .iter()
            .map(|n| bed.start(n, &shown(n), &test))
            .collect()
    };
    let before = std::process::Command::new("/bin/bash")
        .args(["-c", &start(&names[..2])])
        .status();
    assert!(before.unwrap().success());
    let mut p = bed.play(&bed.spec(&(start(&names[2..]) + "exit 3"), "true"));
    bed.wait_for("rpcss");
    let exit = watched(p.as_mut(), Duration::from_secs(2)).expect("over");
    assert_eq!(exit.code, Some(3), "no hand-off: the status is the game's");
    p.wait();
    assert_eq!(bed.server_stops(), 1);
    for name in names {
        assert!(!bed.alive(name), "{name}");
    }
}

// H14: without a prefix (a disc that is taken out) nothing is followed
#[test]
fn a_game_without_a_wine_prefix_is_not_followed() {
    let bed = Bed::new();
    let mut spec = bed.spec(&(bed.game() + "exit 0"), "true");
    spec.env.clear();
    let mut p = bed.play(&spec);
    bed.wait_for("game");
    let exit = watched(p.as_mut(), Duration::from_secs(2)).expect("over");
    assert_eq!(exit.code, Some(0));
    assert_eq!(p.ran_for(), None);
    p.wait();
    assert_eq!(bed.server_stops(), 1);
    assert!(bed.alive("game"));
}

/// Wait until the child whose PID is in `file` has ended, and leave its status to the launcher.
fn has_ended(file: &Path) {
    let start = Instant::now();
    let pid: libc::id_t = loop {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        if let Some(pid) = text.strip_suffix('\n') {
            break pid.parse().unwrap();
        }
        assert!(start.elapsed() < Duration::from_secs(30), "not started");
        std::thread::sleep(Duration::from_millis(5));
    };
    // SAFETY: an all-zero siginfo_t is valid, and the call fills it.
    let waited = unsafe {
        let mut info: libc::siginfo_t = std::mem::zeroed();
        libc::waitid(libc::P_PID, pid, &mut info, libc::WEXITED | libc::WNOWAIT)
    };
    assert_eq!(waited, 0);
}

/// An ordinary game, which starts nothing else, ends as fast as before: the time from its end to
/// the end of `wait`, with a prefix (followed) and without one (as before). Run it with
/// `--nocapture` to see the numbers.
#[test]
fn an_ordinary_game_ends_without_a_wait() {
    let time = |followed: bool| {
        let bed = Bed::alone();
        let pid = bed.dir.path().join("pid");
        let mut spec = bed.spec(&format!("echo $$ > '{}'", pid.display()), "true");
        if !followed {
            spec.env.clear();
        }
        let start = Instant::now();
        let mut p = bed.play(&spec);
        let started = start.elapsed();
        has_ended(&pid);
        let start = Instant::now();
        assert!(p.poll().unwrap().is_some(), "at the first look");
        let polled = start.elapsed();
        p.wait();
        assert_eq!(bed.server_stops(), 1);
        (started, polled, start.elapsed())
    };
    for _ in 0..3 {
        println!("(start, poll, poll and wait) before: {:?}", time(false));
        let now = time(true);
        println!("(start, poll, poll and wait) followed: {now:?}");
        assert!(now.2 < Duration::from_secs(1), "{now:?}");
    }
}

/// A clock on which 200 seconds pass in one.
struct Fast(Instant);
impl Clock for Fast {
    fn now(&self) -> Duration {
        self.0.elapsed() * 200
    }
    fn sleep(&self, d: Duration) {
        std::thread::sleep(d / 200);
    }
}

// I10, the launcher's half: eleven minutes pass in some three seconds
#[test]
fn after_letting_go_nothing_is_ended_and_the_log_says_so() {
    let bed = Bed::new();
    let spec = bed.spec(&(bed.game() + "exit 0"), &bed.reaches("game"));
    let log = bed.dir.path().join("native.log");
    std::fs::write(&log, "what Wine said\n").unwrap();
    let follow = Handoff::new(
        Arc::new(RealProcs::new(Rule::Games)),
        Arc::new(Fast(Instant::now())),
        &bed.prefix,
    );
    let (_to, reports) = std::sync::mpsc::channel();
    let mut p = Runner {
        child: std::process::Command::new(&spec.exe)
            .args(&spec.args)
            .spawn()
            .unwrap(),
        requests: None,
        asked: None,
        limits: LIMITS,
        left: Arc::default(),
        log: log.clone(),
        reports,
        passed: Vec::new(),
        reader: None,
        stop: spec.stop.clone().map(|argv| (argv, spec.env.clone())),
        follow: Some(follow),
    };
    let start = Instant::now();
    let answer = loop {
        match p.poll() {
            Ok(None) => std::thread::sleep(Duration::from_millis(2)),
            other => break other,
        }
        assert!(start.elapsed() < Duration::from_secs(30), "never let go");
    };
    assert!(answer.is_err(), "over, but it did not end: {answer:?}");
    p.wait();
    assert!(p.poll().is_err());
    assert!(bed.alive("game"));
    assert_eq!(bed.server_stops(), 0);
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(
        text.ends_with("\n[vuretro] the session ended: 1 quiet programs were left alone\n"),
        "{text}"
    );
}

/// Gives the core the program that Play of a Windows game starts.
struct Plays(NativeSpec);
impl NativeInstaller for Plays {
    fn missing_tools(&self) -> Vec<String> {
        Vec::new()
    }
    fn install_tools(&self, _: &dyn Fn(&str)) -> Result<(), String> {
        Err("not here".into())
    }
    fn install_road_rash(&self, _: &Path, _: &dyn Fn(&str)) -> Result<(), String> {
        Err("not here".into())
    }
    fn pc_ready(&self) -> bool {
        true
    }
    fn install_pc_runtime(&self, _: &dyn Fn(&str)) -> Result<(), String> {
        Ok(())
    }
    fn prepare_pc_game(&self, _: &Path, _: &dyn Fn(&str)) -> Result<NativeSpec, String> {
        Ok(self.0.clone())
    }
    fn run_pc_installer(&self, _: &Path, _: &dyn Fn(&str)) -> Result<String, String> {
        Err("not here".into())
    }
}

// PLAY-LOCK-01 with this item: the page's lock is the slot of the core, and the slot stays with the
// game that the launcher left behind
#[test]
fn the_other_games_stay_locked_until_the_game_that_a_launcher_started_has_ended() {
    let bed = Bed::new();
    let data = bed.dir.path().join("data");
    let roms = data.join("roms");
    std::fs::create_dir_all(roms.join("pc")).unwrap();
    let game = |name: &str| {
        let at = roms.join("pc").join(name);
        std::fs::write(&at, b"disc").unwrap();
        at.display().to_string()
    };
    let (first, second) = (game("First.iso"), game("Second.iso"));
    let paths = Paths::new(&data);
    let app = App::new(
        paths.clone(),
        Box::new(JsonStore::new(paths.clone())),
        Box::new(FsCatalog::new(paths.clone())),
        Box::new(FsLocator::new(paths.clone())),
        Box::new(ProcessLauncher::new(paths)),
    )
    .with_native_installer(Box::new(Plays(
        bed.spec(&(bed.game() + "exit 0"), &bed.reaches("game")),
    )));
    let running = app.launch_game(first.clone(), None).unwrap().expect("runs");
    bed.wait_for("game");
    std::thread::scope(|scope| {
        let watch = scope.spawn(|| app.watch(running, |_| {}));
        // the launcher has ended long before this
        std::thread::sleep(Duration::from_millis(1_500));
        let playing = app.overview().playing.expect("still the open game");
        assert_eq!(
            (playing.key.as_deref(), playing.open),
            (Some(first.as_str()), true)
        );
        assert_eq!(
            app.launch_game(second.clone(), None).err().unwrap(),
            "First is already open. Close it before you open another game."
        );
        assert!(!watch.is_finished());
        assert!(bed.alive("game"), "the refused press did nothing to it");
        bed.end("game");
        watch.join().unwrap();
    });
    assert!(app.overview().playing.is_none());
    // the place is free: the next press starts the second game
    std::fs::remove_file(bed.file("game", "end")).unwrap();
    let next = app.launch_game(second.clone(), None).unwrap();
    assert_eq!(app.overview().playing.unwrap().key, Some(second));
    app.stop_game();
    app.watch(next.expect("runs"), |_| {});
    assert!(app.overview().playing.is_none());
}
