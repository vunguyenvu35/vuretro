//! The names N4 to N43 are those of docs/03-design/SEC-AUDIT-1.3/tech-design.md, sections 6 and
//! 14.6. Made-up files in a temporary folder.
use super::*;
use crate::adapters::JsonStore;
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Mutex};
use std::time::Instant;
use vuretro_core::model::{GameMeta, Settings};
use vuretro_core::{paths::Paths, ports::Store};

const LONG: Duration = Duration::from_secs(20);

struct Bed {
    _dir: tempfile::TempDir,
    paths: Paths,
    store: JsonStore,
    health: DataHealth,
    events: Arc<Mutex<Vec<DataNotices>>>,
}
impl Bed {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let store = JsonStore::new(paths.clone());
        let health = store.health();
        let events = Arc::<Mutex<Vec<DataNotices>>>::default();
        let seen = events.clone();
        health.on_change(move |n| seen.lock().unwrap().push(n.clone()));
        Bed {
            _dir: dir,
            paths,
            store,
            health,
            events,
        }
    }
    fn library(text: impl AsRef<[u8]>) -> Self {
        let b = Bed::new();
        fs::write(b.paths.library_file(), text).unwrap();
        b.store.load_meta();
        b
    }
    fn settings(text: impl AsRef<[u8]>) -> Self {
        let b = Bed::new();
        fs::write(b.paths.settings_file(), text).unwrap();
        b.store.load_settings();
        b
    }
    fn damaged(&self) -> PathBuf {
        self.paths.data_dir().join("damaged")
    }
    fn start(&self) -> Vec<StartNotice> {
        self.health.notices().start
    }
    fn unsaved(&self) -> Vec<UnsavedNotice> {
        self.health.notices().unsaved
    }
    /// The only start notice, without its `id`.
    #[track_caller]
    fn found(&self) -> (DataFile, StartKind, Option<usize>, bool) {
        let all = self.start();
        assert_eq!(all.len(), 1, "{all:?}");
        (all[0].file, all[0].kind, all[0].games, all[0].copied)
    }
    /// The only change that is not saved.
    #[track_caller]
    fn refused(&self) -> UnsavedNotice {
        let all = self.unsaved();
        assert_eq!(all.len(), 1, "{all:?}");
        all[0].clone()
    }
    fn events(&self) -> usize {
        self.events.lock().unwrap().len()
    }
    fn library_fails(&self, value: &HashMap<String, GameMeta>, kind: io::ErrorKind) {
        self.store.save_with(value, |_, _| Err(kind.into()));
    }
    fn settings_fail(&self, value: &Settings, kind: io::ErrorKind) {
        self.store.save_with(value, |_, _| Err(kind.into()));
    }
    fn saved_library(&self) -> HashMap<String, GameMeta> {
        serde_json::from_slice(&fs::read(self.paths.library_file()).unwrap()).unwrap()
    }
    fn saved_settings(&self) -> Settings {
        serde_json::from_slice(&fs::read(self.paths.settings_file()).unwrap()).unwrap()
    }
}

fn played(secs: u64) -> HashMap<String, GameMeta> {
    let m = GameMeta {
        play_secs: secs,
        ..Default::default()
    };
    [("/a.nes".to_string(), m)].into()
}
fn off(system: &str) -> Settings {
    Settings {
        disabled: vec![system.into()],
        ..Default::default()
    }
}

/// N4, REQ-DATA-16a: entries are counted, not fields; the button shows the copy.
#[test]
fn a_library_damaged_in_places_tells_how_many_games_lost_something() {
    let text = r#"{"/good": {"play_secs": 1}, "/gone": 5,
        "/b": {"play_secs": "x", "favorite": "x", "tags": ["fine", 7]}}"#;
    let b = Bed::library(text);
    let part = (DataFile::Library, StartKind::Part, Some(2), true);
    assert_eq!(b.found(), part);
    let show = PathBuf::from(b.start()[0].show.clone().unwrap());
    assert_eq!(show.parent(), Some(b.damaged().as_path()));
    assert_eq!(fs::read(show).unwrap(), text.as_bytes());
    assert_eq!(b.events(), 1);

    let b = Bed::library(b"{\"/a\": {\"name\": \"A\xFF\"}, \"/b\": {\"play_secs\": 1}}");
    assert_eq!(b.found().2, Some(1), "one invalid byte");
}

/// N4, REQ-DATA-16b, 16c
#[test]
fn a_file_of_which_nothing_can_be_used_and_damaged_settings_are_told_apart() {
    let b = Bed::library("not json");
    let whole = (DataFile::Library, StartKind::Whole, None, true);
    assert_eq!(b.found(), whole);
    let b = Bed::settings(r#"{"disabled": 5}"#);
    let part = (DataFile::Settings, StartKind::Part, None, true);
    assert_eq!(b.found(), part);
    let b = Bed::settings("[]");
    let whole = (DataFile::Settings, StartKind::Whole, None, true);
    assert_eq!(b.found(), whole);
}

/// N5, REQ-DATA-16d
#[test]
fn without_a_copy_the_notice_does_not_claim_one() {
    let b = Bed::new();
    fs::write(b.damaged(), "in the way").unwrap();
    fs::write(b.paths.library_file(), "not json").unwrap();
    b.store.load_meta();
    let whole = (DataFile::Library, StartKind::Whole, None, false);
    assert_eq!(b.found(), whole);
    assert_eq!(b.start()[0].show, None);
}

/// N6, REQ-DATA-16e; also for good files, and for none.
#[test]
fn a_newer_a_good_and_a_missing_file_are_not_told() {
    for text in [r#"{"new_field": 1, "disabled": []}"#, "{}"] {
        let b = Bed::settings(text);
        b.store.load_meta();
        assert_eq!(b.health.notices(), DataNotices::default(), "{text}");
        assert_eq!(b.events(), 0);
    }
}

/// N7, REQ-DATA-16f
#[test]
fn the_same_damaged_file_is_told_once_but_again_while_it_has_no_copy() {
    let b = Bed::new();
    fs::write(b.paths.library_file(), "not json").unwrap();
    fs::write(b.damaged(), "in the way").unwrap();
    let start = || {
        let store = JsonStore::new(b.paths.clone());
        store.load_meta();
        store.health().notices().start
    };
    assert_eq!(start().len(), 1);
    assert_eq!(start().len(), 1, "no copy yet");
    fs::remove_file(b.damaged()).unwrap();
    assert!(start()[0].copied);
    assert_eq!(start(), [], "it was told");
    fs::write(b.paths.library_file(), "not json either").unwrap();
    assert_eq!(start().len(), 1, "another damage");
}

/// N8, REQ-DATA-17a: the file is a folder, which no system reads as a file.
#[test]
fn a_file_that_cannot_be_opened_is_told_until_a_save_works() {
    let b = Bed::new();
    let file = b.paths.settings_file();
    fs::create_dir(&file).unwrap();
    b.store.load_settings();
    let unreadable = (DataFile::Settings, StartKind::Unreadable, None, false);
    assert_eq!(b.found(), unreadable);
    assert_eq!(b.start()[0].show.as_deref(), file.to_str());
    b.store.save_settings(&off("nes"));
    assert_eq!(b.found(), unreadable);
    assert_eq!(b.refused().why, Why::Unreadable);
    // told again at the next start
    let next = JsonStore::new(b.paths.clone());
    next.load_settings();
    assert_eq!(next.health().notices().start.len(), 1);

    fs::remove_dir(&file).unwrap();
    b.store.save_settings(&off("nes"));
    let now = b.health.notices();
    assert_eq!((now.start, now.unsaved), (vec![], vec![]));
}

/// N8, REQ-DATA-17b: also when the drive is back but the file was not loaded again.
#[cfg(unix)]
#[test]
fn a_link_to_a_place_that_is_not_there_is_away() {
    let b = Bed::new();
    let drive = b.paths.data_dir().join("drive");
    std::os::unix::fs::symlink(drive.join("lib.json"), b.paths.library_file()).unwrap();
    b.store.load_meta();
    let away = (DataFile::Library, StartKind::Away, None, false);
    assert_eq!(b.found(), away);
    assert_eq!(b.start()[0].show, None);
    b.store.save_meta(&played(1));
    assert_eq!(b.refused().why, Why::Away);
    fs::create_dir(&drive).unwrap();
    fs::write(drive.join("lib.json"), "{}").unwrap();
    b.store.save_meta(&played(1));
    assert_eq!(b.refused().why, Why::Away);
    assert_eq!(b.refused().tries, 2);
}

/// N9: a link that broke after a good load.
#[cfg(unix)]
#[test]
fn a_link_that_breaks_after_the_load_is_away() {
    let b = Bed::new();
    let real = b.paths.data_dir().join("real.json");
    fs::write(&real, "{}").unwrap();
    std::os::unix::fs::symlink(&real, b.paths.library_file()).unwrap();
    b.store.load_meta();
    fs::remove_file(&real).unwrap();
    b.store.save_meta(&played(1));
    assert_eq!(b.refused().why, Why::Away);
    assert_eq!(b.start(), []);
}

/// 14.4: the copy is made by a later try whose write fails.
#[test]
fn a_copy_that_is_made_later_is_told_with_the_same_id() {
    let b = Bed::new();
    fs::write(b.damaged(), "in the way").unwrap();
    fs::write(b.paths.library_file(), "not json").unwrap();
    b.store.load_meta();
    let before = b.start()[0].clone();
    fs::remove_file(b.damaged()).unwrap();
    let events = b.events();
    b.library_fails(&played(1), io::ErrorKind::StorageFull);
    let after = b.start()[0].clone();
    assert_eq!((after.id, after.copied), (before.id, true));
    assert_eq!(fs::read(after.show.unwrap()).unwrap(), b"not json");
    assert_eq!(b.events(), events + 1);
    b.store.save_meta(&played(1));
    assert_eq!(b.start().len(), 1, "what was lost stays lost");
}

/// N9, REQ-DATA-18b, 18c
#[test]
fn many_failed_saves_are_one_notice_until_a_save_works() {
    let b = Bed::library("{}");
    for n in 1..=100 {
        b.library_fails(&played(n), io::ErrorKind::StorageFull);
        assert_eq!(b.refused().tries, n);
        assert_eq!(b.refused().id, b.events.lock().unwrap()[0].unsaved[0].id);
    }
    assert_eq!(b.events(), 100);
    let first = b.refused();
    assert_eq!((first.file, first.why), (DataFile::Library, Why::DiskFull));
    b.store.save_meta(&played(1));
    assert_eq!(b.unsaved(), []);
    b.store.save_meta(&played(2));
    assert_eq!(b.events(), 101, "nothing changed at the second good save");

    b.library_fails(&played(3), io::ErrorKind::StorageFull);
    let again = b.refused();
    assert_eq!(again.tries, 101);
    assert_ne!(again.id, first.id);
    b.library_fails(&played(3), io::ErrorKind::PermissionDenied);
    let other = b.refused();
    assert_eq!((other.tries, other.why), (102, Why::CannotWrite));
    assert_ne!(other.id, again.id);

    let events = b.events.lock().unwrap();
    assert!(events.windows(2).all(|w| w[0].seq < w[1].seq));
    assert_eq!(events.last(), Some(&b.health.notices()));
}

/// N9, REQ-DATA-18a, 18e, 18f: the causes that the tests above do not have.
#[test]
fn each_cause_is_named() {
    let b = Bed::library("{}");
    b.library_fails(&played(1), io::ErrorKind::QuotaExceeded);
    assert_eq!(b.refused().why, Why::DiskFull);

    let b = Bed::library("not json");
    fs::remove_dir_all(b.damaged()).unwrap();
    fs::write(b.damaged(), "in the way").unwrap();
    let next = JsonStore::new(b.paths.clone());
    next.load_meta();
    next.save_meta(&played(1));
    assert_eq!(next.health().notices().unsaved[0].why, Why::CannotWrite);

    let b = Bed::new();
    b.store.load_meta();
    fs::write(b.paths.library_file(), "of another program").unwrap();
    b.store.save_meta(&played(1));
    assert_eq!(b.refused().why, Why::Appeared);

    // the settings are missing, so the game folders are marked first; they are not folders here
    let b = Bed::new();
    fs::create_dir_all(b.paths.native_dir()).unwrap();
    fs::write(b.paths.native_dir().join("pc"), "").unwrap();
    b.store.load_settings();
    b.store.save_settings(&off("nes"));
    assert_eq!(b.refused().why, Why::NotMarked);
    assert_eq!(b.refused().file, DataFile::Settings);
}

/// N9: one cause for both would hide the full disk. Our own new tries of the settings, one with
/// each good save of the library, are not counted and not told.
#[test]
fn each_file_has_its_own_cause_and_count() {
    let b = Bed::library("{}");
    fs::create_dir(b.paths.settings_file()).unwrap();
    b.store.load_settings();
    b.store.save_settings(&off("nes"));
    b.store.save_settings(&off("nes"));
    let settings = b.refused();
    assert_eq!((settings.tries, settings.why), (2, Why::Unreadable));
    b.library_fails(&played(1), io::ErrorKind::StorageFull);
    let both = b.unsaved();
    assert_eq!(both.len(), 2);
    assert_eq!(both[0], settings);
    assert_eq!(
        (both[1].file, both[1].why),
        (DataFile::Library, Why::DiskFull)
    );

    b.store.save_meta(&played(1));
    assert_eq!(b.refused(), settings);
    let events = b.events();
    b.store.save_meta(&played(2));
    b.health.retry_within(LONG);
    assert_eq!(b.refused(), settings);
    assert_eq!(b.events(), events);
}

/// N19, REQ-DATA-20a: both files.
#[test]
fn the_last_try_writes_what_waits() {
    let b = Bed::library("{}");
    b.settings_fail(&off("nes"), io::ErrorKind::StorageFull);
    b.library_fails(&played(7), io::ErrorKind::StorageFull);
    b.library_fails(&played(8), io::ErrorKind::StorageFull);
    b.health.retry_within(LONG);
    assert_eq!(b.saved_library(), played(8));
    assert_eq!(b.saved_settings(), off("nes"));
    assert_eq!(b.unsaved(), []);
}

/// N19, REQ-DATA-20b
#[test]
fn with_nothing_waiting_the_last_try_writes_nothing() {
    let b = Bed::library("{}");
    b.library_fails(&played(1), io::ErrorKind::StorageFull);
    b.store.save_meta(&played(2));
    // not our bytes: a save would replace them
    fs::write(b.paths.library_file(), "{ }").unwrap();
    b.health.retry_within(LONG);
    assert_eq!(fs::read(b.paths.library_file()).unwrap(), b"{ }");
    assert!(!b.paths.settings_file().exists());
}

/// N21, REQ-DATA-20c: it fails, says so in its state, and can be asked again.
#[test]
fn a_last_try_that_fails_returns() {
    let b = Bed::library("{}");
    fs::remove_file(b.paths.library_file()).unwrap();
    fs::create_dir(b.paths.library_file()).unwrap();
    b.store.save_meta(&played(1));
    let before = b.refused();
    let began = Instant::now();
    b.health.retry_within(LONG);
    assert!(began.elapsed() < LONG / 2);
    assert_eq!(b.refused(), before);
    fs::remove_dir(b.paths.library_file()).unwrap();
    b.health.retry_within(LONG);
    assert_eq!(b.saved_library(), played(1));
}

/// N21, REQ-DATA-20d: another save holds the files and does not finish.
#[test]
fn the_last_try_waits_no_longer_than_its_limit() {
    let b = Bed::library("{}");
    b.settings_fail(&off("nes"), io::ErrorKind::StorageFull);
    let (holds, held) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let limit = Duration::from_millis(200);
    std::thread::scope(|s| {
        s.spawn(|| {
            b.store.save_with(&played(1), move |f, bytes| {
                holds.send(()).unwrap();
                let _ = released.recv();
                f.write_all(bytes)
            });
        });
        held.recv().unwrap();
        let began = Instant::now();
        b.health.retry_within(limit);
        let took = began.elapsed();
        release.send(()).unwrap();
        assert!(took >= limit, "it did try: {took:?}");
        assert!(took < LONG / 2, "{took:?}");
    });
    assert_eq!(b.saved_library(), played(1));
}

/// N38, R8, both ways round.
#[test]
fn a_save_that_works_also_saves_the_other_file_that_waits() {
    let b = Bed::library("{}");
    b.settings_fail(&off("nes"), io::ErrorKind::StorageFull);
    b.store.save_meta(&played(1));
    assert_eq!(b.saved_settings(), off("nes"));
    assert_eq!(b.saved_library(), played(1));
    assert_eq!(b.unsaved(), []);

    b.library_fails(&played(2), io::ErrorKind::StorageFull);
    b.store.save_settings(&off("snes"));
    assert_eq!(b.saved_library(), played(2));
    assert_eq!(b.unsaved(), []);
}

/// The files that a restore put in place, in bytes that vuretro itself would not write.
fn restore(b: &Bed) -> [(PathBuf, &'static str); 2] {
    let files = [
        (b.paths.settings_file(), r#"{"disabled":["restored"]}"#),
        (b.paths.library_file(), r#"{"/restored":{"play_secs":5}}"#),
    ];
    for (path, text) in &files {
        fs::write(path, text).unwrap();
    }
    b.store.load_settings();
    b.store.load_meta();
    files
}
#[track_caller]
fn unchanged(path: &Path, text: &str) {
    assert_eq!(fs::read_to_string(path).unwrap(), text);
}

/// N39, REQ-DATA-20e
#[test]
fn the_last_try_never_writes_old_values_over_restored_files() {
    let b = Bed::library("{}");
    b.settings_fail(&off("nes"), io::ErrorKind::StorageFull);
    b.library_fails(&played(1), io::ErrorKind::StorageFull);
    let files = restore(&b);
    assert_eq!(b.unsaved(), [], "nothing waits any more");
    b.health.retry_within(LONG);
    for (path, text) in &files {
        unchanged(path, text);
    }
}

/// N43, REQ-DATA-20e: at the next change.
#[test]
fn nor_does_the_next_save_of_the_other_file() {
    let b = Bed::library("{}");
    b.settings_fail(&off("nes"), io::ErrorKind::StorageFull);
    let [(settings, text), _] = restore(&b);
    b.store.save_meta(&played(3));
    assert_eq!(b.saved_library(), played(3));
    unchanged(&settings, text);
}

/// N40
#[test]
fn the_listener_may_ask_for_the_notices() {
    let b = Bed::library("{}");
    let (tell, told) = mpsc::channel();
    let health = b.health.clone();
    b.health.on_change(move |n| {
        let _ = tell.send((n.clone(), health.notices()));
    });
    let store = b.store;
    std::thread::spawn(move || {
        store.save_with(&played(1), |_, _| Err(io::ErrorKind::StorageFull.into()));
    });
    let (given, asked) = told.recv_timeout(LONG).expect("told, and not blocked");
    assert_eq!(given, asked);
    assert_eq!(given.unsaved.len(), 1);
}

/// 14.4: the names that the page reads.
#[test]
fn the_notices_have_the_names_of_the_contract() {
    let b = Bed::library(r#"{"/a": 5}"#);
    b.library_fails(&played(1), io::ErrorKind::StorageFull);
    let n = b.health.notices();
    assert_eq!((n.start.len(), n.unsaved.len()), (1, 1));
    assert_eq!(
        serde_json::to_value(&n).unwrap(),
        serde_json::json!({
            "seq": n.seq,
            "start": [{ "id": n.start[0].id, "file": "library", "kind": "part", "games": 1,
                "copied": true, "show": n.start[0].show }],
            "unsaved": [{ "id": n.unsaved[0].id, "file": "library", "tries": 1, "why": "diskFull" }],
        })
    );
}

/// N40: no lock at all is held, so a listener that is slow or replaces itself blocks nobody.
#[test]
fn the_listener_may_put_another_in_its_place() {
    let b = Bed::library("{}");
    let (tell, told) = mpsc::channel();
    let health = b.health.clone();
    b.health.on_change(move |_| {
        health.on_change(|_| {});
        let _ = tell.send(());
    });
    let store = b.store;
    std::thread::spawn(move || {
        store.save_with(&played(1), |_, _| Err(io::ErrorKind::StorageFull.into()));
    });
    told.recv_timeout(LONG).expect("told, and not blocked");
}
