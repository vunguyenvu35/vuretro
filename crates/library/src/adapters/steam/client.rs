//! Start, Open Steam and the shutdown (tech design 4.3, 4.5). No keystroke, click or
//! Accessibility call: a second `steam.exe` hands the request to the running client.

use super::command::{self, Action, SteamArg};
use super::{log, probe, ChildSeen, SteamAdapter};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use vuretro_core::steam::{IssueKind, Probe, SteamIssue};

impl SteamAdapter {
    /// One look at the processes of the Steam prefix. The `steam.exe` the app started counts as
    /// Steam while it runs (revision 2026-12-23, ruling 3).
    pub(super) fn probe(&self) -> Probe {
        let procs = self.sys.processes();
        let mut probe = probe::classify(self.sys.as_ref(), &self.tie, &self.prefix(), &procs);
        if let ChildSeen::Running(_) = self.child_seen(&procs) {
            probe.steam = true;
            probe.any = true;
        }
        probe
    }

    /// Start `steam.exe` with `arg`. When Steam does not run yet its log starts empty. Only a
    /// start of Steam itself (`Silent`, `Plain`) is followed as the app's `steam.exe`; a
    /// hand-off is let go.
    pub(super) fn start(&self, wine: &Path, arg: SteamArg) -> Result<(), String> {
        let steam_log = self.steam_log();
        if !self.probe().steam {
            log::empty(&steam_log);
        }
        let built = command::build(&self.paths, wine, self.sys.machine(), Action::Steam(arg));
        let child = self.sys.spawn(&built, &steam_log)?;
        match arg {
            SteamArg::Silent | SteamArg::Plain => self.follow_child(child),
            _ => child.detach(),
        }
        Ok(())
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
    pub(super) fn open_steam(&self) -> Result<(), SteamIssue> {
        self.start_with(SteamArg::Plain)
    }

    /// "Uninstall in Steam…" (REQ-STEAM-13, D-Q04; TD 7.1): `steam.exe -- steam://uninstall/<appid>`,
    /// which starts Steam when it does not run and hands the request to it when it does; Steam
    /// asks the person in its window. vuretro deletes nothing.
    pub(super) fn uninstall_game(&self, app_id: u32) -> Result<(), SteamIssue> {
        self.start_with(SteamArg::Uninstall(app_id))
    }

    /// Start `steam.exe` with `arg` when Steam is set up: `notSetUp` without `steam.exe` or the
    /// engine, `steamDidNotStart` (with the log) when it cannot be started.
    fn start_with(&self, arg: SteamArg) -> Result<(), SteamIssue> {
        let installed = command::steam_dir(&self.prefix())
            .join("steam.exe")
            .is_file();
        let wine = self.sys.engine_wine();
        let (true, Some(wine)) = (installed, wine) else {
            return Err(SteamIssue::new(IssueKind::NotSetUp));
        };
        self.start(&wine, arg).map_err(|e| {
            log::line(
                &self.steam_log(),
                &format!("Steam could not be started: {e}"),
            );
            SteamIssue::new(IssueKind::SteamDidNotStart)
                .with_log(self.steam_log().to_string_lossy())
        })
    }

    /// Close Steam (REQ-STEAM-26): its own `-shutdown` first (bounded), then the prefix's server
    /// (`wineserver -k`, then `-w`, bounded). Nothing is started when nothing runs.
    pub(super) fn shut_down(&self, server_wait: Duration) {
        let first = self.probe();
        if !first.any {
            return;
        }
        let Some(wine) = self.sys.engine_wine() else {
            return;
        };
        self.stopping.store(true, Ordering::SeqCst);
        let t = self.timing;
        if first.steam {
            log::line(&self.steam_log(), "closing Steam");
            self.run_bounded(&wine, Action::Steam(SteamArg::Shutdown), t.shutdown_handoff);
            if !self.wait_until(t.shutdown_steam, |p| !p.steam) {
                log::line(
                    &self.steam_log(),
                    "Steam did not close in time: its Windows is stopped",
                );
            }
        }
        self.run_bounded(&wine, Action::ServerKill, t.shutdown_kill);
        self.run_bounded(&wine, Action::ServerWait, server_wait);
        if self.probe().any {
            log::line(
                &self.steam_log(),
                "processes of Steam's Windows are still listed",
            );
        }
        self.stopping.store(false, Ordering::SeqCst);
    }
}
