//! Which processes belong to the Steam prefix, and what each one is (ADR-011 T1; tech design
//! "Revision 2026-12-22 (G-1 B2)"). On Sikarugir no Wine process shows its environment and every
//! command line is in Windows form (G-1), so:
//! - **candidates** are this user's processes whose first argument is a Windows-form path
//!   (`X:\`, maybe after a `"`): Wine programs only; `wineserver` and Mac programs never are;
//! - a candidate is **ours** when it holds our prefix's Wine server directory open
//!   (`.wine-<uid>/server-<dev hex>-<ino hex>`, two path components in a row), read from its open
//!   descriptors; anything that cannot be read is not ours (fail closed);
//! - it is then **classified by its program only** (the first argument up to its `.exe`),
//!   without regard to case: `steam.exe`, `steamwebhelper.exe`, the game (under the install
//!   folder in one of its Windows forms), or other.
//!
//! A Windows path alone is the same in every prefix, so it never makes a process ours. The
//! supervisor's probe (`probe`), Play and Stop all use this one rule.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

/// One process of the machine, as the probe needs it. No environment is read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProcInfo {
    pub pid: u32,
    /// Its command line as the system gives it: split, or the whole Windows line as one string.
    pub cmd: Vec<String>,
    /// When it started (seconds since the epoch): with the PID, which process it is.
    pub start_time: u64,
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

/// A Wine program: its first argument is a Windows-form path (`X:\`, maybe after a `"`).
pub fn is_candidate(cmd: &[String]) -> bool {
    let Some(first) = cmd.first() else {
        return false;
    };
    let b = first.trim_start_matches('"').as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\'
}

/// The program of a Wine process: its first argument up to and including the first `.exe` (any
/// case) followed by the end, a space or a `"`, without a leading `"`. Works on split arguments
/// and on the whole Windows command line given as one string.
pub fn program_of(cmd: &[String]) -> Option<String> {
    let first = cmd.first()?.trim_start_matches('"');
    let lower = first.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(".exe") {
        let end = from + at + 4;
        if matches!(lower.as_bytes().get(end), None | Some(b' ') | Some(b'"')) {
            return Some(first[..end].to_string());
        }
        from = end;
    }
    None
}

/// The Wine server directory of a prefix: `.wine-<uid>` / `server-<st_dev hex>-<st_ino hex>`
/// (Wine's naming, lower case and no leading zeros, as `%llx`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerDir {
    uid_dir: String,
    server: String,
}

impl ServerDir {
    pub fn new(uid: u32, dev: u64, ino: u64) -> ServerDir {
        ServerDir {
            uid_dir: format!(".wine-{uid}"),
            server: format!("server-{dev:x}-{ino:x}"),
        }
    }

    pub fn uid_dir(&self) -> &str {
        &self.uid_dir
    }

    pub fn server(&self) -> &str {
        &self.server
    }

    /// Whether one of `paths` lies in this directory: the two components one after the other,
    /// wherever the base folder is (`/tmp` or `/private/tmp`).
    pub fn held_by(&self, paths: &[PathBuf]) -> bool {
        paths.iter().any(|path| {
            let parts: Vec<_> = path
                .components()
                .filter_map(|c| match c {
                    Component::Normal(n) => Some(n),
                    _ => None,
                })
                .collect();
            parts
                .windows(2)
                .any(|w| w[0] == self.uid_dir.as_str() && w[1] == self.server.as_str())
        })
    }
}

/// The bounds of the mapped-region pass, per process (tech design G-1 B2 item 2).
pub const REGION_MAX_CALLS: u32 = 4096;
pub const REGION_MAX_TIME: std::time::Duration = std::time::Duration::from_millis(10);

/// How a walk over a process's file-backed memory regions ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkEnd {
    /// A region's file lies in the server directory.
    Hit,
    /// Every region was looked at (the walk reached the end of the address space).
    Ended,
    /// Stopped after `REGION_MAX_CALLS` calls.
    CallBound,
    /// Stopped after `REGION_MAX_TIME`.
    TimeBound,
    /// A call failed (gone, not readable, or a broken answer).
    Failed,
}

/// What the region pass did, for the `steam.log` line (numbers only).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegionStats {
    /// Processes walked.
    pub walks: u32,
    /// Tied by a mapping.
    pub hits: u32,
    pub call_bound: u32,
    pub time_bound: u32,
    /// Walks that failed, or reached the end without a hit.
    pub failed: u32,
}

/// A "not ours" verdict is kept only for a process that has run this long: a Wine process may not
/// hold its server's files in its first moments.
const SETTLED_SECS: u64 = 5;

/// The tie of processes to the prefix, with its verdicts kept per (PID, start time, server name).
#[derive(Default)]
pub struct Tie {
    verdicts: Mutex<HashMap<u32, (u64, String, bool)>>,
    regions: Mutex<RegionStats>,
}

/// A region walk that never runs (descriptors only).
fn no_regions(_pid: u32, _hit: &dyn Fn(&Path) -> bool) -> WalkEnd {
    WalkEnd::Failed
}

/// Walks `pid`'s mapped regions; `hit` says whether a region's path ties it.
pub type RegionWalk<'a> = dyn Fn(u32, &dyn Fn(&Path) -> bool) -> WalkEnd + 'a;

impl Tie {
    /// The candidates of `procs` that hold `server` open, by their descriptors only.
    pub fn ours<'a>(
        &self,
        procs: &'a [ProcInfo],
        server: Option<&ServerDir>,
        descriptors: &dyn Fn(u32) -> Option<Vec<PathBuf>>,
        full: bool,
        now: u64,
    ) -> Vec<&'a ProcInfo> {
        self.ours_with_regions(procs, server, descriptors, &no_regions, full, now)
    }

    /// The candidates of `procs` that hold `server` open. `descriptors(pid)` gives the paths a
    /// process holds open (`None`: they cannot be read). A candidate they do not tie, and that
    /// has no verdict yet, is walked through its mapped regions (`regions`, bounded, stops at the
    /// first hit; only a `Hit` ties it). No `server` (the prefix cannot be read): nothing is ours.
    /// `full`: `procs` is the whole list, so verdicts of PIDs not in it are dropped. `now`: seconds
    /// since the epoch.
    pub fn ours_with_regions<'a>(
        &self,
        procs: &'a [ProcInfo],
        server: Option<&ServerDir>,
        descriptors: &dyn Fn(u32) -> Option<Vec<PathBuf>>,
        regions: &RegionWalk<'_>,
        full: bool,
        now: u64,
    ) -> Vec<&'a ProcInfo> {
        let Some(server) = server else {
            return Vec::new();
        };
        let mut verdicts = self.verdicts.lock().unwrap_or_else(|e| e.into_inner());
        if full {
            verdicts.retain(|pid, _| procs.iter().any(|p| p.pid == *pid));
        }
        let hit = |path: &Path| server.held_by(&[path.to_path_buf()]);
        procs
            .iter()
            .filter(|p| is_candidate(&p.cmd))
            .filter(|p| {
                if let Some((start, name, ours)) = verdicts.get(&p.pid) {
                    if *start == p.start_time && name == server.server() {
                        return *ours;
                    }
                }
                let mut ours = descriptors(p.pid).is_some_and(|paths| server.held_by(&paths));
                if !ours {
                    ours = self.walk(p.pid, regions, &hit);
                }
                if ours || now.saturating_sub(p.start_time) >= SETTLED_SECS {
                    verdicts.insert(p.pid, (p.start_time, server.server().to_string(), ours));
                } else {
                    verdicts.remove(&p.pid);
                }
                ours
            })
            .collect()
    }

    /// One region walk, counted.
    fn walk(&self, pid: u32, regions: &RegionWalk<'_>, hit: &dyn Fn(&Path) -> bool) -> bool {
        let end = regions(pid, hit);
        let mut stats = self.regions.lock().unwrap_or_else(|e| e.into_inner());
        stats.walks += 1;
        match end {
            WalkEnd::Hit => stats.hits += 1,
            WalkEnd::CallBound => stats.call_bound += 1,
            WalkEnd::TimeBound => stats.time_bound += 1,
            WalkEnd::Ended | WalkEnd::Failed => stats.failed += 1,
        }
        end == WalkEnd::Hit
    }

    /// What the region pass has done so far.
    pub fn region_stats(&self) -> RegionStats {
        *self.regions.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The drive letters of the prefix that lead inside it, each with its folder as a path under the
/// prefix (`c` is `<prefix>/drive_c`). A Windows path `X:\rest` names `<root of X>/rest`. Drives
/// that lead out of the prefix are never listed (DEF-STEAM3-02; the same rule as slice 2's
/// libraries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drives(Vec<(char, std::path::PathBuf)>);

impl Drives {
    /// These drives (letter, folder under `prefix`); `c` is added when missing, and a folder that
    /// is not under `prefix` is dropped.
    pub fn new(prefix: &Path, drives: Vec<(char, std::path::PathBuf)>) -> Drives {
        let mut list: Vec<(char, std::path::PathBuf)> = drives
            .into_iter()
            .map(|(l, root)| (l.to_ascii_lowercase(), root))
            .filter(|(l, root)| {
                l.is_ascii_alphabetic() && root.starts_with(prefix) && root != prefix
            })
            .collect();
        if !list.iter().any(|(l, _)| *l == 'c') {
            list.push(('c', prefix.join("drive_c")));
        }
        Drives(list)
    }

    /// Only `C:` as `<prefix>/drive_c`.
    pub fn c_only(prefix: &Path) -> Drives {
        Drives::new(prefix, Vec::new())
    }

    /// Every Windows form of the folder `dir` (`x:\rest\`, lower case).
    fn windows_forms(&self, dir: &Path) -> Vec<String> {
        self.0
            .iter()
            .filter_map(|(letter, root)| {
                let rest = dir.strip_prefix(root).ok()?;
                if rest.as_os_str().is_empty() {
                    return None;
                }
                Some(format!(
                    "{letter}:\\{}\\",
                    rest.to_string_lossy().replace('/', "\\").to_lowercase()
                ))
            })
            .collect()
    }
}

/// What `p` (a process of the Steam prefix) is, from its program only, for the game installed at
/// `install_dir` (a Mac path inside the prefix). Steam and its UI are told by name first, so they
/// are never the game (DEF-STEAM3-01). Without a game (`None`: the probe of Steam alone) nothing
/// is the game (TA conformance slice 3, M1).
pub fn classify(p: &ProcInfo, drives: &Drives, install_dir: Option<&Path>) -> Kind {
    let Some(program) = program_of(&p.cmd) else {
        return Kind::Other;
    };
    match file_name(&program).as_str() {
        "steam.exe" => return Kind::Steam,
        "steamwebhelper.exe" => return Kind::Helper,
        _ => {}
    }
    if install_dir.is_some_and(|dir| under(&program, dir, drives)) {
        return Kind::Game;
    }
    Kind::Other
}

/// The last part of a Windows path, lower case (Windows takes `/` as a separator too).
fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}

/// Whether the Windows program `program` is inside `dir` in one of its Windows forms.
fn under(program: &str, dir: &Path, drives: &Drives) -> bool {
    let program = program.to_lowercase();
    drives
        .windows_forms(dir)
        .iter()
        .any(|w| program.starts_with(w))
}
