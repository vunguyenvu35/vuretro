//! The look at Wine's processes, for every prefix (ADR-011): which processes run (`real`), which
//! hold a prefix's Wine server folder open or mapped (`matching`, read by `tie_macos`), whether
//! that prefix's server runs and which are its services (`prefix`), and which programs keep a game's
//! session open (`class`), and which of the Mac's apps are a prefix's (`apps`). Nothing here starts a process. macOS only.
//!
//! Everything that touches the machine goes through `ProcSys`, so its users are tested with fakes.

pub mod apps;
pub mod class;
pub mod matching;
pub mod prefix;
pub mod real;
#[cfg(test)]
pub(crate) mod tests;
pub mod tie_macos;
pub mod windows_macos;

pub use matching::{ProcInfo, ServerDir, WalkEnd, WalkStep};
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows_macos::MacWindow;

/// What a look at the processes needs from the machine; but for `processes`, the bodies are those
/// of a machine that cannot tell. The real one is `real::RealProcs`.
pub trait ProcSys: Send + Sync {
    /// The processes of this user.
    fn processes(&self) -> Vec<ProcInfo>;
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
    /// The processor time (user and system) that process `pid`, still the one that started at
    /// `start_time`, has used. `None`: it cannot be read.
    fn cpu_time(&self, _pid: u32, _start_time: u64) -> Option<Duration> {
        None
    }
    /// The Mac's list of windows: owner, layer, size and visibility, never a title. `None`: it
    /// cannot be read.
    fn mac_windows(&self) -> Option<Vec<MacWindow>> {
        None
    }
    /// Send SIGTERM or SIGKILL (`kill`) to process `pid`, only while it is still the one that
    /// started at `start_time` (checked right before the signal). Whether it was sent.
    fn signal_if(&self, _pid: u32, _start_time: u64, _kill: bool) -> bool {
        false
    }
}
