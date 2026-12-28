//! Play through Steam (STEAM-1 slice 3, ADR-010; tech design 6.2): the one playing slot is taken
//! at once and held through the wait for Steam, the game is followed by its own processes, and
//! its play time, Stop and quick exit go through the same `begin` / `watch` / `finish` as every
//! other game. Steam alone never enters here: it holds no lock and adds no time.

use super::{App, Running};
use crate::steam::{IssueKind, SteamIssue, SteamState};
use crate::steam_library::parse_key;
use crate::steam_play::{Clock, PlayLimits, SignInWatch, SystemClock, WatchStep};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// The sign-in watch after setup and its clock (tech design 4.4, revision 2026-12-22).
pub(super) struct SteamWatch {
    watch: Mutex<SignInWatch>,
    clock: Box<dyn Clock>,
    /// The key of the Steam game that holds the playing slot (starting or running), if one does.
    open: Mutex<Option<String>>,
    /// Someone was seen signed in to the running Steam (the watch's `Ready`, or a Play that got
    /// through the wait). In memory only, a yes/no and never the account; cleared when Steam's
    /// process is gone (TA conformance slice 3, seam 8 a).
    signed_in_seen: AtomicBool,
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
            signed_in_seen: AtomicBool::new(false),
        }
    }
}

impl App {
    /// Another clock for the sign-in watch (tests).
    pub fn with_steam_clock(mut self, clock: Box<dyn Clock>) -> Self {
        self.steam_watch = SteamWatch {
            watch: Mutex::new(SignInWatch::default()),
            clock,
            open: Mutex::new(None),
            signed_in_seen: AtomicBool::new(false),
        };
        self
    }

    /// The time of everything about Steam. The real clock stands still while the Mac sleeps.
    pub(super) fn steam_now(&self) -> std::time::Duration {
        self.steam_watch.clock.now()
    }

    /// Open the sign-in watch: the setup resolved `signedOut` (Steam's sign-in window is up).
    /// `setup_steam` calls it then, and only then (TA conformance slice 3, seam 7).
    pub fn open_sign_in_watch(&self) {
        let now = self.steam_watch.clock.now();
        self.steam_watch.watch.lock().unwrap().open(now);
    }

    /// One supervisor tick of the sign-in watch, with the supervisor's own probe result (one probe
    /// per tick): while it is open and Steam runs, ask whether someone signed in (the bounded
    /// `ActiveUser` check; its value never leaves the adapter). `Ready`: the state is `ready` now
    /// and `steam-state` is to be emitted. `steam_tick` calls it every look with that look's
    /// "steam.exe runs" and reports `ready` on `WatchStep::Ready` (seam 8 b).
    pub fn steam_sign_in_tick(&self, steam_running: bool) -> WatchStep {
        if !steam_running {
            self.steam_watch
                .signed_in_seen
                .store(false, Ordering::SeqCst);
        }
        let Some(host) = self.steam.as_deref() else {
            return WatchStep::Closed;
        };
        let mut watch = self.steam_watch.watch.lock().unwrap();
        if !watch.is_open() {
            return WatchStep::Closed;
        }
        let now = self.steam_watch.clock.now();
        let step = watch.step(
            now,
            steam_running,
            || host.signed_in(),
            &PlayLimits::default(),
        );
        if step == WatchStep::Ready {
            self.steam_watch
                .signed_in_seen
                .store(true, Ordering::SeqCst);
        }
        step
    }

    /// Whether someone was seen signed in to the Steam that runs now: `steam_status` reads it so
    /// `ready` sticks (seam 8 a).
    pub fn steam_signed_in_seen(&self) -> bool {
        self.steam_watch.signed_in_seen.load(Ordering::SeqCst)
    }

    /// Forget the sign-in seen (Steam's process is gone).
    pub(super) fn forget_signed_in(&self) {
        self.steam_watch
            .signed_in_seen
            .store(false, Ordering::SeqCst);
    }

    /// Whether the Steam game of `key` holds the playing slot (starting or running):
    /// `steam_uninstall_game` answers `busy` for it (seam 9).
    pub fn steam_game_open(&self, key: &str) -> bool {
        self.playing.lock().unwrap().is_some()
            && self.steam_watch.open.lock().unwrap().as_deref() == Some(key)
    }

    /// Whether any Steam game holds the playing slot (waiting for Steam, or running):
    /// `remove_steam` answers `busy` then (seam 9, INTERFACE-SPEC 2.8).
    pub fn steam_game_in_slot(&self) -> bool {
        self.playing.lock().unwrap().is_some() && self.steam_watch.open.lock().unwrap().is_some()
    }

    /// Play the Steam game of `key` (`steam:<appid>`): wait for Steam (starting it if needed),
    /// start the game through it and follow it. `log` gets the lines L1-L3 for `pc-preparing`.
    /// `Ok(None)`: it already ended. Hand the `Running` to [`App::watch`] as for any game.
    pub fn play_steam_game(
        &self,
        key: &str,
        log: &dyn Fn(&str),
    ) -> Result<Option<Running>, SteamIssue> {
        let app_id = parse_key(key).ok_or_else(|| SteamIssue::new(IssueKind::Other))?;
        let host = self
            .steam
            .as_deref()
            .ok_or_else(|| SteamIssue::new(IssueKind::NotMac))?;
        if self.steam_claimed() {
            return Err(SteamIssue::new(IssueKind::Busy));
        }
        // set up, from the one look at the setup and its processes (seam 2)
        if matches!(
            host.status().state,
            SteamState::NotSetUp | SteamState::Incomplete | SteamState::Unavailable
        ) {
            return Err(SteamIssue::new(IssueKind::NotSetUp));
        }
        let game = self
            .steam_games()
            .into_iter()
            .find(|g| g.app_id == app_id)
            .ok_or_else(|| SteamIssue::new(IssueKind::NotInstalled))?;
        // an installed game Steam is updating must not start, whatever the page shows
        if !game.installed {
            return Err(SteamIssue::new(IssueKind::Busy));
        }
        // the launch's own failure, kept as it is: `begin` carries only text
        let issue = RefCell::new(None);
        let spawned = Cell::new(false);
        // the open key is forgotten on every way out but a running game, a panic included
        // (DEF-STEAM3-04)
        struct Forget<'a>(&'a SteamWatch, &'a Cell<bool>);
        impl Drop for Forget<'_> {
            fn drop(&mut self) {
                if self.1.get() {
                    self.0.forget_open();
                }
            }
        }
        let armed = Cell::new(false);
        let _forget = Forget(&self.steam_watch, &armed);
        let started = self.begin(game.name.clone(), Some(key.to_string()), false, || {
            spawned.set(true);
            armed.set(true);
            *self.steam_watch.open.lock().unwrap() = Some(key.to_string());
            let launched = host.launch_started(&game, &self.stop_requested, log, &|started| {
                let now = self.steam_now();
                self.change_and_tell(|s| s.started_by_play(now, started));
            });
            if launched.is_ok() {
                // the wait got through Ready: someone is signed in
                self.steam_watch
                    .signed_in_seen
                    .store(true, Ordering::SeqCst);
            }
            launched.map_err(|e| {
                let text = format!("{:?}", e.kind);
                *issue.borrow_mut() = Some(e);
                text
            })
        });
        match started {
            Ok(Some(mut running)) => {
                armed.set(false);
                // where a quick exit's cause is looked for, as for any Windows game
                running.program_dir = Some(game.install_dir.clone());
                Ok(Some(running))
            }
            Ok(None) => {
                self.steam_watch.forget_open();
                Ok(None)
            }
            // the launch failed (its issue), it failed after it ran (`other`, S6), or another
            // game holds the slot (`busy`: nothing ran)
            Err(_) => {
                if !spawned.get() {
                    return Err(SteamIssue::new(IssueKind::Busy));
                }
                self.steam_watch.forget_open();
                Err(issue
                    .into_inner()
                    .unwrap_or_else(|| SteamIssue::new(IssueKind::Other)))
            }
        }
    }
}
