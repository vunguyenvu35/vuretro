//! A restore needs a copy of what it replaces (REQ-BACKUP-04d, 09e, 10d, 10e; O7, S9 to S11 and S15 to S17 of
//! the tech design of BACKUP-SYSTEM-1). The real `App`, the real adapters, a temporary folder.
#![cfg(unix)]
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use vuretro_core::backup::BackupOptions;
use vuretro_core::{paths::Paths, service::App};
use vuretro_library::adapters::*;

/// Every file, folder and link of the data folder but the copies and the log.
fn files(paths: &Paths) -> BTreeMap<PathBuf, String> {
    let dir = paths.data_dir();
    let all = walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok);
    all.filter(|e| {
        let rel = e.path().strip_prefix(dir).unwrap();
        !rel.starts_with("backups") && !rel.starts_with("logs")
    })
    .map(|e| {
        let what = match e.path_is_symlink() {
            true => format!("link to {:?}", fs::read_link(e.path()).unwrap()),
            false => format!("{:?} {:?}", e.file_type(), fs::read(e.path()).ok()),
        };
        (e.path().into(), what)
    })
    .collect()
}

fn chmod(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

/// Screen spec, 3b. It never speaks of an older backup.
const NO_COPY: &str = "Vuretro could not make a copy of what you have now\nNothing was restored. Check that your account can change the “backups” folder, then restore again.";

struct Bed {
    dir: tempfile::TempDir,
    paths: Paths,
    app: App,
}

impl Bed {
    /// With a backup of its files, and other content in them now.
    fn new() -> Bed {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let p = paths.clone();
        let app = App::new(
            p.clone(),
            Box::new(JsonStore::new(p.clone())),
            Box::new(FsCatalog::new(p.clone())),
            Box::new(FsLocator::new(p.clone())),
            Box::new(ProcessLauncher::new(p.clone())),
        )
        .with_archive(Box::new(ZipBackup::new(p)));
        let b = Bed { dir, paths, app };
        b.write("in the backup");
        let all = BackupOptions {
            saves: true,
            covers: true,
        };
        b.app.create_backup(&b.zip(), all).unwrap();
        b.write("newer");
        b
    }
    fn write(&self, text: &str) {
        for name in ["a", "b", "c", "d", "snes/e"] {
            let file = self.at(&format!("saves/{name}.srm"));
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        fs::create_dir_all(self.at("covers")).unwrap();
        fs::write(self.at("covers/a.png"), text).unwrap();
        fs::write(self.at("library.json"), format!("{{\"/{text}\": {{}}}}")).unwrap();
    }
    fn zip(&self) -> String {
        self.dir.path().join("b.zip").to_str().unwrap().into()
    }
    fn at(&self, name: &str) -> PathBuf {
        self.paths.data_dir().join(name)
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.at(name)).unwrap()
    }
    /// The one safety copy.
    fn copy(&self) -> PathBuf {
        let mut all = fs::read_dir(self.at("backups")).unwrap();
        let copy = all.next().unwrap().unwrap().path();
        assert!(all.next().is_none());
        copy
    }
    /// Every file in the folder of the copies, by its name.
    fn copies(&self) -> BTreeMap<String, Vec<u8>> {
        let all = fs::read_dir(self.at("backups")).unwrap().map(|e| {
            let e = e.unwrap();
            let name = e.file_name().into_string().unwrap();
            (name, fs::read(e.path()).unwrap())
        });
        all.collect()
    }
    fn log(&self) -> String {
        fs::read_to_string(self.paths.logs_dir().join("data.log")).unwrap_or_default()
    }
}

impl Drop for Bed {
    fn drop(&mut self) {
        for name in ["saves", "saves/snes", "backups"] {
            if self.at(name).is_dir() {
                chmod(&self.at(name), 0o755);
            }
        }
    }
}

fn reads_all() -> bool {
    let f = tempfile::NamedTempFile::new().unwrap();
    chmod(f.path(), 0o000);
    fs::File::open(f.path()).is_ok() // root
}

/// O7: the copy cannot be written.
#[test]
fn without_a_whole_safety_copy_nothing_is_restored() {
    if reads_all() {
        return;
    }
    let b = Bed::new();
    fs::create_dir_all(b.at("backups")).unwrap();
    chmod(&b.at("backups"), 0o555);
    let before = files(&b.paths);
    assert_eq!(b.app.restore_backup(&b.zip()).unwrap_err().text, NO_COPY);
    assert_eq!(files(&b.paths), before);
    chmod(&b.at("backups"), 0o755);

    b.app.restore_backup(&b.zip()).unwrap();
    assert_eq!(b.read("saves/a.srm"), "in the backup");
    assert_eq!(b.log(), "", "nothing was missing");
    b.copy();
}

/// S9: 10d. Something is there that the restore would replace and the copy does not hold.
#[test]
fn a_restore_that_would_replace_what_was_not_copied_changes_nothing() {
    if reads_all() {
        return;
    }
    const ONE: &str = "Vuretro could not copy this first, and the restore would replace it:\n";
    const MORE: &str = "Vuretro could not copy these first, and the restore would replace them:\n";
    const LAST: &str = "\nCheck these places, or move them to another folder, then restore again.";
    type Change = fn(&Bed);
    let cases: [(Change, String); 9] = [
        (
            |b| chmod(&b.at("saves/a.srm"), 0o000),
            format!("{ONE}Game saves (saves/a.srm)\nCheck that it can be opened, or move it to another folder, then restore again."),
        ),
        (
            |b| chmod(&b.at("library.json"), 0o000),
            format!("{ONE}Library\nCheck that it can be opened, or move it to another folder, then restore again."),
        ),
        (
            // nobody can tell what is in it
            |b| chmod(&b.at("saves/snes"), 0o000),
            format!("{ONE}Game saves (folder saves/snes)\nCheck that it can be opened, or move it to another folder, then restore again."),
        ),
        (
            |b| {
                let other = b.dir.path().join("other.srm");
                fs::rename(b.at("saves/a.srm"), &other).unwrap();
                symlink(other, b.at("saves/a.srm")).unwrap();
            },
            format!("{ONE}Game saves (saves/a.srm)\nMove it to another folder, then restore again."),
        ),
        (
            // what is behind the link would be replaced
            |b| {
                let other = b.dir.path().join("other");
                fs::rename(b.at("saves/snes"), &other).unwrap();
                symlink(other, b.at("saves/snes")).unwrap();
            },
            format!("{ONE}Game saves (saves/snes)\nMove it to another folder, then restore again."),
        ),
        (
            |b| {
                fs::remove_file(b.at("saves/a.srm")).unwrap();
                fs::create_dir(b.at("saves/a.srm")).unwrap();
            },
            format!("{ONE}Game saves (folder saves/a.srm)\nMove it to another folder, then restore again."),
        ),
        (
            |b| {
                fs::remove_dir_all(b.at("saves")).unwrap();
                symlink(b.dir.path().join("drive"), b.at("saves")).unwrap();
            },
            format!("{ONE}Game saves, all or in part\nIt leads to a place that is not there. If that is a drive, connect it, then restore again."),
        ),
        (
            |b| {
                chmod(&b.at("saves/a.srm"), 0o000);
                chmod(&b.at("covers/a.png"), 0o000);
            },
            format!("{MORE}Game saves (saves/a.srm)\nCover pictures (covers/a.png){LAST}"),
        ),
        (
            |b| {
                for name in ["a", "b", "c", "d"] {
                    chmod(&b.at(&format!("saves/{name}.srm")), 0o000);
                }
            },
            format!("{MORE}Game saves (saves/a.srm)\nGame saves (saves/b.srm)\nand 2 more{LAST}"),
        ),
    ];
    for (n, (change, told)) in cases.into_iter().enumerate() {
        let b = Bed::new();
        change(&b);
        let before = files(&b.paths);
        let outside = |b: &Bed| {
            let all = [
                b.dir.path().join("other.srm"),
                b.dir.path().join("other/e.srm"),
            ];
            all.map(|f| fs::read(f).ok())
        };
        let outside_before = outside(&b);
        let e = b
            .app
            .restore_backup(&b.zip())
            .expect_err(&format!("case {n}"));
        let first = "Nothing was restored, and nothing was changed";
        assert_eq!(e.text, format!("{first}\n{told}"), "case {n}");
        // the same places as data, to show the first one in its folder; the text names two or
        // three and counts the rest
        assert!(!e.left_out.is_empty(), "case {n}");
        for lost in e.left_out.iter().take(2) {
            assert!(e.text.contains(&lost.place), "case {n}: {lost:?}");
            assert_eq!(lost.show, Some(b.at(&lost.path).display().to_string()));
        }
        assert!(e.cards_kept.is_empty());
        assert_eq!(files(&b.paths), before, "case {n}");
        assert_eq!(outside(&b), outside_before, "case {n}");
    }
}

/// S10: 10d. What the copy lacks is not touched by the restore.
#[test]
fn what_the_restore_does_not_touch_does_not_stop_it() {
    if reads_all() {
        return;
    }
    let b = Bed::new();
    fs::write(b.at("saves/new.srm"), "only here").unwrap();
    chmod(&b.at("saves/new.srm"), 0o000);
    symlink("/", b.at("saves/link")).unwrap();
    b.app.restore_backup(&b.zip()).unwrap();
    assert_eq!(b.read("saves/a.srm"), "in the backup");
    chmod(&b.at("saves/new.srm"), 0o644);
    assert_eq!(b.read("saves/new.srm"), "only here");
    let log = b.log();
    assert_eq!(log.lines().count(), 1, "{log}");
    assert!(
        log.contains("saves/link") && log.contains("saves/new.srm"),
        "{log}"
    );

    // the same file under another spelling, on a disk that does not tell them apart
    let b = Bed::new();
    if b.at("saves/A.SRM").exists() {
        fs::rename(b.at("saves/a.srm"), b.at("saves/A.SRM")).unwrap();
        b.app.restore_backup(&b.zip()).unwrap();
        assert_eq!(b.read("saves/a.srm"), "in the backup");
    }

    // a new computer, and one that lacks some places
    let b = Bed::new();
    fs::remove_dir_all(b.paths.data_dir()).unwrap();
    b.app.restore_backup(&b.zip()).unwrap();
    assert_eq!(b.read("saves/snes/e.srm"), "in the backup");
    let b = Bed::new();
    fs::remove_dir_all(b.at("covers")).unwrap();
    fs::remove_file(b.at("saves/a.srm")).unwrap();
    b.app.restore_backup(&b.zip()).unwrap();
    assert_eq!(b.read("covers/a.png"), "in the backup");
}

/// S11: 10e
#[test]
fn the_safety_copy_holds_the_covers_that_are_replaced() {
    let b = Bed::new();
    b.app.restore_backup(&b.zip()).unwrap();
    assert_eq!(b.read("covers/a.png"), "in the backup");
    // the next copy can fall into the same second and get the same name
    let copy = b.dir.path().join("copy.zip");
    fs::rename(b.copy(), &copy).unwrap();
    b.app.restore_backup(copy.to_str().unwrap()).unwrap();
    assert_eq!(b.read("covers/a.png"), "newer");
    assert_eq!(b.read("saves/a.srm"), "newer");
}

/// C9, C12 through the app: a bad card on this computer does not stop the restore of a good one, and
/// is not lost.
#[test]
fn a_bad_card_does_not_stop_a_restore_and_is_not_lost() {
    let b = Bed::new();
    let card = b.at("system/dc/vmu_save_A1.bin");
    fs::create_dir_all(card.parent().unwrap()).unwrap();
    fs::write(&card, vec![1; 131_072]).unwrap();
    b.app.create_backup(&b.zip(), Default::default()).unwrap();
    fs::write(&card, "half a card").unwrap();
    let s = b.app.restore_backup(&b.zip()).unwrap();
    assert_eq!(fs::read(&card).unwrap(), vec![1; 131_072]);
    assert_eq!(s.cards_kept.len(), 1);
    assert_eq!(fs::read(&s.cards_kept[0].show).unwrap(), b"half a card");
    let copies = b.copies();
    assert_eq!(copies.len(), 2, "the safety copy and the old card");
    assert_eq!(copies[&s.cards_kept[0].kept], b"half a card");
}

fn seconds() -> u64 {
    let now = std::time::SystemTime::now();
    let since = now.duration_since(std::time::UNIX_EPOCH).unwrap();
    since.as_secs()
}

/// The start of a second, so that what follows falls into it.
fn new_second() -> u64 {
    let before = seconds();
    while seconds() == before {
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    before + 1
}

/// S15: 10d. A refused restore takes the copy of this try away again, and nothing else.
#[test]
fn a_refused_restore_leaves_no_copy_behind() {
    if reads_all() {
        return;
    }
    let b = Bed::new();
    fs::create_dir_all(b.at("backups")).unwrap();
    fs::write(b.at("backups/before-restore-1000.zip"), "an older copy").unwrap();
    fs::write(b.at("backups/mine.txt"), "of the person").unwrap();
    chmod(&b.at("saves/a.srm"), 0o000);
    let (before, copies) = (files(&b.paths), b.copies());
    for _ in 0..2 {
        let e = b.app.restore_backup(&b.zip()).unwrap_err().text;
        assert!(e.starts_with("Nothing was restored, and nothing"), "{e}");
        assert!(b.copies() == copies, "{:?}", b.copies().keys());
        assert_eq!(files(&b.paths), before);
    }

    // it stops while it writes: the copy is needed
    chmod(&b.at("saves/a.srm"), 0o444);
    let e = b.app.restore_backup(&b.zip()).unwrap_err().text;
    assert!(e.starts_with("cannot write "), "{e}");
    assert_eq!(b.copies().len(), copies.len() + 1);
    // and after one that works
    chmod(&b.at("saves/a.srm"), 0o644);
    b.app.restore_backup(&b.zip()).unwrap();
    assert_eq!(b.copies().len(), copies.len() + 2);
    for (name, content) in copies {
        assert!(b.copies()[&name] == content, "{name}");
    }
}

/// S16: 09e. A safety copy never takes a name that something has.
#[test]
fn a_safety_copy_never_replaces_another_one() {
    for refused in [false, true] {
        if refused && reads_all() {
            return;
        }
        let b = Bed::new();
        b.app.restore_backup(&b.zip()).unwrap();
        let newer = fs::read(b.copy()).unwrap();
        fs::remove_file(b.copy()).unwrap();
        if refused {
            chmod(&b.at("saves/a.srm"), 0o000);
        }
        let now = new_second();
        let copy = b.at(&format!("backups/before-restore-{now}.zip"));
        fs::write(&copy, &newer).unwrap();
        // the next name is taken too, by what is no file
        symlink(
            "nowhere",
            b.at(&format!("backups/before-restore-{}.zip", now + 1)),
        )
        .unwrap();
        let done = b.app.restore_backup(copy.to_str().unwrap());
        assert_eq!(done.is_err(), refused, "{done:?}");
        assert!(fs::read(&copy).unwrap() == newer, "the copy was replaced");
        assert!(fs::symlink_metadata(b.at("backups/nowhere")).is_err());
        let third = b.at(&format!("backups/before-restore-{}.zip", now + 2));
        assert_eq!(third.exists(), !refused);
        if !refused {
            assert_eq!(b.read("saves/a.srm"), "newer");
            assert_eq!(b.read("covers/a.png"), "newer");
        }
    }
}

/// S17: 10d, 10e. The manifest does not say that there are covers.
#[test]
fn covers_that_the_backup_does_not_name_are_not_replaced_uncopied() {
    let b = Bed::new();
    let odd = b.dir.path().join("odd.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&odd).unwrap());
    let manifest = r#"{"format":1,"app_version":"1","created":5,"includes":["saves"]}"#;
    for (name, text) in [("manifest.json", manifest), ("data/covers/a.png", "odd")] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    let before = files(&b.paths);
    let e = b
        .app
        .restore_backup(odd.to_str().unwrap())
        .unwrap_err()
        .text;
    assert!(e.contains("Cover pictures (covers/a.png)"), "{e}");
    assert_eq!(files(&b.paths), before);

    fs::remove_file(b.at("covers/a.png")).unwrap();
    b.app.restore_backup(odd.to_str().unwrap()).unwrap();
    assert_eq!(b.read("covers/a.png"), "odd");
}
