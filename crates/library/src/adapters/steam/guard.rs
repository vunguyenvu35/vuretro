//! The only place the Steam adapter reads a file (REQ-STEAM-08; tech design 4.2 "The guard",
//! revision 2026-12-22 D5). Steam's credential and token files are refused, whatever asks:
//! 1. paths are compared case-folded, component by component;
//! 2. a path with `..` or that is not absolute is refused, and the reader does not follow a link
//!    in the last component;
//! 3. the names `loginusers.vdf`, `config.vdf`, `local.vdf`, `localconfig.vdf` and `ssfn*` are
//!    refused anywhere;
//! 4. under the Steam install root (passed in), the folders `config`, `userdata` and `logs` are
//!    refused; elsewhere no folder name is.

use std::io::Read;
use std::path::{Component, Path};

/// The most a file read here may weigh (`system.reg` is a few MB).
const MAX_READ: u64 = 16 << 20;

/// File names that hold Steam's login data, wherever they are.
const NAMES: [&str; 4] = [
    "loginusers.vdf",
    "config.vdf",
    "local.vdf",
    "localconfig.vdf",
];
/// Folders of Steam's install root whose files are never opened.
const FOLDERS: [&str; 3] = ["config", "userdata", "logs"];

/// The components of an absolute path without `..`, case-folded; `None` for any other path.
fn folded(path: &Path) -> Option<Vec<String>> {
    if !path.is_absolute() {
        return None;
    }
    let mut parts = Vec::new();
    for c in path.components() {
        match c {
            Component::Normal(p) => parts.push(p.to_string_lossy().to_lowercase()),
            Component::ParentDir => return None,
            Component::RootDir | Component::CurDir | Component::Prefix(_) => {}
        }
    }
    Some(parts)
}

/// Whether `path` is one of Steam's credential, token or log files (never opened). `steam_root`
/// is Steam's install root in the prefix.
pub fn is_credential(path: &Path, steam_root: &Path) -> bool {
    let Some(parts) = folded(path) else {
        return true;
    };
    let Some(name) = parts.last() else {
        return true;
    };
    if name.starts_with("ssfn") || NAMES.contains(&name.as_str()) {
        return true;
    }
    let Some(root) = folded(steam_root) else {
        // no usable root: be strict
        return parts.iter().any(|p| FOLDERS.contains(&p.as_str()));
    };
    parts.len() > root.len()
        && parts[..root.len()] == root[..]
        && FOLDERS.contains(&parts[root.len()].as_str())
}

/// The text of a file the adapter may read; `None` when it is refused, missing or too big.
pub fn read_text(path: &Path, steam_root: &Path) -> Option<String> {
    read_bytes(path, steam_root).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// The bytes of a file the adapter may read (a saved copy of the installer); `None` as for
/// `read_text`. A link in the last component is not followed.
pub fn read_bytes(path: &Path, steam_root: &Path) -> Option<Vec<u8>> {
    if is_credential(path, steam_root) {
        return None;
    }
    let meta = std::fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > MAX_READ {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(MAX_READ).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}
