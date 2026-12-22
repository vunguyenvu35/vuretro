//! The real machine: processes (sysinfo), free space, the engine, Wine, the network.
//! Never used by the tests (they give the adapter a fake `SteamSys`).

use super::super::{engines, machine, wine_installer};
use super::{Built, ProcInfo, SteamSys};
use crate::archive::staging::{FreeSpace, SysinfoFreeSpace};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use vuretro_core::paths::Paths;

pub struct RealSys {
    paths: Paths,
    /// One process table, kept between probes: a live process's command line, environment and
    /// owner are read once (`OnlyIfNotSet`).
    table: std::sync::Mutex<sysinfo::System>,
}

impl RealSys {
    pub fn new(paths: Paths) -> RealSys {
        RealSys {
            paths,
            table: std::sync::Mutex::new(sysinfo::System::new()),
        }
    }
}

/// The log file of a command, opened to add to; its output goes there.
fn log_file(log: &Path) -> Result<std::fs::File, String> {
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .map_err(|e| e.to_string())
}

fn start(cmd: &Built, log: &Path) -> Result<std::process::Child, String> {
    let out = log_file(log)?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    cmd.command()
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .spawn()
        .map_err(|e| e.to_string())
}

/// Of a process's environment, only its `WINEPREFIX=` entry: the rest (which may hold another
/// app's tokens) is not kept.
pub(super) fn only_prefix(environ: &[std::ffi::OsString]) -> Vec<String> {
    environ
        .iter()
        .map(|e| e.to_string_lossy())
        .filter(|e| e.starts_with("WINEPREFIX="))
        .map(|e| e.into_owned())
        .collect()
}

/// A download body read in chunks, at most `max` bytes (more is an error); `cancel` is looked at
/// after every chunk and a stop ends with `engines::CANCELLED` (tech design 3.1, D1).
pub(super) fn read_capped(
    reader: &mut dyn Read,
    max: u64,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("download failed: {e}"))?;
        if n == 0 {
            return Ok(bytes);
        }
        bytes.extend_from_slice(&buf[..n]);
        if bytes.len() as u64 > max {
            return Err(format!("the download is larger than {max} bytes"));
        }
        if cancel.load(Ordering::SeqCst) {
            return Err(engines::CANCELLED.into());
        }
    }
}

impl SteamSys for RealSys {
    fn processes(&self) -> Vec<ProcInfo> {
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, UpdateKind};
        let mut sys = self.table.lock().unwrap_or_else(|e| e.into_inner());
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cmd(UpdateKind::OnlyIfNotSet)
                .with_environ(UpdateKind::OnlyIfNotSet)
                .with_user(UpdateKind::OnlyIfNotSet),
        );
        // only the processes of this user (tech design 4.2)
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
                    .map(|s| s.to_string_lossy().into_owned())
                    .collect(),
                environ: only_prefix(p.environ()),
            })
            .collect()
    }

    fn free_space(&self, path: &Path) -> Option<u64> {
        SysinfoFreeSpace.free_on(path).map(|(free, _)| free)
    }

    fn engine_wine(&self) -> Option<PathBuf> {
        engines::locate(&self.paths, Some(engines::SIKARUGIR)).ok()
    }

    fn fetch_engine(&self, log: &dyn Fn(&str), cancel: &AtomicBool) -> Result<PathBuf, String> {
        engines::locate_or_fetch_stoppable(&self.paths, Some(engines::SIKARUGIR), log, Some(cancel))
    }

    fn machine(&self) -> (bool, bool) {
        static MACHINE: OnceLock<(bool, bool)> = OnceLock::new();
        *MACHINE.get_or_init(|| (machine::graphics().apple_silicon, machine::translated()))
    }

    fn make_prefix(
        &self,
        wine: &Path,
        prefix: &Path,
        env: &[(String, String)],
        log: &dyn Fn(&str),
    ) -> Result<(), String> {
        wine_installer::make_prefix_at(&self.paths, wine, prefix, env, log)
    }

    fn fetch(&self, url: &str, max: u64, cancel: &AtomicBool) -> Result<Vec<u8>, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_recv_response(Some(Duration::from_secs(60)))
            .timeout_global(Some(Duration::from_secs(600)))
            .build()
            .into();
        let mut resp = agent
            .get(url)
            .call()
            .map_err(|e| format!("download failed: {e}"))?;
        read_capped(&mut resp.body_mut().as_reader(), max, cancel)
    }

    fn run(
        &self,
        cmd: &Built,
        limit: Duration,
        log: &Path,
        stop: Option<(&AtomicBool, &Built)>,
    ) -> Result<(), String> {
        let mut child = start(cmd, log)?;
        let started = Instant::now();
        loop {
            if let Some((_, kill)) = stop.filter(|(f, _)| f.load(Ordering::SeqCst)) {
                // Stop: the Steam prefix's server ends every Wine process of the prefix, then the
                // child is waited for, 2 s at most (tech design 3.1)
                let _ = self.run(kill, Duration::from_secs(2), log, None);
                let until = Instant::now() + Duration::from_secs(2);
                while child.try_wait().ok().flatten().is_none() && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(50));
                }
                if child.try_wait().ok().flatten().is_none() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                return Err(engines::CANCELLED.into());
            }
            match child.try_wait().map_err(|e| e.to_string())? {
                Some(status) if status.success() => return Ok(()),
                Some(status) => return Err(format!("it ended with {status}")),
                None if started.elapsed() >= limit => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("it did not end in {} s", limit.as_secs()));
                }
                None => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }

    fn spawn(&self, cmd: &Built, log: &Path) -> Result<(), String> {
        let mut child = start(cmd, log)?;
        // reaped when it ends, so no zombie stays behind
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }
}
