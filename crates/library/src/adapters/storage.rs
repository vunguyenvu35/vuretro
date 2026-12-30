//! How much room the app's data takes, and the things that are cleaned away when the person asks
//! (they are made again when needed). Nothing is cleaned that holds a game, a save or a setting.

use super::install_mark::{self, State};
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use vuretro_core::paths::Paths;
use vuretro_core::storage::{StorageItem, StorageReport};

/// The room a folder takes on the disk (the blocks the files use, like `du`). A file that is a
/// clone on APFS counts in full, though the disk keeps one copy until one of them changes: the
/// sum can be more than the disk gives up.
pub fn size_of(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_symlink() {
        return 0;
    }
    if meta.is_dir() {
        return std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| size_of(&e.path()))
            .sum();
    }
    on_disk(&meta)
}

#[cfg(unix)]
fn on_disk(meta: &std::fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.blocks() * 512
}

#[cfg(not(unix))]
fn on_disk(meta: &std::fs::Metadata) -> u64 {
    meta.len()
}

/// The folders inside `dir`, with their sizes.
fn children(dir: &Path) -> Vec<(String, u64)> {
    let mut v: Vec<(String, u64)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                size_of(&e.path()),
            )
        })
        .collect();
    v.sort();
    v
}

/// What can be cleaned: its name, and the folder (or file) it is.
fn cleanable(paths: &Paths) -> [(&'static str, std::path::PathBuf); 3] {
    [
        ("engine-copies", super::engines::copies_dir(paths)),
        ("windows-templates", paths.native_dir().join("templates")),
        ("logs", paths.data_dir().join("logs")),
    ]
}

/// A look at the library as it is now: the files of its Windows games, and whether they are all
/// known.
pub(super) type Library<'a> = &'a dyn Fn() -> (Vec<PathBuf>, bool);

/// `report_with` and `clean_with` for a library that stays as it is; `None`: not known.
#[cfg(test)]
pub(super) fn report(paths: &Paths, library_pc: Option<&[PathBuf]>) -> StorageReport {
    report_with(paths, &|| {
        (
            library_pc.unwrap_or_default().to_vec(),
            library_pc.is_some(),
        )
    })
}

#[cfg(test)]
pub(super) fn clean(
    paths: &Paths,
    name: &str,
    library_pc: Option<&[PathBuf]>,
) -> Result<u64, String> {
    clean_with(paths, name, &|| {
        (
            library_pc.unwrap_or_default().to_vec(),
            library_pc.is_some(),
        )
    })
}

/// Everything the app keeps, with the biggest first.
///
/// A folder of `native/pc` that no Windows game of the library uses is "left behind" by a game that
/// was removed, or "unfinished" when its install was cut off (both can be cleaned). When the library is
/// not known completely, no folder is called either. `library` is asked once, after the folders.
pub(super) fn report_with(paths: &Paths, library: Library) -> StorageReport {
    let mut items: Vec<StorageItem> = Vec::new();
    let native = paths.native_dir();
    let mut found: Vec<(&str, String, u64, Option<String>)> = Vec::new();
    // the sizes, then the marks, and the library last: an install that ends meanwhile has written its
    // entry before its mark went
    let folders: Vec<_> = children(&native.join("pc"))
        .into_iter()
        .map(|(name, bytes)| {
            let folder = native.join("pc").join(&name);
            let shown = match install_mark::state(&folder) {
                State::None => Some(Shown::LeftBehind),
                State::Unfinished(_) => Some(Shown::Unfinished),
                State::AtWork => None,
            };
            let shown = shown.filter(|_| is_game_id(&name) && !is_kept(&folder));
            (name, bytes, shown)
        })
        .collect();
    let (games, whole) = library();
    let used = game_ids(&games);
    for (name, bytes, shown) in folders {
        let (group, clean) = match shown.filter(|_| whole && !used.contains(&name)) {
            Some(Shown::LeftBehind) => ("leftover", Some(format!("{LEFTOVER}{name}"))),
            Some(Shown::Unfinished) => ("unfinished", Some(format!("{UNFINISHED}{name}"))),
            None => ("games", None),
        };
        found.push((group, name, bytes, clean));
    }
    for (name, bytes) in children(&super::engines::engines_dir(paths)) {
        found.push(("engines", name, bytes, None));
    }
    found.push((
        "engines",
        "wine (fetched by the app)".into(),
        size_of(&native.join("wine")),
        None,
    ));
    // the one Steam setup with its games (STEAM-1): removed only by "Remove Steam…"
    found.push((
        "steam",
        "Steam (with its games)".into(),
        size_of(&native.join("steam")),
        None,
    ));
    for (name, path) in cleanable(paths) {
        let label = match name {
            "engine-copies" => "Engine copies (made again when a game needs them)",
            "windows-templates" => "Windows templates (made again for the next game)",
            _ => "Logs",
        };
        found.push((
            "cleanable",
            label.into(),
            size_of(&path),
            Some(name.to_string()),
        ));
    }
    for (name, bytes) in children(&paths.roms_dir()) {
        found.push(("roms", name, bytes, None));
    }
    found.push(("cores", "cores".into(), size_of(&paths.cores_dir()), None));
    found.push(("saves", "saves".into(), size_of(&paths.saves_dir()), None));
    let total = size_of(paths.data_dir());
    let counted: u64 = found.iter().map(|f| f.2).sum();
    found.push((
        "other",
        "covers and the rest".into(),
        total.saturating_sub(counted),
        None,
    ));
    for (group, label, bytes, clean) in found {
        if bytes > 0 {
            items.push(StorageItem {
                group: group.into(),
                label,
                bytes,
                clean,
            });
        }
    }
    items.sort_by_key(|i| std::cmp::Reverse(i.bytes));
    StorageReport { total, items }
}

/// Whether a program runs from a copy in `copies` (a game that is open): the path of the folder,
/// followed by `/`, is in the command line of a process (the wineserver of a game that runs from a
/// copy has it). When the processes cannot be listed, the answer is yes, so that nothing is taken
/// away that might be in use.
fn copies_in_use(copies: &Path) -> bool {
    if cfg!(windows) {
        return false; // no copies are made there
    }
    let Ok(out) = std::process::Command::new("/bin/ps")
        .args(["-axo", "command="])
        .output()
    else {
        return true;
    };
    if !out.status.success() {
        return true;
    }
    let needle = format!("{}/", copies.to_string_lossy());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|l| l.contains(&needle))
}

/// Take away one of the things that can be cleaned (by the name `report` gave); the room it gave
/// back. Any other name is refused. `library` is asked when the folder of a game is held, not before.
pub(super) fn clean_with(paths: &Paths, name: &str, library: Library) -> Result<u64, String> {
    let looks = Looks {
        library,
        programs: &programs_may_run,
        delete: &install_mark::delete_entry,
    };
    if let Some(id) = name.strip_prefix(LEFTOVER) {
        return clean_leftover(paths, id, Shown::LeftBehind, &looks);
    }
    if let Some(id) = name.strip_prefix(UNFINISHED) {
        return clean_leftover(paths, id, Shown::Unfinished, &looks);
    }
    let (_, path) = cleanable(paths)
        .into_iter()
        .find(|(n, _)| *n == name)
        .ok_or_else(|| format!("\"{name}\" is not something that can be cleaned"))?;
    if name == "engine-copies" && copies_in_use(&path) {
        return Err("A game is running with one of these engines: close it first".into());
    }
    let before = size_of(&path);
    match std::fs::remove_dir_all(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    if name == "logs" {
        let _ = std::fs::create_dir_all(&path);
    }
    Ok(before)
}

/// Whether a program of the Windows in the game folder `folder` runs, or that cannot be found out.
fn programs_may_run(folder: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        use super::wine_procs::{matching::Rule, prefix::may_run_programs, real::RealProcs};
        if may_run_programs(&RealProcs::new(Rule::Games), &folder.join("prefix")) {
            return true;
        }
    }
    // also a program of the Mac that still unpacks into the folder
    copies_in_use(folder)
}

/// Said for an unfinished install that may still be at work (REQ-LO-14).
const INSTALLER_RUNS: &str = "The installer of this game may still be running. Close it, then try again. If you see no installer, restart your computer first.";

/// The start of the clean name of a folder that a removed game left behind (`leftover:<id>`), and of
/// one of an install that was cut off (`unfinished:<id>`). It says what the person was shown.
const LEFTOVER: &str = "leftover:";
const UNFINISHED: &str = "unfinished:";

/// What the person was shown a folder as.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    LeftBehind,
    Unfinished,
}

/// What Clean asks and does outside itself (the tests give other answers): the library as it is
/// now, whether a program of the Windows in a folder may run, and the deletion of one entry of the
/// folder of an unfinished install.
struct Looks<'a> {
    library: Library<'a>,
    programs: &'a dyn Fn(&Path) -> bool,
    delete: &'a dyn Fn(&Path) -> io::Result<()>,
}

/// The mark of a game's folder that must stay (an empty file): it was there when the linked folder
/// was no longer known, so its game may only look removed (SEC-AUDIT-1.3, R14). The app never takes
/// a mark away; it goes with the folder when the person removes the game.
const KEPT: &str = "kept";

pub(super) fn is_kept(folder: &Path) -> bool {
    std::fs::symlink_metadata(folder.join(KEPT)).is_ok()
}

/// Marks every game folder that is there now. All are tried; the first failure is returned.
pub(super) fn protect_all(paths: &Paths) -> io::Result<()> {
    let entries = match std::fs::read_dir(paths.native_dir().join("pc")) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    let mut result = Ok(());
    for entry in entries {
        let marked = entry.and_then(|e| {
            // the type of the entry itself: a link is not followed
            let folder = e.file_type()?.is_dir() && e.file_name().to_str().is_some_and(is_game_id);
            if !folder || is_kept(&e.path()) {
                return Ok(());
            }
            match std::fs::write(e.path().join(KEPT), "") {
                // the folder went away meanwhile
                Err(gone) if gone.kind() == io::ErrorKind::NotFound => Ok(()),
                made => made,
            }
        });
        result = result.and(marked);
    }
    result
}

/// The note that a linked folder could not be saved (R16): an empty file beside the game folders.
/// While it is there, no folder is called left behind. Where a game folder can be made, this file
/// normally can be too.
fn unsaved_link_note(paths: &Paths) -> PathBuf {
    paths.native_dir().join("pc").join(".link-unsaved")
}

/// Whether the note is there. When that cannot be seen, it counts as there.
pub(super) fn link_is_unsaved(paths: &Paths) -> bool {
    !std::fs::symlink_metadata(unsaved_link_note(paths))
        .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
}

pub(super) fn note_unsaved_link(paths: &Paths) -> io::Result<()> {
    let note = unsaved_link_note(paths);
    std::fs::create_dir_all(paths.native_dir().join("pc"))?;
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(note)
    {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => Err(e),
        _ => Ok(()),
    }
}

/// Whether the note is gone now.
pub(super) fn remove_unsaved_link_note(paths: &Paths) -> bool {
    match std::fs::remove_file(unsaved_link_note(paths)) {
        Ok(()) => true,
        Err(e) => e.kind() == io::ErrorKind::NotFound,
    }
}

/// The ids (folder names in `native/pc`) of the games, as the app makes them from their files.
fn game_ids(library_pc: &[PathBuf]) -> HashSet<String> {
    library_pc
        .iter()
        .map(|p| super::wine_installer::game_id(p))
        .collect()
}

/// Whether `s` is what `game_id` makes: letters a-z, digits and `-`. Never a path, `.` or `..`.
fn is_game_id(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Delete the folder `native/pc/<id>` of a game that is not in the library any more, with its
/// Windows, its files and its saves, or of an install that did not finish. Only a real folder that is
/// a direct child of `native/pc`, that no library game uses, that is not marked as kept, that is still
/// what the person was `shown`, that no installer works in and that nothing runs from: an installer,
/// or `winetricks`, can outlive the app. The room it gave back; a folder that is gone already gives 0.
///
/// The mark is taken first and the library is looked at second. An install writes its library entry
/// before its mark goes, so a game that was finished meanwhile is seen.
fn clean_leftover(paths: &Paths, id: &str, shown: Shown, looks: &Looks) -> Result<u64, String> {
    if !is_game_id(id) {
        return Err(format!("\"{id}\" is not the folder of a game"));
    }
    let path = paths.native_dir().join("pc").join(id);
    let there = match std::fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_symlink() || !meta.is_dir() => {
            return Err(format!("\"{id}\" is not a folder of a game"))
        }
        Ok(_) => true,
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e.to_string()),
    };
    // kept to the end: the mark of an unfinished install is held while its folder is deleted
    let mark = match install_mark::state(&path) {
        State::AtWork => return Err(INSTALLER_RUNS.into()),
        State::Unfinished(held) => Some(held),
        State::None => None,
    };
    let (games, whole) = (looks.library)();
    if game_ids(&games).contains(id) {
        return Err("A game of the library uses this folder".into());
    }
    if !whole {
        return Err("The library cannot be read completely (is a linked folder missing?): nothing is deleted until it can".into());
    }
    if !there {
        return Ok(0);
    }
    if is_kept(&path) {
        return Err(
            "This folder may belong to a game of a folder that was linked: it stays".into(),
        );
    }
    let is = match mark {
        Some(_) => Shown::Unfinished,
        None => Shown::LeftBehind,
    };
    if is != shown {
        return Err(INSTALLER_RUNS.into());
    }
    let (in_use, refusal) = match shown {
        Shown::Unfinished => ((looks.programs)(&path), INSTALLER_RUNS),
        Shown::LeftBehind => (
            copies_in_use(&path),
            "A game is running from this folder: close it first",
        ),
    };
    if in_use || install_mark::may_be_held(&path.join(super::wine_installer::WINETRICKS_RUN)) {
        return Err(refusal.into());
    }
    check_deletable(&path)?;
    let before = size_of(&path);
    let deleted = match mark {
        Some(held) => held.remove_folder_with(looks.delete),
        None if !matches!(install_mark::state(&path), State::None) => {
            return Err(INSTALLER_RUNS.into())
        }
        None => install_mark::delete_entry(&path),
    };
    deleted.map(|()| before).map_err(|e| {
        format!(
            "cannot delete all of {}, a part of it may be gone: {e}",
            path.display()
        )
    })
}

/// Whether all of `folder` can be deleted, seen before anything of it is (R15): every folder in it
/// can be listed and changed, and nothing in it is locked. Links are not followed.
fn check_deletable(folder: &Path) -> Result<(), String> {
    let refuse = |at: Option<&Path>| {
        let at = at.unwrap_or(folder).display();
        Err(format!(
            "Nothing was deleted: {at} is locked or cannot be changed"
        ))
    };
    if folder.parent().is_some_and(|d| !can_change(d)) {
        return refuse(folder.parent());
    }
    for entry in walkdir::WalkDir::new(folder).follow_links(false) {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => return refuse(e.path()),
        };
        let locked = entry.metadata().map_or(true, |m| is_locked(&m));
        if locked || (entry.file_type().is_dir() && !can_change(entry.path())) {
            return refuse(Some(entry.path()));
        }
    }
    Ok(())
}

/// Whether entries of `folder` can be listed and taken away. An access list that forbids only that
/// is not seen.
#[cfg(target_os = "macos")]
fn can_change(folder: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(path) = std::ffi::CString::new(folder.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `path` is a C string that lives through the call; `access` only reads it
    unsafe { libc::access(path.as_ptr(), libc::R_OK | libc::W_OK | libc::X_OK) == 0 }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn can_change(folder: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(folder).is_ok_and(|m| m.permissions().mode() & 0o700 == 0o700)
}

#[cfg(not(unix))]
fn can_change(_folder: &Path) -> bool {
    true
}

/// Locked in the Finder, or by the system: `chflags` uchg, uappnd, schg, sappnd, restricted, sunlnk.
#[cfg(target_os = "macos")]
fn is_locked(meta: &std::fs::Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    const LOCKS: u32 = 0x2 | 0x4 | 0x2_0000 | 0x4_0000 | 0x8_0000 | 0x10_0000;
    meta.st_flags() & LOCKS != 0
}

#[cfg(not(target_os = "macos"))]
fn is_locked(_meta: &std::fs::Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("vuretro-storage-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn windows_templates_and_logs_are_cleaned_and_logs_stay_as_a_folder() {
        let dir = temp("others");
        let paths = Paths::new(dir.to_str().unwrap());
        let native = paths.native_dir();
        std::fs::create_dir_all(native.join("templates/t1")).unwrap();
        std::fs::write(native.join("templates/t1/f"), vec![1u8; 50_000]).unwrap();
        std::fs::create_dir_all(paths.data_dir().join("logs")).unwrap();
        std::fs::write(paths.data_dir().join("logs/runner.log"), vec![1u8; 50_000]).unwrap();
        assert!(clean(&paths, "windows-templates", None).unwrap() >= 50_000);
        assert!(!native.join("templates").exists());
        assert!(clean(&paths, "logs", None).unwrap() >= 50_000);
        assert!(paths.data_dir().join("logs").is_dir());
        // nothing to clean is not an error
        assert_eq!(clean(&paths, "windows-templates", None).unwrap(), 0);
        for bad in [
            "",
            "pc",
            "../pc",
            "logs/..",
            "engine-copies/",
            "roms",
            "LOGS",
        ] {
            assert!(clean(&paths, bad, None).is_err(), "{bad}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // STEAM-1 (REQ-STEAM-23): the Steam setup is one item of its own, not cleanable, and not
    // counted again under "other"
    #[test]
    fn the_steam_setup_is_one_item_that_cannot_be_cleaned() {
        let dir = temp("steam");
        let paths = Paths::new(dir.to_str().unwrap());
        let steam = paths.native_dir().join("steam/prefix/drive_c");
        std::fs::create_dir_all(&steam).unwrap();
        std::fs::write(steam.join("big"), vec![1u8; 200_000]).unwrap();
        let r = report(&paths, Some(&[]));
        let item = r
            .items
            .iter()
            .find(|i| i.group == "steam")
            .expect("a steam item");
        assert_eq!(item.label, "Steam (with its games)");
        assert_eq!(item.clean, None);
        assert!(item.bytes >= 200_000);
        let other = r
            .items
            .iter()
            .find(|i| i.group == "other")
            .map(|i| i.bytes)
            .unwrap_or(0);
        assert!(other < 200_000, "counted once: other is {other}");
        assert!(r.items.iter().all(|i| i.group != "leftover"));
        assert!(clean(&paths, "steam", Some(&[])).is_err());
        assert!(steam.join("big").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_data_folder_is_reported_as_nothing() {
        let dir = temp("empty");
        let paths = Paths::new(dir.join("none").to_str().unwrap());
        let r = report(&paths, None);
        assert_eq!(r.total, 0);
        assert!(r.items.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_engine_of_the_app_and_one_called_wine_are_two_rows() {
        let dir = temp("wine-rows");
        let paths = Paths::new(dir.to_str().unwrap());
        let native = paths.native_dir();
        std::fs::create_dir_all(native.join("wine")).unwrap();
        std::fs::write(native.join("wine/f"), vec![1u8; 10_000]).unwrap();
        std::fs::create_dir_all(native.join("engines/wine")).unwrap();
        std::fs::write(native.join("engines/wine/f"), vec![1u8; 10_000]).unwrap();
        let r = report(&paths, None);
        let labels: Vec<&str> = r
            .items
            .iter()
            .filter(|i| i.group == "engines")
            .map(|i| i.label.as_str())
            .collect();
        assert_eq!(labels.len(), 2);
        assert_ne!(labels[0], labels[1]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn engine_copies_are_not_cleaned_while_a_program_runs_from_them() {
        let dir = temp("running");
        let paths = Paths::new(dir.to_str().unwrap());
        let copies = super::super::engines::copies_dir(&paths);
        std::fs::create_dir_all(copies.join("dxmt-1")).unwrap();
        let wait_on = |arg: String| {
            std::process::Command::new("/bin/sh")
                .args(["-c", "read x", "--"])
                .arg(arg)
                .stdin(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        };
        // a folder that only starts with the same letters is not the folder
        let mut sibling = wait_on(format!("{}-old/x", copies.to_string_lossy()));
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(
            !copies_in_use(&copies),
            "a sibling folder is not the folder"
        );
        let _ = sibling.kill();
        let _ = sibling.wait();
        // a program whose command line holds the folder, as the wineserver of a game does
        let mut waiting = wait_on(
            copies
                .join("dxmt-1/bin/wineserver")
                .to_string_lossy()
                .into_owned(),
        );
        std::thread::sleep(std::time::Duration::from_millis(300));
        let refused = clean(&paths, "engine-copies", None);
        assert!(copies.join("dxmt-1").is_dir());
        let _ = waiting.kill();
        let _ = waiting.wait();
        assert!(refused.is_err(), "{refused:?}");
        assert!(clean(&paths, "engine-copies", None).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_report_names_what_takes_room_and_cleans_only_what_is_made_again() {
        let dir = temp("report");
        let paths = Paths::new(dir.to_str().unwrap());
        let native = paths.native_dir();
        std::fs::create_dir_all(native.join("pc/nfs13/prefix")).unwrap();
        std::fs::write(native.join("pc/nfs13/prefix/big"), vec![1u8; 200_000]).unwrap();
        std::fs::create_dir_all(native.join("engine-copies/dxmt-1")).unwrap();
        std::fs::write(native.join("engine-copies/dxmt-1/f"), vec![1u8; 100_000]).unwrap();

        let r = report(&paths, None);
        assert!(r.total >= 300_000);
        let game = r.items.iter().find(|i| i.group == "games").unwrap();
        assert_eq!(game.label, "nfs13");
        assert!(game.clean.is_none(), "a game is never cleaned from here");
        let copies = r.items.iter().find(|i| i.group == "cleanable").unwrap();
        assert_eq!(copies.clean.as_deref(), Some("engine-copies"));
        // the biggest first
        assert!(r.items[0].bytes >= r.items[r.items.len() - 1].bytes);

        assert!(clean(&paths, "engine-copies", None).unwrap() >= 100_000);
        assert!(!native.join("engine-copies").exists());
        assert!(native.join("pc/nfs13/prefix/big").is_file());
        // what is not on the list is refused, and a path is not a name
        assert!(clean(&paths, "pc", None).is_err());
        assert!(clean(&paths, "../pc", None).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ---------- STO-18: folders left behind by a removed game ----------

    fn library(names: &[&str]) -> Vec<PathBuf> {
        names
            .iter()
            .map(|n| PathBuf::from(format!("/lib/pc/{n}")))
            .collect()
    }

    /// A data folder with `native/pc/<id>` folders (each holds 50 kB).
    fn pc_world(name: &str, ids: &[&str]) -> (PathBuf, Paths, PathBuf) {
        let dir = temp(name);
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let pc = paths.native_dir().join("pc");
        for id in ids {
            std::fs::create_dir_all(pc.join(id).join("prefix")).unwrap();
            std::fs::write(pc.join(id).join("prefix/save"), vec![1u8; 50_000]).unwrap();
        }
        (dir, paths, pc)
    }

    #[test]
    fn a_folder_no_library_game_uses_is_listed_as_left_behind_with_its_size() {
        let (dir, paths, pc) = pc_world("left", &["megaman-x8", "roadrash", "new-install"]);
        let _at_work = install_mark::hold(&pc.join("new-install"), Path::new("/wine")).unwrap();
        let lib = library(&["RoadRash.iso"]);
        let r = report(&paths, Some(&lib));
        let label = |group: &str| -> Vec<String> {
            let mut v: Vec<String> = r
                .items
                .iter()
                .filter(|i| i.group == group)
                .map(|i| i.label.clone())
                .collect();
            v.sort();
            v
        };
        assert_eq!(label("leftover"), ["megaman-x8"]);
        let left = r.items.iter().find(|i| i.group == "leftover").unwrap();
        assert!(left.bytes >= 50_000);
        assert_eq!(left.clean.as_deref(), Some("leftover:megaman-x8"));
        // a game of the library, and a folder an installer works in, are games, never cleaned
        assert_eq!(label("games"), ["new-install", "roadrash"]);
        assert!(r
            .items
            .iter()
            .filter(|i| i.group == "games")
            .all(|i| i.clean.is_none()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn when_the_library_is_not_known_nothing_is_left_behind_and_nothing_is_cleaned() {
        let (dir, paths, pc) = pc_world("unknown", &["megaman-x8"]);
        let r = report(&paths, None);
        assert!(r.items.iter().all(|i| i.group != "leftover"));
        assert!(r.items.iter().any(|i| i.group == "games"));
        assert!(clean(&paths, "leftover:megaman-x8", None).is_err());
        assert!(pc.join("megaman-x8/prefix/save").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleaning_a_left_behind_folder_deletes_it_and_only_it() {
        let (dir, paths, pc) = pc_world("clean-left", &["megaman-x8", "roadrash"]);
        // a link inside the folder to somewhere else: removed as a link, the target is kept
        #[cfg(unix)]
        {
            let outside = dir.join("outside");
            std::fs::create_dir_all(&outside).unwrap();
            std::fs::write(outside.join("keep"), "mine").unwrap();
            std::os::unix::fs::symlink(&outside, pc.join("megaman-x8/prefix/link")).unwrap();
        }
        let lib = library(&["RoadRash.iso"]);
        let freed = clean(&paths, "leftover:megaman-x8", Some(&lib)).unwrap();
        assert!(freed >= 50_000, "{freed}");
        assert!(!pc.join("megaman-x8").exists());
        assert!(pc.join("roadrash/prefix/save").is_file());
        #[cfg(unix)]
        assert!(
            dir.join("outside/keep").is_file(),
            "a link is never followed"
        );
        // again: already gone is not an error
        assert_eq!(clean(&paths, "leftover:megaman-x8", Some(&lib)).unwrap(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clean_refuses_anything_but_a_real_unused_direct_child_of_native_pc() {
        let (dir, paths, pc) = pc_world("refuse", &["megaman-x8", "roadrash", "busy"]);
        let _at_work = install_mark::hold(&pc.join("busy"), Path::new("/wine")).unwrap();
        std::fs::write(pc.join("afile"), "x").unwrap();
        std::fs::create_dir_all(dir.join("outside")).unwrap();
        std::fs::write(dir.join("outside/keep"), "mine").unwrap();
        std::fs::create_dir_all(paths.native_dir().join("wine")).unwrap();
        std::fs::write(paths.native_dir().join("wine/keep"), "mine").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.join("outside"), pc.join("escape")).unwrap();
        let lib = library(&["RoadRash.iso"]);
        let bad = [
            "leftover:",
            "leftover:.",
            "leftover:..",
            "leftover:../wine",
            "leftover:../../outside",
            "leftover:a/b",
            "leftover:megaman-x8/prefix",
            "leftover:megaman-x8/",
            "leftover:/",
            "leftover:/etc",
            "leftover:C:\\x",
            "leftover: megaman-x8",
            "leftover:MEGAMAN-X8",
            "leftover:mega.man",
            "leftover:roadrash", // a library game uses it
            "leftover:busy",     // an installer works in it
            "leftover:afile",    // not a folder
            "leftover:escape",   // a link to a folder elsewhere
            "megaman-x8",        // not the name of a thing to clean
            "leftover",
            "leftover:megaman-x8\0",
        ];
        for name in bad {
            assert!(clean(&paths, name, Some(&lib)).is_err(), "{name:?}");
        }
        assert!(pc.join("megaman-x8/prefix/save").is_file());
        assert!(pc.join("roadrash/prefix/save").is_file());
        assert!(pc.join("busy/prefix/save").is_file());
        assert!(pc.join("afile").is_file());
        assert!(dir.join("outside/keep").is_file());
        assert!(paths.native_dir().join("wine/keep").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_left_behind_folder_is_not_cleaned_while_a_program_runs_from_it() {
        let (dir, paths, pc) = pc_world("left-running", &["megaman-x8", "megaman-x8-old"]);
        let lib = library(&[]);
        let wait_on = |arg: String| {
            std::process::Command::new("/bin/sh")
                .args(["-c", "read x", "--"])
                .arg(arg)
                .stdin(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        };
        let mut game = wait_on(
            pc.join("megaman-x8/game/mmx8.exe")
                .to_string_lossy()
                .into_owned(),
        );
        std::thread::sleep(std::time::Duration::from_millis(300));
        let refused = clean(&paths, "leftover:megaman-x8", Some(&lib));
        // a folder that only starts with the same letters is another folder
        let sibling = clean(&paths, "leftover:megaman-x8-old", Some(&lib));
        let _ = game.kill();
        let _ = game.wait();
        assert!(refused.is_err(), "{refused:?}");
        assert!(pc.join("megaman-x8").is_dir());
        assert!(sibling.is_ok(), "{sibling:?}");
        assert!(clean(&paths, "leftover:megaman-x8", Some(&lib)).is_ok());
        assert!(!pc.join("megaman-x8").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// N28, R15: a folder deep inside that cannot be changed, or a locked file, and nothing is
    /// deleted: not even the save that could be.
    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_deleted_whole_is_not_deleted_in_part() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, paths, pc) = pc_world("in-part", &["megaman-x8"]);
        let deep = pc.join("megaman-x8/prefix/drive_c/deep");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(deep.join("file"), "x").unwrap();
        let chmod = |mode| {
            std::fs::set_permissions(&deep, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        let refused = |why: &str| {
            let e = clean(&paths, "leftover:megaman-x8", Some(&[])).expect_err(why);
            assert!(e.contains("Nothing was deleted"), "{why}: {e}");
            assert!(pc.join("megaman-x8/prefix/save").is_file(), "{why}");
        };
        chmod(0o555);
        let root = std::fs::write(deep.join("try"), "").is_ok();
        if !root {
            refused("a folder that cannot be changed");
            chmod(0o000);
            refused("a folder that cannot be listed");
        }
        chmod(0o755);
        assert!(deep.join("file").is_file());
        #[cfg(target_os = "macos")]
        {
            let lock = |flag: &str| {
                let done = std::process::Command::new("/usr/bin/chflags")
                    .arg(flag)
                    .arg(deep.join("file"))
                    .status();
                assert!(done.unwrap().success());
            };
            lock("uchg");
            refused("a locked file");
            lock("nouchg");
        }
        assert!(clean(&paths, "leftover:megaman-x8", Some(&[])).is_ok());
        assert!(!pc.join("megaman-x8").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E0d (WIZ-ARCHIVE step 3a): what the storage report shows of the hidden folders that an
    /// archive unpack makes under `native/pc`. This pins what is true TODAY, to be seen by the TA
    /// and the Designer (WIZ-ARCHIVE-STORAGE): `.arc-<job>`, `.del-<job>` and `.iso-<id>` are
    /// listed as rows of the group "games" under their folder name, with their real size, and
    /// with no `clean` name (they cannot be cleaned from the screen). They are not "left
    /// behind" rows: that needs a game id (`a-z`, digits, `-`) and these start with a dot.
    #[test]
    fn the_report_lists_the_hidden_unpack_folders_as_game_rows_that_cannot_be_cleaned() {
        let dir = temp("hidden-staging");
        let paths = Paths::new(dir.to_str().unwrap());
        let pc = paths.native_dir().join("pc");
        for name in [
            ".arc-0123456789abcdef",
            ".del-0123456789abcdef",
            ".iso-some-disc",
        ] {
            std::fs::create_dir_all(pc.join(name).join("content")).unwrap();
            std::fs::write(pc.join(name).join("content/f.dat"), vec![1u8; 100_000]).unwrap();
        }
        // with the library known (a "leftover" row is possible) and without
        for library in [Some(Vec::new()), None] {
            let r = report(&paths, library.as_deref());
            for name in [
                ".arc-0123456789abcdef",
                ".del-0123456789abcdef",
                ".iso-some-disc",
            ] {
                let row = r
                    .items
                    .iter()
                    .find(|i| i.label == name)
                    .unwrap_or_else(|| panic!("{name} is listed: {:?}", r.items));
                assert_eq!(row.group, "games", "{name}");
                assert!(row.bytes >= 100_000, "{name}: {}", row.bytes);
                assert_eq!(row.clean, None, "{name}");
            }
            assert!(r.items.iter().all(|i| i.group != "leftover"));
        }
        // and none of them can be cleaned by name
        for bad in [
            "leftover:.arc-0123456789abcdef",
            "leftover:.del-0123456789abcdef",
        ] {
            assert!(clean(&paths, bad, Some(&[])).is_err(), "{bad}");
        }
        assert!(pc.join(".arc-0123456789abcdef").is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ---------- WIZ-ARCHIVE-CRASH: installs that did not finish ----------

    /// Mark the folder of an install that was cut off.
    fn cut(folder: &Path) {
        drop(install_mark::hold(folder, Path::new("/wine")).unwrap());
    }

    fn no_games() -> (Vec<PathBuf>, bool) {
        (Vec::new(), true)
    }

    /// Clean the unfinished install `cut-off`, with `programs` as the look for programs.
    fn clean_cut(paths: &Paths, programs: &dyn Fn(&Path) -> bool) -> Result<u64, String> {
        let looks = Looks {
            library: &no_games,
            programs,
            delete: &install_mark::delete_entry,
        };
        clean_leftover(paths, "cut-off", Shown::Unfinished, &looks)
    }

    /// C1 (REQ-LO-10 a, REQ-LO-11): `installing` that nobody holds is an install that a crash cut
    /// off; one that is held is an install at work.
    #[test]
    fn an_install_cut_by_a_crash_is_offered_and_one_at_work_is_not() {
        let (dir, paths, pc) = pc_world("cut", &["cut-off", "at-work", "removed"]);
        cut(&pc.join("cut-off"));
        let held = install_mark::hold(&pc.join("at-work"), Path::new("/wine")).unwrap();
        let r = report(&paths, Some(&[]));
        let row = |label: &str| r.items.iter().find(|i| i.label == label).unwrap();
        assert_eq!(row("cut-off").group, "unfinished");
        assert_eq!(row("cut-off").clean.as_deref(), Some("unfinished:cut-off"));
        assert!(row("cut-off").bytes >= 50_000);
        assert_eq!(row("at-work").group, "games");
        assert_eq!(row("at-work").clean, None);
        assert_eq!(row("removed").group, "leftover");
        drop(held);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// All files under `dir`, with their contents.
    fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut all: Vec<_> = walkdir::WalkDir::new(dir)
            .into_iter()
            .map(|e| e.unwrap())
            .map(|e| {
                let bytes = if e.file_type().is_file() {
                    std::fs::read(e.path()).unwrap()
                } else {
                    Vec::new()
                };
                (e.path().to_path_buf(), bytes)
            })
            .collect();
        all.sort();
        all
    }

    /// C2, E3 (REQ-LO-15): the folder goes, and only it; what its links point to stays.
    #[cfg(unix)]
    #[test]
    fn cleaning_an_unfinished_install_leaves_what_its_links_point_to() {
        use std::os::unix::fs::symlink;
        let (dir, paths, pc) = pc_world("cut-clean", &["cut-off", "roadrash", "cut-too"]);
        for id in ["cut-off", "cut-too"] {
            cut(&pc.join(id));
        }
        let download = dir.join("download");
        let person = dir.join("person/Documents");
        for d in [&download, &person] {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join("mine"), "mine").unwrap();
        }
        let prefix = pc.join("cut-off/prefix");
        std::fs::create_dir_all(prefix.join("dosdevices")).unwrap();
        std::fs::create_dir_all(prefix.join("drive_c/users/me")).unwrap();
        symlink(&download, prefix.join("dosdevices/i:")).unwrap();
        // a made-up root of the disk, never the real one
        symlink(dir.join("person"), prefix.join("dosdevices/z:")).unwrap();
        symlink(&person, prefix.join("drive_c/users/me/Documents")).unwrap();
        let others = [files(&download), files(&dir.join("person"))];
        let games = [files(&pc.join("roadrash")), files(&pc.join("cut-too"))];

        let lib = library(&["RoadRash.iso"]);
        let freed = clean(&paths, "unfinished:cut-off", Some(&lib)).unwrap();
        assert!(freed >= 50_000, "{freed}");
        assert!(!pc.join("cut-off").exists());
        assert_eq!([files(&download), files(&dir.join("person"))], others);
        assert_eq!(
            [files(&pc.join("roadrash")), files(&pc.join("cut-too"))],
            games
        );
        assert_eq!(clean(&paths, "unfinished:cut-off", Some(&lib)).unwrap(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// C3, and C4 with a look that finds a program or cannot tell (REQ-LO-14).
    #[test]
    fn an_unfinished_install_is_not_cleaned_while_it_may_be_at_work() {
        let (dir, paths, pc) = pc_world("cut-busy", &["cut-off"]);
        let folder = pc.join("cut-off");
        let held = install_mark::hold(&folder, Path::new("/wine")).unwrap();
        let before = files(&folder);
        let never = |_: &Path| -> bool { panic!("the lock is enough") };
        let refused = clean_cut(&paths, &never);
        assert_eq!(refused.unwrap_err(), INSTALLER_RUNS);
        drop(held);
        let refused = clean_cut(&paths, &|f| f == folder);
        assert_eq!(refused.unwrap_err(), INSTALLER_RUNS);
        assert_eq!(files(&folder), before);
        // while it looks and deletes, no other can take the folder for an unfinished install
        let at_work = |f: &Path| !matches!(install_mark::state(f), State::AtWork);
        assert!(clean_cut(&paths, &at_work).is_ok());
        assert!(!folder.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// C5 (REQ-LO-11, REQ-LO-17).
    #[test]
    fn an_unfinished_install_is_offered_only_when_no_game_can_be_in_it() {
        let (dir, paths, pc) = pc_world("cut-not", &["cut-off", "kept", "roadrash"]);
        for id in ["cut-off", "kept", "roadrash"] {
            cut(&pc.join(id));
        }
        std::fs::write(pc.join("kept").join(KEPT), "").unwrap();
        let before = files(&pc);
        let lib = library(&["RoadRash.iso"]);
        let groups = |library: Option<&[PathBuf]>| -> Vec<(String, String, bool)> {
            let mut rows: Vec<_> = report(&paths, library)
                .items
                .into_iter()
                .filter(|i| ["cut-off", "kept", "roadrash"].contains(&i.label.as_str()))
                .map(|i| (i.label, i.group, i.clean.is_some()))
                .collect();
            rows.sort();
            rows
        };
        let row = |id: &str, group: &str| (id.to_string(), group.to_string(), group != "games");
        assert_eq!(
            groups(Some(&lib)),
            [
                row("cut-off", "unfinished"),
                row("kept", "games"),
                row("roadrash", "games")
            ]
        );
        assert_eq!(
            groups(None),
            [
                row("cut-off", "games"),
                row("kept", "games"),
                row("roadrash", "games")
            ]
        );
        assert!(clean(&paths, "unfinished:cut-off", None).is_err());
        assert!(clean(&paths, "unfinished:kept", Some(&lib)).is_err());
        assert!(clean(&paths, "unfinished:roadrash", Some(&lib)).is_err());
        assert_eq!(files(&pc), before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(target_os = "macos")]
    const HOLD_FILE: &str = "VURETRO_TEST_INSTALLER_HOLDS";

    /// Not a test by itself: the installer of the next test, in a process of its own.
    #[cfg(target_os = "macos")]
    #[test]
    fn stand_in_for_an_installer() {
        let Some(file) = std::env::var_os(HOLD_FILE) else {
            return;
        };
        let _open = std::fs::File::create(&file).unwrap();
        std::fs::write(Path::new(&file).with_extension("ready"), "").unwrap();
        std::thread::sleep(std::time::Duration::from_secs(60));
    }

    /// C4 on the real process table: a program that holds the Wine server's folder of this prefix.
    #[cfg(target_os = "macos")]
    #[test]
    fn an_unfinished_install_is_not_cleaned_while_its_installer_outlives_the_app() {
        use std::os::unix::process::CommandExt;
        let _lock = crate::adapters::wine_procs::tests::stand_ins(false);
        let (dir, paths, pc) = pc_world("cut-outlived", &["cut-off", "cut-too"]);
        for id in ["cut-off", "cut-too"] {
            cut(&pc.join(id));
        }
        let server =
            crate::adapters::wine_procs::tie_macos::server_dir(&pc.join("cut-off/prefix")).unwrap();
        let held = dir.join("tmp").join(server.uid_dir()).join(server.server());
        std::fs::create_dir_all(&held).unwrap();
        let file = held.join("tmpmap-1");
        let mut installer = std::process::Command::new(std::env::current_exe().unwrap())
            .arg0(r"I:\setup.exe")
            .args([
                "--exact",
                "adapters::storage::tests::stand_in_for_an_installer",
            ])
            .env(HOLD_FILE, &file)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !file.with_extension("ready").exists() && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let before = files(&pc.join("cut-off"));
        let refused = clean(&paths, "unfinished:cut-off", Some(&[]));
        let still = installer.try_wait().unwrap().is_none();
        let after = pc
            .join("cut-off")
            .is_dir()
            .then(|| files(&pc.join("cut-off")));
        // the installer of one game is not the other's
        let other = clean(&paths, "unfinished:cut-too", Some(&[]));
        let _ = installer.kill();
        let _ = installer.wait();
        assert_eq!(refused.unwrap_err(), INSTALLER_RUNS);
        assert!(still, "it is not ended");
        assert_eq!(after, Some(before));
        assert!(other.is_ok(), "{other:?}");
        assert!(clean(&paths, "unfinished:cut-off", Some(&[])).is_ok());
        assert!(!pc.join("cut-off").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEF-036: the library is looked at only when the mark is held. An install writes its entry
    /// before its mark goes, so nothing can end unseen after that look.
    #[test]
    fn a_game_that_is_finished_while_clean_waits_is_not_deleted() {
        let (dir, paths, pc) = pc_world("ends-meanwhile", &["cut-off"]);
        let folder = pc.join("cut-off");
        cut(&folder);
        let before = files(&folder);
        let held = std::cell::Cell::new(false);
        let library = || {
            held.set(matches!(install_mark::state(&folder), State::AtWork));
            (library(&["Cut Off.pcgame"]), true)
        };
        let refused = clean_with(&paths, "unfinished:cut-off", &library);
        assert_eq!(
            refused.unwrap_err(),
            "A game of the library uses this folder"
        );
        assert!(held.get(), "the mark first, the library second");
        assert_eq!(files(&folder), before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEF-036 (R3): the question was about another state of the folder.
    #[test]
    fn clean_refuses_a_folder_that_is_not_what_the_list_said() {
        let (dir, paths, pc) = pc_world("not-as-shown", &["cut-off", "removed"]);
        cut(&pc.join("cut-off"));
        let before = files(&pc);
        for name in ["unfinished:removed", "leftover:cut-off"] {
            let refused = clean(&paths, name, Some(&[]));
            assert_eq!(refused.unwrap_err(), INSTALLER_RUNS, "{name}");
            assert_eq!(files(&pc), before, "{name}");
        }
        assert!(clean(&paths, "leftover:removed", Some(&[])).is_ok());
        assert!(clean(&paths, "unfinished:cut-off", Some(&[])).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEF-036 (R4): an install that ends while the sizes are counted is a game.
    #[test]
    fn the_report_looks_at_the_library_after_the_marks() {
        let (dir, paths, pc) = pc_world("report-order", &["ends", "goes-on"]);
        let hold = |id: &str| install_mark::hold(&pc.join(id), Path::new("/wine")).unwrap();
        let marks = std::cell::RefCell::new(Some((hold("ends"), hold("goes-on"))));
        let library = || {
            let (ends, goes_on) = marks.borrow_mut().take().expect("asked once");
            ends.finish();
            // its mark was looked at before this
            drop(goes_on);
            (library(&["Ends.pcgame"]), true)
        };
        let r = report_with(&paths, &library);
        for id in ["ends", "goes-on"] {
            let row = r.items.iter().find(|i| i.label == id).unwrap();
            assert_eq!((row.group.as_str(), &row.clean), ("games", &None), "{id}");
        }
        assert!(marks.borrow().is_none(), "it was asked");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The second gap of test round 1, at Clean itself: the lock is not given back before the
    /// deletion, and what cannot be deleted stays an unfinished install (DEF-037).
    #[test]
    fn clean_holds_the_mark_while_it_deletes() {
        let (dir, paths, pc) = pc_world("held-to-the-end", &["cut-off"]);
        let folder = pc.join("cut-off");
        cut(&folder);
        let calls = std::cell::Cell::new(0);
        let fail = std::cell::Cell::new(true);
        let delete = |entry: &Path| {
            assert!(matches!(install_mark::state(&folder), State::AtWork));
            calls.set(calls.get() + 1);
            if fail.get() {
                return Err(io::Error::other("on purpose"));
            }
            install_mark::delete_entry(entry)
        };
        let looks = Looks {
            library: &no_games,
            programs: &|_| false,
            delete: &delete,
        };
        let clean = || clean_leftover(&paths, "cut-off", Shown::Unfinished, &looks);
        let e = clean().unwrap_err();
        assert!(e.contains("cannot delete all of"), "{e}");
        assert!(matches!(install_mark::state(&folder), State::Unfinished(_)));
        fail.set(false);
        assert!(clean().unwrap() >= 50_000);
        assert_eq!(calls.get(), 2);
        assert!(!folder.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEF-038: `winetricks`, or what it started, outlived the app: it has the output file open.
    #[cfg(unix)]
    #[test]
    fn a_folder_is_not_cleaned_while_winetricks_works_in_it() {
        let (dir, paths, pc) = pc_world("winetricks", &["cut-off", "removed"]);
        cut(&pc.join("cut-off"));
        let outlives = |id: &str| {
            let run = pc
                .join(id)
                .join(crate::adapters::wine_installer::WINETRICKS_RUN);
            let out = std::fs::File::create(run).unwrap();
            out.try_lock().unwrap();
            // the test's own copy is closed with the command
            std::process::Command::new("/bin/sh")
                .args(["-c", "read x"])
                .stdin(std::process::Stdio::piped())
                .stdout(out)
                .spawn()
                .unwrap()
        };
        let mut children = [outlives("cut-off"), outlives("removed")];
        let before = files(&pc);
        let refused = [
            clean_cut(&paths, &|_| false),
            clean(&paths, "leftover:removed", Some(&[])),
        ];
        let after = files(&pc);
        for child in &mut children {
            let _ = child.kill();
            let _ = child.wait();
        }
        assert_eq!(refused[0], Err(INSTALLER_RUNS.to_string()));
        assert_eq!(
            refused[1],
            Err("A game is running from this folder: close it first".to_string())
        );
        assert_eq!(after, before);
        assert!(clean_cut(&paths, &|_| false).is_ok());
        assert!(clean(&paths, "leftover:removed", Some(&[])).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
