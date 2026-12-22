//! Use cases of the Steam games in the library (STEAM-1 slice 2, ADR-010): the games themselves,
//! "Uninstall in Steam…" and the look that tells the page the manifests changed.

use super::App;
use crate::ports::SteamLibrary;
use crate::steam_library::{SteamGame, UninstallIssue};
use std::collections::HashSet;
use std::path::PathBuf;

/// What the last look at Steam's manifests saw.
#[derive(Debug, Default)]
pub(super) struct Seen {
    /// The stamp of the last look; `None` before the first one.
    pub(super) stamp: Option<Option<(u64, usize)>>,
    /// The app IDs listed at the last look; `None` before the first one.
    pub(super) apps: Option<HashSet<u32>>,
}

impl App {
    /// Let the library list the games Steam installed (macOS builds).
    pub fn with_steam_library(mut self, steam: Box<dyn SteamLibrary>) -> Self {
        self.steam_library = Some(steam);
        self
    }

    /// The games Steam installed, each app once (none without Steam).
    pub(super) fn steam_games(&self) -> Vec<SteamGame> {
        todo!()
    }

    /// The folder of a Steam game (for "Show in folder"), from its key.
    pub fn steam_game_dir(&self, key: &str) -> Option<PathBuf> {
        let _ = key;
        todo!()
    }

    /// "Uninstall in Steam…" (REQ-STEAM-13, D-Q04): Steam is asked to uninstall the game and asks
    /// the person; vuretro deletes nothing. A key Steam does not list any more is `notInstalled`.
    pub fn steam_uninstall_game(&self, key: &str) -> Result<(), UninstallIssue> {
        let _ = key;
        todo!()
    }

    /// The supervisor's look at the manifests: `true` when they changed since the last look (the
    /// page then reloads the overview). The first look only learns what is there. A game that
    /// appears after the first look gets its date added (Home's "New").
    pub fn steam_games_tick(&self) -> bool {
        todo!()
    }
}
