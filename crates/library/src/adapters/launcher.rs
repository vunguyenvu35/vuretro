use super::bundle;
#[cfg(target_os = "macos")]
use super::handoff::Handoff;
#[cfg(target_os = "macos")]
use super::wine_procs::{matching::Rule, real::RealProcs};
use crate::saves;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use vuretro_core::model::CoreOptionDef;
use vuretro_core::paths::Paths;
use vuretro_core::ports::{CoverJob, Exit, GameProcess, LaunchSpec, Launcher, NativeSpec};
use vuretro_core::protocol::{self, Event, Request};
#[cfg(target_os = "macos")]
use vuretro_core::{quickexit, steam_play::SystemClock};

/// Starts `vuretro-runner` as a child process, so a crashing core never takes the UI down.
pub struct ProcessLauncher {
    paths: Paths,
}

impl ProcessLauncher {
    pub fn new(paths: Paths) -> Self {
        ProcessLauncher { paths }
    }
}

/// A command (program and arguments) and the environment to run it in.
type StopCommand = (Vec<String>, Vec<(String, String)>);

/// How often a game that was asked to close is looked at while the app waits for its end.
const CLOSE_POLL: Duration = Duration::from_millis(20);

/// How long a game that was asked to close may take, counted from the first request.
#[derive(Clone, Copy)]
struct Limits {
    /// Until it says that it left the game.
    leave: Duration,
    /// Until its process has ended.
    end: Duration,
}

/// How often a game that goes on after its launcher is asked for by a wait for its end.
#[cfg(target_os = "macos")]
const FOLLOW_POLL: Duration = Duration::from_millis(100);

const LIMITS: Limits = Limits {
    leave: Duration::from_secs(3),
    end: Duration::from_secs(10),
};

struct Runner {
    child: Child,
    /// Where the runner is asked to close. `None` for a program of its own (a Windows or a
    /// native game): it takes no requests and is killed.
    requests: Option<ChildStdin>,
    /// When it was asked to close, the first time.
    asked: Option<Instant>,
    limits: Limits,
    /// It said that the game was left (its `exit` event). Set by the thread that reads.
    left: Arc<AtomicBool>,
    log: PathBuf,
    /// What the runner reported, read from its standard output by a thread of its own: the
    /// runner must never wait for the app to read it.
    reports: Receiver<Event>,
    /// Reports that were passed over while looking for the reason of a failure.
    passed: Vec<Event>,
    reader: Option<JoinHandle<()>>,
    /// What ends the program's own helpers (see `NativeSpec::stop`), with the environment to run
    /// it in.
    stop: Option<StopCommand>,
    /// A game under Wine: its session goes on after the started process, which may be a launcher
    /// only (PC-HANDOFF-1).
    #[cfg(target_os = "macos")]
    follow: Option<Handoff>,
}

/// Read the runner's output line by line and pass on the events among them. Everything else
/// (what a core prints, text or not) is skipped. Ends when the output does. `left` is set once
/// the game was left.
fn read_events(output: impl Read, to: Sender<Event>, left: &AtomicBool) {
    for line in BufReader::new(output).lines() {
        let line = match line {
            Ok(line) => line,
            Err(e) if e.kind() == ErrorKind::InvalidData => continue,
            Err(_) => break,
        };
        if let Some(event) = protocol::parse(&line) {
            if matches!(event, Event::Exit { .. }) {
                left.store(true, Ordering::Relaxed);
            }
            if to.send(event).is_err() {
                break;
            }
        }
    }
}

impl GameProcess for Runner {
    fn poll(&mut self) -> Result<Option<Exit>, String> {
        let Some(status) = self.child.try_wait().map_err(|e| e.to_string())? else {
            self.end_if_overdue();
            return Ok(None);
        };
        #[cfg(target_os = "macos")]
        if self.follow.is_some() {
            if !self.is_over() {
                return Ok(None);
            }
            if self.follow.as_ref().is_some_and(Handoff::let_go) {
                // over, but nothing ended: the app shows no card and stops nothing
                return Err("what the launcher left behind runs on".into());
            }
            if self.follow.as_ref().is_some_and(Handoff::handed_off) {
                // the launcher's status says nothing about the game
                return Ok(Some(Exit {
                    success: true,
                    code: None,
                    detail: String::new(),
                }));
            }
        }
        let detail = if status.success() {
            String::new()
        } else if let Some(message) = self.reported_error() {
            message
        } else {
            let log = std::fs::read_to_string(&self.log).unwrap_or_default();
            let tail: Vec<&str> = log.lines().rev().take(4).collect();
            let msg = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
            if msg.is_empty() {
                format!("runner exited with {status}")
            } else {
                msg
            }
        };
        Ok(Some(Exit {
            success: status.success(),
            code: status.code(),
            detail,
        }))
    }

    fn stop(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(follow) = &mut self.follow {
            follow.stop();
        }
        self.cleanup();
        let Some(requests) = &mut self.requests else {
            let _ = self.child.kill();
            return;
        };
        if self.asked.is_some() {
            return; // pressed again: it may be saving, and the limits decide
        }
        self.asked = Some(Instant::now());
        let line = format!("{}\n", protocol::encode_request(Request::Close));
        if let Err(e) = requests.write_all(line.as_bytes()) {
            log::info!("the game cannot be asked to close ({e}): ending it");
            let _ = self.child.kill();
        }
    }

    fn wait(&mut self) {
        // one that was asked to close is not waited for longer than its limits
        while self.asked.is_some() && matches!(self.child.try_wait(), Ok(None)) {
            self.end_if_overdue();
            std::thread::sleep(CLOSE_POLL);
        }
        let _ = self.child.wait();
        // what the program started besides itself (Wine's server, a mounted disc image) is
        // ended with it, however it ended
        #[cfg(target_os = "macos")]
        self.wait_for_the_followed();
        #[cfg(not(target_os = "macos"))]
        self.cleanup();
        // the last things it said are still on their way: wait for the end of its output
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }

    fn events(&mut self) -> Vec<Event> {
        let mut events = std::mem::take(&mut self.passed);
        events.extend(self.reports.try_iter());
        events
    }

    #[cfg(target_os = "macos")]
    fn ran_for(&self) -> Option<Duration> {
        self.follow.as_ref()?.ran_for()
    }
}

#[cfg(target_os = "macos")]
impl Runner {
    /// Whether the session is over; the started process has ended. What there is to say goes to the
    /// log of the game.
    fn is_over(&mut self) -> bool {
        let Some(follow) = &mut self.follow else {
            return true;
        };
        let over = follow.is_over();
        for note in follow.take_notes() {
            if let Err(e) = quickexit::append_line(&self.log, &format!("[vuretro] {note}")) {
                log::info!("cannot write to {}: {e}", self.log.display());
            }
        }
        over
    }

    /// Wait for the end of the session, then end what is left in the prefix. A program that was
    /// there before Play is left alone, but for Stop; and after letting go nothing is ended.
    fn wait_for_the_followed(&mut self) {
        while !self.is_over() {
            std::thread::sleep(FOLLOW_POLL);
        }
        if self.follow.as_ref().is_some_and(|f| !f.ends_prefix()) {
            return;
        }
        self.cleanup();
        if let Some(follow) = &self.follow {
            follow.end_what_is_left();
        }
    }
}

impl Runner {
    /// Kill the game when it was asked to close and has passed a limit: it did not leave the
    /// game (it hangs, still loads, or is an older runner that knows no requests), or it left
    /// and its core does not finish.
    fn end_if_overdue(&mut self) {
        let Some(asked) = self.asked else { return };
        let limit = if self.left.load(Ordering::Relaxed) {
            self.limits.end
        } else {
            self.limits.leave
        };
        if asked.elapsed() >= limit {
            log::warn!("the game did not close within {limit:?}: ending it");
            let _ = self.child.kill();
        }
    }

    /// Run the command that ends what the program started besides itself, once.
    fn cleanup(&mut self) {
        let Some((argv, env)) = self.stop.take() else {
            return;
        };
        if let Some((program, args)) = argv.split_first() {
            let _ = Command::new(program)
                .args(args)
                .envs(env.iter().map(|(k, v)| (k, v)))
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }

    /// The reason the runner gave for failing, if it gave one. The reader may still be
    /// finishing when the process has just ended, so it is waited for. What else it reported
    /// stays for `events`: the play time of a game whose core crashed as it was unloaded counts.
    fn reported_error(&mut self) -> Option<String> {
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        let mut reason = None;
        for event in self.reports.try_iter() {
            match event {
                Event::Error { message } => reason = reason.or(Some(message)),
                other => self.passed.push(other),
            }
        }
        reason
    }
}

impl ProcessLauncher {
    /// Where to start the runner from. On macOS a bare executable gets the generic "exec" Dock
    /// icon at first, so it is started from a small app bundle that carries Vuretro's icon
    /// (unless it already sits inside an app). Elsewhere, or when the bundle cannot be made,
    /// the runner itself.
    fn start_path(&self, runner: &std::path::Path) -> PathBuf {
        if !cfg!(target_os = "macos") || bundle::inside_bundle(runner) {
            return runner.to_path_buf();
        }
        match bundle::ensure(&self.paths.runner_app(), runner, bundle::ICON_PNG) {
            Ok(exe) => exe,
            Err(e) => {
                log::warn!("cannot make the runner's app bundle ({e}); starting it directly");
                runner.to_path_buf()
            }
        }
    }
}

/// The prefix of a game that is followed: one under Wine, with a command that ends the prefix.
#[cfg(target_os = "macos")]
fn followed_prefix(spec: &NativeSpec) -> Option<&Path> {
    spec.stop.as_ref()?;
    let (_, prefix) = spec.env.iter().find(|(name, _)| name == "WINEPREFIX")?;
    Some(Path::new(prefix))
}

impl Launcher for ProcessLauncher {
    fn spawn(&self, spec: &LaunchSpec) -> Result<Box<dyn GameProcess>, String> {
        // Looked at here, so the reason comes at once, however slow the core is. The runner looks
        // again and does not play over a save that it cannot read.
        let game = spec.rom.file_stem().unwrap_or_default().to_string_lossy();
        let save = self.paths.saves_dir().join(format!("{game}.srm"));
        saves::read(&save).map_err(|e| {
            log::error!("cannot read {}: {e}", save.display());
            saves::unreadable(&game, &save)
        })?;
        let log_path = self.paths.runner_log();
        if let Some(dir) = log_path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let log = std::fs::File::create(&log_path).map_err(|e| e.to_string())?;
        let runner = self.start_path(&spec.runner);
        let mut child = Command::new(&runner)
            .arg("--core")
            .arg(&spec.core)
            .arg("--rom")
            .arg(&spec.rom)
            .arg("--system-dir")
            .arg(&spec.system_dir)
            .arg("--system")
            .arg(&spec.system)
            .args(
                spec.load_slot
                    .iter()
                    .flat_map(|n| ["--load-slot".to_string(), n.to_string()]),
            )
            .arg("--events")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .map_err(|e| format!("cannot start runner: {e}"))?;
        let (to, reports) = channel();
        let left = Arc::new(AtomicBool::new(false));
        let reader = child.stdout.take().map(|out| {
            let left = left.clone();
            std::thread::spawn(move || read_events(out, to, &left))
        });
        Ok(Box::new(Runner {
            requests: child.stdin.take(),
            child,
            left,
            asked: None,
            limits: LIMITS,
            log: log_path,
            reports,
            passed: Vec::new(),
            reader,
            stop: None,
            #[cfg(target_os = "macos")]
            follow: None,
        }))
    }

    fn spawn_native(&self, spec: &NativeSpec) -> Result<Box<dyn GameProcess>, String> {
        let log_path = self.paths.native_log();
        if let Some(dir) = log_path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::File::create(&log_path).map_err(|e| e.to_string())?;
        // to add to: the app writes lines of its own while the game still writes
        let log = std::fs::OpenOptions::new()
            .append(true)
            .open(&log_path)
            .map_err(|e| e.to_string())?;
        // Start it from the folder it asks for, or its own: games of this kind look for their
        // data next to them.
        let mut cmd = Command::new(&spec.exe);
        let cwd = spec
            .cwd
            .as_deref()
            .or_else(|| spec.exe.parent().filter(|d| !d.as_os_str().is_empty()));
        if let Some(dir) = cwd {
            cmd.current_dir(dir);
        }
        cmd.envs(spec.env.iter().map(|(k, v)| (k, v)));
        // right before the start: what runs in the prefix now is not of this session
        #[cfg(target_os = "macos")]
        let follow = followed_prefix(spec).map(|prefix| {
            Handoff::new(
                Arc::new(RealProcs::new(Rule::Games)),
                Arc::new(SystemClock::new()),
                prefix,
            )
        });
        let child = cmd
            .args(&spec.args)
            .stdin(Stdio::null())
            .stdout(Stdio::from(log.try_clone().map_err(|e| e.to_string())?))
            .stderr(log)
            .spawn()
            .map_err(|e| format!("cannot start {}: {e}", spec.exe.display()))?;
        // it speaks no protocol: nothing to read, and the log explains a failure
        let (_to, reports) = channel();
        Ok(Box::new(Runner {
            child,
            requests: None,
            asked: None,
            left: Arc::default(),
            limits: LIMITS,
            log: log_path,
            reports,
            passed: Vec::new(),
            reader: None,
            stop: spec.stop.clone().map(|argv| (argv, spec.env.clone())),
            #[cfg(target_os = "macos")]
            follow,
        }))
    }

    fn capture_cover(&self, job: &CoverJob) -> bool {
        let status = Command::new(&job.runner)
            .arg("--core")
            .arg(&job.core)
            .arg("--rom")
            .arg(&job.rom)
            .arg("--system-dir")
            .arg(&job.system_dir)
            .arg("--save-dir")
            .arg(&job.scratch_dir)
            .arg("--headless-frames")
            .arg("1500")
            .arg("--cover")
            .arg(&job.out)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        matches!(status, Ok(s) if s.success()) && job.out.exists()
    }

    fn list_core_options(
        &self,
        runner: &Path,
        core: &Path,
        rom: Option<&Path>,
    ) -> Result<Vec<CoreOptionDef>, String> {
        let mut cmd = Command::new(runner);
        cmd.arg("--core").arg(core).arg("--options-json");
        if let Some(rom) = rom {
            cmd.arg("--rom").arg(rom);
        }
        let out = cmd
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|e| format!("cannot start runner: {e}"))?;
        if !out.status.success() {
            return Err("the core could not be loaded".into());
        }
        // a core may print to stdout too: the list is the last line that looks like JSON
        let text = String::from_utf8_lossy(&out.stdout);
        let line = text
            .lines()
            .rev()
            .find(|l| l.trim_start().starts_with('['))
            .ok_or("the core gave no option list")?;
        serde_json::from_str(line).map_err(|e| format!("unreadable option list: {e}"))
    }
}

#[cfg(all(test, target_os = "macos"))]
mod follow;

#[cfg(test)]
mod tests {
    use super::*;
    use vuretro_core::protocol::StateAction;

    fn line(e: &Event) -> String {
        format!("{}\n", protocol::encode(e))
    }

    #[test]
    fn events_are_picked_out_of_what_a_runner_and_its_core_print() {
        let ready = Event::Exit { played_secs: 5 };
        let saved = Event::State {
            action: StateAction::Saved,
            slot: 1,
        };
        let text = format!(
            "core says hello\n{}\n   \n{{not json\n{}partial{}",
            protocol::encode(&ready),
            line(&saved),
            line(&Event::Progress { played_secs: 30 }), // on the end of a half line: lost
        );
        let (to, from) = channel();
        read_events(text.as_bytes(), to, &AtomicBool::new(false));
        assert_eq!(from.try_iter().collect::<Vec<_>>(), vec![ready, saved]);
    }

    #[test]
    fn a_closed_receiver_ends_the_reading() {
        let (to, from) = channel();
        drop(from);
        let many = line(&Event::Progress { played_secs: 1 }).repeat(1000);
        read_events(many.as_bytes(), to, &AtomicBool::new(false)); // returns instead of reading on for nothing
    }

    /// A real process that says things and fails, run through the same code as the runner.
    #[cfg(unix)]
    fn process(script: &str) -> Runner {
        process_with(script, Stdio::null())
    }

    /// The same with a pipe on its standard input, so that it can be asked to close.
    #[cfg(unix)]
    fn asked_process(script: &str, leave_ms: u64, end_ms: u64) -> Runner {
        let mut r = process_with(script, Stdio::piped());
        r.limits = Limits {
            leave: Duration::from_millis(leave_ms),
            end: Duration::from_millis(end_ms),
        };
        r
    }

    #[cfg(unix)]
    fn process_with(script: &str, stdin: Stdio) -> Runner {
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(script)
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let (to, reports) = channel();
        let out = child.stdout.take().unwrap();
        let left = Arc::new(AtomicBool::new(false));
        let seen = left.clone();
        Runner {
            left,
            requests: child.stdin.take(),
            asked: None,
            limits: LIMITS,
            child,
            log: PathBuf::from("/nonexistent/runner.log"),
            reports,
            passed: Vec::new(),
            reader: Some(std::thread::spawn(move || read_events(out, to, &seen))),
            stop: None,
            #[cfg(target_os = "macos")]
            follow: None,
        }
    }

    #[cfg(unix)]
    fn finished(r: &mut Runner) -> Exit {
        for _ in 0..200 {
            if let Some(exit) = r.poll().unwrap() {
                return exit;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the process did not end");
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_runner_is_explained_by_what_it_reported_not_by_the_log() {
        let say = protocol::encode(&Event::Error {
            message: "neogeo.zip is missing".into(),
        });
        let mut r = process(&format!("echo noise; printf '\\n%s\\n' '{say}'; exit 1"));
        let exit = finished(&mut r);
        assert!(!exit.success);
        assert_eq!(exit.detail, "neogeo.zip is missing");
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_runner_that_said_nothing_falls_back_to_the_log_or_the_status() {
        let mut r = process("exit 3");
        let exit = finished(&mut r);
        assert!(!exit.success);
        assert!(exit.detail.contains("exited with"), "{}", exit.detail);
    }

    /// Wait until the process has said `n` things, and give them.
    #[cfg(unix)]
    fn heard(r: &mut Runner, n: usize) -> Vec<Event> {
        let start = Instant::now();
        let mut all = Vec::new();
        while all.len() < n {
            assert!(start.elapsed() < Duration::from_secs(20), "{all:?}");
            all.extend(r.events());
            std::thread::sleep(Duration::from_millis(5));
        }
        all
    }

    /// The time from now until the process has ended, looked at as the app does.
    #[cfg(unix)]
    fn time_to_end(r: &mut Runner) -> (Duration, Exit) {
        let start = Instant::now();
        loop {
            if let Some(exit) = r.poll().unwrap() {
                return (start.elapsed(), exit);
            }
            assert!(start.elapsed() < Duration::from_secs(25), "it never ended");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_game_has_three_seconds_to_leave_and_ten_to_end() {
        assert_eq!(LIMITS.leave, Duration::from_secs(3));
        assert_eq!(LIMITS.end, Duration::from_secs(10));
    }

    // DATA-SAFE-SAVES-1, A3: also what happens to an older runner, which knows no requests
    #[cfg(unix)]
    #[test]
    fn a_process_that_does_not_answer_lives_until_the_first_limit_and_not_longer() {
        let mut r = asked_process("exec sleep 30", 700, 20_000);
        r.stop();
        let (took, exit) = time_to_end(&mut r);
        assert!(took >= Duration::from_millis(690), "{took:?}");
        assert!(took < Duration::from_secs(10), "{took:?}");
        assert_eq!(exit.code, None, "it was killed");
    }

    // A4
    #[cfg(unix)]
    #[test]
    fn a_process_that_left_the_game_and_then_hangs_lives_until_the_second_limit() {
        let left = protocol::encode(&Event::Exit { played_secs: 12 });
        let script = format!("read line; echo '{left}'; exec sleep 30");
        let mut r = asked_process(&script, 1500, 3000);
        r.stop();
        let (took, _) = time_to_end(&mut r);
        assert!(took >= Duration::from_millis(2990), "{took:?}");
        r.wait();
        assert_eq!(r.events(), vec![Event::Exit { played_secs: 12 }]);
    }

    // A5
    #[cfg(unix)]
    #[test]
    fn stop_pressed_again_asks_nothing_kills_nothing_and_moves_no_limit() {
        let got = protocol::encode(&Event::Progress { played_secs: 1 });
        let left = protocol::encode(&Event::Exit { played_secs: 12 });
        // it says each line it gets, and that it left after the first
        let script = format!("read a; echo '{got}'; echo '{left}'; while read b; do echo '{got}'; done; exec sleep 30");
        let mut r = asked_process(&script, 60_000, 2500);
        let start = Instant::now();
        r.stop();
        r.stop(); // before it answered
        let first = r.asked.expect("asked");
        assert!(r.poll().unwrap().is_none(), "not killed");
        let mut said = heard(&mut r, 2);
        std::thread::sleep(Duration::from_millis(300));
        r.stop(); // and after
        std::thread::sleep(Duration::from_millis(300));
        assert!(r.poll().unwrap().is_none(), "not killed");
        assert_eq!(r.asked, Some(first), "the limits count from the first Stop");
        time_to_end(&mut r);
        assert!(start.elapsed() >= Duration::from_millis(2490));
        r.wait();
        said.extend(r.events());
        assert_eq!(said.len(), 2, "one line was written: {said:?}");
    }

    // A9
    #[cfg(unix)]
    #[test]
    fn stopping_a_game_that_is_gone_already_changes_nothing() {
        let mut r = asked_process("exit 0", 60_000, 60_000);
        std::thread::sleep(Duration::from_millis(300)); // gone, and nobody has looked yet
        r.stop();
        r.wait();
        let exit = finished(&mut r);
        assert!(exit.success, "{}", exit.detail);
        r.stop();
    }

    // A9
    #[cfg(unix)]
    #[test]
    fn a_game_that_cannot_be_asked_any_more_is_killed_at_once() {
        let closed = protocol::encode(&Event::Progress { played_secs: 1 });
        let script = format!("exec 0<&-; echo '{closed}'; exec sleep 30");
        let mut r = asked_process(&script, 60_000, 60_000);
        heard(&mut r, 1);
        r.stop();
        assert_eq!(time_to_end(&mut r).1.code, None);
    }

    #[cfg(unix)]
    #[test]
    fn waiting_for_a_game_that_was_asked_to_close_keeps_the_limits() {
        let mut r = asked_process("exec sleep 30", 500, 20_000);
        let start = Instant::now();
        r.stop();
        r.wait();
        assert!(start.elapsed() >= Duration::from_millis(490));
        assert!(start.elapsed() < Duration::from_secs(10));
    }

    // A8: a Windows or native game is not asked; it is killed at once, as before
    #[cfg(unix)]
    #[test]
    fn a_native_game_is_still_killed_at_once() {
        let dir = std::env::temp_dir().join(format!("vuretro-kill-{}", std::process::id()));
        let launcher = ProcessLauncher::new(Paths::new(&dir));
        let mut p = launcher
            .spawn_native(&NativeSpec {
                exe: "/bin/sleep".into(),
                args: vec!["30".into()],
                cwd: None,
                env: Vec::new(),
                zoom: false,
                centre: false,
                stop: None,
            })
            .unwrap();
        let start = Instant::now();
        p.stop();
        p.wait();
        assert!(start.elapsed() < Duration::from_millis(2500), "at once");
        assert_eq!(p.poll().unwrap().unwrap().code, None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn output_that_is_not_text_does_not_hide_the_events_after_it() {
        let left = Event::Exit { played_secs: 5 };
        let mut out = b"\xff\xfe from a core\n".to_vec();
        out.extend(line(&left).bytes());
        let (to, from) = channel();
        read_events(&out[..], to, &AtomicBool::new(false));
        assert_eq!(from.try_iter().collect::<Vec<_>>(), vec![left]);
    }

    // PC-QUICKEXIT-1 (tech design 6): the exit code is the status's code, never its text, so a
    // game's own code 9 is never read as the app's SIGKILL
    #[cfg(unix)]
    #[test]
    fn the_exit_code_is_kept_and_a_killed_process_has_none() {
        let mut r = process("exit 9");
        let exit = finished(&mut r);
        assert!(!exit.success);
        assert_eq!(exit.code, Some(9));
        let mut ok = process("exit 0");
        assert_eq!(finished(&mut ok).code, Some(0));
        let mut killed = process("sleep 5");
        killed.child.kill().unwrap();
        let exit = finished(&mut killed);
        assert!(!exit.success);
        assert_eq!(exit.code, None, "ended by a signal: no code");
    }

    #[cfg(unix)]
    #[test]
    fn waiting_gives_everything_the_runner_said_before_it_ended() {
        let say = |e: &Event| protocol::encode(e);
        let progress = Event::Progress { played_secs: 30 };
        let exit = Event::Exit { played_secs: 41 };
        let mut r = process(&format!(
            "printf '\\n%s\\n\\n%s\\n' '{}' '{}'",
            say(&progress),
            say(&exit)
        ));
        r.wait();
        assert_eq!(r.events(), vec![progress, exit]);
        assert!(r.events().is_empty(), "taken once");
    }

    #[cfg(unix)]
    #[test]
    fn a_native_game_that_ends_by_itself_has_its_stop_command_run_once() {
        let dir = std::env::temp_dir().join(format!("vuretro-end-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("log");
        let launcher = ProcessLauncher::new(Paths::new(dir.to_str().unwrap()));
        let mut p = launcher
            .spawn_native(&NativeSpec {
                exe: "/bin/sh".into(),
                args: vec!["-c".into(), "exit 0".into()],
                cwd: None,
                env: Vec::new(),
                zoom: false,
                centre: false,
                stop: Some(vec![
                    "/bin/sh".into(),
                    "-c".into(),
                    format!("echo ran >> '{}'", log.display()),
                ]),
            })
            .unwrap();
        p.wait();
        p.stop(); // asked after it ended: the command is not run again
        p.wait();
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "ran\n");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_native_game_starts_in_the_folder_and_with_the_environment_it_asked_for() {
        let dir = std::env::temp_dir().join(format!("vuretro-spawn-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("out.txt");
        let launcher = ProcessLauncher::new(Paths::new(dir.to_str().unwrap()));
        let script = format!(
            "pwd > '{}'; echo \"$WINEPREFIX\" >> '{}'",
            out.display(),
            out.display()
        );
        let mut process = launcher
            .spawn_native(&NativeSpec {
                exe: PathBuf::from("/bin/sh"),
                args: vec!["-c".into(), script],
                cwd: Some(dir.clone()),
                env: vec![("WINEPREFIX".into(), "/some/prefix".into())],
                stop: None,
                zoom: false,
                centre: false,
            })
            .unwrap();
        process.wait();
        let text = std::fs::read_to_string(&out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            std::fs::canonicalize(lines[0]).unwrap(),
            std::fs::canonicalize(&dir).unwrap()
        );
        assert_eq!(lines[1], "/some/prefix");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// With a real Wine and the game set up in the app's data folder (`VURETRO_DATA`): the
    /// game starts, and stopping it ends it and everything Wine started for it.
    #[test]
    #[ignore]
    fn stopping_the_real_game_ends_it() {
        let data = std::env::var("VURETRO_DATA").unwrap();
        let paths = Paths::new(&data);
        let disc = PathBuf::from("/x/roadrash.iso");
        let spec = crate::adapters::wine_installer::prepare(&paths, &disc, None, &|_| {}).unwrap();
        println!("{spec:?}");
        let launcher = ProcessLauncher::new(paths);
        let mut p = launcher.spawn_native(&spec).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(20));
        assert!(p.poll().unwrap().is_none(), "the game is running");
        p.stop();
        for _ in 0..20 {
            if p.poll().unwrap().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        assert!(p.poll().unwrap().is_some(), "the game ended");
    }

    // DATA-SAFE-SAVES-1, B18 (05a, 05c, 05f)
    #[cfg(unix)]
    #[test]
    fn a_save_that_cannot_be_read_stops_the_start_before_the_runner_does() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let started = dir.path().join("started");
        let runner = dir.path().join("Runner.app/run"); // in an app: started where it is
        std::fs::create_dir_all(runner.parent().unwrap()).unwrap();
        let script = format!("#!/bin/sh\ntouch '{}'\nexec sleep 60\n", started.display());
        std::fs::write(&runner, script).unwrap();
        std::fs::set_permissions(&runner, std::fs::Permissions::from_mode(0o755)).unwrap();
        let save = paths.saves_dir().join("Zelda (E).srm");
        std::fs::create_dir_all(paths.saves_dir()).unwrap();
        std::fs::write(&save, "save").unwrap();
        let readable = |m| {
            std::fs::set_permissions(&save, std::fs::Permissions::from_mode(m)).unwrap();
        };
        let start = || {
            ProcessLauncher::new(paths.clone()).spawn(&LaunchSpec {
                runner: runner.clone(),
                core: dir.path().join("core"),
                rom: dir.path().join("Zelda (E).sfc"),
                system_dir: dir.path().join("system"),
                load_slot: None,
                system: "snes".into(),
            })
        };

        readable(0o000);
        let asked = Instant::now();
        let e = start().err().expect("the game does not start");
        assert!(asked.elapsed() < Duration::from_secs(5));
        assert!(
            e.starts_with("vuretro cannot open the saved game of Zelda (E), so"),
            "{e}"
        );
        assert!(
            e.contains("saves/Zelda (E).srm") && e.contains("Zelda (E).stateauto"),
            "{e}"
        );
        std::thread::sleep(Duration::from_millis(300));
        assert!(!started.exists(), "no runner was started");
        assert_eq!(std::fs::read_dir(paths.saves_dir()).unwrap().count(), 1);

        readable(0o600);
        let mut game = start().unwrap();
        let from = Instant::now();
        while !started.exists() && from.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(10));
        }
        game.stop();
        while game.poll().unwrap().is_none() {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(started.exists());
    }
}
