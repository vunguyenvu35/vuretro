//! One look at the processes of the Steam prefix (tech design 4.2): those whose environment holds
//! `WINEPREFIX=<steam prefix>`, or whose command line holds the prefix's path; each is classified
//! by its program, in the Windows form (`C:\...\steam.exe`) or the Unix form. No credential is
//! read and no Wine process is started.

use super::ProcInfo;
use std::path::Path;
use vuretro_core::steam::Probe;

/// The last part of a Windows or Unix path, lower case.
fn base_name(arg: &str) -> String {
    arg.rsplit(['\\', '/']).next().unwrap_or(arg).to_lowercase()
}

/// Whether a process runs in the prefix at `prefix`.
fn belongs(p: &ProcInfo, prefix: &str) -> bool {
    let trimmed = prefix.trim_end_matches('/');
    let by_env = p.environ.iter().any(|e| {
        e.strip_prefix("WINEPREFIX=")
            .is_some_and(|v| v.trim_end_matches('/') == trimmed)
    });
    let inside = format!("{trimmed}/");
    by_env || p.cmd.iter().any(|a| a.contains(&inside))
}

/// The probe of `procs` for the prefix at `prefix`.
pub fn classify(procs: &[ProcInfo], prefix: &Path) -> Probe {
    let prefix = prefix.to_string_lossy();
    let mut probe = Probe::default();
    for p in procs.iter().filter(|p| belongs(p, &prefix)) {
        probe.any = true;
        for arg in &p.cmd {
            match base_name(arg).as_str() {
                "steam.exe" => probe.steam = true,
                "steamwebhelper.exe" => probe.helper = true,
                _ => {}
            }
        }
    }
    probe
}
