//! Walk a ROM folder and list the games in it (system detection lives in `vuretro_core::detect`).

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use vuretro_core::detect::{detect_system, is_bios_file};
pub use vuretro_core::model::GameEntry;
use walkdir::{DirEntry, WalkDir};

/// The size of a Windows game that was installed (its `.pcgame` file holds a few bytes, and the
/// size of the game is in it).
fn installed_size(path: &Path) -> Option<u64> {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pcgame"))
    {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<serde_json::Value>(&text)
        .ok()?
        .get("size")?
        .as_u64()
}

/// How much of a folder could be listed.
#[derive(Debug)]
pub enum Listing {
    /// All of it, and there is a file in it.
    Whole,
    /// All of it, but no file is in it: a drive that is not plugged in can leave its empty folder.
    Empty,
    /// This folder or link in it could not be read, or the folder itself is not there.
    Not(PathBuf, io::Error),
}

/// Folders that the system keeps on a drive. They are often closed, and hold no games.
const SYSTEM_FOLDERS: [&str; 8] = [
    ".Trashes",
    ".Spotlight-V100",
    ".fseventsd",
    ".DocumentRevisions-V100",
    ".TemporaryItems",
    "System Volume Information",
    "$RECYCLE.BIN",
    "lost+found",
];

/// Files that the system makes by itself in any folder, beside those that begin with `._`.
const SYSTEM_FILES: [&str; 4] = [".DS_Store", ".localized", "Thumbs.db", "desktop.ini"];

fn one_of(names: &[&str], name: &OsStr) -> bool {
    names.iter().any(|n| name.eq_ignore_ascii_case(n))
}

/// Whether `path` is one of the system's folders in `root`, or is in one.
fn in_system_folder(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .is_ok_and(|rest| rest.iter().any(|part| one_of(&SYSTEM_FOLDERS, part)))
}

/// A file that a person put there, not the system.
fn is_ordinary(root: &Path, file: &Path) -> bool {
    let name = file.file_name().unwrap_or_default();
    !one_of(&SYSTEM_FILES, name)
        && !name.as_encoded_bytes().starts_with(b"._")
        && !in_system_folder(root, file)
}

pub fn scan(root: &Path) -> Vec<GameEntry> {
    scan_listed(root).0
}

/// The games in `root`, and whether all of it could be listed. When it could not, a game that is
/// not among them may still be there.
pub fn scan_listed(root: &Path) -> (Vec<GameEntry>, Listing) {
    let mut games: Vec<GameEntry> = Vec::new();
    let mut has_file = false;
    let mut failed: Option<(PathBuf, io::Error)> = None;
    for entry in WalkDir::new(root).follow_links(true) {
        match entry {
            Ok(e) if e.file_type().is_file() => {
                has_file = has_file || is_ordinary(root, e.path());
                games.extend(game(root, &e));
            }
            Ok(_) => {}
            Err(e) => {
                let path = e.path().unwrap_or(root).to_path_buf();
                // a link back to a folder that it is in gives no error of the system: that folder
                // is listed anyway
                let Some(error) = e.into_io_error() else {
                    continue;
                };
                // of several the first by name, so that each scan names the same one
                if !in_system_folder(root, &path) && failed.as_ref().is_none_or(|(p, _)| path < *p)
                {
                    failed = Some((path, error));
                }
            }
        }
    }
    games.sort_by(|a, b| (&a.system, &a.title).cmp(&(&b.system, &b.title)));
    let listing = match failed {
        Some((path, error)) => Listing::Not(path, error),
        None if !root.is_dir() => {
            Listing::Not(root.to_path_buf(), io::ErrorKind::NotADirectory.into())
        }
        None if has_file => Listing::Whole,
        None => Listing::Empty,
    };
    (games, listing)
}

fn game(root: &Path, e: &DirEntry) -> Option<GameEntry> {
    let path = e.path();
    let name = path.file_name()?.to_str()?;
    if name.starts_with('.') || is_bios_file(name) {
        return None;
    }
    let sys = detect_system(root, path)?;
    Some(GameEntry {
        system: sys.id.to_string(),
        title: path.file_stem()?.to_string_lossy().into_owned(),
        path: path.to_path_buf(),
        size: installed_size(path).unwrap_or_else(|| e.metadata().map(|m| m.len()).unwrap_or(0)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_installed_windows_game_is_as_big_as_the_game_not_as_its_file() {
        let dir = std::env::temp_dir().join(format!("vuretro-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let pc = dir.join("pc");
        std::fs::create_dir_all(&pc).unwrap();
        std::fs::write(pc.join("Big.pcgame"), r#"{"id":"big","size":734003200}"#).unwrap();
        // one made before the size was kept in it: the size of the file is all there is
        std::fs::write(pc.join("Old.pcgame"), r#"{"id":"old"}"#).unwrap();
        let games = scan(&dir);
        let size = |t: &str| games.iter().find(|g| g.title == t).unwrap().size;
        assert_eq!(size("Big"), 734_003_200);
        assert_eq!(size("Old"), 12);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
