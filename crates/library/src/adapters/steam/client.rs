//! Start, Open Steam and the shutdown (tech design 4.3, 4.5). No keystroke, click or
//! Accessibility call: a second `steam.exe` hands the request to the running client.

use super::super::wine_procs::prefix::Server;
use super::command::{self, Action, AppDefault, AppExe, SteamArg, APPDEFAULTS};
use super::{log, probe, ChildSeen, EngineChoice, ProcInfo, SteamAdapter};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use vuretro_core::steam::{IssueKind, Probe, SteamIssue};
use vuretro_core::steam_opening::{StartEngine, Started};

/// How old the follow's last full look may be for the supervisor to use it: its 10 s full look
/// and one 2 s probe late.
const SHARED_LOOK_AGE: Duration = Duration::from_secs(12);

/// The most one write of a Mac Driver value may take (STEAM-TRAY-1, tech design 4): on a cold
/// prefix the first one also starts the Wine server, which `steam.exe` then uses. With a new
/// engine copy that took 4.2 s to more than 5 s (DEF-035). Not longer than `SHUTDOWN_START`: a
/// quit waits that long for a start to give up, and a write is not cut short.
pub(super) const APPDEFAULT_WRITE: Duration = Duration::from_secs(5);

/// What a start with `engine` did; `cold`: it started Steam itself.
pub(super) fn started_with(cold: bool, engine: &EngineChoice) -> Started {
    if !cold {
        return Started::HANDED_OVER;
    }
    Started {
        cold,
        engine: StartEngine::of(engine.patched, engine.reason.as_deref()),
    }
}

impl SteamAdapter {
    /// One look at the processes of the Steam prefix. The `steam.exe` the app started counts as
    /// Steam while it runs (revision 2026-12-23, ruling 3).
    pub(super) fn probe(&self) -> Probe {
        let procs = self.sys.processes();
        self.probe_of(&procs)
    }

    /// The supervisor's look: while a game is followed, its last full look (at most
    /// `SHARED_LOOK_AGE` old) is used instead of a look of its own (TA r9 test result ruling 1, L2).
    pub(super) fn probe_for_status(&self) -> Probe {
        let shared = self
            .shared_look
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .filter(|(at, _)| self.clock.now().saturating_sub(*at) <= SHARED_LOOK_AGE)
            .map(|(_, procs)| procs.clone());
        match shared {
            Some(procs) => self.probe_of(&procs),
            None => self.probe(),
        }
    }

    /// What `procs` (a look at this user's processes) says of the Steam prefix.
    pub(super) fn probe_of(&self, procs: &[ProcInfo]) -> Probe {
        let mut probe = probe::classify(self.sys.as_ref(), &self.tie, &self.prefix(), procs);
        if let ChildSeen::Running(_) = self.child_seen(procs) {
            probe.steam = true;
            probe.any = true;
        }
        probe
    }

    /// The engine of every process run in the Steam prefix (STEAM-TRAY-1, tech design 5.1): the
    /// copy is made or reused only when the prefix is not live (DEF-034), else only looked at.
    pub(super) fn prefix_wine(&self) -> Option<EngineChoice> {
        let stock = self.sys.engine_wine()?;
        Some(self.engine_for(&stock))
    }

    /// The engine for the Steam prefix, given the stock engine's Wine. Live: its Wine server runs
    /// or may run, or Steam is there. It never waits and ends nothing (`prepare_engine` does).
    pub(super) fn engine_for(&self, stock: &Path) -> EngineChoice {
        let _one = self.engine_lock.lock().unwrap_or_else(|e| e.into_inner());
        let procs = self.sys.processes();
        let probe = self.probe_of(&procs);
        if probe.steam || self.server_state(&procs) != Server::No {
            return self.sys.steam_engine_look(stock);
        }
        // older copies go only when nothing of the prefix is left
        let prune = !probe.any && self.nothing_left(&procs);
        self.sys.steam_engine_ensure(stock, prune)
    }

    /// Write the patched Mac driver's values (`ShowInDock`, `ShowTrayIcon` = `n` for `steam.exe`,
    /// `DockWhileWindow` = `y` for `steamwebhelper.exe`) before Steam itself starts; inert on the
    /// stock driver. A write that ran out of time before a later one worked was held up by the
    /// Wine server's start: it is tried once more, now that the server answers (DEF-035). What is
    /// still missing is named in one line of `steam.log` and the start goes on; every cold start
    /// writes all of them. Nothing more is written once it is `given_up`.
    fn write_app_defaults(&self, wine: &Path, given_up: &dyn Fn() -> bool) {
        let write = |exe: AppExe, value: AppDefault| {
            let action = Action::SetAppDefault(exe, value);
            let built = command::build(&self.paths, wine, self.sys.machine(), action);
            self.sys
                .run(&built, APPDEFAULT_WRITE, &self.steam_log(), None)
        };
        let mut missing: Vec<(AppExe, AppDefault, String)> = Vec::new();
        // how many of `missing` failed before a write that worked
        let mut held_up = 0;
        for (exe, value) in APPDEFAULTS {
            if given_up() {
                return;
            }
            match write(*exe, *value) {
                Ok(()) => held_up = missing.len(),
                Err(e) => missing.push((*exe, *value, e)),
            }
        }
        for _ in 0..held_up {
            if given_up() {
                return;
            }
            let (exe, value, first) = missing.remove(0);
            if let Err(e) = write(exe, value) {
                // the server does not answer again: no further wait
                missing.insert(0, (exe, value, e));
                break;
            }
            let (exe, value) = (exe.name(), value.name());
            self.note(&format!(
                "{exe} {value} was written at the second try; the first: {first}"
            ));
        }
        if !missing.is_empty() {
            let names: Vec<String> = missing
                .iter()
                .map(|(exe, value, e)| format!("{} {} ({e})", exe.name(), value.name()))
                .collect();
            self.note(&format!(
                "Steam's Dock settings could not be written: {}; the next start of Steam writes them",
                names.join(", ")
            ));
        }
    }

    /// `start_unless` that is never given up (tests).
    #[cfg(test)]
    pub(super) fn start(&self, engine: &EngineChoice, arg: SteamArg) -> Result<bool, String> {
        self.start_unless(engine, arg, &|| false)
    }

    /// Start `steam.exe` with `arg`. When Steam does not run yet its log starts anew, the one before
    /// kept as `steam.log.1`. Only a start of Steam itself (`Silent`, `Plain`, `Uninstall`) is
    /// followed as the app's `steam.exe`; a hand-off is let go.
    /// When Steam itself starts, its engine is named in the log and the Mac driver's values are
    /// written first (STEAM-TRAY-1); a hand-off writes nothing. Whether it was such a cold start.
    /// Once it is `given_up` no further Wine command runs and no Steam is started: an error then.
    /// The caller holds the turn (`turn_to_start`).
    pub(super) fn start_unless(
        &self,
        engine: &EngineChoice,
        arg: SteamArg,
        given_up: &dyn Fn() -> bool,
    ) -> Result<bool, String> {
        let closed = || Err("Steam is being closed".to_string());
        if given_up() {
            return closed();
        }
        let steam_log = self.steam_log();
        let wine = engine.wine.as_path();
        let cold = !self.probe().steam;
        if cold {
            // the run before stays readable in `steam.log.1` (TA r9 test result ruling 3)
            log::rotate(&steam_log, log::STEAM_CAP);
            self.write_cold_notes();
            self.note(&engine.log_line());
            self.write_app_defaults(wine, given_up);
        }
        if given_up() {
            return closed();
        }
        let built = command::build(&self.paths, wine, self.sys.machine(), Action::Steam(arg));
        let child = self.sys.spawn(&built, &steam_log)?;
        if cold {
            self.on_copy.store(engine.patched, Ordering::SeqCst);
        }
        match arg {
            SteamArg::Silent | SteamArg::Plain | SteamArg::Uninstall(_) if cold => {
                self.follow_child(child)
            }
            _ => child.detach(),
        }
        Ok(cold)
    }

    /// Run a short Wine command of the Steam prefix and wait for it, at most `limit`.
    fn run_bounded(&self, wine: &Path, action: Action, limit: Duration) {
        let built = command::build(&self.paths, wine, self.sys.machine(), action);
        if let Err(e) = self.sys.run(&built, limit, &self.steam_log(), None) {
            log::line(&self.steam_log(), &format!("{action:?} ended badly: {e}"));
        }
    }

    /// Wait until `done` holds, at most `limit`, looking every `poll`.
    fn wait_until(&self, limit: Duration, done: impl Fn(&Probe) -> bool) -> bool {
        let end = Instant::now() + limit;
        loop {
            if done(&self.probe()) {
                return true;
            }
            let now = Instant::now();
            if now >= end {
                return false;
            }
            // never sleep past the end of the wait
            std::thread::sleep(self.timing.poll.min(end - now));
        }
    }

    /// Open Steam (REQ-STEAM-14): start it with its window, or ask the running one to show it.
    pub(super) fn open_steam(&self) -> Result<Started, SteamIssue> {
        self.start_with(SteamArg::Plain)
    }

    /// "Uninstall in Steam…" (REQ-STEAM-13, D-Q04; TD 7.1): `steam.exe -- steam://uninstall/<appid>`,
    /// which starts Steam when it does not run and hands the request to it when it does; Steam
    /// asks the person in its window. vuretro deletes nothing.
    pub(super) fn uninstall_game(&self, app_id: u32) -> Result<Started, SteamIssue> {
        self.start_with(SteamArg::Uninstall(app_id))
    }

    /// Start `steam.exe` with `arg` when Steam is set up: `notSetUp` without `steam.exe` or the
    /// engine, `steamDidNotStart` (with the log) when it cannot be started.
    /// `cancelled` when Steam is closed meanwhile (quit, Remove Steam).
    fn start_with(&self, arg: SteamArg) -> Result<Started, SteamIssue> {
        let noted = self.closings();
        let given_up = || self.closed_since(noted);
        let installed = command::steam_dir(&self.prefix())
            .join("steam.exe")
            .is_file();
        if !installed {
            return Err(SteamIssue::new(IssueKind::NotSetUp));
        }
        let Some(stock) = self.sys.engine_wine() else {
            return Err(SteamIssue::new(IssueKind::NotSetUp));
        };
        let Some(turn) = self.turn_to_start(&given_up) else {
            return Err(SteamIssue::new(IssueKind::Cancelled));
        };
        if arg == SteamArg::Plain && turn.opened_meanwhile && self.probe().steam {
            // the press before this one opened Steam, with its window
            return Ok(Started::HANDED_OVER);
        }
        let engine = self.prepare_engine(&stock, &given_up);
        let started = self.start_unless(&engine, arg, &given_up).map(|cold| {
            if cold {
                turn.started(arg == SteamArg::Plain);
            }
            started_with(cold, &engine)
        });
        started.map_err(|e| {
            // given up before Steam was started: what was cleared is still told
            self.write_cold_notes();
            if given_up() {
                return SteamIssue::new(IssueKind::Cancelled);
            }
            log::line(
                &self.steam_log(),
                &format!("Steam could not be started: {e}"),
            );
            SteamIssue::new(IssueKind::SteamDidNotStart)
                .with_log(self.steam_log().to_string_lossy())
        })
    }

    /// Close Steam (REQ-STEAM-26): its own `-shutdown` first (bounded), then the prefix's server
    /// (`wineserver -k`, then `-w`, bounded), then what is still left is ended by force (DEF-034).
    /// A start under way gives up first. Nothing is started when nothing runs.
    pub(super) fn shut_down(&self, server_wait: Duration) {
        let t = self.timing;
        let began = Instant::now();
        let _closing = self.stop_starts(t.shutdown_start);
        // the time it took is Steam's own: the whole stays within ADR-008's 35 s
        let steam_wait = t.shutdown_steam.saturating_sub(began.elapsed());
        let first = self.probe();
        if !first.any {
            return;
        }
        let Some(stock) = self.sys.engine_wine() else {
            return;
        };
        // a look only: closing makes and deletes no copy
        let wine = self.sys.steam_engine_look(&stock).wine;
        self.stopping.store(true, Ordering::SeqCst);
        if first.steam {
            log::line(&self.steam_log(), "closing Steam");
            self.run_bounded(&wine, Action::Steam(SteamArg::Shutdown), t.shutdown_handoff);
            if !self.wait_until(steam_wait, |p| !p.steam) {
                log::line(
                    &self.steam_log(),
                    "Steam did not close in time: its Windows is stopped",
                );
            }
        }
        self.run_bounded(&wine, Action::ServerKill, t.shutdown_kill);
        self.run_bounded(&wine, Action::ServerWait, server_wait);
        self.end_what_is_left(t.shutdown_leftover);
        if self.server_state(&self.sys.processes()) == Server::Yes {
            // not ended by force: it saves Steam's settings
            log::line(
                &self.steam_log(),
                "the Wine server of Steam's Windows still runs",
            );
        } else if self.probe().any {
            log::line(
                &self.steam_log(),
                "processes of Steam's Windows are still listed",
            );
        }
        self.stopping.store(false, Ordering::SeqCst);
    }
}
