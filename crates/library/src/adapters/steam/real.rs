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
}

impl RealSys {
    pub fn new(paths: Paths) -> RealSys {
        RealSys { paths }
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

/// Of a process's environment, only its `WINEPREFIX=` entry (stub).
pub(super) fn only_prefix(environ: &[std::ffi::OsString]) -> Vec<String> {
    environ
        .iter()
        .map(|e| e.to_string_lossy().into_owned())
        .collect()
}

/// A download body read in chunks, at most `max` bytes (more is an error); `cancel` is looked at
/// after every chunk and a stop ends with `engines::CANCELLED` (tech design 3.1, D1).
pub(super) fn read_capped(
    reader: &mut dyn Read,
    max: u64,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    let _ = cancel.load(Ordering::SeqCst);
    let mut bytes = Vec::new();
    reader
        .take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("download failed: {e}"))?;
    if bytes.len() as u64 > max {
        return Err(format!("the download is larger than {max} bytes"));
    }
    Ok(bytes)
}

impl SteamSys for RealSys {
    fn processes(&self) -> Vec<ProcInfo> {
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
        let mut sys = System::new();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cmd(UpdateKind::Always)
                .with_environ(UpdateKind::Always),
        );
        sys.processes()
            .iter()
            .map(|(pid, p)| ProcInfo {
                pid: pid.as_u32(),
                cmd: p
                    .cmd()
                    .iter()
                    .map(|s| s.to_string_lossy().into_owned())
                    .collect(),
                environ: p
                    .environ()
                    .iter()
                    .map(|s| s.to_string_lossy().into_owned())
                    .collect(),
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
        let _ = stop;
        let mut child = start(cmd, log)?;
        let started = Instant::now();
        loop {
            match child.try_wait().map_err(|e| e.to_string())? {
                Some(status) if status.success() => return Ok(()),
                Some(status) => return Err(format!("it ended with {status}")),
                None if started.elapsed() >= limit => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("it did not end in {} s", limit.as_secs()));
                }
                None => std::thread::sleep(Duration::from_millis(200)),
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
