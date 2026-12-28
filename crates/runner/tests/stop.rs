//! Stop (REQ-SAVE-10): the real runner and the made-up core, without a window, in temporary
//! folders. Unix only: the runner's data folder cannot be moved away from the real one on
//! Windows, and a test must never touch that.
#![cfg(unix)]

mod support;

use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use vuretro_core::paths::Paths;
use vuretro_core::ports::{Exit, GameProcess, LaunchSpec, Launcher};
use vuretro_core::protocol::Event;
use vuretro_library::adapters::ProcessLauncher;

const CLOSE: &str = "{\"vuretro\":1,\"command\":\"close\"}\n";

struct Rig {
    dir: tempfile::TempDir,
    core: PathBuf,
    /// Starts the real runner without a window, with a home folder of its own.
    runner: PathBuf,
}

impl Rig {
    fn new(env: &[(&str, &str)]) -> Rig {
        let core = support::test_core();
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        std::fs::create_dir_all(at("saves")).unwrap();
        std::fs::write(at("game.test"), "test").unwrap();
        // inside an ".app", so that the launcher starts it where it is
        let runner = at("Runner.app/run");
        std::fs::create_dir_all(runner.parent().unwrap()).unwrap();
        let home = at("home");
        let mut script = String::from("#!/bin/sh\nunset XDG_DATA_HOME\n");
        script += &format!("export HOME='{}'\n", home.display());
        script += &format!("export VURETRO_TEST_MARK='{}'\n", at("playing").display());
        for (key, value) in env {
            script += &format!("export {key}='{value}'\n");
        }
        script += &format!(
            "exec '{}' --headless-frames 4000000000 --save-dir '{}' \"$@\"\n",
            env!("CARGO_BIN_EXE_vuretro-runner"),
            at("saves").display()
        );
        std::fs::write(&runner, script).unwrap();
        std::fs::set_permissions(&runner, std::fs::Permissions::from_mode(0o755)).unwrap();
        Rig { dir, core, runner }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Start it the way the app does.
    fn launch(&self) -> Box<dyn GameProcess> {
        ProcessLauncher::new(Paths::new(self.at("data")))
            .spawn(&LaunchSpec {
                runner: self.runner.clone(),
                core: self.core.clone(),
                rom: self.at("game.test"),
                system_dir: self.at("system"),
                load_slot: None,
                system: "snes".into(),
            })
            .unwrap()
    }

    /// Start it by hand, to write to its standard input directly.
    fn start(&self) -> Started {
        let child = Command::new(&self.runner)
            .arg("--core")
            .arg(&self.core)
            .arg("--rom")
            .arg(self.at("game.test"))
            .arg("--system-dir")
            .arg(self.at("system"))
            .arg("--events")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        Started(child)
    }

    /// Wait until the game has run some frames.
    fn playing(&self) {
        until("the game runs", || self.at("playing").exists());
    }

    /// The frame at which the core was unloaded, from the file it wrote then.
    fn own_save(&self) -> u64 {
        let text = std::fs::read_to_string(self.at("saves/own.sav"))
            .expect("the core wrote its own save when it was unloaded");
        text.parse().unwrap()
    }
}

/// A runner that is ended with the test, however the test ends.
struct Started(Child);

impl Drop for Started {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(60), "never: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn ended(p: &mut dyn GameProcess) -> Exit {
    let mut exit = None;
    until("the runner ends", || {
        exit = p.poll().unwrap();
        exit.is_some()
    });
    exit.unwrap()
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// A1, A2 (the battery save), A11
#[test]
fn stop_keeps_what_the_core_saves_when_it_is_unloaded_the_battery_save_and_the_play_time() {
    let rig = Rig::new(&[("VURETRO_TEST_UNLOAD_SAVE", "1")]);
    let mut game = rig.launch();
    rig.playing();
    let asked = Instant::now();
    game.stop();
    let exit = ended(&mut *game);
    println!("from Stop to the end: {:?}", asked.elapsed());
    game.wait();

    let frame = rig.own_save();
    let battery = std::fs::read(rig.at("saves/game.srm")).expect("the battery save");
    // the core counts its frames in the first byte of its battery memory
    assert_eq!(battery[0] as u64, frame % 256, "of the moment of Stop");
    assert!(
        matches!(game.events().last(), Some(Event::Exit { .. })),
        "the play time is reported"
    );
    assert!(exit.success, "{}", exit.detail);
}

// A4 with a real core that is slow to unload: longer than the first limit
#[test]
fn a_core_that_needs_four_seconds_to_write_its_save_is_given_them() {
    let rig = Rig::new(&[
        ("VURETRO_TEST_UNLOAD_SAVE", "1"),
        ("VURETRO_TEST_UNLOAD_MS", "4000"),
    ]);
    let mut game = rig.launch();
    rig.playing();
    game.stop();
    assert!(ended(&mut *game).success);
    rig.own_save();
}

// A7
#[test]
fn a_game_stopped_before_its_first_frame_changes_nothing_in_the_saves() {
    let rig = Rig::new(&[("VURETRO_TEST_LOAD_MS", "1000")]);
    std::fs::write(rig.at("saves/game.srm"), [9; 64]).unwrap();
    std::fs::write(rig.at("saves/game.stateauto"), [7; 16]).unwrap();
    let mut game = rig.launch();
    // the 3 s of Stop are not to run out while a busy computer still starts the program: ask
    // when the core is there and the game is being loaded
    let log = Paths::new(rig.at("data")).runner_log();
    until("the core is loaded", || {
        std::fs::read_to_string(&log).is_ok_and(|text| text.contains("core: "))
    });
    game.stop();
    let exit = ended(&mut *game);
    assert!(exit.success, "it closed by itself: {}", exit.detail);
    assert!(!rig.at("playing").exists(), "no frame was run");
    assert_eq!(names(&rig.at("saves")), ["game.srm", "game.stateauto"]);
    assert_eq!(std::fs::read(rig.at("saves/game.srm")).unwrap(), [9; 64]);
    assert_eq!(
        std::fs::read(rig.at("saves/game.stateauto")).unwrap(),
        [7; 16]
    );
}

// A8
#[test]
fn the_end_of_the_input_is_not_a_request_to_close() {
    let rig = Rig::new(&[]);
    let mut game = rig.start();
    drop(game.0.stdin.take()); // vuretro was quit, or crashed
    rig.playing();
    std::thread::sleep(Duration::from_millis(500));
    assert!(game.0.try_wait().unwrap().is_none(), "the game goes on");
}

// A8
#[test]
fn other_lines_are_skipped_and_the_request_after_them_is_followed() {
    let rig = Rig::new(&[]);
    let mut game = rig.start();
    let mut input = game.0.stdin.take().unwrap();
    input
        .write_all(b"hello\n\n\xff\xfe\n{\"vuretro\":1,\"command\":\"dance\"}\n{\"vuretro\":2,\"command\":\"close\"}\n")
        .unwrap();
    rig.playing();
    std::thread::sleep(Duration::from_millis(500));
    assert!(game.0.try_wait().unwrap().is_none(), "the game goes on");
    input.write_all(CLOSE.as_bytes()).unwrap();
    let mut status = None;
    until("the runner ends", || {
        status = game.0.try_wait().unwrap();
        status.is_some()
    });
    assert!(status.unwrap().success());
}
