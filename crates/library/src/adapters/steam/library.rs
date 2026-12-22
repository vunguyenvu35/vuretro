//! The games Steam installed in vuretro's Steam setup (STEAM-1 slice 2, tech design 5.1, 5.3):
//! read from `steamapps/libraryfolders.vdf` and `steamapps/appmanifest_<appid>.acf` in each
//! library folder, never from anything under Steam's `config/`, `userdata/` or `logs/`.
//!
//! Every path a file names is checked: a library folder must resolve inside the Steam prefix
//! (through `dosdevices/<letter>:`), and `installdir` must be one plain folder name. Malformed,
//! oversized, linked or mismatched files are skipped, never fatal.

use super::vdf;
use std::path::{Path, PathBuf};
use vuretro_core::paths::Paths;
use vuretro_core::ports::SteamLibrary;
use vuretro_core::steam_library::{SteamGame, UninstallIssue, UninstallKind};

/// The Steam client inside the prefix.
pub const STEAM_DIR: &str = "drive_c/Program Files (x86)/Steam";
/// At most this many manifests are looked at per library folder.
pub const MAX_MANIFESTS: usize = 10_000;

/// The app IDs that are not games (`data/steam_hidden.json`; Domain expert Q-21, documentation,
/// to be confirmed at G-1 B0).
pub fn hidden_ids() -> &'static [u32] {
    todo!()
}

/// The Steam client's folder in a prefix.
pub fn steam_dir(prefix: &Path) -> PathBuf {
    prefix.join(STEAM_DIR)
}

/// A Windows path of the prefix (`C:\Games\Lib`) as the folder it is on this Mac, only when it
/// exists and resolves inside the prefix (no `..`, no drive that leads out, no link out).
pub fn windows_to_unix(prefix: &Path, win: &str) -> Option<PathBuf> {
    let _ = (prefix, win);
    todo!()
}

/// The library folders: the Steam folder itself, then each one `libraryfolders.vdf` names that
/// resolves inside the prefix; each once, resolved.
pub fn library_dirs(prefix: &Path) -> Vec<PathBuf> {
    let _ = prefix;
    todo!()
}

/// Whether `installdir` is one plain folder name (no separator, no `..`, no drive).
pub fn valid_install_dir(name: &str) -> bool {
    let _ = name;
    todo!()
}

/// One manifest, as far as the library needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub app_id: u32,
    pub name: String,
    pub install_dir: String,
    pub state_flags: u32,
    pub size_on_disk: u64,
}

/// Read `appmanifest_<appid>.acf`: `None` when the file is not one, is malformed, names another
/// app than its file name, or has no usable name, `installdir` or `StateFlags`.
pub fn read_manifest(path: &Path) -> Option<Manifest> {
    let _ = path;
    todo!()
}

/// The installed games of the prefix: listed ones only (fully installed, not a tool), each app
/// once (the first library folder wins), by app ID.
pub fn read_games(prefix: &Path, hidden: &[u32]) -> Vec<SteamGame> {
    let _ = (prefix, hidden);
    todo!()
}

/// The newest modification time (unix seconds) and the count of the manifests of every library
/// folder; `None` without a Steam folder.
pub fn games_stamp(prefix: &Path) -> Option<(u64, usize)> {
    let _ = prefix;
    todo!()
}

/// What hands `steam://uninstall/<appid>` to Steam (starting it if needed).
pub type Uninstaller = Box<dyn Fn(u32) -> Result<(), UninstallIssue> + Send + Sync>;

/// [`SteamLibrary`] over the shared Steam setup `<data>/native/steam/prefix`.
pub struct SteamLibraryAdapter {
    prefix: PathBuf,
    /// SEAM (slice 1): the request goes through slice 1's command builder (the Sikarugir `wine`,
    /// the Steam prefix, `steam.exe steam://uninstall/<appid>`). Until slice 1 lands there is
    /// none and the request answers `other`.
    uninstaller: Option<Uninstaller>,
}

impl SteamLibraryAdapter {
    pub fn new(paths: &Paths) -> SteamLibraryAdapter {
        SteamLibraryAdapter::at(paths.native_dir().join("steam").join("prefix"))
    }

    /// Over the prefix `prefix` (tests).
    pub fn at(prefix: PathBuf) -> SteamLibraryAdapter {
        SteamLibraryAdapter {
            prefix,
            uninstaller: None,
        }
    }

    /// Hand uninstall requests to Steam with `uninstaller`.
    pub fn with_uninstaller(mut self, uninstaller: Uninstaller) -> SteamLibraryAdapter {
        self.uninstaller = Some(uninstaller);
        self
    }
}

impl SteamLibrary for SteamLibraryAdapter {
    fn games(&self) -> Vec<SteamGame> {
        todo!()
    }

    fn games_stamp(&self) -> Option<(u64, usize)> {
        todo!()
    }

    fn uninstall(&self, app_id: u32) -> Result<(), UninstallIssue> {
        let _ = (app_id, UninstallKind::Other);
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;
    use std::sync::{Arc, Mutex};

    const LIBRARY_FOLDERS: &str = include_str!("fixtures/libraryfolders.vdf");
    const PORTAL_2: &str = include_str!("fixtures/appmanifest_620.acf");

    /// A hand-written manifest in the documented format (to be confirmed at G-1 B0).
    fn manifest(app_id: u32, name: &str, flags: u32, install_dir: &str) -> String {
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{app_id}\"\n\t\"name\"\t\t\"{name}\"\n\t\"StateFlags\"\t\t\"{flags}\"\n\t\"installdir\"\t\t\"{install_dir}\"\n\t\"SizeOnDisk\"\t\t\"{}\"\n\t\"BytesToDownload\"\t\t\"0\"\n\t\"BytesDownloaded\"\t\t\"0\"\n}}\n",
            1000 + app_id as u64
        )
    }

    /// A prefix with `dosdevices/c:` -> `../drive_c` like Wine makes, the Steam folder, and a
    /// second library folder `C:\Games\SteamLibrary`.
    struct World {
        _dir: tempfile::TempDir,
        prefix: PathBuf,
        apps: PathBuf,
        second: PathBuf,
    }

    fn world() -> World {
        let dir = tempfile::tempdir().unwrap();
        let prefix = dir.path().join("steam").join("prefix");
        let apps = steam_dir(&prefix).join("steamapps");
        let second = prefix.join("drive_c/Games/SteamLibrary/steamapps");
        fs::create_dir_all(&apps).unwrap();
        fs::create_dir_all(&second).unwrap();
        fs::create_dir_all(prefix.join("dosdevices")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("../drive_c", prefix.join("dosdevices/c:")).unwrap();
        fs::write(apps.join("libraryfolders.vdf"), LIBRARY_FOLDERS).unwrap();
        World {
            _dir: dir,
            prefix,
            apps,
            second,
        }
    }

    fn put(dir: &Path, app_id: u32, text: &str) {
        fs::write(dir.join(format!("appmanifest_{app_id}.acf")), text).unwrap();
    }

    /// Every file under `root` with its bytes.
    fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut out = BTreeMap::new();
        let mut todo = vec![root.to_path_buf()];
        while let Some(d) = todo.pop() {
            for e in fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                let t = fs::symlink_metadata(&p).unwrap().file_type();
                if t.is_dir() {
                    todo.push(p);
                } else if t.is_file() {
                    out.insert(p.clone(), fs::read(&p).unwrap());
                } else {
                    out.insert(p.clone(), b"<link>".to_vec());
                }
            }
        }
        out
    }

    #[test]
    fn the_hidden_list_holds_the_redistributables_and_steamvr() {
        let ids = hidden_ids();
        assert!(ids.contains(&228_980) && ids.contains(&250_820));
    }

    #[test]
    fn install_dirs_are_one_plain_folder_name() {
        for ok in ["Portal 2", "Hades", "Half-Life 2", "a.b", "x"] {
            assert!(valid_install_dir(ok), "{ok:?}");
        }
        for bad in [
            "",
            " ",
            ".",
            "..",
            "../x",
            "a/b",
            "a\\b",
            "..\\..\\x",
            "C:",
            "C:\\x",
            "/abs",
            "\\abs",
            "a\0b",
        ] {
            assert!(!valid_install_dir(bad), "{bad:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn library_folders_resolve_inside_the_prefix_only() {
        let w = world();
        let dirs = library_dirs(&w.prefix);
        let steam = fs::canonicalize(steam_dir(&w.prefix)).unwrap();
        let second = fs::canonicalize(w.second.parent().unwrap()).unwrap();
        assert_eq!(dirs, vec![steam, second], "Z: and ..\\.. are skipped");
        assert_eq!(windows_to_unix(&w.prefix, "Z:\\Users"), None);
        assert_eq!(windows_to_unix(&w.prefix, "C:\\..\\.."), None);
        assert_eq!(windows_to_unix(&w.prefix, "C:\\Missing"), None);
        assert_eq!(windows_to_unix(&w.prefix, "relative\\path"), None);
        assert!(windows_to_unix(&w.prefix, "c:/Games/SteamLibrary").is_some());
        // a link inside the prefix that leads out is not followed out
        let outside = w.prefix.parent().unwrap().join("outside");
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, w.prefix.join("drive_c/Out")).unwrap();
        assert_eq!(windows_to_unix(&w.prefix, "C:\\Out"), None);
    }

    #[test]
    fn without_libraryfolders_the_steam_folder_is_still_read() {
        let w = world();
        fs::remove_file(w.apps.join("libraryfolders.vdf")).unwrap();
        put(&w.apps, 620, PORTAL_2);
        let games = read_games(&w.prefix, hidden_ids());
        assert_eq!(games.len(), 1);
        fs::write(w.apps.join("libraryfolders.vdf"), "\"libraryfolders\" {").unwrap();
        assert_eq!(read_games(&w.prefix, hidden_ids()).len(), 1, "malformed");
    }

    #[test]
    fn a_manifest_gives_its_fields_and_must_match_its_file_name() {
        let w = world();
        put(&w.apps, 620, PORTAL_2);
        let m = read_manifest(&w.apps.join("appmanifest_620.acf")).unwrap();
        assert_eq!(
            m,
            Manifest {
                app_id: 620,
                name: "Portal 2".into(),
                install_dir: "Portal 2".into(),
                state_flags: 4,
                size_on_disk: 12_800_000_000,
            }
        );
        put(&w.apps, 621, PORTAL_2);
        assert_eq!(read_manifest(&w.apps.join("appmanifest_621.acf")), None);
        fs::write(w.apps.join("appmanifest_x.acf"), PORTAL_2).unwrap();
        assert_eq!(read_manifest(&w.apps.join("appmanifest_x.acf")), None);
        fs::write(w.apps.join("appmanifest_620.txt"), PORTAL_2).unwrap();
        assert_eq!(read_manifest(&w.apps.join("appmanifest_620.txt")), None);
    }

    #[cfg(unix)]
    #[test]
    fn the_library_lists_installed_games_once_and_leaves_out_the_rest() {
        let w = world();
        // N = 3 complete games, one of them in the second library folder
        put(&w.apps, 620, PORTAL_2);
        put(&w.apps, 400, &manifest(400, "Portal", 4, "Portal"));
        put(
            &w.second,
            1_145_360,
            &manifest(1_145_360, "Hades", 4, "Hades"),
        );
        // updating: listed, not playable
        put(
            &w.apps,
            70,
            &manifest(70, "Half-Life", 4 | 1024 | 1_048_576, "Half-Life"),
        );
        // first download: not listed
        put(
            &w.apps,
            10,
            &manifest(10, "Counter-Strike", 1_048_576 | 1024, "cs"),
        );
        // not games
        put(
            &w.apps,
            228_980,
            &manifest(
                228_980,
                "Steamworks Common Redistributables",
                4,
                "Steamworks Shared",
            ),
        );
        put(
            &w.apps,
            4_020,
            &manifest(4_020, "Garry's Mod Dedicated Server", 4, "GarrysModDS"),
        );
        put(
            &w.apps,
            243_730,
            &manifest(
                243_730,
                "Source SDK Base 2013 Singleplayer",
                4,
                "Source SDK",
            ),
        );
        // the same app in both folders: once, from the Steam folder
        put(&w.second, 400, &manifest(400, "Portal (copy)", 4, "Portal"));
        // hostile or broken
        put(
            &w.apps,
            666,
            &manifest(666, "Escape", 4, "..\\..\\..\\Users"),
        );
        put(&w.apps, 667, &manifest(667, "Escape 2", 4, "../../x"));
        put(&w.apps, 668, &manifest(668, "", 4, "Empty"));
        put(&w.apps, 669, "\"AppState\" { \"appid\" \"669\" ");
        put(&w.apps, 670, &manifest(671, "Wrong id", 4, "Wrong"));
        put(
            &w.apps,
            672,
            &format!(
                "{}{}",
                manifest(672, "Huge", 4, "Huge"),
                " ".repeat(vdf::MAX_BYTES as usize)
            ),
        );
        put(
            &w.apps,
            673,
            &manifest(673, "No flags", 4, "NoFlags").replace("StateFlags", "Other"),
        );
        let target = w.apps.join("elsewhere.txt");
        fs::write(&target, manifest(674, "Linked", 4, "Linked")).unwrap();
        std::os::unix::fs::symlink(&target, w.apps.join("appmanifest_674.acf")).unwrap();

        let games = read_games(&w.prefix, hidden_ids());
        let names: Vec<(u32, &str, bool)> = games
            .iter()
            .map(|g| (g.app_id, g.name.as_str(), g.installed))
            .collect();
        assert_eq!(
            names,
            vec![
                (70, "Half-Life", false),
                (400, "Portal", true),
                (620, "Portal 2", true),
                (1_145_360, "Hades", true),
            ]
        );
        let portal2 = games.iter().find(|g| g.app_id == 620).unwrap();
        assert_eq!(portal2.size, 12_800_000_000);
        let steam = fs::canonicalize(steam_dir(&w.prefix)).unwrap();
        assert_eq!(portal2.install_dir, steam.join("steamapps/common/Portal 2"));
        let hades = games.iter().find(|g| g.app_id == 1_145_360).unwrap();
        assert!(hades
            .install_dir
            .ends_with("Games/SteamLibrary/steamapps/common/Hades"));
        let root = fs::canonicalize(&w.prefix).unwrap();
        assert!(games.iter().all(|g| g.install_dir.starts_with(&root)));
    }

    #[cfg(unix)]
    #[test]
    fn a_game_folder_that_is_a_link_is_not_listed() {
        let w = world();
        put(&w.apps, 620, PORTAL_2);
        fs::create_dir_all(w.apps.join("common")).unwrap();
        let outside = w.prefix.parent().unwrap().join("outside");
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, w.apps.join("common/Portal 2")).unwrap();
        assert!(read_games(&w.prefix, hidden_ids()).is_empty());
    }

    #[test]
    fn no_steam_setup_means_no_games_and_no_stamp() {
        let dir = tempfile::tempdir().unwrap();
        let prefix = dir.path().join("steam/prefix");
        assert!(read_games(&prefix, hidden_ids()).is_empty());
        assert_eq!(games_stamp(&prefix), None);
        let a = SteamLibraryAdapter::at(prefix);
        assert!(a.games().is_empty());
        assert_eq!(a.games_stamp(), None);
        assert_eq!(a.uninstall(620).unwrap_err().kind, UninstallKind::NotSetUp);
    }

    #[cfg(unix)]
    #[test]
    fn the_stamp_counts_the_manifests_and_follows_their_newest_change() {
        let w = world();
        assert_eq!(games_stamp(&w.prefix).map(|s| s.1), Some(0));
        put(&w.apps, 620, PORTAL_2);
        let one = games_stamp(&w.prefix).unwrap();
        assert_eq!(one.1, 1);
        put(&w.second, 400, &manifest(400, "Portal", 4, "Portal"));
        let two = games_stamp(&w.prefix).unwrap();
        assert_eq!(two.1, 2);
        assert!(two.0 >= one.0);
        fs::write(w.apps.join("notes.txt"), "x").unwrap();
        assert_eq!(games_stamp(&w.prefix).unwrap().1, 2, "only manifests count");
    }

    #[test]
    fn uninstall_hands_the_app_to_steam_and_changes_no_file() {
        let w = world();
        put(&w.apps, 620, PORTAL_2);
        fs::create_dir_all(w.apps.join("common/Portal 2")).unwrap();
        fs::write(w.apps.join("common/Portal 2/portal2.exe"), "MZ").unwrap();
        let before = snapshot(&w.prefix);
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = asked.clone();
        let a = SteamLibraryAdapter::at(w.prefix.clone()).with_uninstaller(Box::new(move |id| {
            seen.lock().unwrap().push(id);
            Ok(())
        }));
        a.uninstall(620).unwrap();
        assert_eq!(*asked.lock().unwrap(), vec![620]);
        assert_eq!(
            snapshot(&w.prefix),
            before,
            "vuretro deleted or changed nothing"
        );
        assert_eq!(
            a.uninstall(999).unwrap_err().kind,
            UninstallKind::NotInstalled
        );
        assert_eq!(
            *asked.lock().unwrap(),
            vec![620],
            "not asked for an unknown app"
        );
    }

    #[test]
    fn until_slice_1_lands_uninstall_without_its_command_says_other() {
        let w = world();
        put(&w.apps, 620, PORTAL_2);
        let a = SteamLibraryAdapter::at(w.prefix.clone());
        assert_eq!(a.uninstall(620).unwrap_err().kind, UninstallKind::Other);
    }

    #[test]
    #[ignore = "timing budget (tech design 9): run by the Tester once"]
    fn two_hundred_manifests_are_read_within_twenty_milliseconds() {
        let w = world();
        for id in 1..=200u32 {
            put(
                &w.apps,
                id,
                &manifest(id, &format!("Game {id}"), 4, &format!("G{id}")),
            );
        }
        let t = std::time::Instant::now();
        let games = read_games(&w.prefix, hidden_ids());
        let took = t.elapsed();
        assert_eq!(games.len(), 200);
        assert!(took < std::time::Duration::from_millis(20), "{took:?}");
    }
}
