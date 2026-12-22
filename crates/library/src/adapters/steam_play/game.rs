//! The game started through Steam, followed by its own processes (tech design 6.3). `poll` looks
//! at the processes at most every `follow_probe` (the watcher's 100 ms loop costs nothing between
//! two looks); `ran_for` is the game's own time; `stop` ends the game's PIDs only: SIGTERM, then
//! SIGKILL to those still there after `stop_grace`. Steam and its wineserver are never touched.

use super::matching::{classify, Drives, Kind, ProcInfo, Tie};
use super::tied;
use super::PlaySys;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use vuretro_core::ports::{Exit, GameProcess};
use vuretro_core::steam_play::{Clock, Follow, PlayLimits};

pub struct SteamGameProcess {
    sys: Arc<dyn PlaySys>,
    tie: Arc<Tie>,
    clock: Arc<dyn Clock>,
    prefix: PathBuf,
    install_dir: PathBuf,
    drives: Drives,
    follow: Follow,
    stop_grace: Duration,
    ended: bool,
    /// How many follow probes were taken and the longest one (for the `steam.log` line, ADR-011).
    probes: u32,
    slowest: Duration,
}

impl SteamGameProcess {
    /// The game whose processes run under `install_dir`, first seen at `first_seen` (clock time).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sys: Arc<dyn PlaySys>,
        tie: Arc<Tie>,
        clock: Arc<dyn Clock>,
        prefix: PathBuf,
        install_dir: PathBuf,
        first_seen: Duration,
        limits: &PlayLimits,
    ) -> SteamGameProcess {
        SteamGameProcess {
            drives: Drives::c_only(&prefix),
            sys,
            tie,
            clock,
            prefix,
            install_dir,
            follow: Follow::new(first_seen, limits),
            stop_grace: limits.stop_grace,
            ended: false,
            probes: 0,
            slowest: Duration::ZERO,
        }
    }

    /// With the prefix's drive letters (a library on another drive).
    pub fn with_drives(mut self, drives: Drives) -> SteamGameProcess {
        self.drives = drives;
        self
    }

    fn timed(&mut self, took: Duration) {
        self.probes += 1;
        self.slowest = self.slowest.max(took);
        if self.probes == 1 {
            self.sys.note(&format!(
                "Play: the first process probe took {} ms",
                took.as_millis()
            ));
        }
    }

    /// The probe cost for R-3 (tech design 9): numbers only, no path and no value.
    fn note_probes(&self) {
        self.sys.note(&format!(
            "Play: {} process probes, the slowest took {} ms",
            self.probes,
            self.slowest.as_millis()
        ));
        let r = self.tie.region_stats();
        self.sys.note(&format!(
            "Play: region pass on {} processes: {} tied, {} over the call bound, {} over the time bound, {} not tied",
            r.walks, r.hits, r.call_bound, r.time_bound, r.failed
        ));
    }

    /// The PIDs of the game's processes now.
    fn game_pids(&self) -> Vec<u32> {
        self.game_pids_in(&self.sys.processes(), true)
    }

    /// Those of `procs` that are the game's (re-tied and re-classified); `full`: the whole list.
    fn game_pids_in(&self, procs: &[ProcInfo], full: bool) -> Vec<u32> {
        tied(self.sys.as_ref(), &self.tie, &self.prefix, procs, full)
            .into_iter()
            .filter(|p| classify(p, &self.drives, Some(&self.install_dir)) == Kind::Game)
            .map(|p| p.pid)
            .collect()
    }
}

impl GameProcess for SteamGameProcess {
    fn poll(&mut self) -> Result<Option<Exit>, String> {
        let now = self.clock.now();
        if !self.ended && self.follow.due(now) {
            let at = std::time::Instant::now();
            let seen = !self.game_pids().is_empty();
            self.timed(at.elapsed());
            self.ended = self.follow.observe(now, seen);
            if self.ended {
                self.note_probes();
            }
        }
        Ok(self.ended.then(|| Exit {
            success: true,
            code: None,
            detail: String::new(),
        }))
    }

    fn wait(&mut self) {}

    fn stop(&mut self) {
        // by PID only, and only the processes under the game's folder: Steam keeps running
        let pids = self.game_pids();
        for &pid in &pids {
            self.sys.signal(pid, false);
        }
        let from = self.clock.now();
        let mut left = pids;
        // during the grace only the signalled PIDs are looked at, not every process (S1)
        while !left.is_empty() && self.clock.now().saturating_sub(from) < self.stop_grace {
            self.clock.sleep(Duration::from_millis(100));
            left = self.game_pids_in(&self.sys.processes_of(&left), false);
        }
        // looked at again just before (still the game's): a PID that went away, or that now runs
        // something else, is never signalled a second time
        let still = if left.is_empty() {
            left
        } else {
            self.game_pids_in(&self.sys.processes_of(&left), false)
        };
        for pid in still {
            self.sys.signal(pid, true);
        }
        self.follow.stopped();
        // the game seen gone now ends it at this probe (its time runs to here, D4)
        let now = self.clock.now();
        let seen = !self.game_pids().is_empty();
        self.ended = self.follow.observe(now, seen);
        if self.ended {
            self.note_probes();
        }
    }

    fn ran_for(&self) -> Option<Duration> {
        Some(self.follow.ran_for())
    }
}
