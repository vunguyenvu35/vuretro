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
use std::time::Duration;

/// One process of the machine, as the probe needs it. No environment is read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProcInfo {
    pub pid: u32,
    /// Its command line as the system gives it: split, or the whole Windows line as one string.
    pub cmd: Vec<String>,
    /// When it started (seconds since the epoch): with the PID, which process it is.
    pub start_time: u64,
    /// Whether its short name is one of Wine's loaders. Read for games only: always false in a look
    /// for Steam.
    pub wine: bool,
}

/// Which processes a look takes for Wine's (tech design PC-HANDOFF-1, section 3). The owner of a look
/// hands it in once; without one it is Steam's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Rule {
    /// The first argument is a Windows path; arguments that said something are never read again.
    #[default]
    Steam,
    /// Also a process with the short name of a Wine loader, whatever its arguments say (a game can
    /// show `game.exe`); the arguments of a young process are read again at every look.
    Games,
}

/// The process table a look reads (sysinfo's on the real machine): a command line is read when
/// a process is first seen, and again only when asked (TA r9 test result ruling 4).
pub trait ProcTable {
    /// Every process now; a command line is read only for a process not seen before.
    fn refresh_all(&mut self);
    /// Read the command lines of `pids` again.
    fn reread(&mut self, pids: &[u32]);
    /// The processes kept (this user's), as the table holds them.
    fn list(&self) -> Vec<ProcInfo>;
}

/// The young processes whose command line did not tell what they are (empty, or Wine's own loader):
/// read again at the next look, until they are 5 s old or tell (ruling 4).
#[derive(Debug, Default)]
pub struct ArgvRecheck {
    pending: Vec<u32>,
    rule: Rule,
}

impl ArgvRecheck {
    pub fn new(rule: Rule) -> ArgvRecheck {
        ArgvRecheck {
            pending: Vec::new(),
            rule,
        }
    }

    /// Whether the arguments of `p` are to be read again at the next look. For games every young
    /// process: it can show its parent's arguments for a moment (RULE-WINE-82), so the last read
    /// comes after its first 5 s.
    fn asks_again(&self, p: &ProcInfo, now: u64) -> bool {
        now.saturating_sub(p.start_time) < SETTLED_SECS
            && (self.rule == Rule::Games || needs_reread(&p.cmd))
    }

    /// The young of `procs`, read by a look at some processes only, are read again too.
    pub fn add(&mut self, procs: &[ProcInfo], now: u64) {
        for p in procs {
            if self.asks_again(p, now) && !self.pending.contains(&p.pid) {
                self.pending.push(p.pid);
            }
        }
    }
}

/// The names of Wine's loader.
pub(super) const LOADERS: [&str; 4] = ["wine", "wine64", "wine-preloader", "wine64-preloader"];

/// Whether a command line says nothing yet: empty, or the name of Wine's loader (`wine`,
/// `wine64`, `wine-preloader`, `wine64-preloader`) or of `start.exe`, before Wine rewrites it.
pub fn needs_reread(cmd: &[String]) -> bool {
    let Some(first) = cmd.first() else {
        return true;
    };
    let name = file_name(first.trim_start_matches('"'));
    let name = name.split(' ').next().unwrap_or_default();
    name.is_empty() || name == "start.exe" || LOADERS.contains(&name)
}

/// One look at `table`: the young unrecognised processes of the last look are read again first,
/// then every process. `now`: seconds since the epoch.
pub fn look(table: &mut dyn ProcTable, recheck: &mut ArgvRecheck, now: u64) -> Vec<ProcInfo> {
    if !recheck.pending.is_empty() {
        table.reread(&recheck.pending);
    }
    table.refresh_all();
    let procs = table.list();
    recheck.pending = procs
        .iter()
        .filter(|p| recheck.asks_again(p, now))
        .map(|p| p.pid)
        .collect();
    procs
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

impl Rule {
    /// Whether `p` is looked at: the tie alone then decides whether it is the prefix's.
    pub fn takes(self, p: &ProcInfo) -> bool {
        (self == Rule::Games && p.wine) || is_candidate(&p.cmd)
    }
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

/// The most region calls one process is ever given, over all its walks (revision 2026-12-23,
/// ruling 1): past it, it is not ours and is walked no more.
pub const REGION_LIFETIME_CALLS: u32 = 65_536;
/// The region-walk time of one probe, over all the processes it walks (ruling 2).
pub const WALK_BUDGET: Duration = Duration::from_millis(6);

/// How one step of a walk over a process's file-backed memory regions ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkEnd {
    /// A region's file lies in the server directory.
    Hit,
    /// Every region was looked at (the walk reached the end of the address space).
    Ended,
    /// Stopped after the calls it was given.
    CallBound,
    /// Stopped after the time it was given: it goes on from its cursor at the next probe.
    TimeBound,
    /// A call failed (gone, not readable, or a broken answer).
    Failed,
}

/// One step of a region walk: how it ended, where the next step starts (the first address not
/// looked at), the calls it made and the time it took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkStep {
    pub end: WalkEnd,
    pub next: u64,
    pub calls: u32,
    pub spent: Duration,
}

impl WalkStep {
    /// A walk that could not be made.
    pub fn failed(from: u64) -> WalkStep {
        WalkStep {
            end: WalkEnd::Failed,
            next: from,
            calls: 0,
            spent: Duration::ZERO,
        }
    }
}

/// What the region pass did, for the `steam.log` lines (numbers only).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegionStats {
    /// The Wine programs of the last look.
    pub processes: u32,
    /// Walk steps made.
    pub walks: u32,
    /// Steps that tied a process by a mapping.
    pub hits: u32,
    /// Steps that ran out of the probe's budget: the walk goes on from its cursor.
    pub partial: u32,
    /// Steps that ended without a hit (the whole space, a failed call, or the lifetime cap).
    pub not_tied: u32,
}

impl RegionStats {
    /// What was done since `before` (the processes of the last look stay as they are).
    pub fn since(&self, before: &RegionStats) -> RegionStats {
        RegionStats {
            processes: self.processes,
            walks: self.walks.saturating_sub(before.walks),
            hits: self.hits.saturating_sub(before.hits),
            partial: self.partial.saturating_sub(before.partial),
            not_tied: self.not_tied.saturating_sub(before.not_tied),
        }
    }
}

/// A "not ours" verdict is kept only for a process that has run this long: a Wine process may not
/// hold its server's files in its first moments.
const SETTLED_SECS: u64 = 5;

/// What is known of one process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Ours,
    NotOurs,
    /// Walked in part: the next step starts at `cursor`; `calls` made so far.
    Walking {
        cursor: u64,
        calls: u32,
    },
}

/// The tie of processes to the prefix, with what is known of each kept per (PID, start time,
/// server name).
#[derive(Default)]
pub struct Tie {
    rule: Rule,
    verdicts: Mutex<HashMap<u32, (u64, String, Verdict)>>,
    regions: Mutex<RegionStats>,
}

/// Walks `pid`'s mapped regions from address `from`, with at most `max_calls` calls and `budget`
/// of time; `hit` says whether a region's path ties it.
pub type RegionWalk<'a> = dyn Fn(u32, u64, u32, Duration, &dyn Fn(&Path) -> bool) -> WalkStep + 'a;

/// A region walk that never runs (descriptors only).
fn no_regions(
    _pid: u32,
    from: u64,
    _max: u32,
    _budget: Duration,
    _hit: &dyn Fn(&Path) -> bool,
) -> WalkStep {
    WalkStep::failed(from)
}

/// How a look walks regions (revision 2026-12-23, ruling 2): `kind` tells what each Wine program
/// is by its program path (no tie needed); Steam is walked first, then the game being followed,
/// then Steam's UI; "other" only when `others` (the probe's `any`) and none of those is tied.
/// `budget` is shared by every walk of the look.
pub struct Walks<'a> {
    pub regions: &'a RegionWalk<'a>,
    pub kind: &'a dyn Fn(&ProcInfo) -> Kind,
    pub others: bool,
    pub budget: Duration,
}

/// The walk order of a kind.
fn order(kind: Kind) -> u8 {
    match kind {
        Kind::Steam => 0,
        Kind::Game => 1,
        Kind::Helper => 2,
        Kind::Other => 3,
    }
}

impl Tie {
    pub fn new(rule: Rule) -> Tie {
        Tie {
            rule,
            ..Tie::default()
        }
    }

    /// The candidates of `procs` that hold `server` open, by their descriptors only (every one of
    /// them is looked at).
    pub fn ours<'a>(
        &self,
        procs: &'a [ProcInfo],
        server: Option<&ServerDir>,
        descriptors: &dyn Fn(u32) -> Option<Vec<PathBuf>>,
        full: bool,
        now: u64,
    ) -> Vec<&'a ProcInfo> {
        let walks = Walks {
            regions: &no_regions,
            kind: &|_| Kind::Steam,
            others: false,
            budget: Duration::MAX,
        };
        self.ours_with_regions(procs, server, descriptors, &walks, full, now)
    }

    /// The candidates of `procs` that hold `server` open. `descriptors(pid)` gives the paths a
    /// process holds open (`None`: they cannot be read). A candidate they do not tie, and that
    /// is not settled yet, is walked through its mapped regions in the order and within the
    /// budget of `walks`, from where its last walk stopped; only a hit ties it. "Not ours" is
    /// kept only after a whole walk, a failed call or the lifetime cap, and only for a process
    /// at least 5 s old; a walk cut by the budget is never a verdict. No `server` (the prefix
    /// cannot be read): nothing is ours. `full`: `procs` is the whole list, so what is known of
    /// PIDs not in it is dropped. `now`: seconds since the epoch.
    pub fn ours_with_regions<'a>(
        &self,
        procs: &'a [ProcInfo],
        server: Option<&ServerDir>,
        descriptors: &dyn Fn(u32) -> Option<Vec<PathBuf>>,
        walks: &Walks<'_>,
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
        let candidates: Vec<&ProcInfo> = procs.iter().filter(|p| self.rule.takes(p)).collect();
        self.regions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .processes = candidates.len() as u32;
        let known = |p: &ProcInfo, verdicts: &HashMap<u32, (u64, String, Verdict)>| {
            verdicts
                .get(&p.pid)
                .filter(|(start, name, _)| *start == p.start_time && name == server.server())
                .map(|(_, _, v)| *v)
        };
        let mut tied: Vec<u32> = Vec::new();
        // not settled yet, in the walk order (stable: the list's order within a kind)
        let mut open: Vec<(u8, &ProcInfo, u64, u32)> = Vec::new();
        for p in &candidates {
            match known(p, &verdicts) {
                Some(Verdict::Ours) => tied.push(p.pid),
                Some(Verdict::NotOurs) => {}
                Some(Verdict::Walking { cursor, calls }) => {
                    open.push((order((walks.kind)(p)), p, cursor, calls))
                }
                None => open.push((order((walks.kind)(p)), p, 0, 0)),
            }
        }
        open.sort_by_key(|(rank, ..)| *rank);
        let hit = |path: &Path| server.held_by(&[path.to_path_buf()]);
        let mut budget = walks.budget;
        let set = |verdicts: &mut HashMap<u32, (u64, String, Verdict)>, p: &ProcInfo, v| {
            verdicts.insert(p.pid, (p.start_time, server.server().to_string(), v));
        };
        let settled = |p: &ProcInfo| now.saturating_sub(p.start_time) >= SETTLED_SECS;
        for (rank, p, cursor, calls) in open {
            // "other" only for `any`, and only when nothing of Steam, the game or its UI is tied
            if rank == order(Kind::Other)
                && (!walks.others
                    || procs
                        .iter()
                        .filter(|q| tied.contains(&q.pid))
                        .any(|q| order((walks.kind)(q)) < order(Kind::Other)))
            {
                continue;
            }
            if descriptors(p.pid).is_some_and(|paths| server.held_by(&paths)) {
                set(&mut verdicts, p, Verdict::Ours);
                tied.push(p.pid);
                continue;
            }
            if budget.is_zero() {
                continue;
            }
            let left = REGION_LIFETIME_CALLS.saturating_sub(calls);
            let step = (walks.regions)(p.pid, cursor, left, budget, &hit);
            budget = budget.saturating_sub(step.spent);
            let used = calls.saturating_add(step.calls);
            let mut stats = self.regions.lock().unwrap_or_else(|e| e.into_inner());
            stats.walks += 1;
            match step.end {
                WalkEnd::Hit => {
                    stats.hits += 1;
                    set(&mut verdicts, p, Verdict::Ours);
                    tied.push(p.pid);
                }
                WalkEnd::TimeBound | WalkEnd::CallBound if used < REGION_LIFETIME_CALLS => {
                    stats.partial += 1;
                    let next = step.next.max(cursor);
                    set(
                        &mut verdicts,
                        p,
                        Verdict::Walking {
                            cursor: next,
                            calls: used,
                        },
                    );
                    // the cut came from the budget: nothing more this look
                    budget = Duration::ZERO;
                }
                WalkEnd::TimeBound | WalkEnd::CallBound => {
                    // the lifetime cap
                    stats.not_tied += 1;
                    set(&mut verdicts, p, Verdict::NotOurs);
                }
                WalkEnd::Ended | WalkEnd::Failed => {
                    stats.not_tied += 1;
                    if settled(p) {
                        set(&mut verdicts, p, Verdict::NotOurs);
                    } else {
                        // asked again from the start: it may map its server files later
                        verdicts.remove(&p.pid);
                    }
                }
            }
        }
        procs.iter().filter(|p| tied.contains(&p.pid)).collect()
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
