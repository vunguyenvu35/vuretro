//! The only place the Steam adapter checks a path before it opens a file (REQ-STEAM-08; tech
//! design 4.2 "The guard", revision 2026-12-22 D5). Steam's credential and token files are
//! refused, whatever asks:
//! 1. paths are compared case-folded, component by component;
//! 2. a path with `..` or that is not absolute is refused, and the readers do not follow a link
//!    in the last component;
//! 3. the names `loginusers.vdf`, `config.vdf`, `local.vdf`, `localconfig.vdf` and `ssfn*` are
//!    refused anywhere;
//! 4. under the Steam install root (passed in), the folders `config`, `userdata` and `logs` are
//!    refused; elsewhere no folder name is.
//!
//! `read_text` and `read_bytes` read the setup's files (slice 1); `vdf::read_file` reads Steam's
//! manifests (slice 2) with its own size cap and the hard-link refusal (D5b). Both check here
//! first. Builds on every platform (plain path rules and file reads).

use std::io::Read;
use std::path::{Component, Path};

/// The most a file read here may weigh (`system.reg` is a few MB).
const MAX_READ: u64 = 16 << 20;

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

/// The bytes of one of Steam's manifests (`vdf::read_file`): refused by the guard, a symbolic
/// link, not a regular file, more than `max` bytes, or (on Unix) a file with more than one hard
/// link give `None` (D5b: a hard link could share the bytes of a refused file; Steam does not
/// write its manifests so). The link count and size are read from the opened file, so the check
/// covers the file actually read; the read stops after `max` bytes.
pub fn read_single_link(path: &Path, steam_root: &Path, max: u64) -> Option<Vec<u8>> {
    if is_credential(path, steam_root) {
        return None;
    }
    let look = std::fs::symlink_metadata(path).ok()?;
    if !look.file_type().is_file() || look.len() > max {
        return None;
    }
    read_after_look(path, &look, max)
}

/// Open `path` and read it, only when the opened file is the one `look` saw (TA re-check S5): a
/// link or another file swapped in between the look and the open is refused (same device and
/// inode on Unix).
fn read_after_look(path: &Path, look: &std::fs::Metadata, max: u64) -> Option<Vec<u8>> {
    let file = std::fs::File::open(path).ok()?;
    let opened = file.metadata().ok()?;
    if !opened.is_file() || opened.len() > max || !same_file(look, &opened) {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if opened.nlink() > 1 {
            return None;
        }
    }
    let mut bytes = Vec::new();
    // the file may grow between the look and the read: never more than the cap
    file.take(max + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= max).then_some(bytes)
}

/// Whether two looks are at the same file (device and inode; elsewhere than Unix, the swap check
/// is not available and only the other checks hold).
fn same_file(look: &std::fs::Metadata, opened: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        look.dev() == opened.dev() && look.ino() == opened.ino()
    }
    #[cfg(not(unix))]
    {
        let _ = (look, opened);
        true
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

    // S5 (TA re-check): a link or another file swapped in between the look and the open is
    // refused: the opened file must be the one looked at (same device and inode)
    #[cfg(unix)]
    #[test]
    fn a_file_swapped_in_after_the_look_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::create_dir_all(root.join("steamapps")).unwrap();
        let login = root.join("config/loginusers.vdf");
        std::fs::write(
            &login,
            "\"users\" { \"1\" { \"AccountName\" \"SENTINEL-S5\" } }",
        )
        .unwrap();
        let manifest = root.join("steamapps/appmanifest_10.acf");
        std::fs::write(&manifest, "\"AppState\" { \"appid\" \"10\" }").unwrap();
        // no swap: read
        let look = std::fs::symlink_metadata(&manifest).unwrap();
        assert!(read_after_look(&manifest, &look, 1024).is_some());
        // the manifest swapped for a link to the login file after the look
        std::fs::remove_file(&manifest).unwrap();
        std::os::unix::fs::symlink(&login, &manifest).unwrap();
        assert_eq!(read_after_look(&manifest, &look, 1024), None);
        // ... or for another regular file
        std::fs::remove_file(&manifest).unwrap();
        std::fs::write(&manifest, "\"AppState\" { \"appid\" \"10\" }").unwrap();
        let other = std::fs::symlink_metadata(&login).unwrap();
        assert_eq!(read_after_look(&manifest, &other, 1024), None);
        // the whole reader still reads a plain manifest
        let fresh = std::fs::symlink_metadata(&manifest).unwrap();
        assert!(read_after_look(&manifest, &fresh, 1024).is_some());
        assert!(read_single_link(&manifest, &root, 1024).is_some());
    }
}
