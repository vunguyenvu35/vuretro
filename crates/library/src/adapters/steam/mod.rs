//! Steam, the Windows client under Wine, in one shared setup at `<data>/native/steam/` (STEAM-1
//! slice 1; ADR-008, ADR-009; tech design sections 2-4). This adapter does everything that
//! touches the disk, Wine or the network for Steam; the rules are in `vuretro_core::steam`.
//!
//! Everything that touches the machine goes through `SteamSys`, so the rest is tested with fakes:
//! no test starts Wine, Steam or the installer, or downloads anything.
//!
//! Steam's credential and token files are never opened (REQ-STEAM-08): the only files read are
//! `state.json` and `system.reg`, through `guard`, which refuses the others by name.

mod client;
pub mod command;
mod guard;
mod probe;
mod real;
mod remove;
mod setup;
#[cfg(test)]
mod tests;

use command::Built;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use vuretro_core::paths::Paths;
use vuretro_core::ports::SteamHost;
use vuretro_core::steam::{limits, SetupRecord, SetupStep, SteamIssue, SteamStatus};

/// Where Valve's installer is fetched from (ADR-009); the only Valve URL in the code.
pub const INSTALLER_URL: &str =
    "https://cdn.cloudflare.steamstatic.com/client/installer/SteamSetup.exe";
/// The most the installer may weigh (ADR-009).
pub const INSTALLER_MAX: u64 = 8 << 20;
/// The SHA-256 values of `SteamSetup.exe` that may run (ADR-009 "Pins"). A new value is added only
/// after its Valve Corp. signature was checked off-line.
pub const INSTALLER_PINS: &[&str] =
    &["7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb"];

/// One process of the machine, as the probe needs it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProcInfo {
    pub pid: u32,
    /// Its command line, one argument each.
    pub cmd: Vec<String>,
    /// Its environment, `NAME=value` each (empty when it cannot be read).
    pub environ: Vec<String>,
}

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
    fn fetch_engine(&self, log: &dyn Fn(&str)) -> Result<PathBuf, String>;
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
    fn fetch(&self, url: &str, max: u64) -> Result<Vec<u8>, String>;
    /// Run a command and wait for it, at most `limit`; its output is added to `log`.
    fn run(&self, cmd: &Built, limit: Duration, log: &Path) -> Result<(), String>;
    /// Start a command and do not wait (Steam itself); its output is added to `log`.
    fn spawn(&self, cmd: &Built, log: &Path) -> Result<(), String>;
}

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
    pub shutdown_server: Duration,
    pub remove_server: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Timing {
            first_start: limits::FIRST_START,
            early_end: limits::EARLY_END,
            poll: Duration::from_secs(2),
            install: limits::INSTALL,
            windows10: limits::WINDOWS10,
            shutdown_handoff: limits::SHUTDOWN_HANDOFF,
            shutdown_steam: limits::SHUTDOWN_STEAM,
            shutdown_server: limits::SHUTDOWN_SERVER,
            remove_server: limits::REMOVE_SERVER,
        }
    }
}

/// The Steam of this Mac: one setup in the app's data folder.
pub struct SteamAdapter {
    paths: Paths,
    sys: Box<dyn SteamSys>,
    pins: Vec<String>,
    timing: Timing,
    /// A shutdown runs (the state is `stopping`).
    stopping: AtomicBool,
    /// Delete a removed setup before `remove` returns (tests), instead of on a thread.
    delete_now: bool,
}

impl SteamAdapter {
    /// The real one.
    pub fn new(paths: Paths) -> SteamAdapter {
        SteamAdapter::with_sys(paths, Box::new(real::RealSys::new()))
    }

    /// With another machine (tests).
    pub fn with_sys(paths: Paths, sys: Box<dyn SteamSys>) -> SteamAdapter {
        SteamAdapter {
            paths,
            sys,
            pins: INSTALLER_PINS.iter().map(|s| s.to_string()).collect(),
            timing: Timing::default(),
            stopping: AtomicBool::new(false),
            delete_now: false,
        }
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

    /// What `state.json` says; `None` when it is missing or not a record.
    fn record(&self) -> Option<SetupRecord> {
        guard::read_text(&self.state_file()).and_then(|t| SetupRecord::parse(&t))
    }
}

impl SteamHost for SteamAdapter {
    fn status(&self) -> SteamStatus {
        todo!()
    }

    fn setup(
        &self,
        cancel: &AtomicBool,
        progress: &(dyn Fn(SetupStep, Option<u8>) + Sync),
    ) -> Result<SteamStatus, SteamIssue> {
        let _ = (cancel, progress);
        todo!()
    }

    fn open(&self) -> Result<(), SteamIssue> {
        todo!()
    }

    fn space(&self) -> u64 {
        todo!()
    }

    fn remove(&self) -> Result<u64, SteamIssue> {
        todo!()
    }

    fn shutdown(&self) {
        todo!()
    }

    fn has_processes(&self) -> bool {
        todo!()
    }
}
