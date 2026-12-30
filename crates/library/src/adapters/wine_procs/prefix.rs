//! What a look at a prefix's processes tells beside the tie itself: whether its Wine server runs,
//! which programs are Windows' own services, and who is tied to it right now (DEF-034).

use super::matching::{program_of, Kind, Rule, Tie, WalkEnd, Walks};
use super::{ProcInfo, ProcSys, ServerDir};
use std::cell::Cell;
use std::path::Path;
use std::time::Duration;

/// Whether the prefix's Wine server runs. `Unknown` is treated as `Yes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Server {
    Yes,
    No,
    Unknown,
}

/// Whether `p` is a Wine server (`.../bin/wineserver`, a Mac program).
pub fn is_wineserver(p: &ProcInfo) -> bool {
    p.cmd
        .first()
        .and_then(|a| a.rsplit('/').next())
        .is_some_and(|name| name == "wineserver")
}

/// Windows' own background services, from the system folders only.
pub fn is_service(p: &ProcInfo) -> bool {
    let Some(program) = program_of(&p.cmd) else {
        return false;
    };
    let program = program.to_lowercase().replace('/', "\\");
    let Some((dir, name)) = program.rsplit_once('\\') else {
        return false;
    };
    matches!(
        dir,
        r"c:\windows" | r"c:\windows\system32" | r"c:\windows\syswow64"
    ) && matches!(
        name,
        "winedevice.exe"
            | "services.exe"
            | "plugplay.exe"
            | "svchost.exe"
            | "rpcss.exe"
            | "explorer.exe"
            | "conhost.exe"
    )
}

/// Those of `procs` that hold `server` now, with nothing remembered from an earlier look, and
/// whether every walk came to its end. `rule`: which of them are looked at; `walk`: the time left
/// for walks.
pub fn tied_now<'a>(
    sys: &dyn ProcSys,
    rule: Rule,
    server: &ServerDir,
    procs: &'a [ProcInfo],
    walk: &Cell<Duration>,
) -> (Vec<&'a ProcInfo>, bool) {
    tied_with(sys, &Tie::new(rule), server, procs, walk, sys.now_secs())
}

/// The same, with what `tie` remembers: a walk that was cut goes on. `now`: what the ages of
/// `procs` are taken from.
pub fn tied_with<'a>(
    sys: &dyn ProcSys,
    tie: &Tie,
    server: &ServerDir,
    procs: &'a [ProcInfo],
    walk: &Cell<Duration>,
    now: u64,
) -> (Vec<&'a ProcInfo>, bool) {
    let cut = Cell::new(false);
    let regions = |pid: u32, from: u64, max: u32, budget, hit: &dyn Fn(&Path) -> bool| {
        let step = sys.region_walk(pid, from, max, budget, hit);
        walk.set(walk.get().saturating_sub(step.spent));
        if matches!(step.end, WalkEnd::TimeBound | WalkEnd::CallBound) {
            cut.set(true);
        }
        step
    };
    let walks = Walks {
        regions: &regions,
        // one rank for all: every process is looked at, whatever else is tied
        kind: &|_| Kind::Steam,
        others: true,
        budget: walk.get(),
    };
    let tied = tie.ours_with_regions(
        procs,
        Some(server),
        &|pid| sys.descriptor_paths(pid),
        &walks,
        false,
        now,
    );
    // without time left, a process may not have been walked at all
    (tied, !cut.get() && !walk.get().is_zero())
}

/// How long the region walks of one look for programs may take, all together.
const PROGRAMS_WALK: Duration = Duration::from_secs(2);

/// Whether a program of `prefix` that is not one of Windows' own services runs, or may run: what
/// cannot be found out counts as a yes. For who is about to delete the prefix (WIZ-ARCHIVE-CRASH).
pub fn may_run_programs(sys: &dyn ProcSys, prefix: &Path) -> bool {
    let procs = sys.processes();
    // this app is always in the list
    if procs.is_empty() || server_state(sys, prefix, &procs) == Server::Unknown {
        return true;
    }
    let Some(server) = sys.server_dir(prefix) else {
        return false; // there is no prefix: `server_state` tells that from one that cannot be read
    };
    let walk = Cell::new(PROGRAMS_WALK);
    let (tied, complete) = tied_now(sys, Rule::Games, &server, &procs, &walk);
    let unread = |p: &&ProcInfo| {
        Rule::Games.takes(p)
            && !tied.iter().any(|t| t.pid == p.pid)
            && sys.descriptor_paths(p.pid).is_none()
            && sys.alive(p.pid, p.start_time)
    };
    !complete || tied.iter().any(|p| !is_service(p)) || procs.iter().any(|p| unread(&p))
}

/// Whether the Wine server of `prefix` is among `procs`. One whose files cannot be read, or a
/// prefix that cannot be read, may be it; a prefix that is not there has none.
pub fn server_state(sys: &dyn ProcSys, prefix: &Path, procs: &[ProcInfo]) -> Server {
    let Some(dir) = sys.server_dir(prefix) else {
        let missing = std::fs::symlink_metadata(prefix)
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
        return if missing { Server::No } else { Server::Unknown };
    };
    let mut state = Server::No;
    for p in procs.iter().filter(|p| is_wineserver(p)) {
        match sys.descriptor_paths(p.pid) {
            Some(paths) if dir.held_by(&paths) => return Server::Yes,
            Some(_) => {}
            // it ended since the list was read
            None if !sys.alive(p.pid, p.start_time) => {}
            None => state = Server::Unknown,
        }
    }
    state
}
