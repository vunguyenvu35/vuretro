//! A Windows game started by a launcher that ends (tech design PC-HANDOFF-1, section 8): real
//! processes, all started here, and no Wine. The stand-in for Wine is a shell script; the one for a
//! Windows program is this test's own binary under a Windows name, which maps a file of the prefix's
//! server folder and closes it, as real Wine processes do.

use super::super::wine_procs::tie_macos;
use super::ProcessLauncher;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vuretro_core::paths::Paths;
use vuretro_core::ports::{Exit, GameProcess, Launcher, NativeSpec};

const MAPS: &str = "VURETRO_TEST_FOLLOW_MAPS";
const GAME: &str = r"C:\Game\game.exe";

/// Not a test of its own: the stand-in for a Windows program. Run with `MAPS` it ignores SIGTERM,
/// maps that file, writes its PID beside it and stays until `<file>.end` is there, at most 60 s.
#[test]
fn stand_in_for_a_windows_program() {
    use std::os::unix::io::AsRawFd;
    let Some(file) = std::env::var_os(MAPS).map(PathBuf::from) else {
        return;
    };
    std::fs::write(&file, vec![7u8; 4096]).unwrap();
    let f = std::fs::File::open(&file).unwrap();
    // SAFETY: SIG_IGN is a valid disposition; the mapping is of a 4096-byte file made above and
    // stays until the process ends.
    unsafe {
        libc::signal(libc::SIGTERM, libc::SIG_IGN);
        let at = libc::mmap(
            std::ptr::null_mut(),
            4096,
            libc::PROT_READ,
            libc::MAP_SHARED,
            f.as_raw_fd(),
            0,
        );
        assert_ne!(at, libc::MAP_FAILED);
    }
    drop(f);
    let part = file.with_extension("part");
    std::fs::write(&part, std::process::id().to_string()).unwrap();
    std::fs::rename(part, file.with_extension("pid")).unwrap();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(60) && !file.with_extension("end").exists() {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A prefix with its server folder, and the programs started in it. Those still there are ended
/// with it, whatever the test does.
struct Bed {
    dir: tempfile::TempDir,
    prefix: PathBuf,
    held: PathBuf,
}

impl Bed {
    fn new() -> Bed {
        let dir = tempfile::tempdir().unwrap();
        let prefix = dir.path().join("prefix");
        std::fs::create_dir_all(&prefix).unwrap();
        let server = tie_macos::server_dir(&prefix).unwrap();
        let held = dir.path().join(server.uid_dir()).join(server.server());
        std::fs::create_dir_all(&held).unwrap();
        Bed { dir, prefix, held }
    }

    fn file(&self, name: &str, extension: &str) -> PathBuf {
        self.held.join(name).with_extension(extension)
    }

    /// The shell words that start `name` in the background, shown as `shown`, and wait until it is
    /// up. `program`: this test's binary, or a copy of it.
    fn start(&self, name: &str, shown: &str, program: &Path) -> String {
        format!(
            "(export {MAPS}='{}'; exec -a '{shown}' '{}' --exact \
             adapters::launcher::follow::stand_in_for_a_windows_program >/dev/null 2>&1) & \
             while [ ! -e '{}' ]; do sleep 0.02; done; ",
            self.file(name, "map").display(),
            program.display(),
            self.file(name, "pid").display(),
        )
    }

    fn game(&self) -> String {
        self.start("game", GAME, &std::env::current_exe().unwrap())
    }

    /// What Play starts: `script` in the place of Wine, `kill` in the place of `wineserver -k`,
    /// which also leaves a line in a file.
    fn spec(&self, script: &str, kill: &str) -> NativeSpec {
        let ran = self.dir.path().join("server-k");
        NativeSpec {
            exe: "/bin/bash".into(),
            args: vec!["-c".into(), script.into()],
            cwd: None,
            env: vec![("WINEPREFIX".into(), self.prefix.display().to_string())],
            zoom: false,
            stop: Some(vec![
                "/bin/bash".into(),
                "-c".into(),
                format!("echo ran >> '{}'; {kill}", ran.display()),
            ]),
        }
    }

    /// The `kill` that reaches `name`.
    fn reaches(&self, name: &str) -> String {
        format!("kill -9 $(cat '{}')", self.file(name, "pid").display())
    }

    fn play(&self, spec: &NativeSpec) -> Box<dyn GameProcess> {
        let paths = Paths::new(self.dir.path().join("data"));
        ProcessLauncher::new(paths).spawn_native(spec).unwrap()
    }

    /// How often `wineserver -k` ran.
    fn server_stops(&self) -> usize {
        std::fs::read_to_string(self.dir.path().join("server-k"))
            .map_or(0, |text| text.lines().count())
    }

    /// Whether `name` still runs a moment from now (one that was just killed is there until it is
    /// reaped).
    fn alive(&self, name: &str) -> bool {
        std::thread::sleep(Duration::from_millis(200));
        let pid = std::fs::read_to_string(self.file(name, "pid")).unwrap();
        // SAFETY: signal 0 only asks whether the process is there.
        unsafe { libc::kill(pid.parse().unwrap(), 0) == 0 }
    }

    fn wait_for(&self, name: &str) {
        let start = Instant::now();
        while !self.file(name, "pid").exists() {
            assert!(start.elapsed() < Duration::from_secs(30), "{name} not up");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Bed {
    fn drop(&mut self) {
        for entry in std::fs::read_dir(&self.held)
            .into_iter()
            .flatten()
            .flatten()
        {
            if entry.path().extension().is_some_and(|e| e == "map") {
                // each stand-in ends by itself when it sees this file
                let _ = std::fs::write(entry.path().with_extension("end"), b"");
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Look every 100 ms for `time`, as the app's watch does: the end, when it came.
fn watched(p: &mut dyn GameProcess, time: Duration) -> Option<Exit> {
    let start = Instant::now();
    loop {
        if let Some(exit) = p.poll().unwrap() {
            return Some(exit);
        }
        if start.elapsed() >= time {
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

// H1
#[test]
fn a_game_started_by_a_launcher_that_ends_is_not_stopped() {
    let bed = Bed::new();
    let mut p = bed.play(&bed.spec(&(bed.game() + "exit 0"), &bed.reaches("game")));
    bed.wait_for("game");
    let end = watched(p.as_mut(), Duration::from_secs(2));
    if end.is_some() {
        p.wait(); // as `App::watch` does
    }
    assert!(bed.alive("game"), "the game was stopped");
    assert_eq!(bed.server_stops(), 0);
    assert_eq!(end, None, "the session goes on");
    p.stop();
    p.wait();
}
