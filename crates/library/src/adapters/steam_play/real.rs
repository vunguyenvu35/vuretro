//! The real machine for Play: this user's processes and signals by PID (through `sysinfo`, already
//! a dependency), and Steam's three commands of the Play path.
//!
//! SEAM (slice 1): starting `steam.exe -silent`, `steam.exe -applaunch <appid>` and the
//! `reg query` of `ActiveUser` are built by slice 1's one command builder (`adapters::steam::
//! command::build`, actions `Steam(SteamArg::Silent)`, `Steam(SteamArg::AppLaunch(id))` and a
//! `reg query` action to add) and run through its `SteamSys::spawn` / `run`. Until that merge they
//! are given to `RealPlaySys::with_commands`; without them each answers "not wired", and nothing
//! reaches them because the `PendingSource` answers `notSetUp` first.

use super::matching::ProcInfo;
use super::{prefix_of, PlaySys};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use vuretro_core::paths::Paths;

/// How long the `ActiveUser` query may take (tech design 6.5).
const REG_QUERY_LIMIT: Duration = Duration::from_secs(5);

/// The three Steam commands of the Play path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayCommand {
    /// `steam.exe -silent`, started and not waited for.
    StartSilent,
    /// `steam.exe -applaunch <appid>`, the hand-off process, bounded.
    AppLaunch(u32),
    /// `reg query HKCU\Software\Valve\Steam\ActiveProcess /v ActiveUser`, bounded 5 s; its
    /// standard output is the answer.
    ActiveUser,
}

/// Runs one Play command; the standard output for `ActiveUser`, empty otherwise.
pub type CommandRunner = Box<dyn Fn(PlayCommand) -> Result<String, String> + Send + Sync>;

pub struct RealPlaySys {
    log: PathBuf,
    prefix: PathBuf,
    run: Option<CommandRunner>,
    /// The `wine` that runs the `reg query` of `ActiveUser` (SEAM: slice 1's engine).
    reg_wine: Option<PathBuf>,
    reg_limit: Duration,
}

impl RealPlaySys {
    pub fn new(paths: Paths) -> RealPlaySys {
        RealPlaySys {
            log: paths.logs_dir().join("steam.log"),
            prefix: prefix_of(&paths),
            run: None,
            reg_wine: None,
            reg_limit: REG_QUERY_LIMIT,
        }
    }

    /// Ask `ActiveUser` through this `wine` (TA conformance slice 3, seam 4): its standard output
    /// is read into memory and handed only to `parse_active_user`; its errors go to `steam.log`.
    pub fn with_reg_query(mut self, wine: PathBuf) -> RealPlaySys {
        self.reg_wine = Some(wine);
        self
    }

    /// Another bound for the `reg query` (tests).
    pub fn with_reg_timeout(mut self, limit: Duration) -> RealPlaySys {
        self.reg_limit = limit;
        self
    }

    /// `wine reg query HKCU\Software\Valve\Steam\ActiveProcess /v ActiveUser`, bounded; ended
    /// when it hangs. The output never reaches a file.
    fn reg_query(&self, wine: &std::path::Path) -> Option<String> {
        let err = self.log_file();
        let mut child = Command::new(wine)
            .args([
                "reg",
                "query",
                r"HKCU\Software\Valve\Steam\ActiveProcess",
                "/v",
                "ActiveUser",
            ])
            .env("WINEPREFIX", &self.prefix)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(err.map_or_else(Stdio::null, Stdio::from))
            .spawn()
            .ok()?;
        let mut out = child.stdout.take()?;
        // the reader hands its text over a channel: one deadline covers the query and its output,
        // so a child the query left holding the pipe cannot stretch it (DEF-STEAM3-05, TA S7);
        // such a reader ends by itself when that child closes the pipe
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = out.read_to_string(&mut text);
            let _ = tx.send(text);
        });
        let deadline = Instant::now() + self.reg_limit;
        let ok = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status.success(),
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    self.note("Play: the sign-in check did not answer in time");
                    return None;
                }
            }
        };
        let left = deadline.saturating_duration_since(Instant::now());
        let Ok(text) = rx.recv_timeout(left) else {
            self.note("Play: the sign-in check did not answer in time");
            return None;
        };
        ok.then_some(text)
    }

    /// `steam.log`, opened to append.
    fn log_file(&self) -> Option<std::fs::File> {
        if let Some(dir) = self.log.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log)
            .ok()
    }

    /// With the command runner of slice 1's builder.
    pub fn with_commands(mut self, run: CommandRunner) -> RealPlaySys {
        self.run = Some(run);
        self
    }

    fn command(&self, cmd: PlayCommand) -> Result<String, String> {
        match &self.run {
            Some(run) => run(cmd),
            None => Err("the Steam commands are not wired in this build".into()),
        }
    }
}

impl PlaySys for RealPlaySys {
    fn processes(&self) -> Vec<ProcInfo> {
        read_processes(sysinfo::ProcessesToUpdate::All)
    }

    fn start_steam(&self) -> Result<(), String> {
        self.command(PlayCommand::StartSilent).map(|_| ())
    }

    fn applaunch(&self, app_id: u32) -> Result<(), String> {
        self.command(PlayCommand::AppLaunch(app_id)).map(|_| ())
    }

    fn active_user(&self) -> Option<String> {
        match &self.reg_wine {
            Some(wine) => self.reg_query(wine),
            None => self.command(PlayCommand::ActiveUser).ok(),
        }
    }

    fn processes_of(&self, pids: &[u32]) -> Vec<ProcInfo> {
        let mut some: Vec<sysinfo::Pid> = pids.iter().map(|p| sysinfo::Pid::from_u32(*p)).collect();
        // the app's own process too: its user is the one kept
        some.extend(sysinfo::get_current_pid().ok());
        read_processes(sysinfo::ProcessesToUpdate::Some(&some))
            .into_iter()
            .filter(|p| pids.contains(&p.pid))
            .collect()
    }

    fn signal(&self, pid: u32, kill: bool) {
        use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System};
        let pid = Pid::from_u32(pid);
        let mut sys = System::new();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing(),
        );
        if let Some(p) = sys.process(pid) {
            let _ = p.kill_with(if kill { Signal::Kill } else { Signal::Term });
        }
    }

    fn drive_links(&self, prefix: &std::path::Path) -> Vec<(char, PathBuf)> {
        // `dosdevices/d:` (not `d::`, the raw device): its link, followed by `canonical` later
        let Ok(entries) = std::fs::read_dir(prefix.join("dosdevices")) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_lowercase();
                let mut chars = name.chars();
                let (Some(letter), Some(':'), None) = (chars.next(), chars.next(), chars.next())
                else {
                    return None;
                };
                letter.is_ascii_alphabetic().then(|| (letter, e.path()))
            })
            .collect()
    }

    fn server_dir(&self, prefix: &std::path::Path) -> Option<super::ServerDir> {
        #[cfg(target_os = "macos")]
        return super::tie_macos::server_dir(prefix);
        #[cfg(not(target_os = "macos"))]
        {
            let _ = prefix;
            None
        }
    }

    fn descriptor_paths(&self, pid: u32) -> Option<Vec<PathBuf>> {
        #[cfg(target_os = "macos")]
        return super::tie_macos::descriptor_paths(pid);
        #[cfg(not(target_os = "macos"))]
        {
            let _ = pid;
            None
        }
    }

    fn region_walk(&self, pid: u32, hit: &dyn Fn(&std::path::Path) -> bool) -> super::WalkEnd {
        #[cfg(target_os = "macos")]
        return super::tie_macos::region_paths(
            pid,
            super::REGION_MAX_CALLS,
            super::REGION_MAX_TIME,
            hit,
        );
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (pid, hit);
            super::WalkEnd::Failed
        }
    }

    fn canonical(&self, path: &std::path::Path) -> Option<PathBuf> {
        std::fs::canonicalize(path).ok()
    }

    fn note(&self, line: &str) {
        if let Some(mut f) = self.log_file() {
            let _ = writeln!(f, "[vuretro] {line}");
        }
    }
}

/// Whether a process of user `user` is kept, for the app's user `me`: only the same user, and none
/// when the app's own user cannot be read (fail closed; TA conformance slice 3, M3).
pub(super) fn keep_user<U: PartialEq>(me: Option<&U>, user: Option<&U>) -> bool {
    me.is_some() && user == me
}

/// This user's processes (`which`: all, or some PIDs), with their command line and start time. No
/// environment is read (ADR-011).
fn read_processes(which: sysinfo::ProcessesToUpdate<'_>) -> Vec<ProcInfo> {
    use sysinfo::{ProcessRefreshKind, System, UpdateKind};
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        which,
        true,
        ProcessRefreshKind::nothing()
            .with_cmd(UpdateKind::Always)
            .with_user(UpdateKind::Always),
    );
    let me = sysinfo::get_current_pid()
        .ok()
        .and_then(|pid| sys.process(pid))
        .and_then(|p| p.user_id().cloned());
    sys.processes()
        .iter()
        .filter(|(_, p)| keep_user(me.as_ref(), p.user_id()))
        .map(|(pid, p)| ProcInfo {
            pid: pid.as_u32(),
            cmd: p
                .cmd()
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect(),
            start_time: p.start_time(),
        })
        .collect()
}
