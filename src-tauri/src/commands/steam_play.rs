//! Play through Steam (STEAM-1 slice 3; INTERFACE-SPEC 2.8, ADR-010 I1). The page never calls
//! `play_steam_game` itself: `api.launchGame(path)` routes a `steam:` path here. The waits are told
//! with the existing `pc-preparing` lines (L1-L3) and `pc-prepared`; the game is then watched as
//! any game (`game-event`, `game-exited` unchanged, ADR-007). Its window is not raised: that would
//! raise Steam's, a Wine program too (tech design 6.4).

use super::blocking;
use super::launch::Prepared;
use super::steam::for_page;
use crate::state::Shell;
use tauri::{AppHandle, Emitter, Manager, State};
use vuretro_core::steam::{IssueKind, SteamIssue};

#[tauri::command]
pub async fn play_steam_game(
    app: AppHandle,
    shell: State<'_, Shell>,
    key: String,
) -> Result<(), SteamIssue> {
    let core = shell.app.clone();
    let events = app.clone();
    // a start begins: the supervisor looks every 10 s from now (Steam's state, the sign-in)
    super::steam::WATCH.wake();
    let home = app.path().home_dir().ok();
    let played = blocking(move || {
        let played = core.play_steam_game(&key, &|line| {
            let _ = events.emit("pc-preparing", line);
        });
        // the game is seen and about to show its window: the app lets Wine have the front
        // (macOS 14+, only while the app is in front); never during Steam's own waits
        yield_if_seen(&played, || crate::front::yield_to_wine_now(&events));
        let _ = events.emit("pc-prepared", Prepared { base_step: false });
        played
    })
    .await
    .map_err(|_| SteamIssue::new(IssueKind::Other))?;
    let running = played.map_err(|e| for_page(e, home.as_deref()))?;
    super::launch::watch(&app, &shell, running, None);
    Ok(())
}

/// Yield the front once, only when the game was seen running (`Ok(Some(_))`): not when it had
/// already ended, nor on a failure or a cancel.
pub fn yield_if_seen<T, E>(played: &Result<Option<T>, E>, yield_now: impl FnOnce()) {
    if matches!(played, Ok(Some(_))) {
        yield_now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // ---- STEAM-KEYFOCUS-1 (tech design 6, T8-T9) ----

    fn yields(played: Result<Option<u8>, SteamIssue>) -> usize {
        let count = std::cell::Cell::new(0);
        yield_if_seen(&played, || count.set(count.get() + 1));
        count.get()
    }

    // T8 (REQ-KEYFOCUS-02, -09)
    #[test]
    fn a_steam_game_yields_once_when_it_is_seen() {
        assert_eq!(yields(Ok(Some(1))), 1);
    }

    // T9 (REQ-KEYFOCUS-02, -09)
    #[test]
    fn a_steam_play_that_failed_was_cancelled_or_already_ended_does_not_yield() {
        assert_eq!(yields(Ok(None)), 0);
        for kind in [
            IssueKind::Cancelled,
            IssueKind::Busy,
            IssueKind::NotSetUp,
            IssueKind::Other,
        ] {
            assert_eq!(yields(Err(SteamIssue::new(kind))), 0);
        }
    }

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
