//! How much room the app's data takes, and the things that are cleaned away when the person asks
//! (they are made again when needed). Nothing is cleaned that holds a game, a save or a setting.

use std::path::Path;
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

/// Everything the app keeps, with the biggest first.
pub fn report(paths: &Paths) -> StorageReport {
    let mut items: Vec<StorageItem> = Vec::new();
    let native = paths.native_dir();
    let mut found: Vec<(&str, String, u64, Option<&str>)> = Vec::new();
    for (name, bytes) in children(&native.join("pc")) {
        found.push(("games", name, bytes, None));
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
    for (name, path) in cleanable(paths) {
        let label = match name {
            "engine-copies" => "Engine copies (made again when a game needs them)",
            "windows-templates" => "Windows templates (made again for the next game)",
            _ => "Logs",
        };
        found.push(("cleanable", label.into(), size_of(&path), Some(name)));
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
                clean: clean.map(String::from),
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
/// back. Any other name is refused.
pub fn clean(paths: &Paths, name: &str) -> Result<u64, String> {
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
        assert!(clean(&paths, "windows-templates").unwrap() >= 50_000);
        assert!(!native.join("templates").exists());
        assert!(clean(&paths, "logs").unwrap() >= 50_000);
        assert!(paths.data_dir().join("logs").is_dir());
        // nothing to clean is not an error
        assert_eq!(clean(&paths, "windows-templates").unwrap(), 0);
        for bad in [
            "",
            "pc",
            "../pc",
            "logs/..",
            "engine-copies/",
            "roms",
            "LOGS",
        ] {
            assert!(clean(&paths, bad).is_err(), "{bad}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_data_folder_is_reported_as_nothing() {
        let dir = temp("empty");
        let paths = Paths::new(dir.join("none").to_str().unwrap());
        let r = report(&paths);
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
        let r = report(&paths);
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
        let refused = clean(&paths, "engine-copies");
        assert!(copies.join("dxmt-1").is_dir());
        let _ = waiting.kill();
        let _ = waiting.wait();
        assert!(refused.is_err(), "{refused:?}");
        assert!(clean(&paths, "engine-copies").is_ok());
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

        let r = report(&paths);
        assert!(r.total >= 300_000);
        let game = r.items.iter().find(|i| i.group == "games").unwrap();
        assert_eq!(game.label, "nfs13");
        assert!(game.clean.is_none(), "a game is never cleaned from here");
        let copies = r.items.iter().find(|i| i.group == "cleanable").unwrap();
        assert_eq!(copies.clean.as_deref(), Some("engine-copies"));
        // the biggest first
        assert!(r.items[0].bytes >= r.items[r.items.len() - 1].bytes);

        assert!(clean(&paths, "engine-copies").unwrap() >= 100_000);
        assert!(!native.join("engine-copies").exists());
        assert!(native.join("pc/nfs13/prefix/big").is_file());
        // what is not on the list is refused, and a path is not a name
        assert!(clean(&paths, "pc").is_err());
        assert!(clean(&paths, "../pc").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
