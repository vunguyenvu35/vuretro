//! The battery save (REQ-SAVE-01 to 05): the real runner and the made-up core, without a window,
//! in temporary folders. Unix only, for the reason given in `stop.rs`.
#![cfg(unix)]

mod support;

use std::path::PathBuf;
use std::process::{Command, Output};

struct Rig {
    dir: tempfile::TempDir,
    core: PathBuf,
}

impl Rig {
    fn new(files: &[(&str, &[u8])]) -> Rig {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("saves")).unwrap();
        std::fs::write(dir.path().join("game.test"), "test").unwrap();
        for (name, bytes) in files {
            std::fs::write(dir.path().join("saves").join(name), bytes).unwrap();
        }
        let core = support::test_core();
        Rig { dir, core }
    }

    /// Play so many frames, then close the game.
    fn play(&self, frames: u32, env: &[(&str, &str)]) -> Output {
        let at = |name: &str| self.dir.path().join(name);
        Command::new(env!("CARGO_BIN_EXE_vuretro-runner"))
            .env_remove("XDG_DATA_HOME")
            .env("HOME", at("home"))
            .envs(env.iter().copied())
            .args(["--headless-frames", &frames.to_string(), "--events"])
            .arg("--core")
            .arg(&self.core)
            .arg("--rom")
            .arg(at("game.test"))
            .arg("--system-dir")
            .arg(at("system"))
            .arg("--save-dir")
            .arg(at("saves"))
            .output()
            .unwrap()
    }

    fn read(&self, name: &str) -> Vec<u8> {
        std::fs::read(self.dir.path().join("saves").join(name)).unwrap_or_else(|e| {
            panic!("{name}: {e}");
        })
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(self.dir.path().join("saves"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

fn ok(out: Output) {
    let log = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{log}");
}

// B5, B22 with a real core, which counts its frames in its save memory
#[test]
fn the_saves_of_the_last_two_starts_are_kept() {
    let rig = Rig::new(&[]);
    for _ in 0..4 {
        ok(rig.play(10, &[]));
    }
    assert_eq!(rig.names(), ["game.srm", "game.srm.bak", "game.srm.bak2"]);
    assert_eq!(rig.read("game.srm")[0], 40);
    assert_eq!(rig.read("game.srm.bak")[0], 30);
    assert_eq!(rig.read("game.srm.bak2")[0], 20);
}

// B8
#[test]
fn a_save_longer_than_the_memory_of_the_core_is_kept_whole() {
    let long = vec![5; 1000];
    let rig = Rig::new(&[("game.srm", &long)]);
    ok(rig.play(10, &[]));
    assert_eq!(rig.read("game.srm").len(), 64);
    assert_eq!(rig.read("game.srm.bak"), long);
}

// B7
#[test]
fn a_save_that_cannot_be_read_stops_the_start() {
    let rig = Rig::new(&[("game.stateauto", b"state")]);
    std::fs::create_dir(rig.dir.path().join("saves/game.srm")).unwrap();
    let out = rig.play(10, &[]);
    assert!(!out.status.success());
    let events = String::from_utf8_lossy(&out.stdout);
    assert!(
        events.contains("vuretro cannot open the saved game of game"),
        "{events}"
    );
    assert_eq!(rig.names(), ["game.srm", "game.stateauto"]);
}

// B10
#[test]
fn an_empty_save_starts_from_the_copy() {
    let rig = Rig::new(&[("game.srm", b""), ("game.srm.bak", &[50; 64])]);
    ok(rig.play(10, &[]));
    assert_eq!(rig.read("game.srm")[0], 60);
    assert_eq!(rig.read("game.srm.bak"), [50; 64]);
}

// B26, D6: a core like `genesis_plus_gx`
#[test]
fn a_core_that_reports_less_memory_after_the_first_frame_writes_only_a_real_change() {
    let trimmed = ("VURETRO_TEST_TRIMMED_SAVE", "1");
    let new = Rig::new(&[]);
    ok(new.play(10, &[trimmed]));
    assert!(new.names().is_empty(), "{:?}", new.names());

    let mut save = vec![7; 20];
    save.extend([0xFF; 44]);
    let rig = Rig::new(&[("game.srm", &save)]);
    ok(rig.play(10, &[trimmed]));
    assert_eq!(rig.names(), ["game.srm"]);
    assert_eq!(rig.read("game.srm"), save);

    ok(rig.play(10, &[trimmed, ("VURETRO_TEST_SAVE_AT", "5")]));
    let mut played = vec![1, 2, 3, 4];
    played.extend([7; 16]);
    assert_eq!(rig.read("game.srm"), played);
    assert_eq!(rig.read("game.srm.bak"), save);
}

// B29: 0 bytes with a pointer is an erased save, 0 bytes without one says nothing
#[test]
fn an_erased_save_is_written_and_memory_that_goes_away_is_not() {
    let trimmed = ("VURETRO_TEST_TRIMMED_SAVE", "1");
    let rig = Rig::new(&[("game.srm", &[7; 20])]);
    ok(rig.play(10, &[trimmed, ("VURETRO_TEST_SAVE_RAM_UNTIL", "5")]));
    assert_eq!(rig.names(), ["game.srm"]);
    assert_eq!(rig.read("game.srm"), [7; 20]);

    ok(rig.play(10, &[trimmed, ("VURETRO_TEST_ERASE_AT", "5")]));
    assert_eq!(rig.read("game.srm"), [0xFF; 64]);
    assert_eq!(rig.read("game.srm.bak"), [7; 20]);
    // the next start gets the erased save: nothing changes, and the copy does not come back
    ok(rig.play(10, &[trimmed]));
    assert_eq!(rig.read("game.srm"), [0xFF; 64]);
}

// B31
#[test]
fn memory_that_the_core_offers_late_is_written_after_the_old_save_is_copied() {
    let rig = Rig::new(&[("game.srm", &[7; 64])]);
    ok(rig.play(4, &[("VURETRO_TEST_SAVE_RAM_FROM", "5")]));
    // it never came: the save stays, with a copy in case the core writes the file itself (B28)
    assert_eq!(rig.names(), ["game.srm", "game.srm.bak"]);
    assert_eq!(rig.read("game.srm"), [7; 64]);
    ok(rig.play(10, &[("VURETRO_TEST_SAVE_RAM_FROM", "5")]));
    assert_eq!(rig.read("game.srm")[0], 10, "the game did not get the save");
    assert_eq!(rig.read("game.srm.bak"), [7; 64]);
}

// B28: a core like the one for Saturn
#[test]
fn a_save_that_the_core_writes_itself_is_copied_first() {
    let rig = Rig::new(&[("game.srm", b"from the start")]);
    let saturn = [
        ("VURETRO_TEST_SAVE_RAM_FROM", "1000000"),
        ("VURETRO_TEST_UNLOAD_SAVE", "1"),
        ("VURETRO_TEST_UNLOAD_NAME", "game.srm"),
    ];
    ok(rig.play(10, &saturn));
    assert_eq!(rig.read("game.srm"), b"10");
    assert_eq!(rig.read("game.srm.bak"), b"from the start");
    ok(rig.play(12, &saturn));
    assert_eq!(rig.read("game.srm"), b"12");
    assert_eq!(rig.read("game.srm.bak"), b"10");
    assert_eq!(rig.read("game.srm.bak2"), b"from the start");
}
