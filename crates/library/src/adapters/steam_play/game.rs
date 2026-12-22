//! The game started through Steam, followed by its own processes (tech design 6.3). `poll` looks
//! at the processes at most every `follow_probe` (the watcher's 100 ms loop costs nothing between
//! two looks); `ran_for` is the game's own time; `stop` ends the game's PIDs only: SIGTERM, then
//! SIGKILL to those still there after `stop_grace`. Steam and its wineserver are never touched.

use super::matching::{classify_in, Drives, Kind, ProcInfo, ProcessMatch};
use super::PlaySys;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use vuretro_core::ports::{Exit, GameProcess};
use vuretro_core::steam_play::{Clock, Follow, PlayLimits};

pub struct SteamGameProcess {
    sys: Arc<dyn PlaySys>,
    matcher: Arc<dyn ProcessMatch>,
    clock: Arc<dyn Clock>,
    prefix: PathBuf,
    install_dir: PathBuf,
    drives: Drives,
    follow: Follow,
    stop_grace: Duration,
    ended: bool,
}

impl SteamGameProcess {
    /// The game whose processes run under `install_dir`, first seen at `first_seen` (clock time).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sys: Arc<dyn PlaySys>,
        matcher: Arc<dyn ProcessMatch>,
        clock: Arc<dyn Clock>,
        prefix: PathBuf,
        install_dir: PathBuf,
        first_seen: Duration,
        limits: &PlayLimits,
    ) -> SteamGameProcess {
        SteamGameProcess {
            drives: Drives::c_only(&prefix),
            sys,
            matcher,
            clock,
            prefix,
            install_dir,
            follow: Follow::new(first_seen, limits),
            stop_grace: limits.stop_grace,
            ended: false,
        }
    }

    /// With the prefix's drive letters (a library on another drive).
    pub fn with_drives(mut self, drives: Drives) -> SteamGameProcess {
        self.drives = drives;
        self
    }

    /// The PIDs of the game's processes now.
    fn game_pids(&self) -> Vec<u32> {
        self.game_pids_in(&self.sys.processes())
    }

    /// Those of `procs` that are the game's.
    fn game_pids_in(&self, procs: &[ProcInfo]) -> Vec<u32> {
        self.matcher
            .of_prefix(procs, &self.prefix)
            .into_iter()
            .filter(|p| {
                classify_in(p, &self.prefix, &self.drives, Some(&self.install_dir)) == Kind::Game
            })
            .map(|p| p.pid)
            .collect()
    }
}

impl GameProcess for SteamGameProcess {
    fn poll(&mut self) -> Result<Option<Exit>, String> {
        let now = self.clock.now();
        if !self.ended && self.follow.due(now) {
            let seen = !self.game_pids().is_empty();
            self.ended = self.follow.observe(now, seen);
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
            left = self.game_pids_in(&self.sys.processes_of(&left));
        }
        // looked at again just before (still the game's): a PID that went away, or that now runs
        // something else, is never signalled a second time
        let still = if left.is_empty() {
            left
        } else {
            self.game_pids_in(&self.sys.processes_of(&left))
        };
        for pid in still {
            self.sys.signal(pid, true);
        }
        self.follow.stopped();
        // the game seen gone now ends it at this probe (its time runs to here, D4)
        let now = self.clock.now();
        let seen = !self.game_pids().is_empty();
        self.ended = self.follow.observe(now, seen);
    }

    fn ran_for(&self) -> Option<Duration> {
        Some(self.follow.ran_for())
    }
}
