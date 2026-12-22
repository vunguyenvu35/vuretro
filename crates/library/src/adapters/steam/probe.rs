//! One look at the processes of the Steam prefix (tech design 4.2): those whose environment holds
//! `WINEPREFIX=<steam prefix>`, or whose command line holds the prefix's path; each is classified
//! by its program, in the Windows form (`C:\...\steam.exe`) or the Unix form. No credential is
//! read and no Wine process is started.

use super::ProcInfo;
use std::path::Path;
use vuretro_core::steam::Probe;

/// The probe of `procs` for the prefix at `prefix`.
pub fn classify(procs: &[ProcInfo], prefix: &Path) -> Probe {
    let _ = (procs, prefix);
    todo!()
}
