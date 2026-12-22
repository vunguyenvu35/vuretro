//! Steam (STEAM-1 slice 1; INTERFACE-SPEC 2.8): thin commands over `App`'s Steam use cases, the
//! `steam-setup-progress` events (at most four a second) and the quit hook's decision. Every
//! command exists on every build; off macOS `App` has no Steam and answers `unavailable` /
//! `notMac`.

use vuretro_core::steam::SteamIssue;

/// What the app does with a request to quit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitStep {
    /// Quit now.
    Proceed,
    /// Keep the app alive, hide its windows, close Steam on a thread, then quit.
    CloseSteamFirst,
}

/// The decision for one `ExitRequested`: `closed` is set once Steam was closed (the second
/// request passes), `steam_runs` says a process of the Steam prefix runs.
pub fn quit_step(closed: bool, steam_runs: bool) -> QuitStep {
    let _ = (closed, steam_runs);
    todo!()
}

/// The issue as the page gets it: `logShown` is the log with the home folder written `~`.
pub fn for_page(issue: SteamIssue, home: Option<&std::path::Path>) -> SteamIssue {
    let _ = home;
    issue
}

#[cfg(test)]
mod tests {
    use super::*;
    use vuretro_core::steam::IssueKind;

    #[test]
    fn quitting_closes_steam_first_only_once_and_only_when_it_runs() {
        assert_eq!(quit_step(false, false), QuitStep::Proceed);
        assert_eq!(quit_step(false, true), QuitStep::CloseSteamFirst);
        assert_eq!(
            quit_step(true, true),
            QuitStep::Proceed,
            "the second request passes"
        );
        assert_eq!(quit_step(true, false), QuitStep::Proceed);
    }

    #[test]
    fn an_issue_for_the_page_shows_the_log_under_home_with_a_tilde() {
        let i = SteamIssue::new(IssueKind::SteamDidNotStart)
            .with_log("/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/steam.log");
        let p = for_page(i, Some(std::path::Path::new("/Users/me")));
        assert_eq!(
            p.log_shown.as_deref(),
            Some("~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log")
        );
        let v = serde_json::to_value(&p).unwrap();
        assert_eq!(v["kind"], "steamDidNotStart");
        assert_eq!(
            v["logShown"],
            "~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log"
        );
        let none = for_page(
            SteamIssue::new(IssueKind::Busy),
            Some(std::path::Path::new("/Users/me")),
        );
        assert_eq!(none.log_shown, None);
        assert!(serde_json::to_value(&none).unwrap()["logShown"].is_null());
    }
}
