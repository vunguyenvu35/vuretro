//! SEC-AUDIT-1.3, R14: when the linked folder is no longer known, the folders of its Windows games,
//! with their saves, are never offered for cleaning and never cleaned. The real `App`, the real
//! adapters and made-up files in a temporary folder. The names N10 to N22 are those of
//! docs/03-design/SEC-AUDIT-1.3/tech-design.md, section 6.
use std::fs;
use std::path::{Path, PathBuf};
use vuretro_core::backup::BackupOptions;
use vuretro_core::model::Settings;
use vuretro_core::ports::{NativeInstaller, Store};
use vuretro_core::{paths::Paths, service::App};
use vuretro_library::adapters::*;

/// A data folder with the folders of two games: `road-rash`, whose game is in the linked folder
/// `linked`, and `old-game`, which no game uses.
struct Bed {
    dir: tempfile::TempDir,
    paths: Paths,
}
impl Bed {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let b = Bed { dir, paths };
        for id in ["road-rash", "old-game"] {
            fs::create_dir_all(b.game(id).join("prefix")).unwrap();
            fs::write(b.game(id).join("prefix/save"), vec![1u8; 9000]).unwrap();
        }
        b.folder("linked", "Road Rash.pcgame");
        b
    }
    /// With this text as `settings.json`; `LINK` in it stands for the linked folder.
    fn with(settings: &str) -> Self {
        let b = Bed::new();
        fs::write(b.paths.settings_file(), b.text(settings)).unwrap();
        b
    }
    fn text(&self, settings: &str) -> String {
        let link = serde_json::to_string(&self.link("linked")).unwrap();
        settings.replace("LINK", &link)
    }
    fn link(&self, name: &str) -> String {
        self.dir.path().join(name).to_str().unwrap().into()
    }
    fn folder(&self, name: &str, game: &str) {
        let pc = self.dir.path().join(name).join("pc");
        fs::create_dir_all(&pc).unwrap();
        fs::write(pc.join(game), "{}").unwrap();
    }
    fn game(&self, id: &str) -> PathBuf {
        self.paths.native_dir().join("pc").join(id)
    }
    /// A new App each time: a start of the app.
    fn app(&self) -> App {
        let p = self.paths.clone();
        App::new(
            p.clone(),
            Box::new(JsonStore::new(p.clone())),
            Box::new(FsCatalog::new(p.clone())),
            Box::new(FsLocator::new(p.clone())),
            Box::new(ProcessLauncher::new(p.clone())),
        )
        .with_native_installer(Box::new(RoadRashInstaller::new(p.clone())))
        .with_archive(Box::new(ZipBackup::new(p)))
    }
    fn marked(&self, id: &str) -> bool {
        self.game(id).join("kept").is_file()
    }
    #[track_caller]
    fn both_marked(&self, yes: bool) {
        assert_eq!(
            (self.marked("road-rash"), self.marked("old-game")),
            (yes, yes)
        );
    }
    fn settings_text(&self) -> String {
        fs::read_to_string(self.paths.settings_file()).unwrap()
    }
    fn log(&self) -> String {
        fs::read_to_string(self.paths.logs_dir().join("data.log")).unwrap_or_default()
    }
    /// Nothing is offered, and asking for it by name is refused.
    #[track_caller]
    fn nothing_to_clean(&self, app: &App) {
        assert_eq!(offered(app), Vec::<String>::new());
        for id in ["road-rash", "old-game"] {
            assert!(app.clean_storage(&format!("leftover:{id}")).is_err());
            assert!(self.game(id).join("prefix/save").is_file(), "{id}");
        }
    }
}

fn offered(app: &App) -> Vec<String> {
    let items = app.storage_report().items;
    items
        .into_iter()
        .filter(|i| i.group == "leftover")
        .map(|i| i.label)
        .collect()
}

const HEALTHY: &str = r#"{"rom_dir": LINK}"#;
const DAMAGED: [&str; 3] = [
    r#"{"rom_dir": 5, "fetch_art": true}"#,
    r#"{"rom_dir": LINK, "fetch_art": tr"#,
    "",
];

/// N10, REQ-DATA-19a
#[test]
fn damaged_settings_never_make_a_game_look_left_behind() {
    for text in DAMAGED {
        let b = Bed::with(text);
        b.nothing_to_clean(&b.app());
    }
    let b = Bed::new();
    fs::create_dir(b.paths.settings_file()).unwrap(); // cannot be opened as a file
    b.nothing_to_clean(&b.app());
}

/// N11, REQ-DATA-19b
#[test]
fn nor_after_the_settings_were_saved_again_and_the_app_was_restarted() {
    for text in DAMAGED {
        let b = Bed::with(text);
        b.app().set_fetch_art(true);
        assert!(b.settings_text().contains("\"rom_dir\": null"));
        b.nothing_to_clean(&b.app());
        b.both_marked(true);
    }
    let b = Bed::new();
    fs::create_dir(b.paths.settings_file()).unwrap();
    b.app().set_fetch_art(true);
    fs::remove_dir(b.paths.settings_file()).unwrap();
    b.app().set_fetch_art(true);
    b.nothing_to_clean(&b.app());
}

/// N12, REQ-DATA-19c
#[test]
fn missing_settings_mark_the_game_folders_and_nothing_else() {
    let b = Bed::new();
    fs::create_dir_all(b.game(".arc-1")).unwrap();
    fs::create_dir_all(b.game("Not An Id")).unwrap();
    fs::write(b.game("a-file"), "x").unwrap();
    let outside = b.dir.path().join("outside");
    fs::create_dir(&outside).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, b.game("a-link")).unwrap();
    let store = JsonStore::new(b.paths.clone());
    let s = store.load_settings();
    store.save_settings(&s);
    b.both_marked(true);
    assert!(!b.game(".arc-1").join("kept").exists());
    assert!(!b.game("Not An Id").join("kept").exists());
    assert_eq!(fs::read(b.game("a-file")).unwrap(), b"x");
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    assert_eq!(fs::read(b.game("old-game").join("kept")).unwrap(), b"");
    b.nothing_to_clean(&b.app());
}

/// N13, REQ-DATA-19d
#[cfg(unix)]
#[test]
fn without_the_marks_the_settings_are_not_saved() {
    use std::os::unix::fs::PermissionsExt;
    for text in [HEALTHY, DAMAGED[0]] {
        let b = Bed::with(text);
        let chmod = |mode| {
            fs::set_permissions(b.game("old-game"), fs::Permissions::from_mode(mode)).unwrap();
        };
        chmod(0o555);
        if fs::write(b.game("old-game").join("try"), "").is_ok() {
            return; // root writes everywhere
        }
        let app = b.app();
        app.set_rom_dir(None);
        assert_eq!(b.settings_text(), b.text(text), "the old file is unchanged");
        assert!(b
            .log()
            .contains(" settings.json: not saved, PermissionDenied"));
        assert!(b.marked("road-rash"), "the others are marked all the same");
        b.nothing_to_clean(&app);
        // a new start: the healthy file still names the linked folder, so its game is known again
        // and only what no game uses is offered
        let rest: &[&str] = if text == HEALTHY { &["old-game"] } else { &[] };
        assert_eq!(offered(&b.app()), rest);
        chmod(0o755);
        app.set_rom_dir(None);
        assert!(b.settings_text().contains("\"rom_dir\": null"));
        b.both_marked(true);
    }
}

/// R14, R9: a restored file is good and may never be saved, so a mark that could not be made when it
/// was loaded is told at once, not only by the next save.
#[cfg(unix)]
#[test]
fn marks_that_cannot_be_made_at_a_load_are_logged() {
    use std::os::unix::fs::PermissionsExt;
    let b = Bed::with(DAMAGED[0]);
    let chmod = |mode| {
        fs::set_permissions(b.game("old-game"), fs::Permissions::from_mode(mode)).unwrap();
    };
    chmod(0o555);
    if fs::write(b.game("old-game").join("try"), "").is_ok() {
        return; // root writes everywhere
    }
    let line = " settings.json: games not marked, PermissionDenied";
    let store = JsonStore::new(b.paths.clone());
    store.load_settings();
    assert_eq!(b.log().matches(line).count(), 1, "{}", b.log());
    assert!(!b.log().contains("not saved"));
    assert!(!b.log().contains("old-game"), "no name of a game");
    chmod(0o755);
    store.load_settings();
    b.both_marked(true);
    assert_eq!(b.log().matches(line).count(), 1, "{}", b.log());
}

/// N14, REQ-DATA-19e
#[test]
fn a_linked_folder_that_is_changed_or_removed_marks_the_games_first() {
    for to in [None, Some("other")] {
        let b = Bed::with(HEALTHY);
        b.folder("other", "Another.pcgame");
        let app = b.app();
        app.set_fetch_art(true);
        app.set_rom_dir(Some(b.link("linked")));
        b.both_marked(false);
        app.set_rom_dir(to.map(|n| b.link(n)));
        b.both_marked(true);
        b.nothing_to_clean(&app);
        b.nothing_to_clean(&b.app());
    }
    // a first link takes nothing away
    let b = Bed::with("{}");
    b.app().set_rom_dir(Some(b.link("linked")));
    b.both_marked(false);
    assert_eq!(offered(&b.app()), ["old-game"]);
}

/// N14 for a restore: the restored file is good, so the marks are made at once, before any save.
#[test]
fn a_restore_that_drops_the_linked_folder_marks_the_games() {
    let b = Bed::with("{}");
    let zip = b.link("b.zip");
    let backup = || BackupOptions {
        saves: false,
        covers: false,
    };
    b.app().create_backup(&zip, backup()).unwrap();
    fs::write(b.paths.settings_file(), b.text(HEALTHY)).unwrap();
    let app = b.app();
    b.both_marked(false);
    app.restore_backup(&zip).unwrap();
    b.nothing_to_clean(&app);
    b.both_marked(true);

    // a backup with the same link changes nothing
    let b = Bed::with(HEALTHY);
    let zip = b.link("b.zip");
    let app = b.app();
    app.create_backup(&zip, backup()).unwrap();
    app.restore_backup(&zip).unwrap();
    b.both_marked(false);
}

/// The second check of the design, 2a, by itself: it must hold also when no mark could be made.
/// N15, REQ-DATA-19f, and the settings files that say nothing certain.
#[test]
fn the_library_counts_as_unknown_when_the_settings_file_says_so() {
    let left = |b: &Bed, library: &[PathBuf]| {
        let installer = RoadRashInstaller::new(b.paths.clone());
        let offers = installer
            .storage_report(Some(library))
            .items
            .iter()
            .filter(|i| i.group == "leftover")
            .count();
        // asked for a name that is no folder: nothing is deleted, only the answer counts
        let refused = installer
            .clean_storage("leftover:no-such-folder", Some(library))
            .is_err();
        assert_eq!(offers == 0, refused, "the report and the cleaning agree");
        offers
    };
    let road_rash = |b: &Bed| Path::new(&b.link("linked")).join("pc/Road Rash.pcgame");
    // missing, damaged, newer without a link that we can read
    assert_eq!(left(&Bed::new(), &[]), 0);
    for text in DAMAGED.into_iter().chain([r#"{"theme": 1}"#]) {
        assert_eq!(left(&Bed::with(text), &[]), 0, "{text}");
    }
    let b = Bed::new();
    fs::create_dir(b.paths.settings_file()).unwrap();
    assert_eq!(left(&b, &[]), 0);
    // the file names a folder that is not there, or whose game is not in the list
    let b = Bed::with(HEALTHY);
    assert_eq!(left(&b, &[]), 0);
    assert_eq!(left(&b, &["/roms/pc/Other.pcgame".into()]), 0);
    assert_eq!(left(&b, &[road_rash(&b)]), 1);
    let b = Bed::with(HEALTHY);
    fs::remove_dir_all(b.link("linked")).unwrap();
    assert_eq!(left(&b, &[]), 0);
    // a linked folder without Windows games hides nothing
    let b = Bed::with(HEALTHY);
    fs::remove_file(road_rash(&b)).unwrap();
    fs::write(Path::new(&b.link("linked")).join("a.nes"), "x").unwrap();
    assert_eq!(left(&b, &[]), 2);
}

/// N16, REQ-DATA-19g
#[test]
fn with_healthy_settings_a_folder_left_behind_is_cleaned_as_before() {
    let b = Bed::with(HEALTHY);
    let app = b.app();
    assert_eq!(offered(&app), ["old-game"]);
    assert!(app.clean_storage("leftover:road-rash").is_err());
    assert!(app.clean_storage("leftover:old-game").unwrap() >= 9000);
    assert!(!b.game("old-game").exists());
    assert!(b.game("road-rash/prefix/save").is_file());
    assert!(!b.marked("road-rash"));
}

/// N20, REQ-DATA-19h
#[test]
fn removing_a_marked_game_from_the_library_deletes_its_folder() {
    let b = Bed::new();
    let pc = b.paths.roms_dir().join("pc");
    fs::create_dir_all(&pc).unwrap();
    let entry = pc.join("Old Game.pcgame");
    fs::write(&entry, "{}").unwrap();
    let app = b.app();
    app.set_fetch_art(true);
    b.both_marked(true);
    app.remove_rom(entry.to_str().unwrap()).unwrap();
    assert!(!b.game("old-game").exists());
    assert!(b.marked("road-rash"), "another game keeps its folder");
    assert!(b.game("road-rash/prefix/save").is_file());
}

/// N22, REQ-DATA-19i
#[test]
fn newer_settings_without_a_readable_link_mark_the_games() {
    let b = Bed::with(r#"{"folders": ["/made-up"]}"#);
    let app = b.app();
    b.nothing_to_clean(&app);
    app.set_fetch_art(true);
    b.both_marked(true);
    b.nothing_to_clean(&b.app());

    let b = Bed::with(r#"{"rom_dir": LINK, "theme": "dark"}"#);
    let app = b.app();
    app.set_fetch_art(true);
    b.both_marked(false);
    assert_eq!(offered(&app), ["old-game"]);
}

/// Settings that were never loaded are looked at before the first save, as the library is.
#[test]
fn a_save_without_a_load_also_marks_the_games() {
    let b = Bed::with(HEALTHY);
    JsonStore::new(b.paths.clone()).save_settings(&Settings::default());
    b.both_marked(true);
}
