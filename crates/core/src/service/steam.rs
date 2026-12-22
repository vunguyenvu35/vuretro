//! Use cases of Steam (STEAM-1 slice 1): status, setup, Open Steam, space, Remove Steam and the
//! shutdown on quit. One Steam action at a time holds the claim `steam`.

use super::{App, Busy};
use crate::ports::SteamHost;
use crate::steam::{IssueKind, SetupStep, SteamIssue, SteamState, SteamStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// The claim every Steam action that changes the setup holds.
const CLAIM: &str = "steam";

impl App {
    /// Let the app set up and run Steam (macOS builds).
    pub fn with_steam(mut self, steam: Box<dyn SteamHost>) -> Self {
        self.steam = Some(steam);
        self
    }

    fn steam_host(&self) -> Result<&dyn SteamHost, SteamIssue> {
        self.steam
            .as_deref()
            .ok_or_else(|| SteamIssue::new(IssueKind::NotMac))
    }

    fn steam_claimed(&self) -> bool {
        self.installing.lock().unwrap().contains(CLAIM)
    }

    /// The state of Steam now (one look at its processes).
    pub fn steam_status(&self) -> SteamStatus {
        let _ = (CLAIM, SteamState::SettingUp);
        todo!()
    }

    /// Set Steam up, or finish a setup that stopped (long: run it on a thread). A second call
    /// while one runs is `busy`.
    pub fn setup_steam(
        &self,
        progress: &(dyn Fn(SetupStep, Option<u8>) + Sync),
    ) -> Result<SteamStatus, SteamIssue> {
        let _ = (progress, Arc::new(AtomicBool::new(false)), Ordering::SeqCst);
        let _ = |s: &App| Busy::claim(&s.installing, CLAIM).is_some();
        todo!()
    }

    /// Stop the setup that runs at the next step boundary (what was done stays).
    pub fn cancel_steam_setup(&self) {
        todo!()
    }

    /// Start Steam with its window, or bring the running one forward.
    pub fn open_steam(&self) -> Result<(), SteamIssue> {
        todo!()
    }

    /// The bytes the Steam setup takes, games included (slow).
    pub fn steam_space(&self) -> u64 {
        todo!()
    }

    /// Close Steam and delete its whole setup; refused while it is being set up.
    pub fn remove_steam(&self) -> Result<u64, SteamIssue> {
        todo!()
    }

    /// Whether quitting must close Steam first (a process of its prefix runs).
    pub fn steam_needs_shutdown(&self) -> bool {
        todo!()
    }

    /// Close Steam when the app quits: a setup that runs is stopped, then Steam's own shutdown,
    /// then the prefix's server (bounded by the adapter).
    pub fn steam_shutdown(&self) {
        todo!()
    }

    /// The supervisor's look: the status when it changed since the last look, else `None`.
    pub fn steam_tick(&self) -> Option<SteamStatus> {
        let _ = self.steam_claimed();
        todo!()
    }
}
