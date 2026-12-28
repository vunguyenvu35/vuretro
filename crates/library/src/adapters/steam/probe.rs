//! One look at the processes of the Steam prefix (tech design 4.2, ADR-011 T1): a process is the
//! prefix's when it holds the prefix's Wine server directory open (`matching::Tie`), and it is
//! then classified by its Windows program only. The supervisor, Play and Stop use this one rule.
//! No environment and no credential is read, and no Wine process is started.

use super::matching::{
    classify as kind_of, Drives, Kind, ProcInfo, ServerDir, Tie, Walks, WALK_BUDGET,
};
use super::SteamSys;
use std::path::Path;
use vuretro_core::steam::Probe;

/// What a look is for (revision 2026-12-23, ruling 2): how its Wine programs are told apart
/// before the tie (`drives`, and the game being followed under `game`), and whether "other"
/// processes are walked when nothing of Steam, its UI or the game is tied (the probe's `any`).
pub struct Look<'a> {
    pub drives: &'a Drives,
    pub game: Option<&'a Path>,
    pub others: bool,
}

/// The processes of `procs` tied to the prefix whose server directory is `server`, the verdicts
/// kept in `tie`, the region walks in `look`'s order within one budget. `full`: `procs` is the
/// whole list (verdicts of PIDs not in it are dropped).
pub fn tied_to<'a>(
    sys: &dyn SteamSys,
    tie: &Tie,
    server: Option<&ServerDir>,
    procs: &'a [ProcInfo],
    full: bool,
    look: &Look<'_>,
) -> Vec<&'a ProcInfo> {
    let regions = |pid: u32, from: u64, max: u32, budget, hit: &dyn Fn(&Path) -> bool| {
        sys.region_walk(pid, from, max, budget, hit)
    };
    let walks = Walks {
        regions: &regions,
        kind: &|p: &ProcInfo| kind_of(p, look.drives, look.game),
        others: look.others,
        budget: WALK_BUDGET,
    };
    tie.ours_with_regions(
        procs,
        server,
        &|pid| sys.descriptor_paths(pid),
        &walks,
        full,
        sys.now_secs(),
    )
}

/// The processes of `procs` tied to the Steam prefix at `prefix`, its server directory worked
/// out now.
pub fn tied<'a>(
    sys: &dyn SteamSys,
    tie: &Tie,
    prefix: &Path,
    procs: &'a [ProcInfo],
    full: bool,
    look: &Look<'_>,
) -> Vec<&'a ProcInfo> {
    tied_to(sys, tie, sys.server_dir(prefix).as_ref(), procs, full, look)
}

/// Whether a Wine server of `procs` holds `server` open (the prefix's own `wineserver`).
pub fn server_seen(sys: &dyn SteamSys, server: Option<&ServerDir>, procs: &[ProcInfo]) -> bool {
    let Some(server) = server else {
        return false;
    };
    procs.iter().filter(|p| is_wineserver(p)).any(|p| {
        sys.descriptor_paths(p.pid)
            .is_some_and(|paths| server.held_by(&paths))
    })
}

/// Whether `p` is a Wine server (`.../bin/wineserver`, a Mac program).
pub(super) fn is_wineserver(p: &ProcInfo) -> bool {
    p.cmd
        .first()
        .and_then(|a| a.rsplit('/').next())
        .is_some_and(|name| name == "wineserver")
}

/// The probe of `procs` (the whole list) for the Steam prefix at `prefix`. `any` also counts the
/// prefix's own Wine server, found the same way (it holds its directory open), so the quit hook
/// and Remove still close a prefix where only the server is left.
pub fn classify(sys: &dyn SteamSys, tie: &Tie, prefix: &Path, procs: &[ProcInfo]) -> Probe {
    let server = sys.server_dir(prefix);
    let drives = Drives::c_only(prefix);
    let look = Look {
        drives: &drives,
        game: None,
        others: true,
    };
    let mut probe = Probe::default();
    for p in tied_to(sys, tie, server.as_ref(), procs, true, &look) {
        probe.any = true;
        match kind_of(p, &drives, None) {
            Kind::Steam => probe.steam = true,
            Kind::Helper => probe.helper = true,
            _ => {}
        }
    }
    if !probe.any {
        probe.any = server_seen(sys, server.as_ref(), procs);
    }
    probe
}
