//! Remove Steam (tech design 2.3): the folder is checked, renamed out of the way at once and
//! deleted on a thread; nothing outside it is touched (REQ-STEAM-11, -25).

use std::path::{Path, PathBuf};

/// The start of the name of a removed setup that is being deleted.
pub const DELETING: &str = ".steam-del-";

/// Whether `dir` may be removed as the Steam setup of `native`: exactly `native/steam`, a real
/// folder (not a link), holding `state.json`.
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
    let state = std::fs::symlink_metadata(dir.join("state.json")).map_err(|e| e.to_string())?;
    if !state.is_file() {
        return Err("the Steam setup has no state.json".into());
    }
    Ok(())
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
