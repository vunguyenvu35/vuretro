//! Which processes belong to the Steam prefix, and what each one is (tech design 4.2). Two ways
//! to tell the prefix's processes, behind `ProcessMatch`, because G-1 B2 has not shown yet
//! whether `WINEPREFIX` can be read from a Wine process's environment on macOS:
//! - `EnvPrefix` (primary): the environment holds `WINEPREFIX=<steam prefix>`;
//! - `ServerCommandLine` (fallback): the prefix's own `wineserver` runs (its command line holds
//!   the prefix path, as `copies_in_use` reads it today), and every process is then classified by
//!   its command line only. Weaker: another Wine Steam could look the same by its Windows path.
//!
//! The program is read in both forms, the Windows one (`C:\Program Files (x86)\...`) and the Unix
//! one (`<prefix>/drive_c/...`), without regard to case.

use std::path::Path;

/// One process of the machine, as the probe needs it (SEAM: slice 1's `ProcInfo`, the same
/// fields).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProcInfo {
    pub pid: u32,
    /// Its command line, one argument each.
    pub cmd: Vec<String>,
    /// Its environment, `NAME=value` each (empty when it cannot be read).
    pub environ: Vec<String>,
}

/// What a process of the Steam prefix is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `steam.exe`, the client.
    Steam,
    /// `steamwebhelper.exe`, Steam's UI.
    Helper,
    /// A program under the game's install folder.
    Game,
    Other,
}

/// Picks the processes of the Steam prefix out of all of this user's.
pub trait ProcessMatch: Send + Sync {
    fn of_prefix<'a>(&self, procs: &'a [ProcInfo], prefix: &Path) -> Vec<&'a ProcInfo>;
}

/// `WINEPREFIX=<prefix>` in the environment (primary, tech design 4.2 step 1).
pub struct EnvPrefix;

impl ProcessMatch for EnvPrefix {
    fn of_prefix<'a>(&self, procs: &'a [ProcInfo], prefix: &Path) -> Vec<&'a ProcInfo> {
        let _ = (procs, prefix);
        todo!()
    }
}

/// The prefix's `wineserver` runs: then every process is judged by its command line (fallback).
pub struct ServerCommandLine;

impl ProcessMatch for ServerCommandLine {
    fn of_prefix<'a>(&self, procs: &'a [ProcInfo], prefix: &Path) -> Vec<&'a ProcInfo> {
        let _ = (procs, prefix);
        todo!()
    }
}

/// What `p` is, for the Steam prefix at `prefix` and the game installed at `install_dir` (a Mac
/// path inside the prefix's `drive_c`).
pub fn classify(p: &ProcInfo, prefix: &Path, install_dir: &Path) -> Kind {
    let _ = (p, prefix, install_dir);
    todo!()
}
