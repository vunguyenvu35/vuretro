//! STEAM-1 slice 1 with a fake machine: no Wine, no Steam, no installer, no network. Every test
//! works in a folder of its own under the OS temp folder, never in the person's data folder.

use super::super::wine_procs;
use super::command::{
    self, build, Action, AppDefault, AppExe, SteamArg, APPDEFAULTS, INSTALLER_EXE, STEAM_EXE,
};
use super::*;
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use vuretro_core::steam::{IssueKind, SetupStep, SteamState};

const SENTINEL: &str = "SENTINEL-ACCOUNT-zq81";

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "vuretro-steam-{name}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

const FAKE_INSTALLER: &[u8] = b"MZ fake SteamSetup.exe for tests";

/// Something that happens on the fake machine.
type Change = fn(&mut World);

#[derive(Default)]
struct World {
    procs: Vec<ProcInfo>,
    free: Option<u64>,
    engine_on_mac: bool,
    /// The engine fetch fails (network).
    engine_fails: bool,
    /// What fetching the installer gives (default: the fake installer).
    installer: Option<Result<Vec<u8>, String>>,
    fetches: usize,
    /// Every command run or started, by label, in order.
    calls: Vec<String>,
    built: Vec<Built>,
    prefix_wine: Vec<PathBuf>,
    /// `winecfg /v win10` writes Windows 10 into `system.reg`.
    win10_works: bool,
    /// The installer leaves `steam.exe`.
    install_works: bool,
    /// The installer's copy was in `C:\steamsetup` when it ran.
    installer_was_there: bool,
    /// Starting Steam makes `steam.exe` (and, with `helper`, its UI process) run.
    steam_starts: bool,
    helper: bool,
    /// The start itself fails.
    spawn_fails: bool,
    /// Steam ends when asked to shut down.
    steam_obeys_shutdown: bool,
    /// Stop is pressed during the engine's download / the installer's download / the Wine
    /// command with this label (revision 2026-12-22, D1).
    stop_in_engine: bool,
    stop_in_installer: bool,
    stop_in: Option<String>,
    /// The limit each run command was given, by label.
    limits: Vec<(String, Duration)>,
    /// The environment the prefix was made with.
    prefix_made_env: Vec<(String, String)>,
    /// STEAM-TRAY-1: the `bin/wine` of Steam's engine copy; `None`: no pairing (stock).
    copy: Option<PathBuf>,
    /// The copy is on the disk (an ensure made it).
    copy_ready: bool,
    /// Writing a Mac Driver value fails.
    appdefault_fails: bool,
    /// Writing this one Mac Driver value fails (STEAM-DOCK-2).
    appdefault_fails_on: Option<&'static str>,
    /// DEF-035: so many of the next writes run out of time while the Wine server still starts.
    cold_writes: usize,
    /// The Mac Driver values that are in the prefix, in the order they were written.
    written: Vec<String>,
    /// Everything in order: `ensure`, `look`, `appdefault <name>`, the run labels, `start <label>`,
    /// `query`.
    seq: Vec<String>,
    /// Every command built and run, started or queried (the values too).
    all: Vec<Built>,
    /// DEF-034: PIDs the prefix's server does not reach (`wineserver -k` leaves them, as seen on
    /// the real Mac), PIDs that not even SIGKILL ends, and every signal sent.
    unreached: Vec<u32>,
    immortal: Vec<u32>,
    signals: Vec<String>,
    /// PIDs whose files cannot be read, and PIDs whose region walk never ends within its budget.
    unreadable: Vec<u32>,
    endless: Vec<u32>,
    /// PIDs that hold their server's files only as mappings (as PID 10080 on 2026-12-28).
    mapped: Vec<u32>,
    /// The prefix's server directory cannot be worked out.
    no_server_dir: bool,
    /// For each `ensure`: whether older copies may be deleted.
    prunes: Vec<bool>,
    /// The next registry write tells it was reached, then waits until it is let go on.
    hold: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
    /// The same for the next wait for the server's end, at a quit.
    hold_server_wait: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
    /// What happens on the machine right before the n-th look at the processes from now.
    at_look: Option<(usize, Change)>,
    /// The same, counted from the server's end at a quit.
    at_look_after_stop: Option<(usize, Change)>,
    /// The same for the next making of the copy.
    hold_ensure: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
    /// The same for the next sign-in check.
    hold_query: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
    /// Only the next start of Steam fails.
    spawn_fails_once: bool,
    /// Someone is signed in, and a game handed to Steam runs.
    signed_in: bool,
    /// The next signal finds that the PID now belongs to another process.
    pid_reused: bool,
    /// STEAM-STARTING-1: the Mac's list of windows (`None`: it cannot be read), and the PIDs that
    /// are Dock apps.
    windows: Option<Vec<MacWindow>>,
    dock: Vec<u32>,
    /// How often the list of processes was read.
    lists: usize,
}

#[derive(Clone)]
struct Fake {
    w: Arc<Mutex<World>>,
    engine: PathBuf,
}

/// A child the fake machine started: what `try_wait` says comes from a function.
struct FakeChild {
    pid: u32,
    now: Box<dyn Fn() -> ChildNow + Send>,
}

impl Spawned for FakeChild {
    fn pid(&self) -> u32 {
        self.pid
    }
    fn try_wait(&mut self) -> ChildNow {
        (self.now)()
    }
    fn detach(self: Box<Self>) {}
}

/// A label for a built command, for the order checks.
fn label(b: &Built) -> String {
    let name = b
        .program
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    if name == "wineserver" {
        return format!("server {}", b.args.join(" "));
    }
    match b.args.first().map(String::as_str) {
        Some("winecfg") => "win10".into(),
        Some(INSTALLER_EXE) => "install".into(),
        Some("reg") if b.args.get(1).map(String::as_str) == Some("add") => {
            format!("appdefault {}", b.args.get(4).cloned().unwrap_or_default())
        }
        Some(STEAM_EXE) => format!(
            "steam{}",
            b.args[1..]
                .iter()
                .map(|a| format!(" {a}"))
                .collect::<String>()
        ),
        other => format!("? {other:?}"),
    }
}

fn prefix_env(b: &Built) -> PathBuf {
    PathBuf::from(
        &b.env
            .iter()
            .rev()
            .find(|(k, _)| k == "WINEPREFIX")
            .expect("WINEPREFIX")
            .1,
    )
}

/// The fake prefix's Wine server directory (`.wine-<uid>/server-<dev>-<ino>`).
fn fake_server() -> ServerDir {
    ServerDir::new(501, 1, 2)
}

/// The start time the fake gives a process of another prefix (Porting Kit, CrossOver): it holds
/// another server directory. Every other process the fake lists holds ours (ADR-011 T1).
const OTHER_PREFIX: u64 = 77;

/// A process running `program` from Steam's folder in the Steam prefix at `prefix`: ours when
/// `prefix` is a Steam prefix of the app (`.../native/steam/prefix`), another app's otherwise.
fn steam_proc(prefix: &Path, pid: u32, program: &str) -> ProcInfo {
    ProcInfo {
        pid,
        cmd: vec![format!(r"C:\Program Files (x86)\Steam\{program}")],
        start_time: if prefix.ends_with("native/steam/prefix") {
            0
        } else {
            OTHER_PREFIX
        },
        wine: false,
    }
}

impl ProcSys for Fake {
    fn processes(&self) -> Vec<ProcInfo> {
        let mut w = self.w.lock().unwrap();
        w.lists += 1;
        if let Some((n, change)) = w.at_look.take() {
            if n <= 1 {
                change(&mut w);
            } else {
                w.at_look = Some((n - 1, change));
            }
        }
        w.procs.clone()
    }
    fn server_dir(&self, _prefix: &Path) -> Option<ServerDir> {
        (!self.w.lock().unwrap().no_server_dir).then(fake_server)
    }
    fn region_walk(
        &self,
        pid: u32,
        from: u64,
        _max_calls: u32,
        budget: Duration,
        hit: &dyn Fn(&Path) -> bool,
    ) -> WalkStep {
        if self.w.lock().unwrap().mapped.contains(&pid)
            && hit(Path::new("/private/tmp/.wine-501/server-1-2/tmpmap-1"))
        {
            return WalkStep {
                end: WalkEnd::Hit,
                next: from + 1,
                calls: 1,
                spent: Duration::from_millis(1),
            };
        }
        if !self.w.lock().unwrap().endless.contains(&pid) {
            return WalkStep::failed(from);
        }
        WalkStep {
            end: WalkEnd::TimeBound,
            next: from + 1,
            calls: 1,
            spent: budget,
        }
    }
    fn signal_if(&self, pid: u32, start_time: u64, kill: bool) -> bool {
        let mut w = self.w.lock().unwrap();
        if w.pid_reused {
            for p in w.procs.iter_mut().filter(|p| p.pid == pid) {
                p.start_time += 1;
            }
        }
        if !w
            .procs
            .iter()
            .any(|p| p.pid == pid && p.start_time == start_time)
        {
            return false;
        }
        w.signals.push(format!(
            "{} {pid}",
            if kill { "SIGKILL" } else { "SIGTERM" }
        ));
        // what the server does not reach ignores SIGTERM too
        if (kill || !w.unreached.contains(&pid)) && !w.immortal.contains(&pid) {
            w.procs.retain(|p| p.pid != pid);
        }
        true
    }
    fn descriptor_paths(&self, pid: u32) -> Option<Vec<PathBuf>> {
        let w = self.w.lock().unwrap();
        if w.unreadable.contains(&pid) {
            return None;
        }
        if w.endless.contains(&pid) || w.mapped.contains(&pid) {
            return Some(Vec::new());
        }
        let p = w.procs.iter().find(|p| p.pid == pid)?;
        let server = if p.start_time == OTHER_PREFIX {
            "server-1-99"
        } else {
            "server-1-2"
        };
        Some(vec![PathBuf::from(format!(
            "/private/tmp/.wine-501/{server}/tmpmap-1"
        ))])
    }
}

impl SteamSys for Fake {
    fn windows(&self) -> Option<Vec<MacWindow>> {
        self.w.lock().unwrap().windows.clone()
    }
    fn in_dock(&self, pid: u32) -> bool {
        self.w.lock().unwrap().dock.contains(&pid)
    }
    fn free_space(&self, _path: &Path) -> Option<u64> {
        self.w.lock().unwrap().free
    }
    fn engine_wine(&self) -> Option<PathBuf> {
        self.w
            .lock()
            .unwrap()
            .engine_on_mac
            .then(|| self.engine.clone())
    }
    fn fetch_engine(&self, log: &dyn Fn(&str), cancel: &AtomicBool) -> Result<PathBuf, String> {
        let mut w = self.w.lock().unwrap();
        if w.stop_in_engine {
            log("  10%");
            cancel.store(true, Ordering::SeqCst);
            return Err(super::super::engines::CANCELLED.into());
        }
        if w.engine_on_mac {
            return Ok(self.engine.clone());
        }
        if w.engine_fails {
            return Err("download failed: no network".into());
        }
        log("Downloading the engine (166 MB)");
        log("  40%");
        w.engine_on_mac = true;
        Ok(self.engine.clone())
    }
    fn machine(&self) -> (bool, bool) {
        (true, false)
    }
    fn make_prefix(
        &self,
        wine: &Path,
        prefix: &Path,
        env: &[(String, String)],
        _log: &dyn Fn(&str),
    ) -> Result<(), String> {
        let mut w = self.w.lock().unwrap();
        w.prefix_wine.push(wine.to_path_buf());
        w.prefix_made_env = env.to_vec();
        drop(w);
        let _ = std::fs::remove_dir_all(prefix);
        std::fs::create_dir_all(prefix.join("dosdevices")).unwrap();
        std::fs::create_dir_all(prefix.join("drive_c/users/me")).unwrap();
        std::fs::write(prefix.join("system.reg"), "WINE REGISTRY Version 2\n").unwrap();
        std::os::unix::fs::symlink("../drive_c", prefix.join("dosdevices/c:")).unwrap();
        std::os::unix::fs::symlink("/", prefix.join("dosdevices/z:")).unwrap();
        std::os::unix::fs::symlink(
            "/Users/me/Documents",
            prefix.join("drive_c/users/me/Documents"),
        )
        .unwrap();
        Ok(())
    }
    fn fetch(&self, url: &str, max: u64, cancel: &AtomicBool) -> Result<Vec<u8>, String> {
        assert_eq!(url, INSTALLER_URL);
        assert_eq!(max, 8 << 20);
        let mut w = self.w.lock().unwrap();
        w.fetches += 1;
        if w.stop_in_installer {
            cancel.store(true, Ordering::SeqCst);
            return Err(super::super::engines::CANCELLED.into());
        }
        w.installer.clone().unwrap_or(Ok(FAKE_INSTALLER.to_vec()))
    }
    fn run(
        &self,
        cmd: &Built,
        limit: Duration,
        log: &Path,
        stop: Option<(&AtomicBool, &Built)>,
    ) -> Result<(), String> {
        let l = label(cmd);
        if l.starts_with("appdefault ") {
            let hold = self.w.lock().unwrap().hold.take();
            if let Some((reached, go_on)) = hold {
                reached.send(()).unwrap();
                go_on.recv().unwrap();
            }
        }
        if l == "server -w" {
            let hold = self.w.lock().unwrap().hold_server_wait.take();
            if let Some((reached, go_on)) = hold {
                reached.send(()).unwrap();
                go_on.recv().unwrap();
            }
        }
        let mut w = self.w.lock().unwrap();
        if l == "server -w" {
            w.at_look = w.at_look_after_stop.take();
        }
        w.seq.push(l.clone());
        w.all.push(cmd.clone());
        if l.starts_with("appdefault ") {
            // STEAM-TRAY-1: the values are kept apart from the other commands' order and limits
            w.limits.push((l.clone(), limit));
            let this_one = w.appdefault_fails_on == l.strip_prefix("appdefault ");
            let cold = w.cold_writes > 0;
            w.cold_writes = w.cold_writes.saturating_sub(1);
            if w.appdefault_fails || this_one || cold {
                return Err("timed out".into());
            }
            w.written.push(l.replace("appdefault ", ""));
            return Ok(());
        }
        w.limits.push((l.clone(), limit));
        w.calls.push(l.clone());
        w.built.push(cmd.clone());
        if w.stop_in.as_deref() == Some(l.as_str()) {
            // Stop pressed while it runs: the prefix's server is stopped, then the child ends
            let (flag, kill) = stop.expect("a Wine step of the setup can be stopped");
            flag.store(true, Ordering::SeqCst);
            w.calls.push(label(kill));
            w.built.push(kill.clone());
            return Err(super::super::engines::CANCELLED.into());
        }
        let prefix = prefix_env(cmd);
        std::fs::create_dir_all(log.parent().unwrap()).unwrap();
        let mut text = std::fs::read_to_string(log).unwrap_or_default();
        text.push_str(&format!("wine output of {l}\n"));
        std::fs::write(log, text).unwrap();
        match l.as_str() {
            "win10" if w.win10_works => {
                let reg = prefix.join("system.reg");
                let mut t = std::fs::read_to_string(&reg).unwrap();
                t.push_str("[Software\\\\Microsoft\\\\Windows NT\\\\CurrentVersion]\n\"ProductName\"=\"Microsoft Windows 10\"\n");
                std::fs::write(reg, t).unwrap();
            }
            "install" => {
                w.installer_was_there = prefix.join("drive_c/steamsetup/SteamSetup.exe").is_file();
                if w.install_works {
                    let dir = command::steam_dir(&prefix);
                    std::fs::create_dir_all(&dir).unwrap();
                    std::fs::write(dir.join("steam.exe"), b"MZ").unwrap();
                }
            }
            "steam -shutdown" if w.steam_obeys_shutdown => {
                w.procs
                    .retain(|p| !p.cmd[0].to_lowercase().contains("steam"));
            }
            "steam -applaunch 570" if w.signed_in => w.procs.push(ProcInfo {
                pid: 600,
                cmd: vec![r"C:\Program Files (x86)\Steam\steamapps\common\a game\game.exe".into()],
                start_time: 0,
                wine: false,
            }),
            // only what the prefix's own server reaches (DEF-034)
            "server -k" => {
                let left = w.unreached.clone();
                w.procs
                    .retain(|p| left.contains(&p.pid) || p.start_time == OTHER_PREFIX);
            }
            _ => {}
        }
        Ok(())
    }
    fn spawn(&self, cmd: &Built, log: &Path) -> Result<Box<dyn Spawned>, String> {
        let l = label(cmd);
        let mut w = self.w.lock().unwrap();
        w.seq.push(format!("start {l}"));
        w.all.push(cmd.clone());
        w.calls.push(format!("start {l}"));
        w.built.push(cmd.clone());
        if std::mem::take(&mut w.spawn_fails_once) || w.spawn_fails {
            return Err("cannot start".into());
        }
        std::fs::create_dir_all(log.parent().unwrap()).unwrap();
        let mut text = std::fs::read_to_string(log).unwrap_or_default();
        text.push_str("steam output\n");
        std::fs::write(log, text).unwrap();
        let prefix = prefix_env(cmd);
        let running = w.procs.iter().any(|p| p.cmd[0].ends_with("steam.exe"));
        if w.steam_starts && !running {
            w.procs.push(steam_proc(&prefix, 500, "steam.exe"));
            if w.helper {
                w.procs
                    .push(steam_proc(&prefix, 501, "bin/cef/steamwebhelper.exe"));
                w.procs.push(ProcInfo {
                    pid: 502,
                    cmd: vec!["/x/wswine.bundle/bin/wineserver".into()],
                    start_time: 0,
                    wine: false,
                });
            }
        }
        if running {
            // a hand-off: its own process ends at once
            return Ok(Box::new(FakeChild {
                pid: 700,
                now: Box::new(|| ChildNow::Exited(Some(0))),
            }));
        }
        // the child is `steam.exe` (PID 500) while the fake world lists it
        let world = self.w.clone();
        Ok(Box::new(FakeChild {
            pid: 500,
            now: Box::new(move || {
                if world.lock().unwrap().procs.iter().any(|p| p.pid == 500) {
                    ChildNow::Running
                } else {
                    ChildNow::Exited(Some(0))
                }
            }),
        }))
    }
    fn query(&self, cmd: &Built, _limit: Duration, _log: &Path) -> Result<String, String> {
        let hold = self.w.lock().unwrap().hold_query.take();
        if let Some((reached, go_on)) = hold {
            reached.send(()).unwrap();
            go_on.recv().unwrap();
        }
        let mut w = self.w.lock().unwrap();
        w.seq.push("query".into());
        w.all.push(cmd.clone());
        if w.signed_in {
            return Ok("    ActiveUser    REG_DWORD    0x1\n".into());
        }
        Err("this machine cannot run a query".into())
    }
    fn steam_engine_ensure(&self, stock: &Path, prune: bool) -> EngineChoice {
        let hold = self.w.lock().unwrap().hold_ensure.take();
        if let Some((reached, go_on)) = hold {
            reached.send(()).unwrap();
            go_on.recv().unwrap();
        }
        let mut w = self.w.lock().unwrap();
        w.seq.push("ensure".into());
        w.prunes.push(prune);
        match w.copy.clone() {
            Some(copy) => {
                w.copy_ready = true;
                fake_copy_choice(&copy)
            }
            None => EngineChoice::stock(stock, "no-pairing"),
        }
    }
    fn steam_engine_look(&self, stock: &Path) -> EngineChoice {
        let mut w = self.w.lock().unwrap();
        w.seq.push("look".into());
        match w.copy.clone() {
            Some(copy) if w.copy_ready => fake_copy_choice(&copy),
            _ => EngineChoice::stock(stock, "no-copy"),
        }
    }
}

/// The fake's patched copy.
fn fake_copy_choice(copy: &Path) -> EngineChoice {
    EngineChoice {
        wine: copy.to_path_buf(),
        patched: true,
        reason: None,
        build: Some("sikarugir-10.0, winemac 0123456789ab".into()),
        made_ms: None,
    }
}

/// A data folder with the engine's files (a fake bundle with its libraries), a Steam for Mac
/// folder and a library file beside it, and a fake machine where everything works.
struct Bed {
    root: PathBuf,
    paths: Paths,
    fake: Fake,
}

impl Bed {
    fn new(name: &str) -> Bed {
        let root = temp(name);
        let data = root.join("data");
        let paths = Paths::new(&data);
        let bundle = paths
            .native_dir()
            .join("engines/sikarugir-10.0/wswine.bundle");
        std::fs::create_dir_all(bundle.join("bin")).unwrap();
        std::fs::create_dir_all(bundle.join("lib/external")).unwrap();
        std::fs::write(bundle.join("bin/wine"), b"#!").unwrap();
        std::fs::write(bundle.join("bin/wineserver"), b"#!").unwrap();
        // Steam for Mac of the person, which must never be touched (REQ-STEAM-11)
        let mac = root.join("home/Library/Application Support/Steam");
        std::fs::create_dir_all(mac.join("config")).unwrap();
        std::fs::write(mac.join("config/loginusers.vdf"), "mac steam login").unwrap();
        std::fs::write(paths.library_file(), r#"{"steam:1":{"play_secs":60}}"#).ok();
        std::fs::create_dir_all(paths.library_file().parent().unwrap()).unwrap();
        std::fs::write(paths.library_file(), r#"{"steam:1":{"play_secs":60}}"#).unwrap();
        let fake = Fake {
            w: Arc::new(Mutex::new(World {
                free: Some(100_000_000_000),
                win10_works: true,
                install_works: true,
                steam_starts: true,
                helper: true,
                steam_obeys_shutdown: true,
                ..World::default()
            })),
            engine: bundle.join("bin/wine"),
        };
        Bed { root, paths, fake }
    }

    fn adapter(&self) -> SteamAdapter {
        let t = Duration::from_millis(1);
        SteamAdapter::with_sys(self.paths.clone(), Box::new(self.fake.clone()))
            .with_pins(vec![sha(FAKE_INSTALLER)])
            .with_timing(Timing {
                first_start: Duration::from_millis(300),
                early_end: Duration::from_millis(100),
                poll: t,
                install: t,
                windows10: t,
                shutdown_handoff: t,
                shutdown_steam: Duration::from_millis(50),
                shutdown_kill: t,
                shutdown_server: t,
                shutdown_leftover: limits::SHUTDOWN_LEFTOVER,
                shutdown_start: limits::SHUTDOWN_START,
                remove_server: t,
            })
            .deleting_now()
    }

    fn w(&self) -> std::sync::MutexGuard<'_, World> {
        self.fake.w.lock().unwrap()
    }

    fn mac_steam(&self) -> PathBuf {
        self.root.join("home/Library/Application Support/Steam")
    }

    fn done(self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

type SetupOutcome = (
    Result<vuretro_core::steam::SteamStatus, vuretro_core::steam::SteamIssue>,
    Vec<(SetupStep, Option<u8>)>,
);

fn setup(a: &SteamAdapter) -> SetupOutcome {
    let seen = Mutex::new(Vec::new());
    let r = a.setup(&AtomicBool::new(false), &|s, p| {
        seen.lock().unwrap().push((s, p))
    });
    (r, seen.into_inner().unwrap())
}

// ---- the command builder (tech design 3.2, 10) ----

#[test]
fn every_steam_command_runs_the_engines_own_wine_with_its_environment_and_never_login() {
    let bed = Bed::new("cmd");
    let wine = bed.fake.engine.clone();
    let prefix = command::prefix_of(&bed.paths);
    let actions = [
        Action::SetWindows10,
        Action::Install,
        Action::Steam(SteamArg::Plain),
        Action::Steam(SteamArg::Silent),
        Action::Steam(SteamArg::Shutdown),
        Action::Steam(SteamArg::AppLaunch(1234560)),
        Action::Steam(SteamArg::Uninstall(1234560)),
        Action::ServerKill,
        Action::ServerWait,
        Action::RegQueryActiveUser,
        // STEAM-TRAY-1 U-12
        Action::SetAppDefault(AppExe::Steam, AppDefault::ShowInDock),
        Action::SetAppDefault(AppExe::Steam, AppDefault::ShowTrayIcon),
        Action::SetAppDefault(AppExe::SteamWebHelper, AppDefault::DockWhileWindow),
    ];
    let bin = wine.parent().unwrap().to_path_buf();
    for action in actions {
        let b = build(&bed.paths, &wine, (true, false), action);
        assert!(b.program.is_absolute(), "{action:?}");
        assert_eq!(
            b.program.parent().unwrap(),
            bin,
            "the same engine for {action:?}"
        );
        for sys in ["/usr/bin", "/bin", "/usr/sbin", "/sbin"] {
            assert!(!b.program.starts_with(sys), "{action:?} starts from {sys}");
        }
        let env = |k: &str| {
            b.env
                .iter()
                .rev()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.clone())
        };
        let dyld = env("DYLD_FALLBACK_LIBRARY_PATH").expect("DYLD_FALLBACK_LIBRARY_PATH");
        assert!(dyld.contains("wswine.bundle/lib/external"), "{dyld}");
        assert_eq!(env("WINEPREFIX").map(PathBuf::from), Some(prefix.clone()));
        assert!(env("WINEDEBUG").is_some());
        assert_eq!(env("WINEDLLOVERRIDES").as_deref(), Some("mscoree,mshtml="));
        assert_eq!(
            env("WINEMSYNC").as_deref(),
            Some("1"),
            "Sikarugir on an Apple chip"
        );
        for a in &b.args {
            assert!(!a.to_lowercase().contains("-login"), "{action:?}: {a}");
        }
        let c = b.command();
        assert_eq!(Path::new(c.get_program()), b.program);
    }
    let args = |a| build(&bed.paths, &wine, (false, false), a).args;
    assert_eq!(args(Action::SetWindows10), ["winecfg", "/v", "win10"]);
    assert_eq!(args(Action::Install), [INSTALLER_EXE, "/S"]);
    assert_eq!(
        args(Action::RegQueryActiveUser),
        [
            "reg",
            "query",
            r"HKCU\Software\Valve\Steam\ActiveProcess",
            "/v",
            "ActiveUser"
        ]
    );
    let reg = build(&bed.paths, &wine, (true, false), Action::RegQueryActiveUser);
    assert_eq!(reg.program, wine, "the engine's own wine");
    assert!(reg
        .env
        .iter()
        .any(|(k, v)| k == "WINEDEBUG" && v.contains("-all")));
    assert_eq!(args(Action::Steam(SteamArg::Plain)), [STEAM_EXE]);
    assert_eq!(
        args(Action::Steam(SteamArg::Silent)),
        [STEAM_EXE, "-silent"]
    );
    assert_eq!(
        args(Action::Steam(SteamArg::Shutdown)),
        [STEAM_EXE, "-shutdown"]
    );
    assert_eq!(
        args(Action::Steam(SteamArg::AppLaunch(7))),
        [STEAM_EXE, "-applaunch", "7"]
    );
    assert_eq!(
        args(Action::Steam(SteamArg::Uninstall(7))),
        // the prefix's own URL handler form, `steam.exe -- "%1"` (revision 2026-12-23, ruling 6)
        [STEAM_EXE, "--", "steam://uninstall/7"]
    );
    assert_eq!(args(Action::ServerKill), ["-k"]);
    assert_eq!(args(Action::ServerWait), ["-w"]);
    // STEAM-TRAY-1 U-12: the two values, exactly, for steam.exe only, in the prefix's C:
    for (value, name) in [
        (AppDefault::ShowInDock, "ShowInDock"),
        (AppDefault::ShowTrayIcon, "ShowTrayIcon"),
    ] {
        let b = build(
            &bed.paths,
            &wine,
            (true, false),
            Action::SetAppDefault(AppExe::Steam, value),
        );
        assert_eq!(
            b.args,
            [
                "reg",
                "add",
                r"HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver",
                "/v",
                name,
                "/t",
                "REG_SZ",
                "/d",
                "n",
                "/f"
            ]
        );
        assert_eq!(b.program, wine, "the engine's own wine");
        assert_eq!(b.cwd, prefix.join("drive_c"));
    }
    assert_eq!(
        APPDEFAULTS,
        [
            (AppExe::Steam, AppDefault::ShowInDock),
            (AppExe::Steam, AppDefault::ShowTrayIcon),
            // STEAM-DOCK-2 U-23: the third row, last
            (AppExe::SteamWebHelper, AppDefault::DockWhileWindow),
        ]
    );
    let server = build(&bed.paths, &wine, (false, false), Action::ServerKill);
    assert_eq!(server.program, bin.join("wineserver"));
    assert!(
        !build(&bed.paths, &wine, (false, false), Action::Install)
            .env
            .iter()
            .any(|(k, _)| k == "WINEMSYNC"),
        "no msync off an Apple chip"
    );
    bed.done();
}

#[test]
fn every_steam_command_carries_the_same_environment() {
    // RULE-WINE-50 (revision 2026-12-23, ruling 6): a launcher without the running server's
    // variables crashed with SIGFPE (exit 136); only the arguments and the folder may differ
    let bed = Bed::new("same-env");
    let wine = bed.fake.engine.clone();
    let actions = [
        Action::Steam(SteamArg::Silent),
        Action::Steam(SteamArg::Plain),
        Action::Steam(SteamArg::AppLaunch(1226360)),
        Action::Steam(SteamArg::Uninstall(1226360)),
        Action::Steam(SteamArg::Shutdown),
        Action::ServerKill,
        Action::ServerWait,
        Action::RegQueryActiveUser,
        Action::SetWindows10,
        Action::Install,
        // STEAM-TRAY-1 U-12
        Action::SetAppDefault(AppExe::Steam, AppDefault::ShowInDock),
        Action::SetAppDefault(AppExe::Steam, AppDefault::ShowTrayIcon),
        Action::SetAppDefault(AppExe::SteamWebHelper, AppDefault::DockWhileWindow),
    ];
    for machine in [(true, false), (true, true), (false, false), (false, true)] {
        let first = build(&bed.paths, &wine, machine, actions[0]).env;
        assert!(first.iter().any(|(k, _)| k == "WINEPREFIX"));
        for action in &actions[1..] {
            assert_eq!(
                build(&bed.paths, &wine, machine, *action).env,
                first,
                "{action:?} on {machine:?}"
            );
        }
    }
    // every Steam command is run in Steam's folder
    let steam_dir = command::steam_dir(&command::prefix_of(&bed.paths));
    for arg in [
        SteamArg::Silent,
        SteamArg::Plain,
        SteamArg::AppLaunch(1),
        SteamArg::Uninstall(1),
        SteamArg::Shutdown,
    ] {
        assert_eq!(
            build(&bed.paths, &wine, (true, false), Action::Steam(arg)).cwd,
            steam_dir
        );
    }
    bed.done();
}

// ---- setup (REQ-STEAM-04..07; tech design 3.1) ----

#[test]
fn a_setup_from_nothing_makes_a_sandboxed_windows_10_prefix_installs_steam_and_starts_it() {
    let bed = Bed::new("whole");
    let a = bed.adapter();
    let (r, seen) = setup(&a);
    assert_eq!(r.unwrap().state, SteamState::SignedOut);
    let steps: Vec<SetupStep> = seen.iter().map(|(s, _)| *s).collect();
    let mut order = steps.clone();
    order.dedup();
    assert_eq!(
        order,
        [
            SetupStep::Space,
            SetupStep::Engine,
            SetupStep::Prefix,
            SetupStep::Windows10,
            SetupStep::Download,
            SetupStep::Install,
            SetupStep::FirstStart
        ]
    );
    assert!(
        seen.contains(&(SetupStep::Engine, Some(40))),
        "the engine's percentage"
    );
    let rec = SetupRecord::parse(&std::fs::read_to_string(a.state_file()).unwrap()).unwrap();
    assert!(rec.complete(), "{rec:?}");
    assert_eq!(rec.engine, "sikarugir-10.0");
    assert_eq!(rec.installer_sha256, Some(sha(FAKE_INSTALLER)));
    let prefix = a.prefix();
    assert!(
        prefix.join("dosdevices/z:").symlink_metadata().is_err(),
        "no z:"
    );
    let docs = prefix.join("drive_c/users/me/Documents");
    assert!(
        docs.symlink_metadata().unwrap().is_dir(),
        "a real folder, not a link"
    );
    let reg = std::fs::read_to_string(prefix.join("system.reg")).unwrap();
    assert!(reg.contains("\"ProductName\"=\"Microsoft Windows 10\""));
    assert!(
        !prefix.join("drive_c/steamsetup").exists(),
        "the installer copy is deleted"
    );
    let w = bed.w();
    assert!(w.installer_was_there);
    assert_eq!(
        w.calls,
        ["win10", "server -w", "install", "start steam"],
        "Windows 10 before the installer, the installer before Steam"
    );
    // one engine for everything
    let bin = bed.fake.engine.parent().unwrap();
    assert!(w.built.iter().all(|b| b.program.parent().unwrap() == bin));
    assert_eq!(w.prefix_wine, std::slice::from_ref(&bed.fake.engine));
    drop(w);
    let log = std::fs::read_to_string(a.setup_log()).unwrap();
    assert!(log.contains("firstStart"), "{log}");
    drop(a);
    bed.done();
}

#[test]
fn an_installer_that_fails_verification_never_runs_and_leaves_nothing_behind() {
    for (what, body) in [
        ("hash", Ok(b"MZ something else".to_vec())),
        ("size", Ok(vec![0u8; (8 << 20) + 1])),
    ] {
        let bed = Bed::new(&format!("unverified-{what}"));
        let a = if what == "size" {
            let big = vec![0u8; (8 << 20) + 1];
            bed.adapter().with_pins(vec![sha(&big)])
        } else {
            bed.adapter()
        };
        bed.w().installer = Some(body);
        let (r, _) = setup(&a);
        let e = r.unwrap_err();
        assert_eq!(e.kind, IssueKind::InstallerUnverified, "{what}");
        assert_eq!(e.log.as_deref().map(PathBuf::from), Some(a.setup_log()));
        assert!(!bed.w().calls.contains(&"install".to_string()), "{what}");
        assert!(!a.prefix().join("drive_c/steamsetup").exists(), "{what}");
        let rec = SetupRecord::parse(&std::fs::read_to_string(a.state_file()).unwrap()).unwrap();
        assert_eq!(rec.done, ["engine", "prefix", "windows10"], "{what}");
        // a retry with the right file goes on from there (REQ-STEAM-07)
        bed.w().installer = None;
        let a = a.with_pins(vec![sha(FAKE_INSTALLER)]);
        let (r, seen) = setup(&a);
        assert_eq!(r.unwrap().state, SteamState::SignedOut, "{what}");
        assert!(
            !seen.iter().any(|(s, _)| *s == SetupStep::Prefix),
            "{what}: prefix kept"
        );
        assert_eq!(bed.w().prefix_wine.len(), 1, "{what}");
        drop(a);
        bed.done();
    }
}

#[test]
fn each_failure_of_the_setup_has_its_kind() {
    // the network is down for the installer
    let bed = Bed::new("fail-net");
    bed.w().installer = Some(Err("download failed: dns".into()));
    let (r, _) = setup(&bed.adapter());
    assert_eq!(r.unwrap_err().kind, IssueKind::InstallerDownload);
    bed.done();
    // the engine cannot be fetched
    let bed = Bed::new("fail-engine");
    bed.w().engine_fails = true;
    let (r, _) = setup(&bed.adapter());
    assert_eq!(r.unwrap_err().kind, IssueKind::EngineDownload);
    bed.done();
    // Windows 10 did not stick
    let bed = Bed::new("fail-win10");
    bed.w().win10_works = false;
    let (r, _) = setup(&bed.adapter());
    assert_eq!(r.unwrap_err().kind, IssueKind::InstallFailed);
    assert_eq!(bed.w().fetches, 0, "nothing downloaded after it");
    bed.done();
    // the installer left no steam.exe
    let bed = Bed::new("fail-install");
    bed.w().install_works = false;
    let a = bed.adapter();
    let (r, _) = setup(&a);
    assert_eq!(r.unwrap_err().kind, IssueKind::InstallFailed);
    assert!(!a.prefix().join("drive_c/steamsetup").exists());
    drop(a);
    bed.done();
    // Steam ends at once
    let bed = Bed::new("fail-start");
    bed.w().steam_starts = false;
    let a = bed.adapter();
    let (r, _) = setup(&a);
    let e = r.unwrap_err();
    assert_eq!(e.kind, IssueKind::SteamDidNotStart);
    assert_eq!(e.log.as_deref().map(PathBuf::from), Some(a.steam_log()));
    drop(a);
    bed.done();
    // Steam runs but its UI process never comes
    let bed = Bed::new("fail-window");
    bed.w().helper = false;
    let (r, _) = setup(&bed.adapter());
    assert_eq!(r.unwrap_err().kind, IssueKind::NoWindow);
    bed.done();
    // the start itself fails
    let bed = Bed::new("fail-spawn");
    bed.w().spawn_fails = true;
    let (r, _) = setup(&bed.adapter());
    assert_eq!(r.unwrap_err().kind, IssueKind::SteamDidNotStart);
    bed.done();
}

#[test]
fn too_little_space_stops_the_setup_before_anything_is_made() {
    let bed = Bed::new("space");
    bed.w().free = Some(2_000_000_000);
    let a = bed.adapter();
    let (r, _) = setup(&a);
    let e = r.unwrap_err();
    assert_eq!(e.kind, IssueKind::NoSpace);
    assert_eq!(e.needed, Some(5_000_000_000), "engine missing: 4 GB + 1 GB");
    assert_eq!(e.free, Some(2_000_000_000));
    assert!(!a.dir().exists(), "nothing made");
    assert!(bed.w().calls.is_empty());
    // unreadable: it goes on
    bed.w().free = None;
    assert!(setup(&a).0.is_ok());
    drop(a);
    bed.done();
}

#[test]
fn a_half_made_setup_completes_on_the_next_run_and_a_missing_registry_makes_the_prefix_again() {
    let bed = Bed::new("resume");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    std::fs::create_dir_all(a.prefix()).unwrap();
    // marks say the prefix is done, but its registry is gone (the folder was emptied)
    std::fs::write(
        a.state_file(),
        r#"{"version":1,"engine":"sikarugir-10.0","done":["engine","prefix","windows10"],"created":5}"#,
    )
    .unwrap();
    let (r, seen) = setup(&a);
    assert!(r.is_ok());
    assert!(
        seen.iter().any(|(s, _)| *s == SetupStep::Prefix),
        "prefix made again"
    );
    let rec = SetupRecord::parse(&std::fs::read_to_string(a.state_file()).unwrap()).unwrap();
    assert!(rec.complete());
    assert_eq!(rec.created, 5, "the setup keeps its start time");
    // only the first start missing: nothing downloaded or installed again
    std::fs::write(
        a.state_file(),
        r#"{"version":1,"engine":"sikarugir-10.0","done":["engine","prefix","windows10","installer"]}"#,
    )
    .unwrap();
    bed.w().procs.clear();
    bed.w().calls.clear();
    let fetches = bed.w().fetches;
    let (r, _) = setup(&a);
    assert!(r.is_ok());
    assert_eq!(bed.w().calls, ["start steam"]);
    assert_eq!(bed.w().fetches, fetches);
    drop(a);
    bed.done();
}

#[test]
fn a_cancelled_setup_runs_nothing_more_and_keeps_its_marks() {
    let bed = Bed::new("cancel");
    let a = bed.adapter();
    let r = a.setup(&AtomicBool::new(true), &|_, _| {});
    assert_eq!(r.unwrap_err().kind, IssueKind::Cancelled);
    assert!(bed.w().calls.is_empty());
    drop(a);
    bed.done();
}

#[test]
fn a_setup_of_a_newer_app_is_never_rewritten() {
    let bed = Bed::new("newer");
    let a = bed.adapter();
    std::fs::create_dir_all(a.dir()).unwrap();
    let text = r#"{"version":2,"engine":"sikarugir-11","done":["engine"]}"#;
    std::fs::write(a.state_file(), text).unwrap();
    assert_eq!(a.status().state, SteamState::Incomplete);
    let (r, _) = setup(&a);
    assert_eq!(r.unwrap_err().kind, IssueKind::Other);
    assert_eq!(std::fs::read_to_string(a.state_file()).unwrap(), text);
    assert!(bed.w().calls.is_empty());
    drop(a);
    bed.done();
}

#[test]
fn the_setup_log_is_capped_and_a_leftover_removal_is_swept() {
    let bed = Bed::new("logcap");
    let a = bed.adapter();
    std::fs::create_dir_all(bed.paths.logs_dir()).unwrap();
    std::fs::write(a.setup_log(), vec![b'x'; 300 << 10]).unwrap();
    let left = bed.paths.native_dir().join(".steam-del-123");
    std::fs::create_dir_all(left.join("prefix")).unwrap();
    assert!(setup(&a).0.is_ok());
    assert!(std::fs::metadata(a.setup_log()).unwrap().len() < 256 << 10);
    assert!(!left.exists(), "a removal a crash left is deleted");
    drop(a);
    bed.done();
}

// ---- status, the probe (tech design 4.1, 4.2) ----

#[test]
fn the_status_follows_the_marks_and_the_processes_of_the_steam_prefix_only() {
    let bed = Bed::new("status");
    let a = bed.adapter();
    let s = a.status();
    assert!(s.available);
    assert_eq!(s.state, SteamState::NotSetUp);
    assert_eq!(s.games, 0);
    std::fs::create_dir_all(a.dir()).unwrap();
    std::fs::write(
        a.state_file(),
        r#"{"version":1,"engine":"sikarugir-10.0","done":["engine"]}"#,
    )
    .unwrap();
    assert_eq!(a.status().state, SteamState::Incomplete);
    std::fs::write(
        a.state_file(),
        r#"{"version":1,"engine":"sikarugir-10.0","done":["engine","prefix","windows10","installer","client"]}"#,
    )
    .unwrap();
    assert_eq!(a.status().state, SteamState::Stopped);
    // a Steam of another Wine (Porting Kit, CrossOver) is not ours
    bed.w()
        .procs
        .push(steam_proc(Path::new("/other/prefix"), 9, "steam.exe"));
    assert_eq!(a.status().state, SteamState::Stopped);
    assert!(!a.has_processes());
    bed.w().procs.push(steam_proc(&a.prefix(), 10, "steam.exe"));
    assert_eq!(a.status().state, SteamState::Starting);
    assert!(a.has_processes());
    bed.w().procs.push(steam_proc(
        &a.prefix(),
        11,
        "bin/cef/cef.win7x64/steamwebhelper.exe",
    ));
    assert_eq!(
        a.status().state,
        SteamState::SignedOut,
        "signed in is not known in slice 1"
    );
    drop(a);
    bed.done();
}

#[test]
fn the_probe_ties_processes_by_the_prefixs_server_and_classifies_by_program() {
    // ADR-011 T1 replaces slice 1's environment rule (TA conformance slice 3, seam 5): a running
    // Steam is seen as Steam, never as stopped (STEAM-STATE-1)
    let prefix = Path::new("/d/native/steam/prefix");
    let fake = Fake {
        w: Arc::new(Mutex::new(World::default())),
        engine: PathBuf::from("/x/bin/wine"),
    };
    let look = |procs: Vec<ProcInfo>| {
        fake.w.lock().unwrap().procs = procs.clone();
        probe::classify(&fake, &Tie::default(), prefix, &procs)
    };
    let win = |pid: u32, cmd: &str, start_time: u64| ProcInfo {
        pid,
        cmd: vec![cmd.into()],
        start_time,
        wine: false,
    };
    let p = look(vec![win(1, r"C:\PROGRAM FILES (X86)\STEAM\Steam.exe", 0)]);
    assert!(p.steam && !p.helper && p.any);
    let p = look(vec![win(
        2,
        r"C:\Program Files (x86)\Steam\bin\cef\cef.win7x64\steamwebhelper.exe",
        0,
    )]);
    assert!(p.helper && !p.steam);
    // the server of the prefix alone (a Mac program holding its directory): something runs
    let p = look(vec![win(3, "/x/bin/wineserver", 0)]);
    assert!(p.any && !p.steam && !p.helper);
    // another prefix's Steam and server (the same Windows path, another server directory)
    assert_eq!(
        look(vec![
            win(4, r"C:\Program Files (x86)\Steam\steam.exe", OTHER_PREFIX),
            win(6, "/x/bin/wineserver", OTHER_PREFIX),
        ]),
        vuretro_core::steam::Probe::default()
    );
    // a Mac program is never a candidate, whatever it holds
    assert_eq!(
        look(vec![win(5, "/bin/zsh", 0)]),
        vuretro_core::steam::Probe::default()
    );
    assert_eq!(look(vec![]), vuretro_core::steam::Probe::default());
    // a program called steam.exe.bak is not Steam
    let p = look(vec![win(7, r"C:\x\steam.exe.bak", 0)]);
    assert!(!p.steam && p.any);
}

#[test]
fn without_the_prefixs_server_directory_nothing_is_the_prefixs() {
    // the prefix cannot be read: fail closed (ADR-011)
    struct Blind(Fake);
    impl ProcSys for Blind {
        fn processes(&self) -> Vec<ProcInfo> {
            self.0.processes()
        }
        fn descriptor_paths(&self, pid: u32) -> Option<Vec<PathBuf>> {
            self.0.descriptor_paths(pid)
        }
    }

    impl SteamSys for Blind {
        fn free_space(&self, p: &Path) -> Option<u64> {
            self.0.free_space(p)
        }
        fn engine_wine(&self) -> Option<PathBuf> {
            self.0.engine_wine()
        }
        fn fetch_engine(&self, log: &dyn Fn(&str), c: &AtomicBool) -> Result<PathBuf, String> {
            self.0.fetch_engine(log, c)
        }
        fn machine(&self) -> (bool, bool) {
            self.0.machine()
        }
        fn make_prefix(
            &self,
            w: &Path,
            p: &Path,
            e: &[(String, String)],
            l: &dyn Fn(&str),
        ) -> Result<(), String> {
            self.0.make_prefix(w, p, e, l)
        }
        fn fetch(&self, u: &str, m: u64, c: &AtomicBool) -> Result<Vec<u8>, String> {
            self.0.fetch(u, m, c)
        }
        fn run(
            &self,
            b: &Built,
            l: Duration,
            g: &Path,
            s: Option<(&AtomicBool, &Built)>,
        ) -> Result<(), String> {
            self.0.run(b, l, g, s)
        }
        fn spawn(&self, b: &Built, l: &Path) -> Result<Box<dyn Spawned>, String> {
            self.0.spawn(b, l)
        }
    }
    let bed = Bed::new("blind");
    let prefix = command::prefix_of(&bed.paths);
    bed.w().procs = vec![
        steam_proc(&prefix, 1, "steam.exe"),
        ProcInfo {
            pid: 2,
            cmd: vec!["/x/bin/wineserver".into()],
            start_time: 0,
            wine: false,
        },
    ];
    let procs = bed.w().procs.clone();
    assert_eq!(
        probe::classify(&Blind(bed.fake.clone()), &Tie::default(), &prefix, &procs),
        vuretro_core::steam::Probe::default()
    );
    bed.done();
}

// ---- Open Steam, shutdown (REQ-STEAM-14, -26; tech design 4.3, 4.5) ----

fn set_up(a: &SteamAdapter) {
    std::fs::create_dir_all(command::steam_dir(&a.prefix())).unwrap();
    std::fs::write(command::steam_dir(&a.prefix()).join("steam.exe"), b"MZ").unwrap();
    std::fs::write(
        a.state_file(),
        r#"{"version":1,"engine":"sikarugir-10.0","done":["engine","prefix","windows10","installer","client"]}"#,
    )
    .unwrap();
}

#[test]
fn open_steam_starts_it_with_a_fresh_log_or_hands_the_request_to_the_running_one() {
    let bed = Bed::new("open");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    std::fs::create_dir_all(bed.paths.logs_dir()).unwrap();
    std::fs::write(a.steam_log(), "an old run\n").unwrap();
    a.open().unwrap();
    assert_eq!(bed.w().calls, ["start steam"]);
    let log = std::fs::read_to_string(a.steam_log()).unwrap();
    assert!(!log.contains("an old run"), "a new log when Steam starts");
    // kept as the previous log (TA r9 test result ruling 3)
    assert!(
        std::fs::read_to_string(bed.paths.logs_dir().join("steam.log.1"))
            .unwrap()
            .contains("an old run")
    );
    a.open().unwrap();
    assert_eq!(bed.w().calls, ["start steam", "start steam"]);
    assert!(std::fs::read_to_string(a.steam_log())
        .unwrap()
        .contains("steam output\nsteam output"));
    // no keystroke, no osascript: only the engine's own wine was started
    let bin = bed.fake.engine.parent().unwrap();
    assert!(bed
        .w()
        .built
        .iter()
        .all(|b| b.program.parent().unwrap() == bin));
    bed.w().spawn_fails = true;
    bed.w().procs.clear();
    let e = a.open().unwrap_err();
    assert_eq!(e.kind, IssueKind::SteamDidNotStart);
    assert_eq!(e.log.as_deref().map(PathBuf::from), Some(a.steam_log()));
    drop(a);
    bed.done();
}

#[test]
fn a_cold_start_keeps_the_previous_log_and_its_failure_line_in_steam_log_1() {
    // TA r9 test result ruling 3: rotate at a Steam start instead of emptying
    let bed = Bed::new("rotate");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    std::fs::create_dir_all(bed.paths.logs_dir()).unwrap();
    let failure = "Play failure tie: 4 processes; walks: 0 tied, 2 partial (cursor), 1 not tied; spawned child alive: no, exit code: none";
    std::fs::write(a.steam_log(), format!("{failure}\n")).unwrap();
    let previous = bed.paths.logs_dir().join("steam.log.1");
    a.open().unwrap();
    let now = std::fs::read_to_string(a.steam_log()).unwrap();
    assert!(
        !now.contains(failure) && now.contains("steam output"),
        "{now}"
    );
    assert!(std::fs::read_to_string(&previous)
        .unwrap()
        .contains(failure));
    // Steam ended; the next cold start keeps only the one before it
    bed.w().procs.clear();
    a.open().unwrap();
    let kept = std::fs::read_to_string(&previous).unwrap();
    assert!(
        kept.contains("steam output") && !kept.contains(failure),
        "{kept}"
    );
    // each file stays under the cap
    bed.w().procs.clear();
    std::fs::write(a.steam_log(), vec![b'x'; 2 << 20]).unwrap();
    a.open().unwrap();
    assert!(std::fs::metadata(&previous).unwrap().len() <= log::STEAM_CAP);
    drop(a);
    bed.done();
}

#[test]
fn open_steam_without_steam_on_the_disk_says_it_is_not_set_up() {
    let bed = Bed::new("open-none");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    assert_eq!(a.open().unwrap_err().kind, IssueKind::NotSetUp);
    assert!(bed.w().calls.is_empty());
    drop(a);
    bed.done();
}

// ---- The games Steam installed, through the one Steam port (slice 2; TA ruling 1, TD 7.1) ----

/// Spacewar (480) and the redistributables (228980) as gate G-1 B0 left them, in the setup's
/// Steam folder (real files, account values blanked: library/fixtures/README.md).
fn put_g1_manifests(a: &SteamAdapter) -> PathBuf {
    let apps = command::steam_dir(&a.prefix()).join("steamapps");
    std::fs::create_dir_all(apps.join("common/Spacewar")).unwrap();
    std::fs::create_dir_all(apps.join("common/Steamworks Shared")).unwrap();
    std::fs::write(
        apps.join("libraryfolders.vdf"),
        include_str!("fixtures/libraryfolders.vdf"),
    )
    .unwrap();
    std::fs::write(
        apps.join("appmanifest_480.acf"),
        include_str!("fixtures/appmanifest_480.acf"),
    )
    .unwrap();
    std::fs::write(
        apps.join("appmanifest_228980.acf"),
        include_str!("fixtures/appmanifest_228980.acf"),
    )
    .unwrap();
    apps
}

#[test]
fn the_steam_adapter_lists_the_games_of_its_setup_and_their_stamp() {
    let bed = Bed::new("games");
    let a = bed.adapter();
    assert!(a.games().is_empty(), "no setup, no games");
    assert_eq!(a.games_stamp(), None);
    set_up(&a);
    put_g1_manifests(&a);
    let games = a.games();
    assert_eq!(
        games
            .iter()
            .map(|g| (g.app_id, g.name.as_str()))
            .collect::<Vec<_>>(),
        [(480, "Spacewar")],
        "the redistributables are never a game"
    );
    assert_eq!(a.games_stamp().map(|s| s.1), Some(2));
    // reading the games starts nothing
    assert!(bed.w().calls.is_empty());
    drop(a);
    bed.done();
}

#[test]
fn uninstall_hands_steam_its_uninstall_link_and_changes_no_file() {
    let bed = Bed::new("uninstall");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    put_g1_manifests(&a);
    let before = tree(&a.prefix());
    a.uninstall(480).unwrap();
    assert_eq!(bed.w().calls, ["start steam -- steam://uninstall/480"]);
    // only the engine's own wine, never a keystroke or another program
    let bin = bed.fake.engine.parent().unwrap();
    assert!(bed
        .w()
        .built
        .iter()
        .all(|b| b.program.parent().unwrap() == bin));
    assert_eq!(
        tree(&a.prefix()),
        before,
        "vuretro deleted or changed nothing"
    );
    drop(a);
    bed.done();
}

#[test]
fn uninstall_says_when_steam_is_not_set_up_or_did_not_start() {
    let bed = Bed::new("uninstall-fail");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    assert_eq!(a.uninstall(480).unwrap_err().kind, IssueKind::NotSetUp);
    assert!(bed.w().calls.is_empty());
    set_up(&a);
    bed.w().spawn_fails = true;
    let e = a.uninstall(480).unwrap_err();
    assert_eq!(e.kind, IssueKind::SteamDidNotStart);
    assert_eq!(e.log.as_deref().map(PathBuf::from), Some(a.steam_log()));
    drop(a);
    bed.done();
}

// D5b (tech design 10): a manifest hard-linked to the login file gives no game, and its text is
// in no game, status, issue or log
#[test]
fn a_hard_linked_manifest_reaches_no_game_issue_or_log_of_the_adapter() {
    let bed = Bed::new("hardlink");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    let apps = put_g1_manifests(&a);
    let config = command::steam_dir(&a.prefix()).join("config");
    std::fs::create_dir_all(&config).unwrap();
    let login = config.join("loginusers.vdf");
    std::fs::write(
        &login,
        format!("\"users\"\n{{\n\t\"1\"\n\t{{\n\t\t\"AccountName\"\t\t\"{SENTINEL}\"\n\t}}\n}}\n"),
    )
    .unwrap();
    std::fs::hard_link(&login, apps.join("appmanifest_7.acf")).unwrap();
    let games = a.games();
    assert_eq!(games.iter().map(|g| g.app_id).collect::<Vec<_>>(), [480]);
    bed.w().spawn_fails = true;
    let issue = a.uninstall(7).unwrap_err();
    let log = std::fs::read_to_string(a.steam_log()).unwrap_or_default();
    let seen = format!(
        "{games:?} {} {:?} {:?} {log}",
        serde_json::to_string(&issue).unwrap(),
        a.status(),
        a.games_stamp()
    );
    assert!(!seen.contains(SENTINEL), "{seen}");
    drop(a);
    bed.done();
}

#[test]
fn quitting_sends_steams_own_shutdown_before_the_prefix_server_stop_and_nothing_is_left() {
    let bed = Bed::new("shutdown");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    // nothing runs: nothing is started (a -shutdown would start Steam)
    a.shutdown();
    assert!(bed.w().calls.is_empty());
    a.open().unwrap();
    bed.w().calls.clear();
    a.shutdown();
    assert_eq!(bed.w().calls, ["steam -shutdown", "server -k", "server -w"]);
    assert!(bed.w().procs.is_empty());
    assert!(!a.has_processes());
    assert_eq!(a.status().state, SteamState::Stopped);
    // a Steam that does not obey is still ended by the server stop, after the wait
    bed.w().steam_obeys_shutdown = false;
    a.open().unwrap();
    bed.w().calls.clear();
    a.shutdown();
    assert_eq!(bed.w().calls, ["steam -shutdown", "server -k", "server -w"]);
    assert!(bed.w().procs.is_empty());
    // only setup processes (no steam.exe): no -shutdown, the server stop only
    bed.w().procs.push(ProcInfo {
        pid: 7,
        cmd: vec!["/x/bin/wineserver".into()],
        start_time: 0,
        wine: false,
    });
    bed.w().calls.clear();
    a.shutdown();
    assert_eq!(bed.w().calls, ["server -k", "server -w"]);
    drop(a);
    bed.done();
}

// ---- Remove Steam (REQ-STEAM-11, -25; tech design 2.3) ----

fn tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for e in walkdir::WalkDir::new(dir).sort_by_file_name() {
        let e = e.unwrap();
        let rel = e.path().strip_prefix(dir).unwrap().display().to_string();
        let bytes = if e.file_type().is_file() {
            std::fs::read(e.path()).unwrap()
        } else {
            Vec::new()
        };
        out.push((rel, bytes));
    }
    out
}

#[test]
fn remove_steam_closes_it_and_deletes_only_its_folder_without_following_links() {
    let bed = Bed::new("remove");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    let outside = bed.root.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("keep.txt"), "mine").unwrap();
    std::os::unix::fs::symlink(&outside, a.prefix().join("drive_c/link-out")).unwrap();
    std::fs::write(
        command::steam_dir(&a.prefix()).join("big.bin"),
        vec![1u8; 100_000],
    )
    .unwrap();
    let mac_before = tree(&bed.mac_steam());
    let library = std::fs::read(bed.paths.library_file()).unwrap();
    a.open().unwrap();
    bed.w().calls.clear();
    let freed = a.remove().unwrap();
    assert!(freed >= 100_000, "{freed}");
    assert_eq!(bed.w().calls[0], "steam -shutdown", "closed first");
    assert!(!a.dir().exists());
    let left: Vec<_> = std::fs::read_dir(bed.paths.native_dir())
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(".steam-del-"))
        .collect();
    assert!(left.is_empty(), "deleted");
    assert_eq!(
        std::fs::read_to_string(outside.join("keep.txt")).unwrap(),
        "mine"
    );
    assert_eq!(
        tree(&bed.mac_steam()),
        mac_before,
        "Steam for Mac untouched"
    );
    assert_eq!(
        std::fs::read(bed.paths.library_file()).unwrap(),
        library,
        "play time kept"
    );
    assert!(
        bed.paths.native_dir().join("engines").is_dir(),
        "the engine stays"
    );
    assert_eq!(a.status().state, SteamState::NotSetUp);
    drop(a);
    bed.done();
}

#[test]
fn remove_refuses_a_folder_that_is_not_the_steam_setup() {
    let bed = Bed::new("remove-guard");
    let native = bed.paths.native_dir();
    let dir = native.join("steam");
    // missing
    assert!(remove::check_removable(&native, &dir).is_err());
    // no state.json
    std::fs::create_dir_all(dir.join("prefix")).unwrap();
    assert!(remove::check_removable(&native, &dir).is_err());
    let a = bed.adapter();
    assert_eq!(a.remove().unwrap_err().kind, IssueKind::Other);
    assert!(dir.join("prefix").is_dir(), "nothing deleted");
    std::fs::write(dir.join("state.json"), "{}").unwrap();
    assert!(remove::check_removable(&native, &dir).is_ok());
    // not a direct child of native/, or another name
    assert!(remove::check_removable(&bed.root, &dir).is_err());
    assert!(remove::check_removable(&native, &native.join("pc")).is_err());
    assert!(remove::check_removable(&native, Path::new("/")).is_err());
    assert!(remove::check_removable(&native, Path::new("")).is_err());
    // a link named steam
    std::fs::rename(&dir, bed.root.join("real-steam")).unwrap();
    std::os::unix::fs::symlink(bed.root.join("real-steam"), &dir).unwrap();
    assert!(remove::check_removable(&native, &dir).is_err());
    assert_eq!(a.remove().unwrap_err().kind, IssueKind::Other);
    assert!(
        bed.root.join("real-steam/state.json").is_file(),
        "the target survives"
    );
    drop(a);
    bed.done();
}

#[test]
fn the_space_is_the_whole_setup_folder() {
    let bed = Bed::new("space-size");
    let a = bed.adapter();
    assert_eq!(a.space(), 0);
    set_up(&a);
    std::fs::write(a.dir().join("blob"), vec![0u8; 50_000]).unwrap();
    assert!(a.space() >= 50_000);
    drop(a);
    bed.done();
}

// ---- credentials (REQ-STEAM-08; tech design 4.2, 10 "Credentials") ----

#[test]
fn credential_files_are_refused_by_the_only_reader() {
    let s = Path::new("/d/native/steam/prefix/drive_c/Program Files (x86)/Steam");
    for p in [
        s.join("config/loginusers.vdf"),
        s.join("config/config.vdf"),
        s.join("config/htmlcache/Cookies"),
        s.join("userdata/123/config/localconfig.vdf"),
        s.join("ssfn1234567890"),
        s.join("logs/connection_log.txt"),
        s.join("local.vdf"),
        PathBuf::from("/x/LoginUsers.VDF"),
    ] {
        // (the root is passed in; the folder rule is relative to it: revision 2026-12-22, D5)
        assert!(guard::is_credential(&p, s), "{}", p.display());
    }
    for p in [
        PathBuf::from("/d/native/steam/state.json"),
        PathBuf::from("/d/native/steam/prefix/system.reg"),
        s.join("steamapps/libraryfolders.vdf"),
        s.join("steamapps/appmanifest_10.acf"),
    ] {
        assert!(!guard::is_credential(&p, s), "{}", p.display());
    }
    let dir = temp("guard");
    std::fs::create_dir_all(dir.join("config")).unwrap();
    std::fs::write(dir.join("config/loginusers.vdf"), SENTINEL).unwrap();
    std::fs::write(dir.join("state.json"), "ok").unwrap();
    assert_eq!(
        guard::read_text(&dir.join("config/loginusers.vdf"), &dir),
        None
    );
    assert_eq!(
        guard::read_text(&dir.join("state.json"), &dir).as_deref(),
        Some("ok")
    );
    assert_eq!(guard::read_text(&dir.join("missing"), &dir), None);
    let _ = std::fs::remove_dir_all(dir);
}

/// A source file without its own `#[cfg(test)] mod tests` (slice 2 keeps its tests in the file;
/// they write and read the test files they make). The test module must be the file's last item,
/// so no production code after it escapes the scans (TA re-check S6 a).
fn code_of(name: &str, text: &str) -> String {
    let Some(i) = text.find("#[cfg(test)]\nmod tests") else {
        return text.to_string();
    };
    let after: Vec<&str> = text[i..]
        .lines()
        .skip(2)
        .filter(|l| !l.is_empty() && !l.starts_with([' ', '\t']))
        .collect();
    assert_eq!(
        after,
        ["}"],
        "{name}: the test module must be the last item of the file"
    );
    text[..i].to_string()
}

/// Every source file under the Steam adapter's folder, subfolders included, but not the test
/// data in `fixtures/` (TA re-check S6 b): `(name relative to the folder, path)`.
fn steam_sources() -> Vec<(String, PathBuf)> {
    sources_under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/adapters/steam"))
}

/// Every file under `here`, subfolders included, but not `fixtures/`.
fn sources_under(here: &Path) -> Vec<(String, PathBuf)> {
    let here = here.to_path_buf();
    let mut out = Vec::new();
    let mut todo = vec![here.clone()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                if entry.file_name() != "fixtures" {
                    todo.push(path);
                }
            } else {
                let name = path
                    .strip_prefix(&here)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                out.push((name, path));
            }
        }
    }
    out
}

#[test]
fn the_scans_see_subfolders_and_only_skip_fixtures() {
    let names: Vec<String> = steam_sources().into_iter().map(|(n, _)| n).collect();
    assert!(names.contains(&"library.rs".to_string()));
    assert!(
        names.iter().all(|n| !n.starts_with("fixtures")),
        "{names:?}"
    );
    // a test module followed by production code is caught
    let bad = "fn a() {}\n#[cfg(test)]\nmod tests {\n    fn t() {}\n}\nfn b() {}\n";
    assert!(std::panic::catch_unwind(|| code_of("bad.rs", bad)).is_err());
    let good = "fn a() {}\n#[cfg(test)]\nmod tests {\n    fn t() {}\n}\n";
    assert_eq!(code_of("good.rs", good), "fn a() {}\n");
}

/// What no file of the Steam path but `guard.rs` may hold.
const FORBIDDEN_READS: [&str; 12] = [
    "fs::read(",
    "fs::read_to_string(",
    "File::open(",
    ".read(true)",
    "fs::copy(",
    "read_to_end(",
    "read_to_string(",
    "BufReader",
    "mmap",
    "loginusers",
    "ssfn",
    "userdata",
];

// DEF-STEAM2-02: the recursion is pinned on a folder of its own, with a subfolder that is not
// `fixtures/` holding a forbidden call
#[test]
fn the_scan_finds_a_forbidden_read_in_a_subfolder_and_skips_only_fixtures() {
    let root = temp("scan-recursion");
    std::fs::create_dir_all(root.join("deep/er")).unwrap();
    std::fs::create_dir_all(root.join("fixtures")).unwrap();
    std::fs::write(root.join("top.rs"), "fn a() {}\n").unwrap();
    std::fs::write(
        root.join("deep/er/sneaky.rs"),
        "fn b() { let _ = std::fs::read_to_string(\"x\"); }\n",
    )
    .unwrap();
    std::fs::write(
        root.join("fixtures/data.rs"),
        "fn c() { let _ = std::fs::read(\"y\"); }\n",
    )
    .unwrap();
    let found = sources_under(&root);
    let names: Vec<&str> = found.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.contains(&"deep/er/sneaky.rs"), "{names:?}");
    assert!(names.contains(&"top.rs"), "{names:?}");
    assert!(
        names.iter().all(|n| !n.starts_with("fixtures")),
        "{names:?}"
    );
    let caught: Vec<&str> = found
        .iter()
        .filter(|(name, path)| {
            let text = code_of(name, &std::fs::read_to_string(path).unwrap());
            FORBIDDEN_READS.iter().any(|r| text.contains(r))
        })
        .map(|(n, _)| n.as_str())
        .collect();
    assert_eq!(caught, ["deep/er/sneaky.rs"]);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn no_file_of_the_steam_path_is_read_anywhere_but_through_the_guard() {
    for (name, path) in steam_sources() {
        if name == "guard.rs" || name == "tests.rs" {
            continue;
        }
        let text = code_of(&name, &std::fs::read_to_string(&path).unwrap());
        for read in FORBIDDEN_READS {
            assert!(
                !text.contains(read),
                "{name} has `{read}`: read through guard.rs"
            );
        }
    }
}

#[test]
fn nothing_of_a_credential_file_reaches_the_logs_or_the_stored_files() {
    let bed = Bed::new("sentinel");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    let steam = command::steam_dir(&a.prefix());
    std::fs::create_dir_all(steam.join("config")).unwrap();
    std::fs::create_dir_all(steam.join("userdata/42")).unwrap();
    for f in [
        "config/loginusers.vdf",
        "config/config.vdf",
        "ssfn123",
        "userdata/42/localconfig.vdf",
    ] {
        std::fs::write(steam.join(f), format!("\"AccountName\" \"{SENTINEL}\"")).unwrap();
    }
    std::fs::write(
        a.state_file(),
        r#"{"version":1,"engine":"sikarugir-10.0","done":["engine","prefix","windows10","installer"]}"#,
    )
    .unwrap();
    std::fs::write(a.prefix().join("system.reg"), "x").unwrap();
    let _ = a.status();
    let _ = a.space();
    assert!(setup(&a).0.is_ok());
    a.open().unwrap();
    a.shutdown();
    let stored = [
        a.state_file(),
        a.setup_log(),
        a.steam_log(),
        bed.paths.library_file(),
    ];
    for f in &stored {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        assert!(
            !text.contains(SENTINEL),
            "{} holds the sentinel",
            f.display()
        );
    }
    a.remove().unwrap();
    for f in [a.setup_log(), a.steam_log(), bed.paths.library_file()] {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        assert!(
            !text.contains(SENTINEL),
            "{} holds the sentinel",
            f.display()
        );
    }
    drop(a);
    bed.done();
}

#[test]
fn the_only_valve_url_is_the_installer_and_the_pin_is_the_one_of_adr_009() {
    assert_eq!(
        INSTALLER_URL,
        "https://cdn.cloudflare.steamstatic.com/client/installer/SteamSetup.exe"
    );
    assert_eq!(INSTALLER_MAX, 8 * 1024 * 1024);
    assert_eq!(
        INSTALLER_PINS,
        ["7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb"]
    );
    assert_eq!(
        vuretro_core::steam::STEAM_ENGINE,
        super::super::engines::SIKARUGIR
    );
    let _ = AtomicBool::new(false).load(Ordering::Relaxed);
}

// ---- revision 2026-12-22 (tech design 2.2, 2.3, 3.1, 4.2, 10) ----

fn marks_of(a: &SteamAdapter) -> Vec<String> {
    SetupRecord::parse(&std::fs::read_to_string(a.state_file()).unwrap())
        .unwrap()
        .done
}

// D1: Stop during the engine's download is `cancelled`, never `engineDownload`
#[test]
fn stop_during_the_engine_download_is_cancelled_not_a_download_failure() {
    let bed = Bed::new("stop-engine");
    bed.w().stop_in_engine = true;
    let a = bed.adapter();
    let (r, _) = setup(&a);
    assert_eq!(r.unwrap_err().kind, IssueKind::Cancelled);
    assert!(bed.w().calls.is_empty(), "nothing after the stop");
    assert_eq!(marks_of(&a), Vec::<String>::new());
    drop(a);
    bed.done();
}

// D1: Stop during the installer's download: `cancelled`, nothing in C:\steamsetup, marks kept
#[test]
fn stop_during_the_installer_download_is_cancelled_and_leaves_nothing() {
    let bed = Bed::new("stop-installer");
    bed.w().stop_in_installer = true;
    let a = bed.adapter();
    let (r, _) = setup(&a);
    assert_eq!(r.unwrap_err().kind, IssueKind::Cancelled);
    assert!(!a.prefix().join("drive_c/steamsetup").exists());
    assert_eq!(marks_of(&a), ["engine", "prefix", "windows10"]);
    assert!(!bed.w().calls.iter().any(|c| c == "install"));
    drop(a);
    bed.done();
}

// D1: Stop during a Wine step stops the Steam prefix's server, then the setup ends `cancelled`
#[test]
fn stop_during_a_wine_step_stops_the_prefix_server_and_keeps_the_marks() {
    let bed = Bed::new("stop-wine");
    bed.w().stop_in = Some("win10".into());
    let a = bed.adapter();
    let (r, _) = setup(&a);
    assert_eq!(r.unwrap_err().kind, IssueKind::Cancelled);
    let w = bed.w();
    assert_eq!(w.calls, ["win10", "server -k"], "no step after the stop");
    let kill = w.built.last().unwrap();
    assert_eq!(prefix_env(kill), a.prefix(), "the Steam prefix only");
    drop(w);
    assert_eq!(marks_of(&a), ["engine", "prefix"]);
    drop(a);
    bed.done();
}

// D3: state.json is written once space passed and before anything else is made
#[test]
fn state_json_comes_first_so_every_failed_setup_can_be_removed() {
    // fails at the engine: the folder holds only state.json, done []
    let bed = Bed::new("state-first");
    bed.w().engine_fails = true;
    let a = bed.adapter();
    assert_eq!(setup(&a).0.unwrap_err().kind, IssueKind::EngineDownload);
    assert_eq!(marks_of(&a), Vec::<String>::new());
    let names: Vec<String> = std::fs::read_dir(a.dir())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["state.json"]);
    assert!(a.remove().is_ok());
    assert!(!a.dir().exists());
    drop(a);
    bed.done();
    // fails later (install, first start): state.json is there and Remove works
    for (name, fail) in [("state-install", 0), ("state-start", 1)] {
        let bed = Bed::new(name);
        if fail == 0 {
            bed.w().install_works = false;
        } else {
            bed.w().spawn_fails = true;
        }
        let a = bed.adapter();
        assert!(setup(&a).0.is_err());
        assert!(a.state_file().is_file(), "{name}");
        assert!(a.remove().is_ok(), "{name}");
        drop(a);
        bed.done();
    }
}

// D3: Remove accepts a folder that holds nothing or only the app's own state.json.tmp
#[test]
fn remove_accepts_an_empty_folder_or_one_with_only_the_unfinished_state_file() {
    let bed = Bed::new("remove-crash");
    let native = bed.paths.native_dir();
    let dir = native.join("steam");
    std::fs::create_dir_all(&dir).unwrap();
    assert!(remove::check_removable(&native, &dir).is_ok(), "empty");
    std::fs::write(dir.join("state.json.tmp"), "{").unwrap();
    assert!(
        remove::check_removable(&native, &dir).is_ok(),
        "only state.json.tmp"
    );
    let a = bed.adapter();
    assert!(a.remove().is_ok());
    assert!(!dir.exists());
    // other content and no state.json: refused, nothing deleted
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("state.json.tmp"), "{").unwrap();
    std::fs::write(dir.join("notes.txt"), "mine").unwrap();
    assert!(remove::check_removable(&native, &dir).is_err());
    assert_eq!(a.remove().unwrap_err().kind, IssueKind::Other);
    assert!(dir.join("notes.txt").is_file());
    // a state.json that is a link does not count
    std::fs::remove_file(dir.join("notes.txt")).unwrap();
    std::fs::remove_file(dir.join("state.json.tmp")).unwrap();
    std::fs::write(bed.root.join("elsewhere.json"), "{}").unwrap();
    std::os::unix::fs::symlink(bed.root.join("elsewhere.json"), dir.join("state.json")).unwrap();
    assert!(remove::check_removable(&native, &dir).is_err());
    drop(a);
    bed.done();
}

// D3: setup goes on in a folder a crash left (empty or state.json.tmp only), refuses any other one
#[test]
fn setup_refuses_a_steam_folder_it_did_not_make_and_leaves_it_as_it_is() {
    let bed = Bed::new("foreign");
    let a = bed.adapter();
    std::fs::create_dir_all(a.dir().join("prefix")).unwrap();
    std::fs::write(a.dir().join("prefix/x.txt"), "not ours").unwrap();
    let before = tree(&a.dir());
    let (r, _) = setup(&a);
    let e = r.unwrap_err();
    assert_eq!(e.kind, IssueKind::Other);
    assert_eq!(tree(&a.dir()), before, "byte-identical");
    assert!(!a.state_file().exists());
    assert!(bed.w().calls.is_empty());
    assert_eq!(a.status().state, SteamState::NotSetUp);
    let text = String::from_utf8_lossy(&std::fs::read(a.setup_log()).unwrap()).into_owned();
    assert!(text.contains("left as it is"), "{text}");
    // the crash cases: setup goes on
    std::fs::remove_dir_all(a.dir()).unwrap();
    std::fs::create_dir_all(a.dir()).unwrap();
    std::fs::write(a.dir().join("state.json.tmp"), "{").unwrap();
    assert!(setup(&a).0.is_ok());
    drop(a);
    let bed2 = Bed::new("foreign-empty");
    let a = bed2.adapter();
    std::fs::create_dir_all(a.dir()).unwrap();
    assert!(setup(&a).0.is_ok());
    drop(a);
    bed2.done();
    bed.done();
}

// D5: the exact rule of the guard (tech design 4.2 "The guard", section 10 "Guard")
#[test]
fn the_guard_refuses_names_anywhere_and_folders_only_under_the_steam_root() {
    let data = Path::new("/d");
    let root = Path::new("/d/native/steam/prefix/drive_c/Program Files (x86)/Steam");
    for p in [
        root.join("Config/LoginUsers.VDF"),
        root.join("CONFIG/config.vdf"),
        root.join("userdata/1/config/localconfig.vdf"),
        root.join("USERDATA/123/x.txt"),
        root.join("Logs/x.txt"),
        root.join("ssfn123"),
        root.join("SSFN9"),
        root.join("steamapps/../config/a.txt"),
        PathBuf::from("relative/state.json"),
        PathBuf::from("/x/localconfig.vdf"),
    ] {
        assert!(guard::is_credential(&p, root), "refused: {}", p.display());
    }
    // the root compared case-folded, component by component
    let shouted =
        PathBuf::from("/D/NATIVE/STEAM/PREFIX/DRIVE_C/PROGRAM FILES (X86)/STEAM/config/a.txt");
    assert!(guard::is_credential(&shouted, root));
    for p in [
        root.join("steamapps/libraryfolders.vdf"),
        root.join("steamapps/appmanifest_10.acf"),
        root.join("steamapps/common/Game/config/a.ini"),
        root.join("steamapps/common/Game/logs/b.txt"),
        data.join("native/steam/state.json"),
        data.join("native/steam/prefix/system.reg"),
        // `Steamapps` is not under `Steam`
        PathBuf::from("/d/native/steam/prefix/drive_c/Program Files (x86)/Steamapps/config/a.txt"),
    ] {
        assert!(!guard::is_credential(&p, root), "allowed: {}", p.display());
    }
    // a data folder that sits under folders named Steam/config or Steam/logs
    for d in ["/x/Steam/config/data", "/x/Steam/logs/data"] {
        let data = Path::new(d);
        let root = data.join("native/steam/prefix/drive_c/Program Files (x86)/Steam");
        assert!(
            !guard::is_credential(&data.join("native/steam/state.json"), &root),
            "{d}"
        );
        assert!(
            !guard::is_credential(&data.join("native/steam/prefix/system.reg"), &root),
            "{d}"
        );
    }
}

// D5: the reader does not follow a link in the last component
#[test]
fn the_guard_reader_does_not_follow_a_link_named_like_an_allowed_file() {
    let root = temp("guard-link");
    std::fs::create_dir_all(root.join("config")).unwrap();
    std::fs::create_dir_all(root.join("steamapps")).unwrap();
    std::fs::write(root.join("config/loginusers.vdf"), SENTINEL).unwrap();
    std::os::unix::fs::symlink(
        root.join("config/loginusers.vdf"),
        root.join("steamapps/libraryfolders.vdf"),
    )
    .unwrap();
    assert_eq!(
        guard::read_text(&root.join("steamapps/libraryfolders.vdf"), &root),
        None
    );
    assert_eq!(
        guard::read_bytes(&root.join("steamapps/libraryfolders.vdf"), &root),
        None
    );
    std::fs::write(root.join("steamapps/appmanifest_10.acf"), "ok").unwrap();
    assert_eq!(
        guard::read_text(&root.join("steamapps/appmanifest_10.acf"), &root).as_deref(),
        Some("ok")
    );
    let _ = std::fs::remove_dir_all(root);
}

// D1: the installer's download is read in chunks and stops after the chunk of the stop
#[test]
fn the_installer_download_stops_between_chunks() {
    struct Body<'a> {
        given: usize,
        flag: &'a AtomicBool,
    }
    impl std::io::Read for Body<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.given += 1;
            if self.given == 2 {
                self.flag.store(true, Ordering::SeqCst);
            }
            if self.given > 50 {
                return Ok(0);
            }
            let n = buf.len().min(1000);
            buf[..n].fill(1);
            Ok(n)
        }
    }
    let flag = AtomicBool::new(false);
    let mut body = Body {
        given: 0,
        flag: &flag,
    };
    let r = real::read_capped(&mut body, 8 << 20, &flag);
    assert_eq!(r.unwrap_err(), super::super::engines::CANCELLED);
    assert!(
        body.given <= 3,
        "read {} chunks after the stop at 2",
        body.given
    );
    // no stop: all of it, and more than the cap is an error
    let quiet = AtomicBool::new(false);
    let other = AtomicBool::new(false);
    let mut body = Body {
        given: 0,
        flag: &other,
    };
    assert_eq!(
        real::read_capped(&mut body, 8 << 20, &quiet).unwrap().len(),
        50_000
    );
    let mut body = Body {
        given: 0,
        flag: &other,
    };
    assert!(real::read_capped(&mut body, 10_000, &quiet).is_err());
}

// TA conformance should-fix 7: the helpers outside this folder that the adapter calls are pinned;
// none of them reads a file's content under the Steam prefix (a new one must be checked first)
#[test]
fn the_helpers_outside_the_steam_folder_are_the_known_ones() {
    // storage::size_of: sizes only; wine_installer::make_prefix_at / sandbox_prefix: copy the
    // template and replace links; wine_installer::saved_copy: a path in the app's cache (read
    // through the guard); engines::*: the engine's own folder; machine::*: sysctl;
    // archive::staging: free space
    let allowed = [
        "storage::size_of",
        "wine_installer::make_prefix_at",
        "wine_installer::sandbox_prefix",
        "wine_installer::saved_copy",
        "wine_installer::wine_debug",
        "wine_installer::machine_env",
        "engines::env_for",
        "engines::locate",
        "engines::locate_or_fetch_stoppable",
        "engines::SIKARUGIR",
        "engines::CANCELLED",
        // STEAM-TRAY-1: the pairing constants, the embedded build and the engines folder's path
        // (engine_copy.rs, real.rs); they read nothing under the Steam prefix
        "engines::WinemacPairing",
        "engines::STEAM_WINEMAC",
        "engines::PATCHED_WINEMAC",
        "engines::engines_dir",
        "machine::graphics",
        "machine::translated",
    ];
    for (name, path) in steam_sources() {
        if name == "tests.rs" {
            continue;
        }
        let text = code_of(&name, &std::fs::read_to_string(&path).unwrap());
        // `super::super::module::item` and `use super::super::{module, ...}` + `module::item`
        for module in ["storage", "wine_installer", "engines", "machine"] {
            let mut rest = text.as_str();
            while let Some(i) = rest.find(&format!("{module}::")) {
                let tail = &rest[i + module.len() + 2..];
                let item: String = tail
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                let before = rest[..i].chars().last();
                if !before.is_some_and(|c| c.is_alphanumeric() || c == '_') && !item.is_empty() {
                    let call = format!("{module}::{item}");
                    assert!(allowed.contains(&call.as_str()), "{name} calls {call}");
                }
                rest = &tail[item.len()..];
            }
        }
    }
}

// TA conformance must-fix 1: the quit is bounded: -k has its own small limit and the wait for
// Steam does not overshoot its end
#[test]
fn quitting_gives_each_step_its_own_bound_and_never_waits_past_them() {
    let d = Timing::default();
    assert!(
        limits::SHUTDOWN_SETUP
            + d.shutdown_handoff
            + d.shutdown_steam
            + d.shutdown_kill
            + d.shutdown_server
            + d.shutdown_leftover
            <= limits::QUIT
    );
    assert_eq!(d.shutdown_kill, limits::SHUTDOWN_KILL);
    let bed = Bed::new("quit-bound");
    bed.w().steam_obeys_shutdown = false;
    bed.w().engine_on_mac = true;
    let a =
        SteamAdapter::with_sys(bed.paths.clone(), Box::new(bed.fake.clone())).with_timing(Timing {
            poll: Duration::from_millis(400),
            shutdown_handoff: Duration::from_millis(11),
            shutdown_steam: Duration::from_millis(60),
            shutdown_kill: Duration::from_millis(12),
            shutdown_server: Duration::from_millis(13),
            ..Timing::default()
        });
    set_up(&a);
    bed.w()
        .procs
        .push(steam_proc(&a.prefix(), 500, "steam.exe"));
    let started = std::time::Instant::now();
    a.shutdown();
    assert!(
        started.elapsed() < Duration::from_millis(300),
        "the 400 ms poll overshot the 60 ms wait: {:?}",
        started.elapsed()
    );
    let limits_of = |l: &str| {
        bed.w()
            .limits
            .iter()
            .find(|(c, _)| c == l)
            .map(|(_, d)| *d)
            .unwrap()
    };
    assert_eq!(limits_of("steam -shutdown"), Duration::from_millis(11));
    assert_eq!(limits_of("server -k"), Duration::from_millis(12));
    assert_eq!(limits_of("server -w"), Duration::from_millis(13));
    drop(a);
    bed.done();
}

// TA conformance must-fix 2: a newer state.json is never overwritten, even one that does not fit v1
#[test]
fn a_newer_state_file_of_another_shape_is_never_overwritten() {
    for (name, text) in [
        (
            "v2-shape",
            r#"{"version":2,"done":{"engine":true},"created":"yesterday"}"#,
        ),
        ("garbage", "{ not json"),
    ] {
        let bed = Bed::new(name);
        let a = bed.adapter();
        std::fs::create_dir_all(a.dir()).unwrap();
        std::fs::write(a.state_file(), text).unwrap();
        assert_eq!(a.status().state, SteamState::Incomplete, "{name}");
        let (r, _) = setup(&a);
        assert_eq!(r.unwrap_err().kind, IssueKind::Other, "{name}");
        assert_eq!(
            std::fs::read_to_string(a.state_file()).unwrap(),
            text,
            "{name}"
        );
        assert!(bed.w().calls.is_empty(), "{name}");
        drop(a);
        bed.done();
    }
}

// TA conformance should-fix 5: the prefix is made with the builder's environment
#[test]
fn the_prefix_is_made_with_the_one_builders_environment() {
    let bed = Bed::new("prefix-env");
    let a = bed.adapter();
    assert!(setup(&a).0.is_ok());
    let env = bed.w().prefix_made_env.clone();
    let get = |k: &str| env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    assert_eq!(get("WINEDEBUG").as_deref(), Some("-all"));
    assert_eq!(get("WINEDLLOVERRIDES").as_deref(), Some("mscoree,mshtml="));
    assert!(get("DYLD_FALLBACK_LIBRARY_PATH").is_some());
    assert_eq!(get("WINEPREFIX"), None, "make_prefix sets its own");
    drop(a);
    bed.done();
}

// TA conformance slice 3, seam 5 (and should-fix 2 of slice 1): a look reads the command line
// and owner once per process and never the environment
#[test]
fn a_look_at_the_processes_reads_no_environment_and_each_process_once() {
    use sysinfo::UpdateKind;
    let k = wine_procs::real::refresh_kind();
    assert_eq!(k.environ(), UpdateKind::Never);
    assert_eq!(k.cmd(), UpdateKind::OnlyIfNotSet);
    assert_eq!(k.user(), UpdateKind::OnlyIfNotSet);
    assert!(!k.cpu() && !k.memory() && !k.disk_usage());
    assert_eq!(k.exe(), UpdateKind::Never);
    assert_eq!(k.cwd(), UpdateKind::Never);
}

// ---- STEAM-1 slice 3: Play through Steam on the one adapter ----

// ---- STEAM-TRAY-1: Steam on its patched copy of the engine (tech design 3-6, 9.1) ----

/// A bed whose fake machine has Steam's engine copy (its `bin/wine` and libraries).
fn copy_bed(name: &str) -> (Bed, PathBuf) {
    let bed = Bed::new(name);
    let bundle = bed
        .paths
        .native_dir()
        .join("steam-engine/sikarugir-10.0-0123456789ab/sikarugir-10.0/wswine.bundle");
    std::fs::create_dir_all(bundle.join("bin")).unwrap();
    std::fs::create_dir_all(bundle.join("lib/external")).unwrap();
    std::fs::write(bundle.join("bin/wine"), b"#!").unwrap();
    std::fs::write(bundle.join("bin/wineserver"), b"#!").unwrap();
    let wine = bundle.join("bin/wine");
    bed.w().copy = Some(wine.clone());
    (bed, wine)
}

fn seq(bed: &Bed) -> Vec<String> {
    bed.w().seq.clone()
}

// U-03
#[test]
fn the_vendored_patch_and_source_record_match_the_app() {
    let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/wine-winemac");
    let patch =
        std::fs::read_to_string(vendor.join("patches/winemac-dock-hidetray.patch")).unwrap();
    assert!(
        patch.contains(r"Software\\Wine\\AppDefaults"),
        "AppDefaults"
    );
    for (exe, value) in APPDEFAULTS {
        assert!(["steam.exe", "steamwebhelper.exe"].contains(&exe.name()));
        if *value == AppDefault::DockWhileWindow {
            // read by the second patch of the series (U-27); this one ignores it (inert on r2)
            assert!(!patch.contains(value.name()));
            continue;
        }
        // read as a C string or as a WCHAR array ({'S','h','o','w',...})
        let wide: Vec<String> = value.name().chars().map(|c| format!("'{c}'")).collect();
        assert!(
            patch.contains(&format!("\"{}\"", value.name())) || patch.contains(&wide.join(",")),
            "{} is read by the patch",
            value.name()
        );
    }
    assert_eq!(AppDefault::ShowInDock.name(), "ShowInDock");
    assert_eq!(AppDefault::ShowTrayIcon.name(), "ShowTrayIcon");
    let source = std::fs::read_to_string(vendor.join("SOURCE.md")).unwrap();
    let pairing = super::super::engines::STEAM_WINEMAC.expect("a patched build");
    assert!(source.contains(pairing.patched_sha256));
    assert!(source.contains("c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601"));
    assert!(source.contains("LGPL-2.1-or-later"));
    let licence = std::fs::read_to_string(vendor.join("COPYING.LIB")).unwrap();
    assert!(licence.contains("GNU LESSER GENERAL PUBLIC LICENSE"));
    assert!(licence.contains("Version 2.1"));
}

// ---- STEAM-DOCK-2: the helper is in the Dock only while it has a window (tech design 16) ----

// U-23 (AC-12)
#[test]
fn the_helper_gets_the_dock_only_with_windows_value() {
    let bed = Bed::new("dock-value");
    let wine = bed.fake.engine.clone();
    let action = Action::SetAppDefault(AppExe::SteamWebHelper, AppDefault::DockWhileWindow);
    assert_eq!(APPDEFAULTS.len(), 3);
    for machine in [(true, false), (true, true), (false, false), (false, true)] {
        let b = build(&bed.paths, &wine, machine, action);
        assert_eq!(
            b.args,
            [
                "reg",
                "add",
                r"HKCU\Software\Wine\AppDefaults\steamwebhelper.exe\Mac Driver",
                "/v",
                "DockWhileWindow",
                "/t",
                "REG_SZ",
                "/d",
                "y",
                "/f"
            ]
        );
        assert_eq!(b.program, wine, "the engine's own wine");
        let steam = build(&bed.paths, &wine, machine, Action::Steam(SteamArg::Plain));
        assert_eq!(b.env, steam.env, "{machine:?}");
        assert_eq!(prefix_env(&b), command::prefix_of(&bed.paths));
    }
    bed.done();
}

// U-24 (AC-13): on a driver that does not know the value, the helper keeps its icon
#[test]
fn the_dock_value_for_the_helper_is_fail_safe() {
    let bed = Bed::new("dock-safe");
    let wine = bed.fake.engine.clone();
    let mut helper = 0;
    for (exe, value) in APPDEFAULTS {
        let b = build(
            &bed.paths,
            &wine,
            (true, false),
            Action::SetAppDefault(*exe, *value),
        );
        let (key, name, data) = (&b.args[2], &b.args[4], &b.args[8]);
        if key.contains("steamwebhelper.exe") {
            helper += 1;
            assert_ne!(name, "ShowInDock");
            assert_eq!(name, "DockWhileWindow");
            assert!(data.starts_with('y'), "{data}");
        } else {
            assert!(key.contains(r"\steam.exe\"), "{key}");
            assert_eq!(data, "n", "{name}");
        }
    }
    assert_eq!(helper, 1);
    bed.done();
}

// U-26 (AC-15)
#[test]
fn one_failed_value_write_of_three_is_logged_once_and_steam_starts() {
    let (bed, _copy) = copy_bed("dock-write-fails");
    bed.w().engine_on_mac = true;
    bed.w().appdefault_fails_on = Some("DockWhileWindow");
    let a = bed.adapter();
    set_up(&a);
    a.open().unwrap();
    assert_eq!(
        seq(&bed),
        [
            "ensure",
            "appdefault ShowInDock",
            "appdefault ShowTrayIcon",
            "appdefault DockWhileWindow",
            "start steam"
        ]
    );
    let log = std::fs::read_to_string(a.steam_log()).unwrap();
    assert_eq!(
        log.matches("Steam's Dock settings could not be written")
            .count(),
        1,
        "{log}"
    );
    drop(a);
    bed.done();
}

// U-27 (AC-16)
#[test]
fn the_vendored_patch_series_and_source_record_match_the_app() {
    let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/wine-winemac");
    let read = |p: &str| std::fs::read_to_string(vendor.join(p)).unwrap();
    let series = [
        "patches/winemac-dock-hidetray.patch",
        "patches/winemac-dock-dynamic.patch",
    ];
    // the script's own lines, without its comments: both patches in order, never the variant
    let script: String = read("build.sh")
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .map(|l| format!("{l}\n"))
        .collect();
    let at = |name: &str| {
        let file = name.trim_start_matches("patches/");
        script
            .find(file)
            .unwrap_or_else(|| panic!("{file} is not applied by build.sh"))
    };
    assert!(at(series[0]) < at(series[1]));
    assert!(!script.contains("winemac-tray-t1t2.patch"));
    assert!(!script.contains("*.patch"), "a list, not a glob");
    let source = read("SOURCE.md");
    for p in series {
        assert!(source.contains(p), "{p}");
        assert!(source.contains(&sha(read(p).as_bytes())), "the SHA of {p}");
    }
    let pairing = super::super::engines::STEAM_WINEMAC.expect("a patched build");
    assert!(source.contains(pairing.patched_sha256));
    let patches = series.map(read).concat();
    for (_, value) in APPDEFAULTS {
        let wide: Vec<String> = value.name().chars().map(|c| format!("'{c}'")).collect();
        assert!(
            patches.contains(&format!("\"{}\"", value.name())) || patches.contains(&wide.join(",")),
            "{} is read by the series",
            value.name()
        );
    }
}

// U-30 (AC-14): the values are built and written by the Steam path only
#[test]
fn pc_games_never_get_the_helper_value() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = 0;
    for root in [
        crates.join("library/src"),
        crates.join("core/src"),
        crates.join("../src-tauri/src"),
    ] {
        for (name, path) in sources_under(&root) {
            if path.components().any(|c| c.as_os_str() == "steam") || !name.ends_with(".rs") {
                continue;
            }
            files += 1;
            let text = std::fs::read_to_string(&path).unwrap();
            for word in [
                "SetAppDefault",
                "DockWhileWindow",
                "steamwebhelper.exe\\Mac",
            ] {
                assert!(!text.contains(word), "{name} has {word}");
            }
        }
    }
    assert!(files > 20, "{files} files read");
}

// U-10 (the adapter's half)
#[test]
fn nothing_is_made_or_removed_while_the_prefix_runs() {
    let (bed, _copy) = copy_bed("tray-running");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    let prefix = a.prefix();
    bed.w().procs.push(steam_proc(&prefix, 500, "steam.exe"));
    a.open().unwrap();
    assert_eq!(a.signed_in(), None);
    a.shutdown();
    let s = seq(&bed);
    assert!(!s.contains(&"ensure".to_string()), "{s:?}");
    assert!(s.contains(&"look".to_string()), "{s:?}");
    // no copy yet: every command is on the stock engine
    let stock_bin = bed.fake.engine.parent().unwrap().to_path_buf();
    for b in bed.w().all.iter() {
        assert_eq!(b.program.parent().unwrap(), stock_bin, "{b:?}");
    }
    drop(a);
    bed.done();
}

// U-13, U-25 (AC-12)
#[test]
fn a_cold_start_writes_three_values_then_starts_steam_on_the_same_engine() {
    let (bed, copy) = copy_bed("tray-cold");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    a.open().unwrap();
    assert_eq!(
        seq(&bed),
        [
            "ensure",
            "appdefault ShowInDock",
            "appdefault ShowTrayIcon",
            "appdefault DockWhileWindow",
            "start steam"
        ]
    );
    let bin = copy.parent().unwrap().to_path_buf();
    for b in bed.w().all.iter() {
        assert_eq!(b.program.parent().unwrap(), bin, "{b:?}");
    }
    // each write is bounded
    assert!(bed
        .w()
        .limits
        .iter()
        .filter(|(l, _)| l.starts_with("appdefault"))
        .all(|(_, d)| *d == Duration::from_secs(5)));
    // a hand-off to the running Steam writes nothing
    bed.w().seq.clear();
    a.open().unwrap();
    assert_eq!(seq(&bed), ["look", "start steam"]);
    // only a lingering server: Steam itself starts, so the values are written again
    bed.w().procs = vec![ProcInfo {
        pid: 502,
        cmd: vec![bin.join("wineserver").to_string_lossy().into_owned()],
        start_time: 0,
        wine: false,
    }];
    bed.w().seq.clear();
    a.open().unwrap();
    assert_eq!(
        seq(&bed),
        [
            "look",
            "appdefault ShowInDock",
            "appdefault ShowTrayIcon",
            "appdefault DockWhileWindow",
            "start steam"
        ]
    );
    drop(a);
    bed.done();
}

// U-14
#[test]
fn every_process_in_the_steam_prefix_uses_the_resolved_engine() {
    let (bed, copy) = copy_bed("tray-every");
    let a = bed.adapter();
    let (r, _) = setup(&a);
    assert!(r.is_ok(), "{r:?}");
    let s = seq(&bed);
    let ensure_at = s.iter().position(|l| l == "ensure").expect("ensured");
    let win10_at = s.iter().position(|l| l == "win10").expect("win10");
    assert!(ensure_at < win10_at, "{s:?}");
    // the template prefix is made from the stock engine (no second template)
    assert_eq!(bed.w().prefix_wine, std::slice::from_ref(&bed.fake.engine));
    a.open().unwrap();
    a.uninstall(570).unwrap();
    let _ = a.signed_in();
    a.shutdown();
    let s = seq(&bed);
    for want in [
        "win10",
        "install",
        "query",
        "steam -shutdown",
        "server -k",
        "server -w",
    ] {
        assert!(s.iter().any(|l| l == want), "{want} in {s:?}");
    }
    let bin = copy.parent().unwrap().to_path_buf();
    let all = bed.w().all.clone();
    assert!(!all.is_empty());
    for b in &all {
        assert_eq!(b.program.parent().unwrap(), bin, "{}", label(b));
        let dyld = b
            .env
            .iter()
            .find(|(k, _)| k == "DYLD_FALLBACK_LIBRARY_PATH")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        assert!(
            dyld.starts_with(&bin.parent().unwrap().display().to_string()),
            "{dyld}"
        );
    }
    drop(a);
    bed.done();
}

// U-15
#[test]
fn a_failed_value_write_is_logged_and_steam_still_starts() {
    let (bed, _copy) = copy_bed("tray-write-fails");
    bed.w().engine_on_mac = true;
    bed.w().appdefault_fails = true;
    let a = bed.adapter();
    set_up(&a);
    a.open().unwrap();
    assert_eq!(seq(&bed).last().map(String::as_str), Some("start steam"));
    let log = std::fs::read_to_string(a.steam_log()).unwrap();
    assert_eq!(
        log.matches("Steam's Dock settings could not be written")
            .count(),
        1,
        "{log}"
    );
    drop(a);
    bed.done();
}

// ---- DEF-035: the first write of a cold prefix also starts the Wine server ----

/// A set-up Steam on the patched copy, whose first `cold` writes run out of time.
fn cold_bed(name: &str, cold: usize) -> (Bed, SteamAdapter) {
    let (bed, _copy) = copy_bed(name);
    bed.w().engine_on_mac = true;
    bed.w().cold_writes = cold;
    let a = bed.adapter();
    set_up(&a);
    (bed, a)
}

const NOT_WRITTEN: &str = "Steam's Dock settings could not be written";

#[test]
fn a_value_the_cold_server_held_up_is_there_before_steam_starts() {
    for cold in [1, 2] {
        let (bed, a) = cold_bed("cold-write", cold);
        a.open().unwrap();
        let mut written = bed.w().written.clone();
        written.sort();
        assert_eq!(
            written,
            ["DockWhileWindow", "ShowInDock", "ShowTrayIcon"],
            "{cold}"
        );
        let s = seq(&bed);
        // one more write for each that was held up, and Steam after all of them
        assert_eq!(s.len(), 1 + 3 + cold + 1, "{s:?}");
        assert_eq!(s.last().unwrap(), "start steam");
        // no write may take longer: a quit waits 5 s for a start to give up (DEF-034)
        assert!(bed
            .w()
            .limits
            .iter()
            .filter(|(l, _)| l.starts_with("appdefault"))
            .all(|(_, d)| *d <= vuretro_core::steam::limits::SHUTDOWN_START));
        let log = std::fs::read_to_string(a.steam_log()).unwrap();
        assert!(!log.contains(NOT_WRITTEN), "{log}");
        assert!(log.contains("ShowInDock was written at the second try"));
        drop(a);
        bed.done();
    }
}

#[test]
fn a_value_that_stays_missing_is_named_and_written_at_the_next_start() {
    let (bed, a) = cold_bed("cold-missing", 0);
    bed.w().appdefault_fails_on = Some("ShowInDock");
    a.open().unwrap();
    assert_eq!(bed.w().written, ["ShowTrayIcon", "DockWhileWindow"]);
    let s = seq(&bed);
    let tries = s.iter().filter(|l| *l == "appdefault ShowInDock").count();
    assert_eq!(tries, 2, "{s:?}");
    assert_eq!(s.last().unwrap(), "start steam");
    let log = std::fs::read_to_string(a.steam_log()).unwrap();
    let lines: Vec<&str> = log.lines().filter(|l| l.contains(NOT_WRITTEN)).collect();
    assert_eq!(lines.len(), 1, "{log}");
    assert!(lines[0].contains("steam.exe ShowInDock"), "{log}");
    assert!(!lines[0].contains("ShowTrayIcon"), "{log}");
    assert!(!lines[0].contains("DockWhileWindow"), "{log}");
    // the next start of Steam
    bed.w().procs.clear();
    bed.w().appdefault_fails_on = None;
    a.open().unwrap();
    assert!(bed.w().written.contains(&"ShowInDock".to_string()));
    drop(a);
    bed.done();
}

#[test]
fn no_second_try_when_no_write_works() {
    let (bed, a) = cold_bed("cold-none", 3);
    a.open().unwrap();
    let s = seq(&bed);
    // the press does not become slower: three bounded writes, as before
    assert_eq!(s.len(), 1 + 3 + 1, "{s:?}");
    let log = std::fs::read_to_string(a.steam_log()).unwrap();
    let line = log.lines().find(|l| l.contains(NOT_WRITTEN)).unwrap();
    for name in ["ShowInDock", "ShowTrayIcon", "DockWhileWindow"] {
        assert!(line.contains(name), "{line}");
    }
    drop(a);
    bed.done();
}

#[test]
fn second_tries_end_at_the_first_that_fails() {
    // two are held up; then the server hangs again: one more bounded write, not two
    let (bed, a) = cold_bed("cold-again", 2);
    bed.w().appdefault_fails_on = Some("ShowInDock");
    a.open().unwrap();
    let s = seq(&bed);
    assert_eq!(s.len(), 1 + 3 + 1 + 1, "{s:?}");
    let log = std::fs::read_to_string(a.steam_log()).unwrap();
    let line = log.lines().find(|l| l.contains(NOT_WRITTEN)).unwrap();
    assert!(line.contains("ShowInDock") && line.contains("ShowTrayIcon"));
    drop(a);
    bed.done();
}

#[test]
fn a_start_given_up_before_the_second_try_writes_and_starts_nothing_more() {
    let (bed, a) = cold_bed("cold-quit", 1);
    let engine = a.prefix_wine().unwrap();
    let writes = || {
        let s = seq(&bed);
        s.iter().filter(|l| l.starts_with("appdefault")).count()
    };
    let closed_after_three = || writes() >= 3;
    assert!(a
        .start_unless(&engine, SteamArg::Plain, &closed_after_three)
        .is_err());
    assert_eq!(writes(), 3);
    assert!(!seq(&bed).contains(&"start steam".to_string()));
    drop(a);
    bed.done();
}

// U-16
#[test]
fn one_engine_line_per_cold_start_and_none_on_hand_off() {
    let (bed, _copy) = copy_bed("tray-line");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    a.open().unwrap();
    a.open().unwrap();
    let log = std::fs::read_to_string(a.steam_log()).unwrap();
    let lines: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("Steam's engine:"))
        .collect();
    assert_eq!(lines.len(), 1, "{log}");
    assert!(
        lines[0]
            .ends_with("Steam's engine: the patched copy (sikarugir-10.0, winemac 0123456789ab)"),
        "{log}"
    );
    // the stock engine names its reason
    bed.w().procs.clear();
    bed.w().copy = None;
    a.open().unwrap();
    let log = std::fs::read_to_string(a.steam_log()).unwrap();
    assert!(
        log.lines()
            .any(|l| l.ends_with("Steam's engine: the stock engine (no-pairing)")),
        "{log}"
    );
    // a failed start says nothing of the engine on the page
    bed.w().procs.clear();
    bed.w().spawn_fails = true;
    let e = a.open().unwrap_err();
    let shown = format!("{e:?}");
    assert!(
        !shown.contains("winemac") && !shown.contains("engine:"),
        "{shown}"
    );
    drop(a);
    bed.done();
}

// U-17 (the adapter's half)
#[test]
fn remove_steam_removes_the_copy_and_sweeps_a_leftover() {
    let bed = Bed::new("tray-remove");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    let native = bed.paths.native_dir();
    let copy = native.join("steam-engine/sikarugir-10.0-0123456789ab");
    std::fs::create_dir_all(copy.join("sikarugir-10.0/wswine.bundle/bin")).unwrap();
    std::fs::write(copy.join(format!(".winemac-{}", "0".repeat(64))), b"").unwrap();
    std::fs::create_dir_all(native.join(".steam-del-engine-5/x")).unwrap();
    a.remove().unwrap();
    assert!(!native.join("steam-engine").exists());
    let left: Vec<String> = std::fs::read_dir(&native)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(".steam-del-"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    assert!(native
        .join("engines/sikarugir-10.0/wswine.bundle/bin/wine")
        .is_file());
    drop(a);
    bed.done();
}

// U-19 (the adapter's half)
#[test]
fn no_metal_renderer_on_the_steam_path() {
    for (name, path) in steam_sources() {
        if name == "tests.rs" {
            continue;
        }
        let text = code_of(&name, &std::fs::read_to_string(&path).unwrap());
        for call in ["dxmt_engine", "gptk::", "install_dxmt", "D3DM", "DXMT_"] {
            assert!(!text.contains(call), "{name} has {call}");
        }
    }
    let (bed, copy) = copy_bed("tray-metal");
    let actions = [
        Action::SetWindows10,
        Action::Install,
        Action::Steam(SteamArg::Plain),
        Action::Steam(SteamArg::Silent),
        Action::ServerKill,
        Action::RegQueryActiveUser,
        Action::SetAppDefault(AppExe::Steam, AppDefault::ShowInDock),
        Action::SetAppDefault(AppExe::Steam, AppDefault::ShowTrayIcon),
        Action::SetAppDefault(AppExe::SteamWebHelper, AppDefault::DockWhileWindow),
    ];
    for action in actions {
        let b = build(&bed.paths, &copy, (true, false), action);
        for (k, v) in &b.env {
            let up = k.to_uppercase();
            assert!(
                !up.contains("DXMT") && !up.contains("D3DM"),
                "{action:?}: {k}"
            );
            if k == "WINEDLLOVERRIDES" {
                assert_eq!(v, "mscoree,mshtml=", "{action:?}");
            }
        }
    }
    bed.done();
}

// U-20
#[test]
fn the_stored_setup_is_not_rewritten_by_a_start_on_the_copy() {
    let (bed, _copy) = copy_bed("tray-state");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    set_up(&a);
    let before = std::fs::read(a.state_file()).unwrap();
    a.open().unwrap();
    a.shutdown();
    assert_eq!(std::fs::read(a.state_file()).unwrap(), before);
    assert_eq!(vuretro_core::steam::STEAM_ENGINE, "sikarugir-10.0");
    assert_eq!(SetupRecord::new(0).engine, "sikarugir-10.0");
    drop(a);
    bed.done();
}

// U-21
#[test]
fn the_prefix_tie_does_not_depend_on_the_engine_path() {
    let (bed, copy) = copy_bed("tray-tie");
    let a = bed.adapter();
    let prefix = a.prefix();
    let stock_bin = bed.fake.engine.parent().unwrap().to_path_buf();
    let copy_bin = copy.parent().unwrap().to_path_buf();
    let procs = |bin: &Path| {
        vec![
            steam_proc(&prefix, 500, "steam.exe"),
            steam_proc(&prefix, 501, "bin/cef/steamwebhelper.exe"),
            ProcInfo {
                pid: 502,
                cmd: vec![bin.join("wineserver").to_string_lossy().into_owned()],
                start_time: 0,
                wine: false,
            },
            ProcInfo {
                pid: 503,
                cmd: vec![bin.join("wine64-preloader").to_string_lossy().into_owned()],
                start_time: 0,
                wine: false,
            },
        ]
    };
    bed.w().procs = procs(&stock_bin);
    let on_stock = a.probe();
    bed.w().procs = procs(&copy_bin);
    let on_copy = a.probe();
    assert_eq!(on_copy, on_stock);
    assert!(on_copy.steam && on_copy.helper && on_copy.any);
    // only the copy's server left: still the prefix's
    bed.w().procs = vec![procs(&copy_bin).remove(2)];
    assert!(a.probe().any);
    assert!(needs_reread(&[copy.to_string_lossy().into_owned()]));
    drop(a);
    bed.done();
}

mod play {
    // STEAM-1 slice 3, the machine side of Play, with a fake machine and a fake clock: no Wine, no
    // Steam, no process is started or signalled (the stub programs of the `reg query` tests are
    // shell scripts written by the test).

    use super::super::play::SteamGameProcess;
    use super::super::probe::{tied, Look};
    use super::super::real::{self, RealSys};
    use super::super::*;
    use super::wine_procs::real::keep_user;
    use super::FakeChild;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;
    use vuretro_core::ports::{GameProcess, SteamHost};
    use vuretro_core::steam::IssueKind;
    use vuretro_core::steam_library::SteamGame;
    use vuretro_core::steam_play::{
        Clock, PlayLimits, LINE_STEAM_LAUNCHING, LINE_STEAM_SIGN_IN, LINE_STEAM_STARTING,
    };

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

    thread_local! {
        /// What one region call costs on the fake machine (the per-probe budget is spent by these).
        static REGION_COST: std::cell::Cell<Duration> =
            const { std::cell::Cell::new(Duration::from_micros(1)) };
    }

    /// The fake region walk: one call per region from the cursor `from` (a region's index), within
    /// `max_calls` calls and `budget` of time, stopping at the first hit (revision 2026-12-23).
    fn fake_regions(
        pid: u32,
        from: u64,
        max_calls: u32,
        budget: Duration,
        hit: &dyn Fn(&Path) -> bool,
    ) -> WalkStep {
        let cost = REGION_COST.with(|c| c.get());
        let maps = MAPS.with(|m| m.borrow().get(&pid).cloned());
        let Some(maps) = maps else {
            REGION_CALLS.with(|c| c.set(c.get() + 1));
            return WalkStep {
                end: WalkEnd::Failed,
                next: from,
                calls: 1,
                spent: cost,
            };
        };
        let mut i = from as usize;
        let mut calls = 0;
        let mut spent = Duration::ZERO;
        let end = loop {
            if i >= maps.len() {
                break WalkEnd::Ended;
            }
            if calls >= max_calls {
                break WalkEnd::CallBound;
            }
            if spent >= budget {
                break WalkEnd::TimeBound;
            }
            REGION_CALLS.with(|c| c.set(c.get() + 1));
            calls += 1;
            spent += cost;
            i += 1;
            if hit(&maps[i - 1]) {
                break WalkEnd::Hit;
            }
        };
        WalkStep {
            end,
            next: i as u64,
            calls,
            spent,
        }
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
            wine: false,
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
    fn tie_with(
        tie: &Tie,
        procs: &[ProcInfo],
        now: u64,
        reads: &std::cell::Cell<usize>,
    ) -> Vec<u32> {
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
        let dir =
            Path::new(PREFIX).join("drive_c/Program Files (x86)/Steam/steamapps/common/Spacewar");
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
        assert!(!a.probe().steam);
        let mut g = process(sys.clone(), clock, 0.0);
        g.stop();
        assert!(sys.calls.lock().unwrap().is_empty(), "nothing signalled");
    }

    #[test]
    fn the_steam_alone_probe_ties_steam_and_takes_nothing_for_the_game() {
        let clock = Arc::new(FakeClock::default());
        let sys = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| steam_procs())));
        let a = adapter(sys.clone(), clock);
        assert!(a.probe().steam);
        let drives = Drives::c_only(Path::new(PREFIX));
        assert_eq!(
            classify(&p(3, &[GAME_WIN], Some(PREFIX)), &drives, None),
            Kind::Other
        );
        // the server directory is worked out again at each probe (one stat each)
        assert!(a.probe().steam);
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
        assert!(!keep_user(None::<&u32>, Some(&501)));
        assert!(!keep_user(None::<&u32>, None));
        assert!(keep_user(Some(&501u32), Some(&501)));
        assert!(!keep_user(Some(&501u32), Some(&502)));
        assert!(!keep_user(Some(&501u32), None));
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
        /// The engine's `wine` (a stub script for the `reg query` tests).
        engine: Option<PathBuf>,
        /// The `reg query` runs the real way (`real::run_query`, through the engine's stub).
        real_query: bool,
        /// The limit each command run was given, by its label.
        limits: Mutex<Vec<(String, Duration)>>,
        /// The PID of the `steam.exe` a start spawns, and its life by clock time (revision
        /// 2026-12-23, ruling 3): by default it runs on.
        child_pid: u32,
        child_life: ChildLife,
        /// How many liveness checks of known PIDs were made (the steady follow, r10 L1).
        alive_checks: Mutex<usize>,
        /// STEAM-TRAY-1: the Mac Driver values written (kept apart from `calls`), the program of
        /// every command, and the `bin/wine` of Steam's engine copy (`None`: stock).
        writes: Mutex<Vec<String>>,
        programs: Mutex<Vec<PathBuf>>,
        copy: Option<PathBuf>,
    }

    type ChildLife = Arc<dyn Fn(f64) -> ChildNow + Send + Sync>;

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
                engine: Some(PathBuf::from("/x/bin/wine")),
                real_query: false,
                limits: Mutex::new(Vec::new()),
                child_pid: 300,
                child_life: Arc::new(|_| ChildNow::Running),
                alive_checks: Mutex::new(0),
                writes: Mutex::new(Vec::new()),
                programs: Mutex::new(Vec::new()),
                copy: None,
            }
        }
        fn t(&self) -> f64 {
            self.clock.now().as_secs_f64()
        }
    }

    impl ProcSys for FakeSys {
        fn processes(&self) -> Vec<ProcInfo> {
            *self.probes.lock().unwrap() += 1;
            let gone = self.gone.lock().unwrap().clone();
            (self.procs)(self.t())
                .into_iter()
                .filter(|p| !gone.contains(&p.pid))
                .collect()
        }
        fn server_dir(&self, prefix: &Path) -> Option<ServerDir> {
            *self.server_reads.lock().unwrap() += 1;
            (prefix == Path::new(PREFIX)).then(our_server)
        }
        fn descriptor_paths(&self, pid: u32) -> Option<Vec<PathBuf>> {
            HOLDS.with(|h| h.borrow().get(&pid).cloned().flatten())
        }
        fn region_walk(
            &self,
            pid: u32,
            from: u64,
            max_calls: u32,
            budget: Duration,
            hit: &dyn Fn(&Path) -> bool,
        ) -> WalkStep {
            fake_regions(pid, from, max_calls, budget, hit)
        }
        fn now_secs(&self) -> u64 {
            self.clock.now().as_secs()
        }
        fn alive(&self, pid: u32, start_time: u64) -> bool {
            *self.alive_checks.lock().unwrap() += 1;
            let gone = self.gone.lock().unwrap().clone();
            (self.procs)(self.t())
                .iter()
                .any(|p| p.pid == pid && p.start_time == start_time && !gone.contains(&pid))
        }
        fn processes_of(&self, pids: &[u32]) -> Vec<ProcInfo> {
            // a look at these PIDs only: not counted as a full look
            let gone = self.gone.lock().unwrap().clone();
            (self.procs)(self.t())
                .into_iter()
                .filter(|p| pids.contains(&p.pid) && !gone.contains(&p.pid))
                .collect()
        }
    }

    impl SteamSys for FakeSys {
        fn free_space(&self, _path: &Path) -> Option<u64> {
            None
        }
        fn engine_wine(&self) -> Option<PathBuf> {
            self.engine.clone()
        }
        fn fetch_engine(
            &self,
            _log: &dyn Fn(&str),
            _cancel: &AtomicBool,
        ) -> Result<PathBuf, String> {
            Err("no download in Play".into())
        }
        fn machine(&self) -> (bool, bool) {
            (true, false)
        }
        fn make_prefix(
            &self,
            _wine: &Path,
            _prefix: &Path,
            _env: &[(String, String)],
            _log: &dyn Fn(&str),
        ) -> Result<(), String> {
            Err("no prefix is made in Play".into())
        }
        fn fetch(&self, _url: &str, _max: u64, _cancel: &AtomicBool) -> Result<Vec<u8>, String> {
            Err("no download in Play".into())
        }
        fn run(
            &self,
            cmd: &command::Built,
            limit: Duration,
            _log: &Path,
            _stop: Option<(&AtomicBool, &command::Built)>,
        ) -> Result<(), String> {
            self.programs.lock().unwrap().push(cmd.program.clone());
            if cmd.args.first().map(String::as_str) == Some("reg")
                && cmd.args.get(1).map(String::as_str) == Some("add")
            {
                self.writes
                    .lock()
                    .unwrap()
                    .push(cmd.args.get(4).cloned().unwrap_or_default());
                return Ok(());
            }
            // only the hand-off is run and waited for in Play
            let label = cmd.args[1..].join(" ");
            self.limits.lock().unwrap().push((label.clone(), limit));
            self.calls.lock().unwrap().push(label);
            Ok(())
        }
        fn spawn(&self, cmd: &command::Built, _log: &Path) -> Result<Box<dyn Spawned>, String> {
            self.programs.lock().unwrap().push(cmd.program.clone());
            // Play starts Steam `-silent`
            self.calls
                .lock()
                .unwrap()
                .push(format!("start {}", cmd.args[1..].join(" ")));
            if let Some(e) = &self.start_err {
                return Err(e.clone());
            }
            // where Steam was started among the notes (r10: Play's line comes after it)
            self.notes.lock().unwrap().push("<steam started>".into());
            let clock = self.clock.clone();
            let life = self.child_life.clone();
            Ok(Box::new(FakeChild {
                pid: self.child_pid,
                now: Box::new(move || life(clock.now().as_secs_f64())),
            }))
        }
        fn query(
            &self,
            cmd: &command::Built,
            limit: Duration,
            log: &Path,
        ) -> Result<String, String> {
            self.programs.lock().unwrap().push(cmd.program.clone());
            self.calls.lock().unwrap().push("reg query".into());
            self.limits
                .lock()
                .unwrap()
                .push(("reg query".into(), limit));
            if self.real_query {
                return real::run_query(cmd, limit, log);
            }
            (self.active)(self.t()).ok_or_else(|| "the key is not there".to_string())
        }
        fn drive_links(&self, _prefix: &Path) -> Vec<(char, PathBuf)> {
            self.drives.clone()
        }
        fn steam_engine_ensure(&self, stock: &Path, _prune: bool) -> EngineChoice {
            match &self.copy {
                Some(c) => super::fake_copy_choice(c),
                None => EngineChoice::stock(stock, "no-pairing"),
            }
        }
        fn steam_engine_look(&self, stock: &Path) -> EngineChoice {
            self.steam_engine_ensure(stock, false)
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
        fn note(&self, _log: &Path, line: &str) {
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
            sys as Arc<dyn SteamSys>,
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
        // one look every 2 s, not every poll; once steady, a full look only every 10 s and a
        // check of the game's known processes in between (TA r9 test result ruling 1, L1)
        let probes = *sys.probes.lock().unwrap();
        let checks = *sys.alive_checks.lock().unwrap();
        assert!(
            (590..=610).contains(&(probes + checks)),
            "{probes} + {checks} looks"
        );
        assert!((115..=140).contains(&probes), "{probes} full looks");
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
        assert!(a.probe().steam);
        assert_eq!(a.signed_in(), Some(true));
        let notes = format!("{:?}", sys.notes.lock().unwrap());
        assert!(!notes.contains("bc614e"), "{notes}");
        let none = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| Vec::new())));
        let b = adapter(none.clone(), clock);
        assert!(!b.probe().steam);
        // without the engine nothing can be asked
        let mut no_engine =
            FakeSys::new(Arc::new(FakeClock::default()), Box::new(|_| steam_procs()));
        no_engine.engine = None;
        let no_engine = Arc::new(no_engine);
        let c = adapter(no_engine.clone(), Arc::new(FakeClock::default()));
        assert_eq!(c.signed_in(), None);
        assert!(no_engine.calls.lock().unwrap().is_empty());
    }

    // ---- the launch (tech design 6.2 3a-3e) ----

    fn dota() -> SteamGame {
        SteamGame {
            app_id: 570,
            name: "Dota 2".into(),
            install_dir: PathBuf::from(GAME_DIR),
            size: 1,
            installed: true,
        }
    }

    /// The one Steam adapter, on the fake machine (its data folder `/data` is never written: the
    /// fake keeps the notes).
    fn adapter(sys: Arc<FakeSys>, clock: Arc<FakeClock>) -> SteamAdapter {
        SteamAdapter::with_shared_sys(Paths::new("/data"), sys).with_clock(clock)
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
        // the hand-off and the sign-in check are bounded (TD 6.2 c, 6.5)
        let limits = sys.limits.lock().unwrap().clone();
        assert!(limits.contains(&("-applaunch 570".into(), Duration::from_secs(30))));
        assert!(limits.contains(&("reg query".into(), Duration::from_secs(5))));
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

    // STEAM-TRAY-1 U-13/U-14 for Play: the cold start writes the three values, then every command of
    // the run comes from the resolved engine
    #[test]
    fn play_runs_steam_and_the_hand_off_on_the_resolved_engine() {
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
        sys.copy = Some(PathBuf::from(
            "/data/native/steam-engine/k/sikarugir-10.0/bin/wine",
        ));
        let sys = Arc::new(sys);
        let a = adapter(sys.clone(), clock);
        let stop = AtomicBool::new(false);
        assert!(a.launch(&dota(), &stop, &|_| {}).is_ok());
        assert_eq!(
            *sys.writes.lock().unwrap(),
            ["ShowInDock", "ShowTrayIcon", "DockWhileWindow"]
        );
        let calls = sys.calls.lock().unwrap().clone();
        assert_eq!(calls.first().map(String::as_str), Some("start -silent"));
        assert!(calls.contains(&"-applaunch 570".to_string()));
        let programs = sys.programs.lock().unwrap().clone();
        assert!(programs.len() >= 4, "{programs:?}");
        for p in programs {
            assert_eq!(
                p,
                PathBuf::from("/data/native/steam-engine/k/sikarugir-10.0/bin/wine")
            );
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
            let game = SteamGame {
                install_dir: PathBuf::from(&dir),
                ..dota()
            };
            let e = a.launch(&game, &stop, &|_| {}).err().expect(&dir);
            assert_eq!(e.kind, IssueKind::Other, "{dir}");
        }
        assert!(sys.calls.lock().unwrap().is_empty(), "nothing was started");
    }

    #[test]
    fn without_the_engine_play_is_not_set_up_and_nothing_runs() {
        let clock = Arc::new(FakeClock::default());
        let mut sys = FakeSys::new(clock.clone(), Box::new(|_| steam_procs()));
        sys.engine = None;
        let sys = Arc::new(sys);
        let a = adapter(sys.clone(), clock);
        let stop = AtomicBool::new(false);
        let e = a.launch(&dota(), &stop, &|_| {}).err().expect("no engine");
        assert_eq!(e.kind, IssueKind::NotSetUp);
        assert!(sys.calls.lock().unwrap().is_empty());
        assert_eq!(
            command::prefix_of(&Paths::new("/data")),
            PathBuf::from(PREFIX)
        );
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
        let game = SteamGame {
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

    /// A command whose program is `program` (a stub script standing in for Wine).
    // ---- revision 2026-12-23: the Steam the app started, EARLY_END, the failure line ----

    #[test]
    fn the_steam_the_app_started_counts_as_steam_while_it_lives_whatever_its_command_line() {
        let clock = Arc::new(FakeClock::default());
        let mut sys = FakeSys::new(
            clock.clone(),
            Box::new(|t| {
                // the child's own line is still the loader's, and nothing ties it
                vec![ProcInfo {
                    pid: 300,
                    cmd: vec!["/x/wswine.bundle/bin/wine".into(), "steam.exe".into()],
                    start_time: if t < 20.0 { 0 } else { 50 },
                    wine: false,
                }]
            }),
        );
        sys.child_life = Arc::new(|t| {
            if t < 30.0 {
                ChildNow::Running
            } else {
                ChildNow::Exited(Some(0))
            }
        });
        let sys = Arc::new(sys);
        let a = adapter(sys.clone(), clock.clone());
        // STEAM-TRAY-1: a start takes the resolved engine
        let wine = EngineChoice::stock(Path::new("/x/bin/wine"), "stock");
        assert!(!a.probe().steam);
        a.start(&wine, command::SteamArg::Silent).unwrap();
        let first = a.probe();
        assert!(first.steam && first.any, "{first:?}");
        // the same PID with another start time is another process
        advance(&clock, 21.0);
        assert!(!a.probe().steam);
        // a new start (Open Steam): counted until it exits
        a.start(&wine, command::SteamArg::Plain).unwrap();
        assert!(a.probe().steam);
        advance(&clock, 10.0);
        let after = a.probe();
        assert!(!after.steam && !after.any, "{after:?}");
    }

    #[test]
    fn a_hand_off_child_is_never_steam() {
        let clock = Arc::new(FakeClock::default());
        let sys = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| Vec::new())));
        let a = adapter(sys.clone(), clock);
        // STEAM-TRAY-1: a start takes the resolved engine
        let wine = EngineChoice::stock(Path::new("/x/bin/wine"), "stock");
        // an Uninstall that starts Steam from cold is followed (REQ-STEAMPATCH-39, DEF-034); one
        // handed to a Steam that runs is not
        a.start(&wine, command::SteamArg::Shutdown).unwrap();
        assert!(!a.probe().steam, "the shutdown hand-off");
        a.start(&wine, command::SteamArg::AppLaunch(570)).unwrap();
        assert!(!a.probe().steam, "the -applaunch hand-off");
        let clock = Arc::new(FakeClock::default());
        let sys = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| steam_procs())));
        let a = adapter(sys.clone(), clock);
        a.start(&wine, command::SteamArg::Uninstall(570)).unwrap();
        assert_eq!(a.child_seen(&[]), ChildSeen::None, "the uninstall hand-off");
    }

    /// The tie lines of a Play failure in `notes`.
    fn tie_lines(sys: &FakeSys) -> Vec<String> {
        sys.notes
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.contains("Play failure tie:"))
            .cloned()
            .collect()
    }

    #[test]
    fn a_play_whose_spawned_steam_lives_but_is_not_yet_tied_waits_for_it() {
        // the first real Play: steam.exe ran (the app's child) and was never tied
        let clock = Arc::new(FakeClock::default());
        let mut sys = FakeSys::new(
            clock.clone(),
            Box::new(|t| {
                let mut v = Vec::new();
                if t >= 80.0 {
                    v.push(game_proc(200));
                }
                v
            }),
        );
        sys.active =
            Box::new(|t| (t >= 60.0).then(|| "    ActiveUser    REG_DWORD    0x1\n".into()));
        let sys = Arc::new(sys);
        let a = adapter(sys.clone(), clock.clone());
        let stop = AtomicBool::new(false);
        let r = a.launch(&dota(), &stop, &|_| {});
        assert!(r.is_ok(), "{:?}", r.err());
        assert!(clock.now() >= Duration::from_secs(80));
        let notes = sys.notes.lock().unwrap().join("\n");
        assert!(!notes.contains("SteamDidNotStart"), "{notes}");
    }

    #[test]
    fn a_spawned_steam_that_exits_with_nothing_left_did_not_start_ten_seconds_later() {
        let clock = Arc::new(FakeClock::default());
        let mut sys = FakeSys::new(clock.clone(), Box::new(|_| Vec::new()));
        // it ends before anyone could be signed in
        sys.active = Box::new(|_| None);
        sys.child_life = Arc::new(|t| {
            if t < 3.0 {
                ChildNow::Running
            } else {
                ChildNow::Exited(Some(0))
            }
        });
        let sys = Arc::new(sys);
        let a = adapter(sys.clone(), clock.clone());
        let stop = AtomicBool::new(false);
        let e = a.launch(&dota(), &stop, &|_| {}).err().expect("no Steam");
        assert_eq!(e.kind, IssueKind::SteamDidNotStart);
        let t = clock.now().as_secs_f64();
        assert!((13.0..16.1).contains(&t), "gave up at {t} s");
        let lines = tie_lines(&sys);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].contains("spawned child alive: no, exit code: 0"),
            "{}",
            lines[0]
        );
    }

    #[test]
    fn a_spawned_steam_that_exits_while_the_prefix_server_lives_is_waited_for() {
        let clock = Arc::new(FakeClock::default());
        let mut sys = FakeSys::new(
            clock.clone(),
            Box::new(|_| vec![p(400, &["/x/wswine.bundle/bin/wineserver"], Some(PREFIX))]),
        );
        sys.child_life = Arc::new(|t| {
            if t < 3.0 {
                ChildNow::Running
            } else {
                ChildNow::Exited(Some(0))
            }
        });
        sys.active = Box::new(|_| None);
        let sys = Arc::new(sys);
        let a = adapter(sys.clone(), clock.clone());
        let stop = AtomicBool::new(false);
        let e = a
            .launch(&dota(), &stop, &|_| {})
            .err()
            .expect("never ready");
        assert_eq!(e.kind, IssueKind::NotReady);
        assert!(clock.now() >= Duration::from_secs(210));
    }

    #[test]
    fn every_play_failure_but_cancelled_writes_one_tie_line_in_numbers_only() {
        type Setup = Box<dyn Fn(&mut FakeSys)>;
        let failures: Vec<(IssueKind, Setup, bool)> = vec![
            (
                IssueKind::NotReady,
                Box::new(|s: &mut FakeSys| s.active = Box::new(|_| None)),
                false,
            ),
            (
                IssueKind::NotSignedIn,
                Box::new(|s: &mut FakeSys| {
                    s.active = Box::new(|_| Some("    ActiveUser    REG_DWORD    0x0\n".into()))
                }),
                false,
            ),
            (
                IssueKind::GameDidNotStart,
                Box::new(|_: &mut FakeSys| {}),
                false,
            ),
            (
                IssueKind::SteamDidNotStart,
                Box::new(|s: &mut FakeSys| {
                    s.procs = Box::new(|_| Vec::new());
                    s.start_err = Some("cannot start".into());
                }),
                false,
            ),
            (IssueKind::Cancelled, Box::new(|_: &mut FakeSys| {}), true),
        ];
        for (kind, setup, cancel) in failures {
            let clock = Arc::new(FakeClock::default());
            let mut sys = FakeSys::new(clock.clone(), Box::new(|_| steam_procs()));
            setup(&mut sys);
            let sys = Arc::new(sys);
            let a = adapter(sys.clone(), clock);
            let stop = AtomicBool::new(cancel);
            let e = a.launch(&dota(), &stop, &|_| {}).err().expect("a failure");
            assert_eq!(e.kind, kind);
            let lines = tie_lines(&sys);
            if cancel {
                assert!(lines.is_empty(), "{kind:?}: {lines:?}");
                continue;
            }
            assert_eq!(lines.len(), 1, "{kind:?}: {lines:?}");
            let line = &lines[0];
            for part in [
                " processes; walks: ",
                " tied, ",
                " partial (cursor), ",
                " not tied; spawned child alive: ",
                ", exit code: ",
            ] {
                assert!(line.contains(part), "{kind:?}: {line}");
            }
            assert!(!line.contains('/') && !line.contains('\\'), "{line}");
        }
        // a folder refused before anything runs is a failure too
        let clock = Arc::new(FakeClock::default());
        let sys = Arc::new(FakeSys::new(clock.clone(), Box::new(|_| steam_procs())));
        let a = adapter(sys.clone(), clock);
        let outside = SteamGame {
            install_dir: PathBuf::from("/Users/me/Documents"),
            ..dota()
        };
        let stop = AtomicBool::new(false);
        assert!(a.launch(&outside, &stop, &|_| {}).is_err());
        assert_eq!(tie_lines(&sys).len(), 1);
    }

    fn stub_command(program: &Path) -> command::Built {
        command::Built {
            program: program.to_path_buf(),
            args: Vec::new(),
            env: Vec::new(),
            cwd: PathBuf::new(),
        }
    }

    /// Write an executable stub script.
    fn stub(dir: &Path, name: &str, script: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn the_active_user_query_is_read_in_memory_and_never_written_to_steams_log() {
        // TA conformance slice 3, seam 4: through the one builder and `SteamSys::query`, with a stub
        // program standing in for Wine (no Wine is run): the account's ID never reaches steam.log
        let dir = tempfile::tempdir().unwrap();
        let wine = stub(
        dir.path(),
        "wine",
        "#!/bin/sh\necho 'HKEY_CURRENT_USER\\Software\\Valve\\Steam\\ActiveProcess'\necho '    ActiveUser    REG_DWORD    0x00bc614e'\necho 'stub: a warning on stderr' >&2\n",
    );
        let paths = Paths::new(dir.path().join("data"));
        let mut sys = FakeSys::new(Arc::new(FakeClock::default()), Box::new(|_| Vec::new()));
        sys.engine = Some(wine);
        sys.real_query = true;
        let sys = Arc::new(sys);
        let a = SteamAdapter::with_shared_sys(paths.clone(), sys.clone());
        assert_eq!(a.signed_in(), Some(true));
        let log = std::fs::read_to_string(a.steam_log()).unwrap_or_default();
        assert!(!log.to_lowercase().contains("bc614e"), "{log}");
        assert!(
            log.contains("stub: a warning on stderr"),
            "errors go to the log: {log}"
        );
        let notes = format!("{:?}", sys.notes.lock().unwrap());
        assert!(!notes.to_lowercase().contains("bc614e"), "{notes}");

        // a query that hangs is ended at its bound and answers nothing
        let hang = stub(dir.path(), "hang", "#!/bin/sh\nsleep 30\n");
        let at = std::time::Instant::now();
        let r = real::run_query(
            &stub_command(&hang),
            Duration::from_millis(300),
            &a.steam_log(),
        );
        assert!(r.is_err());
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
            let game = SteamGame {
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
        let game = SteamGame {
            install_dir: PathBuf::from(format!(
                "{PREFIX}/libs/SteamLibrary/steamapps/common/Hades"
            )),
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

    #[test]
    fn a_child_left_holding_the_output_does_not_stretch_the_sign_in_check() {
        // DEF-STEAM3-05 (TA S7): the query prints its answer, leaves a child with the pipe open and
        // exits; the answer must still come within the bound
        let dir = tempfile::tempdir().unwrap();
        let wine = stub(
            dir.path(),
            "wine",
            "#!/bin/sh\necho '    ActiveUser    REG_DWORD    0x1'\nsleep 8 &\nexit 0\n",
        );
        let at = std::time::Instant::now();
        let _ = real::run_query(
            &stub_command(&wine),
            Duration::from_millis(1500),
            &dir.path().join("steam.log"),
        );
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

    /// The real machine, read-only (ADR-011 validation; TD 9, ruling 2026-12-22): one probe of this
    /// Mac's processes through the app's own persistent table and tie, cold and warm. The warm probe
    /// must take at most 20 ms in a release build (3x that in a debug build). The prefix is
    /// `VURETRO_TEST_STEAM_PREFIX` when set, otherwise the G-1 prefix. Run by exact name:
    /// `cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::play::real_probe_timing`.
    #[test]
    #[ignore]
    fn real_probe_timing() {
        // the chosen prefix's server when it is there (read-only), so a running Steam is tied with
        // the region pass; otherwise the fake prefix (nothing tied)
        let real = test_prefix();
        // a prefix asked for by name must be there: never measure the fake one instead
        assert!(
            std::env::var_os("VURETRO_TEST_STEAM_PREFIX").is_none_or(|p| p.is_empty())
                || real.is_dir(),
            "VURETRO_TEST_STEAM_PREFIX is not a folder"
        );
        // a data folder that is never written: nothing is noted here
        let sys = RealSys::new(Paths::new(
            std::env::temp_dir().join("vuretro-g1-read-only"),
        ));
        let prefix = if real.is_dir() {
            real
        } else {
            PathBuf::from(PREFIX)
        };
        let tie = Tie::default();
        let mut warm = Duration::ZERO;
        for round in ["cold", "warm", "warm"] {
            let at = std::time::Instant::now();
            let procs = sys.processes();
            // the supervisor's look (no game, "other" walked when nothing else is tied): the
            // heaviest one
            let drives = Drives::c_only(&prefix);
            let look = Look {
                drives: &drives,
                game: None,
                others: true,
            };
            let ours = tied(&sys, &tie, &prefix, &procs, true, &look);
            let took = at.elapsed();
            println!(
                "{round}: {} processes, {} tied, {:?}; regions {:?}",
                procs.len(),
                ours.len(),
                took,
                tie.region_stats()
            );
            if round == "warm" {
                warm = warm.max(took);
            }
        }
        // whether the prefix's own server is seen holding its directory (the quit hook's `any`)
        if let Some(server) = sys.server_dir(&prefix) {
            let servers = sys
                .processes()
                .into_iter()
                .filter(|p| p.cmd.first().is_some_and(|a| a.ends_with("/wineserver")))
                .filter(|p| {
                    sys.descriptor_paths(p.pid)
                        .is_some_and(|d| server.held_by(&d))
                })
                .count();
            println!("wineservers holding the prefix's directory: {servers}");
        }
        let budget = if cfg!(debug_assertions) {
            Duration::from_millis(60)
        } else {
            Duration::from_millis(20)
        };
        println!(
            "warm probe {warm:?}, budget {budget:?} ({} build)",
            if cfg!(debug_assertions) {
                "debug, 3x"
            } else {
                "release"
            }
        );
        assert!(warm <= budget, "warm probe {warm:?} over {budget:?}");
    }

    /// The G-1 test prefix, read-only (ADR-011 brief item 9): when its Steam runs, every one of its
    /// Wine processes holds the prefix's server directory, read through `proc_pidinfo`. Nothing is
    /// started, stopped or signalled, and no file of the prefix is opened (only `stat` of its folder).
    #[test]
    #[ignore]
    fn real_tie_on_the_g1_prefix() {
        let home = std::env::var("HOME").unwrap();
        let prefix = PathBuf::from(home)
            .join("Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir");
        let dir = tempfile::tempdir().unwrap();
        let sys = RealSys::new(Paths::new(dir.path()));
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

    /// The liveness check of the steady follow against this test's own process (macOS, read-only):
    /// alive with the start time the process table gives, not with another one.
    #[test]
    fn the_liveness_check_knows_this_process_by_its_start_time() {
        let dir = tempfile::tempdir().unwrap();
        let sys = RealSys::new(Paths::new(dir.path().join("data")));
        let me = std::process::id();
        let start = sys
            .processes()
            .into_iter()
            .find(|p| p.pid == me)
            .expect("this process is listed")
            .start_time;
        assert!(sys.alive(me, start));
        assert!(!sys.alive(me, start + 1));
        assert!(!sys.alive(u32::MAX - 1, start));
    }

    /// The descriptor reader against this test's own process (macOS, read-only): a file held open in
    /// a folder named like a Wine server directory is listed with its path, so the tie can see it.
    #[test]
    fn the_descriptor_reader_lists_a_file_this_process_holds_open() {
        let dir = tempfile::tempdir().unwrap();
        let server = dir.path().join(".wine-501").join("server-1000011-26fec6b");
        std::fs::create_dir_all(&server).unwrap();
        let file = server.join("tmpmap-1f44cb01");
        let held = std::fs::File::create(&file).unwrap();
        let sys = RealSys::new(Paths::new(dir.path().join("data")));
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

    // ---- r5: the mapped-region pass (TA r4 addendum, ruling 1; tech design G-1 B2 item 2), with
    // the walk of revision 2026-12-23 (a cursor, one budget per probe, Steam first) ----

    /// What a process is for the walk order: by its program, with the game of `GAME_DIR`.
    fn kind_for_walk(p: &ProcInfo) -> Kind {
        classify(
            p,
            &Drives::c_only(Path::new(PREFIX)),
            Some(Path::new(GAME_DIR)),
        )
    }

    fn tie_walking(tie: &Tie, procs: &[ProcInfo], now: u64, others: bool) -> Vec<u32> {
        let server = our_server();
        let walks = Walks {
            regions: &fake_regions,
            kind: &kind_for_walk,
            others,
            budget: WALK_BUDGET,
        };
        tie.ours_with_regions(
            procs,
            Some(&server),
            &|pid| HOLDS.with(|h| h.borrow().get(&pid).cloned().flatten()),
            &walks,
            true,
            now,
        )
        .iter()
        .map(|p| p.pid)
        .collect()
    }

    fn tie_with_regions(tie: &Tie, procs: &[ProcInfo], now: u64) -> Vec<u32> {
        tie_walking(tie, procs, now, true)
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
        // it stopped at the first hit (31 calls); with Steam's UI tied, "other" is not walked
        // (revision 2026-12-23, ruling 2)
        assert_eq!(region_calls(), 31);
        let stats = tie.region_stats();
        assert_eq!((stats.walks, stats.hits), (1, 1));
        let drives = Drives::c_only(Path::new(PREFIX));
        assert_eq!(classify(&procs[0], &drives, None), Kind::Helper);
        // nothing of Steam, its UI or the game tied: "other" is walked for `any`
        let tie = Tie::default();
        assert!(tie_with_regions(&tie, &procs[1..], 100).is_empty());
        assert_eq!(region_calls(), 31 + 4);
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
    fn a_bounded_walk_of_an_old_process_is_not_cached_and_resumes_from_its_cursor() {
        // revision 2026-12-23, ruling 1: the first real Play's steam.exe (thousands of regions)
        let tie = Tie::default();
        let mut steam = mapping_only(31, &[STEAM_WIN], OUR_SERVER, 10_000);
        steam.start_time = 10;
        // 6 ms at 1 us a call: 6000 regions this probe, not tied, not cached
        assert!(tie_with_regions(&tie, std::slice::from_ref(&steam), 100).is_empty());
        assert_eq!(region_calls(), 6000);
        assert_eq!(tie.region_stats().partial, 1);
        // the next probe goes on from region 6000 (not from 0) and ties it
        assert_eq!(
            tie_with_regions(&tie, std::slice::from_ref(&steam), 102),
            vec![31]
        );
        assert_eq!(region_calls(), 10_001);
        // tied: cached, walked no more
        assert_eq!(
            tie_with_regions(&tie, std::slice::from_ref(&steam), 104),
            vec![31]
        );
        assert_eq!(region_calls(), 10_001);
    }

    #[test]
    fn a_complete_walk_without_a_hit_is_cached_as_not_ours_once_the_process_is_settled() {
        let tie = Tie::default();
        let mut other = mapping_only(32, &[STEAM_WIN], OTHER_SERVER, 9);
        other.start_time = 10;
        assert!(tie_with_regions(&tie, std::slice::from_ref(&other), 100).is_empty());
        assert_eq!(region_calls(), 10);
        assert_eq!(tie.region_stats().not_tied, 1);
        assert!(tie_with_regions(&tie, std::slice::from_ref(&other), 102).is_empty());
        assert_eq!(region_calls(), 10, "not walked again");
        // a failed call on a settled process: not ours, kept
        let mut broken = p(33, &[STEAM_WIN], None);
        broken.start_time = 10;
        assert!(tie_with_regions(&tie, std::slice::from_ref(&broken), 100).is_empty());
        assert!(tie_with_regions(&tie, std::slice::from_ref(&broken), 102).is_empty());
        assert_eq!(region_calls(), 11);
        // a young process is walked again from the start (it may map its server files later)
        let mut young = mapping_only(34, &[STEAM_WIN], OTHER_SERVER, 9);
        young.start_time = 99;
        assert!(tie_with_regions(&tie, std::slice::from_ref(&young), 100).is_empty());
        assert!(tie_with_regions(&tie, std::slice::from_ref(&young), 101).is_empty());
        assert_eq!(region_calls(), 31);
    }

    #[test]
    fn one_walk_budget_is_shared_per_probe_and_steam_is_walked_before_other() {
        let tie = Tie::default();
        let mut other = mapping_only(41, &[r"C:\windows\system32\services.exe"], OUR_SERVER, 5000);
        other.start_time = 10;
        let mut steam = mapping_only(42, &[STEAM_WIN], OUR_SERVER, 8000);
        steam.start_time = 10;
        let procs = vec![other.clone(), steam.clone()];
        // listed first, "other" still waits: Steam takes the whole 6 ms
        assert!(tie_with_regions(&tie, &procs, 100).is_empty());
        assert_eq!(region_calls(), 6000);
        // the next probe finishes Steam (2001 calls) and, Steam tied, does not walk "other"
        assert_eq!(tie_with_regions(&tie, &procs, 102), vec![42]);
        assert_eq!(region_calls(), 8001);
        // without `any` (Play's look), "other" is never walked
        let tie = Tie::default();
        assert!(tie_walking(&tie, std::slice::from_ref(&other), 100, false).is_empty());
        assert_eq!(region_calls(), 8001);
    }

    #[test]
    fn a_process_walked_up_to_its_lifetime_cap_is_not_ours_and_is_walked_no_more() {
        let tie = Tie::default();
        let mut huge = mapping_only(51, &[STEAM_WIN], OUR_SERVER, 70_000);
        huge.start_time = 10;
        for probe in 0..12 {
            assert!(
                tie_with_regions(&tie, std::slice::from_ref(&huge), 100 + probe).is_empty(),
                "probe {probe}"
            );
        }
        assert_eq!(region_calls(), REGION_LIFETIME_CALLS as usize);
        assert!(tie_with_regions(&tie, std::slice::from_ref(&huge), 200).is_empty());
        assert_eq!(region_calls(), REGION_LIFETIME_CALLS as usize);
    }

    #[test]
    fn the_bounds_are_the_tech_designs() {
        assert_eq!(REGION_LIFETIME_CALLS, 65_536);
        assert_eq!(WALK_BUDGET, Duration::from_millis(6));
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
        let dir =
            Path::new(PREFIX).join("drive_c/Program Files (x86)/Steam/steamapps/common/Spacewar");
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

    // ---- r10 (TA r9 test result rulings 1, 3, 4) ----

    /// The clock times at which `g` took a full look, polling every 0.1 s up to `until`.
    fn full_looks(
        g: &mut SteamGameProcess,
        sys: &FakeSys,
        clock: &FakeClock,
        until: f64,
    ) -> (Vec<f64>, bool) {
        let mut at = Vec::new();
        let mut ended = false;
        while clock.now().as_secs_f64() < until && !ended {
            let before = *sys.probes.lock().unwrap();
            ended = g.poll().unwrap().is_some();
            if *sys.probes.lock().unwrap() > before {
                at.push(clock.now().as_secs_f64());
            }
            advance(clock, 0.1);
        }
        (at, ended)
    }

    #[test]
    fn a_steady_game_gets_no_full_look_between_the_ten_second_probes() {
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
        let (at, ended) = full_looks(&mut g, &sys, &clock, 60.0);
        assert!(!ended);
        // three full looks in a row see it (2, 4, 6 s), then one every 10 s
        assert_eq!(at.len(), 3 + 5, "{at:?}");
        for w in at[2..].windows(2) {
            assert!(
                w[1] - w[0] >= 9.9,
                "a full look between the 10 s probes: {at:?}"
            );
        }
        // in between, the known PIDs were checked every 2 s
        assert!(*sys.alive_checks.lock().unwrap() >= 20);
    }

    #[test]
    fn a_vanished_game_process_gets_a_full_look_at_once_before_the_end_wait() {
        let clock = Arc::new(FakeClock::default());
        let sys = Arc::new(FakeSys::new(
            clock.clone(),
            Box::new(|t| {
                let mut v = steam_procs();
                if t < 30.0 {
                    v.push(game_proc(200));
                }
                v
            }),
        ));
        let mut g = process(sys.clone(), clock.clone(), 0.0);
        let (at, ended) = full_looks(&mut g, &sys, &clock, 60.0);
        assert!(ended);
        // the first check that finds it gone looks at everything at once
        assert!(
            at.iter().any(|t| (30.0..32.1).contains(t)),
            "no full look when it went: {at:?}"
        );
        // the end rule is unchanged: 5 s after the last look that saw it (at most one probe late)
        let end = clock.now().as_secs_f64();
        assert!((33.0..37.5).contains(&end), "ended at {end}");
        let ran = g.ran_for().unwrap().as_secs_f64();
        assert!((28.0..=32.0).contains(&ran), "ran for {ran}");
    }

    #[test]
    fn while_a_game_is_followed_the_supervisors_look_reuses_the_follows_look() {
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
        let a = adapter(sys.clone(), clock.clone());
        let stop = AtomicBool::new(false);
        let mut g = a.launch(&dota(), &stop, &|_| {}).expect("the game runs");
        // the follow's first full look
        let before = *sys.probes.lock().unwrap();
        while *sys.probes.lock().unwrap() == before {
            advance(&clock, 0.1);
            g.poll().unwrap();
        }
        let looks = *sys.probes.lock().unwrap();
        let _ = a.status();
        assert_eq!(
            *sys.probes.lock().unwrap(),
            looks,
            "the supervisor took a look of its own"
        );
        // no game followed: the supervisor looks itself
        drop(g);
        let _ = a.status();
        assert_eq!(*sys.probes.lock().unwrap(), looks + 1);
    }

    #[test]
    fn play_writes_its_line_after_it_started_steam() {
        let clock = Arc::new(FakeClock::default());
        let sys = Arc::new(FakeSys::new(
            clock.clone(),
            Box::new(|t| {
                let mut v = Vec::new();
                if t >= 4.0 {
                    v.extend(steam_procs());
                }
                if t >= 20.0 {
                    v.push(game_proc(200));
                }
                v
            }),
        ));
        let a = adapter(sys.clone(), clock);
        let stop = AtomicBool::new(false);
        assert!(a.launch(&dota(), &stop, &|_| {}).is_ok());
        let notes = sys.notes.lock().unwrap().clone();
        let started = notes
            .iter()
            .position(|l| l == "<steam started>")
            .expect("Steam was started");
        assert!(
            notes[started..].iter().any(|l| l == "Play: app 570"),
            "{notes:?}"
        );
    }

    /// A process table that reads a command line only when it has none (sysinfo's `OnlyIfNotSet`),
    /// unless asked to read some again; the truth comes from a function of the clock.
    struct FakeTable {
        truth: Box<dyn Fn(u64) -> Vec<ProcInfo>>,
        now: u64,
        cache: std::collections::HashMap<(u32, u64), Vec<String>>,
        reads: usize,
    }

    impl ProcTable for FakeTable {
        fn refresh_all(&mut self) {
            let live = (self.truth)(self.now);
            self.cache.retain(|(pid, start), _| {
                live.iter().any(|p| p.pid == *pid && p.start_time == *start)
            });
            for p in live {
                if let std::collections::hash_map::Entry::Vacant(e) =
                    self.cache.entry((p.pid, p.start_time))
                {
                    e.insert(p.cmd);
                    self.reads += 1;
                }
            }
        }
        fn reread(&mut self, pids: &[u32]) {
            for p in (self.truth)(self.now) {
                if pids.contains(&p.pid) {
                    self.cache.insert((p.pid, p.start_time), p.cmd);
                    self.reads += 1;
                }
            }
        }
        fn list(&self) -> Vec<ProcInfo> {
            let mut v: Vec<ProcInfo> = self
                .cache
                .iter()
                .map(|((pid, start), cmd)| ProcInfo {
                    pid: *pid,
                    cmd: cmd.clone(),
                    start_time: *start,
                    wine: false,
                })
                .collect();
            v.sort_by_key(|p| p.pid);
            v
        }
    }

    #[test]
    fn a_young_process_seen_as_wines_loader_is_read_again_and_becomes_the_game() {
        const PENTASMA: &str =
            r"C:\Program Files (x86)\Steam\steamapps\common\Pentasma\Pentasma.exe";
        let mut table = FakeTable {
            truth: Box::new(|now| {
                vec![
                    // the game: Wine's loader name first, its Windows line from 102 s
                    ProcInfo {
                        pid: 200,
                        cmd: if now < 102 {
                            vec!["/x/wswine.bundle/bin/wine64-preloader".into()]
                        } else {
                            vec![PENTASMA.into()]
                        },
                        start_time: 100,
                        wine: false,
                    },
                    // an old loader-named process: never read again
                    ProcInfo {
                        pid: 201,
                        cmd: vec!["wine64-preloader".into()],
                        start_time: 10,
                        wine: false,
                    },
                    // a young process that matched at once: never read again
                    ProcInfo {
                        pid: 202,
                        cmd: vec![STEAM_WIN.into()],
                        start_time: 100,
                        wine: false,
                    },
                ]
            }),
            now: 100,
            cache: Default::default(),
            reads: 0,
        };
        let mut recheck = ArgvRecheck::default();
        let first = look(&mut table, &mut recheck, 100);
        assert_eq!(first.len(), 3);
        assert_eq!(table.reads, 3);
        table.now = 101;
        look(&mut table, &mut recheck, 101);
        assert_eq!(
            table.reads, 4,
            "only the young loader-named process is read again"
        );
        table.now = 103;
        let procs = look(&mut table, &mut recheck, 103);
        let game = procs.iter().find(|p| p.pid == 200).unwrap();
        let dir =
            Path::new(PREFIX).join("drive_c/Program Files (x86)/Steam/steamapps/common/Pentasma");
        assert_eq!(
            classify(game, &Drives::c_only(Path::new(PREFIX)), Some(&dir)),
            Kind::Game
        );
        // recognised: no more reads, even while it is young
        table.now = 104;
        let reads = table.reads;
        look(&mut table, &mut recheck, 104);
        assert_eq!(table.reads, reads);
        // a loader-named process is read again only until it is 5 s old
        assert!(needs_reread(&args(&["/x/bin/wine64-preloader"])));
        assert!(needs_reread(&args(&[])));
        assert!(needs_reread(&args(&[
            r"C:\windows\command\start.exe",
            "/exec"
        ])));
        assert!(!needs_reread(&args(&[STEAM_WIN])));
        assert!(!needs_reread(&args(&["/bin/zsh"])));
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
        // revision 2026-12-23, ruling 5: the same numbers as the line of a failed Play
        let line = notes
            .iter()
            .find(|l| l.contains("tie:"))
            .unwrap_or_else(|| panic!("no tie line in {notes:?}"));
        assert!(line.contains("walks: 1 tied"), "{line}");
        assert!(
            line.contains("partial (cursor)") && line.contains("not tied"),
            "{line}"
        );
        assert!(!line.contains('/') && !line.contains('\\'), "{line}");
    }

    /// The region reader against this test's own process (macOS, read-only): a file mapped and then
    /// closed (no descriptor left) is found by the region pass, and not by the descriptor pass.
    #[test]
    fn the_region_reader_finds_a_file_this_process_only_maps() {
        use std::os::unix::io::AsRawFd;
        let dir = tempfile::tempdir().unwrap();
        // a server of its own: another test of this process holds a file of `our_server()` open
        let name = ServerDir::new(501, 0x1000011, 0x26f_0003);
        let server = dir.path().join(name.uid_dir()).join(name.server());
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
        let sys = RealSys::new(Paths::new(dir.path().join("data")));
        let me = std::process::id();
        let fds = sys.descriptor_paths(me).unwrap();
        assert!(!name.held_by(&fds), "no descriptor left");
        let at = std::time::Instant::now();
        // the whole walk, resumed from its cursor until it ends (at most the lifetime cap)
        let hit = |path: &Path| name.held_by(&[path.to_path_buf()]);
        let mut from = 0;
        let mut used = 0;
        let end = loop {
            let step = sys.region_walk(me, from, REGION_LIFETIME_CALLS - used, WALK_BUDGET, &hit);
            used += step.calls;
            if !matches!(step.end, WalkEnd::TimeBound) {
                break step.end;
            }
            assert!(step.next > from, "the cursor moves on");
            from = step.next;
        };
        let took = at.elapsed();
        // SAFETY: the mapping made above.
        unsafe { libc::munmap(addr, 4096) };
        assert_eq!(end, WalkEnd::Hit, "after {took:?}");
        // a PID that does not exist: the walk fails at once
        assert_eq!(
            sys.region_walk(u32::MAX - 1, 0, 10, WALK_BUDGET, &|_| true)
                .end,
            WalkEnd::Failed
        );
    }

    /// A real prefix, read-only, with Steam and a game running (started by a person, never by the
    /// test): the tie finds the game under `VURETRO_TEST_GAME_DIR` (its Mac install folder). The
    /// prefix is `VURETRO_TEST_STEAM_PREFIX` when set, otherwise the G-1 prefix. Run by exact name:
    /// `cargo test -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::play::real_tie_classifies_the_running_game`
    #[test]
    #[ignore]
    fn real_tie_classifies_the_running_game() {
        let (sys, prefix, server) = real_at(test_prefix());
        let dir =
            PathBuf::from(std::env::var("VURETRO_TEST_GAME_DIR").expect("VURETRO_TEST_GAME_DIR"));
        let procs = sys.processes();
        let tie = Tie::default();
        let drives = Drives::c_only(&prefix);
        // the walk goes on from its cursor, 6 ms a probe (revision 2026-12-23): probe until Steam
        // and the game are tied, as the app does every 2 s
        let mut kinds: Vec<(u32, Kind)> = Vec::new();
        for probe in 1..=200 {
            let at = std::time::Instant::now();
            let ours = tied_on(&sys, &tie, &procs, &server, Some(&dir));
            let took = at.elapsed();
            kinds = ours
                .iter()
                .map(|p| (p.pid, classify(p, &drives, Some(&dir))))
                .collect();
            let both = kinds.iter().any(|(_, k)| *k == Kind::Steam)
                && kinds.iter().any(|(_, k)| *k == Kind::Game);
            if probe == 1 || both {
                println!("probe {probe}: {took:?}; regions {:?}", tie.region_stats());
            }
            if both {
                break;
            }
        }
        println!("tied: {kinds:?}");
        assert!(kinds.iter().any(|(_, k)| *k == Kind::Steam), "steam.exe");
        assert!(kinds.iter().any(|(_, k)| *k == Kind::Game), "the game");
        // the walks settle: a later probe walks no region
        let mut quiet = None;
        for probe in 1..=200 {
            let before = tie.region_stats().walks;
            let at = std::time::Instant::now();
            tied_on(&sys, &tie, &procs, &server, Some(&dir));
            if tie.region_stats().walks == before {
                quiet = Some((probe, at.elapsed()));
                break;
            }
        }
        println!("first probe without a walk: {quiet:?}");
        assert!(quiet.is_some(), "the walks settle");
    }

    /// G-1 prefix, read-only, with Steam running: the storage-service webhelper, which holds its server
    /// files only as mappings, is tied by the region pass and not by its descriptors.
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
            let step = sys.region_walk(
                p.pid,
                0,
                REGION_LIFETIME_CALLS,
                Duration::from_secs(1),
                &|path| server.held_by(&[path.to_path_buf()]),
            );
            println!("{}: region walk {:?} in {:?}", p.pid, step, at.elapsed());
            assert_eq!(step.end, WalkEnd::Hit);
        }
    }

    /// The G-1 test prefix.
    fn g1_prefix() -> PathBuf {
        let home = std::env::var("HOME").unwrap();
        PathBuf::from(home)
            .join("Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir")
    }

    /// The prefix of the real-machine Play tests: `VURETRO_TEST_STEAM_PREFIX` when set and not
    /// empty (for example the app's own `<data>/native/steam/prefix` while a person plays through
    /// the app), otherwise the G-1 prefix.
    fn test_prefix() -> PathBuf {
        match std::env::var_os("VURETRO_TEST_STEAM_PREFIX") {
            Some(p) if !p.is_empty() => PathBuf::from(p),
            _ => g1_prefix(),
        }
    }

    fn g1() -> (RealSys, PathBuf, ServerDir) {
        real_at(g1_prefix())
    }

    /// The real machine on `prefix`, read-only.
    fn real_at(prefix: PathBuf) -> (RealSys, PathBuf, ServerDir) {
        // a data folder that is never written: these tests note nothing
        let sys = RealSys::new(Paths::new(
            std::env::temp_dir().join("vuretro-g1-read-only"),
        ));
        let server = sys
            .server_dir(&prefix)
            .unwrap_or_else(|| panic!("no Wine server directory for the prefix under test"));
        (sys, prefix, server)
    }

    fn tied_on<'a>(
        sys: &RealSys,
        tie: &Tie,
        procs: &'a [ProcInfo],
        server: &ServerDir,
        game: Option<&Path>,
    ) -> Vec<&'a ProcInfo> {
        let drives = Drives::c_only(&test_prefix());
        let regions =
            |pid: u32, from: u64, max: u32, budget: Duration, hit: &dyn Fn(&Path) -> bool| {
                sys.region_walk(pid, from, max, budget, hit)
            };
        let walks = Walks {
            regions: &regions,
            kind: &|p: &ProcInfo| classify(p, &drives, game),
            others: true,
            budget: WALK_BUDGET,
        };
        tie.ours_with_regions(
            procs,
            Some(server),
            &|pid| sys.descriptor_paths(pid),
            &walks,
            true,
            sys.now_secs(),
        )
    }
}

mod leftover {
    // DEF-034: what a dead session left in Steam's Windows, with the fake machine and a fake clock.
    // No Wine, no Steam; nothing real is looked for or signalled.

    use super::*;
    use vuretro_core::steam_library::SteamGame;
    use vuretro_core::steam_play::Clock;

    const ORPHAN: u32 = 5821;
    const SERVER: u32 = 502;
    const WINEDEVICE: &str = r"C:\windows\system32\winedevice.exe";
    const GAME: &str = r"C:\Program Files (x86)\Steam\steamapps\common\a game\game.exe";
    const HELPER: &str = r"C:\Program Files (x86)\Steam\bin\cef\cef.win64\steamwebhelper.exe";

    /// A clock that only moves when somebody sleeps, and what happens on the machine at a time.
    struct Script {
        now: Mutex<Duration>,
        w: Arc<Mutex<World>>,
        /// The Wine server ends by itself at this time.
        server_ends: Option<Duration>,
        /// Stop waiting is pressed at this time.
        stop_at: Option<Duration>,
        stop: Arc<AtomicBool>,
        /// The next sleep tells it was reached, then waits until it is let go on.
        hold: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
    }

    impl Clock for Script {
        fn now(&self) -> Duration {
            *self.now.lock().unwrap()
        }
        fn sleep(&self, d: Duration) {
            let hold = self.hold.lock().unwrap().take();
            if let Some((reached, go_on)) = hold {
                reached.send(()).unwrap();
                go_on.recv().unwrap();
            }
            let mut now = self.now.lock().unwrap();
            *now += d;
            if self.server_ends.is_some_and(|t| *now >= t) {
                self.w.lock().unwrap().procs.retain(|p| p.pid != SERVER);
            }
            if self.stop_at.is_some_and(|t| *now >= t) {
                self.stop.store(true, Ordering::SeqCst);
            }
        }
    }

    struct Case {
        bed: Bed,
        copy: PathBuf,
        a: SteamAdapter,
        clock: Arc<Script>,
    }

    fn case_at(name: &str, server_ends: Option<f64>, stop_at: Option<f64>) -> Case {
        let (bed, copy) = copy_bed(&format!("left-{name}"));
        bed.w().engine_on_mac = true;
        let clock = Arc::new(Script {
            now: Mutex::new(Duration::ZERO),
            w: bed.fake.w.clone(),
            server_ends: server_ends.map(Duration::from_secs_f64),
            stop_at: stop_at.map(Duration::from_secs_f64),
            stop: Arc::new(AtomicBool::new(false)),
            hold: Mutex::new(None),
        });
        let a = bed.adapter().with_clock(clock.clone());
        set_up(&a);
        Case {
            bed,
            copy,
            a,
            clock,
        }
    }

    fn case(name: &str) -> Case {
        case_at(name, None, None)
    }

    fn win(pid: u32, program: &str, start_time: u64) -> ProcInfo {
        ProcInfo {
            pid,
            cmd: vec![program.into()],
            start_time,
            wine: false,
        }
    }

    fn now_secs() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    impl Case {
        fn put(&self, p: ProcInfo) {
            self.bed.w().procs.push(p);
        }
        /// A service no server reaches, which ignores SIGTERM, as PID 5821 was.
        fn orphan(&self) {
            self.put(win(ORPHAN, WINEDEVICE, 0));
            self.bed.w().unreached.push(ORPHAN);
        }
        fn server(&self) {
            self.put(win(SERVER, "/x/wswine.bundle/bin/wineserver", 0));
        }
        fn listed(&self, pid: u32) -> bool {
            self.bed.w().procs.iter().any(|p| p.pid == pid)
        }
        fn signals(&self) -> Vec<String> {
            self.bed.w().signals.clone()
        }
        fn prunes(&self) -> Vec<bool> {
            self.bed.w().prunes.clone()
        }
        fn log(&self) -> String {
            std::fs::read_to_string(self.a.steam_log()).unwrap_or_default()
        }
        /// Whether Steam itself was last started from the copy's `bin`.
        fn on_copy(&self) -> bool {
            let w = self.bed.w();
            let at = w.seq.iter().any(|l| l.starts_with("start steam"));
            assert!(at, "Steam was started: {:?}", w.seq);
            let b = w.all.iter().rev().find(|b| {
                let l = label(b);
                l.starts_with("steam") && l != "steam -shutdown"
            });
            b.unwrap().program.parent() == self.copy.parent()
        }
        fn waited(&self) -> f64 {
            self.clock.now().as_secs_f64()
        }
        /// Play a game of the setup; nobody signs in, so it fails after Steam was started.
        fn play(&self) -> (vuretro_core::steam::SteamIssue, Vec<String>) {
            let (r, lines) = self.launch();
            (r.expect_err("nobody signs in"), lines)
        }
        fn launch(&self) -> (Result<(), vuretro_core::steam::SteamIssue>, Vec<String>) {
            let dir = command::steam_dir(&self.a.prefix()).join("steamapps/common/a game");
            std::fs::create_dir_all(&dir).unwrap();
            let game = SteamGame {
                app_id: 570,
                name: "A game".into(),
                install_dir: dir,
                size: 1,
                installed: true,
            };
            let lines = Mutex::new(Vec::new());
            let r = self
                .a
                .launch(&game, &self.clock.stop, &|l| {
                    lines.lock().unwrap().push(l.to_string())
                })
                .map(|_| ());
            (r, lines.into_inner().unwrap())
        }
        fn done(self) {
            drop(self.a);
            self.bed.done();
        }
    }

    // T1, T2 (AC-17)
    fn ended_and_on_the_copy(name: &str, start: impl Fn(&Case)) {
        let c = case(name);
        c.orphan();
        start(&c);
        assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
        assert!(!c.listed(ORPHAN));
        assert!(c.bed.w().copy_ready, "the copy was made");
        assert!(c.on_copy());
        assert_eq!(c.prunes().first(), Some(&true), "nothing is left");
        let log = c.log();
        let n = log.matches("ended 1 leftover processes of Steam's Windows");
        assert_eq!(n.count(), 1, "{log}");
        assert!(
            !log.contains("winedevice") && !log.contains("5821"),
            "{log}"
        );
        c.done();
    }

    #[test]
    fn open_steam_ends_a_leftover_and_starts_on_the_copy() {
        ended_and_on_the_copy("open", |c| c.a.open().unwrap());
    }

    #[test]
    fn uninstall_in_steam_ends_a_leftover_and_starts_on_the_copy() {
        ended_and_on_the_copy("uninstall", |c| c.a.uninstall(570).unwrap());
    }

    #[test]
    fn play_ends_a_leftover_and_starts_on_the_copy() {
        ended_and_on_the_copy("play", |c| {
            c.play();
        });
    }

    // the leftover of 2026-12-28 (PID 10080) had its server's files mapped
    #[test]
    fn a_leftover_tied_only_by_its_mapped_files_is_ended_too() {
        let c = case("mapped");
        c.orphan();
        c.bed.w().mapped.push(ORPHAN);
        c.a.open().unwrap();
        assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
        assert!(c.on_copy());
        assert_eq!(c.prunes(), [true]);
        c.done();
    }

    // the start of the setup clears leftovers too (design 4)
    #[test]
    fn the_setup_clears_a_leftover_at_its_start() {
        let c = case("setup");
        c.orphan();
        let (r, _) = setup(&c.a);
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
        assert!(c.log().contains("ended 1 leftover"), "{}", c.log());
        c.done();
    }

    // T3 (AC-18)
    #[test]
    fn a_leftover_that_cannot_be_ended_costs_at_most_a_second_and_keeps_the_older_copy() {
        let c = case("immortal");
        c.orphan();
        c.bed.w().immortal.push(ORPHAN);
        c.a.open().unwrap();
        assert!(c.on_copy());
        assert!(c.waited() <= 1.0, "{}", c.waited());
        assert_eq!(c.signals().len(), 1, "one attempt per start");
        assert_eq!(c.prunes(), [false], "the older copy stays");
        let log = c.log();
        assert!(
            log.contains("1 leftover processes could not be ended"),
            "{log}"
        );
        // the next cold start that finds nothing deletes the older copy
        c.bed.w().procs.clear();
        c.a.open().unwrap();
        assert_eq!(c.prunes(), [false, true]);
        c.done();
    }

    /// T4, T6 (AC-19): `put` is there without a server: it is not ended, and Steam gets the copy.
    /// `prune`: whether an older copy may go.
    fn spared(name: &str, p: ProcInfo, prune: bool, more: impl Fn(&mut World)) {
        let c = case(name);
        let pid = p.pid;
        c.put(p);
        more(&mut c.bed.w());
        c.a.open().unwrap();
        assert_eq!(c.signals(), Vec::<String>::new(), "{name}");
        assert!(c.listed(pid), "{name}");
        assert!(c.on_copy(), "{name}");
        assert_eq!(c.prunes(), [prune], "{name}");
        assert!(c.waited() <= 1.0, "{name}: {}", c.waited());
        c.done();
    }

    #[test]
    fn a_process_not_proven_ours_is_never_ended() {
        spared("other", win(9, WINEDEVICE, OTHER_PREFIX), true, |_| {});
        let unreadable = win(9, WINEDEVICE, 0);
        spared("unreadable", unreadable, true, |w| w.unreadable.push(9));
        // a check that was cut short proves nothing, so the older copy stays too
        spared("cut", win(9, WINEDEVICE, 0), false, |w| w.endless.push(9));
    }

    #[test]
    fn a_young_service_or_any_other_program_is_never_ended() {
        spared("young", win(9, WINEDEVICE, now_secs()), false, |_| {});
        for (name, program) in [
            ("game", GAME),
            ("helper", HELPER),
            ("reg", r"C:\windows\system32\reg.exe"),
            // a service's name outside the system folder is any program
            ("temp", r"C:\windows\temp\winedevice.exe"),
            ("up", r"C:\windows\system32\..\..\x\winedevice.exe"),
            ("drive-d", r"D:\windows\system32\winedevice.exe"),
        ] {
            spared(name, win(9, program, 0), false, |_| {});
        }
    }

    #[test]
    fn a_pid_that_was_reused_is_never_ended() {
        // the number belongs to another process by the time of the signal
        let c = case("reused");
        c.put(win(9, WINEDEVICE, 0));
        c.bed.w().pid_reused = true;
        c.a.open().unwrap();
        assert_eq!(c.signals(), Vec::<String>::new());
        assert!(c.listed(9) && c.on_copy());
        c.done();
    }

    // T8, the cold start half (AC-23)
    #[test]
    fn a_cold_start_leaves_every_other_process_alone() {
        let c = case("others");
        c.orphan();
        c.put(win(901, WINEDEVICE, OTHER_PREFIX));
        c.put(win(902, r"C:\Games\other\game.exe", OTHER_PREFIX));
        c.put(win(903, "/x/wswine.bundle/bin/wineserver", OTHER_PREFIX));
        c.put(win(904, "/Applications/Other.app/Contents/MacOS/Other", 0));
        c.a.open().unwrap();
        assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
        assert!((901..=904).all(|pid| c.listed(pid)));
        assert!(c.on_copy());
        c.done();
    }

    // T5 (AC-20): the server runs, services only, no copy
    #[test]
    fn a_server_that_stays_is_waited_for_six_seconds_then_the_stock_engine_is_used() {
        let c = case("server-stays");
        c.orphan();
        c.server();
        c.a.open().unwrap();
        assert_eq!(c.signals(), Vec::<String>::new());
        assert!(!c.on_copy());
        assert!((5.9..=6.0).contains(&c.waited()), "{}", c.waited());
        assert!(c.log().contains("(no-copy)"), "{}", c.log());
        c.done();
        // one that cannot be read counts as running
        let c = case("server-unknown");
        c.orphan();
        c.server();
        c.bed.w().unreadable.push(SERVER);
        c.a.open().unwrap();
        assert_eq!(c.signals(), Vec::<String>::new());
        assert!(!c.on_copy());
        assert!((5.9..=6.0).contains(&c.waited()), "{}", c.waited());
        c.done();
    }

    #[test]
    fn a_server_that_ends_in_time_gives_the_copy_all_within_seven_seconds() {
        let c = case_at("server-ends", Some(5.5), None);
        c.server();
        c.a.open().unwrap();
        assert!(c.on_copy());
        assert!((5.5..=6.0).contains(&c.waited()), "{}", c.waited());
        c.done();
        // and a leftover that then cannot be ended
        let c = case_at("server-late", Some(5.9), None);
        c.orphan();
        c.server();
        c.bed.w().immortal.push(ORPHAN);
        c.a.open().unwrap();
        assert!(c.on_copy());
        assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
        assert!((6.0..=7.0).contains(&c.waited()), "{}", c.waited());
        assert_eq!(c.prunes(), [false]);
        c.done();
    }

    // T5: no wait with a ready copy, or with a game or another program there
    #[test]
    fn there_is_no_wait_with_a_ready_copy_or_with_a_program_there() {
        let c = case("ready");
        c.orphan();
        c.server();
        c.bed.w().copy_ready = true;
        c.a.open().unwrap();
        assert!(c.on_copy());
        assert_eq!((c.waited(), c.signals().len()), (0.0, 0));
        assert_eq!(c.prunes(), Vec::<bool>::new(), "only looked at");
        c.done();
        for program in [GAME, HELPER] {
            let c = case("program");
            c.server();
            c.put(win(900, program, 0));
            c.a.open().unwrap();
            assert!(!c.on_copy(), "the stock engine for this run");
            assert_eq!((c.waited(), c.signals().len()), (0.0, 0));
            c.done();
        }
    }

    // T5: Stop waiting ends Play's wait, and nothing is started
    #[test]
    fn stop_waiting_ends_the_wait_for_the_server_without_starting_anything() {
        let c = case_at("stop", None, Some(2.0));
        c.server();
        let (e, _) = c.play();
        assert_eq!(e.kind, IssueKind::Cancelled);
        assert!((2.0..=2.5).contains(&c.waited()), "{}", c.waited());
        let s = seq(&c.bed);
        assert!(!s.iter().any(|l| l.starts_with("start ")), "{s:?}");
        assert_eq!(c.signals(), Vec::<String>::new());
        c.done();
    }

    // T9 (AC-21)
    #[test]
    fn with_steam_running_nothing_is_ended_and_no_copy_is_made() {
        let c = case("steam-runs");
        // the app only starts: nothing is ended
        c.orphan();
        let _ = c.a.status();
        assert_eq!(c.signals(), Vec::<String>::new());
        c.put(steam_proc(&c.a.prefix(), 500, "steam.exe"));
        c.a.open().unwrap();
        assert_eq!(c.signals(), Vec::<String>::new());
        assert_eq!(seq(&c.bed), ["look", "start steam"]);
        assert_eq!(c.waited(), 0.0);
        c.done();
    }

    // the prefix that is not made yet has no server; one that cannot be read may have one
    #[test]
    fn a_prefix_that_cannot_be_read_counts_as_live_and_a_missing_one_does_not() {
        let c = case("no-stat");
        c.bed.w().no_server_dir = true;
        c.a.open().unwrap();
        assert!(!c.on_copy());
        assert_eq!(c.prunes(), Vec::<bool>::new());
        c.done();
        let (bed, copy) = copy_bed("left-no-prefix");
        bed.w().no_server_dir = true;
        let a = bed.adapter();
        assert_eq!(a.engine_for(&bed.fake.engine).wine, copy);
        assert_eq!(bed.w().prunes, [true]);
        drop(a);
        bed.done();
    }

    // T6 on the real machine: only a harmless child of this test is ever signalled
    #[test]
    fn the_checked_signal_ends_only_the_process_with_that_start_time() {
        let sys = super::super::real::RealSys::new(Paths::new("/nonexistent"));
        // never this process, launchd, or a PID that is a group or everyone for kill(2)
        for pid in [0, 1, std::process::id(), u32::MAX] {
            for p in sys.processes_of(&[pid]) {
                assert!(!sys.signal_if(pid, p.start_time, false), "{pid}");
            }
            assert!(!sys.signal_if(pid, 0, false), "{pid}");
        }
        // our own child, not reaped until the end, so its PID cannot be used again meanwhile
        let mut child = std::process::Command::new("/bin/sleep")
            .arg("30")
            .spawn()
            .unwrap();
        let pid = child.id();
        let started = sys.processes_of(&[pid])[0].start_time;
        let wrong = sys.signal_if(pid, started + 1, true);
        std::thread::sleep(Duration::from_millis(100));
        let lives = child.try_wait().unwrap().is_none();
        let right = sys.signal_if(pid, started, true);
        if !right {
            let _ = child.kill();
        }
        let status = child.wait().unwrap();
        assert!(!wrong && lives, "another start time: nothing is sent");
        assert!(right);
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(status.signal(), Some(9));
        assert!(!sys.alive(pid, started));
    }

    // AC-A11: the added time is in the log, in milliseconds, the copy not counted
    #[test]
    fn the_log_gives_the_time_a_cold_start_was_held_up() {
        let c = case_at("time", Some(5.5), None);
        c.server();
        c.a.open().unwrap();
        let log = c.log();
        let ms: Vec<u64> = log
            .lines()
            .filter_map(|l| {
                let (_, rest) = l.split_once("before the start of Steam: ")?;
                let n = rest.strip_suffix(" ms added, the copy not counted")?;
                n.parse().ok()
            })
            .collect();
        assert_eq!(ms.len(), 1, "{log}");
        assert!((5500..=6000).contains(&ms[0]), "{ms:?}");
        // a hand-off to a running Steam is no cold start
        c.a.open().unwrap();
        assert_eq!(c.log().matches("ms added").count(), 1);
        c.done();
    }

    // ---- one start at a time (REQ-STEAMPATCH-39; T12, T13) ----

    /// A cold start held in its first registry write, until `go_on`.
    struct Held {
        reached: mpsc::Receiver<()>,
        go_on: mpsc::Sender<()>,
    }

    impl Held {
        fn new(c: &Case) -> Held {
            let (held, hook) = Held::hook();
            c.bed.w().hold = Some(hook);
            held
        }
        fn hook() -> (Held, (mpsc::Sender<()>, mpsc::Receiver<()>)) {
            let (tell, reached) = mpsc::channel();
            let (go_on, wait) = mpsc::channel();
            (Held { reached, go_on }, (tell, wait))
        }
        fn reached(&self) {
            self.reached.recv_timeout(Duration::from_secs(10)).unwrap();
        }
        fn go_on(&self) {
            self.go_on.send(()).unwrap();
        }
    }

    /// Run `body` on a thread of its own, at most 30 s: a wait that never ends fails the test
    /// instead of hanging the run.
    fn in_time(body: impl FnOnce() + Send + 'static) {
        let (over, wait) = mpsc::channel::<()>();
        let run = std::thread::spawn(move || {
            let _over = over;
            body();
        });
        // the sender goes with the thread, whether it ended or panicked
        let ended = wait.recv_timeout(Duration::from_secs(30));
        assert_eq!(ended, Err(mpsc::RecvTimeoutError::Disconnected), "it hangs");
        if let Err(panic) = run.join() {
            std::panic::resume_unwind(panic);
        }
    }

    /// Time enough for a second request to come to its wait (or, without one, to run through).
    fn let_the_second_come() {
        std::thread::sleep(Duration::from_millis(150));
    }

    impl Case {
        fn starts(&self) -> Vec<String> {
            let s = seq(&self.bed);
            s.into_iter().filter(|l| l.starts_with("start ")).collect()
        }
        /// `first` is held in its cold start while `second` comes; what both answer.
        fn both<A: Send, B: Send>(
            &self,
            first: impl FnOnce() -> A + Send,
            second: impl FnOnce() -> B + Send,
        ) -> (A, B) {
            let held = Held::new(self);
            std::thread::scope(|s| {
                let held = held;
                let a = s.spawn(first);
                held.reached();
                let b = s.spawn(second);
                let_the_second_come();
                held.go_on();
                (a.join().unwrap(), b.join().unwrap())
            })
        }
        /// Steam was started from cold once: one engine line, one set of values.
        fn one_cold_start(&self) {
            let log = self.log();
            assert_eq!(log.matches("Steam's engine:").count(), 1, "{log}");
            let s = seq(&self.bed);
            let writes = s.iter().filter(|l| l.starts_with("appdefault"));
            assert_eq!(writes.count(), 3, "{s:?}");
            assert_eq!(self.prunes().len(), 1, "{s:?}");
        }
    }

    // T12 (AC-26)
    #[test]
    fn a_second_open_steam_during_the_first_joins_it() {
        in_time(|| {
            let c = case("twice");
            std::fs::create_dir_all(c.a.steam_log().parent().unwrap()).unwrap();
            std::fs::write(c.a.steam_log(), "the run before\n").unwrap();
            let (first, second) = c.both(|| c.a.open(), || c.a.open());
            assert!(first.is_ok() && second.is_ok(), "{first:?} {second:?}");
            c.one_cold_start();
            assert_eq!(c.starts(), ["start steam"]);
            // the log was started anew once
            let before = std::fs::read_to_string(c.a.steam_log().with_extension("log.1")).unwrap();
            assert!(before.contains("the run before"), "{before}");
            // a press after that is handed over, as ever
            c.a.open().unwrap();
            assert_eq!(c.starts(), ["start steam", "start steam"]);
            c.done();
        });
    }

    // T13 (AC-27)
    #[test]
    fn open_steam_during_plays_start_is_handed_over_once() {
        in_time(|| {
            let c = case("play-open");
            let (_, open) = c.both(|| c.play(), || c.a.open());
            open.unwrap();
            c.one_cold_start();
            assert_eq!(c.starts(), ["start steam -silent", "start steam"]);
            c.done();
        });
    }

    #[test]
    fn open_steam_during_an_uninstalls_start_is_handed_over_once() {
        in_time(|| {
            let c = case("uninstall-open");
            let (first, open) = c.both(|| c.a.uninstall(570), || c.a.open());
            first.unwrap();
            open.unwrap();
            c.one_cold_start();
            assert_eq!(
                c.starts(),
                ["start steam -- steam://uninstall/570", "start steam"]
            );
            c.done();
        });
    }

    #[test]
    fn play_waits_for_an_open_steam_and_then_runs_the_game() {
        in_time(|| {
            let c = case("open-play");
            c.bed.w().signed_in = true;
            let (open, (play, _)) = c.both(|| c.a.open(), || c.launch());
            open.unwrap();
            play.expect("the game runs");
            c.one_cold_start();
            assert_eq!(c.starts(), ["start steam"]);
            let s = seq(&c.bed);
            let handed = s.iter().filter(|l| *l == "steam -applaunch 570");
            assert_eq!(handed.count(), 1, "{s:?}");
            c.done();
        });
    }

    #[test]
    fn an_uninstall_waits_for_an_open_steam_and_is_then_handed_over() {
        in_time(|| {
            let c = case("open-uninstall");
            let (open, uninstall) = c.both(|| c.a.open(), || c.a.uninstall(570));
            open.unwrap();
            uninstall.unwrap();
            c.one_cold_start();
            assert_eq!(
                c.starts(),
                ["start steam", "start steam -- steam://uninstall/570"]
            );
            c.done();
        });
    }

    #[test]
    fn when_the_first_start_fails_the_one_that_waited_tries_itself() {
        in_time(|| {
            let c = case("first-fails");
            c.bed.w().spawn_fails_once = true;
            let (first, second) = c.both(|| c.a.open(), || c.a.open());
            assert_eq!(first.unwrap_err().kind, IssueKind::SteamDidNotStart);
            second.unwrap();
            assert_eq!(c.starts(), ["start steam", "start steam"]);
            assert_eq!(c.prunes().len(), 2, "a cold start of its own");
            // and it is over: the next press is only handed over
            c.a.open().unwrap();
            assert_eq!(c.prunes().len(), 2);
            c.done();
        });
    }

    #[test]
    fn stop_waiting_ends_a_play_that_waits_for_another_start() {
        in_time(|| {
            let c = case("stop-wait");
            let held = Held::new(&c);
            std::thread::scope(|s| {
                let held = held;
                let open = s.spawn(|| c.a.open());
                held.reached();
                let play = s.spawn(|| c.play().0);
                let_the_second_come();
                c.clock.stop.store(true, Ordering::SeqCst);
                // the first start is still held: Play did not wait for its end
                let until = std::time::Instant::now() + Duration::from_secs(5);
                while !play.is_finished() && std::time::Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(10));
                }
                let ended = play.is_finished();
                held.go_on();
                assert!(ended);
                assert_eq!(play.join().unwrap().kind, IssueKind::Cancelled);
                open.join().unwrap().unwrap();
            });
            c.one_cold_start();
            assert_eq!(c.starts(), ["start steam"]);
            c.done();
        });
    }

    // while Play waits for the sign-in, its own start is over: Open Steam is not held up
    #[test]
    fn a_play_that_waits_for_steam_does_not_hold_up_open_steam() {
        in_time(|| {
            let c = case("play-waits");
            let (tell, asked) = mpsc::channel();
            let (go_on, wait) = mpsc::channel();
            c.bed.w().hold_query = Some((tell, wait));
            std::thread::scope(|s| {
                let play = s.spawn(|| c.play().0);
                asked.recv_timeout(Duration::from_secs(10)).unwrap();
                let open = s.spawn(|| c.a.open());
                let until = std::time::Instant::now() + Duration::from_secs(5);
                while !open.is_finished() && std::time::Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(10));
                }
                let ended = open.is_finished();
                go_on.send(()).unwrap();
                assert!(ended);
                open.join().unwrap().unwrap();
                assert_eq!(play.join().unwrap().kind, IssueKind::NotReady);
            });
            assert_eq!(c.starts(), ["start steam -silent", "start steam"]);
            c.done();
        });
    }

    // a Steam started by Uninstall in Steam is followed like any other cold start: while it is not
    // tied to the prefix yet, the next press sees it by the app's child
    #[test]
    fn a_steam_started_by_uninstall_is_seen_before_it_is_tied() {
        let c = case("uninstall-followed");
        {
            // only `steam.exe` (PID 500), and its files cannot be read yet
            let mut w = c.bed.w();
            w.helper = false;
            w.unreadable.push(500);
        }
        c.a.uninstall(570).unwrap();
        c.a.open().unwrap();
        c.one_cold_start();
        c.done();
    }

    // the process of a hand-off ends at once: it must not take the place of the followed Steam
    #[test]
    fn a_hand_off_does_not_hide_a_steam_that_is_not_tied_yet() {
        let c = case("hand-off-followed");
        {
            let mut w = c.bed.w();
            w.helper = false;
            w.unreadable.push(500);
        }
        for _ in 0..3 {
            c.a.open().unwrap();
        }
        c.one_cold_start();
        assert_eq!(c.starts().len(), 3);
        c.done();
    }

    // T15: Steam ends at once, and a leftover that cannot be ended is still there
    #[test]
    fn a_leftover_does_not_keep_play_waiting_for_a_steam_that_did_not_start() {
        let c = case("play-fails");
        c.orphan();
        {
            let mut w = c.bed.w();
            w.immortal.push(ORPHAN);
            w.steam_starts = false;
        }
        let (e, _) = c.play();
        assert_eq!(e.kind, IssueKind::SteamDidNotStart);
        assert!(c.waited() <= 15.0, "{}", c.waited());
        c.done();
        // another program of the prefix may be Steam's own update: it is waited for, as before
        let c = case("play-updates");
        c.put(win(900, r"C:\Program Files (x86)\Steam\update.exe", 0));
        c.bed.w().steam_starts = false;
        let (e, _) = c.play();
        assert_eq!(e.kind, IssueKind::NotReady);
        c.done();
    }

    // ---- quit and Remove Steam (REQ-STEAMPATCH-36, AC-22, -23, -28; T7, T8, T14) ----

    // T7
    #[test]
    fn a_quit_ends_what_the_servers_stop_left_after_steam_was_asked_to_close() {
        let c = case("quit");
        c.a.open().unwrap();
        c.orphan();
        // a dead program, and Steam itself, not closing and not tied yet: the app's own child
        c.put(win(900, GAME, 0));
        {
            let mut w = c.bed.w();
            w.steam_obeys_shutdown = false;
            w.unreached.extend([900, 500]);
            w.unreadable.push(500);
            w.calls.clear();
        }
        c.a.shutdown();
        assert_eq!(
            c.bed.w().calls,
            ["steam -shutdown", "server -k", "server -w"]
        );
        let mut signals = c.signals();
        signals.sort();
        assert_eq!(signals, ["SIGKILL 500", "SIGKILL 5821", "SIGKILL 900"]);
        assert!(c.bed.w().procs.is_empty(), "{:?}", c.bed.w().procs);
        assert!(!c.a.has_processes());
        assert!(
            c.log().contains("ended 3 leftover processes"),
            "{}",
            c.log()
        );
        c.done();
    }

    #[test]
    fn a_quit_with_only_a_leftover_ends_it_and_touches_no_copy() {
        // young: the age counts at a cold start only
        for start in [0, now_secs()] {
            let c = case("quit-only");
            c.put(win(ORPHAN, WINEDEVICE, start));
            c.bed.w().unreached.push(ORPHAN);
            assert!(c.a.has_processes());
            c.a.shutdown();
            assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
            assert_eq!(c.bed.w().calls, ["server -k", "server -w"]);
            assert_eq!(c.prunes(), Vec::<bool>::new(), "no copy made or deleted");
            c.done();
        }
        // Remove Steam does the same
        let c = case("remove-leftover");
        c.orphan();
        c.a.remove().unwrap();
        assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
        assert!(!c.listed(ORPHAN));
        assert_eq!(c.prunes(), Vec::<bool>::new());
        c.done();
    }

    #[test]
    fn a_quit_waits_two_seconds_at_most_and_never_ends_the_wine_server() {
        let c = case("quit-immortal");
        c.orphan();
        c.server();
        {
            let mut w = c.bed.w();
            w.immortal.push(ORPHAN);
            w.unreached.push(SERVER);
        }
        c.a.shutdown();
        assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
        assert!(c.waited() <= 2.0, "{}", c.waited());
        assert!(c.listed(SERVER));
        let log = c.log();
        assert!(
            log.contains("1 leftover processes could not be ended"),
            "{log}"
        );
        assert!(
            log.contains("the Wine server of Steam's Windows still runs"),
            "{log}"
        );
        c.done();
    }

    // T8, the quit half
    #[test]
    fn a_quit_leaves_every_other_process_alone() {
        let c = case("quit-others");
        c.orphan();
        c.put(win(901, WINEDEVICE, OTHER_PREFIX));
        c.put(win(902, r"C:\Games\other\game.exe", OTHER_PREFIX));
        c.put(win(903, "/x/wswine.bundle/bin/wineserver", OTHER_PREFIX));
        c.put(win(904, "/Applications/Other.app/Contents/MacOS/Other", 0));
        c.put(win(905, WINEDEVICE, 0));
        {
            // not what the server's stop does here: only what the app itself ends counts
            let mut w = c.bed.w();
            w.unreached.extend([904, 905]);
            w.unreadable.push(905);
        }
        c.a.shutdown();
        assert_eq!(c.signals(), [format!("SIGKILL {ORPHAN}")]);
        assert!((901..=905).all(|pid| c.listed(pid)));
        c.done();
    }

    /// The step of a cold start in which a quit comes.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Step {
        ServerWait,
        Copy,
        Write,
    }

    impl Case {
        fn hold_in(&self, step: Step) -> Held {
            let (held, hook) = Held::hook();
            match step {
                Step::ServerWait => {
                    self.server();
                    *self.clock.hold.lock().unwrap() = Some(hook);
                }
                Step::Copy => self.bed.w().hold_ensure = Some(hook),
                Step::Write => self.bed.w().hold = Some(hook),
            }
            held
        }
        /// The Wine commands that start something, in order.
        fn wine(&self) -> Vec<String> {
            let s = seq(&self.bed);
            s.into_iter()
                .filter(|l| l.starts_with("start ") || l.starts_with("appdefault"))
                .collect()
        }
    }

    // T14
    #[test]
    fn a_quit_or_a_remove_during_a_cold_start_starts_nothing_afterwards() {
        in_time(|| {
            type Start = fn(&Case) -> IssueKind;
            let starts: [Start; 3] = [
                |c| c.a.open().unwrap_err().kind,
                |c| c.a.uninstall(570).unwrap_err().kind,
                |c| c.play().0.kind,
            ];
            for step in [Step::ServerWait, Step::Copy, Step::Write] {
                for start in starts {
                    for remove in [false, true] {
                        let c = case("quit-start");
                        let held = c.hold_in(step);
                        std::thread::scope(|s| {
                            let held = held;
                            let first = s.spawn(|| start(&c));
                            held.reached();
                            // one more that waits for the turn
                            let second = s.spawn(|| c.a.open());
                            let_the_second_come();
                            assert!(c.a.has_processes(), "{step:?}: the quit must close it");
                            let quit = s.spawn(|| {
                                if remove {
                                    c.a.remove().unwrap();
                                } else {
                                    c.a.shutdown();
                                }
                            });
                            let_the_second_come();
                            assert!(!quit.is_finished(), "{step:?}: the start is waited for");
                            held.go_on();
                            quit.join().unwrap();
                            assert_eq!(first.join().unwrap(), IssueKind::Cancelled, "{step:?}");
                            let second = second.join().unwrap().unwrap_err();
                            assert!(
                                second.kind == IssueKind::Cancelled
                                    || remove && second.kind == IssueKind::NotSetUp,
                                "{second:?}"
                            );
                        });
                        let held_write = usize::from(step == Step::Write);
                        assert_eq!(c.wine().len(), held_write, "{step:?}: {:?}", c.wine());
                        assert!(!c.a.has_processes());
                        c.done();
                    }
                }
            }
        });
    }

    // T14: a start that does not give up in time holds the quit up no longer, and still ends
    #[test]
    fn a_quit_goes_on_when_a_start_does_not_give_up_in_time() {
        in_time(|| {
            let mut c = case("quit-late");
            c.a.timing.shutdown_start = Duration::from_millis(200);
            let held = c.hold_in(Step::Write);
            std::thread::scope(|s| {
                let held = held;
                let first = s.spawn(|| c.a.open());
                held.reached();
                c.server();
                let t = std::time::Instant::now();
                c.a.shutdown();
                let took = t.elapsed();
                assert!(took >= Duration::from_millis(200), "{took:?}");
                assert!(took < Duration::from_secs(3), "{took:?}");
                assert!(seq(&c.bed).contains(&"server -k".to_string()));
                held.go_on();
                let e = first.join().unwrap().unwrap_err();
                assert_eq!(e.kind, IssueKind::Cancelled);
            });
            assert_eq!(c.wine(), ["appdefault ShowInDock"]);
            // the app goes on after a Remove: a new press is served
            c.a.open().unwrap();
            assert_eq!(c.starts(), ["start steam"]);
            c.done();
        });
    }

    // T14: what the start took is taken off Steam's own time to close
    #[test]
    fn a_quit_takes_the_wait_for_a_start_off_steams_own_time() {
        in_time(|| {
            let mut c = case("quit-sum");
            c.a.timing.shutdown_start = Duration::from_millis(300);
            c.a.timing.shutdown_steam = Duration::from_millis(500);
            let held = c.hold_in(Step::Write);
            std::thread::scope(|s| {
                let held = held;
                let first = s.spawn(|| c.a.open());
                held.reached();
                // Steam of an earlier start is there and does not close
                c.put(steam_proc(&c.a.prefix(), 500, "steam.exe"));
                c.bed.w().steam_obeys_shutdown = false;
                let t = std::time::Instant::now();
                c.a.shutdown();
                let took = t.elapsed();
                assert!(took >= Duration::from_millis(480), "{took:?}");
                assert!(took < Duration::from_millis(750), "{took:?}");
                held.go_on();
                assert!(first.join().unwrap().is_err());
            });
            c.done();
        });
    }

    // AC-20: Play's line is sent before its waits, once
    #[test]
    fn play_says_that_steam_starts_before_it_waits_for_anything() {
        use vuretro_core::steam_play::LINE_STEAM_STARTING;
        // the server is waited for, then Stop: the line was sent before the wait
        let c = case_at("line", None, Some(2.0));
        c.server();
        let (e, lines) = c.play();
        assert_eq!(e.kind, IssueKind::Cancelled);
        assert_eq!(lines, [LINE_STEAM_STARTING]);
        c.done();
        // nothing to wait for: still once
        let c = case("line-once");
        let (_, lines) = c.play();
        assert_eq!(lines, [LINE_STEAM_STARTING]);
        c.done();
        // Steam runs: no such line
        let c = case("line-runs");
        c.put(steam_proc(&c.a.prefix(), 500, "steam.exe"));
        let (_, lines) = c.play();
        assert_eq!(lines, Vec::<String>::new());
        c.done();
    }

    // ---- T10 (AC-24): real processes, all started by this test ----

    const HOLD_FILE: &str = "VURETRO_TEST_HOLD_FILE";

    /// Not a test of its own: the stand-in for a leftover. Run with `HOLD_FILE` it ignores SIGTERM
    /// and holds that file open, at most 60 s.
    #[test]
    fn stand_in_for_a_leftover() {
        let Some(file) = std::env::var_os(HOLD_FILE).map(PathBuf::from) else {
            return;
        };
        // SAFETY: SIG_IGN is a valid disposition; no handler runs.
        unsafe { libc::signal(libc::SIGTERM, libc::SIG_IGN) };
        let held = std::fs::File::create(&file).unwrap();
        std::fs::write(file.with_extension("ready"), b"").unwrap();
        std::thread::sleep(Duration::from_secs(60));
        drop(held);
    }

    /// The real machine, but only `pids` exist: no other process is looked at or signalled.
    struct Only {
        real: super::super::real::RealSys,
        pids: Vec<u32>,
        wine: PathBuf,
    }

    impl ProcSys for Only {
        fn processes(&self) -> Vec<ProcInfo> {
            self.real.processes_of(&self.pids)
        }
        fn processes_of(&self, pids: &[u32]) -> Vec<ProcInfo> {
            assert!(pids.iter().all(|p| self.pids.contains(p)));
            self.real.processes_of(pids)
        }
        fn server_dir(&self, prefix: &Path) -> Option<ServerDir> {
            self.real.server_dir(prefix)
        }
        fn descriptor_paths(&self, pid: u32) -> Option<Vec<PathBuf>> {
            assert!(self.pids.contains(&pid));
            self.real.descriptor_paths(pid)
        }
        fn region_walk(
            &self,
            pid: u32,
            from: u64,
            max_calls: u32,
            budget: Duration,
            hit: &dyn Fn(&Path) -> bool,
        ) -> WalkStep {
            assert!(self.pids.contains(&pid));
            self.real.region_walk(pid, from, max_calls, budget, hit)
        }
        fn alive(&self, pid: u32, start_time: u64) -> bool {
            assert!(self.pids.contains(&pid));
            self.real.alive(pid, start_time)
        }
        fn signal_if(&self, pid: u32, start_time: u64, kill: bool) -> bool {
            assert!(self.pids.contains(&pid));
            self.real.signal_if(pid, start_time, kill)
        }
    }

    impl SteamSys for Only {
        fn free_space(&self, _: &Path) -> Option<u64> {
            None
        }
        fn engine_wine(&self) -> Option<PathBuf> {
            Some(self.wine.clone())
        }
        fn fetch_engine(&self, _: &dyn Fn(&str), _: &AtomicBool) -> Result<PathBuf, String> {
            Err("not here".into())
        }
        fn machine(&self) -> (bool, bool) {
            (true, false)
        }
        fn make_prefix(
            &self,
            _: &Path,
            _: &Path,
            _: &[(String, String)],
            _: &dyn Fn(&str),
        ) -> Result<(), String> {
            Err("not here".into())
        }
        fn fetch(&self, _: &str, _: u64, _: &AtomicBool) -> Result<Vec<u8>, String> {
            Err("not here".into())
        }
        // nothing is run: the server's stop reaches nobody
        fn run(
            &self,
            _: &Built,
            _: Duration,
            _: &Path,
            _: Option<(&AtomicBool, &Built)>,
        ) -> Result<(), String> {
            Ok(())
        }
        fn spawn(&self, _: &Built, _: &Path) -> Result<Box<dyn Spawned>, String> {
            Err("not here".into())
        }
    }

    /// The stand-ins, ended and reaped whatever the test does.
    struct Children(Vec<std::process::Child>);
    impl Drop for Children {
        fn drop(&mut self) {
            for c in &mut self.0 {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
    }

    #[test]
    fn of_two_real_processes_only_the_one_of_our_prefix_is_ended() {
        let _lock = crate::adapters::wine_procs::tests::stand_ins(false);
        use std::os::unix::process::{CommandExt, ExitStatusExt};
        let root = temp("left-real");
        let paths = Paths::new(root.join("data"));
        let ours = command::prefix_of(&paths);
        let other = root.join("other-prefix");
        let mut children = Children(Vec::new());
        for prefix in [&ours, &other] {
            std::fs::create_dir_all(prefix).unwrap();
            let dir = wine_procs::tie_macos::server_dir(prefix).unwrap();
            let held = root.join("tmp").join(dir.uid_dir()).join(dir.server());
            std::fs::create_dir_all(&held).unwrap();
            let file = held.join("tmpmap-1");
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .arg0(WINEDEVICE)
                .args([
                    "--exact",
                    "adapters::steam::tests::leftover::stand_in_for_a_leftover",
                ])
                .env(HOLD_FILE, &file)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap();
            children.0.push(child);
            let until = std::time::Instant::now() + Duration::from_secs(20);
            while !file.with_extension("ready").exists() {
                assert!(std::time::Instant::now() < until, "the stand-in runs");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        let pids: Vec<u32> = children.0.iter().map(|c| c.id()).collect();
        let sys = Only {
            real: super::super::real::RealSys::new(paths.clone()),
            pids: pids.clone(),
            wine: root.join("engine/bin/wine"),
        };
        // they do ignore a normal request
        let first = sys.processes_of(&pids[..1]).remove(0);
        assert_eq!(first.cmd[0], WINEDEVICE);
        assert!(sys.signal_if(first.pid, first.start_time, false));
        std::thread::sleep(Duration::from_millis(200));
        assert!(children.0[0].try_wait().unwrap().is_none());
        let a = SteamAdapter::with_sys(paths, Box::new(sys));
        assert!(a.has_processes());
        a.shutdown();
        std::thread::sleep(Duration::from_millis(100));
        let status = children.0[0].try_wait().unwrap().expect("ended");
        assert_eq!(status.signal(), Some(9));
        assert!(children.0[1].try_wait().unwrap().is_none(), "left alone");
        assert!(!a.has_processes());
        drop(a);
        drop(children);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // ---- r2: the setup's first start, a press during a close, and what the r1 test found open ----

    impl Case {
        /// The setup is done but for the first start of Steam.
        fn before_first_start(&self) {
            std::fs::write(self.a.prefix().join("system.reg"), "WINE REGISTRY\n").unwrap();
            std::fs::write(
                self.a.state_file(),
                r#"{"version":1,"engine":"sikarugir-10.0","done":["engine","prefix","windows10","installer"]}"#,
            )
            .unwrap();
        }
        fn setup(&self) -> Result<(), vuretro_core::steam::SteamIssue> {
            self.a.setup(&self.clock.stop, &|_, _| ()).map(|_| ())
        }
        fn cancel(&self) {
            self.clock.stop.store(true, Ordering::SeqCst);
        }
    }

    // T-1 (AC-28): Stop, or a quit (the core cancels the setup, then closes Steam)
    #[test]
    fn a_setup_that_is_stopped_in_its_first_start_starts_no_steam() {
        in_time(|| {
            let c = case("setup-stop");
            c.before_first_start();
            let held = c.hold_in(Step::Write);
            std::thread::scope(|s| {
                let held = held;
                let setup = s.spawn(|| c.setup());
                held.reached();
                c.cancel();
                held.go_on();
                let e = setup.join().unwrap().unwrap_err();
                assert_eq!(e.kind, IssueKind::Cancelled);
            });
            assert_eq!(c.wine(), ["appdefault ShowInDock"]);
            c.done();
        });
    }

    #[test]
    fn a_quit_waits_for_the_setups_first_start_to_give_up() {
        in_time(|| {
            // with and without the core's cancel: the close alone is enough
            for cancel in [true, false] {
                let c = case("setup-quit");
                c.before_first_start();
                let held = c.hold_in(Step::Write);
                std::thread::scope(|s| {
                    let held = held;
                    let setup = s.spawn(|| c.setup());
                    held.reached();
                    assert!(c.a.has_processes());
                    if cancel {
                        c.cancel();
                    }
                    let quit = s.spawn(|| c.a.shutdown());
                    let_the_second_come();
                    assert!(!quit.is_finished(), "the start is waited for");
                    held.go_on();
                    quit.join().unwrap();
                    let e = setup.join().unwrap().unwrap_err();
                    assert_eq!(e.kind, IssueKind::Cancelled);
                });
                assert_eq!(c.wine(), ["appdefault ShowInDock"]);
                assert!(!c.a.has_processes());
                c.done();
            }
        });
    }

    #[test]
    fn a_setups_first_start_that_outlives_the_quit_starts_nothing() {
        in_time(|| {
            let mut c = case("setup-late");
            c.a.timing.shutdown_start = Duration::from_millis(200);
            c.before_first_start();
            let held = c.hold_in(Step::Write);
            std::thread::scope(|s| {
                let held = held;
                let setup = s.spawn(|| c.setup());
                held.reached();
                c.cancel();
                c.a.shutdown();
                held.go_on();
                let e = setup.join().unwrap().unwrap_err();
                assert_eq!(e.kind, IssueKind::Cancelled);
            });
            assert_eq!(c.wine(), ["appdefault ShowInDock"]);
            assert!(c.bed.w().procs.is_empty());
            c.done();
        });
    }

    #[test]
    fn a_setup_that_is_not_stopped_still_makes_its_first_start() {
        in_time(|| {
            let c = case("setup-goes-on");
            c.before_first_start();
            c.setup().unwrap();
            c.one_cold_start_of_setup();
            // its Steam is seen, and the turn was given back
            c.a.open().unwrap();
            assert_eq!(c.starts(), ["start steam", "start steam"]);
            c.one_cold_start_of_setup();
            c.done();
        });
    }

    impl Case {
        fn one_cold_start_of_setup(&self) {
            let s = seq(&self.bed);
            let writes = s.iter().filter(|l| l.starts_with("appdefault"));
            assert_eq!(writes.count(), 3, "{s:?}");
        }
    }

    // T-2: a press that comes while Steam is being closed, after it ended
    #[test]
    fn a_request_during_a_close_does_not_start_steam_again() {
        in_time(|| {
            type Start = fn(&Case) -> Option<IssueKind>;
            let ways: [Start; 3] = [
                |c| c.a.open().err().map(|e| e.kind),
                |c| c.a.uninstall(570).err().map(|e| e.kind),
                |c| c.launch().0.err().map(|e| e.kind),
            ];
            for start in ways {
                let c = case("press-in-close");
                c.a.open().unwrap();
                c.bed.w().seq.clear();
                let (held, hook) = Held::hook();
                c.bed.w().hold_server_wait = Some(hook);
                std::thread::scope(|s| {
                    let held = held;
                    let quit = s.spawn(|| c.a.shutdown());
                    held.reached();
                    let kind = start(&c);
                    held.go_on();
                    quit.join().unwrap();
                    assert_eq!(kind, Some(IssueKind::Cancelled));
                });
                assert_eq!(c.wine(), Vec::<String>::new());
                assert!(!c.a.has_processes());
                // after the close (Remove Steam) the app goes on
                c.a.open().unwrap();
                assert_eq!(c.starts(), ["start steam"]);
                c.done();
            }
        });
    }

    // a start given up before Steam starts still tells what it ended, at once
    #[test]
    fn a_start_given_up_early_still_writes_what_it_ended() {
        in_time(|| {
            let c = case("notes-early");
            c.orphan();
            let held = c.hold_in(Step::Copy);
            std::thread::scope(|s| {
                let held = held;
                let open = s.spawn(|| c.a.open());
                held.reached();
                let quit = s.spawn(|| c.a.shutdown());
                let_the_second_come();
                held.go_on();
                quit.join().unwrap();
                let e = open.join().unwrap().unwrap_err();
                assert_eq!(e.kind, IssueKind::Cancelled);
            });
            let log = c.log();
            assert_eq!(log.matches("ended 1 leftover").count(), 1, "{log}");
            c.done();
        });
    }

    /// Changes of the machine between the look and the signal, after which `ORPHAN` is no leftover.
    const CHANGES: [(&str, Change); 4] = [
        ("unreadable", |w| w.unreadable.push(ORPHAN)),
        ("other-prefix", |w| w.procs[0].start_time = OTHER_PREFIX),
        ("program", |w| w.procs[0].cmd = vec![GAME.into()]),
        ("server", |w| {
            w.procs
                .push(win(SERVER, "/x/wswine.bundle/bin/wineserver", 0))
        }),
    ];

    // A6, A7: the proof and the server check are repeated right before the signal
    #[test]
    fn what_changed_between_the_look_and_the_signal_is_not_ended() {
        for (name, change) in CHANGES {
            let c = case(name);
            c.orphan();
            // the first look finds the leftover, the second is the one before the signal
            c.bed.w().at_look = Some((2, change));
            c.a.open().unwrap();
            assert!(c.bed.w().at_look.is_none(), "{name}: it did change");
            assert_eq!(c.signals(), Vec::<String>::new(), "{name}");
            assert!(c.listed(ORPHAN), "{name}");
            c.done();
        }
    }

    // A8: the same at a quit, where a program ends too and the server does not matter
    #[test]
    fn what_is_no_longer_ours_right_before_the_signal_is_not_ended_at_quit() {
        for (name, change) in &CHANGES[..2] {
            let c = case(name);
            c.orphan();
            c.bed.w().at_look_after_stop = Some((2, *change));
            c.a.shutdown();
            assert!(c.bed.w().at_look.is_none(), "{name}: it did change");
            assert_eq!(c.signals(), Vec::<String>::new(), "{name}");
            assert!(c.listed(ORPHAN), "{name}");
            c.done();
        }
    }

    // A13: outside a cold start too, an older copy stays beside a leftover
    #[test]
    fn the_engine_of_a_later_command_keeps_the_older_copy_beside_a_leftover() {
        let c = case("engine-for");
        c.orphan();
        let stock = c.bed.fake.engine.clone();
        assert_eq!(c.a.engine_for(&stock).wine, c.copy);
        c.bed.w().procs.clear();
        assert_eq!(c.a.engine_for(&stock).wine, c.copy);
        assert_eq!(c.prunes(), [false, true]);
        assert_eq!(c.signals(), Vec::<String>::new());
        c.done();
    }

    // B5b: a Play that finds Steam running has no start to make and keeps no turn
    #[test]
    fn a_play_with_steam_running_does_not_hold_up_open_steam() {
        in_time(|| {
            let c = case("play-running");
            c.put(steam_proc(&c.a.prefix(), 500, "steam.exe"));
            let (held, hook) = Held::hook();
            c.bed.w().hold_query = Some(hook);
            std::thread::scope(|s| {
                let held = held;
                let play = s.spawn(|| c.play().0);
                held.reached();
                c.a.open().unwrap();
                held.go_on();
                assert_eq!(play.join().unwrap().kind, IssueKind::NotReady);
            });
            assert_eq!(c.starts(), ["start steam"]);
            c.done();
        });
    }

    // C9: the sign-in is answered after Steam was closed: the game is not handed over
    #[test]
    fn a_game_is_not_handed_to_a_steam_that_was_closed_meanwhile() {
        in_time(|| {
            let c = case("applaunch-late");
            c.bed.w().signed_in = true;
            let (held, hook) = Held::hook();
            c.bed.w().hold_query = Some(hook);
            std::thread::scope(|s| {
                let held = held;
                let play = s.spawn(|| c.launch().0);
                held.reached();
                c.a.shutdown();
                held.go_on();
                let e = play.join().unwrap().unwrap_err();
                assert_eq!(e.kind, IssueKind::Cancelled);
            });
            let s = seq(&c.bed);
            assert!(!s.iter().any(|l| l.contains("-applaunch")), "{s:?}");
            c.done();
        });
    }
}

mod window {
    // STEAM-STARTING-1, run 0: Steam's window through the adapter, with the fake machine: only
    // Steam's processes of our prefix count, and only their windows reach the log.

    use super::super::window::{WindowSeen, WindowWatch};
    use super::*;
    use std::time::Instant;
    use vuretro_core::steam_opening::WindowThere;

    fn mac_window(pid: u32, width: f64, height: f64) -> MacWindow {
        MacWindow {
            pid,
            layer: 0,
            width,
            height,
            alpha: 1.0,
            on_screen: true,
        }
    }

    fn look(a: &SteamAdapter, bed: &Bed, watch: &mut WindowWatch, at: f64) -> WindowSeen {
        let procs = bed.w().procs.clone();
        let since = Duration::from_secs_f64(at);
        a.look_for_window(watch, &procs, since, OpenAction::Open, true)
    }

    fn window_lines(a: &SteamAdapter) -> Vec<String> {
        let log = std::fs::read_to_string(a.steam_log()).unwrap_or_default();
        let lines = log.lines().filter(|l| l.contains("window of"));
        lines.map(String::from).collect()
    }

    #[test]
    fn only_the_ui_of_our_prefix_brings_steams_window() {
        let bed = Bed::new("window-tie");
        let a = bed.adapter();
        let ours = a.prefix();
        let theirs = bed.root.join("porting-kit");
        let mut watch = WindowWatch::default();
        bed.w().procs = vec![
            steam_proc(&ours, 10, "steam.exe"),
            steam_proc(&theirs, 21, "steamwebhelper.exe"),
        ];
        bed.w().windows = Some(vec![mac_window(21, 1280.0, 800.0)]);
        let seen = look(&a, &bed, &mut watch, 3.0);
        assert_eq!(seen.there, WindowThere::No);
        assert!(!seen.helper && !seen.odd && !seen.update, "{seen:?}");
        assert!(window_lines(&a).is_empty());

        let helper = steam_proc(&ours, 20, "steamwebhelper.exe");
        bed.w().procs.push(helper);
        let ui = mac_window(20, 700.0, 440.0);
        bed.w().windows.as_mut().unwrap().push(ui);
        let seen = look(&a, &bed, &mut watch, 41.25);
        assert_eq!(seen.there, WindowThere::Yes);
        assert!(seen.helper);
        let lines = window_lines(&a);
        assert_eq!(lines.len(), 1, "{lines:?}");
        let told = "window of helper: 700 x 440, layer 0, on screen, 41.2 s after the press";
        assert!(lines[0].ends_with(told), "{lines:?}");
        bed.done();
    }

    #[test]
    fn a_minimised_window_counts_only_for_a_dock_app() {
        let bed = Bed::new("window-dock");
        let a = bed.adapter();
        bed.w().procs = vec![steam_proc(&a.prefix(), 20, "steamwebhelper.exe")];
        let hidden = MacWindow {
            on_screen: false,
            ..mac_window(20, 1280.0, 800.0)
        };
        bed.w().windows = Some(vec![hidden]);
        let mut watch = WindowWatch::default();
        assert_eq!(look(&a, &bed, &mut watch, 1.0).there, WindowThere::No);
        assert_eq!(look(&a, &bed, &mut watch, 3.0).there, WindowThere::No);
        bed.w().dock = vec![20];
        assert_eq!(look(&a, &bed, &mut watch, 4.0).there, WindowThere::No);
        assert_eq!(look(&a, &bed, &mut watch, 5.0).there, WindowThere::Yes);
        bed.done();
    }

    #[test]
    fn a_mac_that_gives_no_list_cannot_tell() {
        let bed = Bed::new("window-blind");
        let a = bed.adapter();
        bed.w().procs = vec![steam_proc(&a.prefix(), 20, "steamwebhelper.exe")];
        let seen = look(&a, &bed, &mut WindowWatch::default(), 3.0);
        assert_eq!(seen.there, WindowThere::CannotTell);
        assert!(seen.helper);
        assert!(window_lines(&a).is_empty());
        bed.done();
    }

    #[test]
    fn the_steam_the_app_started_shows_its_update_window_before_it_is_tied() {
        let bed = Bed::new("window-child");
        bed.w().engine_on_mac = true;
        bed.w().helper = false;
        let a = bed.adapter();
        set_up(&a);
        a.open().unwrap();
        let pid = bed.w().procs[0].pid;
        bed.w().unreadable.push(pid);
        bed.w().windows = Some(vec![mac_window(pid, 400.0, 150.0)]);
        let seen = look(&a, &bed, &mut WindowWatch::default(), 2.0);
        assert!(seen.update, "{seen:?}");
        assert_eq!(seen.there, WindowThere::No);
        bed.done();
    }

    // ---- run 2: what the adapter tells the core ----

    use vuretro_core::ports::SteamHost;
    use vuretro_core::steam::SteamIssue;
    use vuretro_core::steam_opening::{OpenAction, StartEngine, Started, WindowAsk};

    fn cold(engine: StartEngine) -> Started {
        Started { cold: true, engine }
    }

    fn ask(id: u64, at: f64) -> WindowAsk {
        WindowAsk {
            id,
            action: OpenAction::Open,
            since: Duration::from_secs_f64(at),
            cold: true,
        }
    }

    fn ready_bed(name: &str) -> (Bed, SteamAdapter) {
        let (bed, _) = copy_bed(name);
        bed.w().engine_on_mac = true;
        let a = bed.adapter();
        set_up(&a);
        (bed, a)
    }

    #[test]
    fn the_core_and_the_adapter_name_the_reasons_alike() {
        assert_eq!(StartEngine::NO_COPY, engine_copy::NO_COPY);
        assert_eq!(StartEngine::OVERRIDE, engine_copy::OVERRIDE);
    }

    #[test]
    fn a_start_tells_whether_it_was_cold_and_whether_the_fix_is_there() {
        type Start = fn(&SteamAdapter) -> Result<Started, SteamIssue>;
        let ways: [Start; 2] = [|a| a.open_started(), |a| a.uninstall_started(570)];
        for start in ways {
            let (bed, a) = ready_bed("started-copy");
            assert_eq!(start(&a).unwrap(), cold(StartEngine::Fine));
            // Steam runs now: handed over
            assert_eq!(start(&a).unwrap(), Started::HANDED_OVER);
            bed.done();

            let (bed, a) = ready_bed("started-stock");
            bed.w().copy = None;
            assert_eq!(start(&a).unwrap(), cold(StartEngine::Other));
            bed.done();

            // a program of the prefix and its server run: no copy can be made
            let (bed, a) = ready_bed("started-leftover");
            bed.w().procs = vec![
                ProcInfo {
                    pid: 9,
                    cmd: vec![r"C:\windows\regedit.exe".into()],
                    start_time: 0,
                    wine: false,
                },
                ProcInfo {
                    pid: 502,
                    cmd: vec!["/x/bin/wineserver".into()],
                    start_time: 0,
                    wine: false,
                },
            ];
            assert_eq!(start(&a).unwrap(), cold(StartEngine::Leftover));
            bed.done();
        }
    }

    #[test]
    fn play_tells_its_start_of_steam_even_when_the_play_fails_later() {
        for runs in [false, true] {
            let (bed, a) = ready_bed("started-play");
            let a = a.with_limits(PlayLimits {
                ready: Duration::from_millis(300),
                poll: Duration::from_millis(10),
                ..PlayLimits::default()
            });
            bed.w().copy = None;
            if runs {
                bed.w().procs = vec![steam_proc(&a.prefix(), 500, "steam.exe")];
            }
            let dir = command::steam_dir(&a.prefix()).join("steamapps/common/a game");
            std::fs::create_dir_all(&dir).unwrap();
            let game = vuretro_core::steam_library::SteamGame {
                app_id: 570,
                name: "A game".into(),
                install_dir: dir,
                size: 1,
                installed: true,
            };
            let told = Mutex::new(Vec::new());
            // nobody waits: stopped as soon as Steam was started
            let stop = AtomicBool::new(false);
            let r = a.launch_started(&game, &stop, &|_| {}, &|s| {
                told.lock().unwrap().push(s);
                stop.store(true, Ordering::SeqCst);
            });
            assert!(r.is_err());
            let want = match runs {
                true => vec![],
                false => vec![cold(StartEngine::Other)],
            };
            assert_eq!(*told.lock().unwrap(), want, "Steam ran: {runs}");
            bed.done();
        }
    }

    #[test]
    fn a_look_tells_the_window_and_what_of_steam_runs() {
        let bed = Bed::new("look-facts");
        let a = bed.adapter();
        let prefix = a.prefix();
        bed.w().windows = Some(vec![]);
        let facts = |at| {
            let l = a.window_look(&ask(1, at));
            (l.there, l.helper, l.steam, l.server)
        };
        use vuretro_core::steam_opening::WindowThere::{No, Yes};
        assert_eq!(facts(1.0), (No, false, false, false));
        let server = ProcInfo {
            pid: 502,
            cmd: vec!["/x/bin/wineserver".into()],
            start_time: 0,
            wine: false,
        };
        bed.w().procs.push(server);
        assert_eq!(facts(2.0), (No, false, false, true));
        let steam = steam_proc(&prefix, 10, "steam.exe");
        bed.w().procs.push(steam);
        assert_eq!(facts(3.0), (No, false, true, true));
        let helper = steam_proc(&prefix, 20, "steamwebhelper.exe");
        bed.w().procs.push(helper);
        bed.w().windows = Some(vec![mac_window(20, 700.0, 440.0)]);
        assert_eq!(facts(5.0), (Yes, true, true, true));
        // a leftover service is neither
        bed.w().procs = vec![ProcInfo {
            pid: 9,
            cmd: vec![r"C:\windows\system32\winedevice.exe".into()],
            start_time: 0,
            wine: false,
        }];
        assert_eq!(facts(7.0), (No, false, false, false));
        bed.done();
    }

    // W4: a whole look took over 10 ms with the list of processes, so that is read every 2 s; at
    // every look while Steam is not there, so that a gap never seems longer than it was
    #[test]
    fn the_processes_are_read_every_2_s_while_steam_runs_and_the_windows_at_every_look() {
        let bed = Bed::new("look-lists");
        let a = bed.adapter();
        bed.w().windows = Some(vec![]);
        let reads = |id, from: f64, to: f64| {
            bed.w().lists = 0;
            let mut at = from;
            while at <= to {
                a.window_look(&ask(id, at));
                at += 0.5;
            }
            bed.w().lists
        };
        assert_eq!(reads(1, 0.0, 1.5), 4, "Steam is not there");
        bed.w().procs = vec![
            steam_proc(&a.prefix(), 10, "steam.exe"),
            steam_proc(&a.prefix(), 20, "steamwebhelper.exe"),
        ];
        assert_eq!(reads(1, 2.0, 5.5), 2);
        assert_eq!(reads(2, 0.0, 1.5), 1, "another opening looks anew");
        bed.w().windows = Some(vec![mac_window(20, 700.0, 440.0)]);
        assert_eq!(a.window_look(&ask(2, 1.9)).there, WindowThere::Yes);
        bed.done();
    }

    #[test]
    fn each_opening_has_its_own_window_lines() {
        let bed = Bed::new("look-lines");
        let a = bed.adapter();
        bed.w().procs = vec![steam_proc(&a.prefix(), 20, "steamwebhelper.exe")];
        bed.w().windows = Some(vec![mac_window(20, 700.0, 440.0)]);
        for (id, lines) in [(1, 1), (1, 1), (2, 2)] {
            a.window_look(&ask(id, 5.0));
            assert_eq!(window_lines(&a).len(), lines, "opening {id}");
        }
        bed.done();
    }

    #[test]
    fn a_minimised_window_counts_for_a_cold_start_or_on_the_patched_copy() {
        use vuretro_core::steam_opening::WindowThere::{No, Yes};
        // (the engine Steam was started with, a cold start for this opening, does it count)
        let cases = [(false, true, Yes), (false, false, No), (true, false, Yes)];
        for (patched, cold, want) in cases {
            let (bed, a) = ready_bed("look-hidden");
            if !patched {
                bed.w().copy = None;
            }
            a.open().unwrap();
            let hidden = MacWindow {
                on_screen: false,
                ..mac_window(501, 1280.0, 800.0)
            };
            bed.w().windows = Some(vec![hidden]);
            bed.w().dock = vec![501];
            let look = |at| {
                let ask = WindowAsk { cold, ..ask(2, at) };
                a.window_look(&ask).there
            };
            assert_eq!(look(1.0), No);
            assert_eq!(look(2.0), want, "patched {patched}, cold {cold}");
            bed.done();
        }
    }

    #[test]
    fn a_steam_seen_once_is_followed_by_its_number_and_found_again_by_a_look() {
        let bed = Bed::new("alive");
        let a = bed.adapter();
        assert!(!a.steam_alive(), "none is known");
        assert!(!a.steam_there());
        bed.w().procs = vec![steam_proc(&a.prefix(), 10, "steam.exe")];
        assert!(!a.steam_alive(), "not looked for yet");
        assert!(a.steam_there());
        assert!(a.steam_alive());
        // it restarted: another process
        bed.w().procs = vec![steam_proc(&a.prefix(), 11, "steam.exe")];
        assert!(!a.steam_alive());
        assert!(a.steam_there());
        assert!(a.steam_alive());
        // its UI alone is not Steam
        bed.w().procs = vec![steam_proc(&a.prefix(), 20, "steamwebhelper.exe")];
        assert!(!a.steam_alive() && !a.steam_there());
        bed.done();
    }

    #[test]
    fn the_steam_the_app_started_counts_before_it_is_in_the_list() {
        let bed = Bed::new("child-first");
        let a = bed.adapter();
        bed.w().windows = Some(vec![]);
        let runs = Arc::new(AtomicBool::new(true));
        let now = runs.clone();
        a.follow_child(Box::new(FakeChild {
            pid: 300,
            now: Box::new(move || match now.load(Ordering::SeqCst) {
                true => ChildNow::Running,
                false => ChildNow::Exited(Some(0)),
            }),
        }));
        assert!(a.window_look(&ask(1, 1.0)).steam && a.steam_there());
        runs.store(false, Ordering::SeqCst);
        assert!(!a.window_look(&ask(2, 1.0)).steam && !a.steam_there());
        bed.done();
    }

    #[test]
    fn a_failure_points_at_steams_log_only_when_there_is_one() {
        let bed = Bed::new("log-path");
        let a = bed.adapter();
        assert_eq!(a.log_path(), None);
        a.note("a line");
        let log = a.steam_log().to_string_lossy().into_owned();
        assert_eq!(a.log_path(), Some(log));
        bed.done();
    }

    /// A whole look as the opening makes it, the list of processes included (W4), on this Mac,
    /// read-only: Steam need not run. Run it with `--release` too.
    #[test]
    #[ignore]
    fn real_cost_of_a_whole_look() {
        let dir = tempfile::tempdir().unwrap();
        let a = SteamAdapter::new(Paths::new(dir.path()));
        let prefix = std::env::var_os("VURETRO_TEST_STEAM_PREFIX").map(PathBuf::from);
        let link = a.prefix();
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        match prefix {
            Some(p) => std::os::unix::fs::symlink(p, &link).unwrap(),
            None => std::fs::create_dir(&link).unwrap(),
        }
        let mut whole = Vec::new();
        for i in 0..40 {
            let at = Instant::now();
            a.window_look(&ask(1, f64::from(i) / 2.0));
            whole.push(at.elapsed());
            std::thread::sleep(Duration::from_millis(250));
        }
        println!(
            "the first look (every command line is read): {:?}",
            whole[0]
        );
        whole.remove(0);
        whole.sort();
        let (median, slowest) = (whole[whole.len() / 2], whole[whole.len() - 1]);
        println!("then: median {median:?}, slowest {slowest:?}");
    }

    /// The real list of this Mac, read-only: it can be read, with sizes and layers.
    #[test]
    #[ignore]
    fn real_window_list_of_this_mac() {
        let sys = real::RealSys::new(Paths::new(std::env::temp_dir().join("vuretro-no-data")));
        let at = Instant::now();
        let all = sys.windows().expect("the list of windows");
        let took = at.elapsed();
        let mut kinds = std::collections::BTreeMap::new();
        for w in &all {
            *kinds.entry((w.layer, w.on_screen)).or_insert(0) += 1;
        }
        println!("{} windows in {took:?}", all.len());
        for ((layer, on_screen), n) in kinds {
            println!("  layer {layer}, on screen {on_screen}: {n}");
        }
    }

    /// Every window of the Wine prefix `VURETRO_TEST_STEAM_PREFIX`, read-only, for
    /// `VURETRO_LOOK_SECS` seconds, twice a second: a row for each one that comes or goes, with
    /// the time since `VURETRO_LOOK_T0` (seconds since the epoch), its program, layer, size,
    /// transparency, on screen, and whether its process is a Dock app. No title and no name.
    /// The person or a script starts Steam; this test starts and stops nothing. Run by exact name:
    /// `cargo test -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::window::real_windows_of_a_steam_start`
    #[test]
    #[ignore]
    fn real_windows_of_a_steam_start() {
        let number = |name: &str| std::env::var(name).ok()?.parse::<f64>().ok();
        let prefix = std::env::var_os("VURETRO_TEST_STEAM_PREFIX").expect("the prefix to look at");
        let secs = number("VURETRO_LOOK_SECS").unwrap_or(5.0);
        let now = || {
            let epoch = std::time::SystemTime::UNIX_EPOCH;
            epoch.elapsed().unwrap().as_secs_f64()
        };
        let t0 = number("VURETRO_LOOK_T0").unwrap_or_else(now);
        // the adapter's own data folder, with the prefix under test linked into it
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let link = command::prefix_of(&paths);
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&prefix, &link).unwrap();
        let sys = Arc::new(real::RealSys::new(paths.clone()));
        let a = SteamAdapter::with_shared_sys(paths, sys.clone());
        let mut watch = WindowWatch::default();
        let mut before: Vec<String> = Vec::new();
        let mut last = None;
        let (mut costs, mut lists) = (Vec::new(), Vec::new());
        let end = Instant::now() + Duration::from_secs_f64(secs);
        while Instant::now() < end {
            let t = (now() - t0).max(0.0);
            let procs = sys.processes();
            let at = Instant::now();
            let since = Duration::from_secs_f64(t);
            let seen = a.look_for_window(&mut watch, &procs, since, OpenAction::Open, true);
            costs.push(at.elapsed());
            let at = Instant::now();
            let all = sys.windows().unwrap_or_default();
            lists.push(at.elapsed());
            let drives = Drives::c_only(&link);
            let every = probe::Look {
                drives: &drives,
                game: None,
                others: true,
            };
            let ours = probe::tied(sys.as_ref(), &a.tie, &link, &procs, true, &every);
            let mut rows: Vec<String> = Vec::new();
            for w in &all {
                let Some(p) = ours.iter().find(|p| p.pid == w.pid) else {
                    continue;
                };
                let program = program_of(&p.cmd).unwrap_or_default();
                rows.push(format!(
                    "{} ({}) | {} | {} x {} | alpha {} | {} | {}",
                    program.rsplit('\\').next().unwrap_or_default(),
                    w.pid,
                    w.layer,
                    w.width,
                    w.height,
                    w.alpha,
                    if w.on_screen { "on screen" } else { "hidden" },
                    if sys.in_dock(w.pid) { "Dock" } else { "-" },
                ));
            }
            rows.sort();
            let gone = before.iter().filter(|r| !rows.contains(r));
            gone.for_each(|r| println!("{t:6.1} | gone | {r}"));
            let new = rows.iter().filter(|r| !before.contains(r));
            new.for_each(|r| println!("{t:6.1} | here | {r}"));
            before = rows;
            if last != Some(seen) {
                println!("{t:6.1} | rule | {seen:?}");
                last = Some(seen);
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        costs.sort();
        lists.sort();
        println!(
            "{} looks: median {:?}, slowest {:?}; the list alone: median {:?}, slowest {:?}",
            costs.len(),
            costs[costs.len() / 2],
            costs[costs.len() - 1],
            lists[lists.len() / 2],
            lists[lists.len() - 1],
        );
        let log = std::fs::read_to_string(a.steam_log()).unwrap_or_default();
        println!("steam.log of this watch:\n{log}");
    }
}
