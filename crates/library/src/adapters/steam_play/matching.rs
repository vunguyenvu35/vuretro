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
        let want = trimmed(&prefix.to_string_lossy());
        procs
            .iter()
            .filter(|p| {
                p.environ.iter().any(|e| {
                    e.strip_prefix("WINEPREFIX=")
                        .is_some_and(|v| trimmed(v) == want)
                })
            })
            .collect()
    }
}

/// A path without its trailing `/`.
fn trimmed(path: &str) -> String {
    path.trim_end_matches('/').to_string()
}

/// The prefix's `wineserver` runs: then every process is judged by its command line (fallback).
pub struct ServerCommandLine;

impl ProcessMatch for ServerCommandLine {
    fn of_prefix<'a>(&self, procs: &'a [ProcInfo], prefix: &Path) -> Vec<&'a ProcInfo> {
        let want = trimmed(&prefix.to_string_lossy());
        // the prefix's path in an argument, followed by its end or a `/`
        let ours = |arg: &str| {
            arg.match_indices(want.as_str())
                .any(|(at, _)| matches!(arg[at + want.len()..].chars().next(), None | Some('/')))
        };
        let server = procs.iter().any(|p| {
            p.cmd.first().is_some_and(|c| file_name(c) == "wineserver")
                && p.cmd.iter().any(|a| ours(a))
        });
        if server {
            procs.iter().collect()
        } else {
            Vec::new()
        }
    }
}

/// The last part of a path in either form, lower case.
fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}

/// What `p` is, for the Steam prefix at `prefix` and the game installed at `install_dir` (a Mac
/// path inside the prefix's `drive_c`).
pub fn classify(p: &ProcInfo, prefix: &Path, install_dir: &Path) -> Kind {
    let Some(program) = program_of(&p.cmd) else {
        return Kind::Other;
    };
    if under(&program, install_dir, prefix) {
        return Kind::Game;
    }
    match file_name(&program).as_str() {
        "steam.exe" => Kind::Steam,
        "steamwebhelper.exe" => Kind::Helper,
        _ => Kind::Other,
    }
}

/// The Windows program a process runs: its first argument, or the second when the first is a
/// Wine loader (`wine`, `wine64`, `wine64-preloader`...).
fn program_of(cmd: &[String]) -> Option<String> {
    let first = cmd.first()?;
    if file_name(first).starts_with("wine") {
        return cmd.get(1).cloned();
    }
    Some(first.clone())
}

/// Whether `program` (either form) is inside `dir`, a Mac path inside the prefix's `drive_c`.
fn under(program: &str, dir: &Path, prefix: &Path) -> bool {
    let program = program.to_lowercase();
    let unix = format!("{}/", trimmed(&dir.to_string_lossy()).to_lowercase());
    if program.starts_with(&unix) {
        return true;
    }
    // the Windows form: <prefix>/drive_c/<rest> is C:\<rest>
    let drive_c = prefix.join("drive_c");
    let Ok(rest) = dir.strip_prefix(&drive_c) else {
        return false;
    };
    let windows = format!(
        "c:\\{}\\",
        rest.to_string_lossy().replace('/', "\\").to_lowercase()
    );
    program.replace('/', "\\").starts_with(&windows)
}
