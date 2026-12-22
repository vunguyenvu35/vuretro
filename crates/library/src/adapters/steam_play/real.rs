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
use super::PlaySys;
use std::io::Write;
use std::path::PathBuf;
use vuretro_core::paths::Paths;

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
    run: Option<CommandRunner>,
}

impl RealPlaySys {
    pub fn new(paths: Paths) -> RealPlaySys {
        RealPlaySys {
            log: paths.logs_dir().join("steam.log"),
            run: None,
        }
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
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
        let mut sys = System::new();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cmd(UpdateKind::Always)
                .with_environ(UpdateKind::Always)
                .with_user(UpdateKind::Always),
        );
        let me = sysinfo::get_current_pid()
            .ok()
            .and_then(|pid| sys.process(pid))
            .and_then(|p| p.user_id().cloned());
        sys.processes()
            .iter()
            .filter(|(_, p)| me.is_none() || p.user_id() == me.as_ref())
            .map(|(pid, p)| ProcInfo {
                pid: pid.as_u32(),
                cmd: p
                    .cmd()
                    .iter()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect(),
                environ: p
                    .environ()
                    .iter()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect(),
            })
            .collect()
    }

    fn start_steam(&self) -> Result<(), String> {
        self.command(PlayCommand::StartSilent).map(|_| ())
    }

    fn applaunch(&self, app_id: u32) -> Result<(), String> {
        self.command(PlayCommand::AppLaunch(app_id)).map(|_| ())
    }

    fn active_user(&self) -> Option<String> {
        self.command(PlayCommand::ActiveUser).ok()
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

    fn canonical(&self, path: &std::path::Path) -> Option<PathBuf> {
        std::fs::canonicalize(path).ok()
    }

    fn note(&self, line: &str) {
        if let Some(dir) = self.log.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log)
        {
            let _ = writeln!(f, "[vuretro] {line}");
        }
    }
}
