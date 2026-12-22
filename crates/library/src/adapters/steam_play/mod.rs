//! Play through Steam (STEAM-1 slice 3; ADR-010 F1, ADR-011; tech design 4.2, 6.2, 6.3): the
//! machine side of `vuretro_core::steam_play`. Which processes belong to the Steam prefix (those
//! holding its Wine server directory open), which of them is Steam and which is the game, whether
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
#[cfg(target_os = "macos")]
mod tie_macos;

pub use game::SteamGameProcess;
pub use matching::{
    classify, is_candidate, program_of, Drives, Kind, ProcInfo, RegionStats, ServerDir, Tie,
    WalkEnd, REGION_MAX_CALLS, REGION_MAX_TIME,
};
pub use real::RealPlaySys;
pub use registry::parse_active_user;

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use vuretro_core::paths::Paths;
use vuretro_core::ports::GameProcess;
use vuretro_core::steam_play::{
    wait_and_launch, Clock, IssueKind, LaunchOps, PlayGame, PlayLimits, SteamIssue, SteamPlayHost,
    SystemClock,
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
    /// The prefix's Wine server directory, from `stat` of the prefix and this user's ID; worked
    /// out at each probe (the prefix may have been made again). `None`: it cannot be read.
    fn server_dir(&self, _prefix: &Path) -> Option<ServerDir> {
        None
    }
    /// The paths of the files a process holds open; `None` when they cannot be read. Paths
    /// only: no file is opened, no content read.
    fn descriptor_paths(&self, _pid: u32) -> Option<Vec<PathBuf>> {
        None
    }
    /// Walk a process's file-backed memory regions until `hit` is true for one's path, within
    /// `REGION_MAX_CALLS` calls and `REGION_MAX_TIME` (the region pass). Paths only.
    fn region_walk(&self, _pid: u32, _hit: &dyn Fn(&Path) -> bool) -> WalkEnd {
        WalkEnd::Failed
    }
    /// Now, in seconds since the epoch (the clock of process start times).
    fn now_secs(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
    /// Those of `pids` that still run, as they are now (a look at these processes only, not the
    /// whole table; TA conformance slice 3, S1).
    fn processes_of(&self, pids: &[u32]) -> Vec<ProcInfo> {
        self.processes()
            .into_iter()
            .filter(|p| pids.contains(&p.pid))
            .collect()
    }
    /// Send SIGTERM (`kill` false) or SIGKILL (`kill` true) to one process, by its PID.
    fn signal(&self, pid: u32, kill: bool);
    /// Add a line to `steam.log` (the app's own lines; never a value read from Steam).
    fn note(&self, line: &str);
    /// The prefix's drive letters (`<prefix>/dosdevices/<x>:`) and where each leads, links
    /// followed. Empty when they cannot be read (then only `C:` is known).
    fn drive_links(&self, _prefix: &Path) -> Vec<(char, PathBuf)> {
        Vec::new()
    }
    /// `path` with every link and `.`/`..` resolved; `None` when it does not exist.
    fn canonical(&self, path: &Path) -> Option<PathBuf>;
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

/// The processes of `procs` tied to the Steam prefix (ADR-011): the server directory worked out
/// now, the descriptors read through `sys`, the verdicts kept in `tie`. `full`: `procs` is the
/// whole list.
pub fn tied<'a>(
    sys: &dyn PlaySys,
    tie: &Tie,
    prefix: &Path,
    procs: &'a [ProcInfo],
    full: bool,
) -> Vec<&'a ProcInfo> {
    let server = sys.server_dir(prefix);
    tie.ours_with_regions(
        procs,
        server.as_ref(),
        &|pid| sys.descriptor_paths(pid),
        &|pid, hit| sys.region_walk(pid, hit),
        full,
        sys.now_secs(),
    )
}

/// One launch's view of the machine, for `wait_and_launch`.
pub struct MachineOps<'a> {
    pub sys: &'a dyn PlaySys,
    pub tie: &'a Tie,
    pub prefix: &'a Path,
    /// `None` for the probe of Steam alone (the sign-in watch): nothing is the game then.
    pub install_dir: Option<&'a Path>,
    pub drives: Drives,
}

impl MachineOps<'_> {
    /// What each process of the Steam prefix is, now.
    fn kinds(&self) -> Vec<Kind> {
        let procs = self.sys.processes();
        tied(self.sys, self.tie, self.prefix, &procs, true)
            .into_iter()
            .map(|p| classify(p, &self.drives, self.install_dir))
            .collect()
    }
}

impl LaunchOps for MachineOps<'_> {
    fn steam_running(&self) -> bool {
        self.kinds().contains(&Kind::Steam)
    }
    fn signed_in(&self) -> Option<bool> {
        // the answer is read here and dropped: only whether it is 0 goes on
        self.sys
            .active_user()
            .as_deref()
            .and_then(parse_active_user)
    }
    // a failure's own text goes to steam.log, never to the page (TA conformance slice 3, S4)
    fn start_steam(&self) -> Result<(), String> {
        self.sys.start_steam().inspect_err(|e| {
            self.sys
                .note(&format!("Play: Steam could not be started: {e}"));
        })
    }
    fn applaunch(&self, app_id: u32) -> Result<(), String> {
        self.sys.applaunch(app_id).inspect_err(|e| {
            self.sys.note(&format!(
                "Play: app {app_id} could not be handed to Steam: {e}"
            ));
        })
    }
    fn game_running(&self) -> bool {
        self.kinds().contains(&Kind::Game)
    }
}

/// Play through the Steam of this Mac.
pub struct SteamPlayAdapter {
    paths: Paths,
    prefix: PathBuf,
    sys: Arc<dyn PlaySys>,
    source: Box<dyn PlaySource>,
    tie: Arc<Tie>,
    clock: Arc<dyn Clock>,
    limits: PlayLimits,
}

impl SteamPlayAdapter {
    /// The real one: the processes of this Mac, the real clock, the limits of the tech design and
    /// the tie by the prefix's Wine server directory (ADR-011).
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
            prefix: prefix_of(&paths),
            paths,
            sys,
            source,
            tie: Arc::new(Tie::default()),
            clock: Arc::new(SystemClock::new()),
            limits: PlayLimits::default(),
        }
    }

    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> SteamPlayAdapter {
        self.clock = clock;
        self
    }

    pub fn with_limits(mut self, limits: PlayLimits) -> SteamPlayAdapter {
        self.limits = limits;
        self
    }

    /// The game's install folder as Stop may use it: once links are followed it must be strictly
    /// inside the prefix (a link in the middle must not lead out, and no `..`), and be a game's
    /// own folder `.../steamapps/common/<name>`. Given back under the prefix as Wine names it, so
    /// process paths still compare. A library on another drive letter inside the prefix is one
    /// too (DEF-STEAM3-02).
    fn inside_prefix(&self, dir: &Path) -> Option<PathBuf> {
        if dir
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return None;
        }
        let real_root = self.sys.canonical(&self.prefix)?;
        let real = self.sys.canonical(dir)?;
        let rest = real.strip_prefix(&real_root).ok()?;
        // only a game's own folder, `.../steamapps/common/<name>`: Steam's own folders, `windows`
        // or `Program Files` would make Stop end Steam (TA conformance slice 3, M2; DEF-STEAM3-01)
        let parts: Vec<_> = rest.components().collect();
        let shape = parts.len() >= 3
            && matches!(parts[parts.len() - 1], std::path::Component::Normal(_))
            && parts[parts.len() - 2]
                .as_os_str()
                .eq_ignore_ascii_case("common")
            && parts[parts.len() - 3]
                .as_os_str()
                .eq_ignore_ascii_case("steamapps");
        if !shape {
            return None;
        }
        Some(self.prefix.join(rest))
    }

    /// The prefix's drive letters that lead inside it, as paths under the prefix.
    fn drives(&self) -> Drives {
        let Some(real_root) = self.sys.canonical(&self.prefix) else {
            return Drives::c_only(&self.prefix);
        };
        let list = self
            .sys
            .drive_links(&self.prefix)
            .into_iter()
            .filter_map(|(letter, target)| {
                let real = self.sys.canonical(&target)?;
                let rest = real.strip_prefix(&real_root).ok()?;
                (!rest.as_os_str().is_empty()).then(|| (letter, self.prefix.join(rest)))
            })
            .collect();
        Drives::new(&self.prefix, list)
    }

    /// The machine as one launch sees it.
    fn ops<'a>(&'a self, install_dir: Option<&'a Path>, drives: Drives) -> MachineOps<'a> {
        MachineOps {
            sys: self.sys.as_ref(),
            tie: self.tie.as_ref(),
            prefix: self.prefix.as_path(),
            install_dir,
            drives,
        }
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

    fn steam_running(&self) -> bool {
        self.ops(None, Drives::c_only(&self.prefix)).steam_running()
    }

    fn signed_in(&self) -> Option<bool> {
        self.ops(None, Drives::c_only(&self.prefix)).signed_in()
    }

    fn launch(
        &self,
        game: &PlayGame,
        stop: &AtomicBool,
        log: &dyn Fn(&str),
    ) -> Result<Box<dyn GameProcess>, SteamIssue> {
        let Some(install_dir) = self.inside_prefix(&game.install_dir) else {
            self.sys.note(&format!(
                "Play: app {} refused: its folder is not inside the Steam prefix",
                game.app_id
            ));
            return Err(SteamIssue::new(IssueKind::Other));
        };
        let drives = self.drives();
        let ops = self.ops(Some(&install_dir), drives.clone());
        self.sys.note(&format!("Play: app {}", game.app_id));
        let first_seen = wait_and_launch(
            &ops,
            self.clock.as_ref(),
            game.app_id,
            stop,
            log,
            &self.limits,
        )
        .map_err(|e| {
            self.sys.note(&format!(
                "Play: app {} ended with {:?}",
                game.app_id, e.kind
            ));
            match e.kind {
                // the person stopped it, or a kind with nothing in the log to see
                IssueKind::Cancelled | IssueKind::GameDidNotStart | IssueKind::NotSignedIn => e,
                _ => e.with_log(self.steam_log().to_string_lossy()),
            }
        })?;
        self.sys
            .note(&format!("Play: app {} is running", game.app_id));
        Ok(Box::new(
            SteamGameProcess::new(
                self.sys.clone(),
                self.tie.clone(),
                self.clock.clone(),
                self.prefix.clone(),
                install_dir,
                first_seen,
                &self.limits,
            )
            .with_drives(drives),
        ))
    }
}
