//! The game started through Steam, followed by its own processes (tech design 6.3). `poll` looks
//! at the processes at most every `follow_probe` (the watcher's 100 ms loop costs nothing between
//! two looks); `ran_for` is the game's own time; `stop` ends the game's PIDs only: SIGTERM, then
//! SIGKILL to those still there after `stop_grace`. Steam and its wineserver are never touched.

use super::matching::{classify, Kind, ProcessMatch};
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

    /// The PIDs of the game's processes now.
    fn game_pids(&self) -> Vec<u32> {
        let _ = (
            Kind::Game,
            classify,
            &self.sys,
            &self.matcher,
            &self.prefix,
            &self.install_dir,
        );
        todo!()
    }
}

impl GameProcess for SteamGameProcess {
    fn poll(&mut self) -> Result<Option<Exit>, String> {
        let _ = (self.game_pids(), &self.clock, self.ended);
        todo!()
    }

    fn wait(&mut self) {}

    fn stop(&mut self) {
        let _ = self.stop_grace;
        todo!()
    }

    fn ran_for(&self) -> Option<Duration> {
        todo!()
    }
}
