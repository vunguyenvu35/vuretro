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
        // the app's own library: without it nothing is known completely (SCAN-UNREADABLE-1)
        fs::create_dir_all(b.paths.roms_dir()).unwrap();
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

/// A backup with these entries, in this order. The entry whose content holds `BREAK` is damaged: it
/// can be found but not read.
fn backup_of(b: &Bed, entries: &[(&str, &str)]) -> String {
    use std::io::Write;
    let path = b.link("made.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let plain =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let manifest = r#"{"format": 1, "app_version": "0", "created": 0, "includes": []}"#;
    for (name, text) in [("manifest.json", manifest)].iter().chain(entries) {
        zip.start_file(*name, plain).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    let mut bytes = fs::read(&path).unwrap();
    if let Some(at) = bytes.windows(5).position(|w| w == b"BREAK") {
        bytes[at] = b'X';
        fs::write(&path, bytes).unwrap();
    }
    path
}

const OLD_LIBRARY: &str = r#"{"/a": {"last_played": 1, "play_secs": 2, "favorite": true}}"#;

/// N25, REQ-DATA-19j
#[test]
fn a_restore_that_fails_halfway_keeps_the_old_settings_and_protects_the_games() {
    let cases = [
        ("{}", "{}", "BREAK"),
        ("{}", r#"{"BREAK": {}}"#, "a save"),
        (r#"{"fetch_art": "BREAK"}"#, "{}", "a save"),
    ];
    for (settings, library, save) in cases {
        let b = Bed::with(HEALTHY);
        fs::write(b.paths.library_file(), OLD_LIBRARY).unwrap();
        let zip = backup_of(
            &b,
            &[
                ("data/settings.json", settings),
                ("data/library.json", library),
                ("data/config/game.json", "{}"),
                ("data/saves/z.srm", save),
            ],
        );
        let app = b.app();
        app.restore_backup(&zip).unwrap_err();
        assert_eq!(b.settings_text(), b.text(HEALTHY), "{settings}");
        assert_eq!(
            fs::read_to_string(b.paths.library_file()).unwrap(),
            OLD_LIBRARY
        );
        assert!(!offered(&app).contains(&"road-rash".to_string()));
        assert!(!offered(&b.app()).contains(&"road-rash".to_string()));
        let settings_bad = settings.contains("BREAK");
        b.both_marked(!settings_bad);
        if settings_bad {
            assert!(!b.paths.data_dir().join("config/game.json").exists());
            assert!(!b.paths.data_dir().join("saves/z.srm").exists());
        }
    }
}

/// N25: the settings that count are the last ones of the backup, under any spelling of the path.
#[test]
fn a_restore_puts_the_settings_last_whatever_their_place_and_spelling() {
    let b = Bed::with(HEALTHY);
    let zip = backup_of(
        &b,
        &[
            ("data/settings.json", &b.text(HEALTHY)),
            ("data/settings.json/.", "{}"),
            ("data/library.json", "{}"),
        ],
    );
    let app = b.app();
    app.restore_backup(&zip).unwrap();
    assert_eq!(b.settings_text(), "{}");
    b.both_marked(true);
    b.nothing_to_clean(&app);
}

/// N26, REQ-DATA-19k
#[cfg(unix)]
#[test]
fn without_the_marks_a_backup_that_drops_the_link_is_not_restored() {
    use std::os::unix::fs::PermissionsExt;
    let b = Bed::with(HEALTHY);
    fs::write(b.paths.library_file(), OLD_LIBRARY).unwrap();
    let chmod = |mode| {
        fs::set_permissions(b.game("old-game"), fs::Permissions::from_mode(mode)).unwrap();
    };
    chmod(0o555);
    if fs::write(b.game("old-game").join("try"), "").is_ok() {
        return; // root writes everywhere
    }
    let app = b.app();
    let entries = |settings: &str| {
        backup_of(
            &b,
            &[
                ("data/config/game.json", "{}"),
                ("data/library.json", "{}"),
                ("data/settings.json", settings),
            ],
        )
    };
    for settings in ["{}", r#"{"rom_dir": 5}"#, r#"{"rom_dir": "/another"}"#] {
        let e = app.restore_backup(&entries(settings)).unwrap_err().text;
        assert!(e.contains("nothing was restored"), "{e}");
        assert_eq!(b.settings_text(), b.text(HEALTHY));
        assert_eq!(
            fs::read_to_string(b.paths.library_file()).unwrap(),
            OLD_LIBRARY
        );
        assert!(!b.paths.data_dir().join("config/game.json").exists());
    }
    app.restore_backup(&entries(&b.text(HEALTHY))).unwrap();
    assert_eq!(
        fs::read_to_string(b.paths.library_file()).unwrap(),
        "{}",
        "with the same link it works without marks"
    );
    chmod(0o755);
}

/// N27, REQ-DATA-19l: a case of the Tester (r1, D3).
#[cfg(unix)]
#[test]
fn a_link_to_a_folder_inside_the_old_one_offers_nothing_when_marks_fail() {
    use std::os::unix::fs::PermissionsExt;
    let b = Bed::with(HEALTHY);
    b.folder("linked/sub", "Other.pcgame");
    let chmod = |mode| {
        for id in ["road-rash", "old-game"] {
            fs::set_permissions(b.game(id), fs::Permissions::from_mode(mode)).unwrap();
        }
    };
    chmod(0o555);
    if fs::write(b.game("old-game").join("try"), "").is_ok() {
        return; // root writes everywhere
    }
    let app = b.app();
    app.set_rom_dir(Some(b.link("linked/sub")));
    b.nothing_to_clean(&app);
    chmod(0o755);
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

/// R16: a link that could not be saved. `settings.json` may not be written, and is healthy.
#[cfg(unix)]
impl Bed {
    /// `None`: this account writes everywhere (root), so nothing can be tried.
    fn that_cannot_save(settings: &str) -> Option<Self> {
        let b = Bed::with(settings);
        // an app library that is empty while no folder is linked is not known completely, and then
        // nothing is offered for that reason alone (SCAN-UNREADABLE-1)
        let nes = b.paths.roms_dir().join("nes");
        fs::create_dir_all(&nes).unwrap();
        fs::write(nes.join("a.nes"), "x").unwrap();
        assert!(offered(&b.app()).contains(&"old-game".to_string()));
        b.settings_writable(false);
        let open = fs::OpenOptions::new()
            .write(true)
            .open(b.paths.settings_file());
        open.is_err().then_some(b)
    }
    fn settings_writable(&self, yes: bool) {
        use std::os::unix::fs::PermissionsExt;
        let mode = if yes { 0o644 } else { 0o444 };
        fs::set_permissions(self.paths.settings_file(), fs::Permissions::from_mode(mode)).unwrap();
    }
    /// The folder that a game gets when it is played for the first time.
    fn play(&self, id: &str) {
        fs::create_dir_all(self.game(id).join("prefix")).unwrap();
        fs::write(self.game(id).join("prefix/save"), vec![1u8; 9000]).unwrap();
    }
    /// The note that a link was not saved.
    fn note(&self) -> PathBuf {
        self.game(".link-unsaved")
    }
    /// The game's folder is not offered, cleaning it is refused, and its save is there.
    #[track_caller]
    fn is_safe(&self, id: &str) {
        let app = self.app();
        assert!(!offered(&app).contains(&id.to_string()), "{id} is offered");
        assert!(app.clean_storage(&format!("leftover:{id}")).is_err());
        assert!(self.game(id).join("prefix/save").is_file(), "{id}");
    }
}

/// N30, REQ-DATA-21a
#[cfg(unix)]
#[test]
fn a_link_that_was_not_saved_does_not_offer_its_games() {
    let Some(b) = Bed::that_cannot_save("{}") else {
        return;
    };
    let app = b.app();
    app.set_rom_dir(Some(b.link("linked")));
    assert_eq!(b.settings_text(), "{}");
    assert_eq!(fs::read(b.note()).unwrap(), b"", "it holds nothing");
    b.nothing_to_clean(&app);
    b.both_marked(false);
    b.is_safe("road-rash");
    b.both_marked(true);
    assert!(!b.note().exists(), "the start that marks takes it away");
}

/// N31, REQ-DATA-21a
#[cfg(unix)]
#[test]
fn nor_a_game_that_was_first_played_after_the_save_failed() {
    let Some(b) = Bed::that_cannot_save("{}") else {
        return;
    };
    b.folder("linked", "New Game.pcgame");
    b.app().set_rom_dir(Some(b.link("linked")));
    b.play("new-game");
    b.is_safe("new-game");
}

/// N32, REQ-DATA-21a: a game folder that is there before the change.
#[cfg(unix)]
#[test]
fn a_change_of_the_link_that_was_not_saved_does_not_offer_the_new_games() {
    let Some(b) = Bed::that_cannot_save(HEALTHY) else {
        return;
    };
    b.folder("other", "Another.pcgame");
    b.play("another");
    b.app().set_rom_dir(Some(b.link("other")));
    assert_eq!(b.settings_text(), b.text(HEALTHY));
    b.is_safe("another");
    b.is_safe("road-rash");
}

/// N32 with N31: the game folder is made after the change.
#[cfg(unix)]
#[test]
fn nor_a_new_game_of_the_changed_link_that_was_first_played_after_it() {
    let Some(b) = Bed::that_cannot_save(HEALTHY) else {
        return;
    };
    b.folder("other", "Another.pcgame");
    b.app().set_rom_dir(Some(b.link("other")));
    b.play("another");
    b.is_safe("another");
    b.is_safe("road-rash");
}

/// N33, REQ-DATA-21b
#[cfg(unix)]
#[test]
fn a_link_that_was_lost_keeps_its_games_after_later_saves() {
    let Some(b) = Bed::that_cannot_save("{}") else {
        return;
    };
    b.app().set_rom_dir(Some(b.link("linked")));
    b.settings_writable(true);
    b.app().set_fetch_art(true);
    assert!(b.settings_text().contains("\"rom_dir\": null"));
    b.is_safe("road-rash");
    b.is_safe("road-rash");
}

/// N34, REQ-DATA-21c
#[cfg(unix)]
#[test]
fn the_same_link_saved_at_a_later_try_protects_nothing_more() {
    let Some(b) = Bed::that_cannot_save("{}") else {
        return;
    };
    let app = b.app();
    app.set_rom_dir(Some(b.link("linked")));
    app.set_fetch_art(true); // the same link again, not saved either
    b.settings_writable(true);
    app.set_fetch_art(false);
    assert!(b.settings_text().contains(&b.link("linked")));
    assert!(!b.note().exists());
    b.both_marked(false);
    for app in [app, b.app()] {
        assert_eq!(offered(&app), ["old-game"]);
    }
    assert!(b.app().clean_storage("leftover:old-game").unwrap() >= 9000);
    b.is_safe("road-rash");
}

/// N35: B was not saved, and then another folder or none is linked, saved or not.
#[cfg(unix)]
#[test]
fn a_link_that_was_replaced_before_it_was_saved_keeps_its_games() {
    for (next, saved) in [
        (Some("other"), true),
        (Some("other"), false),
        (None, true),
        (None, false),
    ] {
        let Some(b) = Bed::that_cannot_save("{}") else {
            return;
        };
        b.folder("other", "Another.pcgame");
        b.folder("linked", "New Game.pcgame");
        let app = b.app();
        app.set_rom_dir(Some(b.link("linked")));
        b.play("new-game");
        b.settings_writable(saved);
        app.set_rom_dir(next.map(|n| b.link(n)));
        if next.is_some() && !saved {
            b.play("late-game"); // still a game of the first link, for example an install that ends
                                 // the second link is saved at last: the first one must not be forgotten by then
            b.play("another");
            b.settings_writable(true);
            app.set_fetch_art(true);
            assert!(b.settings_text().contains(&b.link("other")));
            b.is_safe("late-game");
        }
        for _ in 0..2 {
            b.is_safe("new-game");
            b.is_safe("road-rash");
        }
        assert!(!b.note().exists(), "{next:?} {saved}");
    }
}

/// N36, REQ-DATA-21a: the note cannot be made.
#[cfg(unix)]
#[test]
fn without_the_note_the_games_are_marked_and_it_is_tried_again() {
    use std::os::unix::fs::PermissionsExt;
    let Some(b) = Bed::that_cannot_save("{}") else {
        return;
    };
    let pc = b.paths.native_dir().join("pc");
    let chmod = |mode| fs::set_permissions(&pc, fs::Permissions::from_mode(mode)).unwrap();
    chmod(0o555);
    let store = JsonStore::new(b.paths.clone());
    let mut settings = store.load_settings();
    let library = store.load_meta();
    b.both_marked(false);
    settings.rom_dir = Some(b.link("linked"));
    store.save_settings(&settings);
    b.both_marked(true);
    store.save_settings(&settings);
    store.save_meta(&library);
    let line = " settings.json: link not noted, PermissionDenied";
    assert_eq!(b.log().matches(line).count(), 1, "{}", b.log());
    assert!(!b.note().exists());
    chmod(0o755);
    b.play("new-game");
    store.save_meta(&library);
    assert!(b.note().is_file());
    b.is_safe("new-game");
    b.is_safe("road-rash");
}

/// N37, REQ-DATA-21b: the marks fail at a start.
#[cfg(unix)]
#[test]
fn a_start_that_cannot_mark_leaves_the_note_for_the_next_one() {
    use std::os::unix::fs::PermissionsExt;
    let Some(b) = Bed::that_cannot_save("{}") else {
        return;
    };
    b.app().set_rom_dir(Some(b.link("linked")));
    let chmod = |mode| {
        fs::set_permissions(b.game("road-rash"), fs::Permissions::from_mode(mode)).unwrap();
    };
    chmod(0o555);
    b.nothing_to_clean(&b.app());
    assert!(b.note().is_file());
    chmod(0o755);
    b.nothing_to_clean(&b.app());
    b.both_marked(true);
    assert!(!b.note().exists());
}

/// N37 for a restore, and for a save that makes the marks which the start could not make.
#[cfg(unix)]
#[test]
fn a_restore_and_a_save_also_mark_while_the_note_is_there() {
    use std::os::unix::fs::PermissionsExt;
    let Some(b) = Bed::that_cannot_save("{}") else {
        return;
    };
    let zip = backup_of(&b, &[("data/settings.json", "{}")]);
    let app = b.app();
    app.set_rom_dir(Some(b.link("linked")));
    b.both_marked(false);
    b.settings_writable(true);
    app.restore_backup(&zip).unwrap();
    b.both_marked(true);
    assert!(!b.note().exists());

    let b = Bed::that_cannot_save("{}").unwrap();
    b.app().set_rom_dir(Some(b.link("linked")));
    let chmod = |mode| {
        fs::set_permissions(b.game("road-rash"), fs::Permissions::from_mode(mode)).unwrap();
    };
    chmod(0o555);
    let app = b.app();
    chmod(0o755);
    b.settings_writable(true);
    app.set_fetch_art(true);
    b.both_marked(true);
    assert!(!b.note().exists());
}

/// REQ-DATA-21c: a failed save that changes no link protects nothing more.
#[cfg(unix)]
#[test]
fn a_failed_save_of_another_setting_leaves_no_note() {
    for settings in ["{}", HEALTHY] {
        let Some(b) = Bed::that_cannot_save(settings) else {
            return;
        };
        let app = b.app();
        app.set_fetch_art(true);
        assert!(!b.note().exists(), "{settings}");
        b.both_marked(false);
        assert!(offered(&app).contains(&"old-game".to_string()));
    }
}

/// 14.2, "at closing": the note that could not be made is tried again by the last try.
#[cfg(unix)]
#[test]
fn the_last_try_at_closing_leaves_the_note_that_could_not_be_made() {
    use std::os::unix::fs::PermissionsExt;
    let Some(b) = Bed::that_cannot_save("{}") else {
        return;
    };
    let pc = b.paths.native_dir().join("pc");
    let chmod = |mode| fs::set_permissions(&pc, fs::Permissions::from_mode(mode)).unwrap();
    chmod(0o555);
    let store = JsonStore::new(b.paths.clone());
    let mut settings = store.load_settings();
    settings.rom_dir = Some(b.link("linked"));
    store.save_settings(&settings);
    assert!(!b.note().exists());
    chmod(0o755);
    b.play("new-game");
    store
        .health()
        .retry_within(std::time::Duration::from_secs(20));
    assert!(b.note().is_file());
    b.is_safe("new-game");
}
