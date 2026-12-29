use super::blocking;
use crate::front::{Area, Centre, Display, Round};
use crate::platform;
use crate::state::Shell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, Manager, State};
use vuretro_core::model::{NativeGame, NativeGameView};
use vuretro_core::pcprofile::PcBaseStatus;
use vuretro_core::quickexit::Cause;
use vuretro_core::service::{Ended, Running};
use vuretro_library::adapters::{LINE_BASE_AGAIN, LINE_BASE_SKIPPED, LINE_BASE_STEP};
use vuretro_library::adapters::{LINE_DXVK_NOT_ADDED, LINE_PARTS_LEFT, LINE_PARTS_NOT_CHANGED};

/// The payload of `pc-prepared`: whether a base step (the Windows runtimes) was tried in this run.
/// The page shows the failure notice only when it is `true`; a listener may ignore the payload.
#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prepared {
    pub base_step: bool,
}

/// The payload of `game-exited` (ADR-007, ADR-017): `{"quickExit": null, "graphics": null}` for
/// every game, with two exceptions. A Windows game that closed by itself right after it started
/// says how long it ran, why it likely closed and where its log is. A Windows game whose graphics
/// parts could not be changed says so. No exit code and no line of the log is ever in it
/// (REQ-QEXIT-10).
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exited {
    pub quick_exit: Option<QuickExitPayload>,
    pub graphics: Option<Graphics>,
}

/// What the person is told about a game's graphics parts when it has ended (REN-04).
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Graphics {
    /// The path the page launched (the library key of the game).
    pub game: String,
    /// One of the three sentences, whole.
    pub text: &'static str,
}

/// The sentences that are told with the end of the game, not while it is set up.
const HELD_BACK: [&str; 3] = [LINE_DXVK_NOT_ADDED, LINE_PARTS_NOT_CHANGED, LINE_PARTS_LEFT];

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickExitPayload {
    /// The path the page launched (the library key of the game).
    pub game: String,
    pub run_secs: u64,
    pub cause: CauseName,
    /// The OnlineFix files found, as on disk; empty for the other causes.
    pub files: Vec<String>,
    /// The log of that launch, for "Show in folder".
    pub log: String,
    /// The same path with the home folder as `~`, to show.
    pub log_shown: String,
}

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CauseName {
    OnlineFix,
    SteamClient,
    Unknown,
}

impl Exited {
    pub fn new(ended: &Ended, home: Option<&std::path::Path>, graphics: Option<Graphics>) -> Self {
        let quick_exit = ended.quick_exit.as_ref().map(|q| {
            let (cause, files) = match &q.cause {
                Cause::OnlineFix(files) => (CauseName::OnlineFix, files.clone()),
                Cause::SteamClient => (CauseName::SteamClient, Vec::new()),
                Cause::Unknown => (CauseName::Unknown, Vec::new()),
            };
            QuickExitPayload {
                game: q.game.clone(),
                run_secs: q.run_secs,
                cause,
                files,
                log: q.log.to_string_lossy().into_owned(),
                log_shown: shown_path(&q.log, home),
            }
        });
        Exited {
            quick_exit,
            graphics,
        }
    }
}

/// `path` with the home folder written `~` (macOS and Linux); as it is on Windows, or when it is
/// not under the home folder.
pub fn shown_path(path: &std::path::Path, home: Option<&std::path::Path>) -> String {
    let full = path.to_string_lossy().into_owned();
    if cfg!(windows) {
        return full;
    }
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) if !rest.as_os_str().is_empty() => format!("~/{}", rest.to_string_lossy()),
        _ => full,
    }
}

/// Whether a line of a preparation says a base verb was run or skipped for a missing tool.
pub fn is_base_step_line(line: &str) -> bool {
    line == LINE_BASE_STEP || line == LINE_BASE_AGAIN || line.starts_with(LINE_BASE_SKIPPED)
}

/// Watch the game on its own thread, passing on what it reports, then tell the page it ended.
/// The keys that stop the open game from anywhere (a Windows game has no window to close, and
/// its window hides the one of the app). Taken only while a game is open.
pub const STOP_KEYS: &str = "CommandOrControl+Alt+Q";

pub(crate) fn watch(
    app: &AppHandle,
    shell: &Shell,
    running: Option<Running>,
    graphics: Option<Graphics>,
) {
    let Some(running) = running else { return };
    STARTS.fetch_add(1, Ordering::SeqCst);
    let (app, core) = (app.clone(), shell.app.clone());
    // if another program holds the keys, the Stop button is still there
    let shortcut = tauri_plugin_global_shortcut::GlobalShortcutExt::global_shortcut(&app)
        .register(STOP_KEYS)
        .is_ok();
    std::thread::spawn(move || {
        // what the game reports while it plays (save slots used, screenshots, play time) goes
        // to the page as it happens
        let ended = core.watch(running, |event| {
            let _ = app.emit("game-event", event);
        });
        STARTS.fetch_add(1, Ordering::SeqCst);
        if shortcut {
            let _ = tauri_plugin_global_shortcut::GlobalShortcutExt::global_shortcut(&app)
                .unregister(STOP_KEYS);
        }
        let home = app.path().home_dir().ok();
        let _ = app.emit(
            "game-exited",
            Exited::new(&ended, home.as_deref(), graphics),
        );
    });
}

#[tauri::command]
pub async fn launch_game(
    app: AppHandle,
    shell: State<'_, Shell>,
    path: String,
    slot: Option<u8>,
) -> Result<(), String> {
    let core = shell.app.clone();
    let events = app.clone();
    let running = blocking(move || {
        // The core is downloaded first when the game needs one that is not here yet
        // (from the offline set when there is one), so Play just works.
        if let Some(stem) = core.core_to_install(&path) {
            let _ = events.emit("core-downloading", stem.as_str());
            core.install_core(&stem, |percent| {
                let _ = events.emit(
                    "core-progress",
                    super::cores::Progress {
                        core: &stem,
                        percent,
                    },
                );
            })
            .map_err(|e| format!("could not get the {stem} core: {e}"))?;
        }
        // A Windows game is set up from its disc the first time (minutes): the page is told
        // what is going on, and Play below finds it ready.
        let (prepared, held) = prepare_step(
            |log| core.prepare_pc(&path, log),
            |line| {
                let _ = events.emit("pc-preparing", line);
            },
            |payload| {
                let _ = events.emit("pc-prepared", payload);
            },
        );
        // a Windows game asks for the front when its window shows: the app lets Wine have it
        // (macOS 14+, only while the app is in front)
        let windows_game = matches!(prepared, Ok(true));
        launch_after_prepare(
            prepared,
            || crate::front::yield_to_wine_now(&events),
            || core.launch_game(path.clone(), slot),
        )
        .map(|running| {
            // the last preparation is the one inside `launch_game`, whose lines the page never got
            let last = running.as_ref().map_or(&[][..], Running::setup_lines);
            let graphics = graphics_of(&path, held, last);
            (running, windows_game, graphics)
        })
    })
    .await??;
    let (running, windows_game, graphics) = running;
    let windows = running
        .as_ref()
        .map(|r| windows_of(r.wine_prefix(), r.zoom(), r.centre()));
    let Windows {
        raise,
        zoom,
        centre,
    } = windows.unwrap_or_default();
    // what `watch` makes of the count; read before it, because the game may end at once
    let start = STARTS.load(Ordering::SeqCst) + 1;
    watch(&app, &shell, running, graphics);
    if let Some(prefix) = raise {
        // a Wine game's window opens behind the app unless it is handed the front
        // the file that says macOS was asked for the permission to move the window (once only)
        let asked = app
            .path()
            .app_data_dir()
            .ok()
            .map(|d| d.join("accessibility-asked"));
        let yielder = app.clone();
        let renew = renewal_for(windows_game, move || {
            crate::front::yield_to_wine_now(&yielder)
        });
        let log = shell.app.paths().native_log();
        std::thread::spawn(move || {
            raise_and_tell(
                || crate::front::raise_wine_game(asked, renew, ours_of(&prefix), !centre),
                || STARTS.load(Ordering::SeqCst) == start,
                &log,
            )
        });
    }
    if let Some(prefix) = zoom {
        // a game that takes the whole display for its window is zoomed to what the screen holds
        // and one that fits is centred, for a game that asks for it
        let place = centre.then(|| Centre {
            displays: displays_of(&app),
            still_runs: Box::new(move || STARTS.load(Ordering::SeqCst) == start),
        });
        std::thread::spawn(move || crate::front::zoom_wine_window(ours_of(&prefix), place));
    }
    Ok(())
}

/// Counts the starts and ends of games: a search for a window belongs to the game that runs now.
static STARTS: AtomicU64 = AtomicU64::new(0);

/// The prefix whose window is looked for after a start: to raise it, and to zoom it.
#[derive(Debug, Default, PartialEq)]
struct Windows {
    raise: Option<PathBuf>,
    zoom: Option<PathBuf>,
    /// The zoom also puts a window that fits in the middle; the raise then leaves its place alone,
    /// so that only one of the two moves it (WIN-41).
    centre: bool,
}

/// Only a game with a prefix of its own has a window to look for: a console game has none.
fn windows_of(prefix: Option<&Path>, zoom: bool, centre: bool) -> Windows {
    let prefix = prefix.map(Path::to_path_buf);
    Windows {
        centre: centre && zoom && prefix.is_some(),
        zoom: prefix.clone().filter(|_| zoom),
        raise: prefix,
    }
}

/// A rectangle of a display in points: Tauri tells it in the pixels of that display.
fn in_points(at: (i32, i32), size: (u32, u32), scale: f64) -> Area {
    Area {
        x: f64::from(at.0) / scale,
        y: f64::from(at.1) / scale,
        width: f64::from(size.0) / scale,
        height: f64::from(size.1) / scale,
    }
}

/// The displays of the machine now; none when they cannot be read (then no window is moved).
fn displays_of(app: &AppHandle) -> Vec<Display> {
    let monitors = app.available_monitors().unwrap_or_default();
    let area = |at: tauri::PhysicalPosition<i32>, size: tauri::PhysicalSize<u32>, scale| {
        in_points((at.x, at.y), (size.width, size.height), scale)
    };
    monitors
        .iter()
        .map(|m| Display {
            whole: area(*m.position(), *m.size(), m.scale_factor()),
            usable: area(m.work_area().position, m.work_area().size, m.scale_factor()),
        })
        .collect()
}

/// The proof that an app is of the game's prefix.
#[cfg(target_os = "macos")]
fn ours_of(prefix: &Path) -> crate::front::Ours {
    let apps = vuretro_library::adapters::PrefixApps::new(prefix);
    Box::new(move |pids| apps.of(pids))
}

#[cfg(not(target_os = "macos"))]
fn ours_of(_prefix: &Path) -> crate::front::Ours {
    Box::new(|_| Vec::new())
}

/// What the game's log says when its window was not brought to the front.
const LINE_NOT_PROVEN: &str =
    "[vuretro] after 60 s no window was proven to be this game's, so none was brought to the front";

/// Run the search for the game's window; when nothing was proven in all its time, the log of that
/// start says so, unless that game has ended or another was started (`newest` is false).
fn raise_and_tell(search: impl FnOnce() -> Round, newest: impl FnOnce() -> bool, log: &Path) {
    if search() == Round::Wait && newest() {
        // a log that cannot be written changes nothing for the game
        let _ = vuretro_core::quickexit::append_line(log, LINE_NOT_PROVEN);
    }
}

/// Do a step that shows the "Setting the game up" card (`work`), then say once that it ended
/// (`prepared`), so that the page takes the card away: after a panic too, which becomes the plain
/// message `broke`. The busy answer says nothing: the card on screen is the one of the earlier run.
fn setup_step<T>(
    broke: &str,
    work: impl FnOnce() -> Result<T, String>,
    prepared: impl FnOnce(&Result<T, String>),
) -> Result<T, String> {
    // `work` is used up by the call, so nothing half done is looked at after a panic
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err(broke.into()));
    if !matches!(&done, Err(e) if e == vuretro_core::service::PC_BUSY) {
        prepared(&done);
    }
    done
}

/// What the person reads when vuretro itself failed while a game was set up for Play (a panic).
const PREPARE_BROKE: &str =
    "Something went wrong in vuretro while setting the game up. Press Play to try again.";

/// Set a game up for Play (`work`, given where its lines go): the page is told the lines
/// (`preparing`), then once that it ended (`prepared`), with whether a base step was tried. When
/// an earlier press of Play is setting this game up, its banner stays.
///
/// A sentence about the graphics parts is not told now, behind the window of the game that opens:
/// it is given back, for the end of the game (ADR-017).
fn prepare_step(
    work: impl FnOnce(&dyn Fn(&str)) -> Result<bool, String>,
    preparing: impl Fn(&str),
    prepared: impl FnOnce(Prepared),
) -> (Result<bool, String>, Option<&'static str>) {
    let base_step = std::cell::Cell::new(false);
    let held = std::cell::Cell::new(None);
    let done = setup_step(
        PREPARE_BROKE,
        || {
            preparing("Starting");
            work(&|line| {
                let line = line.trim();
                base_step.set(base_step.get() || is_base_step_line(line));
                match held_back(line) {
                    Some(said) => held.set(Some(said)),
                    None => preparing(line),
                }
            })
        },
        |_| {
            prepared(Prepared {
                base_step: base_step.get(),
            })
        },
    );
    (done, held.get())
}

/// The sentence about the graphics parts that `line` is, when it is one.
fn held_back(line: &str) -> Option<&'static str> {
    HELD_BACK.into_iter().find(|said| *said == line)
}

/// What the end of the game at `path` says about its graphics parts. One Play prepares twice, and
/// the last preparation decides: what the first one could not do, the second may have done.
/// Only a part that was left is said once, at the change, so there the first one counts too.
/// `first`: the sentence of the first preparation; `last`: the lines of the last one.
fn graphics_of(path: &str, first: Option<&'static str>, last: &[String]) -> Option<Graphics> {
    let text = last
        .iter()
        .rev()
        .find_map(|line| held_back(line.trim()))
        .or(first.filter(|said| *said == LINE_PARTS_LEFT))?;
    Some(Graphics {
        game: path.into(),
        text,
    })
}

/// The steps after a game was prepared: a failed preparation is given back as it is (nothing is
/// yielded or launched); a Windows game made ready (`Ok(true)`) yields the front to Wine, then is
/// launched; any other game is only launched.
pub fn launch_after_prepare<T>(
    prepared: Result<bool, String>,
    yield_now: impl FnOnce(),
    launch: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    if prepared? {
        yield_now();
    }
    launch()
}

/// The renewal of the yield the raise is given: only for a Windows game.
pub fn renewal_for(
    windows_game: bool,
    renew: impl Fn() + Send + 'static,
) -> Option<crate::front::Renewal> {
    windows_game.then(|| Box::new(renew) as crate::front::Renewal)
}

/// Run the installer of a Windows game's disc. The user follows it in its window; the program it
/// leaves becomes the one that Play starts. Gives the name of that program.
#[tauri::command]
pub async fn run_pc_installer(
    app: AppHandle,
    shell: State<'_, Shell>,
    path: String,
) -> Result<String, String> {
    let core = shell.app.clone();
    let events = app.clone();
    blocking(move || {
        run_installer_step(
            || {
                let _ = events.emit("pc-preparing", "Starting");
                core.run_pc_installer(&path, |line| {
                    let _ = events.emit("pc-preparing", line.trim());
                })
            },
            || {
                let _ = events.emit("pc-prepared", Prepared { base_step: false });
            },
        )
    })
    .await?
}

/// What the person reads when vuretro itself failed while the installer ran (a panic).
const INSTALLER_BROKE: &str =
    "Something went wrong in vuretro while the installer was running. Try running the installer again.";

/// Run the installer (`work`), then say once that it ended (`prepared`).
fn run_installer_step(
    work: impl FnOnce() -> Result<String, String>,
    prepared: impl FnOnce(),
) -> Result<String, String> {
    setup_step(INSTALLER_BROKE, work, |_| prepared())
}

/// Try the Windows components of a game again at once (the ones that failed). The page sees the
/// same `pc-preparing` lines and `pc-prepared` as at a launch; the game is not started. Refused
/// with the busy answer, and no event, while a game runs or this game is being set up.
#[tauri::command]
pub async fn retry_pc_base(
    app: AppHandle,
    shell: State<'_, Shell>,
    path: String,
) -> Result<(), String> {
    let core = shell.app.clone();
    let events = app.clone();
    blocking(move || {
        retry_step(
            |log| core.retry_pc_base(&path, log),
            |line| {
                let _ = events.emit("pc-preparing", line);
            },
            |payload| {
                let _ = events.emit("pc-prepared", payload);
            },
        )
    })
    .await?
}

/// What the person reads when vuretro itself failed while the components were tried again.
const RETRY_BROKE: &str =
    "Something went wrong in vuretro while adding the Windows components. Try again.";

/// Try the Windows components again (`work`), with the same calls as [`prepare_step`]; the base
/// step counts only when something was retried.
fn retry_step(
    work: impl FnOnce(&dyn Fn(&str)) -> Result<bool, String>,
    preparing: impl Fn(&str),
    prepared: impl FnOnce(Prepared),
) -> Result<(), String> {
    setup_step(
        RETRY_BROKE,
        || work(&|line| preparing(line.trim())),
        |done| {
            prepared(Prepared {
                base_step: matches!(done, Ok(true)),
            })
        },
    )
    .map(|_| ())
}

/// The Windows components of a game that failed, and whether a log of the tries is kept (read
/// only, from what the game remembers).
#[tauri::command]
pub fn pc_base_status(shell: State<'_, Shell>, path: String) -> PcBaseStatus {
    shell.app.pc_base_status(&path)
}

/// Open a tool of Wine (`registry`, `config`, `console`, `tasks`) in the Windows of a game, to look
/// into it or to change it. It opens in a window of its own.
#[tauri::command]
pub fn run_pc_tool(shell: State<'_, Shell>, path: String, tool: String) -> Result<(), String> {
    shell.app.run_pc_tool(&path, &tool)
}

/// The drives of the Windows of a game besides `C:` (its CD drive...), as lower-case letters.
#[tauri::command]
pub fn pc_drives(shell: State<'_, Shell>, path: String) -> Vec<String> {
    shell.app.pc_drives(&path)
}

/// Open a folder of the Windows of a game in Finder: `c-drive`, `game` (its files) or `data`
/// (everything of it, with its log).
#[tauri::command]
pub fn open_pc_folder(shell: State<'_, Shell>, path: String, which: String) -> Result<(), String> {
    let folder = shell
        .app
        .pc_folder(&path, &which)
        .ok_or("That folder is not there (a game that was not installed here gets its Windows when it is played once)")?;
    platform::open_external(&folder.to_string_lossy());
    Ok(())
}

/// End the game that is open (a Windows game has no window of its own to close).
#[tauri::command]
pub fn stop_game(shell: State<'_, Shell>) -> bool {
    shell.app.stop_game()
}

#[tauri::command]
pub async fn launch_demo(app: AppHandle, shell: State<'_, Shell>) -> Result<(), String> {
    let core = shell.app.clone();
    let running = blocking(move || core.launch_demo()).await??;
    watch(&app, &shell, running, None);
    Ok(())
}

#[tauri::command]
pub fn list_native_games(shell: State<'_, Shell>) -> Vec<NativeGameView> {
    shell.app.native_games_view()
}

#[tauri::command]
pub fn add_native_game(
    shell: State<'_, Shell>,
    name: String,
    exe: String,
    args: Vec<String>,
    cover: Option<String>,
) -> Result<NativeGame, String> {
    shell.app.add_native_game_with(&name, &exe, args, cover)
}

#[tauri::command]
pub fn remove_native_game(shell: State<'_, Shell>, id: String) {
    shell.app.remove_native_game(&id);
}

#[tauri::command]
pub async fn launch_native(
    app: AppHandle,
    shell: State<'_, Shell>,
    id: String,
) -> Result<(), String> {
    let core = shell.app.clone();
    let running = blocking(move || core.launch_native(&id)).await??;
    watch(&app, &shell, running, None);
    Ok(())
}

#[tauri::command]
pub fn found_native_games(shell: State<'_, Shell>) -> Vec<NativeGame> {
    shell.app.found_native_games()
}

#[tauri::command]
pub fn programs_in_folder(shell: State<'_, Shell>, dir: String) -> Result<Vec<NativeGame>, String> {
    shell.app.programs_in_folder(&dir)
}

/// The tools that setting up Road Rash needs and this computer lacks.
#[tauri::command]
pub fn native_tools_missing(shell: State<'_, Shell>) -> Result<Vec<String>, String> {
    shell.app.native_tools_missing()
}

/// Install the missing tools; every line the installer prints goes to the page as
/// `native-install-log`.
#[tauri::command]
pub async fn install_native_tools(app: AppHandle, shell: State<'_, Shell>) -> Result<(), String> {
    let core = shell.app.clone();
    blocking(move || {
        core.install_native_tools(|line| {
            let _ = app.emit("native-install-log", line);
        })
    })
    .await?
}

/// Build Road Rash from its source, import the disc the user chose and add the game to the
/// library; the lines of the build go to the page as `native-install-log`.
#[tauri::command]
pub async fn install_road_rash(
    app: AppHandle,
    shell: State<'_, Shell>,
    disc: String,
) -> Result<NativeGame, String> {
    let core = shell.app.clone();
    blocking(move || {
        core.install_road_rash(&disc, |line| {
            let _ = app.emit("native-install-log", line);
        })
    })
    .await?
}

/// The pictures of the native games that have one, as `data:` URLs by id.
#[tauri::command]
pub fn native_covers(shell: State<'_, Shell>) -> std::collections::HashMap<String, String> {
    use base64::Engine;
    shell
        .app
        .native_games()
        .into_iter()
        .filter_map(|g| {
            let bytes = shell.app.native_cover(&g.id)?;
            let mime = vuretro_core::model::image_mime(&bytes)?;
            let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
            Some((g.id, format!("data:{mime};base64,{b64}")))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lines_of_a_base_step_set_base_step() {
        assert!(is_base_step_line(
            "Adding the Windows runtimes the game needs"
        ));
        assert!(is_base_step_line("Trying the Windows components again"));
        assert!(is_base_step_line("Skipping the Windows components"));
        for other in [
            "Starting",
            "Installing corefonts (winetricks)",
            "Copying the game",
            "",
        ] {
            assert!(!is_base_step_line(other), "{other}");
        }
    }

    // ---- STEAM-KEYFOCUS-1 (tech design 6, T4-T7) ----

    use std::cell::RefCell;

    fn steps(prepared: Result<bool, String>) -> (Result<u8, String>, Vec<&'static str>) {
        let done = RefCell::new(Vec::new());
        let result = launch_after_prepare(
            prepared,
            || done.borrow_mut().push("yield"),
            || {
                done.borrow_mut().push("launch");
                Ok(7)
            },
        );
        (result, done.into_inner())
    }

    // T4 (REQ-KEYFOCUS-01, -09)
    #[test]
    fn a_windows_game_yields_before_it_is_launched() {
        let (result, done) = steps(Ok(true));
        assert_eq!(result, Ok(7));
        assert_eq!(done, vec!["yield", "launch"]);
    }

    // T5 (REQ-KEYFOCUS-04, -09)
    #[test]
    fn a_game_that_is_not_a_windows_game_does_not_yield() {
        let (result, done) = steps(Ok(false));
        assert_eq!(result, Ok(7));
        assert_eq!(done, vec!["launch"]);
    }

    // T6 (REQ-KEYFOCUS-09)
    #[test]
    fn a_failed_prepare_neither_yields_nor_launches() {
        for error in [vuretro_core::service::PC_BUSY.to_string(), "x".to_string()] {
            let (result, done) = steps(Err(error.clone()));
            assert_eq!(result, Err(error));
            assert!(done.is_empty());
        }
    }

    // T7 (REQ-KEYFOCUS-01, -04)
    #[test]
    fn the_raise_renews_the_yield_only_for_a_windows_game() {
        assert!(renewal_for(true, || ()).is_some());
        assert!(renewal_for(false, || ()).is_none());
        // the renewal given is the one passed in
        let called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let seen = called.clone();
        let renew = renewal_for(true, move || {
            seen.store(true, std::sync::atomic::Ordering::SeqCst)
        })
        .unwrap();
        renew();
        assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    }

    // ---- DEF-033: every end of "Run the installer" takes the card away ----

    /// What the person gets when `work` ends, and how many times `pc-prepared` was sent.
    fn installer_step(
        work: impl FnOnce() -> Result<String, String>,
    ) -> (Result<String, String>, usize) {
        let sent = std::cell::Cell::new(0);
        let result = run_installer_step(work, || sent.set(sent.get() + 1));
        (result, sent.get())
    }

    #[test]
    fn a_panic_in_the_installer_step_takes_the_card_away_with_a_plain_message() {
        // caught here too, so that a step that lets the panic through fails on the count
        let sent = std::cell::Cell::new(0);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_installer_step(|| panic!("forced by the test"), || sent.set(sent.get() + 1))
        }));
        assert_eq!(sent.get(), 1, "pc-prepared is sent once after a panic");
        let message = result
            .expect("the panic does not leave the step")
            .expect_err("a panic is a failure");
        assert_eq!(message, INSTALLER_BROKE);
        for raw in ["panic", "task", "forced by the test"] {
            assert!(!message.contains(raw), "{raw} in {message}");
        }
    }

    #[test]
    fn an_installer_that_ends_sends_pc_prepared_once_and_keeps_its_answer() {
        for answer in [Ok("GAME.EXE".to_string()), Err("no installer".to_string())] {
            assert_eq!(installer_step(|| answer.clone()), (answer.clone(), 1));
        }
    }

    #[test]
    fn a_busy_installer_step_sends_nothing() {
        let busy = Err(vuretro_core::service::PC_BUSY.to_string());
        assert_eq!(installer_step(|| busy.clone()), (busy.clone(), 0));
    }

    // ---- PANIC-CARD-1: the same for Play and for "Retry Windows components" ----

    /// What the page is sent during a step, in order: the lines, and `pc-prepared` with its payload.
    #[derive(Default)]
    struct Page(RefCell<Vec<String>>);

    impl Page {
        fn line(&self, line: &str) {
            self.0.borrow_mut().push(line.to_string());
        }
        fn prepared(&self, payload: Prepared) {
            let payload = serde_json::to_string(&payload).unwrap();
            self.0.borrow_mut().push(format!("prepared {payload}"));
        }
        fn sent(&self) -> Vec<String> {
            self.0.borrow().clone()
        }
    }

    const DONE: &str = r#"prepared {"baseStep":false}"#;
    const DONE_WITH_BASE: &str = r#"prepared {"baseStep":true}"#;

    /// Run a step that may let a panic through (`None`), so that the test fails on what was sent.
    fn caught<T>(step: impl FnOnce() -> T) -> Option<T> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(step)).ok()
    }

    fn assert_plain(message: &str) {
        for raw in ["panic", "task", "forced by the test"] {
            assert!(!message.contains(raw), "{raw} in {message}");
        }
    }

    #[test]
    fn a_panic_while_a_game_is_set_up_for_play_takes_the_card_away_with_a_plain_message() {
        // before any base step, and after one was tried: the page is told which
        for (line, done) in [("Copying the game", DONE), (LINE_BASE_STEP, DONE_WITH_BASE)] {
            let page = Page::default();
            let result = caught(|| {
                prepare_step(
                    |log| {
                        log(line);
                        panic!("forced by the test")
                    },
                    |l| page.line(l),
                    |p| page.prepared(p),
                )
            });
            assert_eq!(page.sent(), ["Starting", line, done]);
            assert_eq!(result, Some((Err(PREPARE_BROKE.to_string()), None)));
        }
        assert_plain(PREPARE_BROKE);
    }

    #[test]
    fn a_panic_while_the_components_are_retried_takes_the_card_away_with_a_plain_message() {
        let page = Page::default();
        let result = caught(|| {
            retry_step(
                |log| {
                    log(LINE_BASE_AGAIN);
                    panic!("forced by the test")
                },
                |l| page.line(l),
                |p| page.prepared(p),
            )
        });
        assert_eq!(page.sent(), [LINE_BASE_AGAIN, DONE]);
        assert_eq!(result, Some(Err(RETRY_BROKE.to_string())));
        assert_plain(RETRY_BROKE);
    }

    #[test]
    fn a_setup_for_play_that_ends_or_is_busy_sends_what_it_did_before() {
        let busy = vuretro_core::service::PC_BUSY;
        for (line, answer, sent) in [
            (
                " Copying the game\n",
                Ok(true),
                &["Copying the game", DONE][..],
            ),
            (LINE_BASE_STEP, Ok(true), &[LINE_BASE_STEP, DONE_WITH_BASE]),
            (LINE_BASE_STEP, Err("x"), &[LINE_BASE_STEP, DONE_WITH_BASE]),
            ("", Ok(false), &[DONE]),
            ("", Err(busy), &[]),
        ] {
            let answer: Result<bool, String> = answer.map_err(str::to_string);
            let page = Page::default();
            let (result, held) = prepare_step(
                |log| {
                    if !line.is_empty() {
                        log(line);
                    }
                    answer.clone()
                },
                |l| page.line(l),
                |p| page.prepared(p),
            );
            assert_eq!((result, held), (answer, None));
            assert_eq!(page.sent(), [&["Starting"], sent].concat());
        }
    }

    #[test]
    fn a_retry_that_ends_or_is_busy_sends_what_it_did_before() {
        let busy = vuretro_core::service::PC_BUSY;
        for (line, answer, sent) in [
            (
                LINE_BASE_AGAIN,
                Ok(true),
                &[LINE_BASE_AGAIN, DONE_WITH_BASE][..],
            ),
            (LINE_BASE_AGAIN, Err("x"), &[LINE_BASE_AGAIN, DONE]),
            ("", Ok(false), &[DONE]),
            ("", Err(busy), &[]),
        ] {
            let answer: Result<bool, String> = answer.map_err(str::to_string);
            let page = Page::default();
            let result = retry_step(
                |log| {
                    if !line.is_empty() {
                        log(line);
                    }
                    answer.clone()
                },
                |l| page.line(l),
                |p| page.prepared(p),
            );
            assert_eq!(result, answer.map(|_| ()));
            assert_eq!(page.sent(), sent);
        }
    }

    // ---- PC-QUICKEXIT-1 (ADR-007, tech design 4 and 10 rows 9-10) ----

    use std::path::{Path, PathBuf};
    use vuretro_core::quickexit::{self, Cause, QuickExit};
    use vuretro_core::service::Ended;

    const DATA: &str = "/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/native.log";

    fn bbtag() -> Ended {
        Ended {
            quick_exit: Some(QuickExit {
                game: "/Users/me/Games/roms/pc/BBTAG.iso".into(),
                run_secs: 4,
                cause: Cause::OnlineFix(vec!["OnlineFix.dll".into(), "OnlineFix.ini".into()]),
                log: PathBuf::from(DATA),
            }),
        }
    }

    #[test]
    fn a_game_that_was_not_a_quick_exit_sends_quick_exit_null() {
        let text =
            serde_json::to_string(&Exited::new(&Ended { quick_exit: None }, None, None)).unwrap();
        assert_eq!(text, r#"{"quickExit":null,"graphics":null}"#);
    }

    #[cfg(not(windows))]
    #[test]
    fn the_quick_exit_payload_is_the_one_of_the_contract() {
        let value = serde_json::to_value(Exited::new(&bbtag(), Some(Path::new("/Users/me")), None))
            .unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "quickExit": {
                    "game": "/Users/me/Games/roms/pc/BBTAG.iso",
                    "runSecs": 4,
                    "cause": "onlineFix",
                    "files": ["OnlineFix.dll", "OnlineFix.ini"],
                    "log": DATA,
                    "logShown": "~/Library/Application Support/dev.vuvn.vuretro/logs/native.log"
                },
                "graphics": null
            })
        );
    }

    #[test]
    fn the_other_causes_have_their_names_and_no_files() {
        for (cause, name) in [
            (Cause::SteamClient, "steamClient"),
            (Cause::Unknown, "unknown"),
        ] {
            let mut ended = bbtag();
            ended.quick_exit.as_mut().unwrap().cause = cause;
            let value = serde_json::to_value(Exited::new(&ended, None, None)).unwrap();
            assert_eq!(value["quickExit"]["cause"], name);
            assert_eq!(value["quickExit"]["files"], serde_json::json!([]));
        }
    }

    #[test]
    fn the_shown_log_path_puts_the_home_folder_as_a_tilde_only_when_it_is_under_it() {
        let log = Path::new(DATA);
        if cfg!(windows) {
            assert_eq!(shown_path(log, Some(Path::new("/Users/me"))), DATA);
        } else {
            assert_eq!(
                shown_path(log, Some(Path::new("/Users/me"))),
                "~/Library/Application Support/dev.vuvn.vuretro/logs/native.log"
            );
            assert_eq!(
                shown_path(log, Some(Path::new("/Users/me/"))),
                "~/Library/Application Support/dev.vuvn.vuretro/logs/native.log"
            );
        }
        // not under home, a home that only shares the start of a name, or no home: as it is
        assert_eq!(shown_path(log, Some(Path::new("/Users/other"))), DATA);
        assert_eq!(shown_path(log, Some(Path::new("/Users/m"))), DATA);
        assert_eq!(shown_path(log, None), DATA);
    }

    // REQ-QEXIT-10: the page is never given a line of the log
    #[test]
    fn no_raw_line_of_the_log_reaches_the_page() {
        let dir = std::env::temp_dir().join(format!("vuretro-qx-raw-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("game")).unwrap();
        let raw = [
            "[mvk-info] MoltenVK version 1.2.9, supporting Vulkan version 1.2.290.",
            "0024:warn:seh:dispatch_exception \"[S_API FAIL] SteamAPI_Init() failed; no appID found.\"",
            "0024:err:seh:NtRaiseException Unhandled exception code c0000409 flags 1 addr 0x14012a3f0",
            "[S_API FAIL] SteamAPI_Init() failed; SteamAPI_IsSteamRunning() failed.",
        ];
        let log = dir.join("native.log");
        std::fs::write(&log, raw.join("\n")).unwrap();
        for files in [&[][..], &["OnlineFix.dll"][..]] {
            for f in files {
                std::fs::write(dir.join("game").join(f), b"").unwrap();
            }
            let cause = quickexit::inspect(&dir.join("game"), &log);
            let run = std::time::Duration::from_secs(4);
            quickexit::append_line(&log, &quickexit::log_line(run, Some(9), &cause)).unwrap();
            let ended = Ended {
                quick_exit: Some(QuickExit {
                    game: "/roms/pc/BBTAG.iso".into(),
                    run_secs: 4,
                    cause,
                    log: log.clone(),
                }),
            };
            let text = serde_json::to_string(&Exited::new(&ended, None, None)).unwrap();
            for bad in [
                "[mvk-info]",
                "warn:seh",
                "err:seh",
                "c0000409",
                "[S_API FAIL]",
                "SteamAPI_Init",
                "[vuretro]",
                "exit status",
            ] {
                assert!(!text.contains(bad), "{bad} in {text}");
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_prepared_payload_is_camel_case() {
        let text = serde_json::to_string(&Prepared { base_step: true }).unwrap();
        assert_eq!(text, r#"{"baseStep":true}"#);
    }

    // ---- REN-04 (ADR-017): what the end of a game says about its graphics parts ----

    const T1: &str = LINE_DXVK_NOT_ADDED;
    const T2: &str = LINE_PARTS_NOT_CHANGED;
    const T2B: &str = LINE_PARTS_LEFT;

    // R28: the three sentences are held back, all other lines go on, in order
    #[test]
    fn a_sentence_about_the_graphics_parts_is_not_sent_while_the_game_is_set_up() {
        let back = "Putting back Wine's own Direct3D libraries (before: DXMT)";
        let start = "Starting the game with the renderer: DXVK";
        for said in [T1, T2, T2B] {
            let page = Page::default();
            let answer = prepare_step(
                |log| {
                    for line in [back, "Getting the renderer (DXVK)", said, start] {
                        log(&format!(" {line}\n"));
                    }
                    Ok(true)
                },
                |l| page.line(l),
                |p| page.prepared(p),
            );
            assert_eq!(answer, (Ok(true), Some(said)));
            assert_eq!(
                page.sent(),
                ["Starting", back, "Getting the renderer (DXVK)", start, DONE]
            );
        }
    }

    // R28: which sentence. A line that only begins like one is not one.
    #[test]
    fn the_last_preparation_says_what_is_true_about_the_graphics_parts() {
        for (first, last, told) in [
            (None, None, None),
            (Some(T1), None, None),
            (Some(T2), None, None),
            (Some(T1), Some(T1), Some(T1)),
            (Some(T1), Some(T2), Some(T2)),
            (Some(T2), Some(T2B), Some(T2B)),
            (Some(T2B), None, Some(T2B)),
            (Some(T2B), Some(T1), Some(T1)),
            (None, Some(T2), Some(T2)),
        ] {
            let mut lines = vec!["Starting the game with the renderer: DXVK".to_string()];
            lines.push(format!("{T1} And more"));
            lines.extend(last.map(|l| format!("{l}\n")));
            assert_eq!(
                graphics_of("/roms/pc/a.iso", first, &lines),
                told.map(|text| Graphics {
                    game: "/roms/pc/a.iso".into(),
                    text
                }),
                "{first:?}, then {last:?}"
            );
        }
    }

    /// R29: what the page gets at the end of a game, made by the real code. The page's test reads
    /// the file. After a wanted change: `VURETRO_WRITE_CONTRACT=1 cargo test
    /// --manifest-path src-tauri/Cargo.toml game_exited_contract`, then the page's test.
    #[cfg(not(windows))]
    #[test]
    fn the_page_reads_the_payloads_of_the_game_exited_contract() {
        const FILE: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ui/src/lib/gameExited.contract.json"
        );
        const GAME: &str = "/Users/me/Games/roms/pc/BBTAG.iso";
        let home = Some(Path::new("/Users/me"));
        let none = Ended { quick_exit: None };
        let made = |ended: &Ended, said: Option<&str>| {
            let lines: Vec<String> = said.into_iter().map(String::from).collect();
            Exited::new(ended, home, graphics_of(GAME, None, &lines))
        };
        let made = serde_json::json!({
            "about": "Made by src-tauri/src/commands/launch.rs; read by gameExited.contract.test.js.",
            "nothing": made(&none, None),
            "dxvk": made(&none, Some(T1)),
            "parts": made(&none, Some(T2)),
            "partsLeft": made(&none, Some(T2B)),
            "dxvkAndQuickExit": made(&bbtag(), Some(T1)),
        });
        if std::env::var_os("VURETRO_WRITE_CONTRACT").is_some() {
            std::fs::write(FILE, serde_json::to_string_pretty(&made).unwrap() + "\n").unwrap();
            return;
        }
        let file = std::fs::read_to_string(FILE).unwrap_or_default();
        let file: serde_json::Value = serde_json::from_str(&file).unwrap_or_default();
        assert_eq!(made, file, "see the comment of this test");
    }

    // R28: the command needs a running app, so only its source shows that it hands the sentence on
    #[test]
    fn play_gives_the_sentence_of_both_preparations_to_the_end_of_the_game() {
        let source = include_str!("launch.rs");
        let source = source.split_once("#[cfg(test)]").unwrap().0;
        let play = source.split_once("pub async fn launch_game(").unwrap().1;
        let play = play.split_once("\n}\n").unwrap().0;
        for step in [
            "let (prepared, held) = prepare_step(",
            ".map_or(&[][..], Running::setup_lines);",
            "graphics_of(&path, held, last)",
            "watch(&app, &shell, running, graphics);",
        ] {
            assert!(play.contains(step), "{step}");
        }
    }
    // ---- RAISE-WRONG-WINE-1 ----

    // R4 (REQ-FRONT-03)
    #[test]
    fn only_a_game_with_a_prefix_has_its_window_looked_for() {
        for zoom in [false, true] {
            assert_eq!(
                windows_of(None, zoom, zoom),
                Windows::default(),
                "zoom {zoom}"
            );
        }
        let prefix = Some(PathBuf::from("/p"));
        let raise_only = Windows {
            raise: prefix.clone(),
            zoom: None,
            centre: false,
        };
        assert_eq!(windows_of(prefix.as_deref(), false, false), raise_only);
        let both = Windows {
            raise: prefix.clone(),
            zoom: prefix.clone(),
            centre: false,
        };
        assert_eq!(windows_of(prefix.as_deref(), true, false), both);
    }

    // R8 (REQ-FRONT-05)
    #[test]
    fn a_search_without_a_proof_leaves_one_line_in_the_log_of_its_own_game() {
        let dir = std::env::temp_dir().join(format!("vuretro-raise-log-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("native.log");
        let said = |found: Round, newest: bool| {
            std::fs::write(&log, "wine: started\n").unwrap();
            raise_and_tell(|| found, || newest, &log);
            let text = std::fs::read_to_string(&log).unwrap();
            text.strip_prefix("wine: started\n").unwrap().to_string()
        };
        assert_eq!(
            said(Round::Wait, true),
            "[vuretro] after 60 s no window was proven to be this game's, so none was brought to \
             the front\n"
        );
        assert_eq!(said(Round::Raise(20), true), "", "it was raised");
        assert_eq!(said(Round::Elsewhere, true), "", "the person was elsewhere");
        assert_eq!(said(Round::Wait, false), "", "the log is another game's");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // ---- WIN-41 ----

    // W5 (REQ-WIN-03, -09)
    #[test]
    fn only_one_search_moves_a_window_that_is_to_be_centred() {
        let prefix = Some(Path::new("/p"));
        assert!(windows_of(prefix, true, true).centre);
        // every other game: the raise centres it as before
        assert!(!windows_of(prefix, true, false).centre);
        // without the zoom nothing else would centre it
        assert!(!windows_of(prefix, false, true).centre);
        assert!(!windows_of(None, true, true).centre);
    }

    // W5, W7: the command needs a running app, so only its source shows what it hands on
    #[test]
    fn play_gives_both_searches_the_proof_and_only_one_the_place() {
        let source = include_str!("launch.rs");
        let source = source.split_once("#[cfg(test)]").unwrap().0;
        let play = source.split_once("pub async fn launch_game(").unwrap().1;
        let play = play.split_once("\n}\n").unwrap().0;
        for step in [
            "raise_wine_game(asked, renew, ours_of(&prefix), !centre)",
            "zoom_wine_window(ours_of(&prefix), place)",
            "displays: displays_of(&app),",
            "still_runs: Box::new(move || STARTS.load(Ordering::SeqCst) == start),",
        ] {
            assert!(play.contains(step), "{step}");
        }
    }

    // W6 (REQ-WIN-02 c)
    #[test]
    fn the_places_of_displays_are_told_in_points() {
        let area = |x, y, width, height| Area {
            x,
            y,
            width,
            height,
        };
        let retina = in_points((0, 76), (3024, 1888), 2.0);
        assert_eq!(retina, area(0.0, 38.0, 1512.0, 944.0));
        let plain = in_points((1512, 25), (1920, 1055), 1.0);
        assert_eq!(plain, area(1512.0, 25.0, 1920.0, 1055.0));
        // to the left of the main display
        let left = in_points((-3840, -200), (3840, 2160), 2.0);
        assert_eq!(left, area(-1920.0, -100.0, 1920.0, 1080.0));
    }
}
