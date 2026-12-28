//! Steam games in the library (STEAM-1 slice 2; INTERFACE-SPEC 2.8): `steam_uninstall_game` and
//! the `steam-games-changed` event, which slice 1's supervisor (`steam::watch`) sends. Thin: the
//! rules are in `App`.

use super::steam::for_page;
use crate::state::Shell;
use tauri::{AppHandle, Manager, State};
use vuretro_core::steam::{IssueKind, SteamIssue};

/// The event that tells the page Steam's manifests changed (it reloads the overview).
pub const GAMES_CHANGED: &str = "steam-games-changed";

/// "Uninstall in Steam…": Steam is asked to uninstall the game and asks the person (D-Q04).
#[tauri::command]
pub async fn steam_uninstall_game(
    app: AppHandle,
    shell: State<'_, Shell>,
    key: String,
) -> Result<(), SteamIssue> {
    let core = shell.app.clone();
    let home = app.path().home_dir().ok();
    // Steam may start for the request: the supervisor looks every 10 s from now
    super::steam::WATCH.wake();
    let events = app.clone();
    let press =
        move || super::steam::pressed_steam(&events, &core, || core.steam_uninstall_game(&key));
    let done = super::blocking(press)
        .await
        .map_err(|_| SteamIssue::new(IssueKind::Other))?;
    done.map_err(|i| for_page(i, home.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vuretro_core::model::GameView;
    use vuretro_core::steam_library::SteamEntry;

    fn view(steam: Option<SteamEntry>) -> GameView {
        GameView {
            system: "windows".into(),
            title: "Portal 2".into(),
            path: "steam:620".into(),
            size: 1,
            last_played: 0,
            play_secs: 0,
            favorite: false,
            blocked: None,
            imported: false,
            identified: false,
            renamed: false,
            original_title: "Portal 2".into(),
            duplicate: false,
            tags: vec![],
            core: None,
            added_at: 0,
            source: steam.map(|_| "steam"),
            steam,
        }
    }

    #[test]
    fn a_game_view_carries_its_source_and_steam_entry_in_snake_case() {
        let v = serde_json::to_value(view(Some(SteamEntry {
            app_id: 620,
            playable: false,
        })))
        .unwrap();
        assert_eq!(v["source"], "steam");
        assert_eq!(v["steam"]["app_id"], 620);
        assert_eq!(v["steam"]["playable"], false);
        let v = serde_json::to_value(view(None)).unwrap();
        assert!(v["source"].is_null() && v["steam"].is_null());
    }

    #[test]
    fn the_event_name_is_the_contracts() {
        assert_eq!(GAMES_CHANGED, "steam-games-changed");
    }
}
