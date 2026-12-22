//! The credential guard (tech design 4.2 "The guard", revision 2026-12-22, D5): every file the
//! Steam adapter opens is checked here first, and a refused file is never opened.
//!
//! SEAM (slice 1): slice 1 owns this module and implements the same signature
//! `is_credential(path, steam_root)`; on merge keep slice 1's file and drop this one. This copy
//! follows the TA's rule exactly so slice 2's reads are guarded until then.

use std::path::{Component, Path};

/// File names that hold Steam's login data, refused wherever they are (compared case-folded).
const NAMES: [&str; 4] = [
    "loginusers.vdf",
    "config.vdf",
    "local.vdf",
    "localconfig.vdf",
];
/// Folders of the Steam client refused only as the first component under the Steam root.
const FOLDERS: [&str; 3] = ["config", "userdata", "logs"];

/// The folded components of an absolute path without `..`; `None` for any other path.
fn folded(path: &Path) -> Option<Vec<String>> {
    if !path.is_absolute() {
        return None;
    }
    let mut out = Vec::new();
    for c in path.components() {
        match c {
            Component::Normal(p) => out.push(p.to_string_lossy().to_lowercase()),
            Component::ParentDir => return None,
            Component::RootDir | Component::Prefix(_) | Component::CurDir => {}
        }
    }
    Some(out)
}

/// Whether `path` must not be opened: not absolute, holds `..`, has a credential name anywhere,
/// or sits in `config`, `userdata` or `logs` right under `steam_root` (the Steam install root).
/// Pure: whether the last component is a link is checked by the reader.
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
    match folded(steam_root) {
        Some(root) if parts.len() > root.len() && parts[..root.len()] == root[..] => {
            FOLDERS.contains(&parts[root.len()].as_str())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "/d/native/steam/prefix/drive_c/Program Files (x86)/Steam";

    fn refused(p: &str) -> bool {
        is_credential(Path::new(p), Path::new(ROOT))
    }

    #[test]
    fn the_tas_examples() {
        for p in [
            format!("{ROOT}/Config/LoginUsers.VDF"),
            format!("{ROOT}/USERDATA/123/config/localconfig.vdf"),
            format!("{ROOT}/logs/connection_log.txt"),
            format!("{ROOT}/SSFN1234"),
            format!("{ROOT}/steamapps/common/G/config.vdf"),
            format!("{ROOT}/steamapps/../config/x.txt"),
            "relative/steamapps/libraryfolders.vdf".to_string(),
        ] {
            assert!(refused(&p), "{p}");
        }
        for p in [
            format!("{ROOT}/steamapps/libraryfolders.vdf"),
            format!("{ROOT}/steamapps/appmanifest_10.acf"),
            format!("{ROOT}/steamapps/common/G/config/settings.ini"),
            format!("{ROOT}/steamapps/common/G/logs/x.txt"),
            "/d/native/steam/state.json".to_string(),
            "/d/native/steam/prefix/system.reg".to_string(),
            "/Users/x/Steam/logs/vuretro-data/native/steam/state.json".to_string(),
            format!("{ROOT}apps/config/x.txt"),
        ] {
            assert!(!refused(&p), "{p}");
        }
    }
}
