//! STEAM-1 slice 1 with a fake machine: no Wine, no Steam, no installer, no network. Every test
//! works in a folder of its own under the OS temp folder, never in the person's data folder.

use super::command::{self, build, Action, SteamArg, INSTALLER_EXE, STEAM_EXE};
use super::*;
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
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
}

#[derive(Clone)]
struct Fake {
    w: Arc<Mutex<World>>,
    engine: PathBuf,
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

fn steam_proc(prefix: &Path, pid: u32, program: &str) -> ProcInfo {
    ProcInfo {
        pid,
        cmd: vec![format!(r"C:\Program Files (x86)\Steam\{program}")],
        environ: vec![
            "HOME=/Users/me".into(),
            format!("WINEPREFIX={}", prefix.display()),
        ],
    }
}

impl SteamSys for Fake {
    fn processes(&self) -> Vec<ProcInfo> {
        self.w.lock().unwrap().procs.clone()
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
    fn fetch_engine(&self, log: &dyn Fn(&str)) -> Result<PathBuf, String> {
        let mut w = self.w.lock().unwrap();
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
        _env: &[(String, String)],
        _log: &dyn Fn(&str),
    ) -> Result<(), String> {
        self.w.lock().unwrap().prefix_wine.push(wine.to_path_buf());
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
    fn fetch(&self, url: &str, max: u64) -> Result<Vec<u8>, String> {
        assert_eq!(url, INSTALLER_URL);
        assert_eq!(max, 8 << 20);
        let mut w = self.w.lock().unwrap();
        w.fetches += 1;
        w.installer.clone().unwrap_or(Ok(FAKE_INSTALLER.to_vec()))
    }
    fn run(&self, cmd: &Built, _limit: Duration, log: &Path) -> Result<(), String> {
        let l = label(cmd);
        let mut w = self.w.lock().unwrap();
        w.calls.push(l.clone());
        w.built.push(cmd.clone());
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
            "server -k" => w.procs.clear(),
            _ => {}
        }
        Ok(())
    }
    fn spawn(&self, cmd: &Built, log: &Path) -> Result<(), String> {
        let l = label(cmd);
        let mut w = self.w.lock().unwrap();
        w.calls.push(format!("start {l}"));
        w.built.push(cmd.clone());
        if w.spawn_fails {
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
                    environ: vec![format!("WINEPREFIX={}", prefix.display())],
                });
            }
        }
        Ok(())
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
                shutdown_server: t,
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
        [STEAM_EXE, "steam://uninstall/7"]
    );
    assert_eq!(args(Action::ServerKill), ["-k"]);
    assert_eq!(args(Action::ServerWait), ["-w"]);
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
fn the_probe_matches_the_prefix_by_environment_or_command_line_and_classifies_by_program() {
    let prefix = Path::new("/d/native/steam/prefix");
    let env = |cmd: &str| ProcInfo {
        pid: 1,
        cmd: vec![cmd.into()],
        environ: vec![format!("WINEPREFIX={}", prefix.display())],
    };
    let p = probe::classify(&[env(r"C:\PROGRAM FILES (X86)\STEAM\Steam.exe")], prefix);
    assert!(p.steam && !p.helper && p.any);
    let p = probe::classify(
        &[env(
            r"C:\Program Files (x86)\Steam\bin\cef\cef.win7x64\steamwebhelper.exe",
        )],
        prefix,
    );
    assert!(p.helper && !p.steam);
    // no environment, but the Unix form of the program in the prefix
    let unix = ProcInfo {
        pid: 2,
        cmd: vec![
            "/x/bin/wine".into(),
            "/d/native/steam/prefix/drive_c/Program Files (x86)/Steam/steam.exe".into(),
        ],
        environ: vec![],
    };
    let p = probe::classify(&[unix], prefix);
    assert!(p.steam && p.any);
    // a server of the prefix: something runs, not Steam
    let p = probe::classify(&[env("/x/bin/wineserver")], prefix);
    assert!(p.any && !p.steam && !p.helper);
    // another prefix, a prefix whose name only starts the same, nothing
    let other = ProcInfo {
        pid: 3,
        cmd: vec![r"C:\Program Files (x86)\Steam\steam.exe".into()],
        environ: vec!["WINEPREFIX=/d/native/steam/prefix-old".into()],
    };
    assert_eq!(
        probe::classify(&[other], prefix),
        vuretro_core::steam::Probe::default()
    );
    assert_eq!(
        probe::classify(&[], prefix),
        vuretro_core::steam::Probe::default()
    );
    // a program called steam.exe.bak, or a folder named steam.exe, is not Steam
    let p = probe::classify(&[env(r"C:\x\steam.exe.bak")], prefix);
    assert!(!p.steam);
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
    assert!(!log.contains("an old run"), "truncated when Steam starts");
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
fn open_steam_without_steam_on_the_disk_says_it_is_not_set_up() {
    let bed = Bed::new("open-none");
    bed.w().engine_on_mac = true;
    let a = bed.adapter();
    assert_eq!(a.open().unwrap_err().kind, IssueKind::NotSetUp);
    assert!(bed.w().calls.is_empty());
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
        environ: vec![format!("WINEPREFIX={}", a.prefix().display())],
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
        assert!(guard::is_credential(&p), "{}", p.display());
    }
    for p in [
        PathBuf::from("/d/native/steam/state.json"),
        PathBuf::from("/d/native/steam/prefix/system.reg"),
        s.join("steamapps/libraryfolders.vdf"),
        s.join("steamapps/appmanifest_10.acf"),
    ] {
        assert!(!guard::is_credential(&p), "{}", p.display());
    }
    let dir = temp("guard");
    std::fs::create_dir_all(dir.join("config")).unwrap();
    std::fs::write(dir.join("config/loginusers.vdf"), SENTINEL).unwrap();
    std::fs::write(dir.join("state.json"), "ok").unwrap();
    assert_eq!(guard::read_text(&dir.join("config/loginusers.vdf")), None);
    assert_eq!(
        guard::read_text(&dir.join("state.json")).as_deref(),
        Some("ok")
    );
    assert_eq!(guard::read_text(&dir.join("missing")), None);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn no_file_of_the_steam_path_is_read_anywhere_but_through_the_guard() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/adapters/steam");
    for entry in std::fs::read_dir(&here).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "guard.rs" || name == "tests.rs" {
            continue;
        }
        let text = std::fs::read_to_string(entry.path()).unwrap();
        for read in [
            "fs::read(",
            "fs::read_to_string(",
            "File::open(",
            "loginusers",
            "ssfn",
            "userdata",
        ] {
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
