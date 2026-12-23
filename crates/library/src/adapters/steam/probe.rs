//! One look at the processes of the Steam prefix (tech design 4.2, ADR-011 T1): a process is the
//! prefix's when it holds the prefix's Wine server directory open (`matching::Tie`), and it is
//! then classified by its Windows program only. The supervisor, Play and Stop use this one rule.
//! No environment and no credential is read, and no Wine process is started.

use super::matching::{classify as kind_of, Drives, Kind, ProcInfo, ServerDir, Tie};
use super::SteamSys;
use std::path::Path;
use vuretro_core::steam::Probe;

/// The processes of `procs` tied to the prefix whose server directory is `server`, the verdicts
/// kept in `tie`. `full`: `procs` is the whole list (verdicts of PIDs not in it are dropped).
pub fn tied_to<'a>(
    sys: &dyn SteamSys,
    tie: &Tie,
    server: Option<&ServerDir>,
    procs: &'a [ProcInfo],
    full: bool,
) -> Vec<&'a ProcInfo> {
    tie.ours_with_regions(
        procs,
        server,
        &|pid| sys.descriptor_paths(pid),
        &|pid, hit| sys.region_walk(pid, hit),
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
) -> Vec<&'a ProcInfo> {
    tied_to(sys, tie, sys.server_dir(prefix).as_ref(), procs, full)
}

/// Whether `p` is a Wine server (`.../bin/wineserver`, a Mac program).
fn is_wineserver(p: &ProcInfo) -> bool {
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
    let mut probe = Probe::default();
    for p in tied_to(sys, tie, server.as_ref(), procs, true) {
        probe.any = true;
        match kind_of(p, &drives, None) {
            Kind::Steam => probe.steam = true,
            Kind::Helper => probe.helper = true,
            _ => {}
        }
    }
    if !probe.any {
        if let Some(server) = &server {
            probe.any = procs.iter().filter(|p| is_wineserver(p)).any(|p| {
                sys.descriptor_paths(p.pid)
                    .is_some_and(|paths| server.held_by(&paths))
            });
        }
    }
    probe
}
