//! The games Steam installed in vuretro's Steam setup (STEAM-1 slice 2, tech design 5.1, 5.3):
//! read from `steamapps/libraryfolders.vdf` and `steamapps/appmanifest_<appid>.acf` in each
//! library folder, never from anything in the folders the guard refuses (D5).
//!
//! Every path a file names is checked: a library folder must resolve inside the Steam prefix
//! (through `dosdevices/<letter>:`), and `installdir` must be one plain folder name. Malformed,
//! oversized, linked or mismatched files are skipped, never fatal.

use super::{guard, vdf};
use serde::Deserialize;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;
use vuretro_core::paths::Paths;
use vuretro_core::ports::SteamLibrary;
use vuretro_core::steam_library::{
    is_not_a_game, listing, Listing, SteamGame, UninstallIssue, UninstallKind,
};

/// The Steam client inside the prefix.
pub const STEAM_DIR: &str = "drive_c/Program Files (x86)/Steam";
/// At most this many manifests are looked at per library folder.
pub const MAX_MANIFESTS: usize = 10_000;
/// At most this many manifests are looked at in one scan, all folders together (TA review S1).
pub const MAX_SCAN: usize = 2_000;

/// The app IDs that are not games (`data/steam_hidden.json`; Domain expert Q-21, documentation,
/// to be confirmed at G-1 B0).
pub fn hidden_ids() -> &'static [u32] {
    static IDS: OnceLock<Vec<u32>> = OnceLock::new();
    IDS.get_or_init(|| parse_hidden(include_str!("../../../data/steam_hidden.json")))
}

#[derive(Deserialize)]
struct HiddenFile {
    apps: Vec<HiddenApp>,
}

#[derive(Deserialize)]
struct HiddenApp {
    id: u32,
}

fn parse_hidden(text: &str) -> Vec<u32> {
    serde_json::from_str::<HiddenFile>(text)
        .map(|f| f.apps.into_iter().map(|a| a.id).collect())
        .unwrap_or_default()
}

/// The Steam client's folder in a prefix.
pub fn steam_dir(prefix: &Path) -> PathBuf {
    prefix.join(STEAM_DIR)
}

/// The Steam install root the guard measures from: resolved when it exists (library folders are
/// resolved too), else as built.
fn steam_root(prefix: &Path) -> PathBuf {
    fs::canonicalize(steam_dir(prefix)).unwrap_or_else(|_| steam_dir(prefix))
}

/// A Windows path of the prefix (`C:\Games\Lib`) as the folder it is on this Mac, only when it
/// exists and resolves inside the prefix (no `..`, no drive that leads out, no link out).
pub fn windows_to_unix(prefix: &Path, win: &str) -> Option<PathBuf> {
    let root = fs::canonicalize(prefix).ok()?;
    let mut chars = win.chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    if chars.next() != Some(':') {
        return None;
    }
    let drive = fs::canonicalize(
        prefix
            .join("dosdevices")
            .join(format!("{}:", letter.to_ascii_lowercase())),
    )
    .ok()?;
    let mut path = drive;
    for part in chars.as_str().split(['\\', '/']) {
        match part {
            "" | "." => {}
            ".." => return None,
            p if p.contains('\0') => return None,
            p => path.push(p),
        }
    }
    let path = fs::canonicalize(path).ok()?;
    (path.starts_with(&root) && path.is_dir()).then_some(path)
}

/// The library folders: the Steam folder itself, then each one `libraryfolders.vdf` names that
/// resolves inside the prefix; each once, resolved.
pub fn library_dirs(prefix: &Path) -> Vec<PathBuf> {
    let Ok(root) = fs::canonicalize(prefix) else {
        return Vec::new();
    };
    let Some(steam) = fs::canonicalize(steam_dir(prefix))
        .ok()
        .filter(|s| s.starts_with(&root) && s.is_dir())
    else {
        return Vec::new();
    };
    let mut dirs = vec![steam.clone()];
    let listed = vdf::read_file(&steam.join("steamapps").join("libraryfolders.vdf"), &steam);
    let Some(folders) = listed.as_ref().and_then(|b| b.block("libraryfolders")) else {
        return dirs;
    };
    for (_, value) in &folders.0 {
        // newer clients: a block per folder with its "path"; older ones: "1" "D:\\Lib"
        let win = match value {
            vdf::Value::Block(b) => b.text("path"),
            vdf::Value::Text(t) => Some(t.as_str()),
        };
        if let Some(dir) = win.and_then(|w| windows_to_unix(prefix, w)) {
            // a folder the guard refuses (Steam's own config, user data or logs) is never a library (D5)
            if !guard::is_credential(&dir, &steam) && !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    dirs
}

/// Whether `installdir` is one plain folder name (no separator, no `..`, no drive).
pub fn valid_install_dir(name: &str) -> bool {
    !name.trim().is_empty()
        && !name.contains(['/', '\\', ':', '\0'])
        && matches!(
            Path::new(name).components().collect::<Vec<_>>()[..],
            [Component::Normal(_)]
        )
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
pub fn read_manifest(path: &Path, steam_root: &Path) -> Option<Manifest> {
    let named = manifest_app_id(path.file_name()?.to_str()?)?;
    let file = vdf::read_file(path, steam_root)?;
    let app = file.block("AppState")?;
    let app_id: u32 = app.text("appid")?.trim().parse().ok()?;
    if app_id != named {
        return None;
    }
    let name = app.text("name")?.trim().to_string();
    let install_dir = app.text("installdir")?.to_string();
    if name.is_empty() || !valid_install_dir(&install_dir) {
        return None;
    }
    Some(Manifest {
        app_id,
        name,
        install_dir,
        state_flags: app.text("StateFlags")?.trim().parse().ok()?,
        size_on_disk: app
            .text("SizeOnDisk")
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0),
    })
}

/// The app ID of a file named `appmanifest_<appid>.acf` (decimal, no leading zero).
fn manifest_app_id(file_name: &str) -> Option<u32> {
    let digits = file_name
        .strip_prefix("appmanifest_")?
        .strip_suffix(".acf")?;
    vuretro_core::steam_library::parse_key(&format!(
        "{}{digits}",
        vuretro_core::steam_library::KEY_PREFIX
    ))
}

/// A folder under a library, resolved, only when it is a folder inside the prefix (`root`,
/// resolved) that the guard allows: a link that leads out is not followed (TA review M2).
fn inside(path: &Path, root: &Path, steam_root: &Path) -> Option<PathBuf> {
    let real = fs::canonicalize(path).ok()?;
    (real.starts_with(root) && real.is_dir() && !guard::is_credential(&real, steam_root))
        .then_some(real)
}

/// The resolved `steamapps` folders of every library folder of the prefix, in order.
fn steamapps_dirs(prefix: &Path) -> Vec<PathBuf> {
    let (Ok(root), steam_root) = (fs::canonicalize(prefix), steam_root(prefix)) else {
        return Vec::new();
    };
    library_dirs(prefix)
        .iter()
        .filter_map(|l| inside(&l.join("steamapps"), &root, &steam_root))
        .collect()
}

/// The manifest files of one `steamapps` folder, at most [`MAX_MANIFESTS`] and at most `left`.
fn manifest_files(steamapps: &Path, left: usize) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(steamapps) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_name().to_str().and_then(manifest_app_id).is_some())
        .take(MAX_MANIFESTS.min(left))
        .map(|e| e.path())
        .collect()
}

/// The installed games of the prefix: listed ones only (fully installed, not a tool), each app
/// once (the first library folder wins), by app ID.
pub fn read_games(prefix: &Path, hidden: &[u32]) -> Vec<SteamGame> {
    let mut games: Vec<SteamGame> = Vec::new();
    let (Ok(root), steam) = (fs::canonicalize(prefix), steam_root(prefix)) else {
        return games;
    };
    let mut left = MAX_SCAN;
    for steamapps in steamapps_dirs(prefix) {
        let files = manifest_files(&steamapps, left);
        left -= files.len();
        // `common` must stay inside the prefix too: a link out lists none of this folder's games
        let common = steamapps.join("common");
        let common = match fs::symlink_metadata(&common) {
            Ok(_) => match inside(&common, &root, &steam) {
                Some(real) => real,
                None => continue,
            },
            Err(_) => common,
        };
        let mut found: Vec<Manifest> = files
            .iter()
            .filter_map(|p| read_manifest(p, &steam))
            .collect();
        found.sort_by_key(|m| m.app_id);
        for m in found {
            let listed = listing(m.state_flags);
            if listed == Listing::Hidden
                || is_not_a_game(m.app_id, &m.name, hidden)
                || games.iter().any(|g| g.app_id == m.app_id)
            {
                continue;
            }
            let install_dir = common.join(&m.install_dir);
            // a game folder that is a link could lead out of the prefix: not followed
            if fs::symlink_metadata(&install_dir).is_ok_and(|md| md.file_type().is_symlink()) {
                continue;
            }
            games.push(SteamGame {
                app_id: m.app_id,
                name: m.name,
                install_dir,
                size: m.size_on_disk,
                installed: listed == Listing::Playable,
            });
        }
    }
    games.sort_by_key(|g| g.app_id);
    games
}

/// The newest modification time (unix seconds) and the count of the manifests of every library
/// folder; `None` without a Steam folder.
pub fn games_stamp(prefix: &Path) -> Option<(u64, usize)> {
    if !steam_dir(prefix).is_dir() {
        return None;
    }
    let mut newest = 0;
    let mut count = 0;
    for steamapps in steamapps_dirs(prefix) {
        for file in manifest_files(&steamapps, MAX_SCAN - count) {
            count += 1;
            let secs = fs::symlink_metadata(&file)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            newest = newest.max(secs);
        }
    }
    Some((newest, count))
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
        read_games(&self.prefix, hidden_ids())
    }

    fn games_stamp(&self) -> Option<(u64, usize)> {
        games_stamp(&self.prefix)
    }

    fn uninstall(&self, app_id: u32) -> Result<(), UninstallIssue> {
        if !steam_dir(&self.prefix).is_dir() {
            return Err(UninstallIssue::new(UninstallKind::NotSetUp));
        }
        // whether Steam lists the app is the use case's check (TA review S2): one read
        match &self.uninstaller {
            Some(hand_over) => hand_over(app_id),
            None => Err(UninstallIssue::new(UninstallKind::Other)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;
    use std::sync::{Arc, Mutex};

    /// Real files from gate G-1 B0, account values blanked (fixtures/README.md).
    const LIBRARY_FOLDERS: &str = include_str!("fixtures/libraryfolders.vdf");
    const LIBRARY_FOLDERS_EMPTY: &str = include_str!("fixtures/libraryfolders_before_install.vdf");
    const SPACEWAR: &str = include_str!("fixtures/appmanifest_480.acf");
    const REDIST: &str = include_str!("fixtures/appmanifest_228980.acf");

    /// The real Spacewar manifest with one field replaced (exact match of `"key"\t\t"old"`).
    fn with_field(text: &str, key: &str, value: &str) -> String {
        let at = text
            .find(&format!("\t\"{key}\"\t\t\""))
            .unwrap_or_else(|| panic!("{key} in the real manifest"));
        let start = at + key.len() + 6;
        let end = start + text[start..].find('"').unwrap();
        format!("{}{value}{}", &text[..start], &text[end..])
    }

    /// A manifest shaped like the real one (G-1 B0) for another app.
    fn manifest(app_id: u32, name: &str, flags: u32, install_dir: &str) -> String {
        let t = with_field(SPACEWAR, "appid", &app_id.to_string());
        let t = with_field(&t, "name", name);
        let t = with_field(&t, "StateFlags", &flags.to_string());
        let t = with_field(&t, "installdir", install_dir);
        with_field(&t, "SizeOnDisk", &(1000 + app_id as u64).to_string())
    }

    /// Portal 2 (620), installed, shaped like the real manifest.
    fn portal_2() -> String {
        with_field(
            &manifest(620, "Portal 2", 4, "Portal 2"),
            "SizeOnDisk",
            "12800000000",
        )
    }

    /// The real `libraryfolders.vdf` with three more folders: `C:\Games\SteamLibrary`, one on
    /// `Z:` (outside the prefix) and one that climbs out with `..`.
    fn several_libraries() -> String {
        let end = LIBRARY_FOLDERS.trim_end().strip_suffix('}').unwrap();
        format!(
            "{end}\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"C:\\\\Games\\\\SteamLibrary\"\n\t\t\"label\"\t\t\"second\"\n\t\t\"apps\"\n\t\t{{\n\t\t\t\"1145360\"\t\t\"0\"\n\t\t}}\n\t}}\n\t\"2\"\n\t{{\n\t\t\"path\"\t\t\"Z:\\\\Users\\\\someone\\\\SteamLibrary\"\n\t}}\n\t\"3\"\n\t{{\n\t\t\"path\"\t\t\"C:\\\\..\\\\..\\\\outside\"\n\t}}\n}}\n"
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
        fs::write(apps.join("libraryfolders.vdf"), several_libraries()).unwrap();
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
        put(&w.apps, 620, &portal_2());
        let games = read_games(&w.prefix, hidden_ids());
        assert_eq!(games.len(), 1);
        fs::write(w.apps.join("libraryfolders.vdf"), "\"libraryfolders\" {").unwrap();
        assert_eq!(read_games(&w.prefix, hidden_ids()).len(), 1, "malformed");
    }

    #[test]
    fn a_manifest_gives_its_fields_and_must_match_its_file_name() {
        let w = world();
        put(&w.apps, 620, &portal_2());
        let m = read_manifest(&w.apps.join("appmanifest_620.acf"), &steam_root(&w.prefix)).unwrap();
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
        put(&w.apps, 621, &portal_2());
        assert_eq!(
            read_manifest(&w.apps.join("appmanifest_621.acf"), &steam_root(&w.prefix)),
            None
        );
        fs::write(w.apps.join("appmanifest_x.acf"), portal_2()).unwrap();
        assert_eq!(
            read_manifest(&w.apps.join("appmanifest_x.acf"), &steam_root(&w.prefix)),
            None
        );
        fs::write(w.apps.join("appmanifest_620.txt"), portal_2()).unwrap();
        assert_eq!(
            read_manifest(&w.apps.join("appmanifest_620.txt"), &steam_root(&w.prefix)),
            None
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_library_lists_installed_games_once_and_leaves_out_the_rest() {
        let w = world();
        // N = 3 complete games, one of them in the second library folder
        put(&w.apps, 620, &portal_2());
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

    /// A library folder `C:\\<win>` holding one manifest, added to `libraryfolders.vdf`.
    #[cfg(unix)]
    fn add_library(w: &World, win: &str, app_id: u32, name: &str, install_dir: &str) {
        let unix = win.trim_start_matches("C:\\").replace('\\', "/");
        let apps = w.prefix.join("drive_c").join(unix).join("steamapps");
        fs::create_dir_all(&apps).unwrap();
        put(&apps, app_id, &manifest(app_id, name, 4, install_dir));
        let list = w.apps.join("libraryfolders.vdf");
        let text = fs::read_to_string(&list).unwrap();
        let entry = format!(
            "\t\"{app_id}\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            win.replace('\\', "\\\\")
        );
        fs::write(
            &list,
            text.trim_end().trim_end_matches('}').to_string() + &entry,
        )
        .unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_game_or_library_folder_named_config_or_logs_is_still_read() {
        let w = world();
        add_library(&w, "C:\\config\\SteamLibrary", 30, "In Config", "config");
        add_library(&w, "C:\\logs", 40, "In Logs", "logs");
        put(&w.apps, 50, &manifest(50, "Userdata Game", 4, "userdata"));
        let ids: Vec<u32> = read_games(&w.prefix, hidden_ids())
            .iter()
            .map(|g| g.app_id)
            .collect();
        assert_eq!(ids, vec![30, 40, 50]);
    }

    #[cfg(unix)]
    #[test]
    fn nothing_under_the_steam_roots_config_userdata_or_logs_is_read() {
        let w = world();
        add_library(
            &w,
            "C:\\Program Files (x86)\\Steam\\config",
            31,
            "Hidden 1",
            "h1",
        );
        add_library(
            &w,
            "C:\\Program Files (x86)\\Steam\\USERDATA\\123",
            32,
            "Hidden 2",
            "h2",
        );
        add_library(
            &w,
            "C:\\Program Files (x86)\\Steam\\Logs",
            33,
            "Hidden 3",
            "h3",
        );
        assert!(read_games(&w.prefix, hidden_ids()).is_empty());
        assert_eq!(games_stamp(&w.prefix), Some((0, 0)), "not even counted");
    }

    #[cfg(unix)]
    #[test]
    fn the_guard_holds_when_the_data_folder_is_reached_through_a_link() {
        let real = tempfile::tempdir().unwrap();
        let via = tempfile::tempdir().unwrap();
        let link = via.path().join("data");
        std::os::unix::fs::symlink(real.path(), &link).unwrap();
        let prefix = link.join("steam").join("prefix");
        let apps = steam_dir(&prefix).join("steamapps");
        fs::create_dir_all(&apps).unwrap();
        fs::create_dir_all(prefix.join("dosdevices")).unwrap();
        std::os::unix::fs::symlink("../drive_c", prefix.join("dosdevices/c:")).unwrap();
        fs::write(
            apps.join("libraryfolders.vdf"),
            r#""libraryfolders" { "0" { "path" "C:\\Program Files (x86)\\Steam\\config" } }"#,
        )
        .unwrap();
        let hidden = steam_dir(&prefix).join("config/steamapps");
        fs::create_dir_all(&hidden).unwrap();
        put(&hidden, 31, &manifest(31, "Hidden", 4, "h"));
        put(&apps, 620, &portal_2());
        let ids: Vec<u32> = read_games(&prefix, hidden_ids())
            .iter()
            .map(|g| g.app_id)
            .collect();
        assert_eq!(ids, vec![620]);
        assert_eq!(games_stamp(&prefix).map(|s| s.1), Some(1));
    }

    #[cfg(unix)]
    #[test]
    fn a_steamapps_folder_linked_out_of_the_prefix_is_not_read() {
        let w = world();
        let outside = w.prefix.parent().unwrap().join("outside/steamapps");
        fs::create_dir_all(&outside).unwrap();
        put(&outside, 40, &manifest(40, "Outside", 4, "Outside"));
        let lib = w.prefix.join("drive_c/Lib2");
        fs::create_dir_all(&lib).unwrap();
        std::os::unix::fs::symlink(&outside, lib.join("steamapps")).unwrap();
        fs::write(
            w.apps.join("libraryfolders.vdf"),
            r#""libraryfolders" { "1" { "path" "C:\\Lib2" } }"#,
        )
        .unwrap();
        assert!(read_games(&w.prefix, hidden_ids()).is_empty());
        assert_eq!(games_stamp(&w.prefix), Some((0, 0)));
    }

    #[cfg(unix)]
    #[test]
    fn a_common_folder_linked_out_of_the_prefix_lists_no_game() {
        let w = world();
        put(&w.apps, 620, &portal_2());
        let outside = w.prefix.parent().unwrap().join("outside/common");
        fs::create_dir_all(outside.join("Portal 2")).unwrap();
        std::os::unix::fs::symlink(&outside, w.apps.join("common")).unwrap();
        assert!(read_games(&w.prefix, hidden_ids()).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn one_scan_reads_at_most_the_total_cap() {
        let w = world();
        for id in 1..=(MAX_SCAN as u32 / 2 + 10) {
            put(
                &w.apps,
                id,
                &manifest(id, &format!("A{id}"), 4, &format!("A{id}")),
            );
            let b = 100_000 + id;
            put(
                &w.second,
                b,
                &manifest(b, &format!("B{id}"), 4, &format!("B{id}")),
            );
        }
        assert_eq!(read_games(&w.prefix, hidden_ids()).len(), MAX_SCAN);
        assert_eq!(games_stamp(&w.prefix).unwrap().1, MAX_SCAN);
    }

    /// The prefix as gate G-1 B0 left it: the real `libraryfolders.vdf` (one library, `apps`
    /// values "0"), Spacewar and the Steamworks redistributables installed with it.
    fn real_world() -> World {
        let w = world();
        fs::write(w.apps.join("libraryfolders.vdf"), LIBRARY_FOLDERS).unwrap();
        put(&w.apps, 480, SPACEWAR);
        put(&w.apps, 228_980, REDIST);
        fs::create_dir_all(w.apps.join("common/Spacewar")).unwrap();
        fs::create_dir_all(w.apps.join("common/Steamworks Shared")).unwrap();
        w
    }

    #[test]
    fn the_real_g1_prefix_lists_spacewar_only_with_its_manifest_size() {
        let w = real_world();
        let games = read_games(&w.prefix, hidden_ids());
        assert_eq!(games.len(), 1, "{games:?}");
        let g = &games[0];
        assert_eq!((g.app_id, g.name.as_str()), (480, "Spacewar"));
        assert!(g.installed, "StateFlags 4 is fully installed");
        // the size is SizeOnDisk of the manifest, never the "0" of libraryfolders' apps
        assert_eq!(g.size, 1_906_055);
        assert!(g.install_dir.ends_with("steamapps/common/Spacewar"));
        let stamp = games_stamp(&w.prefix).unwrap();
        assert_eq!(stamp.1, 2, "both real manifests are seen");
    }

    #[test]
    fn the_real_redistributables_manifest_is_read_but_never_a_game() {
        let w = real_world();
        let m = read_manifest(
            &w.apps.join("appmanifest_228980.acf"),
            &steam_root(&w.prefix),
        )
        .unwrap();
        assert_eq!(
            m,
            Manifest {
                app_id: 228_980,
                name: "Steamworks Common Redistributables".into(),
                install_dir: "Steamworks Shared".into(),
                state_flags: 4,
                size_on_disk: 83_944_258,
            }
        );
        assert!(is_not_a_game(m.app_id, &m.name, hidden_ids()));
        // hidden by its name too, should the list miss it
        assert!(is_not_a_game(m.app_id, &m.name, &[]));
        assert!(read_games(&w.prefix, &[])
            .iter()
            .all(|g| g.app_id != 228_980));
    }

    #[test]
    fn manifest_keys_are_read_whatever_their_case() {
        let w = world();
        let text = SPACEWAR
            .replace("\"appid\"", "\"AppID\"")
            .replace("\"name\"", "\"Name\"")
            .replace("\"StateFlags\"", "\"stateflags\"")
            .replace("\"installdir\"", "\"InstallDir\"")
            .replace("\"SizeOnDisk\"", "\"SIZEONDISK\"")
            .replace("\"AppState\"", "\"appstate\"");
        put(&w.apps, 480, &text);
        let m = read_manifest(&w.apps.join("appmanifest_480.acf"), &steam_root(&w.prefix)).unwrap();
        assert_eq!(
            (m.app_id, m.state_flags, m.size_on_disk),
            (480, 4, 1_906_055)
        );
        assert_eq!(
            (m.name.as_str(), m.install_dir.as_str()),
            ("Spacewar", "Spacewar")
        );
    }

    #[test]
    fn before_any_install_the_real_prefix_lists_nothing() {
        let w = world();
        fs::write(w.apps.join("libraryfolders.vdf"), LIBRARY_FOLDERS_EMPTY).unwrap();
        assert!(read_games(&w.prefix, hidden_ids()).is_empty());
        assert_eq!(
            library_dirs(&w.prefix),
            vec![fs::canonicalize(steam_dir(&w.prefix)).unwrap()]
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_manifest_hard_linked_to_a_login_file_is_not_read_and_leaks_nothing() {
        use vuretro_core::model::{Settings, SystemView};
        const SENTINEL: &str = "SENTINEL_ACCOUNT_d5b";
        let w = world();
        put(&w.apps, 620, &portal_2());
        let config = steam_dir(&w.prefix).join("config");
        fs::create_dir_all(&config).unwrap();
        let login = config.join("loginusers.vdf");
        fs::write(
            &login,
            format!("\"users\"\n{{\n\t\"76561190000000000\"\n\t{{\n\t\t\"AccountName\"\t\t\"{SENTINEL}\"\n\t}}\n}}\n"),
        )
        .unwrap();
        let linked = w.apps.join("appmanifest_7.acf");
        fs::hard_link(&login, &linked).unwrap();
        let steam = steam_root(&w.prefix);
        // the nlink hardening (TD 4.2 D5b): the hard-linked file is not read at all
        assert!(vdf::read_file(&linked, &steam).is_none());
        assert_eq!(read_manifest(&linked, &steam), None);
        // a normal manifest (one link) still is
        assert!(read_manifest(&w.apps.join("appmanifest_620.acf"), &steam).is_some());
        let games = read_games(&w.prefix, hidden_ids());
        assert_eq!(
            games.iter().map(|g| g.app_id).collect::<Vec<_>>(),
            vec![620]
        );
        // the sentinel is in no game, GameView, payload or issue (the reader writes no log)
        let windows = vuretro_core::registry::by_id("windows").unwrap();
        let systems = [SystemView::new(
            windows,
            &Settings::default(),
            true,
            vec![],
            vec![],
            0,
        )];
        let views = vuretro_core::steam_library::steam_views(&games, &systems, &Default::default());
        let a = SteamLibraryAdapter::at(w.prefix.clone());
        let issue = a.uninstall(7).unwrap_err();
        let seen = format!(
            "{games:?} {} {} {:?}",
            serde_json::to_string(&views).unwrap(),
            serde_json::to_string(&issue).unwrap(),
            a.games_stamp()
        );
        assert!(!seen.contains(SENTINEL), "{seen}");
        assert_eq!(
            fs::read_to_string(&login)
                .unwrap()
                .matches(SENTINEL)
                .count(),
            1
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_game_folder_that_is_a_link_is_not_listed() {
        let w = world();
        put(&w.apps, 620, &portal_2());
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
        put(&w.apps, 620, &portal_2());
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
        put(&w.apps, 620, &portal_2());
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
        // TA review S2: whether Steam lists the app is the use case's check (one read of the
        // manifests), not the adapter's
    }

    #[test]
    fn until_slice_1_lands_uninstall_without_its_command_says_other() {
        let w = world();
        put(&w.apps, 620, &portal_2());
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
