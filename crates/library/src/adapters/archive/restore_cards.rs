//! The shared memory cards out of a backup (BACKUP-SYSTEM-1; tech design, 3 and 7: C8 to C15, C17).
//! Made-up files only.
use super::cards::{card_of, files, Bed, A1, ALL_16, B2, MCD1, MCD2, PS2, REFUSED, SMALL};
use super::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use vuretro_core::backup::{CardKept, Console, LeftOut, RestoreFailed, Why};

const SETTINGS: &[u8] = b"{\"from\": \"the backup\"}";

/// A backup file with these files of the data folder, and settings and a save.
fn zip_of(b: &Bed, cards: &[(&str, &[u8])]) -> PathBuf {
    let path = b.dest();
    let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
    let opts = zip::write::SimpleFileOptions::default();
    let rest = [
        ("settings.json", SETTINGS),
        ("saves/zelda.srm", b"from the backup"),
    ];
    zip.start_file(MANIFEST, opts).unwrap();
    let manifest = json!({"format": 2, "app_version": "1", "created": 1, "includes": ["saves"]});
    zip.write_all(manifest.to_string().as_bytes()).unwrap();
    // the cards are not the first entries: the order of the work is not that of the file
    for (name, body) in rest.iter().chain(cards) {
        zip.start_file(format!("data/{name}"), opts).unwrap();
        zip.write_all(body).unwrap();
    }
    zip.finish().unwrap();
    path
}

/// Another number in the headers of the file: `old` stands there twice for the entry.
fn forge(zip: &Path, old: u32, new: u32) {
    let mut bytes = fs::read(zip).unwrap();
    let at: Vec<usize> = (0..bytes.len() - 3)
        .filter(|&i| bytes[i..i + 4] == old.to_le_bytes())
        .collect();
    assert_eq!(at.len(), 2, "before the entry and in the list");
    for i in at {
        bytes[i..i + 4].copy_from_slice(&new.to_le_bytes());
    }
    fs::write(zip, bytes).unwrap();
}

/// As the app does it, with the copy at `backups/before-restore-77.zip`.
fn restore_with(
    b: &Bed,
    zip: &Path,
    at: &dyn Fn(Step) -> io::Result<()>,
) -> Result<BackupSummary, RestoreFailed> {
    let copy = b.data("backups/before-restore-77.zip");
    let _ = fs::remove_file(&copy);
    let all = ["settings.json", "library.json", "config", "dats", "saves"];
    b.backup.create_backup(&copy, &all, true, "1", 1).unwrap();
    b.backup.restore(zip, &copy, at)
}

fn restore(b: &Bed, zip: &Path) -> BackupSummary {
    restore_with(b, zip, &|_| Ok(())).unwrap()
}

/// What was put aside, by its name.
fn aside(b: &Bed) -> BTreeMap<String, Vec<u8>> {
    let all = fs::read_dir(b.data("backups")).unwrap().map(|e| {
        let e = e.unwrap();
        let name = e.file_name().into_string().unwrap();
        (name, fs::read(e.path()).unwrap())
    });
    all.filter(|(name, _)| !name.ends_with(".zip")).collect()
}

fn names_in(folder: &Path) -> Vec<String> {
    let all = fs::read_dir(folder).unwrap();
    let mut names: Vec<_> = all
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[track_caller]
fn is(b: &Bed, name: &str, body: &[u8]) {
    assert!(fs::read(b.data(name)).unwrap() == body, "{name}");
}

#[track_caller]
fn the_rest_is_restored(b: &Bed) {
    is(b, "settings.json", SETTINGS);
    is(b, "saves/zelda.srm", b"from the backup");
}

fn told(b: &Bed, name: &str, folder: bool, why: Why) -> LeftOut {
    let mut l = LeftOut::new(name, folder, why).unwrap();
    // nothing on the disk is wrong when the entry is damaged
    l.show = (why != Why::Damaged).then(|| b.data(name).to_string_lossy().into());
    l
}

fn log(b: &Bed) -> Vec<String> {
    let text = fs::read_to_string(b.data("logs/data.log")).unwrap_or_default();
    text.lines().map(String::from).collect()
}

/// C8: 01c
#[test]
fn nothing_else_of_the_system_folder_comes_out_of_a_backup() {
    let odd = ["system/dc/VMU_SAVE_A2.BIN", "system/dc/vmu_save_A1.bin/x"];
    let names: Vec<&str> = REFUSED.into_iter().chain(odd).collect();
    let body = card_of(SMALL, 5);
    let all: Vec<_> = names.iter().map(|n| (*n, &body[..])).collect();
    let b = Bed::new();
    let zip = zip_of(&b, &all);
    let s = restore(&b, &zip);
    assert!(!b.data("system").exists());
    assert_eq!((s.files, &s.left_out[..]), (2, &[][..]));

    for name in REFUSED {
        b.put(name, name.as_bytes());
    }
    let s = restore(&b, &zip);
    assert_eq!((s.files, &s.left_out[..]), (2, &[][..]));
    for name in REFUSED {
        is(&b, name, name.as_bytes());
    }
    the_rest_is_restored(&b);
}

/// C9: 04a, 04b, 04c
#[test]
fn a_card_is_replaced_whole_and_the_safety_copy_brings_the_old_one_back() {
    let b = Bed::new();
    let (old, new) = (card_of(SMALL, 1), card_of(SMALL, 2));
    let (old_ps2, new_ps2) = (card_of(PS2, 3), card_of(SMALL, 4));
    b.put(A1, &old);
    b.put(B2, &old);
    b.put(MCD1, &old_ps2);
    let zip = zip_of(&b, &[(A1, &new), (MCD1, &new_ps2), (MCD2, &new)]);
    let s = restore(&b, &zip);
    assert_eq!((s.files, &s.left_out[..]), (5, &[][..]));
    assert_eq!(s.cards_kept, []);
    is(&b, A1, &new);
    is(&b, B2, &old);
    is(&b, MCD1, &new_ps2);
    is(&b, MCD2, &new);
    the_rest_is_restored(&b);
    assert!(aside(&b).is_empty(), "the safety copy holds them");
    assert_eq!(names_in(&b.data("system/dc")).len(), 2, "nothing is left");

    let copy = b.at("copy.zip");
    fs::rename(b.data("backups/before-restore-77.zip"), &copy).unwrap();
    restore(&b, &copy);
    is(&b, A1, &old);
    is(&b, B2, &old);
    is(&b, MCD1, &old_ps2);
    is(&b, "saves/zelda.srm", b"sram");
}

/// C10: 06a. The file was made by the version of 2026-11-20 (942239f7), from made-up files.
#[test]
fn a_backup_from_before_the_cards_is_restored_as_before() {
    let old = include_bytes!("../../../tests/data/backup-format-1.zip");
    for card in [card_of(SMALL, 1), b"not whole".to_vec()] {
        let b = Bed::new();
        b.put(A1, &card);
        fs::write(b.dest(), old).unwrap();
        let found = b.backup.inspect_backup(&b.dest()).unwrap();
        assert_eq!((found.manifest.format, found.manifest.created), (1, 1));
        assert_eq!((&found.cards[..], found.missing_more), (&[][..], 0));
        assert_eq!(found.missing, []);
        let s = restore(&b, &b.dest());
        assert_eq!((s.files, &s.left_out[..]), (6, &[][..]));
        assert_eq!(s.cards_kept, []);
        for (name, body) in [
            ("settings.json", "{}"),
            ("library.json", "{\"/old\": {}}"),
            ("config/controls.json", "{\"old\": 1}"),
            ("dats/a.dat", "old names"),
            ("saves/zelda.srm", "old save"),
            ("saves/x.A1.bin", "old card of one game"),
        ] {
            is(&b, name, body.as_bytes());
        }
        is(&b, A1, &card);
        assert!(aside(&b).is_empty());
    }
}

/// C11: 03c, 03d
#[test]
fn a_damaged_card_in_the_backup_is_told_and_the_card_on_the_disk_stays() {
    let small = SMALL as u32;
    type Spoil = fn(&Path);
    let cases: [(&str, usize, Option<(u32, u32)>, Option<Spoil>); 5] = [
        ("wrong size", SMALL - 1, None, None),
        ("one byte more", SMALL + 1, Some((small + 1, small)), None),
        ("one byte less", SMALL - 1, Some((small - 1, small)), None),
        ("huge", SMALL, Some((small, u32::MAX - 1)), None),
        (
            "check sum",
            SMALL,
            None,
            Some(|zip| {
                let mut z = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
                let sum = z.by_name(&format!("data/{A1}")).unwrap().crc32();
                forge(zip, sum, sum ^ 1);
            }),
        ),
    ];
    for (what, size, sizes, spoil) in cases {
        // with a good card on the disk, with a bad one, with none
        for there in [Some(card_of(SMALL, 1)), Some(b"half".to_vec()), None] {
            let b = Bed::new();
            if let Some(there) = &there {
                b.put(A1, there);
            }
            let good = card_of(SMALL, 3);
            let zip = zip_of(&b, &[(A1, &card_of(size, 2)), (B2, &good)]);
            if let Some((old, new)) = sizes {
                // the good card has the same size: only the headers of the bad one are changed
                match old == small {
                    true => forge_first(&zip, old, new),
                    false => forge(&zip, old, new),
                }
            }
            if let Some(spoil) = spoil {
                spoil(&zip);
            }
            let s = restore(&b, &zip);
            assert_eq!(s.left_out, [told(&b, A1, false, Why::Damaged)], "{what}");
            assert_eq!((s.files, &s.cards_kept[..]), (3, &[][..]), "{what}");
            match &there {
                Some(there) => is(&b, A1, there),
                None => assert!(!b.data(A1).exists(), "{what}"),
            }
            is(&b, B2, &good);
            the_rest_is_restored(&b);
            assert!(aside(&b).is_empty(), "{what}");
            let lines = log(&b);
            let about = lines
                .iter()
                .filter(|l| l.contains(A1) && l.contains("not restored"));
            assert_eq!(about.count(), 1, "{what}: {lines:?}");
        }
    }
}

/// As [`forge`], for the first of two entries with the same number: the first place of each pair.
fn forge_first(zip: &Path, old: u32, new: u32) {
    let mut bytes = fs::read(zip).unwrap();
    let at: Vec<usize> = (0..bytes.len() - 3)
        .filter(|&i| bytes[i..i + 4] == old.to_le_bytes())
        .collect();
    assert_eq!(at.len(), 4);
    for i in [at[0], at[2]] {
        bytes[i..i + 4].copy_from_slice(&new.to_le_bytes());
    }
    fs::write(zip, bytes).unwrap();
}

fn kept(b: &Bed, console: Console, file: &str, name: &str) -> CardKept {
    CardKept {
        console,
        file: file.into(),
        kept: name.into(),
        show: b.data("backups").join(name).to_string_lossy().into(),
    }
}

/// C12: 04f
#[test]
fn an_old_card_that_the_safety_copy_cannot_hold_is_put_aside_and_told() {
    let b = Bed::new();
    let new = card_of(SMALL, 2);
    b.put(A1, b"half a card");
    b.put(MCD1, &card_of(SMALL + 1, 3));
    b.put(B2, b"not in the backup");
    // these names are taken
    b.put("backups/before-restore-77-vmu_save_A1.bin", b"older");
    fs::create_dir(b.data("backups/before-restore-77-2-vmu_save_A1.bin")).unwrap();
    let zip = zip_of(&b, &[(A1, &new), (MCD1, &new)]);
    let s = restore(&b, &zip);
    fs::remove_dir(b.data("backups/before-restore-77-2-vmu_save_A1.bin")).unwrap();
    assert_eq!((s.files, &s.left_out[..]), (4, &[][..]));
    let (a1, mcd1) = (
        "before-restore-77-3-vmu_save_A1.bin",
        "before-restore-77-Mcd001.ps2",
    );
    let want = [
        kept(&b, Console::Dreamcast, "vmu_save_A1.bin", a1),
        kept(&b, Console::Ps2, "Mcd001.ps2", mcd1),
    ];
    assert_eq!(s.cards_kept, want);
    is(&b, A1, &new);
    is(&b, MCD1, &new);
    is(&b, B2, b"not in the backup");
    the_rest_is_restored(&b);
    let aside = aside(&b);
    assert_eq!(aside.len(), 3);
    assert_eq!(aside[a1], b"half a card");
    assert!(aside[mcd1] == card_of(SMALL + 1, 3));
    assert_eq!(aside["before-restore-77-vmu_save_A1.bin"], b"older");
    let page = serde_json::to_value(&s).unwrap();
    assert_eq!(
        page["cards_kept"][1],
        json!({"console": "ps2", "file": "Mcd001.ps2", "kept": mcd1,
            "show": b.data("backups").join(mcd1).to_string_lossy()})
    );
}

/// C12: 04f; the old card is the only one of its kind, so it stays
#[cfg(unix)]
#[test]
fn an_old_card_that_cannot_be_put_aside_is_not_replaced() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path, mode| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    let b = Bed::new();
    let (old, new) = (card_of(SMALL, 1), card_of(SMALL, 2));
    // a good card, but nobody can read it: not in the safety copy either
    b.put(A1, &old);
    mode(&b.data(A1), 0o000);
    if File::open(b.data(A1)).is_ok() {
        return; // root
    }
    let zip = zip_of(&b, &[(A1, &new), (B2, &new)]);
    let s = restore(&b, &zip);
    mode(&b.data(A1), 0o644);
    assert_eq!(s.left_out, [told(&b, A1, false, Why::NotKept)]);
    assert_eq!((s.files, &s.cards_kept[..]), (3, &[][..]));
    is(&b, A1, &old);
    is(&b, B2, &new);
    the_rest_is_restored(&b);
    assert!(aside(&b).is_empty(), "no half copy");

    // the copy in `backups` fails halfway
    let b = Bed::new();
    b.put(A1, b"half a card");
    let zip = zip_of(&b, &[(A1, &new)]);
    let full = |now: Step| match now {
        Step::Keeping => Err(io::ErrorKind::StorageFull.into()),
        _ => Ok(()),
    };
    let s = restore_with(&b, &zip, &full).unwrap();
    assert_eq!(s.left_out, [told(&b, A1, false, Why::NotKept)]);
    is(&b, A1, b"half a card");
    the_rest_is_restored(&b);
    assert!(aside(&b).is_empty(), "no half copy");
}

/// C12: Q-09
#[test]
fn a_card_whose_name_differs_in_case_is_put_aside_and_the_new_one_has_the_right_name() {
    let b = Bed::new();
    let (old, new) = (card_of(SMALL, 1), card_of(SMALL, 2));
    let odd = "system/dc/VMU_SAVE_A1.BIN";
    b.put(odd, &old);
    let one_file = b.data(A1).exists();
    let zip = zip_of(&b, &[(A1, &new)]);
    let s = restore(&b, &zip);
    assert_eq!(s.left_out, []);
    is(&b, A1, &new);
    if !one_file {
        // a disk with both names: the other one is not in the way
        eprintln!("this disk tells upper and lower case apart: only that part was tried");
        assert_eq!(s.cards_kept, []);
        is(&b, odd, &old);
        return;
    }
    assert_eq!(names_in(&b.data("system/dc")), ["vmu_save_A1.bin"]);
    let name = "before-restore-77-VMU_SAVE_A1.BIN";
    let want = kept(&b, Console::Dreamcast, "vmu_save_A1.bin", name);
    assert_eq!(s.cards_kept, [want]);
    assert!(aside(&b)[name] == old);
    // a new backup holds the card now
    b.make();
    let found = files(&b.dest());
    assert!(found.contains(&(format!("data/{A1}"), new)));
}

/// C13: 04g
#[cfg(unix)]
#[test]
fn a_link_or_a_folder_in_the_place_of_a_card_is_left_as_it_is() {
    use std::os::unix::fs::symlink;
    let new = card_of(SMALL, 2);
    let links = [A1, "system/dc", "system"];
    for there in [true, false] {
        for linked in links {
            let b = Bed::new();
            b.put(A1, &card_of(SMALL, 1));
            b.put(MCD1, &card_of(SMALL, 1));
            fs::rename(b.data(linked), b.at("outside")).unwrap();
            if !there {
                fs::rename(b.at("outside"), b.at("away")).unwrap();
            }
            symlink(b.at("outside"), b.data(linked)).unwrap();
            let zip = zip_of(&b, &[(A1, &new)]);
            let s = restore(&b, &zip);
            assert_eq!(s.left_out.len(), 1, "{linked}");
            let l = &s.left_out[0];
            assert_eq!((l.path.as_str(), l.folder, l.why), (A1, false, Why::Link));
            assert_eq!((s.files, &s.cards_kept[..]), (2, &[][..]));
            assert!(b.data(linked).is_symlink());
            assert_eq!(b.at("outside").exists(), there, "nothing is made there");
            if there {
                is(&b, A1, &card_of(SMALL, 1));
            }
            the_rest_is_restored(&b);
        }
    }
    // a folder in the place of the card, a file in the place of its folder
    let b = Bed::new();
    b.put(&format!("{A1}/mine"), b"mine");
    b.put("system/pcsx2", b"mine");
    let zip = zip_of(&b, &[(A1, &new), (MCD1, &new)]);
    let s = restore(&b, &zip);
    let whys: Vec<_> = s
        .left_out
        .iter()
        .map(|l| (l.path.as_str(), l.folder, l.why))
        .collect();
    assert_eq!(
        whys,
        [(A1, true, Why::NotFile), (MCD1, false, Why::NotFile)]
    );
    is(&b, &format!("{A1}/mine"), b"mine");
    is(&b, "system/pcsx2", b"mine");
    the_rest_is_restored(&b);
}

/// Everything but the cards is as it was before the restore.
#[track_caller]
fn the_rest_is_unchanged(b: &Bed) {
    is(b, "settings.json", b"{}");
    is(b, "saves/zelda.srm", b"sram");
}

/// C14: 04e
#[cfg(unix)]
#[test]
fn a_card_that_cannot_be_written_stops_the_restore_before_anything_else() {
    let b = Bed::new();
    let old = card_of(SMALL, 1);
    b.put(A1, &old);
    let mut only_read = fs::metadata(b.data(A1)).unwrap().permissions();
    only_read.set_readonly(true);
    fs::set_permissions(b.data(A1), only_read).unwrap();
    let zip = zip_of(&b, &[(A1, &card_of(SMALL, 2))]);
    let e = restore_with(&b, &zip, &|_| Ok(())).unwrap_err();
    assert!(e.text.starts_with("cannot write "), "{}", e.text);
    assert!(e.text.contains("vmu_save_A1.bin"), "{}", e.text);
    assert_eq!(e.cards_kept, []);
    is(&b, A1, &old);
    the_rest_is_unchanged(&b);
    assert!(b.data("backups/before-restore-77.zip").exists());
}

/// C15: 04e
#[test]
fn a_card_that_is_written_halfway_is_the_whole_old_one() {
    for there in [true, false] {
        let b = Bed::new();
        let old = card_of(SMALL, 1);
        if there {
            b.put(A1, &old);
        }
        let zip = zip_of(&b, &[(A1, &card_of(SMALL, 2))]);
        let stops = |now: Step| match now {
            Step::Writing(n) if n > 0 => Err(io::ErrorKind::StorageFull.into()),
            _ => Ok(()),
        };
        let e = restore_with(&b, &zip, &stops).unwrap_err();
        assert_eq!(e.cards_kept, []);
        let names = names_in(&b.data("system/dc"));
        match there {
            true => {
                is(&b, A1, &old);
                assert_eq!(names, ["vmu_save_A1.bin"]);
            }
            false => assert!(names.is_empty(), "{names:?}"),
        }
        the_rest_is_unchanged(&b);
    }
}

/// C17: 04f, D-1. Whatever stops the restore later, the person is told where the old card is.
#[test]
fn a_restore_that_stops_says_which_cards_it_put_aside() {
    let new = card_of(SMALL, 2);
    let name = "before-restore-77-vmu_save_A1.bin";
    let check = |b: &Bed, e: RestoreFailed| {
        let want = kept(b, Console::Dreamcast, "vmu_save_A1.bin", name);
        assert_eq!(e.cards_kept, [want]);
        assert!(!e.text.is_empty());
        assert_eq!(aside(b)[name], b"half a card");
        assert!(log(b).iter().any(|l| l.contains(name)));
    };
    // the next card
    let b = Bed::new();
    b.put(A1, b"half a card");
    let zip = zip_of(&b, &[(A1, &new), (ALL_16[2], &new)]);
    let cards = Cell::new(0);
    let stops = |now: Step| match now {
        Step::Writing(0) => {
            cards.set(cards.get() + 1);
            match cards.get() {
                2 => Err(io::Error::other("no write")),
                _ => Ok(()),
            }
        }
        _ => Ok(()),
    };
    check(&b, restore_with(&b, &zip, &stops).unwrap_err());
    is(&b, A1, &new);
    the_rest_is_unchanged(&b);

    // the same card, after its old file was put aside
    let b = Bed::new();
    b.put(A1, b"half a card");
    let zip = zip_of(&b, &[(A1, &new)]);
    let stops = |now: Step| match now {
        Step::Writing(_) => Err(io::Error::other("no write")),
        _ => Ok(()),
    };
    check(&b, restore_with(&b, &zip, &stops).unwrap_err());
    is(&b, A1, b"half a card");

    // another file, later
    let b = Bed::new();
    b.put(A1, b"half a card");
    let zip = zip_of(&b, &[(A1, &new), ("config/a/b.json", b"x")]);
    b.put("config/a", b"a file in the place of the folder");
    check(&b, restore_with(&b, &zip, &|_| Ok(())).unwrap_err());
    is(&b, "settings.json", b"{}");
}
