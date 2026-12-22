//! Play through Steam (STEAM-1 slice 3, ADR-010; tech design 6.2): the one playing slot is taken
//! at once and held through the wait for Steam, the game is followed by its own processes, and
//! its play time, Stop and quick exit go through the same `begin` / `watch` / `finish` as every
//! other game. Steam alone never enters here: it holds no lock and adds no time.

use super::{App, Running};
use crate::steam_play::{IssueKind, SteamIssue, SteamPlayHost};

/// The claim slice 1's Steam setup holds while it runs (SEAM: `service::steam::CLAIM`).
const SETUP_CLAIM: &str = "steam";

impl App {
    /// Let the app play Steam games (macOS builds).
    pub fn with_steam_play(mut self, host: Box<dyn SteamPlayHost>) -> Self {
        self.steam_play = Some(host);
        self
    }

    /// Play the Steam game of `key` (`steam:<appid>`): wait for Steam (starting it if needed),
    /// start the game through it and follow it. `log` gets the lines L1-L3 for `pc-preparing`.
    /// `Ok(None)`: it already ended. Hand the `Running` to [`App::watch`] as for any game.
    pub fn play_steam_game(
        &self,
        key: &str,
        log: &dyn Fn(&str),
    ) -> Result<Option<Running>, SteamIssue> {
        let _ = (key, log, SETUP_CLAIM, IssueKind::Other);
        todo!()
    }
}
