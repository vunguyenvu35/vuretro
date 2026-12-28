//! Being asked to close by the app (Stop), with a line on the standard input
//! (see `vuretro_core::protocol::Request`).

use std::io::{BufRead, ErrorKind};
use std::sync::atomic::{AtomicBool, Ordering};
use vuretro_core::protocol::{self, Request};

static REQUESTED: AtomicBool = AtomicBool::new(false);

/// Start to listen for requests, in a thread of its own.
pub fn listen() {
    let listener = std::thread::Builder::new().name("requests".into());
    if let Err(e) = listener.spawn(|| read_requests(std::io::stdin().lock(), &REQUESTED)) {
        log::warn!("cannot listen to the app, Stop will end the game without saving: {e}");
    }
}

/// Read lines until one asks to close, and set `requested` then. Other lines are skipped. The
/// end of the input asks for nothing: vuretro was quit, and the game goes on.
fn read_requests(input: impl BufRead, requested: &AtomicBool) {
    for line in input.lines() {
        match line {
            Ok(line) if protocol::parse_request(&line) == Some(Request::Close) => {
                requested.store(true, Ordering::Relaxed);
                return;
            }
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::InvalidData => {} // not text: a line to skip
            Err(_) => return,
        }
    }
}

/// Whether the app has asked to close the game.
pub fn requested() -> bool {
    REQUESTED.load(Ordering::Relaxed)
}

/// Whether the game is to be left although nobody closed its window: the app asked for it, or
/// the core did.
pub fn wanted() -> bool {
    requested() || crate::frontend::with(|fe| fe.shutdown)
}

#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod support;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        audio::AudioFeed, battery::Battery, core::Core, files::DiskFiles, frontend,
        real::CoreFrames,
    };
    use anyhow::Result;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::{atomic::AtomicU32, Arc};
    use std::time::{Duration, Instant};
    use vuretro_core::protocol::{encode_request, Request};
    use vuretro_play::keys::Key;
    use vuretro_play::ports::{Controller, Keyboard, NoEvents, Screen, View};
    use vuretro_play::session::{Config, Parts, Session};
    use vuretro_settings::GameSettings;

    /// A window that is not there. It is open until the game is to be left, as the real ones.
    struct NoWindow;
    impl Keyboard for NoWindow {
        fn key_down(&self, _: Key) -> bool {
            false
        }
    }
    impl Screen for NoWindow {
        fn is_open(&self) -> bool {
            !wanted()
        }
        fn key_pressed(&self, _: Key) -> bool {
            false
        }
        fn menu_pressed(&mut self) -> Option<usize> {
            None
        }
        fn is_active(&mut self) -> bool {
            true
        }
        fn present(&mut self, _: &[u32], _: usize, _: usize) -> Result<()> {
            Ok(())
        }
        fn idle(&mut self) {}
        fn set_title(&mut self, _: &str) {}
        fn reopen(&mut self, _: &str, _: usize, _: usize, _: usize, _: View) -> Result<()> {
            Ok(())
        }
        fn size(&self) -> (usize, usize) {
            (640, 448)
        }
        fn view(&self) -> View {
            View::default()
        }
    }
    struct NoPad;
    impl Controller for NoPad {
        fn poll(&mut self, _: &dyn Screen) {}
    }

    const DIR: &str = "VURETRO_TEST_STOP_DIR";
    const CORE: &str = "VURETRO_TEST_STOP_CORE";

    /// The game of the test below, in a process of its own: what the core and the requests
    /// share with the runner exists once in a process.
    #[test]
    #[ignore = "started by the test below"]
    fn the_game_of_the_test_below() {
        let (Ok(dir), Ok(core)) = (std::env::var(DIR), std::env::var(CORE)) else {
            return;
        };
        let dir = PathBuf::from(dir);
        let text = dir.to_str().unwrap();
        frontend::init(text, text, AudioFeed::detached(), Default::default());
        let mut core = Core::load(Path::new(&core)).unwrap();
        listen();
        core.load_game(&dir.join("game.test")).unwrap();
        core.load_sram(Battery::open(&dir.join("game.srm"), "game").unwrap());
        Session::new(
            Parts {
                screen: Box::new(NoWindow),
                emulator: Box::new(core),
                controller: Box::new(NoPad),
                frames: Box::new(CoreFrames),
                files: Box::new(DiskFiles),
                events: Box::new(NoEvents),
                gain: Arc::new(AtomicU32::new(0)),
                speed: Arc::new(AtomicU32::new(100)),
                keep_alive: Box::new(()),
            },
            Config {
                rom_name: "game".into(),
                save_dir: dir.clone(),
                sram_path: dir.join("game.srm"),
                shots_dir: dir.join("shots"),
                settings: GameSettings {
                    resume: true,
                    ..Default::default()
                },
                settings_path: dir.join("game.json"),
                overrides_path: dir.join("overrides.json"),
                system: "snes".into(),
                carries_on: true,
                cover: None,
                base_w: 320,
                base_h: 224,
                factor: 2,
                fps: 200.0,
                start_slot: None,
            },
        )
        .run()
        .unwrap();
    }

    // DATA-SAFE-SAVES-1, A2: the session that plays in a window, without the window
    #[test]
    fn a_request_to_close_saves_the_battery_and_the_place_to_carry_on_from() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        std::fs::write(dir.join("game.test"), "test").unwrap();
        let mut game = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--ignored"])
            .arg("close::tests::the_game_of_the_test_below")
            .env(DIR, dir)
            .env(CORE, support::test_core())
            .env("VURETRO_TEST_MARK", dir.join("playing"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let start = Instant::now();
        while !dir.join("playing").exists() && start.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(10));
        }
        let line = format!("{}\n", encode_request(Request::Close));
        let asked = Instant::now();
        let _ = game.stdin.as_mut().unwrap().write_all(line.as_bytes());
        let mut status = None;
        while status.is_none() && asked.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(10));
            status = game.try_wait().unwrap();
        }
        let _ = game.kill();
        let _ = game.wait();
        assert!(status.expect("it closed by itself").success());
        let battery = std::fs::read(dir.join("game.srm")).expect("the battery save");
        let state = std::fs::read(dir.join("game.stateauto")).expect("the place to carry on from");
        // the core counts its frames in both
        let frame = u64::from_le_bytes(state[..8].try_into().unwrap());
        assert!(frame >= 30);
        assert_eq!(battery[0] as u64, frame % 256, "both of the moment of Stop");
    }

    // DATA-SAFE-SAVES-1, B4 with the whole session: a save made in the game is in the file soon
    // after, so a game that is killed has lost nothing
    #[test]
    fn what_was_saved_in_the_game_is_there_a_few_seconds_later_even_if_it_is_killed() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        std::fs::write(dir.join("game.test"), "test").unwrap();
        let mut game = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--ignored"])
            .arg("close::tests::the_game_of_the_test_below")
            .env(DIR, dir)
            .env(CORE, support::test_core())
            .env("VURETRO_TEST_MARK", dir.join("playing"))
            .env("VURETRO_TEST_TRIMMED_SAVE", "1")
            .env("VURETRO_TEST_SAVE_AT", "20")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let wait_for = |file: &str, secs| {
            let start = Instant::now();
            while !dir.join(file).exists() && start.elapsed() < Duration::from_secs(secs) {
                std::thread::sleep(Duration::from_millis(10));
            }
            start.elapsed()
        };
        wait_for("playing", 60); // frame 30: it has saved
        let took = wait_for("game.srm", 15);
        let _ = game.kill();
        let _ = game.wait();
        let save = std::fs::read(dir.join("game.srm")).expect("the battery save");
        assert_eq!(save, [1, 2, 3, 4], "after {took:?}");
    }

    /// Start the game above with these switches of the made-up core.
    fn start_game(dir: &Path, switches: &[(&str, &str)]) -> std::process::Child {
        std::fs::write(dir.join("game.test"), "test").unwrap();
        let _ = std::fs::remove_file(dir.join("playing"));
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--ignored"])
            .arg("close::tests::the_game_of_the_test_below")
            .env(DIR, dir)
            .env(CORE, support::test_core())
            .env("VURETRO_TEST_MARK", dir.join("playing"))
            .envs(switches.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap()
    }

    fn appears(file: PathBuf, secs: u64) -> bool {
        let start = Instant::now();
        while !file.exists() && start.elapsed() < Duration::from_secs(secs) {
            std::thread::sleep(Duration::from_millis(10));
        }
        file.exists()
    }

    // DATA-SAFE-SAVES-1, B15 and B16 with the whole session. The core makes its mark at its frame
    // 30, so a game that carries on from a later one makes none.
    #[test]
    fn a_killed_game_carries_on_only_when_it_had_not_saved() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let read = |name: &str| std::fs::read(dir.join(name)).ok();
        let trimmed = ("VURETRO_TEST_TRIMMED_SAVE", "1");
        let kill = |mut game: std::process::Child| {
            let _ = game.kill();
            let _ = game.wait();
        };

        // it saves and is closed properly
        let mut game = start_game(dir, &[trimmed, ("VURETRO_TEST_SAVE_AT", "20")]);
        assert!(appears(dir.join("playing"), 60));
        let line = format!("{}\n", encode_request(Request::Close));
        let _ = game.stdin.as_mut().unwrap().write_all(line.as_bytes());
        let ended = game.wait().unwrap();
        assert!(ended.success());
        let state = read("game.stateauto").expect("the place to carry on from");
        assert_eq!(read("game.srm"), Some(vec![1, 2, 3, 4]));

        // killed without having saved: the state stays, and is still the right one
        let game = start_game(dir, &[trimmed]);
        let fresh = appears(dir.join("playing"), 3);
        kill(game);
        assert!(!fresh, "it carried on");
        assert_eq!(read("game.stateauto").as_ref(), Some(&state));

        // killed after the save changed
        let game = start_game(dir, &[trimmed, ("VURETRO_TEST_ERASE_AT", "600")]);
        assert!(appears(dir.join("game.srm.bak"), 60));
        std::thread::sleep(Duration::from_millis(500));
        kill(game);
        assert_eq!(read("game.srm"), Some(vec![0xFF; 64]));
        assert_eq!(read("game.stateauto"), None);
        assert_eq!(read("game.stateauto.old"), Some(state));

        // the next start is a fresh one with the game's own save
        let game = start_game(dir, &[trimmed]);
        let fresh = appears(dir.join("playing"), 60);
        kill(game);
        assert!(fresh);
        assert_eq!(read("game.srm"), Some(vec![0xFF; 64]));
    }
}
