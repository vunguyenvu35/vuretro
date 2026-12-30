//! The shared memory cards of Dreamcast and PS2 in a backup (BACKUP-SYSTEM-1; tech design, 3 and 7:
//! C3 to C7, C16). Made-up files only.
use super::*;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use vuretro_core::backup::{Area, BackupOptions, Console, LeftOut, Why, CARD_FOLDERS, MISSING};

/// The size of a Dreamcast card, and of a PS1 card.
pub(super) const SMALL: usize = 131_072;
pub(super) const PS2: usize = 8_650_752;
pub(super) const A1: &str = "system/dc/vmu_save_A1.bin";
pub(super) const B2: &str = "system/dc/vmu_save_B2.bin";
pub(super) const MCD1: &str = "system/pcsx2/memcards/Mcd001.ps2";
pub(super) const MCD2: &str = "system/pcsx2/memcards/Mcd002.ps2";

pub(super) const ALL_16: [&str; 16] = [
    A1,
    "system/dc/vmu_save_A2.bin",
    "system/dc/vmu_save_B1.bin",
    B2,
    "system/dc/vmu_save_C1.bin",
    "system/dc/vmu_save_C2.bin",
    "system/dc/vmu_save_D1.bin",
    "system/dc/vmu_save_D2.bin",
    MCD1,
    MCD2,
    "system/pcsx2/memcards/Mcd-Multitap1-Slot02.ps2",
    "system/pcsx2/memcards/Mcd-Multitap1-Slot03.ps2",
    "system/pcsx2/memcards/Mcd-Multitap1-Slot04.ps2",
    "system/pcsx2/memcards/Mcd-Multitap2-Slot02.ps2",
    "system/pcsx2/memcards/Mcd-Multitap2-Slot03.ps2",
    "system/pcsx2/memcards/Mcd-Multitap2-Slot04.ps2",
];

/// The refused list of the spec, but for the name that differs from a card only in case.
pub(super) const REFUSED: [&str; 17] = [
    "system/dc/dc_boot.bin",
    "system/dc/dc_flash.bin",
    "system/dc/dc_bios.bin",
    "system/dc/dc_nvmem.bin",
    "system/vmu_save_A1.bin",
    "system/dc/vmu_save_E1.bin",
    "system/dc/vmu_save_A3.bin",
    "system/dc/vmu_save_A1.bin.bak",
    "system/dc/data/x.bin",
    "system/pcsx2/bios/x.bin",
    "system/pcsx2/bios/x.nvm",
    "system/pcsx2/memcards/bios.bin",
    "system/pcsx2/memcards/Mcd001.id",
    "system/pcsx2/memcards/Mcd003.ps2",
    "system/pcsx2/memcards/x/Mcd001.ps2",
    "system/pcsx2/cheats/x.pnach",
    "system/neogeo.zip",
];

/// Content that no other card has.
pub(super) fn card_of(size: usize, seed: usize) -> Vec<u8> {
    (0..size).map(|i| ((i >> 3) ^ (seed * 37)) as u8).collect()
}

pub(super) struct Bed {
    pub(super) dir: tempfile::TempDir,
    pub(super) backup: ZipBackup,
}

impl Bed {
    /// With settings and one save, and no `system` folder.
    pub(super) fn new() -> Bed {
        let dir = tempfile::tempdir().unwrap();
        let backup = ZipBackup::new(Paths::new(dir.path().join("data")));
        let b = Bed { dir, backup };
        b.put("settings.json", b"{}");
        b.put("saves/zelda.srm", b"sram");
        fs::create_dir(b.at("out")).unwrap();
        b
    }
    pub(super) fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }
    pub(super) fn data(&self, name: &str) -> PathBuf {
        self.at("data").join(name)
    }
    pub(super) fn put(&self, name: &str, body: &[u8]) {
        let file = self.data(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, body).unwrap();
    }
    pub(super) fn dest(&self) -> PathBuf {
        self.at("out/b.zip")
    }
    fn make_with(
        &self,
        cards: bool,
        at: &dyn Fn(Step) -> io::Result<()>,
    ) -> Result<BackupSummary, String> {
        let options = BackupOptions {
            saves: cards,
            covers: false,
        };
        let _ = fs::remove_file(self.dest());
        self.backup
            .create(&self.dest(), &options.includes(), cards, "1", 1, at)
    }
    pub(super) fn make(&self) -> BackupSummary {
        self.make_with(true, &|_| Ok(())).unwrap()
    }
    fn told(&self, path: &str, folder: bool, why: Why) -> LeftOut {
        let mut l = LeftOut::new(path, folder, why).expect(path);
        l.show = Some(self.data(path).to_string_lossy().into());
        l
    }
    /// The backup holds these files of `system`, as they are on the disk, and the save.
    #[track_caller]
    fn holds(&self, cards: &[&str]) {
        let mut found = files(&self.dest());
        found.retain(|(name, _)| name.starts_with("data/system/"));
        found.sort();
        let mut want: Vec<_> = cards
            .iter()
            .map(|c| (format!("data/{c}"), fs::read(self.data(c)).unwrap()))
            .collect();
        want.sort();
        let names = |all: &[(String, Vec<u8>)]| all.iter().map(|f| f.0.clone()).collect::<Vec<_>>();
        assert_eq!(names(&found), names(&want));
        assert!(found == want, "other bytes");
    }
    #[track_caller]
    fn has_the_rest(&self) {
        let found = files(&self.dest());
        for name in ["settings.json", "saves/zelda.srm"] {
            let body = fs::read(self.data(name)).unwrap();
            assert!(found.contains(&(format!("data/{name}"), body)), "{name}");
        }
    }
    fn format(&self) -> u32 {
        self.backup
            .inspect_backup(&self.dest())
            .unwrap()
            .manifest
            .format
    }
}

pub(super) fn files(zip: &Path) -> Vec<(String, Vec<u8>)> {
    let mut zip = zip::ZipArchive::new(File::open(zip).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            let mut body = Vec::new();
            entry.read_to_end(&mut body).unwrap();
            (entry.name().unwrap().into_owned(), body)
        })
        .collect()
}

fn missing_list_in(zip: &Path) -> Option<Value> {
    let found = files(zip).into_iter().find(|(name, _)| name == MISSING)?;
    Some(serde_json::from_slice(&found.1).unwrap())
}

/// C3: 01a, 01b
#[test]
fn a_backup_holds_the_sixteen_cards_and_nothing_else_of_the_system_folder() {
    let b = Bed::new();
    for (i, name) in ALL_16.iter().enumerate() {
        // one of the real PS2 size; the others are small, which is also a good size
        b.put(
            name,
            &card_of(if *name == MCD1 { PS2 } else { SMALL }, i + 1),
        );
    }
    for name in REFUSED {
        b.put(name, &card_of(SMALL, 99));
    }
    let s = b.make();
    assert_eq!(s.left_out, []);
    b.holds(&ALL_16);
    b.has_the_rest();
    assert_eq!(s.files, 18);
    assert_eq!(missing_list_in(&b.dest()), None);
}

/// C3: a name in other case is not a card, also where the disk finds it under the card's name
#[test]
fn a_card_name_in_other_case_is_not_taken() {
    let b = Bed::new();
    b.put("system/dc/VMU_SAVE_A1.BIN", &card_of(SMALL, 1));
    b.put("system/pcsx2/memcards/mcd001.PS2", &card_of(SMALL, 2));
    b.put(B2, &card_of(SMALL, 3));
    let s = b.make();
    assert_eq!(s.left_out, []);
    b.holds(&[B2]);
}

/// C4: 02a, 02c, 02d
#[test]
fn the_tick_decides_and_not_the_option_of_the_core() {
    let b = Bed::new();
    b.put(A1, &card_of(SMALL, 1));
    b.put(MCD1, &card_of(SMALL, 2));
    let options = [
        (
            "flycast_libretro",
            "flycast_per_content_vmus",
            ["disabled", "VMU A1", "All VMUs"],
        ),
        (
            "pcsx2_libretro",
            "pcsx2_shared_memory_cards",
            ["enabled", "disabled", ""],
        ),
    ];
    b.make();
    b.holds(&[A1, MCD1]);
    for (core, key, values) in options {
        for value in values {
            let file = Paths::new(b.at("data")).core_options_file(core);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, json!({ key: value }).to_string()).unwrap();
            b.make();
            b.holds(&[A1, MCD1]);
        }
    }
    // also a bad one is not looked at without the tick
    b.put(B2, b"short");
    let s = b.make_with(false, &|_| Ok(())).unwrap();
    assert_eq!((&s.left_out[..], b.format()), (&[][..], 1));
    b.holds(&[]);
}

/// C4: 02d
#[test]
fn without_a_card_a_backup_is_as_before() {
    let b = Bed::new();
    let s = b.make();
    assert_eq!((s.files, &s.left_out[..]), (2, &[][..]));
    assert!(!b.data("system").exists(), "no folder is made");
    b.put("system/neogeo.zip", b"bios");
    b.put("system/dc/dc_boot.bin", b"bios");
    let s = b.make();
    assert_eq!((s.files, &s.left_out[..]), (2, &[][..]));
    assert!(!b.data("system/pcsx2").exists());
    assert_eq!(b.format(), 1);
}

/// C5: 03a, 03b
#[test]
fn a_card_that_is_not_whole_or_a_folder_is_left_out_and_told() {
    let b = Bed::new();
    b.put(A1, &card_of(SMALL - 1, 1));
    b.put(MCD1, &card_of(1_081_344, 2));
    fs::create_dir_all(b.data(MCD2)).unwrap();
    b.put(B2, &card_of(SMALL, 3));
    let s = b.make();
    let told = [
        b.told(A1, false, Why::Size),
        b.told(MCD1, false, Why::Size),
        b.told(MCD2, true, Why::NotFile),
    ];
    assert_eq!(s.left_out, told);
    b.holds(&[B2]);
    b.has_the_rest();
    // as the page gets it
    let page = serde_json::to_value(&s.left_out[0]).unwrap();
    let want = json!({"area": "card", "console": "dreamcast", "file": "vmu_save_A1.bin", "folder": false,
        "show": b.data(A1).to_string_lossy(), "place": "Dreamcast memory card (vmu_save_A1.bin)", "why": "size"});
    assert_eq!(page, want);
    assert_eq!(s.left_out[1].console, Some(Console::Ps2));
    // the backup says so itself, with the paths in the data folder
    let list = missing_list_in(&b.dest()).unwrap();
    assert_eq!(
        list["left_out"][0],
        json!({"area": "card", "file": A1, "folder": false, "why": "size"})
    );
    let mut told = told;
    told.iter_mut().for_each(|l| l.show = None);
    assert_eq!(
        b.backup.inspect_backup(&b.dest()).unwrap().missing,
        told,
        "read back"
    );
}

/// C5: 03b
#[cfg(unix)]
#[test]
fn a_linked_card_and_every_card_behind_a_linked_folder_is_told() {
    use std::os::unix::fs::symlink;
    // the card itself, also one that leads nowhere
    let b = Bed::new();
    b.put("system/dc/dc_boot.bin", b"bios");
    fs::write(b.at("mine"), card_of(SMALL, 1)).unwrap();
    symlink(b.at("mine"), b.data(A1)).unwrap();
    symlink(b.at("nowhere"), b.data(B2)).unwrap();
    let s = b.make();
    let link = |b: &Bed, name| b.told(name, false, Why::Link);
    assert_eq!(s.left_out, [link(&b, A1), link(&b, B2)]);
    b.holds(&[]);
    assert_eq!(b.format(), 1);

    // each folder on the way
    let all = [
        ("system", &[A1, MCD1][..]),
        ("system/dc", &[A1]),
        ("system/pcsx2", &[MCD1]),
        ("system/pcsx2/memcards", &[MCD1]),
    ];
    for (linked, behind) in all {
        let b = Bed::new();
        for name in [A1, "system/dc/dc_boot.bin", MCD1] {
            b.put(name, &card_of(SMALL, 1));
        }
        fs::rename(b.data(linked), b.at("moved")).unwrap();
        symlink(b.at("moved"), b.data(linked)).unwrap();
        let s = b.make();
        let told: Vec<_> = behind.iter().map(|name| link(&b, name)).collect();
        assert_eq!(s.left_out, told, "{linked}");
        let others = [A1, MCD1].into_iter().filter(|c| !behind.contains(c));
        b.holds(&others.collect::<Vec<_>>());
        b.has_the_rest();
    }

    // the drive with the cards is away: to connect it would not help, a link is not followed
    let b = Bed::new();
    fs::create_dir(b.data("system")).unwrap();
    symlink(b.at("drive/dc"), b.data("system/dc")).unwrap();
    let s = b.make();
    assert_eq!(s.left_out, [b.told("system/dc", true, Why::Link)]);
    assert_eq!((s.left_out[0].file.as_deref(), b.format()), (None, 1));

    // behind a link that works there are no cards of the other console: nothing is missing
    let b = Bed::new();
    fs::create_dir_all(b.at("moved/dc")).unwrap();
    symlink(b.at("moved"), b.data("system")).unwrap();
    assert_eq!(b.make().left_out, []);
}

/// C5: 03b, 03f
#[cfg(unix)]
#[test]
fn a_folder_or_a_card_that_cannot_be_opened_is_told_and_the_rest_is_saved() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path, mode| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    let all = [
        ("system/dc", "system/dc", true, &[MCD1][..]),
        (
            "system/pcsx2/memcards",
            "system/pcsx2/memcards",
            true,
            &[A1],
        ),
        ("system/pcsx2", "system/pcsx2/memcards", true, &[A1]),
        (A1, A1, false, &[MCD1]),
        (MCD1, MCD1, false, &[A1]),
    ];
    for (locked, path, folder, kept) in all {
        let b = Bed::new();
        b.put(A1, &card_of(SMALL, 1));
        b.put(MCD1, &card_of(SMALL, 2));
        mode(&b.data(locked), 0o000);
        let reads_all = match folder {
            true => fs::read_dir(b.data(locked)).is_ok(),
            false => File::open(b.data(locked)).is_ok(),
        };
        let s = b.make();
        mode(&b.data(locked), 0o755);
        if reads_all {
            return; // this account (root) can open everything
        }
        let told = &s.left_out[..];
        assert_eq!(told.len(), 1, "{locked}: {told:?}");
        assert_eq!(
            (told[0].path.as_str(), told[0].folder, told[0].why),
            (path, folder, Why::Unreadable)
        );
        assert_eq!(told[0].area, Area::Card);
        assert_eq!(told[0].file.is_none(), folder);
        assert!(CARD_FOLDERS
            .iter()
            .any(|(c, f)| path.starts_with(f) && told[0].console == Some(*c)));
        b.holds(kept);
        b.has_the_rest();
        let found = b.backup.inspect_backup(&b.dest()).unwrap();
        assert_eq!((found.missing.len(), found.missing_more), (1, 0));
    }
}

/// C5, C6: 03f; the format follows what is really in the file
#[test]
fn a_card_that_fails_while_it_is_read_is_left_out_whole() {
    let b = Bed::new();
    b.put(A1, &card_of(SMALL, 1));
    b.put(MCD1, &card_of(PS2, 2));
    for (bad, kept, format) in [
        (&[A1][..], &[MCD1][..], 2),
        (&[MCD1], &[A1], 2),
        (&[A1, MCD1], &[], 1),
    ] {
        let now_bad = Cell::new(false);
        let fails = |now: Step| match now {
            Step::Opening(path) => {
                now_bad.set(bad.iter().any(|bad| path.ends_with(bad)));
                Ok(())
            }
            Step::Reading(_) if now_bad.get() => Err(io::Error::other("no read")),
            _ => Ok(()),
        };
        let s = b.make_with(true, &fails).unwrap();
        let told: Vec<_> = bad
            .iter()
            .map(|c| b.told(c, false, Why::Unreadable))
            .collect();
        assert_eq!(s.left_out, told);
        b.holds(kept);
        b.has_the_rest();
        assert_eq!(b.format(), format, "{bad:?}");
    }
    // the folder of a card goes between the listing and the opening
    let b = Bed::new();
    b.put(A1, &card_of(SMALL, 1));
    let goes = |now: Step| match now {
        Step::Opening(path) if path.ends_with(A1) => fs::rename(b.data("system"), b.at("gone")),
        _ => Ok(()),
    };
    let s = b.make_with(true, &goes).unwrap();
    let told = (s.left_out[0].path.as_str(), s.left_out[0].why);
    assert_eq!((s.left_out.len(), told), (1, (A1, Why::Unreadable)));
    b.has_the_rest();

    // an error of the new file still ends the backup
    let full = |now: Step| match now {
        Step::Writing(_) => Err(io::Error::other("no write")),
        _ => Ok(()),
    };
    assert_eq!(b.make_with(true, &full).unwrap_err(), "no write");
    assert!(!b.dest().exists());
}

/// C5: between the look at a card and its reading
#[test]
fn a_card_that_changes_meanwhile_is_judged_by_what_was_read() {
    let b = Bed::new();
    b.put(A1, &card_of(SMALL, 1));
    b.put(B2, &card_of(SMALL, 2));
    let shrinks = |now: Step| match now {
        Step::Opening(path) if path.ends_with(A1) => fs::write(path, b"half"),
        Step::Opening(path) if path.ends_with(B2) => fs::remove_file(path),
        _ => Ok(()),
    };
    let s = b.make_with(true, &shrinks).unwrap();
    // the other one was removed by somebody: nobody misses it
    assert_eq!(s.left_out, [b.told(A1, false, Why::Size)]);
    b.holds(&[]);
    assert_eq!(b.format(), 1);
}

/// C6: 06b, 06c, ADR-018
#[test]
fn only_a_backup_with_a_card_has_the_format_that_an_older_app_refuses() {
    // the rule of every app from before the cards, which looks at it before it touches anything
    let older_app_refuses = |b: &Bed| b.format() > 1;
    let b = Bed::new();
    b.make();
    assert_eq!((b.format(), older_app_refuses(&b)), (1, false));
    b.put(A1, b"not whole");
    b.make();
    assert_eq!((b.format(), older_app_refuses(&b)), (1, false));
    b.put(MCD1, &card_of(SMALL, 1));
    b.make();
    assert_eq!((b.format(), older_app_refuses(&b)), (2, true));
    let (first, _) = &files(&b.dest())[0];
    assert_eq!(first, MANIFEST);
}

/// C7: 05a, 05b
#[test]
fn the_consoles_come_from_the_good_cards_in_the_file_and_not_from_the_manifest() {
    let b = Bed::new();
    let consoles = |entries: &[(&str, usize)]| {
        let mut zip = zip::ZipWriter::new(File::create(b.dest()).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file(MANIFEST, opts).unwrap();
        // it claims both
        let manifest = json!({"format": 2, "app_version": "1", "created": 1,
            "includes": ["saves", "system", "dreamcast", "ps2"], "cards": ["dreamcast", "ps2"]});
        zip.write_all(manifest.to_string().as_bytes()).unwrap();
        for (name, size) in entries {
            zip.start_file(*name, opts).unwrap();
            zip.write_all(&vec![0; *size]).unwrap();
        }
        zip.finish().unwrap();
        let found = b.backup.inspect_backup(&b.dest()).unwrap();
        serde_json::to_value(found).unwrap()["cards"].clone()
    };
    let data = |name: &str| format!("data/{name}");
    let (a1, a2, m1, m2) = (data(A1), data(ALL_16[1]), data(MCD1), data(MCD2));
    assert_eq!(consoles(&[]), json!([]));
    assert_eq!(
        consoles(&[(&a1, SMALL), (&a2, SMALL)]),
        json!(["dreamcast"])
    );
    assert_eq!(consoles(&[(&m2, PS2)]), json!(["ps2"]));
    assert_eq!(
        consoles(&[(&m1, SMALL), (&a1, SMALL)]),
        json!(["dreamcast", "ps2"])
    );
    // no whole card, no card name, not in the data folder
    let refused: Vec<String> = REFUSED.iter().map(|name| data(name)).collect();
    let mut bad: Vec<(&str, usize)> = refused.iter().map(|name| (name.as_str(), SMALL)).collect();
    bad.extend([
        (a1.as_str(), SMALL + 1),
        (m1.as_str(), 1_081_344),
        ("data/system/dc/VMU_SAVE_A2.BIN", SMALL),
        (A1, SMALL),
    ]);
    assert_eq!(consoles(&bad), json!([]));
}

/// C16: 02b, 02c
#[test]
fn cards_of_single_games_go_with_the_saves_beside_the_shared_ones() {
    let b = Bed::new();
    for name in ["saves/x.A1.bin", "saves/x.ps2", A1, MCD1] {
        b.put(name, &card_of(SMALL, name.len()));
    }
    let own = |b: &Bed| {
        let mut found = files(&b.dest());
        found.retain(|(name, _)| name.starts_with("data/saves/x."));
        found.into_iter().map(|f| f.0).collect::<Vec<_>>()
    };
    b.make();
    assert_eq!(own(&b), ["data/saves/x.A1.bin", "data/saves/x.ps2"]);
    b.holds(&[A1, MCD1]);
    b.make_with(false, &|_| Ok(())).unwrap();
    assert!(own(&b).is_empty());
    b.holds(&[]);
}
