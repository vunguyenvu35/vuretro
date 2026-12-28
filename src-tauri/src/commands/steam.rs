//! Steam (STEAM-1 slice 1; INTERFACE-SPEC 2.8): thin commands over `App`'s Steam use cases, the
//! `steam-setup-progress` events (at most four a second) and the quit hook's decision. Every
//! command exists on every build; off macOS `App` has no Steam and answers `unavailable` /
//! `notMac`.

use super::blocking;
use crate::state::Shell;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};
use vuretro_core::service::App;
use vuretro_core::steam::{IssueKind, ProgressGate, SetupProgress, SteamIssue, SteamState};
use vuretro_core::steam_opening::{OpeningTick, SteamPageStatus, SteamSign};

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
pub async fn steam_status(
    app: AppHandle,
    shell: State<'_, Shell>,
) -> Result<SteamPageStatus, String> {
    let core = shell.app.clone();
    let home = home(&app);
    let status = blocking(move || core.steam_status()).await?;
    Ok(status_for_page(status, home.as_deref()))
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
        .map(|status| status_for_page(status, home.as_deref()))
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
            || pressed_steam(&app, &core, || core.open_steam()),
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

/// Sends what is new about Steam to the page, one status after the other: the lock is held while it
/// is made and sent, so a later one never arrives first (tech design STEAM-STARTING-1, R4).
pub struct Publisher(Mutex<()>);

impl Publisher {
    pub const fn new() -> Publisher {
        Publisher(Mutex::new(()))
    }

    pub fn publish<S>(&self, news: impl FnOnce() -> Option<S>, send: impl FnOnce(S)) {
        let _one = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(status) = news() {
            send(status);
        }
    }
}

impl Default for Publisher {
    fn default() -> Self {
        Publisher::new()
    }
}

/// The one way of a `steam-state` event.
static PUBLISH: Publisher = Publisher::new();

/// Send the page the status that `news` gives.
fn publish(app: &AppHandle, news: impl FnOnce() -> Option<SteamPageStatus>) {
    PUBLISH.publish(news, |status| {
        let _ = app.emit("steam-state", status_for_page(status, home(app).as_deref()));
    });
}

/// The status as the page gets it: the log of a failed opening with the home folder written `~`.
pub fn status_for_page(
    mut status: SteamPageStatus,
    home: Option<&std::path::Path>,
) -> SteamPageStatus {
    if let Some(end) = &mut status.open_end {
        let shown = |log: &String| super::launch::shown_path(std::path::Path::new(log), home);
        end.log_shown = end.log.as_ref().map(shown);
    }
    status
}

/// Do a press. A panic in it ended the opening it began (`App` sees to that): `tell` lets the page
/// know, then the panic goes on.
pub fn pressed<T>(press: impl FnOnce() -> T, tell: impl FnOnce()) -> T {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(press)) {
        Ok(done) => done,
        Err(panic) => {
            tell();
            std::panic::resume_unwind(panic)
        }
    }
}

/// `pressed` for the app's own Steam.
pub fn pressed_steam<T>(app: &AppHandle, core: &App, press: impl FnOnce() -> T) -> T {
    pressed(press, || publish(app, || core.steam_news()))
}

/// The page drew the notice, or its failure card was closed or replaced.
#[tauri::command]
pub async fn steam_sign_shown(
    shell: State<'_, Shell>,
    sign: SteamSign,
    id: Option<u64>,
) -> Result<(), String> {
    let core = shell.app.clone();
    blocking(move || core.steam_sign_shown(sign, id)).await
}

/// At least this long between two looks for Steam's window, however long a look takes (W4).
pub const LOOK_PAUSE: Duration = Duration::from_millis(100);
/// With nothing to watch the thread waits for a wake; this is only a bound.
const NOTHING_TO_WATCH: Duration = Duration::from_secs(3600);

/// Wakes the thread of the opening: a press, or a start by Play.
static OPENING: Waker = Waker::new();

/// A page that could not be told is told again after this long.
const TELL_AGAIN: Duration = Duration::from_secs(1);

/// The thread of the opening: `tick` when it is due, `tell` when it changed something. A `tell`
/// that panics is tried again (R8b). It ends when `tick` gives `None` (tests).
pub fn follow_opening(
    waker: &Waker,
    mut tick: impl FnMut() -> Option<OpeningTick>,
    tell: impl Fn(),
) {
    let mut untold = false;
    while let Some(done) = tick() {
        untold |= done.changed;
        if untold {
            untold = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&tell)).is_err();
        }
        // a wake does not cut this one short
        std::thread::sleep(LOOK_PAUSE);
        let mut next = done.next.unwrap_or(NOTHING_TO_WATCH);
        if untold {
            next = next.min(TELL_AGAIN);
        }
        waker.wait(next.saturating_sub(LOOK_PAUSE));
    }
}

/// Follow the openings of Steam, and tell the page at once what a press changed.
fn watch_openings(app: AppHandle, core: Arc<App>) {
    let (to, of) = (app.clone(), Arc::downgrade(&core));
    core.on_steam_news(move || {
        if let Some(core) = of.upgrade() {
            publish(&to, || core.steam_news());
        }
        OPENING.wake();
    });
    std::thread::spawn(move || {
        let tick = || {
            let tick = std::panic::AssertUnwindSafe(|| core.steam_opening_tick());
            // `App` catches a look that panics; this keeps the thread alive for anything else
            Some(std::panic::catch_unwind(tick).unwrap_or(OpeningTick {
                changed: true,
                next: Some(Duration::from_secs(1)),
            }))
        };
        follow_opening(&OPENING, tick, || publish(&app, || core.steam_news()));
    });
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
    watch_openings(app.clone(), core.clone());
    std::thread::spawn(move || {
        let short = std::time::Duration::from_secs(10);
        let mut woke = false;
        loop {
            // the games' look first: a game Steam added counts in the status sent next
            // (TA ruling 3; the first look only learns what is there, TA review S4)
            if core.steam_games_tick() {
                let _ = app.emit(super::steam_library::GAMES_CHANGED, ());
            }
            // the look can take seconds (the sign-in check): the lock is taken after it
            if let Some(seen) = core.steam_watched_look() {
                publish(&app, || core.steam_news_of(seen));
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

    // ---- STEAM-STARTING-1 run 2 (S5) ----

    // R4: a status that is made later is never sent earlier
    #[test]
    fn two_threads_send_the_page_their_states_in_order() {
        let (publisher, made, sent) = (Publisher::new(), Mutex::new(0), Mutex::new(Vec::new()));
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..50 {
                        let news = || {
                            let mut made = made.lock().unwrap();
                            *made += 1;
                            Some(*made)
                        };
                        publisher.publish(news, |n: i32| {
                            std::thread::sleep(Duration::from_micros(n as u64 % 3 * 50));
                            sent.lock().unwrap().push(n);
                        });
                    }
                });
            }
        });
        let sent = sent.into_inner().unwrap();
        assert_eq!(sent, (1..=200).collect::<Vec<_>>());
    }

    #[test]
    fn nothing_new_sends_nothing() {
        Publisher::new().publish(|| None::<i32>, |_| panic!("sent"));
    }

    // W4: looks never follow each other without a pause, not even when they are slow or woken
    #[test]
    fn two_looks_for_the_window_are_at_least_100_ms_apart() {
        let waker = Waker::new();
        let mut ended: Option<Instant> = None;
        let mut pauses = Vec::new();
        let tick = || {
            pauses.extend(ended.map(|e| e.elapsed()));
            waker.wake();
            ended = Some(Instant::now());
            (pauses.len() < 4).then_some(OpeningTick {
                changed: false,
                next: Some(Duration::ZERO),
            })
        };
        follow_opening(&waker, tick, || panic!("nothing changed"));
        assert_eq!(pauses.len(), 4);
        assert!(pauses.iter().all(|p| *p >= LOOK_PAUSE), "{pauses:?}");
    }

    #[test]
    fn the_thread_of_the_opening_tells_changes_and_sleeps_until_it_is_woken() {
        let waker = Arc::new(Waker::new());
        let told = std::cell::Cell::new(0);
        let mut ticks = 0;
        let began = Instant::now();
        let tick = || {
            ticks += 1;
            if ticks == 1 {
                let waker = waker.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(400));
                    waker.wake();
                });
            }
            (ticks < 3).then_some(OpeningTick {
                changed: ticks == 1,
                // the first time there is nothing to watch
                next: (ticks == 2).then_some(Duration::from_millis(1)),
            })
        };
        follow_opening(&waker, tick, || told.set(told.get() + 1));
        assert_eq!((ticks, told.get()), (3, 1));
        let took = began.elapsed();
        assert!(took >= Duration::from_millis(400), "{took:?}");
        assert!(took < Duration::from_secs(20), "{took:?}");
    }

    // R8b: a page that could not be told is told again, and the thread lives
    #[test]
    fn a_telling_that_panics_is_tried_again_within_a_second() {
        let waker = Waker::new();
        let tries = std::cell::RefCell::new(Vec::new());
        let mut ticks = 0;
        let tick = || {
            ticks += 1;
            // only the first tick has news, and it leaves nothing to watch
            (ticks < 4).then(|| OpeningTick {
                changed: ticks == 1,
                next: (ticks > 1).then_some(Duration::ZERO),
            })
        };
        follow_opening(&waker, tick, || {
            tries.borrow_mut().push(Instant::now());
            assert!(tries.borrow().len() > 1, "the page cannot be told");
        });
        let tries = tries.into_inner();
        assert_eq!(tries.len(), 2, "told once it worked, and not again");
        let gap = tries[1] - tries[0];
        assert!(gap < Duration::from_secs(5), "{gap:?}");
    }

    // C8
    #[test]
    fn a_panic_in_a_press_is_told_and_goes_on() {
        let told = std::cell::Cell::new(false);
        let press = || pressed(|| panic!("a bug in the start"), || told.set(true));
        let done: Result<(), _> = std::panic::catch_unwind(std::panic::AssertUnwindSafe(press));
        assert!(done.is_err() && told.get());
        assert_eq!(pressed(|| 7, || panic!("told")), 7);
    }

    #[test]
    fn a_failed_opening_shows_its_log_under_home_with_a_tilde() {
        use vuretro_core::steam::SteamStatus;
        use vuretro_core::steam_opening::{EngineNotice, OpenEnd, OpenResult};
        let page = |log: Option<&str>| {
            let status = SteamPageStatus {
                steam: SteamStatus::unavailable(),
                seq: 7,
                opening: None,
                open_end: Some(OpenEnd {
                    id: 1,
                    result: OpenResult::Closed,
                    log: log.map(String::from),
                    log_shown: None,
                }),
                engine_notice: EngineNotice::None,
            };
            status_for_page(status, Some(std::path::Path::new("/Users/me")))
        };
        let v = serde_json::to_value(page(Some("/Users/me/logs/steam.log"))).unwrap();
        assert_eq!(v["openEnd"]["log"], "/Users/me/logs/steam.log");
        assert_eq!(v["openEnd"]["logShown"], "~/logs/steam.log");
        assert_eq!(page(None).open_end.unwrap().log_shown, None);
    }

    #[test]
    fn the_page_names_the_signs_as_the_contract_does() {
        let sign = |s: &str| serde_json::from_value::<SteamSign>(s.into()).ok();
        assert_eq!(sign("notice"), Some(SteamSign::Notice));
        assert_eq!(sign("failure"), Some(SteamSign::Failure));
        assert_eq!(sign("other"), None);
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
