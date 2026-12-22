//! The only place the Steam adapter reads a file (REQ-STEAM-08). Steam's credential and token
//! files are refused by name, whatever asks: everything under Steam's `config/`, `userdata/` and
//! `logs/`, `ssfn*`, `loginusers.vdf`, `config.vdf`, `local.vdf`.

use std::io::Read;
use std::path::{Component, Path};

/// The most a file read here may weigh (`system.reg` is a few MB).
const MAX_READ: u64 = 16 << 20;

/// File names that are Steam's credentials or tokens, wherever they are.
const NAMES: [&str; 3] = ["loginusers.vdf", "config.vdf", "local.vdf"];
/// Folders of Steam's client whose files are never opened.
const FOLDERS: [&str; 3] = ["config", "userdata", "logs"];

/// Whether `path` is one of Steam's credential, token or log files (never opened).
pub fn is_credential(path: &Path, steam_root: &Path) -> bool {
    let _ = steam_root;
    let parts: Vec<String> = path
        .components()
        .filter_map(|c| match c {
            Component::Normal(p) => Some(p.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect();
    let Some(name) = parts.last() else {
        return false;
    };
    if name.starts_with("ssfn") || NAMES.contains(&name.as_str()) {
        return true;
    }
    // a folder of the client: `.../Steam/config/...`, `.../Steam/userdata/...`, `.../Steam/logs/...`
    parts
        .windows(2)
        .any(|w| w[0] == "steam" && FOLDERS.contains(&w[1].as_str()))
}

/// The text of a file the adapter may read; `None` when it is refused, missing or too big.
pub fn read_text(path: &Path, steam_root: &Path) -> Option<String> {
    if is_credential(path, steam_root) {
        return None;
    }
    read_bytes(path, steam_root).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// The bytes of a file the adapter may read (a saved copy of the installer); `None` as for
/// `read_text`.
pub fn read_bytes(path: &Path, steam_root: &Path) -> Option<Vec<u8>> {
    if is_credential(path, steam_root) {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() > MAX_READ {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_READ).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}
