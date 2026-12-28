//! Steam, the Windows client under Wine, in one shared setup at `<data>/native/steam/` (STEAM-1
//! slice 1; ADR-008, ADR-009; tech design sections 2-4). This adapter does everything that
//! touches the disk, Wine or the network for Steam; the rules are in `vuretro_core::steam`.
//!
//! Everything that touches the machine goes through `SteamSys`, so the rest is tested with fakes:
//! no test starts Wine, Steam or the installer, or downloads anything.
//!
//! Steam's credential and token files are never opened (REQ-STEAM-08): every file read goes
//! through `guard`, which refuses them by name and place.
//!
//! The games Steam installed (slice 2) are read from its manifests by `library`, with the
//! KeyValues reader `vdf`: plain file reading, built on every platform with `guard`. The setup,
//! client, probe, command builder and removal (slice 1) are macOS only, and so is Play (slice 3):
//! which processes are the prefix's (`matching`, ADR-011: they hold its Wine server directory
//! open, read by `tie_macos`), whether someone is signed in (`registry`), and the game started
//! through Steam and followed by its own processes (`play`). `starting` guards a start under way,
//! `leftover` ends what an earlier Steam left running, `window` looks for Steam's window, and
//! `engine_copy` makes Steam's own patched copy of the engine.

pub mod guard;
pub mod library;
pub mod vdf;

#[cfg(target_os = "macos")]
mod client;
#[cfg(target_os = "macos")]
pub mod command;
#[cfg(target_os = "macos")]
pub mod engine_copy;
#[cfg(target_os = "macos")]
mod leftover;
#[cfg(target_os = "macos")]
mod log;
#[cfg(target_os = "macos")]
mod matching;
#[cfg(target_os = "macos")]
mod play;
#[cfg(target_os = "macos")]
mod probe;
#[cfg(target_os = "macos")]
mod real;
#[cfg(target_os = "macos")]
mod registry;
#[cfg(target_os = "macos")]
mod remove;
#[cfg(target_os = "macos")]
mod setup;
#[cfg(target_os = "macos")]
mod starting;
#[cfg(all(test, target_os = "macos"))]
mod tests;
#[cfg(target_os = "macos")]
mod tie_macos;
#[cfg(target_os = "macos")]
mod window;
#[cfg(target_os = "macos")]
mod window_macos;

#[cfg(target_os = "macos")]
pub use matching::{
    classify, is_candidate, look, needs_reread, program_of, ArgvRecheck, Drives, Kind, ProcInfo,
    ProcTable, RegionStats, RegionWalk, ServerDir, Tie, WalkEnd, WalkStep, Walks,
    REGION_LIFETIME_CALLS, WALK_BUDGET,
};
#[cfg(target_os = "macos")]
pub use play::SteamGameProcess;
#[cfg(target_os = "macos")]
pub use registry::parse_active_user;
#[cfg(target_os = "macos")]
pub use window::MacWindow;

#[cfg(target_os = "macos")]
use command::Built;
#[cfg(target_os = "macos")]
pub use engine_copy::EngineChoice;
#[cfg(target_os = "macos")]
use engine_copy::NO_COPY;
#[cfg(target_os = "macos")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "macos")]
use std::sync::Arc;
#[cfg(target_os = "macos")]
use std::time::Duration;
#[cfg(target_os = "macos")]
use vuretro_core::paths::Paths;
#[cfg(target_os = "macos")]
use vuretro_core::ports::SteamHost;
#[cfg(target_os = "macos")]
use vuretro_core::steam::{
    derive_state, effective_done, limits, run_plan, setup_plan, IssueKind, SetupRecord, SetupStep,
    SteamIssue, SteamStatus, STATE_VERSION, WINETRICKS_VERBS,
};
#[cfg(target_os = "macos")]
use vuretro_core::steam_opening::{Started, WindowAsk, WindowLook};
#[cfg(target_os = "macos")]
use vuretro_core::steam_play::{Clock, PlayLimits, SystemClock};

#[cfg(target_os = "macos")]
/// Where Valve's installer is fetched from (ADR-009); the only Valve URL in the code.
pub const INSTALLER_URL: &str =
    "https://cdn.cloudflare.steamstatic.com/client/installer/SteamSetup.exe";
#[cfg(target_os = "macos")]
/// The most the installer may weigh (ADR-009).
pub const INSTALLER_MAX: u64 = 8 << 20;
#[cfg(target_os = "macos")]
/// The SHA-256 values of `SteamSetup.exe` that may run (ADR-009 "Pins"). A new value is added only
/// after its Valve Corp. signature was checked off-line.
pub const INSTALLER_PINS: &[&str] =
    &["7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb"];

#[cfg(target_os = "macos")]
/// What a started child is doing now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildNow {
    Running,
    /// It ended, with its exit code (`None`: ended by a signal, or it cannot be told).
    Exited(Option<i32>),
}

#[cfg(target_os = "macos")]
/// A process the adapter started and did not wait for (`SteamSys::spawn`).
pub trait Spawned: Send {
    fn pid(&self) -> u32;
    /// Whether it still runs; reaps it once it has ended.
    fn try_wait(&mut self) -> ChildNow;
    /// It is not followed: reaped when it ends, so no zombie stays behind.
    fn detach(self: Box<Self>);
}

#[cfg(target_os = "macos")]
/// The `steam.exe` the app started (revision 2026-12-23, ruling 3): kept in memory only.
struct SpawnedSteam {
    child: Box<dyn Spawned>,
    /// Its start time, from the first look that lists its PID.
    start_time: Option<u64>,
    /// Its exit code once it ended.
    exited: Option<Option<i32>>,
}

#[cfg(target_os = "macos")]
/// What a look knows of the `steam.exe` the app started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChildSeen {
    None,
    /// It runs, and it is the same process (PID and start time): it is Steam.
    Running(u32),
    /// It ended (exit code), or its PID now names another process (`None`).
    Exited(Option<i32>),
}

#[cfg(target_os = "macos")]
/// What the adapter needs from the machine. The real one is `real::RealSys`.
pub trait SteamSys: Send + Sync {
    /// The processes of this user.
    fn processes(&self) -> Vec<ProcInfo>;
    /// The bytes free on the volume of `path`; `None` when it cannot be read.
    fn free_space(&self, path: &Path) -> Option<u64>;
    /// The Wine of the Sikarugir engine, when it is on the Mac (never fetches).
    fn engine_wine(&self) -> Option<PathBuf>;
    /// The Wine of the Sikarugir engine, fetched first when it is missing (the app's pinned
    /// download). `log` gets its lines, `  40%` among them.
    /// `cancel` is looked at after every chunk and while it unpacks: a stop ends with
    /// `engines::CANCELLED`.
    fn fetch_engine(&self, log: &dyn Fn(&str), cancel: &AtomicBool) -> Result<PathBuf, String>;
    /// `(apple_silicon, translated)` of this Mac.
    fn machine(&self) -> (bool, bool);
    /// Make a Windows at `prefix` from the engine's template (the `make_prefix` way).
    fn make_prefix(
        &self,
        wine: &Path,
        prefix: &Path,
        env: &[(String, String)],
        log: &dyn Fn(&str),
    ) -> Result<(), String>;
    /// Fetch `url`, at most `max` bytes (more is an error).
    /// `cancel` is looked at after every chunk: a stop ends with `engines::CANCELLED`.
    fn fetch(&self, url: &str, max: u64, cancel: &AtomicBool) -> Result<Vec<u8>, String>;
    /// Run a command and wait for it, at most `limit`; its output is added to `log`.
    /// With `stop` = (flag, command): when the flag is set while it runs, the command (the
    /// prefix's `wineserver -k`) is run, the child is waited for (2 s at most) and the answer is
    /// `engines::CANCELLED`.
    fn run(
        &self,
        cmd: &Built,
        limit: Duration,
        log: &Path,
        stop: Option<(&AtomicBool, &Built)>,
    ) -> Result<(), String>;
    /// Start a command and do not wait (Steam itself); its output is added to `log`. The child
    /// is given back, to follow or to `detach`.
    fn spawn(&self, cmd: &Built, log: &Path) -> Result<Box<dyn Spawned>, String>;

    // ---- Play (slice 3); the bodies are those of a machine that cannot tell ----

    /// Run a command, at most `limit`, and give its standard output, read into memory only and
    /// never written anywhere (the `reg query` of `ActiveUser`: the account's ID); its errors are
    /// added to `log`. Ended when it hangs.
    fn query(&self, _cmd: &Built, _limit: Duration, _log: &Path) -> Result<String, String> {
        Err("this machine cannot run a query".into())
    }
    /// The prefix's Wine server directory, from `stat` of the prefix and this user's ID; worked
    /// out at each probe (the prefix may have been made again). `None`: it cannot be read.
    fn server_dir(&self, _prefix: &Path) -> Option<ServerDir> {
        None
    }
    /// The paths of the files a process holds open; `None` when they cannot be read. Paths
    /// only: no file is opened, no content read.
    fn descriptor_paths(&self, _pid: u32) -> Option<Vec<PathBuf>> {
        None
    }
    /// Walk a process's file-backed memory regions from address `from` until `hit` is true for
    /// one's path, within `max_calls` calls and `budget` of time (the region pass; revision
    /// 2026-12-23). Paths only.
    fn region_walk(
        &self,
        _pid: u32,
        from: u64,
        _max_calls: u32,
        _budget: Duration,
        _hit: &dyn Fn(&Path) -> bool,
    ) -> WalkStep {
        WalkStep::failed(from)
    }
    /// Now, in seconds since the epoch (the clock of process start times).
    fn now_secs(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
    /// Whether process `pid` still runs with this start time (a check of one process, for the
    /// steady follow; TA r9 test result ruling 1).
    fn alive(&self, pid: u32, start_time: u64) -> bool {
        self.processes_of(&[pid])
            .iter()
            .any(|p| p.start_time == start_time)
    }
    /// Those of `pids` that still run, as they are now (a look at these processes only).
    fn processes_of(&self, pids: &[u32]) -> Vec<ProcInfo> {
        self.processes()
            .into_iter()
            .filter(|p| pids.contains(&p.pid))
            .collect()
    }
    /// The prefix's drive letters (`<prefix>/dosdevices/<x>:`) and where each leads. Empty when
    /// they cannot be read (then only `C:` is known).
    fn drive_links(&self, _prefix: &Path) -> Vec<(char, PathBuf)> {
        Vec::new()
    }
    /// Send SIGTERM (`kill` false) or SIGKILL (`kill` true) to one process, by its PID.
    fn signal(&self, _pid: u32, _kill: bool) {}
    /// Send SIGTERM or SIGKILL (`kill`) to process `pid`, only while it is still the one that
    /// started at `start_time` (checked right before the signal). Whether it was sent.
    fn signal_if(&self, _pid: u32, _start_time: u64, _kill: bool) -> bool {
        false
    }
    /// `path` with every link and `.`/`..` resolved; `None` when it does not exist.
    fn canonical(&self, path: &Path) -> Option<PathBuf> {
        std::fs::canonicalize(path).ok()
    }
    /// Steam's engine (STEAM-TRAY-1): make or reuse Steam's patched copy of the engine whose Wine
    /// is `stock`, only while the Steam prefix is not live (DEF-034). `prune`: also delete the
    /// older copies; only when nothing of the prefix is left. By default the stock engine.
    fn steam_engine_ensure(&self, stock: &Path, _prune: bool) -> EngineChoice {
        EngineChoice::stock(stock, "no-copy-on-this-machine")
    }
    /// Steam's engine, read only (processes of the prefix run): the copy when it is there.
    fn steam_engine_look(&self, stock: &Path) -> EngineChoice {
        EngineChoice::stock(stock, "no-copy-on-this-machine")
    }
    /// The Mac's list of windows (STEAM-STARTING-1): owner, layer, size and visibility, never a
    /// title; `None` when it cannot be read.
    fn windows(&self) -> Option<Vec<MacWindow>> {
        None
    }
    /// Whether process `pid` is a Dock app now.
    fn in_dock(&self, _pid: u32) -> bool {
        false
    }
    /// Add one of the app's own lines to `log` (`steam.log`, kept under its cap): never a value
    /// read from Steam.
    fn note(&self, log: &Path, line: &str) {
        self::log::cap(log, self::log::STEAM_CAP);
        self::log::line(log, line);
    }
}

#[cfg(target_os = "macos")]
/// The waits of the adapter (tech design 6.5); tests make them short.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub first_start: Duration,
    pub early_end: Duration,
    /// How often a wait looks at the processes.
    pub poll: Duration,
    pub install: Duration,
    pub windows10: Duration,
    pub shutdown_handoff: Duration,
    pub shutdown_steam: Duration,
    /// `wineserver -k` at quit (it only signals).
    pub shutdown_kill: Duration,
    pub shutdown_server: Duration,
    /// What is left after it, ended by force (DEF-034).
    pub shutdown_leftover: Duration,
    /// A start of Steam under way, before the first look (DEF-034).
    pub shutdown_start: Duration,
    pub remove_server: Duration,
}

#[cfg(target_os = "macos")]
impl Default for Timing {
    fn default() -> Self {
        Timing {
            first_start: limits::FIRST_START,
            early_end: limits::EARLY_END,
            poll: Duration::from_secs(2),
            install: limits::INSTALL,
            windows10: limits::WINDOWS10,
            shutdown_handoff: limits::SHUTDOWN_HANDOFF,
            // what the 35 s of ADR-008 leave for Steam's own end (limits::QUIT)
            shutdown_steam: limits::quit_steam_wait(),
            shutdown_kill: limits::SHUTDOWN_KILL,
            shutdown_server: limits::SHUTDOWN_SERVER,
            shutdown_leftover: limits::SHUTDOWN_LEFTOVER,
            shutdown_start: limits::SHUTDOWN_START,
            remove_server: limits::REMOVE_SERVER,
        }
    }
}

#[cfg(target_os = "macos")]
/// The Steam of this Mac: one setup in the app's data folder.
pub struct SteamAdapter {
    paths: Paths,
    sys: Arc<dyn SteamSys>,
    pins: Vec<String>,
    timing: Timing,
    /// A shutdown runs (the state is `stopping`).
    stopping: AtomicBool,
    /// Delete a removed setup before `remove` returns (tests), instead of on a thread.
    delete_now: bool,
    /// The tie of processes to the prefix, its verdicts kept between looks (ADR-011): one for
    /// the supervisor's probe, Play and Stop.
    tie: Arc<matching::Tie>,
    /// Play's clock and limits (tests make them fake and short).
    clock: Arc<dyn Clock>,
    play_limits: PlayLimits,
    /// The `steam.exe` the app started last, while it is followed (memory only).
    child: std::sync::Mutex<Option<SpawnedSteam>>,
    /// The last full look of the game being followed (clock time, processes): the supervisor's
    /// tick uses it instead of a look of its own (TA r9 test result ruling 1, L2).
    shared_look: SharedLook,
    /// One making of Steam's engine copy at a time (STEAM-TRAY-1, tech design 3.2).
    engine_lock: std::sync::Mutex<()>,
    /// One start of Steam at a time (DEF-034).
    starting: starting::Starting,
    /// What the last cold start did before the engine was chosen (DEF-034), until it is written
    /// to `steam.log`.
    cold_notes: std::sync::Mutex<Vec<String>>,
    /// Steam was last started on the patched copy (STEAM-STARTING-1). `false` also for a Steam
    /// that ran before the app did.
    on_copy: AtomicBool,
    /// The looks for Steam's window of one opening.
    opening_looks: std::sync::Mutex<window::OpeningLooks>,
    /// The `steam.exe` seen last: PID and start time.
    steam_known: std::sync::Mutex<Option<(u32, u64)>>,
}

#[cfg(target_os = "macos")]
/// A full look shared by the follow with the supervisor: when, and what it listed.
pub(crate) type SharedLook = Arc<std::sync::Mutex<Option<(Duration, Vec<ProcInfo>)>>>;

#[cfg(target_os = "macos")]
impl SteamAdapter {
    /// The real one.
    pub fn new(paths: Paths) -> SteamAdapter {
        let sys = Box::new(real::RealSys::new(paths.clone()));
        SteamAdapter::with_sys(paths, sys)
    }

    /// With another machine (tests).
    pub fn with_sys(paths: Paths, sys: Box<dyn SteamSys>) -> SteamAdapter {
        SteamAdapter::with_shared_sys(paths, Arc::from(sys))
    }

    /// With another machine the caller keeps a handle on (tests).
    pub fn with_shared_sys(paths: Paths, sys: Arc<dyn SteamSys>) -> SteamAdapter {
        SteamAdapter {
            paths,
            sys,
            pins: INSTALLER_PINS.iter().map(|s| s.to_string()).collect(),
            timing: Timing::default(),
            stopping: AtomicBool::new(false),
            delete_now: false,
            tie: Arc::new(matching::Tie::default()),
            clock: Arc::new(SystemClock::new()),
            play_limits: PlayLimits::default(),
            child: std::sync::Mutex::new(None),
            shared_look: SharedLook::default(),
            engine_lock: std::sync::Mutex::new(()),
            starting: starting::Starting::default(),
            cold_notes: std::sync::Mutex::new(Vec::new()),
            on_copy: AtomicBool::new(false),
            opening_looks: Default::default(),
            steam_known: Default::default(),
        }
    }

    /// Follow `child`, the `steam.exe` just started (`Steam(Silent)` or `Steam(Plain)` only); the
    /// one followed before is let go.
    pub(super) fn follow_child(&self, child: Box<dyn Spawned>) {
        let mut slot = self.child.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = slot.take() {
            old.child.detach();
        }
        *slot = Some(SpawnedSteam {
            child,
            start_time: None,
            exited: None,
        });
    }

    /// The `steam.exe` the app started, as `procs` (a look at this user's processes) shows it:
    /// alive with the same PID and start time, it is Steam whatever its command line.
    pub(crate) fn child_seen(&self, procs: &[ProcInfo]) -> ChildSeen {
        let mut slot = self.child.lock().unwrap_or_else(|e| e.into_inner());
        let Some(s) = slot.as_mut() else {
            return ChildSeen::None;
        };
        if let Some(code) = s.exited {
            return ChildSeen::Exited(code);
        }
        if let ChildNow::Exited(code) = s.child.try_wait() {
            s.exited = Some(code);
            return ChildSeen::Exited(code);
        }
        let pid = s.child.pid();
        if let Some(p) = procs.iter().find(|p| p.pid == pid) {
            match s.start_time {
                None => s.start_time = Some(p.start_time),
                Some(t) if t != p.start_time => {
                    s.exited = Some(None);
                    return ChildSeen::Exited(None);
                }
                Some(_) => {}
            }
        }
        ChildSeen::Running(pid)
    }

    /// Another clock for Play's waits (tests).
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> SteamAdapter {
        self.clock = clock;
        self
    }

    /// Other limits for Play (tests).
    pub fn with_limits(mut self, limits: PlayLimits) -> SteamAdapter {
        self.play_limits = limits;
        self
    }

    /// Other accepted installer hashes (tests: a fake installer).
    pub fn with_pins(mut self, pins: Vec<String>) -> SteamAdapter {
        self.pins = pins;
        self
    }

    pub fn with_timing(mut self, timing: Timing) -> SteamAdapter {
        self.timing = timing;
        self
    }

    /// Delete a removed setup at once (tests).
    pub fn deleting_now(mut self) -> SteamAdapter {
        self.delete_now = true;
        self
    }

    /// `<data>/native/steam`.
    pub fn dir(&self) -> PathBuf {
        self.paths.native_dir().join("steam")
    }

    pub fn prefix(&self) -> PathBuf {
        command::prefix_of(&self.paths)
    }

    pub fn state_file(&self) -> PathBuf {
        self.dir().join("state.json")
    }

    pub fn setup_log(&self) -> PathBuf {
        self.paths.logs_dir().join("steam-setup.log")
    }

    pub fn steam_log(&self) -> PathBuf {
        self.paths.logs_dir().join("steam.log")
    }

    /// Steam's install root in the prefix: the guard's folder rule is relative to it.
    pub(super) fn steam_root(&self) -> PathBuf {
        command::steam_dir(&self.prefix())
    }

    /// What `state.json` is. Its `version` is read on its own first: a file of another version,
    /// or one that cannot be read, is never rewritten (DATA-DICTIONARY 12.6).
    fn stored(&self) -> Stored {
        let file = self.state_file();
        match guard::read_text(&file, &self.steam_root()) {
            Some(text) => match SetupRecord::stored_version(&text) {
                Some(STATE_VERSION) => SetupRecord::parse(&text)
                    .map(Stored::Ours)
                    .unwrap_or(Stored::NotOurs),
                _ => Stored::NotOurs,
            },
            None if std::fs::symlink_metadata(&file).is_ok() => Stored::NotOurs,
            None => Stored::Missing,
        }
    }

    /// The record as the state rules take it: a file that is not this version's counts as a
    /// setup that is not complete.
    fn record(&self) -> Option<SetupRecord> {
        match self.stored() {
            Stored::Missing => None,
            Stored::Ours(r) => Some(r),
            Stored::NotOurs => {
                let mut r = SetupRecord::new(0);
                r.version = 0;
                Some(r)
            }
        }
    }
}

#[cfg(target_os = "macos")]
/// What `native/steam/state.json` is.
enum Stored {
    Missing,
    Ours(SetupRecord),
    /// Another version, or not readable as a record: left as it is.
    NotOurs,
}

#[cfg(target_os = "macos")]
impl SteamAdapter {
    /// Write `state.json` (to `.tmp`, then renamed: the app's usual atomic write).
    pub(super) fn write_record(&self, record: &SetupRecord) -> Result<(), String> {
        std::fs::create_dir_all(self.dir()).map_err(|e| e.to_string())?;
        let tmp = self.dir().join("state.json.tmp");
        std::fs::write(&tmp, record.to_text()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, self.state_file()).map_err(|e| e.to_string())
    }

    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

#[cfg(target_os = "macos")]
impl SteamHost for SteamAdapter {
    fn status(&self) -> SteamStatus {
        log::cap(&self.steam_log(), log::STEAM_CAP);
        let record = self.record();
        let probe = self.probe_for_status();
        let stopping = self.stopping.load(Ordering::SeqCst);
        SteamStatus {
            available: true,
            state: derive_state(record.as_ref(), &probe, stopping, None),
            // the use case counts the games it lists (`App::steam_status`, TD 7.1)
            games: 0,
        }
    }

    fn setup(
        &self,
        cancel: &AtomicBool,
        progress: &(dyn Fn(SetupStep, Option<u8>) + Sync),
    ) -> Result<SteamStatus, SteamIssue> {
        let noted = self.closings();
        let setup_log = self.setup_log();
        log::cap(&setup_log, log::SETUP_CAP);
        remove::sweep(&self.paths.native_dir(), self.delete_now);
        let refuse = |why: &str| {
            log::line(&setup_log, why);
            Err(SteamIssue::new(IssueKind::Other).with_log(setup_log.to_string_lossy()))
        };
        let mut record = match self.stored() {
            // a newer app's setup, or a file that cannot be read: never rewritten by this one
            Stored::NotOurs => {
                return refuse("state.json is of another version or cannot be read: left as it is")
            }
            Stored::Ours(r) => r,
            Stored::Missing => {
                let dir = self.dir();
                let real_dir = std::fs::symlink_metadata(&dir)
                    .map(|m| m.is_dir() && !m.file_type().is_symlink());
                let foreign = match real_dir {
                    Err(_) => false,
                    Ok(false) => true,
                    Ok(true) => remove::folder_kind(&dir) == remove::Folder::Foreign,
                };
                if foreign {
                    return refuse(
                        "a Steam folder that this app did not make is in the way: left as it is",
                    );
                }
                SetupRecord::new(Self::now())
            }
        };
        record.done = effective_done(&record.done, setup::has_registry(&self.prefix()));
        let plan = setup_plan(&record.done, WINETRICKS_VERBS);
        log::line(
            &setup_log,
            &format!("setting Steam up: {} steps", plan.len()),
        );
        // what a dead session left is cleared first (DEF-034); without the engine there is none
        if let Some(stock) = self.sys.engine_wine() {
            let stopped = || cancel.load(Ordering::SeqCst) || self.closed_since(noted);
            self.prepare_engine(&stock, &stopped);
        }
        let mut work = setup::Setup {
            a: self,
            record,
            cancel,
            noted,
            choice: None,
            stock: None,
        };
        let ran = run_plan(&plan, &mut work, cancel, progress);
        // written with the start of Steam, when the setup came that far
        self.write_cold_notes();
        match ran {
            Ok(()) => {
                log::line(&setup_log, "Steam is set up");
                Ok(self.status())
            }
            Err(e) => {
                log::line(&setup_log, &format!("stopped: {:?}", e.kind));
                Err(e)
            }
        }
    }

    fn open(&self) -> Result<(), SteamIssue> {
        self.open_steam().map(|_| ())
    }

    fn open_started(&self) -> Result<Started, SteamIssue> {
        self.open_steam()
    }

    fn space(&self) -> u64 {
        super::storage::size_of(&self.dir())
    }

    fn remove(&self) -> Result<u64, SteamIssue> {
        let native = self.paths.native_dir();
        let dir = self.dir();
        let refuse = |e: String| {
            log::line(
                &self.steam_log(),
                &format!("Steam could not be removed: {e}"),
            );
            SteamIssue::new(IssueKind::Other)
        };
        remove::check_removable(&native, &dir).map_err(refuse)?;
        self.shut_down(self.timing.remove_server);
        remove::check_removable(&native, &dir).map_err(refuse)?;
        let freed = self.space();
        let aside = remove::set_aside(&native, &dir, Self::now()).map_err(refuse)?;
        log::line(&self.steam_log(), "Steam was removed");
        remove::delete(aside, self.delete_now);
        // Steam's engine copy goes with it (STEAM-TRAY-1, tech design 3.4)
        if let Err(e) = engine_copy::remove(&self.paths, Self::now(), self.delete_now) {
            log::line(
                &self.steam_log(),
                &format!("Steam's engine copy was left as it is: {e}"),
            );
        }
        remove::sweep(&native, self.delete_now);
        Ok(freed)
    }

    fn shutdown(&self) {
        self.shut_down(self.timing.shutdown_server);
    }

    fn has_processes(&self) -> bool {
        // a start under way may run a Wine command before anything of the prefix is listed
        self.start_under_way() || self.probe().any
    }

    fn games(&self) -> Vec<vuretro_core::steam_library::SteamGame> {
        library::read_games(&self.prefix(), library::hidden_ids())
    }

    fn games_stamp(&self) -> Option<(u64, usize)> {
        library::games_stamp(&self.prefix())
    }

    fn uninstall(&self, app_id: u32) -> Result<(), SteamIssue> {
        // whether Steam lists the app is the use case's check (TA review S2): one read
        self.uninstall_game(app_id).map(|_| ())
    }

    fn uninstall_started(&self, app_id: u32) -> Result<Started, SteamIssue> {
        self.uninstall_game(app_id)
    }

    fn window_look(&self, ask: &WindowAsk) -> WindowLook {
        self.look_for_opening(ask)
    }

    fn steam_alive(&self) -> bool {
        self.known_steam_runs()
    }

    fn steam_there(&self) -> bool {
        self.steam_among(&self.sys.processes())
    }

    fn log_path(&self) -> Option<String> {
        let log = self.steam_log();
        log.is_file().then(|| log.to_string_lossy().into_owned())
    }

    fn signed_in(&self) -> Option<bool> {
        let wine = self.prefix_wine()?.wine;
        self.ask_signed_in(&wine)
    }

    fn launch(
        &self,
        game: &vuretro_core::steam_library::SteamGame,
        stop: &AtomicBool,
        log: &dyn Fn(&str),
    ) -> Result<Box<dyn vuretro_core::ports::GameProcess>, SteamIssue> {
        self.play(game, stop, log, &|_| {})
    }

    fn launch_started(
        &self,
        game: &vuretro_core::steam_library::SteamGame,
        stop: &AtomicBool,
        log: &dyn Fn(&str),
        started: &dyn Fn(Started),
    ) -> Result<Box<dyn vuretro_core::ports::GameProcess>, SteamIssue> {
        self.play(game, stop, log, started)
    }
}
