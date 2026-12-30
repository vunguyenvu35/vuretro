//! SEC-AUDIT-1.3 and 1.2: what the app remembers is not lost through a damaged file or a save that
//! failed. The real adapters and real, made-up files in a temporary folder. The names T1 to T20 and
//! N1 to N18 are those of docs/03-design/SEC-AUDIT-1.3/tech-design.md, section 6.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use vuretro_core::backup::BackupOptions;
use vuretro_core::model::{GameMeta, ScreenScraperLogin, Settings};
use vuretro_core::ports::{Archive, Store};
use vuretro_core::{paths::Paths, service::App};
use vuretro_library::adapters::*;

fn app(p: &Paths) -> App {
    App::new(
        p.clone(),
        Box::new(JsonStore::new(p.clone())),
        Box::new(FsCatalog::new(p.clone())),
        Box::new(FsLocator::new(p.clone())),
        Box::new(ProcessLauncher::new(p.clone())),
    )
}

/// N2, REQ-DATA-08
#[test]
fn a_change_whose_save_failed_is_saved_with_the_next_change() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::new(dir.path());
    let a = app(&p);
    // a folder in the place of the file: no save can work
    std::fs::create_dir(p.library_file()).unwrap();
    assert!(a.toggle_favorite("/roms/a.nes".into()));
    let log = std::fs::read_to_string(p.logs_dir().join("data.log")).unwrap_or_default();
    assert_eq!(
        log.lines().count(),
        1,
        "the failed save is reported: {log:?}"
    );

    std::fs::remove_dir(p.library_file()).unwrap();
    assert!(a.toggle_favorite("/roms/b.nes".into()));
    let text = std::fs::read_to_string(p.library_file()).unwrap();
    let file: serde_json::Value = serde_json::from_str(&text).unwrap();
    for game in ["/roms/a.nes", "/roms/b.nes"] {
        assert_eq!(file[game]["favorite"], true, "{game}");
    }
}

struct Bed(#[allow(dead_code)] tempfile::TempDir, Paths, JsonStore);
impl Bed {
    fn new() -> Self {
        let d = tempfile::tempdir().unwrap();
        let p = Paths::new(d.path());
        let store = JsonStore::new(p.clone());
        Bed(d, p, store)
    }
    fn library(text: impl AsRef<[u8]>) -> Self {
        let b = Bed::new();
        fs::write(b.1.library_file(), text).unwrap();
        b
    }
    fn settings(text: impl AsRef<[u8]>) -> Self {
        let b = Bed::new();
        fs::write(b.1.settings_file(), text).unwrap();
        b
    }
    fn damaged(&self) -> PathBuf {
        self.1.data_dir().join("damaged")
    }
    /// The copies whose name starts with `prefix`, by name.
    fn copies(&self, prefix: &str) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = fs::read_dir(self.damaged())
            .into_iter()
            .flatten()
            .map(|e| e.unwrap().path())
            .filter(|p| name(p).starts_with(prefix))
            .collect();
        v.sort();
        v
    }
    fn log(&self) -> String {
        fs::read_to_string(self.1.logs_dir().join("data.log")).unwrap_or_default()
    }
    #[track_caller]
    fn one_copy_of(&self, bytes: &[u8]) {
        let c = self.copies("");
        assert_eq!(c.len(), 1, "{c:?}");
        assert!(fs::read(&c[0]).unwrap() == bytes, "byte for byte");
    }
    #[track_caller]
    fn no_trace(&self) {
        assert!(!self.damaged().exists());
        assert_eq!(self.log(), "");
    }
}

fn name(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}
fn one(path: &str, secs: u64) -> HashMap<String, GameMeta> {
    let m = GameMeta {
        play_secs: secs,
        ..Default::default()
    };
    [(path.to_string(), m)].into()
}
const GOOD: &str =
    r#""/good": {"last_played": 7, "play_secs": 90, "favorite": true, "tags": ["x"]}"#;
fn good() -> GameMeta {
    GameMeta {
        last_played: 7,
        play_secs: 90,
        favorite: true,
        tags: vec!["x".into()],
        ..Default::default()
    }
}

/// N1, REQ-DATA-01a
#[test]
fn no_file_at_all_leaves_no_trace() {
    let b = Bed::new();
    assert_eq!(b.2.load_settings(), Settings::default());
    assert!(b.2.load_meta().is_empty());
    b.no_trace();
}

/// T1, REQ-DATA-01b
#[test]
fn a_missing_value_is_not_damage() {
    let b = Bed::library(format!(
        r#"{{{GOOD}, "/b": {{"last_played": 3, "favorite": true}}, "/c": {{"play_secs": 5}}}}"#
    ));
    let m = b.2.load_meta();
    assert_eq!(m.len(), 3);
    assert_eq!(m["/good"], good());
    assert_eq!((m["/b"].last_played, m["/b"].favorite), (3, true));
    assert_eq!((m["/b"].play_secs, m["/c"].play_secs), (0, 5));
    b.no_trace();
}

/// N18, REQ-DATA-01d, 03c
#[test]
fn an_empty_entry_and_a_byte_order_mark_are_not_damage() {
    let b = Bed::library(format!("\u{feff}{{{GOOD}, \"/b\": {{}}}}"));
    let m = b.2.load_meta();
    assert_eq!(m["/good"], good());
    assert_eq!(m["/b"], GameMeta::default());
    b.no_trace();
    let b = Bed::settings("\u{feff}{\"rom_dir\": \"/r\"}");
    assert_eq!(b.2.load_settings().rom_dir.as_deref(), Some("/r"));
    b.no_trace();
}

/// T2, REQ-DATA-02a
#[test]
fn one_wrong_value_costs_only_that_value() {
    let text = format!(
        r#"{{{GOOD}, "/b": {{"last_played": 1, "play_secs": 2, "favorite": false}},
        "/c": {{"last_played": 4, "play_secs": "x", "favorite": true, "tags": ["t", 5, "u"], "name": "N", "core": 7}}}}"#
    );
    let b = Bed::library(&text);
    let m = b.2.load_meta();
    assert_eq!(m.len(), 3);
    assert_eq!(m["/good"], good());
    assert_eq!((m["/b"].last_played, m["/b"].play_secs), (1, 2));
    assert_eq!(
        m["/c"],
        GameMeta {
            last_played: 4,
            favorite: true,
            tags: vec!["t".into(), "u".into()],
            name: Some("N".into()),
            ..Default::default()
        }
    );
    b.one_copy_of(text.as_bytes());
    let log = b.log();
    let copy = name(&b.copies("library-")[0]);
    assert!(
        log.ends_with(&format!(
            " library.json: damaged, 3 bad, 0 unknown, copy {copy}\n"
        )),
        "{log:?}"
    );
}

/// T3, REQ-DATA-02b
#[test]
fn entries_that_are_no_game_record_are_left_out() {
    let text = format!(r#"{{"/n": null, "/5": 5, "/l": [], {GOOD}, "/f": {{"foo": 1}}}}"#);
    let b = Bed::library(&text);
    let m = b.2.load_meta();
    assert_eq!(m.len(), 1, "{m:?}");
    assert_eq!(m["/good"], good());
    b.one_copy_of(text.as_bytes());
}

/// T4, REQ-DATA-02c
#[test]
fn bad_parts_of_the_settings_do_not_take_the_rest() {
    let text = r#"{"rom_dir": "/r", "fetch_art": true, "disabled": ["psx"], "pc_raw_gamepads": "yes",
        "cores": {"nes": 5, "snes": "snes9x_libretro"}, "screenscraper": {"user": "me"},
        "native_games": [{"id": "a"}, {"id": "b", "name": "B", "exe": "/b"}]}"#;
    let b = Bed::settings(text);
    let s = b.2.load_settings();
    assert_eq!(s.rom_dir.as_deref(), Some("/r"));
    assert!(s.fetch_art);
    assert_eq!(s.disabled, ["psx"]);
    assert_eq!(
        s.cores.into_iter().collect::<Vec<_>>(),
        [("snes".to_string(), "snes9x_libretro".to_string())]
    );
    assert_eq!(s.native_games.len(), 1);
    assert_eq!(s.native_games[0].id, "b");
    assert_eq!(s.screenscraper, None);
    b.one_copy_of(text.as_bytes());
    assert!(b.log().contains(" settings.json: damaged, 4 bad, "));
}

/// T5, REQ-DATA-03a
#[test]
fn a_file_damaged_as_a_whole_gives_defaults_and_a_copy() {
    let cut = format!("{{{GOOD}, \"/b\": {{\"last_pl");
    for text in ["", "not json", "[]", "5", "null", cut.as_str()] {
        let b = Bed::library(text);
        assert!(b.2.load_meta().is_empty(), "{text}");
        b.one_copy_of(text.as_bytes());
        assert!(b
            .log()
            .contains(" library.json: damaged, whole file, copy "));
        let b = Bed::settings(text);
        assert_eq!(b.2.load_settings(), Settings::default(), "{text}");
        b.one_copy_of(text.as_bytes());
        assert_eq!(b.copies("settings-").len(), 1);
    }
}

/// T6, REQ-DATA-03b
#[test]
fn one_invalid_byte_in_a_name_does_not_empty_the_library() {
    let mut bytes = format!(r#"{{{GOOD}, "/b": {{"play_secs": 5, "name": "Pok"#).into_bytes();
    bytes.push(0xE9);
    bytes.extend_from_slice(br#"mon"}}"#);
    let b = Bed::library(&bytes);
    let m = b.2.load_meta();
    assert_eq!(m["/good"], good());
    assert_eq!(m["/b"].play_secs, 5);
    assert_eq!(m["/b"].name.as_deref(), Some("Pok\u{fffd}mon"));
    b.one_copy_of(&bytes);
}

/// T7 and T18, REQ-DATA-04a, 04d: also when the file was never loaded.
#[test]
fn a_damaged_file_is_copied_before_it_is_written_over() {
    for loaded in [true, false] {
        let text = format!(r#"{{{GOOD}, "/b": 5}}"#);
        let b = Bed::library(&text);
        if loaded {
            b.2.load_meta();
        }
        b.2.save_meta(&one("/new", 1));
        assert_eq!(b.2.load_meta(), one("/new", 1));
        b.one_copy_of(text.as_bytes());
    }
}

/// T8, REQ-DATA-04b, 04c
#[test]
fn without_a_copy_a_damaged_file_is_not_written_over() {
    for loaded in [true, false] {
        let b = Bed::library("damaged");
        fs::write(b.damaged(), "in the way").unwrap();
        if loaded {
            b.2.load_meta();
        }
        for _ in 0..2 {
            b.2.save_meta(&one("/new", 1));
            assert_eq!(fs::read(b.1.library_file()).unwrap(), b"damaged");
        }
        assert!(b
            .log()
            .contains(" library.json: damaged, whole file, no copy, "));
        assert!(b.log().contains(" library.json: not saved, "));
        fs::remove_file(b.damaged()).unwrap();
        b.2.save_meta(&one("/new", 2));
        b.one_copy_of(b"damaged");
        assert!(b.log().contains(&name(&b.copies("")[0])), "{}", b.log());
        assert_eq!(b.2.load_meta(), one("/new", 2));
    }
}

/// T9, REQ-DATA-05
#[test]
fn a_file_from_a_newer_version_is_copied_and_called_newer() {
    let text = r#"{"rom_dir": "/r", "theme": "dark",
        "native_games": [{"id": "b", "name": "B", "exe": "/b", "engine": {"x": 1}}]}"#;
    let b = Bed::settings(text);
    let s = b.2.load_settings();
    assert_eq!(s.rom_dir.as_deref(), Some("/r"));
    assert_eq!(s.native_games[0].exe, "/b");
    b.one_copy_of(text.as_bytes());
    let copy = name(&b.copies("settings-newer-")[0]);
    assert!(
        b.log()
            .ends_with(&format!(" settings.json: newer, 2 unknown, copy {copy}\n")),
        "{}",
        b.log()
    );

    let text = r#"{"/a": {"last_played": 1, "play_secs": 2, "favorite": true, "stars": 3}}"#;
    let b = Bed::library(text);
    assert_eq!(b.2.load_meta()["/a"].play_secs, 2);
    b.one_copy_of(text.as_bytes());
    assert_eq!(b.copies("library-newer-").len(), 1);
}

/// T10, REQ-DATA-06
#[test]
fn a_folder_in_the_place_of_the_file_is_left_alone() {
    let b = Bed::new();
    fs::create_dir(b.1.library_file()).unwrap();
    assert!(b.2.load_meta().is_empty());
    b.2.save_meta(&one("/new", 1));
    assert!(b.1.library_file().is_dir());
    assert!(b.log().contains(" library.json: unreadable, "));
    assert!(b.log().contains(" library.json: not saved, "));
    assert!(!b.damaged().exists());
    // gone: the next save works
    fs::remove_dir(b.1.library_file()).unwrap();
    b.2.save_meta(&one("/new", 2));
    assert_eq!(b.2.load_meta(), one("/new", 2));
}

/// T10, R6: also a file that may be written but not read, and also after it can be read again:
/// what is in memory is not what was in it, so only a new load ends it.
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_read_is_not_replaced_until_it_was_loaded() {
    use std::os::unix::fs::PermissionsExt;
    let chmod = |p: &Path, m| fs::set_permissions(p, fs::Permissions::from_mode(m)).unwrap();
    for (mode, loaded) in [(0o000, true), (0o200, true), (0o200, false)] {
        let text = format!("{{{GOOD}}}");
        let b = Bed::library(&text);
        let file = b.1.library_file();
        chmod(&file, mode);
        if fs::File::open(&file).is_ok() {
            return; // root reads everything
        }
        if loaded {
            assert!(b.2.load_meta().is_empty());
        }
        b.2.save_meta(&one("/new", 1));
        chmod(&file, 0o600);
        assert_eq!(fs::read_to_string(&file).unwrap(), text, "{mode:o}");
        b.2.save_meta(&one("/new", 1));
        assert_eq!(fs::read_to_string(&file).unwrap(), text, "{mode:o}");
        assert_eq!(b.2.load_meta()["/good"], good());
        b.2.save_meta(&one("/new", 1));
        assert_eq!(b.2.load_meta(), one("/new", 1));
    }
}

/// N23, REQ-DATA-06b: the file is on a disk that is away when the app starts.
#[cfg(unix)]
#[test]
fn a_linked_file_that_comes_back_after_the_load_is_not_written_over() {
    let text = format!("{{{GOOD}}}");
    let check = |file: PathBuf, b: &Bed, load: &dyn Fn(), save: &dyn Fn()| {
        let (disk, away) = (b.1.data_dir().join("disk"), b.1.data_dir().join("away"));
        fs::create_dir(&away).unwrap();
        fs::write(away.join("mine.json"), &text).unwrap();
        std::os::unix::fs::symlink(disk.join("mine.json"), &file).unwrap();
        load();
        let line = format!(" {}: unreadable, NotFound", name(&file));
        assert_eq!(b.log().matches(&line).count(), 1, "{}", b.log());
        fs::rename(&away, &disk).unwrap();
        save();
        let now = fs::read_to_string(disk.join("mine.json")).unwrap();
        assert_eq!(now, text, "byte for byte");
        let line = format!(" {}: not saved, NotFound", name(&file));
        assert_eq!(b.log().matches(&line).count(), 1, "{}", b.log());
        load();
        save();
        let now = fs::read_to_string(disk.join("mine.json")).unwrap();
        assert_ne!(now, text, "saving works after a new load");
        assert!(fs::symlink_metadata(&file).unwrap().is_symlink());
    };
    let b = Bed::new();
    check(b.1.library_file(), &b, &|| drop(b.2.load_meta()), &|| {
        b.2.save_meta(&one("/new", 1))
    });
    let b = Bed::new();
    check(
        b.1.settings_file(),
        &b,
        &|| drop(b.2.load_settings()),
        &|| b.2.save_settings(&Settings::default()),
    );
}

/// N24, REQ-DATA-06c: no file at the start, and another program puts one there.
#[test]
fn a_file_that_appears_after_the_load_is_not_written_over() {
    let b = Bed::new();
    b.2.load_meta();
    b.2.load_settings();
    b.no_trace();
    for file in [b.1.library_file(), b.1.settings_file()] {
        fs::write(&file, "of another program").unwrap();
    }
    b.2.save_meta(&one("/new", 1));
    b.2.save_settings(&Settings::default());
    for file in [b.1.library_file(), b.1.settings_file()] {
        assert_eq!(fs::read(&file).unwrap(), b"of another program");
        let line = format!(" {}: not saved, AlreadyExists", name(&file));
        assert!(b.log().contains(&line), "{}", b.log());
        fs::remove_file(&file).unwrap();
    }
    b.2.save_meta(&one("/new", 1));
    b.2.save_meta(&one("/new", 2));
    assert_eq!(b.2.load_meta(), one("/new", 2));
}

/// T13, REQ-DATA-10a, 10b, 10c. All within a second or two, so names are taken.
#[test]
fn the_first_and_the_four_latest_damaged_copies_stay() {
    let b = Bed::new();
    for i in 1..=7 {
        fs::write(b.1.library_file(), format!("damaged {i}")).unwrap();
        b.2.load_meta();
        b.2.load_meta();
        assert_eq!(b.copies("").len(), i.min(5), "once per version");
    }
    let mut left: Vec<String> = b
        .copies("library-")
        .iter()
        .map(|p| fs::read_to_string(p).unwrap())
        .collect();
    left.sort();
    assert_eq!(left, [1, 4, 5, 6, 7].map(|i| format!("damaged {i}")));
}

/// R10: with a clock that was set back, the latest copies still count as the latest.
#[test]
fn the_latest_copies_stay_also_when_the_clock_was_set_back() {
    let b = Bed::library("damaged now");
    fs::create_dir(b.damaged()).unwrap();
    for t in [
        1u64,
        9_999_999_991,
        9_999_999_992,
        9_999_999_993,
        9_999_999_994,
    ] {
        fs::write(b.damaged().join(format!("library-{t}.json")), "old").unwrap();
    }
    fs::write(b.damaged().join("library-mine.json"), "of the person").unwrap();
    b.2.load_meta();
    fs::write(b.1.library_file(), "damaged again").unwrap();
    b.2.load_meta();
    let texts: Vec<String> = b
        .copies("")
        .iter()
        .map(|p| fs::read_to_string(p).unwrap())
        .collect();
    assert!(texts.contains(&"damaged now".to_string()), "{texts:?}");
    assert!(texts.contains(&"damaged again".to_string()), "{texts:?}");
    assert!(texts.contains(&"of the person".to_string()), "{texts:?}");
    assert!(b.damaged().join("library-1.json").exists(), "the oldest");
    assert_eq!(texts.len(), 6);
}

/// N17, REQ-DATA-10d
#[test]
fn newer_copies_never_push_out_a_damaged_one() {
    let b = Bed::new();
    let load = |text: String| {
        fs::write(b.1.settings_file(), text).unwrap();
        b.2.load_settings();
    };
    load("damaged 1".into());
    load("damaged 2".into());
    for i in 0..6 {
        load(format!(r#"{{"theme": {i}}}"#));
    }
    assert_eq!(b.copies("settings-newer-").len(), 5);
    assert_eq!(b.copies("settings-").len(), 7);
}

/// T14, REQ-DATA-12a
#[cfg(unix)]
#[test]
fn copies_are_private() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    for made_before in [false, true] {
        let b = Bed::settings("damaged");
        if made_before {
            fs::create_dir(b.damaged()).unwrap();
            fs::set_permissions(b.damaged(), fs::Permissions::from_mode(0o755)).unwrap();
        }
        b.2.load_settings();
        assert_eq!(mode(&b.damaged()), 0o700);
        assert_eq!(mode(&b.copies("")[0]), 0o600);
    }
}

/// T16, REQ-DATA-09b
#[test]
fn the_log_holds_no_password_no_key_and_no_value() {
    for tail in [
        r#""fetch_art": "made-up-value"}"#,
        r#""fetch_art": made-up-value"#,
    ] {
        let b = Bed::settings(format!(
            r#"{{"screenscraper": {{"user": "made-up-user", "password": "s3cret-made-up"}},
            "s3cret-made-up": 1, {tail}"#
        ));
        b.2.load_settings();
        b.2.save_settings(&Settings::default());
        let log = b.log();
        assert_eq!(log.lines().count(), 1, "{log}");
        for word in ["made-up", "screenscraper", "password", "fetch_art"] {
            assert!(!log.contains(word), "{word}: {log}");
        }
    }
}

/// T19, REQ-DATA-04e: also when the damaged file could not be copied before it was replaced.
#[test]
fn a_good_file_put_in_the_place_of_a_damaged_one_makes_no_copy() {
    for blocked in [false, true] {
        let b = Bed::library("damaged");
        if blocked {
            fs::write(b.damaged(), "in the way").unwrap();
        }
        b.2.load_meta();
        fs::write(b.1.library_file(), format!("{{{GOOD}}}")).unwrap();
        assert_eq!(b.2.load_meta()["/good"], good());
        b.2.save_meta(&one("/new", 1));
        assert_eq!(b.2.load_meta(), one("/new", 1));
        assert_eq!(b.copies("").len(), usize::from(!blocked));
    }
}

/// T20, REQ-DATA-12b
#[test]
fn a_backup_does_not_hold_the_copies() {
    let b = Bed::settings("damaged s3cret-made-up");
    b.2.load_settings();
    b.2.save_settings(&Settings::default());
    assert_eq!(b.copies("").len(), 1);
    let zip = b.1.data_dir().join("b.zip");
    let all = BackupOptions {
        saves: true,
        covers: true,
    };
    ZipBackup::new(b.1.clone())
        .create_backup(&zip, &all.includes(), true, "0", 0)
        .unwrap();
    let mut zip = zip::ZipArchive::new(fs::File::open(zip).unwrap()).unwrap();
    let names: Vec<String> = (0..zip.len())
        .map(|i| zip.by_index(i).unwrap().name().unwrap().to_string())
        .collect();
    assert!(
        names.iter().any(|n| n.contains("settings.json")),
        "{names:?}"
    );
    assert!(!names.iter().any(|n| n.contains("damaged")), "{names:?}");
}

/// R9 on a full disk, where the log cannot be written either: the line comes with the next save
/// that works, once.
#[test]
fn a_line_the_log_could_not_take_is_written_with_the_next_good_save() {
    let b = Bed::new();
    fs::write(b.1.logs_dir(), "in the way").unwrap();
    fs::create_dir(b.1.library_file()).unwrap();
    for i in 0..3 {
        b.2.save_meta(&one("/a", i));
    }
    b.2.save_settings(&Settings::default());
    fs::remove_file(b.1.logs_dir()).unwrap();
    fs::remove_dir(b.1.library_file()).unwrap();
    assert_eq!(b.log(), "");
    b.2.save_meta(&one("/a", 9));
    let log = b.log();
    assert_eq!(log.matches("library.json: not saved, ").count(), 1, "{log}");
    b.2.save_meta(&one("/a", 10));
    assert_eq!(b.log(), log, "written once");
}

/// Only a few lines wait: the first ones, which say how it began.
#[test]
fn few_lines_wait_for_the_log() {
    let b = Bed::new();
    fs::write(b.1.logs_dir(), "in the way").unwrap();
    for i in 1..=30 {
        let bad = vec!["5"; i].join(",");
        fs::write(b.1.settings_file(), format!(r#"{{"disabled": [{bad}]}}"#)).unwrap();
        b.2.load_settings();
    }
    fs::remove_file(b.1.logs_dir()).unwrap();
    b.2.save_settings(&Settings::default());
    let log = b.log();
    assert_eq!(log.lines().count(), 8, "{log}");
    assert!(log.contains("damaged, 1 bad, "), "{log}");
}

/// The time budget of the design, section 5. By hand, in a release build:
/// `cargo test --release -p vuretro-library --test data_files -- --ignored --nocapture budget`
#[test]
#[ignore = "timing, by hand in a release build"]
fn budget() {
    use std::time::Instant;
    let b = Bed::new();
    let games: HashMap<String, GameMeta> = (0..2000)
        .map(|i| {
            let m = GameMeta {
                name: Some(format!("Made-up game number {i}")),
                added_at: 1_700_000_000,
                ..good()
            };
            (format!("/made-up/roms/system/Made-up game {i}.zip"), m)
        })
        .collect();
    let time = |what: &str, n: usize, f: &mut dyn FnMut()| {
        let mut ms: Vec<f64> = (0..n)
            .map(|_| {
                let t = Instant::now();
                f();
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        let (mid, p95) = (ms[n / 2], ms[n * 95 / 100]);
        println!(
            "{what}: median {mid:.1} ms, p95 {p95:.1} ms, max {:.1} ms",
            ms[n - 1]
        );
    };
    time("save", 100, &mut || b.2.save_meta(&games));
    time("good load", 100, &mut || {
        assert_eq!(b.2.load_meta().len(), 2000);
    });
    b.no_trace();
    let text = fs::read_to_string(b.1.library_file()).unwrap();
    let mut i = 0;
    let bad = text.replace("\"play_secs\": 90", "\"play_secs\": \"x\"");
    time("damaged load, every entry", 20, &mut || {
        i += 1; // another file each time, so each load makes its copy
        fs::write(b.1.library_file(), format!("{bad}{}", " ".repeat(i))).unwrap();
        assert_eq!(b.2.load_meta().len(), 2000);
    });
    assert_eq!(b.copies("").len(), 5);
    b.2.save_settings(&Settings {
        screenscraper: Some(ScreenScraperLogin {
            user: "u".into(),
            password: "p".into(),
        }),
        ..Default::default()
    });
}

/// N39, REQ-DATA-20e, through the app and a real backup.
#[test]
fn closing_after_a_restore_does_not_bring_back_a_change_that_was_not_saved() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::new(dir.path().join("data"));
    let store = JsonStore::new(p.clone());
    let health = store.health();
    let a = App::new(
        p.clone(),
        Box::new(store),
        Box::new(FsCatalog::new(p.clone())),
        Box::new(FsLocator::new(p.clone())),
        Box::new(ProcessLauncher::new(p.clone())),
    )
    .with_archive(Box::new(ZipBackup::new(p.clone())));
    a.toggle_favorite("/roms/a.nes".into());
    let zip = dir.path().join("backup.zip");
    let options = BackupOptions {
        saves: true,
        covers: false,
    };
    a.create_backup(zip.to_str().unwrap(), options).unwrap();
    let backed_up = fs::read(p.library_file()).unwrap();

    let read_only = |yes| {
        let mut mode = fs::metadata(p.library_file()).unwrap().permissions();
        mode.set_readonly(yes);
        fs::set_permissions(p.library_file(), mode).unwrap();
    };
    read_only(true);
    a.toggle_favorite("/roms/b.nes".into());
    assert_eq!(health.notices().unsaved.len(), 1);
    read_only(false);
    a.restore_backup(zip.to_str().unwrap()).unwrap();
    assert_eq!(health.notices().unsaved, []);
    health.retry_within(std::time::Duration::from_secs(20));
    assert_eq!(fs::read(p.library_file()).unwrap(), backed_up);
}
