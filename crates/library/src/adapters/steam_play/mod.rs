//! Play through Steam (STEAM-1 slice 3; ADR-010 F1; tech design 4.2, 6.2, 6.3): the machine side
//! of `vuretro_core::steam_play`. Which processes belong to the Steam prefix (a strategy, so the
//! G-1 B2 fallback can be switched in), which of them is Steam and which is the game, whether
//! someone is signed in (`ActiveUser`, compared with 0 in memory and dropped), and the game's
//! process as a `GameProcess` that Stop ends by its PIDs only (never `wineserver -k`).
//!
//! Everything that touches the machine goes through `PlaySys`, so the rest is tested with fakes:
//! no test starts Wine or Steam. No Steam credential or log file is opened here.

mod game;
mod matching;
mod real;
mod registry;
#[cfg(test)]
mod tests;

pub use game::SteamGameProcess;
pub use matching::{classify, EnvPrefix, Kind, ProcInfo, ProcessMatch, ServerCommandLine};
pub use real::RealPlaySys;
pub use registry::parse_active_user;

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use vuretro_core::paths::Paths;
use vuretro_core::ports::GameProcess;
use vuretro_core::steam_play::{
    Clock, IssueKind, LaunchOps, PlayGame, PlayLimits, SteamIssue, SteamPlayHost, SystemClock,
};

/// What Play needs from the machine. The real one is `RealPlaySys`.
pub trait PlaySys: Send + Sync {
    /// The processes of this user.
    fn processes(&self) -> Vec<ProcInfo>;
    /// Start `steam.exe -silent` in the Steam prefix (not waited for).
    fn start_steam(&self) -> Result<(), String>;
    /// Run `steam.exe -applaunch <app_id>` (the hand-off process, bounded).
    fn applaunch(&self, app_id: u32) -> Result<(), String>;
    /// The output of `reg query HKCU\Software\Valve\Steam\ActiveProcess /v ActiveUser` (bounded
    /// 5 s); `None` when it failed. Only `parse_active_user` reads it; it is never logged.
    fn active_user(&self) -> Option<String>;
    /// Send SIGTERM (`kill` false) or SIGKILL (`kill` true) to one process, by its PID.
    fn signal(&self, pid: u32, kill: bool);
    /// Add a line to `steam.log` (the app's own lines; never a value read from Steam).
    fn note(&self, line: &str);
}

/// Where Steam's games and data are known from (slices 1 and 2). SEAM: implemented by slice 1's
/// `SteamAdapter` (set up or not, from `state.json` and the probe) and slice 2's manifests.
pub trait PlaySource: Send + Sync {
    /// `Ok` when Steam is set up and not being set up.
    fn can_play(&self) -> Result<(), SteamIssue>;
    /// The installed game with this app ID.
    fn game(&self, app_id: u32) -> Option<PlayGame>;
}

/// The source of a build where slices 1 and 2 are not merged yet: Steam is never set up.
pub struct PendingSource;

impl PlaySource for PendingSource {
    fn can_play(&self) -> Result<(), SteamIssue> {
        Err(SteamIssue::new(IssueKind::NotSetUp))
    }
    fn game(&self, _app_id: u32) -> Option<PlayGame> {
        None
    }
}

/// The Steam prefix of a data folder (SEAM: slice 1's `command::prefix_of`).
pub fn prefix_of(paths: &Paths) -> PathBuf {
    paths.native_dir().join("steam").join("prefix")
}

/// One launch's view of the machine, for `wait_and_launch`.
pub struct MachineOps<'a> {
    pub sys: &'a dyn PlaySys,
    pub matcher: &'a dyn ProcessMatch,
    pub prefix: &'a Path,
    pub install_dir: &'a Path,
}

impl MachineOps<'_> {
    fn kinds(&self) -> Vec<(u32, Kind)> {
        let _ = (self.sys, self.matcher, self.prefix, self.install_dir);
        todo!()
    }
}

impl LaunchOps for MachineOps<'_> {
    fn steam_running(&self) -> bool {
        let _ = self.kinds();
        todo!()
    }
    fn signed_in(&self) -> Option<bool> {
        todo!()
    }
    fn start_steam(&self) -> Result<(), String> {
        todo!()
    }
    fn applaunch(&self, app_id: u32) -> Result<(), String> {
        let _ = app_id;
        todo!()
    }
    fn game_running(&self) -> bool {
        todo!()
    }
}

/// Play through the Steam of this Mac.
pub struct SteamPlayAdapter {
    paths: Paths,
    sys: Arc<dyn PlaySys>,
    source: Box<dyn PlaySource>,
    matcher: Arc<dyn ProcessMatch>,
    clock: Arc<dyn Clock>,
    limits: PlayLimits,
}

impl SteamPlayAdapter {
    /// The real one: the processes of this Mac, the real clock, the limits of the tech design and
    /// the primary process match (`WINEPREFIX` in the environment).
    pub fn new(paths: Paths, source: Box<dyn PlaySource>) -> SteamPlayAdapter {
        let sys = Arc::new(RealPlaySys::new(paths.clone()));
        SteamPlayAdapter::with_sys(paths, sys, source)
    }

    /// With another machine (tests).
    pub fn with_sys(
        paths: Paths,
        sys: Arc<dyn PlaySys>,
        source: Box<dyn PlaySource>,
    ) -> SteamPlayAdapter {
        SteamPlayAdapter {
            paths,
            sys,
            source,
            matcher: Arc::new(EnvPrefix),
            clock: Arc::new(SystemClock::new()),
            limits: PlayLimits::default(),
        }
    }

    /// Another way to tell the Steam prefix's processes (the G-1 B2 fallback).
    pub fn with_matcher(mut self, matcher: Arc<dyn ProcessMatch>) -> SteamPlayAdapter {
        self.matcher = matcher;
        self
    }

    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> SteamPlayAdapter {
        self.clock = clock;
        self
    }

    pub fn with_limits(mut self, limits: PlayLimits) -> SteamPlayAdapter {
        self.limits = limits;
        self
    }

    /// `<data>/logs/steam.log`.
    pub fn steam_log(&self) -> PathBuf {
        self.paths.logs_dir().join("steam.log")
    }
}

impl SteamPlayHost for SteamPlayAdapter {
    fn can_play(&self) -> Result<(), SteamIssue> {
        self.source.can_play()
    }

    fn game(&self, app_id: u32) -> Option<PlayGame> {
        self.source.game(app_id)
    }

    fn launch(
        &self,
        game: &PlayGame,
        stop: &AtomicBool,
        log: &dyn Fn(&str),
    ) -> Result<Box<dyn GameProcess>, SteamIssue> {
        let _ = (game, stop, log, &self.clock, &self.limits, &self.matcher);
        todo!()
    }
}
