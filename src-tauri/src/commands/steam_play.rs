//! Play through Steam (STEAM-1 slice 3; INTERFACE-SPEC 2.8, ADR-010 I1). The page never calls
//! `play_steam_game` itself: `api.launchGame(path)` routes a `steam:` path here. The waits are told
//! with the existing `pc-preparing` lines (L1-L3) and `pc-prepared`; the game is then watched as
//! any game (`game-event`, `game-exited` unchanged, ADR-007). Its window is not raised: that would
//! raise Steam's, a Wine program too (tech design 6.4).

use super::blocking;
use super::launch::Prepared;
use crate::state::Shell;
use tauri::{AppHandle, Emitter, Manager, State};
use vuretro_core::steam_play::{IssueKind, SteamIssue};

/// The issue as the page gets it: the log path also with the home folder written `~`.
pub fn for_page(mut issue: SteamIssue, home: Option<&std::path::Path>) -> SteamIssue {
    issue.log_shown = issue
        .log
        .as_deref()
        .map(|log| super::launch::shown_path(std::path::Path::new(log), home));
    issue
}

#[tauri::command]
pub async fn play_steam_game(
    app: AppHandle,
    shell: State<'_, Shell>,
    key: String,
) -> Result<(), SteamIssue> {
    let core = shell.app.clone();
    let events = app.clone();
    let home = app.path().home_dir().ok();
    let played = blocking(move || {
        let played = core.play_steam_game(&key, &|line| {
            let _ = events.emit("pc-preparing", line);
        });
        let _ = events.emit("pc-prepared", Prepared { base_step: false });
        played
    })
    .await
    .map_err(|_| SteamIssue::new(IssueKind::Other))?;
    let running = played.map_err(|e| for_page(e, home.as_deref()))?;
    super::launch::watch(&app, &shell, running);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn every_issue_kind_has_its_contract_name() {
        let names = [
            (IssueKind::NotMac, "notMac"),
            (IssueKind::Busy, "busy"),
            (IssueKind::NotSetUp, "notSetUp"),
            (IssueKind::NoSpace, "noSpace"),
            (IssueKind::EngineDownload, "engineDownload"),
            (IssueKind::InstallerDownload, "installerDownload"),
            (IssueKind::InstallerUnverified, "installerUnverified"),
            (IssueKind::InstallFailed, "installFailed"),
            (IssueKind::SteamDidNotStart, "steamDidNotStart"),
            (IssueKind::NoWindow, "noWindow"),
            (IssueKind::NotReady, "notReady"),
            (IssueKind::NotSignedIn, "notSignedIn"),
            (IssueKind::NotInstalled, "notInstalled"),
            (IssueKind::GameDidNotStart, "gameDidNotStart"),
            (IssueKind::Cancelled, "cancelled"),
            (IssueKind::Other, "other"),
        ];
        for (kind, name) in names {
            let json = serde_json::to_value(for_page(SteamIssue::new(kind), None)).unwrap();
            assert_eq!(
                json,
                serde_json::json!({"kind": name, "log": null, "logShown": null}),
                "{name}"
            );
        }
    }

    #[test]
    fn the_log_is_shown_with_the_home_folder_as_a_tilde() {
        let issue = SteamIssue::new(IssueKind::NotReady)
            .with_log("/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/steam.log");
        let json = serde_json::to_value(for_page(issue, Some(Path::new("/Users/me")))).unwrap();
        assert_eq!(
            json["log"],
            "/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/steam.log"
        );
        if !cfg!(windows) {
            assert_eq!(
                json["logShown"],
                "~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log"
            );
        }
    }
}
