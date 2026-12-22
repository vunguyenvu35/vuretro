//! Steam games in the library (STEAM-1 slice 2; INTERFACE-SPEC 2.8): `steam_uninstall_game` and
//! the `steam-games-changed` event. Thin: the rules are in `App`.

use crate::state::Shell;
use std::sync::Arc;
use std::time::Duration;
use tauri::{Emitter, State};
use vuretro_core::service::App;
use vuretro_core::steam_library::UninstallIssue;

/// The event that tells the page Steam's manifests changed (it reloads the overview).
pub const GAMES_CHANGED: &str = "steam-games-changed";

/// How often the manifests are looked at. SEAM (slice 1): slice 1's supervisor ticks every 10 s
/// while Steam runs and 60 s otherwise; on merge it calls `App::steam_games_tick` in its own tick
/// and this thread goes.
pub const LOOK_EVERY: Duration = Duration::from_secs(10);

/// The issue as the page gets it: `logShown` is the log with the home folder written `~`.
/// SEAM (slice 1): slice 1's `commands::steam::for_page` does this for `SteamIssue`.
pub fn for_page(mut issue: UninstallIssue, home: Option<&std::path::Path>) -> UninstallIssue {
    issue.log_shown = issue
        .log
        .as_deref()
        .map(|log| super::launch::shown_path(std::path::Path::new(log), home));
    issue
}

/// "Uninstall in Steam…": Steam is asked to uninstall the game and asks the person (D-Q04).
#[tauri::command]
pub async fn steam_uninstall_game(
    shell: State<'_, Shell>,
    key: String,
) -> Result<(), UninstallIssue> {
    let app = shell.app.clone();
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let done = super::blocking(move || app.steam_uninstall_game(&key))
        .await
        .map_err(|_| UninstallIssue::new(vuretro_core::steam_library::UninstallKind::Other))?;
    done.map_err(|i| for_page(i, home.as_deref()))
}

/// Look at Steam's manifests now and then, and tell the page when they changed.
pub fn spawn_games_watch(handle: tauri::AppHandle, app: Arc<App>) {
    // the first look (which only learns what is there) is taken at start, not 10 s later, so a
    // game Steam finishes installing right after vuretro starts still gets its date (TA review S4)
    std::thread::spawn(move || loop {
        if app.steam_games_tick() {
            let _ = handle.emit(GAMES_CHANGED, ());
        }
        std::thread::sleep(LOOK_EVERY);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use vuretro_core::model::GameView;
    use vuretro_core::steam_library::{SteamEntry, UninstallKind};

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
    fn an_uninstall_issue_for_the_page_shows_its_log_under_home_with_a_tilde() {
        let mut i = UninstallIssue::new(UninstallKind::SteamDidNotStart);
        i.log =
            Some("/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/steam.log".into());
        let p = for_page(i, Some(std::path::Path::new("/Users/me")));
        let v = serde_json::to_value(&p).unwrap();
        assert_eq!(v["kind"], "steamDidNotStart");
        if !cfg!(windows) {
            assert_eq!(
                v["logShown"],
                "~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log"
            );
        }
        let none = for_page(
            UninstallIssue::new(UninstallKind::NotInstalled),
            Some(std::path::Path::new("/Users/me")),
        );
        assert!(serde_json::to_value(&none).unwrap()["logShown"].is_null());
    }

    #[test]
    fn the_event_name_is_the_contracts() {
        assert_eq!(GAMES_CHANGED, "steam-games-changed");
    }
}
