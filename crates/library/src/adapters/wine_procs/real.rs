//! The processes of the real machine: the one process table (sysinfo) with its reads, the tie to a
//! prefix (`tie_macos`) and signals by PID. No environment is ever read (ADR-011).

use super::matching::{look, ArgvRecheck, ProcTable, Rule};
use super::windows_macos::{self, MacWindow};
use super::{tie_macos, ProcInfo, ProcSys, ServerDir, WalkStep};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct RealProcs {
    /// One process table, kept between probes (TD 9, seam 5): a live process's command line and
    /// owner are read once (`OnlyIfNotSet`); no environment is ever read (ADR-011). A PID whose
    /// start time changed is another process: `sysinfo` makes its entry anew (so its command line
    /// is read again), and the tie's verdict is keyed by the start time too.
    table: std::sync::Mutex<sysinfo::System>,
    /// The young processes whose command line is read again at the next look.
    recheck: std::sync::Mutex<ArgvRecheck>,
    rule: Rule,
    /// For games: which processes run under the short name of a Wine loader. Read when a process is
    /// first seen, and again whenever its arguments are.
    loaders: std::sync::Mutex<Loaders>,
}

/// By PID and start time.
type Loaders = HashMap<(u32, u64), bool>;

impl RealProcs {
    pub fn new(rule: Rule) -> RealProcs {
        RealProcs {
            table: std::sync::Mutex::new(sysinfo::System::new()),
            recheck: std::sync::Mutex::new(ArgvRecheck::new(rule)),
            rule,
            loaders: Default::default(),
        }
    }
}

/// What a look at the processes reads: the command line and the owner once per process, never
/// the environment (ADR-011, TD 9).
pub(in crate::adapters) fn refresh_kind() -> sysinfo::ProcessRefreshKind {
    use sysinfo::{ProcessRefreshKind, UpdateKind};
    ProcessRefreshKind::nothing()
        .with_cmd(UpdateKind::OnlyIfNotSet)
        .with_user(UpdateKind::OnlyIfNotSet)
}

/// Whether a process of user `user` is kept, for the app's user `me`: only the same user, and none
/// when the app's own user cannot be read (fail closed; TA conformance slice 3, M3).
pub(in crate::adapters) fn keep_user<U: PartialEq>(me: Option<&U>, user: Option<&U>) -> bool {
    me.is_some() && user == me
}

/// sysinfo's table as a look reads it: only this user's processes are listed.
struct Table<'a> {
    sys: &'a mut sysinfo::System,
    /// `None` under Steam's rule: no short name is read.
    loaders: Option<&'a mut Loaders>,
}

impl Table<'_> {
    /// This user's processes.
    fn kept(&self) -> impl Iterator<Item = (u32, &sysinfo::Process)> {
        let me = sysinfo::get_current_pid()
            .ok()
            .and_then(|pid| self.sys.process(pid))
            .and_then(|p| p.user_id().cloned());
        self.sys
            .processes()
            .iter()
            .filter(move |(_, p)| keep_user(me.as_ref(), p.user_id()))
            .map(|(pid, p)| (pid.as_u32(), p))
    }

    /// Read the short names of the processes not known yet, and drop those that are gone.
    fn read_names(&mut self) {
        if self.loaders.is_none() {
            return;
        }
        let kept: HashSet<_> = self.kept().map(|(pid, p)| (pid, p.start_time())).collect();
        if let Some(known) = self.loaders.as_mut() {
            known.retain(|key, _| kept.contains(key));
            for (pid, start) in kept {
                known
                    .entry((pid, start))
                    .or_insert_with(|| tie_macos::is_loader(pid, start));
            }
        }
    }

    /// The short names of `pids` are read anew by the next `read_names`.
    fn forget_names(&mut self, pids: &[u32]) {
        if let Some(known) = self.loaders.as_mut() {
            known.retain(|(pid, _), _| !pids.contains(pid));
        }
    }
}

impl ProcTable for Table<'_> {
    fn refresh_all(&mut self) {
        self.sys
            .refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, refresh_kind());
        self.read_names();
    }
    fn reread(&mut self, pids: &[u32]) {
        let some: Vec<sysinfo::Pid> = pids.iter().map(|p| sysinfo::Pid::from_u32(*p)).collect();
        let again = refresh_kind().with_cmd(sysinfo::UpdateKind::Always);
        self.sys
            .refresh_processes_specifics(sysinfo::ProcessesToUpdate::Some(&some), false, again);
        self.forget_names(pids);
    }
    fn list(&self) -> Vec<ProcInfo> {
        self.kept()
            .map(|(pid, p)| ProcInfo {
                pid,
                cmd: p
                    .cmd()
                    .iter()
                    .map(|s| s.to_string_lossy().into_owned())
                    .collect(),
                start_time: p.start_time(),
                wine: self
                    .loaders
                    .as_ref()
                    .is_some_and(|known| known.get(&(pid, p.start_time())) == Some(&true)),
            })
            .collect()
    }
}

impl RealProcs {
    /// Every process of this user, from the one table; a young process whose command line said
    /// nothing yet is read again (TA r9 test result ruling 4).
    fn read_all(&self) -> Vec<ProcInfo> {
        let mut sys = self.table.lock().unwrap_or_else(|e| e.into_inner());
        let mut recheck = self.recheck.lock().unwrap_or_else(|e| e.into_inner());
        let mut loaders = self.loaders.lock().unwrap_or_else(|e| e.into_inner());
        look(
            &mut self.table_of(&mut sys, &mut loaders),
            &mut recheck,
            self.now_secs(),
        )
    }

    fn table_of<'a>(&self, sys: &'a mut sysinfo::System, loaders: &'a mut Loaders) -> Table<'a> {
        Table {
            sys,
            loaders: (self.rule == Rule::Games).then_some(loaders),
        }
    }

    /// The processes of this user in `pids` (and the app's own, for its user), from the one table.
    fn read_some(&self, pids: &[sysinfo::Pid]) -> Vec<ProcInfo> {
        let mut sys = self.table.lock().unwrap_or_else(|e| e.into_inner());
        sys.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(pids),
            true,
            match self.rule {
                Rule::Steam => refresh_kind(),
                Rule::Games => refresh_kind().with_cmd(sysinfo::UpdateKind::Always),
            },
        );
        let mut loaders = self.loaders.lock().unwrap_or_else(|e| e.into_inner());
        let mut table = self.table_of(&mut sys, &mut loaders);
        if self.rule == Rule::Games {
            let pids: Vec<u32> = pids.iter().map(|p| p.as_u32()).collect();
            table.forget_names(&pids);
            table.read_names();
            let mut recheck = self.recheck.lock().unwrap_or_else(|e| e.into_inner());
            recheck.add(&table.list(), self.now_secs());
        }
        table.list()
    }
}

impl ProcSys for RealProcs {
    fn processes(&self) -> Vec<ProcInfo> {
        // only the processes of this user (tech design 4.2)
        self.read_all()
    }

    fn server_dir(&self, prefix: &Path) -> Option<ServerDir> {
        tie_macos::server_dir(prefix)
    }

    fn descriptor_paths(&self, pid: u32) -> Option<Vec<PathBuf>> {
        tie_macos::descriptor_paths(pid)
    }

    fn region_walk(
        &self,
        pid: u32,
        from: u64,
        max_calls: u32,
        budget: Duration,
        hit: &dyn Fn(&Path) -> bool,
    ) -> WalkStep {
        tie_macos::region_paths(pid, from, max_calls, budget, hit)
    }

    fn alive(&self, pid: u32, start_time: u64) -> bool {
        tie_macos::alive(pid, start_time)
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

    fn cpu_time(&self, pid: u32, start_time: u64) -> Option<Duration> {
        tie_macos::cpu_time(pid, start_time)
    }

    fn mac_windows(&self) -> Option<Vec<MacWindow>> {
        windows_macos::windows()
    }

    fn signal_if(&self, pid: u32, start_time: u64, kill: bool) -> bool {
        tie_macos::signal_if(pid, start_time, kill)
    }
}
