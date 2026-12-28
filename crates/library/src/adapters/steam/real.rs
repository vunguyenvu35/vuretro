//! The real machine: processes (sysinfo), free space, the engine, Wine, the network, and for
//! Play the tie to the prefix (`tie_macos`), signals by PID and the in-memory `reg query`.
//! Never used by the tests (they give the adapter a fake `SteamSys`), but for `run_query` with a
//! stub program.

use super::super::{engines, machine, wine_installer};
use super::matching::{look, ArgvRecheck, ProcTable, ServerDir, WalkStep};
use super::{engine_copy, Built, ChildNow, EngineChoice, ProcInfo, Spawned, SteamSys};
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
    /// One process table, kept between probes (TD 9, seam 5): a live process's command line and
    /// owner are read once (`OnlyIfNotSet`); no environment is ever read (ADR-011). A PID whose
    /// start time changed is another process: `sysinfo` makes its entry anew (so its command line
    /// is read again), and the tie's verdict is keyed by the start time too.
    table: std::sync::Mutex<sysinfo::System>,
    /// The young processes whose command line is read again at the next look.
    recheck: std::sync::Mutex<ArgvRecheck>,
    /// `VURETRO_STEAM_ENGINE=stock` (support only; STEAM-TRAY-1): read once, at start.
    steam_engine_stock: bool,
}

impl RealSys {
    pub fn new(paths: Paths) -> RealSys {
        RealSys {
            paths,
            table: std::sync::Mutex::new(sysinfo::System::new()),
            recheck: std::sync::Mutex::new(ArgvRecheck::default()),
            steam_engine_stock: engine_copy::stock_forced(
                std::env::var(engine_copy::OVERRIDE_VAR).ok().as_deref(),
            ),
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

/// What a look at the processes reads: the command line and the owner once per process, never
/// the environment (ADR-011, TD 9).
pub(super) fn refresh_kind() -> sysinfo::ProcessRefreshKind {
    use sysinfo::{ProcessRefreshKind, UpdateKind};
    ProcessRefreshKind::nothing()
        .with_cmd(UpdateKind::OnlyIfNotSet)
        .with_user(UpdateKind::OnlyIfNotSet)
}

/// Whether a process of user `user` is kept, for the app's user `me`: only the same user, and none
/// when the app's own user cannot be read (fail closed; TA conformance slice 3, M3).
pub(super) fn keep_user<U: PartialEq>(me: Option<&U>, user: Option<&U>) -> bool {
    me.is_some() && user == me
}

/// sysinfo's table as a look reads it: only this user's processes are listed.
struct Table<'a>(&'a mut sysinfo::System);

impl ProcTable for Table<'_> {
    fn refresh_all(&mut self) {
        self.0
            .refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, refresh_kind());
    }
    fn reread(&mut self, pids: &[u32]) {
        let some: Vec<sysinfo::Pid> = pids.iter().map(|p| sysinfo::Pid::from_u32(*p)).collect();
        let again = refresh_kind().with_cmd(sysinfo::UpdateKind::Always);
        self.0
            .refresh_processes_specifics(sysinfo::ProcessesToUpdate::Some(&some), false, again);
    }
    fn list(&self) -> Vec<ProcInfo> {
        let sys = &*self.0;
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
                    .map(|s| s.to_string_lossy().into_owned())
                    .collect(),
                start_time: p.start_time(),
            })
            .collect()
    }
}

impl RealSys {
    /// Every process of this user, from the one table; a young process whose command line said
    /// nothing yet is read again (TA r9 test result ruling 4).
    fn read_all(&self) -> Vec<ProcInfo> {
        let mut sys = self.table.lock().unwrap_or_else(|e| e.into_inner());
        let mut recheck = self.recheck.lock().unwrap_or_else(|e| e.into_inner());
        look(&mut Table(&mut sys), &mut recheck, self.now_secs())
    }

    /// The processes of this user in `pids` (and the app's own, for its user), from the one table.
    fn read_some(&self, pids: &[sysinfo::Pid]) -> Vec<ProcInfo> {
        let mut sys = self.table.lock().unwrap_or_else(|e| e.into_inner());
        sys.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(pids),
            true,
            refresh_kind(),
        );
        Table(&mut sys).list()
    }
}

/// Run `cmd` and give its standard output, read into memory only (a pipe, never a file), at most
/// `limit` for the command and its output together; its errors are added to `log`. A command
/// that hangs is ended (DEF-STEAM3-05: a child left holding the pipe cannot stretch the bound).
pub(super) fn run_query(cmd: &Built, limit: Duration, log: &Path) -> Result<String, String> {
    let err = log_file(log)?;
    let mut child = cmd
        .command()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(err)
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut out = child.stdout.take().ok_or("no output pipe")?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = out.read(&mut buf) {
            if n == 0 || bytes.len() > 64 * 1024 {
                break;
            }
            bytes.extend_from_slice(&buf[..n]);
        }
        let _ = tx.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    let deadline = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("it did not end in {} s", limit.as_secs()));
            }
        }
    };
    let left = deadline.saturating_duration_since(Instant::now());
    let text = rx
        .recv_timeout(left)
        .map_err(|_| format!("its output did not end in {} s", limit.as_secs()))?;
    if status.success() {
        Ok(text)
    } else {
        Err(format!("it ended with {status}"))
    }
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

/// A child started by `spawn`, followed by `try_wait` (which reaps it once it ended).
struct RealChild(std::process::Child);

impl Spawned for RealChild {
    fn pid(&self) -> u32 {
        self.0.id()
    }
    fn try_wait(&mut self) -> ChildNow {
        match self.0.try_wait() {
            Ok(None) => ChildNow::Running,
            Ok(Some(status)) => ChildNow::Exited(status.code()),
            // it cannot be asked: taken as ended (fail closed)
            Err(_) => ChildNow::Exited(None),
        }
    }
    fn detach(self: Box<Self>) {
        let mut child = self.0;
        // reaped when it ends, so no zombie stays behind
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

impl SteamSys for RealSys {
    fn processes(&self) -> Vec<ProcInfo> {
        // only the processes of this user (tech design 4.2)
        self.read_all()
    }

    fn free_space(&self, path: &Path) -> Option<u64> {
        SysinfoFreeSpace.free_on(path).map(|(free, _)| free)
    }

    fn engine_wine(&self) -> Option<PathBuf> {
        engines::locate(&self.paths, Some(engines::SIKARUGIR)).ok()
    }

    fn steam_engine_ensure(&self, stock: &Path, prune: bool) -> EngineChoice {
        engine_copy::ensure(
            &self.paths,
            stock,
            engines::STEAM_WINEMAC.as_ref(),
            engines::PATCHED_WINEMAC,
            engine_copy::clonefile,
            self.steam_engine_stock,
            prune,
        )
    }

    fn steam_engine_look(&self, stock: &Path) -> EngineChoice {
        engine_copy::look(
            &self.paths,
            stock,
            engines::STEAM_WINEMAC.as_ref(),
            self.steam_engine_stock,
        )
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

    fn spawn(&self, cmd: &Built, log: &Path) -> Result<Box<dyn Spawned>, String> {
        Ok(Box::new(RealChild(start(cmd, log)?)))
    }

    fn query(&self, cmd: &Built, limit: Duration, log: &Path) -> Result<String, String> {
        run_query(cmd, limit, log)
    }

    fn server_dir(&self, prefix: &Path) -> Option<ServerDir> {
        super::tie_macos::server_dir(prefix)
    }

    fn descriptor_paths(&self, pid: u32) -> Option<Vec<PathBuf>> {
        super::tie_macos::descriptor_paths(pid)
    }

    fn region_walk(
        &self,
        pid: u32,
        from: u64,
        max_calls: u32,
        budget: Duration,
        hit: &dyn Fn(&Path) -> bool,
    ) -> WalkStep {
        super::tie_macos::region_paths(pid, from, max_calls, budget, hit)
    }

    fn alive(&self, pid: u32, start_time: u64) -> bool {
        super::tie_macos::alive(pid, start_time)
    }

    fn processes_of(&self, pids: &[u32]) -> Vec<ProcInfo> {
        let mut some: Vec<sysinfo::Pid> = pids.iter().map(|p| sysinfo::Pid::from_u32(*p)).collect();
        // the app's own process too: its user is the one kept
        some.extend(sysinfo::get_current_pid().ok());
        self.read_some(&some)
            .into_iter()
            .filter(|p| pids.contains(&p.pid))
            .collect()
    }

    fn drive_links(&self, prefix: &Path) -> Vec<(char, PathBuf)> {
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

    fn windows(&self) -> Option<Vec<super::MacWindow>> {
        super::window_macos::windows()
    }

    fn in_dock(&self, pid: u32) -> bool {
        super::window_macos::in_dock(pid)
    }

    fn signal_if(&self, pid: u32, start_time: u64, kill: bool) -> bool {
        super::tie_macos::signal_if(pid, start_time, kill)
    }

    fn signal(&self, pid: u32, kill: bool) {
        use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System};
        // a fresh look at this PID alone: the caller has just checked it is still the game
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
}
