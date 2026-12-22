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
    /// Stop is pressed during the engine's download / the installer's download / the Wine
    /// command with this label (revision 2026-12-22, D1).
    stop_in_engine: bool,
    stop_in_installer: bool,
    stop_in: Option<String>,
    /// The limit each run command was given, by label.
    limits: Vec<(String, Duration)>,
    /// The environment the prefix was made with.
    prefix_made_env: Vec<(String, String)>,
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
        let mut w = self.w.lock().unwrap();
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
                shutdown_kill: t,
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
    assert_eq!(bed.w().calls, ["start steam steam://uninstall/480"]);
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
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/adapters/steam");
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

#[test]
fn no_file_of_the_steam_path_is_read_anywhere_but_through_the_guard() {
    for (name, path) in steam_sources() {
        if name == "guard.rs" || name == "tests.rs" {
            continue;
        }
        let text = code_of(&name, &std::fs::read_to_string(&path).unwrap());
        for read in [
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

// TA conformance should-fix 2: only WINEPREFIX of another process's environment is kept
#[test]
fn only_the_wineprefix_of_a_process_environment_is_kept() {
    let env: Vec<std::ffi::OsString> = [
        "HOME=/Users/me",
        "TOKEN=secret",
        "WINEPREFIX=/p",
        "PATH=/bin",
    ]
    .iter()
    .map(Into::into)
    .collect();
    assert_eq!(real::only_prefix(&env), ["WINEPREFIX=/p"]);
    assert!(real::only_prefix(&[]).is_empty());
}
