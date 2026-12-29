//! Backups that lack something (BACKUP-SAVES-SKIPPED-1; tech design of BACKUP-SYSTEM-1, 2a, S1 to
//! S8, S12, S14): it is told, and an older backup keeps its place. Made-up files only.
use super::*;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use vuretro_core::backup::{Area, BackupOptions, LeftOut, Why, MISSING, NOTHING_READ};

const OLD: &[u8] = b"the older backup";
const FILES: [&str; 8] = [
    "settings.json",
    "library.json",
    "config/controls.json",
    "dats/a.dat",
    "saves/zelda.srm",
    "saves/snes/mario.srm",
    "saves/snes/x/deep.srm",
    "covers/z.png",
];

struct Bed {
    dir: tempfile::TempDir,
    backup: ZipBackup,
    /// Made readable again at the end, or the folder cannot be removed.
    locked: RefCell<Vec<PathBuf>>,
}

impl Drop for Bed {
    fn drop(&mut self) {
        self.unlock();
    }
}

impl Bed {
    fn new() -> Bed {
        let dir = tempfile::tempdir().unwrap();
        for name in FILES {
            let file = dir.path().join("data").join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, name).unwrap();
        }
        fs::create_dir(dir.path().join("out")).unwrap();
        let backup = ZipBackup::new(Paths::new(dir.path().join("data")));
        let locked = RefCell::default();
        Bed {
            dir,
            backup,
            locked,
        }
    }
    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }
    fn data(&self, name: &str) -> PathBuf {
        self.at("data").join(name)
    }
    fn dest(&self) -> PathBuf {
        self.at("out/b.zip")
    }
    fn make_with(
        &self,
        dest: &Path,
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> Result<BackupSummary, String> {
        let all = BackupOptions {
            saves: true,
            covers: true,
        };
        self.backup.create(dest, &all.includes(), "1", 1, at)
    }
    fn make(&self) -> BackupSummary {
        self.make_with(&self.dest(), &|_| Ok(())).unwrap()
    }
    fn out(&self) -> Vec<String> {
        let all = fs::read_dir(self.at("out")).unwrap();
        let mut v: Vec<_> = all
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        v.sort();
        v
    }
    /// False for an account that reads everything (root).
    #[cfg(unix)]
    fn lock(&self, name: &str) -> bool {
        use std::os::unix::fs::PermissionsExt;
        let path = self.data(name);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        self.locked.borrow_mut().push(path.clone());
        File::open(path).is_err()
    }
    fn unlock(&self) {
        for path in self.locked.take() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
            }
            #[cfg(not(unix))]
            let _ = path;
        }
    }
    fn left_out(&self, file: &str, folder: bool, why: Why) -> LeftOut {
        let mut l = LeftOut::new(file, folder, why).unwrap();
        l.show = Some(self.data(file).to_string_lossy().into());
        l
    }
}

/// The entries in their order; each can be read whole.
fn entries(zip: &Path) -> Vec<String> {
    let mut zip = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            io::copy(&mut entry, &mut io::sink()).unwrap();
            entry.name().unwrap().into_owned()
        })
        .collect()
}

/// Every file of the data folder but `without` is in the backup, and nothing else.
#[track_caller]
fn holds_all_but(zip: &Path, without: &[&str]) {
    let mut found = entries(zip);
    assert_eq!(found.remove(0), MANIFEST);
    found.retain(|n| n != MISSING);
    found.sort();
    let mut all: Vec<String> = FILES.iter().map(|f| format!("data/{f}")).collect();
    all.retain(|f| !without.iter().any(|w| f[5..].starts_with(w)));
    all.sort();
    assert_eq!(found, all);
}

fn list_in(zip: &Path) -> Option<Value> {
    let mut zip = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
    let mut text = String::new();
    zip.by_name(MISSING)
        .ok()?
        .read_to_string(&mut text)
        .unwrap();
    Some(serde_json::from_str(&text).unwrap())
}

/// S1: 10a, 10c
#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_opened_is_told_and_the_rest_is_saved() {
    let b = Bed::new();
    if !b.lock("saves/snes") {
        return;
    }
    let s = b.make();
    let told = b.left_out("saves/snes", true, Why::Unreadable);
    assert_eq!(told.place, "Game saves (folder saves/snes)");
    assert_eq!((&s.left_out[..], s.left_out_more), (&[told.clone()][..], 0));
    assert!(!s.older_kept, "there was no older one");
    assert_eq!(Path::new(&s.path), b.dest());
    assert_eq!(b.out(), ["b.zip"]);
    holds_all_but(&b.dest(), &["saves/snes"]);
    assert_eq!(s.files, FILES.len() - 2, "the list is not one of the files");
    assert_eq!(entries(&b.dest()).last().unwrap(), MISSING);
    assert_eq!(
        list_in(&b.dest()).unwrap(),
        json!({"left_out": [{"area": "saves", "file": "saves/snes", "folder": true, "why": "unreadable"}], "more": 0})
    );
    let found = b.backup.inspect_backup(&b.dest()).unwrap();
    assert_eq!(found.missing, [LeftOut { show: None, ..told }]);
    assert_eq!(found.missing_more, 0);
    // as the page gets it
    let page = serde_json::to_value(&found).unwrap();
    assert_eq!((&page["created"], &page["format"]), (&json!(1), &json!(1)));
    assert_eq!(
        page["missing"][0]["place"],
        "Game saves (folder saves/snes)"
    );
}

/// S2: 10a
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_opened_is_told_in_every_place() {
    let all = [
        ("settings.json", Area::Settings),
        ("library.json", Area::Library),
        ("config/controls.json", Area::Config),
        ("dats/a.dat", Area::Dats),
        ("saves/snes/mario.srm", Area::Saves),
        ("covers/z.png", Area::Covers),
    ];
    for (file, area) in all {
        let b = Bed::new();
        if !b.lock(file) {
            return;
        }
        let s = b.make();
        assert_eq!(s.left_out, [b.left_out(file, false, Why::Unreadable)]);
        assert_eq!(s.left_out[0].area, area);
        holds_all_but(&b.dest(), &[file]);
    }
    // several, in the order of the places
    let b = Bed::new();
    b.lock("covers");
    b.lock("saves/zelda.srm");
    b.lock("settings.json");
    let told: Vec<_> = b.make().left_out.into_iter().map(|l| l.place).collect();
    let names = ["Settings", "Game saves (saves/zelda.srm)", "Cover pictures"];
    assert_eq!(told, names);
}

/// S3: 10a, 09a
#[test]
fn a_file_that_fails_while_it_is_read_leaves_no_half_entry_but_a_write_error_ends_the_backup() {
    // at the end of the zip as well, where the bytes of the half entry are behind the list of files
    for bad in ["saves/zelda.srm", "covers/z.png"] {
        let b = Bed::new();
        let big: Vec<u8> = (0..900_000u32)
            .map(|i| (i.wrapping_mul(i) >> 7) as u8)
            .collect();
        fs::write(b.data(bad), &big).unwrap();
        fs::write(b.dest(), OLD).unwrap();
        let now_bad = Cell::new(false);
        let watch = |now: &Step| {
            if let Step::Opening(path) = now {
                now_bad.set(path.ends_with(bad));
            }
        };
        let write_fails = |now: Step| {
            watch(&now);
            match now {
                Step::Writing(n) if now_bad.get() && n > 0 => Err(io::Error::other("no write")),
                _ => Ok(()),
            }
        };
        let e = b.make_with(&b.dest(), &write_fails).unwrap_err();
        assert_eq!(e, "no write\nYour older backup is unchanged.");
        assert_eq!(b.out(), ["b.zip"]);
        assert_eq!(fs::read(b.dest()).unwrap(), OLD);
        fs::remove_file(b.dest()).unwrap();

        let read_fails = |now: Step| {
            watch(&now);
            match now {
                Step::Reading(n) if now_bad.get() && n > 0 => Err(io::Error::other("no read")),
                _ => Ok(()),
            }
        };
        let s = b.make_with(&b.dest(), &read_fails).unwrap();
        assert_eq!(s.left_out, [b.left_out(bad, false, Why::Unreadable)]);
        holds_all_but(&b.dest(), &[bad]);
    }
}

/// S4: 10a, 10b
#[cfg(unix)]
#[test]
fn a_linked_place_is_followed_and_a_link_deeper_is_told() {
    use std::os::unix::fs::symlink;
    let b = Bed::new();
    for name in ["saves", "settings.json", "library.json"] {
        fs::rename(b.data(name), b.at(name)).unwrap();
        symlink(b.at(name), b.data(name)).unwrap();
    }
    let s = b.make();
    assert_eq!(s.left_out, []);
    assert_eq!(list_in(&b.dest()), None);
    holds_all_but(&b.dest(), &[]);

    fs::create_dir(b.at("outside")).unwrap();
    fs::write(b.at("outside/secret"), "s").unwrap();
    symlink(b.at("outside"), b.at("saves/a")).unwrap();
    symlink(b.at("outside/secret"), b.at("saves/b.srm")).unwrap();
    symlink(b.at("nowhere"), b.at("saves/c.srm")).unwrap();
    symlink("..", b.at("saves/snes/up")).unwrap();
    // a socket is no file, folder or link
    std::os::unix::net::UnixListener::bind(b.at("saves/d.sock")).unwrap();
    let s = b.make();
    let link = |f| b.left_out(f, false, Why::Link);
    let told = [
        link("saves/a"),
        link("saves/b.srm"),
        link("saves/c.srm"),
        b.left_out("saves/d.sock", false, Why::NotFile),
        link("saves/snes/up"),
    ];
    assert_eq!(s.left_out, told);
    holds_all_but(Path::new(&s.path), &[]);
}

/// S5: 10b
#[cfg(unix)]
#[test]
fn a_place_on_a_drive_that_is_away_is_told_once() {
    let b = Bed::new();
    fs::remove_dir_all(b.data("saves")).unwrap();
    std::os::unix::fs::symlink(b.at("drive/saves"), b.data("saves")).unwrap();
    let s = b.make();
    assert_eq!(s.left_out, [b.left_out("saves", false, Why::Away)]);
    assert_eq!(s.left_out[0].place, "Game saves, all or in part");
    holds_all_but(&b.dest(), &["saves"]);

    // it goes while the backup is made, also after something of it could not be read
    let b = Bed::new();
    fs::write(b.data("saves/aaa"), "x").unwrap();
    if !b.lock("saves/aaa") {
        return;
    }
    let goes = |now: Step| {
        if matches!(now, Step::Opening(p) if p.ends_with("saves/zelda.srm")) {
            fs::rename(b.data("saves"), b.at("away"))?;
        }
        Ok(())
    };
    let s = b.make_with(&b.dest(), &goes).unwrap();
    fs::rename(b.at("away"), b.data("saves")).unwrap();
    assert_eq!(s.left_out.len(), 1, "{:?}", s.left_out);
    let told = &s.left_out[0];
    assert_eq!((told.file.as_str(), told.why), ("saves", Why::Away));
    assert_eq!(told.show, None, "it cannot be shown");
}

/// S6: 10b
#[test]
fn what_nobody_misses_is_not_told() {
    let b = Bed::new();
    fs::remove_dir_all(b.data("dats")).unwrap();
    for name in ["covers/g.icon", "covers/g.icon.tmp", "saves/.a.srm.1-2.tmp"] {
        fs::write(b.data(name), "x").unwrap();
    }
    let removed = |now: Step| {
        if matches!(now, Step::Opening(p) if p.ends_with("saves/zelda.srm")) {
            fs::remove_file(b.data("saves/zelda.srm"))?;
        }
        Ok(())
    };
    let s = b.make_with(&b.dest(), &removed).unwrap();
    assert_eq!((s.left_out, s.left_out_more), (vec![], 0));
    assert_eq!(list_in(&b.dest()), None);
    holds_all_but(&b.dest(), &["dats", "saves/zelda.srm"]);
    let found = b.backup.inspect_backup(&b.dest()).unwrap();
    assert_eq!((found.missing, found.missing_more), (vec![], 0));
}

/// S7: 10a
#[cfg(unix)]
#[test]
fn a_backup_of_nothing_is_refused_unless_there_is_nothing() {
    for older in [true, false] {
        let b = Bed::new();
        if older {
            fs::write(b.dest(), OLD).unwrap();
        }
        let tops = [
            "settings.json",
            "library.json",
            "config",
            "dats",
            "saves",
            "covers",
        ];
        if !tops.iter().all(|t| b.lock(t)) {
            return;
        }
        let e = b.make_with(&b.dest(), &|_| Ok(())).unwrap_err();
        let why = "Check that the Vuretro data folder can be opened, then back up again.";
        let mut told = format!("{NOTHING_READ}\n{why}");
        if older {
            told += "\nYour older backup is unchanged.";
            assert_eq!(fs::read(b.dest()).unwrap(), OLD);
        }
        assert_eq!(e, told);
        assert_eq!(b.out().len(), usize::from(older));
    }
    // a new user has nothing yet
    let b = Bed::new();
    fs::remove_dir_all(b.at("data")).unwrap();
    assert_eq!(b.make().files, 0);
}

/// S8, S14: 10c. What is not understood is told as "something is missing".
#[test]
fn a_list_that_cannot_be_read_says_that_something_is_missing() {
    let entry = json!({"area": "saves", "file": "saves/a", "folder": false, "why": "link"});
    let with = |key: &str, value: Value| {
        let mut e = entry.clone();
        e[key] = value;
        json!({"left_out": [entry, e], "more": 0}).to_string()
    };
    let mut good = json!({"left_out": [entry], "more": 3}).to_string();
    let unknown = (0, 1);
    let mut cases = vec![
        (good.clone(), (1, 3)),
        ("damaged".into(), unknown),
        (String::new(), unknown),
        (json!({"left_out": [], "more": 0}).to_string(), unknown),
        (json!({"left_out": [], "more": 7}).to_string(), unknown),
        (with("why", json!("later")), unknown),
        (with("area", json!("card")), unknown),
        (with("area", json!("covers")), unknown),
        (with("file", json!("../x")), unknown),
        (
            json!({"left_out": vec![entry.clone(); 250], "more": 1}).to_string(),
            (200, 51),
        ),
    ];
    good.push_str(&" ".repeat(256 * 1024));
    cases.push((good, unknown));
    for (list, expected) in cases {
        let b = Bed::new();
        b.make();
        let file = File::options().read(true).write(true).open(b.dest());
        let mut zip = zip::ZipWriter::new_append(file.unwrap()).unwrap();
        zip.start_file(MISSING, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(list.as_bytes()).unwrap();
        zip.finish().unwrap();
        let found = b.backup.inspect_backup(&b.dest()).unwrap();
        let what = &list[..list.len().min(120)];
        assert_eq!(
            (found.missing.len(), found.missing_more),
            expected,
            "{what}"
        );
        // a restore does not write it, and is still possible
        b.backup.restore_backup(&b.dest(), Path::new("")).unwrap();
        assert!(!b.data(MISSING).exists());
    }
}

/// S14: more than the list takes, by number and by size.
#[cfg(unix)]
#[test]
fn a_long_list_stays_small_and_counts_the_rest() {
    for deep in [false, true] {
        let b = Bed::new();
        let mut dir = b.data("saves/zz");
        if deep {
            // escaped in the list, so that 200 paths are more than it takes
            dir.push("\u{1}".repeat(250));
        }
        fs::create_dir_all(&dir).unwrap();
        for i in 0..230 {
            let name = format!(
                "{i:03}{}",
                if deep {
                    "\u{1}".repeat(240)
                } else {
                    "x".into()
                }
            );
            std::os::unix::fs::symlink("/", dir.join(name)).unwrap();
        }
        let s = b.make();
        assert_eq!((s.left_out.len(), s.left_out_more), (200, 30));
        let found = b.backup.inspect_backup(&b.dest()).unwrap();
        assert_eq!(found.missing.len() + found.missing_more, 230);
        if deep {
            assert!(
                (50..200).contains(&found.missing.len()),
                "{}",
                found.missing.len()
            );
        } else {
            assert_eq!(found.missing.len(), 200);
        }
        let mut zip = zip::ZipArchive::new(File::open(b.dest()).unwrap()).unwrap();
        assert!(zip.by_name(MISSING).unwrap().size() <= 256 * 1024);
    }
}

/// S12: 09g
#[cfg(unix)]
#[test]
fn a_backup_that_lacks_something_never_takes_the_place_of_a_file() {
    let b = Bed::new();
    b.make();
    let older = fs::read(b.dest()).unwrap();
    if !b.lock("saves/snes") {
        return;
    }
    let names = [
        "b (not complete).zip",
        "b (not complete 2).zip",
        "b (not complete 5).zip",
    ];
    let mut before = Vec::new();
    for (n, name) in names.iter().enumerate() {
        if n == 2 {
            // taken by a folder, and by a link that leads nowhere
            fs::create_dir(b.at("out/b (not complete 3).zip")).unwrap();
            let link = b.at("out/b (not complete 4).zip");
            std::os::unix::fs::symlink("nowhere", link).unwrap();
        }
        let s = b.make();
        assert!(s.older_kept);
        assert_eq!(Path::new(&s.path), b.at("out").join(name));
        assert_eq!(s.left_out.len(), 1);
        holds_all_but(Path::new(&s.path), &["saves/snes"]);
        assert!(list_in(Path::new(&s.path)).is_some());
        assert_eq!(fs::read(b.dest()).unwrap(), older);
        for (path, bytes) in &before {
            assert_eq!(&fs::read(path).unwrap(), bytes);
        }
        before.push((s.path.clone(), fs::read(&s.path).unwrap()));
    }
    assert_eq!(b.out().len(), 6, "{:?}", b.out());

    b.unlock();
    let s = b.make();
    assert!(!s.older_kept);
    assert_eq!(Path::new(&s.path), b.dest());
    holds_all_but(&b.dest(), &[]);
    assert_eq!(b.out().len(), 6);
}

/// S12 and VBK-17b: a name that already says it gets only the next number; a long one is cut.
#[cfg(unix)]
#[test]
fn the_words_not_complete_stand_once_in_a_name() {
    let long = format!("{}é.zip", "n".repeat(249));
    let cut = format!("{} (not complete).zip", "n".repeat(255 - 19));
    for (chosen, used) in [
        ("x (not complete).zip", "x (not complete 2).zip"),
        ("x (not complete 7).zip", "x (not complete 8).zip"),
        ("x (not complete)", "x (not complete 2).zip"),
        ("X.ZIP", "X (not complete).ZIP"),
        ("a v1.2", "a v1.2 (not complete).zip"),
        (
            "x (not complete y).zip",
            "x (not complete y) (not complete).zip",
        ),
        (&long, &cut),
    ] {
        let b = Bed::new();
        if !b.lock("saves/snes") {
            return;
        }
        let dest = b.at("out").join(chosen);
        fs::write(&dest, OLD).unwrap();
        let s = b.make_with(&dest, &|_| Ok(())).unwrap();
        assert_eq!(Path::new(&s.path).file_name().unwrap(), used);
        let mut both = [chosen.to_string(), used.to_string()];
        both.sort();
        assert_eq!(b.out(), both);
        assert_eq!(fs::read(&dest).unwrap(), OLD);
    }
}

/// S12: a file that takes the chosen name meanwhile, a link, and an error at the very end.
#[cfg(unix)]
#[test]
fn whether_the_name_is_taken_is_looked_at_when_the_backup_is_whole() {
    let b = Bed::new();
    if !b.lock("saves/snes") {
        return;
    }
    let comes = |now: Step| match now {
        Step::Written(_) => fs::write(b.dest(), OLD),
        _ => Ok(()),
    };
    let s = b.make_with(&b.dest(), &comes).unwrap();
    assert!(s.older_kept);
    assert_eq!(fs::read(b.dest()).unwrap(), OLD);
    assert_eq!(b.out(), ["b (not complete).zip", "b.zip"]);

    // the unfinished file is taken away: the last step fails
    fs::remove_file(b.at("out/b (not complete).zip")).unwrap();
    let gone = |now: Step| {
        if let Step::Written(_) = now {
            let tmp = b.out().into_iter().find(|n| n.ends_with(".tmp")).unwrap();
            fs::remove_file(b.at("out").join(tmp))?;
        }
        Ok(())
    };
    let e = b.make_with(&b.dest(), &gone).unwrap_err();
    assert!(e.ends_with("\nYour older backup is unchanged."), "{e}");
    assert_eq!(b.out(), ["b.zip"]);
    assert_eq!(fs::read(b.dest()).unwrap(), OLD);

    // of a link, beside is beside the file
    fs::create_dir(b.at("far")).unwrap();
    fs::rename(b.dest(), b.at("far/real.zip")).unwrap();
    std::os::unix::fs::symlink(b.at("far/real.zip"), b.dest()).unwrap();
    let s = b.make();
    let used = fs::canonicalize(&s.path).unwrap();
    let there = fs::canonicalize(b.at("far")).unwrap();
    assert_eq!(used, there.join("real (not complete).zip"));
    assert_eq!(fs::read(b.at("far/real.zip")).unwrap(), OLD);
    assert_eq!(b.out(), ["b.zip"]);
}
