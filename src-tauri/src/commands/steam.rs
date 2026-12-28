//! Steam (STEAM-1 slice 1; INTERFACE-SPEC 2.8): thin commands over `App`'s Steam use cases, the
//! `steam-setup-progress` events (at most four a second) and the quit hook's decision. Every
//! command exists on every build; off macOS `App` has no Steam and answers `unavailable` /
//! `notMac`.

use super::blocking;
use crate::state::Shell;
use serde::Serialize;
use std::sync::Mutex;
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager, State};
use vuretro_core::steam::{
    IssueKind, ProgressGate, SetupProgress, SteamIssue, SteamState,
};
use vuretro_core::steam_opening::SteamPageStatus;

/// `steam_space`'s reply.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Space {
    pub bytes: u64,
}

/// `remove_steam`'s reply.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Freed {
    pub freed: u64,
}

fn home(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().home_dir().ok()
}

/// The thread of a command failed: `other` (no raw text goes to the page).
fn joined(_: String) -> SteamIssue {
    SteamIssue::new(IssueKind::Other)
}

/// The state of Steam now (one look at its processes; no Wine process is started).
#[tauri::command]
pub async fn steam_status(shell: State<'_, Shell>) -> Result<SteamPageStatus, String> {
    let core = shell.app.clone();
    blocking(move || core.steam_status()).await
}

/// Set Steam up, or finish a setup that stopped. Each step goes to the page as
/// `steam-setup-progress`, at most four a second.
#[tauri::command]
pub async fn setup_steam(
    app: AppHandle,
    shell: State<'_, Shell>,
) -> Result<SteamPageStatus, SteamIssue> {
    let core = shell.app.clone();
    let page = app.clone();
    WATCH.wake();
    let done = blocking(move || {
        let gate = Mutex::new(ProgressGate::default());
        let started = Instant::now();
        core.setup_steam(&|step, percent| {
            let now = started.elapsed().as_millis() as u64;
            if gate.lock().unwrap().admit(step, percent, now) {
                let _ = page.emit("steam-setup-progress", SetupProgress { step, percent });
            }
        })
    })
    .await;
    let home = home(&app);
    done.map_err(joined)?
        .map_err(|i| for_page(i, home.as_deref()))
}

/// Stop the setup at the next step boundary.
#[tauri::command]
pub fn cancel_steam_setup(shell: State<'_, Shell>) {
    shell.app.cancel_steam_setup();
}

/// Open Steam: start it with its window, or ask the running one to show it. On macOS 14 and later
/// its window can only come in front of the app when the app yields to it, as Play does.
#[tauri::command]
pub async fn open_steam(app: AppHandle, shell: State<'_, Shell>) -> Result<(), SteamIssue> {
    let core = shell.app.clone();
    let home = home(&app);
    WATCH.wake();
    blocking(move || {
        open_in_front(
            || crate::front::yield_to_wine_now(&app),
            || core.open_steam(),
            || crate::front::keep_yielding_to_wine(app.clone()),
        )
    })
    .await
    .map_err(joined)?
    .map_err(|i| for_page(i, home.as_deref()))
}

/// The steps of Open Steam: yield the front (a running Steam asks for it at once), open, then
/// keep the yield alive for a Steam that takes longer; not when it could not be opened.
pub fn open_in_front<E>(
    yield_now: impl FnOnce(),
    open: impl FnOnce() -> Result<(), E>,
    renew: impl FnOnce(),
) -> Result<(), E> {
    yield_now();
    open()?;
    renew();
    Ok(())
}

/// The space the Steam setup takes, with its games.
#[tauri::command]
pub async fn steam_space(shell: State<'_, Shell>) -> Result<Space, String> {
    let core = shell.app.clone();
    blocking(move || Space {
        bytes: core.steam_space(),
    })
    .await
}

/// Remove Steam with its games and its saved login (refused while busy).
#[tauri::command]
pub async fn remove_steam(app: AppHandle, shell: State<'_, Shell>) -> Result<Freed, SteamIssue> {
    let core = shell.app.clone();
    let home = home(&app);
    blocking(move || core.remove_steam())
        .await
        .map_err(joined)?
        .map(|freed| Freed { freed })
        .map_err(|i| for_page(i, home.as_deref()))
}

/// How long the supervisor waits between two looks: often while Steam or its setup runs.
pub fn watch_gap(state: SteamState) -> std::time::Duration {
    use SteamState::*;
    match state {
        SettingUp | Starting | SignedOut | Ready | Stopping => std::time::Duration::from_secs(10),
        _ => std::time::Duration::from_secs(60),
    }
}

/// The supervisor thread (tech design 4.4): `steam-state` to the page when the state changed, and
/// `steam-games-changed` when Steam's manifests changed (slice 2).
/// Not started when this build has no Steam.
pub fn watch(app: AppHandle, core: std::sync::Arc<vuretro_core::service::App>) {
    // no probe here (this runs on the main thread): only whether a Steam is plugged in
    if !core.has_steam() {
        return;
    }
    std::thread::spawn(move || {
        let short = std::time::Duration::from_secs(10);
        let mut woke = false;
        loop {
            // the games' look first: a game Steam added counts in the status sent next
            // (TA ruling 3; the first look only learns what is there, TA review S4)
            if core.steam_games_tick() {
                let _ = app.emit(super::steam_library::GAMES_CHANGED, ());
            }
            if let Some(status) = core.steam_tick() {
                let _ = app.emit("steam-state", status);
            }
            // every 10 s while Steam or its setup runs, 60 s otherwise; a setup or a start that
            // begins wakes the thread (WATCH), and the next look comes 10 s later
            let mut gap = core.steam_last_state().map_or(short, watch_gap);
            if woke {
                gap = gap.min(short);
            }
            woke = WATCH.wait(gap);
        }
    });
}

/// Wakes the supervisor before its gap ends (a setup or a start began: look every 10 s now).
pub struct Waker {
    woken: std::sync::Mutex<bool>,
    cv: std::sync::Condvar,
}

impl Waker {
    pub const fn new() -> Waker {
        Waker {
            woken: std::sync::Mutex::new(false),
            cv: std::sync::Condvar::new(),
        }
    }

    pub fn wake(&self) {
        *self.woken.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.cv.notify_all();
    }

    /// Wait `gap`, or less when woken (a wake before the wait counts); whether it was woken.
    pub fn wait(&self, gap: std::time::Duration) -> bool {
        let woken = self.woken.lock().unwrap_or_else(|e| e.into_inner());
        let (mut woken, _) = self
            .cv
            .wait_timeout_while(woken, gap, |w| !*w)
            .unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *woken)
    }
}

impl Default for Waker {
    fn default() -> Self {
        Waker::new()
    }
}

/// The supervisor's waker.
pub static WATCH: Waker = Waker::new();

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
    if !closed && steam_runs {
        QuitStep::CloseSteamFirst
    } else {
        QuitStep::Proceed
    }
}

/// The issue as the page gets it: `logShown` is the log with the home folder written `~`.
pub fn for_page(mut issue: SteamIssue, home: Option<&std::path::Path>) -> SteamIssue {
    issue.log_shown = issue
        .log
        .as_deref()
        .map(|log| super::launch::shown_path(std::path::Path::new(log), home));
    issue
}

#[cfg(test)]
mod tests {
    use super::*;
    use vuretro_core::steam::IssueKind;

    #[test]
    fn the_supervisor_looks_often_only_while_steam_or_its_setup_runs() {
        assert_eq!(watch_gap(SteamState::Ready).as_secs(), 10);
        assert_eq!(watch_gap(SteamState::SettingUp).as_secs(), 10);
        assert_eq!(watch_gap(SteamState::Stopped).as_secs(), 60);
        assert_eq!(watch_gap(SteamState::NotSetUp).as_secs(), 60);
    }

    // STEAM-DOCK-2, K24 (REQ-STEAMPATCH-24): the front is given up before Steam is asked, and
    // kept on offer only when Steam was started or asked
    #[test]
    fn open_steam_yields_the_front_first_and_renews_it_only_when_steam_opens() {
        let steps = |opened: Result<(), SteamIssue>| {
            let seen = std::cell::RefCell::new(Vec::new());
            let done = open_in_front(
                || seen.borrow_mut().push("yield"),
                || {
                    seen.borrow_mut().push("open");
                    opened
                },
                || seen.borrow_mut().push("renew"),
            );
            (done.is_ok(), seen.into_inner())
        };
        assert_eq!(steps(Ok(())), (true, vec!["yield", "open", "renew"]));
        for kind in [IssueKind::NotSetUp, IssueKind::SteamDidNotStart] {
            assert_eq!(
                steps(Err(SteamIssue::new(kind))),
                (false, vec!["yield", "open"])
            );
        }
    }

    // TA conformance should-fix 4: a setup that starts is looked at within 10 s, not 60 s
    #[test]
    fn the_supervisor_wakes_when_a_setup_or_a_start_begins() {
        let w = std::sync::Arc::new(Waker::new());
        let waker = w.clone();
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            waker.wake();
        });
        let started = std::time::Instant::now();
        w.wait(std::time::Duration::from_secs(20));
        t.join().unwrap();
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        // a wake before the wait is not lost
        w.wake();
        let started = std::time::Instant::now();
        w.wait(std::time::Duration::from_secs(20));
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }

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
