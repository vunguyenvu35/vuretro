//! Remove Steam (tech design 2.3): the folder is checked, renamed out of the way at once and
//! deleted on a thread; nothing outside it is touched (REQ-STEAM-11, -25).

use std::path::{Path, PathBuf};

/// The start of the name of a removed setup that is being deleted.
pub const DELETING: &str = ".steam-del-";

/// Whether `dir` may be removed as the Steam setup of `native`: exactly `native/steam`, a real
/// folder (not a link), holding `state.json`, or nothing but the app's own `state.json.tmp`.
pub fn check_removable(native: &Path, dir: &Path) -> Result<(), String> {
    if native.as_os_str().is_empty()
        || dir.parent() != Some(native)
        || dir.file_name() != Some("steam".as_ref())
    {
        return Err(format!("{} is not the Steam setup", dir.display()));
    }
    let meta = std::fs::symlink_metadata(dir).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(format!("{} is not a folder of its own", dir.display()));
    }
    match folder_kind(dir) {
        Folder::Ours | Folder::Unfinished => Ok(()),
        Folder::Foreign => Err("the Steam setup has no state.json".into()),
    }
}

/// What a `native/steam` folder holds (tech design 2.2, 2.3; revision 2026-12-22, D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    /// It holds `state.json`, a real file.
    Ours,
    /// Nothing, or only the app's own `state.json.tmp`: a crash before the first rename.
    Unfinished,
    /// Anything else, with no `state.json`: not known to be the app's, never touched.
    Foreign,
}

/// What `dir` (an existing folder) holds; names only, no content is read.
pub fn folder_kind(dir: &Path) -> Folder {
    if std::fs::symlink_metadata(dir.join("state.json")).is_ok_and(|m| m.is_file()) {
        return Folder::Ours;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Folder::Foreign;
    };
    for e in entries {
        let Ok(e) = e else {
            return Folder::Foreign;
        };
        let tmp = e.file_name() == "state.json.tmp"
            && e.file_type().is_ok_and(|t| t.is_file() && !t.is_symlink());
        if !tmp {
            return Folder::Foreign;
        }
    }
    Folder::Unfinished
}

/// Rename `dir` out of the way (`native/.steam-del-<time>`): Steam is gone at once for the person.
pub fn set_aside(native: &Path, dir: &Path, now: u64) -> Result<PathBuf, String> {
    let mut target = native.join(format!("{DELETING}{now}"));
    let mut n = 0;
    while target.symlink_metadata().is_ok() {
        n += 1;
        target = native.join(format!("{DELETING}{now}-{n}"));
    }
    std::fs::rename(dir, &target).map_err(|e| e.to_string())?;
    Ok(target)
}

/// Delete a folder that was set aside (`remove_dir_all` does not follow links); on a thread unless
/// `now`.
pub fn delete(folder: PathBuf, now: bool) {
    let work = move || {
        let _ = std::fs::remove_dir_all(&folder);
    };
    if now {
        work();
    } else {
        std::thread::spawn(work);
    }
}

/// Delete what a removal that a crash cut short left in `native` (`.steam-del-*`).
pub fn sweep(native: &Path, now: bool) {
    let Ok(entries) = std::fs::read_dir(native) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let real_dir = e.file_type().is_ok_and(|t| t.is_dir() && !t.is_symlink());
        if name.starts_with(DELETING) && real_dir {
            delete(e.path(), now);
        }
    }
}
