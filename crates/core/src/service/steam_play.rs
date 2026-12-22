//! Play through Steam (STEAM-1 slice 3, ADR-010; tech design 6.2): the one playing slot is taken
//! at once and held through the wait for Steam, the game is followed by its own processes, and
//! its play time, Stop and quick exit go through the same `begin` / `watch` / `finish` as every
//! other game. Steam alone never enters here: it holds no lock and adds no time.

use super::{App, Running};
use crate::steam_play::{
    parse_steam_key, Clock, IssueKind, PlayLimits, SignInWatch, SteamIssue, SteamPlayHost,
    SystemClock, WatchStep,
};
use std::cell::RefCell;
use std::sync::Mutex;

/// The sign-in watch after setup and its clock (tech design 4.4, revision 2026-12-22).
pub(super) struct SteamWatch {
    watch: Mutex<SignInWatch>,
    clock: Box<dyn Clock>,
    /// The key of the Steam game that holds the playing slot (starting or running), if one does.
    open: Mutex<Option<String>>,
}

impl SteamWatch {
    /// The game in the playing slot ended (any game: `finish` calls it).
    pub(super) fn forget_open(&self) {
        *self.open.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

impl Default for SteamWatch {
    fn default() -> Self {
        SteamWatch {
            watch: Mutex::new(SignInWatch::default()),
            clock: Box::new(SystemClock::new()),
            open: Mutex::new(None),
        }
    }
}

/// The claim slice 1's Steam setup holds while it runs (SEAM: `service::steam::CLAIM`).
const SETUP_CLAIM: &str = "steam";

impl App {
    /// Let the app play Steam games (macOS builds).
    pub fn with_steam_play(mut self, host: Box<dyn SteamPlayHost>) -> Self {
        self.steam_play = Some(host);
        self
    }

    /// Another clock for the sign-in watch (tests).
    pub fn with_steam_clock(mut self, clock: Box<dyn Clock>) -> Self {
        self.steam_watch = SteamWatch {
            watch: Mutex::new(SignInWatch::default()),
            clock,
            open: Mutex::new(None),
        };
        self
    }

    /// Open the sign-in watch: the setup resolved `signedOut` (Steam's sign-in window is up).
    /// SEAM (slice 1): `setup_steam` calls it when it resolves `signedOut`.
    pub fn open_sign_in_watch(&self) {
        let now = self.steam_watch.clock.now();
        self.steam_watch.watch.lock().unwrap().open(now);
    }

    /// One supervisor tick of the sign-in watch: while it is open and Steam runs, ask whether
    /// someone signed in (the bounded `ActiveUser` check; its value never leaves the adapter).
    /// `Ready`: the state is `ready` now and `steam-state` is to be emitted. SEAM (slice 1):
    /// `steam_tick` calls it every tick and reports `ready` on `WatchStep::Ready`.
    pub fn steam_sign_in_tick(&self) -> WatchStep {
        let Some(host) = self.steam_play.as_deref() else {
            return WatchStep::Closed;
        };
        let mut watch = self.steam_watch.watch.lock().unwrap();
        if !watch.is_open() {
            return WatchStep::Closed;
        }
        let now = self.steam_watch.clock.now();
        watch.step(
            now,
            host.steam_running(),
            || host.signed_in(),
            &PlayLimits::default(),
        )
    }

    /// Whether the Steam game of `key` holds the playing slot (starting or running). SEAM (slice 2):
    /// `steam_uninstall_game` answers `busy` for it (TA conformance slice 2, row 5).
    pub fn steam_game_open(&self, key: &str) -> bool {
        self.playing.lock().unwrap().is_some()
            && self.steam_watch.open.lock().unwrap().as_deref() == Some(key)
    }

    /// Play the Steam game of `key` (`steam:<appid>`): wait for Steam (starting it if needed),
    /// start the game through it and follow it. `log` gets the lines L1-L3 for `pc-preparing`.
    /// `Ok(None)`: it already ended. Hand the `Running` to [`App::watch`] as for any game.
    pub fn play_steam_game(
        &self,
        key: &str,
        log: &dyn Fn(&str),
    ) -> Result<Option<Running>, SteamIssue> {
        let app_id = parse_steam_key(key).ok_or_else(|| SteamIssue::new(IssueKind::Other))?;
        let host = self
            .steam_play
            .as_deref()
            .ok_or_else(|| SteamIssue::new(IssueKind::NotMac))?;
        if self.installing.lock().unwrap().contains(SETUP_CLAIM) {
            return Err(SteamIssue::new(IssueKind::Busy));
        }
        host.can_play()?;
        let game = host
            .game(app_id)
            .ok_or_else(|| SteamIssue::new(IssueKind::NotInstalled))?;
        // an installed game Steam is updating must not start, whatever the page shows
        if !game.playable {
            return Err(SteamIssue::new(IssueKind::Busy));
        }
        // the launch's own failure, kept as it is: `begin` carries only text
        let issue = RefCell::new(None);
        let started = self.begin(game.name.clone(), Some(key.to_string()), false, || {
            *self.steam_watch.open.lock().unwrap() = Some(key.to_string());
            host.launch(&game, &self.stop_requested, log).map_err(|e| {
                let text = format!("{:?}", e.kind);
                *issue.borrow_mut() = Some(e);
                text
            })
        });
        match started {
            Ok(Some(mut running)) => {
                // where a quick exit's cause is looked for, as for any Windows game
                running.program_dir = Some(game.install_dir.clone());
                Ok(Some(running))
            }
            Ok(None) => {
                self.steam_watch.forget_open();
                Ok(None)
            }
            // the launch failed (its issue), or another game holds the slot (`busy`)
            Err(_) => {
                let issue = issue.into_inner();
                if issue.is_some() {
                    self.steam_watch.forget_open();
                }
                Err(issue.unwrap_or_else(|| SteamIssue::new(IssueKind::Busy)))
            }
        }
    }
}
