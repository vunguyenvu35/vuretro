//! The only place the Steam adapter reads a file (REQ-STEAM-08). Steam's credential and token
//! files are refused by name, whatever asks: everything under Steam's `config/`, `userdata/` and
//! `logs/`, `ssfn*`, `loginusers.vdf`, `config.vdf`, `local.vdf`.

use std::path::Path;

/// The most a file read here may weigh (`system.reg` is a few MB).
const MAX_READ: u64 = 16 << 20;

/// Whether `path` is one of Steam's credential, token or log files (never opened).
pub fn is_credential(path: &Path) -> bool {
    let _ = path;
    todo!()
}

/// The text of a file the adapter may read; `None` when it is refused, missing or too big.
pub fn read_text(path: &Path) -> Option<String> {
    let _ = (path, MAX_READ);
    todo!()
}
