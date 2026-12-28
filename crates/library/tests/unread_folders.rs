//! SCAN-UNREADABLE-1: a folder that cannot be listed is not an empty one. While any part of the
//! library cannot be read, no folder of a Windows game, with its saves, is offered for cleaning or
//! cleaned. The real `App`, the real adapters and made-up files in a temporary folder. The names L1
//! to L10 are those of docs/03-design/SCAN-UNREADABLE-1/tech-design.md, section 5.
use std::fs;
use std::path::{Path, PathBuf};
use vuretro_core::ports::NativeInstaller;
use vuretro_core::{paths::Paths, service::App};
use vuretro_library::adapters::*;

const ROAD_RASH: &str = "pc/Road Rash.pcgame";
const OWN_GAME: &str = "pc/Own Game.pcgame";

/// A data folder with the folders of three games, each with a save: `road-rash`, whose game is in
/// the linked folder, `own-game`, whose game is in `roms/`, and `old-game`, which no game uses.
struct Bed {
    dir: tempfile::TempDir,
    paths: Paths,
}
impl Bed {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let b = Bed { dir, paths };
        for id in ["road-rash", "own-game", "old-game"] {
            write(&b.save(id), &"s".repeat(9000));
        }
        write(&b.linked().join(ROAD_RASH), "{}");
        write(&b.roms().join(OWN_GAME), "{}");
        b.link_to(Some(&b.linked()));
        b
    }
    /// A library with no linked folder.
    fn unlinked() -> Self {
        let b = Bed::new();
        b.link_to(None);
        b
    }
    fn link_to(&self, folder: Option<&Path>) {
        let settings = serde_json::json!({ "rom_dir": folder });
        write(&self.paths.settings_file(), &settings.to_string());
    }
    fn linked(&self) -> PathBuf {
        self.dir.path().join("linked")
    }
    fn roms(&self) -> PathBuf {
        self.paths.roms_dir()
    }
    fn save(&self, id: &str) -> PathBuf {
        self.paths
            .native_dir()
            .join("pc")
            .join(id)
            .join("prefix/save")
    }
    fn app(&self) -> App {
        let p = self.paths.clone();
        App::new(
            p.clone(),
            Box::new(JsonStore::new(p.clone())),
            Box::new(FsCatalog::new(p.clone())),
            Box::new(FsLocator::new(p.clone())),
            Box::new(ProcessLauncher::new(p.clone())),
        )
        .with_native_installer(Box::new(RoadRashInstaller::new(p)))
    }
    /// The lines of the log about a library that is not known.
    fn told(&self) -> Vec<String> {
        fs::read_to_string(self.paths.logs_dir().join("data.log"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once(" library not known: "))
            .map(|(_, what)| what.to_string())
            .collect()
    }
    /// Nothing is offered, and Clean refuses each folder by its name.
    #[track_caller]
    fn not_known(&self) {
        let app = self.app();
        assert_eq!(offered(&app), Vec::<String>::new());
        self.refused(&app);
        assert_eq!(self.told().len(), 1, "one line says why: {:?}", self.told());
    }
    #[track_caller]
    fn refused(&self, app: &App) {
        for id in ["road-rash", "own-game", "old-game"] {
            let e = app.clean_storage(&format!("leftover:{id}")).unwrap_err();
            assert!(e.contains("cannot be read completely"), "{id}: {e}");
            assert!(self.save(id).is_file(), "{id}");
        }
    }
    /// The healthy library: what no game uses is offered, and only that.
    #[track_caller]
    fn known(&self) {
        assert_eq!(offered(&self.app()), ["old-game"]);
        assert_eq!(self.told(), Vec::<String>::new());
    }
}

fn write(file: &Path, text: &str) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn offered(app: &App) -> Vec<String> {
    let items = app.storage_report().items;
    items
        .into_iter()
        .filter(|i| i.group == "leftover")
        .map(|i| i.label)
        .collect()
}

/// A folder that nobody may list until this is dropped.
#[cfg(unix)]
struct Closed(PathBuf);
#[cfg(unix)]
impl Closed {
    /// `None` for root, who may list everything.
    fn new(folder: &Path) -> Option<Self> {
        chmod(folder, 0o000);
        let closed = Closed(folder.to_path_buf());
        fs::read_dir(folder).is_err().then_some(closed)
    }
}
#[cfg(unix)]
impl Drop for Closed {
    fn drop(&mut self) {
        chmod(&self.0, 0o755);
    }
}
#[cfg(unix)]
fn chmod(folder: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
}

/// L1, REQ-LO-03a
#[cfg(unix)]
#[test]
fn a_linked_folder_that_cannot_be_listed_hides_no_game() {
    let b = Bed::new();
    let Some(_closed) = Closed::new(&b.linked()) else {
        return;
    };
    b.not_known();
}

/// L2, REQ-LO-03a
#[cfg(unix)]
#[test]
fn nor_does_a_subfolder_or_the_own_library() {
    for folder in ["linked/pc", "data/roms", "data/roms/pc"] {
        let b = Bed::new();
        let Some(_closed) = Closed::new(&b.dir.path().join(folder)) else {
            return;
        };
        b.not_known();
        assert!(b.told()[0].contains(folder), "{:?}", b.told());
    }
    // deep in a folder that has no Windows game that we could see
    let b = Bed::new();
    let deep = b.linked().join("a/b/c");
    fs::create_dir_all(&deep).unwrap();
    let Some(_closed) = Closed::new(&deep) else {
        return;
    };
    b.not_known();
}

/// L3, REQ-LO-03b
#[cfg(unix)]
#[test]
fn a_folder_that_closes_after_the_offer_stops_the_cleaning() {
    for folder in ["linked", "linked/pc", "data/roms"] {
        let b = Bed::new();
        let app = b.app();
        assert_eq!(offered(&app), ["old-game"]);
        let Some(_closed) = Closed::new(&b.dir.path().join(folder)) else {
            return;
        };
        b.refused(&app);
    }
}

/// A folder that could not be listed when the games were looked up, but can be a moment later, when
/// it is checked: the games that were missed do not look removed.
#[test]
fn a_game_that_the_list_missed_is_not_left_behind() {
    let b = Bed::new();
    let installer = RoadRashInstaller::new(b.paths.clone());
    let own = b.roms().join(OWN_GAME);
    let linked = b.linked().join(ROAD_RASH);
    let offers = |library: &[PathBuf]| {
        let items = installer.storage_report(Some(library)).items;
        items.iter().filter(|i| i.group == "leftover").count()
    };
    assert_eq!(offers(&[own.clone(), linked.clone()]), 1);
    assert_eq!(offers(&[linked]), 0, "one of roms/ is missed");
    assert_eq!(offers(&[own]), 0, "one of the linked folder is missed");
}

/// L4, REQ-LO-03c
#[test]
fn a_missing_or_empty_folder_is_not_known() {
    let b = Bed::new();
    fs::remove_dir_all(b.linked()).unwrap();
    b.not_known();
    assert!(b.told()[0].contains("linked, NotFound"), "{:?}", b.told());

    let b = Bed::new();
    fs::remove_dir_all(b.linked()).unwrap();
    fs::create_dir(b.linked()).unwrap();
    b.not_known();

    for b in [Bed::new(), Bed::unlinked()] {
        fs::remove_dir_all(b.roms()).unwrap();
        b.not_known();
        fs::write(b.roms(), "a file, not a folder").unwrap();
        assert_eq!(offered(&b.app()), Vec::<String>::new());
    }
}

/// L4: the own library may be empty beside a good linked folder, but not alone.
#[test]
fn an_empty_own_library_is_normal_only_beside_a_linked_folder() {
    for pc in [false, true] {
        let empty = |b: &Bed| {
            fs::remove_dir_all(b.roms()).unwrap();
            fs::create_dir_all(if pc { b.roms().join("pc") } else { b.roms() }).unwrap();
        };
        let b = Bed::new();
        empty(&b);
        let mut left = offered(&b.app());
        left.sort();
        assert_eq!(left, ["old-game", "own-game"]);
        let b = Bed::unlinked();
        empty(&b);
        b.not_known();
    }
}

/// L5, REQ-LO-03d
#[cfg(unix)]
#[test]
fn a_link_that_leads_nowhere_is_not_known_and_a_circle_does_not_count() {
    use std::os::unix::fs::symlink;
    for folder in ["linked", "data/roms"] {
        let b = Bed::new();
        symlink("/no/such/drive", b.dir.path().join(folder).join("more")).unwrap();
        b.not_known();
        assert!(b.told()[0].contains(&format!("{folder}/more, NotFound")));
    }
    // the linked folder is itself such a link: a drive that is gone
    let b = Bed::new();
    let drive = b.dir.path().join("drive");
    fs::rename(b.linked(), &drive).unwrap();
    symlink(&drive, b.linked()).unwrap();
    // its games have the path of the link, so all is as before
    b.known();
    fs::rename(&drive, b.dir.path().join("away")).unwrap();
    b.not_known();

    let b = Bed::new();
    symlink(b.linked(), b.linked().join("pc/again")).unwrap();
    symlink(b.roms(), b.roms().join("again")).unwrap();
    b.known();
    // links that only lead to one another lead nowhere
    symlink(b.linked().join("y"), b.linked().join("x")).unwrap();
    symlink(b.linked().join("x"), b.linked().join("y")).unwrap();
    b.not_known();
}

/// L6, REQ-LO-03e
#[cfg(unix)]
#[test]
fn folders_of_the_system_may_be_closed() {
    let b = Bed::new();
    let mut closed = Vec::new();
    for name in [
        ".Trashes",
        ".Spotlight-V100",
        ".fseventsd",
        ".DocumentRevisions-V100",
        ".TemporaryItems",
        "System Volume Information",
        "$RECYCLE.BIN",
        "lost+found",
    ] {
        fs::create_dir(b.linked().join(name)).unwrap();
        closed.push(Closed::new(&b.linked().join(name)));
    }
    // the same one folder down, as on a drive in a linked folder, and with other capitals
    fs::create_dir_all(b.linked().join("drive/$Recycle.Bin/S-1")).unwrap();
    closed.push(Closed::new(&b.linked().join("drive/$Recycle.Bin/S-1")));
    b.known();
    // a name that only begins like one is an ordinary folder
    fs::create_dir(b.linked().join(".Trashes 2")).unwrap();
    let Some(_closed) = Closed::new(&b.linked().join(".Trashes 2")) else {
        return;
    };
    b.not_known();
}

/// L7, REQ-LO-03f
#[test]
fn a_scan_forgets_nothing_and_the_games_come_back() {
    let b = Bed::new();
    let entry = b.linked().join(ROAD_RASH);
    let key = entry.to_str().unwrap();
    let library = serde_json::json!({
        key: { "last_played": 5, "play_secs": 7200, "favorite": true }
    });
    write(&b.paths.library_file(), &library.to_string());
    let before = fs::read(b.paths.library_file()).unwrap();
    let app = b.app();
    let game = || {
        let all = app.overview().games;
        let g = all.iter().find(|g| g.path == key)?;
        Some((g.play_secs, g.favorite))
    };
    assert_eq!(game(), Some((7200, true)));
    let away = b.dir.path().join("away");
    fs::rename(b.linked(), &away).unwrap();
    assert_eq!(game(), None);
    fs::create_dir(b.linked()).unwrap();
    assert_eq!(game(), None);
    assert_eq!(offered(&app), Vec::<String>::new());
    fs::remove_dir(b.linked()).unwrap();
    fs::rename(&away, b.linked()).unwrap();
    assert_eq!(game(), Some((7200, true)));
    #[cfg(unix)]
    {
        let closed = Closed::new(&b.linked());
        if closed.is_some() {
            assert_eq!(game(), None);
        }
        drop(closed);
        assert_eq!(game(), Some((7200, true)));
    }
    assert_eq!(fs::read(b.paths.library_file()).unwrap(), before);
    assert_eq!(offered(&app), ["old-game"]);
}

/// L8, REQ-LO-03g
#[test]
fn in_a_healthy_library_what_is_left_behind_is_cleaned() {
    for b in [Bed::new(), Bed::unlinked()] {
        if b.app().overview().games.len() == 1 {
            // without the linked folder its game is no longer one of the library
            fs::remove_dir_all(b.save("road-rash").parent().unwrap().parent().unwrap()).unwrap();
        }
        b.known();
        let app = b.app();
        assert!(app.clean_storage("leftover:own-game").is_err());
        assert!(app.clean_storage("leftover:old-game").unwrap() >= 9000);
        assert!(!b.save("old-game").exists());
        assert!(b.save("own-game").is_file());
    }
}

/// L9, REQ-LO-03h
#[test]
fn files_that_the_system_makes_do_not_count_as_files() {
    let b = Bed::new();
    fs::remove_dir_all(b.linked()).unwrap();
    for file in [
        ".DS_Store",
        ".localized",
        "._x",
        "Thumbs.db",
        "desktop.ini",
        ".Trashes/y",
        "sub/.DS_Store",
        "drive/System Volume Information/z",
    ] {
        write(&b.linked().join(file), "x");
    }
    fs::create_dir_all(b.linked().join("empty")).unwrap();
    b.not_known();

    let b2 = Bed::new();
    fs::remove_dir_all(b2.linked()).unwrap();
    fs::rename(b.linked(), b2.linked()).unwrap();
    write(&b2.linked().join("sub/notes.txt"), "x");
    let mut left = offered(&b2.app());
    left.sort();
    assert_eq!(
        left,
        ["old-game", "road-rash"],
        "one ordinary file is enough"
    );
}

/// L10, REQ-LO-03i. In a process of its own, whose home folder is the temporary one.
#[cfg(unix)]
#[test]
fn the_log_says_once_which_folder_it_is() {
    const CHILD: &str = "VURETRO_TEST_HOME_IS_THE_BED";
    if std::env::var_os(CHILD).is_none() {
        let home = tempfile::tempdir().unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "the_log_says_once_which_folder_it_is"])
            .env("HOME", home.path())
            .env("TMPDIR", home.path())
            .env(CHILD, "1")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && text.contains("1 passed"), "{text}");
        return;
    }
    let b = Bed::new();
    let bed = b.dir.path().file_name().unwrap().to_str().unwrap();
    let app = b.app();
    let look = || {
        for _ in 0..3 {
            assert_eq!(offered(&app), Vec::<String>::new());
            assert!(app.clean_storage("leftover:old-game").is_err());
        }
    };
    let sub = format!("~/{bed}/linked/pc, PermissionDenied");
    let Some(closed) = Closed::new(&b.linked().join("pc")) else {
        return;
    };
    look();
    assert_eq!(b.told().len(), 1, "{:?}", b.told());
    assert!(b.told()[0].starts_with(&sub), "{:?}", b.told());
    // another reason
    let roms = Closed::new(&b.roms());
    drop(closed);
    look();
    assert_eq!(b.told().len(), 2, "{:?}", b.told());
    assert!(b.told()[1].starts_with(&format!("~/{bed}/data/roms, PermissionDenied")));
    // all well, then the same reason again
    drop(roms);
    assert_eq!(offered(&app), ["old-game"]);
    assert_eq!(b.told().len(), 2);
    let roms = Closed::new(&b.roms());
    look();
    assert_eq!(b.told().len(), 3, "{:?}", b.told());
    drop(roms);
    let _closed = Closed::new(&b.linked().join("pc"));
    look();
    assert_eq!(b.told().len(), 4, "{:?}", b.told());
    // the logs are cleaned: the reason is told in the new one
    app.clean_storage("logs").unwrap();
    look();
    assert_eq!(b.told().len(), 1, "{:?}", b.told());
    // a name cannot make a line of its own
    let odd = b.linked().join("a\nb");
    fs::create_dir(&odd).unwrap();
    let _odd = Closed::new(&odd);
    look();
    assert_eq!(b.told().len(), 2, "{:?}", b.told());
    assert!(b.told()[1].contains("/linked/a"), "the first by name");
    assert!(b.told()[1].contains("PermissionDenied"), "{:?}", b.told());
    let log = fs::read_to_string(b.paths.logs_dir().join("data.log")).unwrap();
    assert!(!log.contains(b.dir.path().to_str().unwrap()), "{log}");
}

/// L10: a line that the log could not take is written at a later look.
#[test]
fn a_log_that_cannot_be_written_is_tried_again() {
    let b = Bed::new();
    fs::remove_dir_all(b.linked()).unwrap();
    let log = b.paths.logs_dir().join("data.log");
    fs::create_dir_all(&log).unwrap();
    let app = b.app();
    assert_eq!(offered(&app), Vec::<String>::new());
    fs::remove_dir(&log).unwrap();
    assert_eq!(offered(&app), Vec::<String>::new());
    assert_eq!(b.told().len(), 1, "{:?}", b.told());
}

/// A real drive, made from a small disk image, that is mounted on the linked folder and then gone:
/// its folder is still there, and empty.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "makes and mounts a disk image of 4 MB; run it by name"]
fn a_drive_that_is_gone_takes_no_game_with_it() {
    use std::os::unix::fs::MetadataExt;
    fn hdiutil(args: &[&str]) {
        let out = std::process::Command::new("/usr/bin/hdiutil")
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    }
    struct Mounted(String);
    impl Mounted {
        fn new(image: &str, at: &Path) -> Self {
            let at = at.to_str().unwrap();
            hdiutil(&["attach", "-nobrowse", "-mountpoint", at, image]);
            Mounted(at.into())
        }
    }
    impl Drop for Mounted {
        fn drop(&mut self) {
            hdiutil(&["detach", &self.0]);
        }
    }
    let b = Bed::new();
    fs::remove_dir_all(b.linked()).unwrap();
    fs::create_dir(b.linked()).unwrap();
    let image = b.dir.path().join("drive.dmg");
    let image = image.to_str().unwrap();
    hdiutil(&[
        "create", "-size", "4m", "-fs", "HFS+", "-volname", "VR-SCAN", image,
    ]);
    let is_mounted =
        || fs::metadata(b.linked()).unwrap().dev() != fs::metadata(b.dir.path()).unwrap().dev();
    let drive = Mounted::new(image, &b.linked());
    assert!(is_mounted(), "nothing is written before the drive is there");
    write(&b.linked().join(ROAD_RASH), "{}");
    b.known();
    drop(drive);
    assert!(!is_mounted() && b.linked().is_dir());
    b.not_known();
    let app = b.app();
    let drive = Mounted::new(image, &b.linked());
    assert!(is_mounted());
    assert_eq!(offered(&app), ["old-game"], "plugged in again");
    drop(drive);
    b.refused(&app);
}

/// The time budget of the design, section 4: at most twice the time of before for the Disk space
/// page with 5,000 files, and the library page as before.
#[test]
#[ignore = "measures time; run it by name, in a release build"]
fn what_a_look_costs() {
    let b = Bed::new();
    for i in 0..2500 {
        write(&b.linked().join(format!("snes/{}/g{i}.sfc", i % 50)), "x");
        write(&b.roms().join(format!("nes/g{i}.nes")), "x");
    }
    let app = b.app();
    let median = |look: &dyn Fn()| {
        let mut times: Vec<_> = (0..41)
            .map(|_| {
                let start = std::time::Instant::now();
                look();
                start.elapsed()
            })
            .collect();
        times.sort();
        times[20]
    };
    let library = median(&|| drop(app.overview()));
    let page = median(&|| drop(app.storage_report()));
    println!("5,000 files, median of 41: library page {library:?}, Disk space {page:?}");
}
