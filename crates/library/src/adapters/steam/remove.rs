//! Remove Steam (tech design 2.3): the folder is checked, renamed out of the way at once and
//! deleted on a thread; nothing outside it is touched (REQ-STEAM-11, -25).

use std::path::Path;

/// The start of the name of a removed setup that is being deleted.
pub const DELETING: &str = ".steam-del-";

/// Whether `dir` may be removed as the Steam setup of `native`: exactly `native/steam`, a real
/// folder (not a link), holding `state.json`.
pub fn check_removable(native: &Path, dir: &Path) -> Result<(), String> {
    let _ = (native, dir);
    todo!()
}
