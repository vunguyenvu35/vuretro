//! Play through Steam (STEAM-1 slice 3; ADR-010 F1, ADR-011; tech design 6.2, 6.3): the wait for
//! Steam and the hand-off of the game, through the one command builder, then the game followed by
//! its own processes. `poll` looks
//! at the processes at most every `follow_probe` (the watcher's 100 ms loop costs nothing between
//! two looks); `ran_for` is the game's own time; `stop` ends the game's PIDs only: SIGTERM, then
//! SIGKILL to those still there after `stop_grace`. Steam and its wineserver are never touched.

use super::super::wine_procs::prefix::is_service;
use super::client::started_with;
use super::command::{self, Action, SteamArg};
use super::matching::{classify, Drives, Kind, ProcInfo, RegionStats, Tie};
use super::probe::{server_seen, tied, tied_to, Look};
use super::registry::parse_active_user;
use super::starting::Turn;
use super::{ChildSeen, SharedLook, SteamAdapter, SteamSys};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use vuretro_core::ports::{Exit, GameProcess};
use vuretro_core::steam::{IssueKind, SteamIssue};
use vuretro_core::steam_library::SteamGame;
use vuretro_core::steam_opening::Started;
use vuretro_core::steam_play::{
    wait_and_launch, Clock, Follow, LaunchOps, PlayLimits, SteamChild, LINE_STEAM_STARTING,
};

/// One launch's view of the machine, for `wait_and_launch`.
struct PlayOps<'a> {
    a: &'a SteamAdapter,
    /// The engine of the Steam prefix (STEAM-TRAY-1), and its Wine.
    engine: &'a super::EngineChoice,
    wine: &'a Path,
    /// `None` for the probe of Steam alone: nothing is the game then.
    install_dir: Option<&'a Path>,
    drives: Drives,
    app_id: u32,
    /// The turn to start Steam, given back as soon as Steam is there or its start is over.
    turn: RefCell<Option<Turn<'a>>>,
    /// Stop waiting was pressed, or Steam was closed since (quit).
    stopped: &'a dyn Fn() -> bool,
    /// Told as soon as Steam was started for this Play.
    started: &'a dyn Fn(Started),
}

impl PlayOps<'_> {
    /// What each process of the Steam prefix is, now; Steam and the game are walked first and
    /// "other" only when `others`, Windows' own services left out. With it, the `steam.exe` the app started, as this look sees it.
    fn look(&self, others: bool) -> (Vec<Kind>, ChildSeen, bool) {
        let procs = self.a.sys.processes();
        let server = self.a.sys.server_dir(&self.a.prefix());
        let look = Look {
            drives: &self.drives,
            game: self.install_dir,
            others,
        };
        let kinds: Vec<Kind> = tied_to(
            self.a.sys.as_ref(),
            &self.a.tie,
            server.as_ref(),
            &procs,
            true,
            &look,
        )
        .into_iter()
        .filter(|p| !(others && is_service(p)))
        .map(|p| classify(p, &self.drives, self.install_dir))
        .collect();
        let server_seen = others && server_seen(self.a.sys.as_ref(), server.as_ref(), &procs);
        (kinds, self.a.child_seen(&procs), server_seen)
    }

    fn kinds(&self) -> Vec<Kind> {
        self.look(false).0
    }
}

impl LaunchOps for PlayOps<'_> {
    // the `steam.exe` the app started is Steam while it runs, tied or not yet (revision
    // 2026-12-23, ruling 3)
    fn steam_running(&self) -> bool {
        let (kinds, child, _) = self.look(false);
        let running = kinds.contains(&Kind::Steam) || matches!(child, ChildSeen::Running(_));
        if running {
            self.turn.take();
        }
        running
    }
    fn child(&self) -> SteamChild {
        match self.a.child_seen(&self.a.sys.processes()) {
            ChildSeen::None => SteamChild::None,
            ChildSeen::Running(_) => SteamChild::Running,
            ChildSeen::Exited(_) => SteamChild::Exited,
        }
    }
    // a tied program (Steam's own update too), the prefix's wineserver, or the app's child; not a
    // service alone: a dead session may have left it (DEF-034)
    fn prefix_seen(&self) -> bool {
        let (kinds, child, server) = self.look(true);
        !kinds.is_empty() || server || matches!(child, ChildSeen::Running(_))
    }
    fn signed_in(&self) -> Option<bool> {
        self.a.ask_signed_in(self.wine)
    }
    // a failure's own text goes to steam.log, never to the page (TA conformance slice 3, S4)
    fn start_steam(&self) -> Result<(), String> {
        let turn = self.turn.take();
        // Steam ended since Play saw it run: a start needs a turn of its own
        let turn = turn.or_else(|| self.a.turn_to_start(self.stopped));
        let turn = turn.ok_or("stopped")?;
        self.a
            .start_unless(self.engine, SteamArg::Silent, self.stopped)
            .map(|cold| {
                if cold {
                    turn.started(false);
                    (self.started)(started_with(cold, self.engine));
                }
                // the log started anew with Steam: Play's line goes in it again (TA r9 ruling 3)
                self.a.note(&format!("Play: app {}", self.app_id));
            })
            .inspect_err(|e| {
                self.a
                    .note(&format!("Play: Steam could not be started: {e}"));
            })
    }
    fn applaunch(&self, app_id: u32) -> Result<(), String> {
        if (self.stopped)() {
            // it would start the Steam that was just closed
            return Err("Steam is being closed".into());
        }
        let built = command::build(
            &self.a.paths,
            self.wine,
            self.a.sys.machine(),
            Action::Steam(SteamArg::AppLaunch(app_id)),
        );
        self.a
            .sys
            .run(
                &built,
                self.a.play_limits.hand_off,
                &self.a.steam_log(),
                None,
            )
            .inspect_err(|e| {
                self.a.note(&format!(
                    "Play: app {app_id} could not be handed to Steam: {e}"
                ));
            })
    }
    fn game_running(&self) -> bool {
        self.kinds().contains(&Kind::Game)
    }
}

impl SteamAdapter {
    /// Add one of the app's own lines to `steam.log` (capped; never a value read from Steam).
    pub(super) fn note(&self, line: &str) {
        self.sys.note(&self.steam_log(), line);
    }

    /// The numbers of a failed Play (revision 2026-12-23, ruling 5): the tie since `before`, and
    /// the `steam.exe` the app started. Numbers only: no path, no value read from Steam.
    fn note_failure(&self, before: RegionStats) {
        let (alive, code) = match self.child_seen(&self.sys.processes()) {
            ChildSeen::None => ("no", None),
            ChildSeen::Running(_) => ("yes", None),
            ChildSeen::Exited(code) => ("no", code),
        };
        self.note(&format!(
            "Play failure tie: {}; spawned child alive: {alive}, exit code: {}",
            tie_numbers(&self.tie.region_stats().since(&before)),
            code.map_or_else(|| "none".to_string(), |c| c.to_string())
        ));
    }

    /// Whether someone is signed in: the bounded `reg query` of `ActiveUser`, its output read in
    /// memory and compared with 0 here, then dropped (RULE-WINE-29). `None`: it cannot be told.
    pub(super) fn ask_signed_in(&self, wine: &Path) -> Option<bool> {
        let built = command::build(
            &self.paths,
            wine,
            self.sys.machine(),
            Action::RegQueryActiveUser,
        );
        match self
            .sys
            .query(&built, self.play_limits.sign_in_check, &self.steam_log())
        {
            Ok(out) => parse_active_user(&out),
            Err(e) => {
                self.note(&format!("Play: the sign-in check did not answer: {e}"));
                None
            }
        }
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
        let prefix = self.prefix();
        let real_root = self.sys.canonical(&prefix)?;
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
        Some(prefix.join(rest))
    }

    /// The prefix's drive letters that lead inside it, as paths under the prefix.
    fn drives(&self) -> Drives {
        let prefix = self.prefix();
        let Some(real_root) = self.sys.canonical(&prefix) else {
            return Drives::c_only(&prefix);
        };
        let list = self
            .sys
            .drive_links(&prefix)
            .into_iter()
            .filter_map(|(letter, target)| {
                let real = self.sys.canonical(&target)?;
                let rest = real.strip_prefix(&real_root).ok()?;
                (!rest.as_os_str().is_empty()).then(|| (letter, prefix.join(rest)))
            })
            .collect();
        Drives::new(&prefix, list)
    }

    /// Play `game` (`SteamHost::launch`): wait for Steam, starting it `-silent` when it does not
    /// run, hand the game over with `-applaunch` and follow it by its own processes.
    pub(super) fn play(
        &self,
        game: &SteamGame,
        stop: &AtomicBool,
        log: &dyn Fn(&str),
        started: &dyn Fn(Started),
    ) -> Result<Box<dyn GameProcess>, SteamIssue> {
        let before = self.tie.region_stats();
        let Some(install_dir) = self.inside_prefix(&game.install_dir) else {
            self.note(&format!(
                "Play: app {} refused: its folder is not inside the Steam prefix",
                game.app_id
            ));
            self.note_failure(before);
            return Err(SteamIssue::new(IssueKind::Other));
        };
        let Some(stock) = self.sys.engine_wine() else {
            self.note_failure(before);
            return Err(SteamIssue::new(IssueKind::NotSetUp));
        };
        let noted = self.closings();
        let stopped = || stop.load(Ordering::SeqCst) || self.closed_since(noted);
        // the wait card needs its line before the first wait (REQ-STEAMPATCH-37); it is sent once
        let said = Cell::new(false);
        let say = |line: &str| {
            if line != LINE_STEAM_STARTING || !said.replace(true) {
                log(line);
            }
        };
        if !self.probe().steam {
            say(LINE_STEAM_STARTING);
        }
        let Some(turn) = self.turn_to_start(&stopped) else {
            self.note(&format!("Play: app {} ended with Cancelled", game.app_id));
            return Err(SteamIssue::new(IssueKind::Cancelled));
        };
        let engine = self.prepare_engine(&stock, &stopped);
        let drives = self.drives();
        let ops = PlayOps {
            a: self,
            engine: &engine,
            wine: &engine.wine,
            install_dir: Some(&install_dir),
            drives: drives.clone(),
            app_id: game.app_id,
            turn: RefCell::new(Some(turn)),
            stopped: &stopped,
            started,
        };
        self.note(&format!("Play: app {}", game.app_id));
        let first_seen = wait_and_launch(
            &ops,
            self.clock.as_ref(),
            game.app_id,
            stop,
            &say,
            &self.play_limits,
        )
        .map_err(|e| {
            // stopped before Steam was started: what was cleared is still told
            self.write_cold_notes();
            let e = if stopped() {
                SteamIssue::new(IssueKind::Cancelled)
            } else {
                e
            };
            self.note(&format!(
                "Play: app {} ended with {:?}",
                game.app_id, e.kind
            ));
            if e.kind != IssueKind::Cancelled {
                self.note_failure(before);
            }
            match e.kind {
                // the person stopped it, or a kind with nothing in the log to see
                IssueKind::Cancelled | IssueKind::GameDidNotStart | IssueKind::NotSignedIn => e,
                _ => e.with_log(self.steam_log().to_string_lossy()),
            }
        })?;
        drop(ops);
        self.note(&format!("Play: app {} is running", game.app_id));
        Ok(Box::new(
            SteamGameProcess::new(
                self.sys.clone(),
                self.tie.clone(),
                self.clock.clone(),
                self.prefix(),
                install_dir,
                first_seen,
                &self.play_limits,
            )
            .with_steam_log(self.steam_log())
            .with_drives(drives)
            .with_shared_look(self.shared_look.clone()),
        ))
    }
}

/// The tie's numbers for `steam.log` (revision 2026-12-23, ruling 5).
fn tie_numbers(r: &RegionStats) -> String {
    format!(
        "{} processes; walks: {} tied, {} partial (cursor), {} not tied",
        r.processes, r.hits, r.partial, r.not_tied
    )
}

/// The game started through Steam (its `GameProcess`).
pub struct SteamGameProcess {
    sys: Arc<dyn SteamSys>,
    tie: Arc<Tie>,
    clock: Arc<dyn Clock>,
    prefix: PathBuf,
    install_dir: PathBuf,
    drives: Drives,
    follow: Follow,
    stop_grace: Duration,
    /// Where its notes go (`steam.log`).
    steam_log: PathBuf,
    ended: bool,
    /// How many follow probes were taken and the longest one (for the `steam.log` line, ADR-011).
    probes: u32,
    slowest: Duration,
    /// The steady follow (TA r9 test result ruling 1, L1): the game's processes of the last full
    /// look (PID, start time), how many full looks in a row saw it, and when the last one was.
    known: Vec<(u32, u64)>,
    seen_in_row: u32,
    last_full: Duration,
    /// Where its full looks are left for the supervisor (L2).
    shared: SharedLook,
}

/// Full looks in a row that must see the game before only its known processes are checked.
const STEADY_AFTER: u32 = 3;
/// A steady game still gets a full look this often (a new or relaunched process is caught).
const FULL_EVERY: Duration = Duration::from_secs(10);

impl SteamGameProcess {
    /// The game whose processes run under `install_dir`, first seen at `first_seen` (clock time).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sys: Arc<dyn SteamSys>,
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
            steam_log: PathBuf::new(),
            ended: false,
            probes: 0,
            slowest: Duration::ZERO,
            known: Vec::new(),
            seen_in_row: 0,
            last_full: first_seen,
            shared: SharedLook::default(),
        }
    }

    /// Leave its full looks in `shared` for the supervisor.
    pub(crate) fn with_shared_look(mut self, shared: SharedLook) -> SteamGameProcess {
        self.shared = shared;
        self
    }

    /// Whether the game runs: once steady, by its known processes, with a full look every
    /// `FULL_EVERY` and at once when none of them is alive (before the end's debounce starts).
    fn look(&mut self, now: Duration) -> bool {
        if self.seen_in_row >= STEADY_AFTER && now.saturating_sub(self.last_full) < FULL_EVERY {
            let sys = &self.sys;
            if self
                .known
                .iter()
                .any(|(pid, start)| sys.alive(*pid, *start))
            {
                return true;
            }
        }
        self.full_look(now)
    }

    /// A look at every process: the game's are kept as known, and the look is shared.
    fn full_look(&mut self, now: Duration) -> bool {
        let procs = self.sys.processes();
        self.known = self.game_procs_in(&procs, true);
        *self.shared.lock().unwrap_or_else(|e| e.into_inner()) = Some((now, procs));
        self.last_full = now;
        let seen = !self.known.is_empty();
        self.seen_in_row = if seen { self.seen_in_row + 1 } else { 0 };
        seen
    }

    /// The supervisor looks for itself again.
    fn unshare(&self) {
        *self.shared.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// Its notes to this `steam.log`.
    pub fn with_steam_log(mut self, log: PathBuf) -> SteamGameProcess {
        self.steam_log = log;
        self
    }

    fn note(&self, line: &str) {
        self.sys.note(&self.steam_log, line);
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
            self.note(&format!(
                "Play: the first process probe took {} ms",
                took.as_millis()
            ));
        }
    }

    /// The probe cost for R-3 (tech design 9): numbers only, no path and no value.
    fn note_probes(&self) {
        self.note(&format!(
            "Play: {} process probes, the slowest took {} ms",
            self.probes,
            self.slowest.as_millis()
        ));
        self.note(&format!(
            "Play end tie: {}",
            tie_numbers(&self.tie.region_stats())
        ));
    }

    /// The PIDs of the game's processes now.
    fn game_pids(&self) -> Vec<u32> {
        self.game_pids_in(&self.sys.processes(), true)
    }

    /// Those of `procs` that are the game's (re-tied and re-classified); `full`: the whole list.
    fn game_pids_in(&self, procs: &[ProcInfo], full: bool) -> Vec<u32> {
        self.game_procs_in(procs, full)
            .into_iter()
            .map(|(pid, _)| pid)
            .collect()
    }

    /// The game's processes of `procs`, by (PID, start time).
    fn game_procs_in(&self, procs: &[ProcInfo], full: bool) -> Vec<(u32, u64)> {
        let look = Look {
            drives: &self.drives,
            game: Some(&self.install_dir),
            others: false,
        };
        tied(
            self.sys.as_ref(),
            &self.tie,
            &self.prefix,
            procs,
            full,
            &look,
        )
        .into_iter()
        .filter(|p| classify(p, &self.drives, Some(&self.install_dir)) == Kind::Game)
        .map(|p| (p.pid, p.start_time))
        .collect()
    }
}

impl Drop for SteamGameProcess {
    fn drop(&mut self) {
        self.unshare();
    }
}

impl GameProcess for SteamGameProcess {
    fn poll(&mut self) -> Result<Option<Exit>, String> {
        let now = self.clock.now();
        if !self.ended && self.follow.due(now) {
            let at = std::time::Instant::now();
            let seen = self.look(now);
            self.timed(at.elapsed());
            self.ended = self.follow.observe(now, seen);
            if self.ended {
                self.note_probes();
                self.unshare();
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
