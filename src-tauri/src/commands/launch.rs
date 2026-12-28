use super::blocking;
use crate::platform;
use crate::state::Shell;
use tauri::{AppHandle, Emitter, Manager, State};
use vuretro_core::model::{NativeGame, NativeGameView};
use vuretro_core::pcprofile::PcBaseStatus;
use vuretro_core::quickexit::Cause;
use vuretro_core::service::{Ended, Running};
use vuretro_library::adapters::{LINE_BASE_AGAIN, LINE_BASE_SKIPPED, LINE_BASE_STEP};

/// The payload of `pc-prepared`: whether a base step (the Windows runtimes) was tried in this run.
/// The page shows the failure notice only when it is `true`; a listener may ignore the payload.
#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prepared {
    pub base_step: bool,
}

/// The payload of `game-exited` (ADR-007): `{"quickExit": null}` for every game, except a Windows
/// game that closed by itself right after it started, which says how long it ran, why it likely
/// closed and where its log is. No exit code and no line of the log is ever in it (REQ-QEXIT-10).
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exited {
    pub quick_exit: Option<QuickExitPayload>,
}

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
    pub fn new(ended: &Ended, home: Option<&std::path::Path>) -> Self {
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
        Exited { quick_exit }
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

pub(crate) fn watch(app: &AppHandle, shell: &Shell, running: Option<Running>) {
    let Some(running) = running else { return };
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
        if shortcut {
            let _ = tauri_plugin_global_shortcut::GlobalShortcutExt::global_shortcut(&app)
                .unregister(STOP_KEYS);
        }
        let home = app.path().home_dir().ok();
        let _ = app.emit("game-exited", Exited::new(&ended, home.as_deref()));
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
        let _ = events.emit("pc-preparing", "Starting");
        let base_step = std::cell::Cell::new(false);
        let prepared = core.prepare_pc(&path, |line| {
            base_step.set(base_step.get() || is_base_step_line(line.trim()));
            let _ = events.emit("pc-preparing", line.trim());
        });
        // an earlier press of Play is setting this game up: its banner stays
        if !matches!(&prepared, Err(e) if e == vuretro_core::service::PC_BUSY) {
            let _ = events.emit(
                "pc-prepared",
                Prepared {
                    base_step: base_step.get(),
                },
            );
        }
        // a Windows game asks for the front when its window shows: the app lets Wine have it
        // (macOS 14+, only while the app is in front)
        let windows_game = matches!(prepared, Ok(true));
        launch_after_prepare(
            prepared,
            || crate::front::yield_to_wine_now(&events),
            || core.launch_game(path, slot),
        )
        .map(|running| (running, windows_game))
    })
    .await??;
    let (running, windows_game) = running;
    let started = running.is_some();
    let zoom = running.as_ref().is_some_and(|r| r.zoom());
    watch(&app, &shell, running);
    if started {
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
        std::thread::spawn(move || crate::front::raise_wine_game(asked, renew));
    }
    if zoom {
        // a game that takes the whole display for its window is zoomed to what the screen holds
        std::thread::spawn(crate::front::zoom_wine_window);
    }
    Ok(())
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

/// Run the installer (`work`), then say that it ended (`prepared`), so that the page takes the
/// "Setting the game up" card away: after a panic too, which becomes a plain message. The busy
/// answer says nothing: the card on screen is the one of the earlier run.
fn run_installer_step(
    work: impl FnOnce() -> Result<String, String>,
    prepared: impl FnOnce(),
) -> Result<String, String> {
    // `work` is used up by the call, so nothing half done is looked at after a panic
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err(INSTALLER_BROKE.into()));
    if !matches!(&done, Err(e) if e == vuretro_core::service::PC_BUSY) {
        prepared();
    }
    done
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
        let done = core.retry_pc_base(&path, |line| {
            let _ = events.emit("pc-preparing", line.trim());
        });
        if !matches!(&done, Err(e) if e == vuretro_core::service::PC_BUSY) {
            let _ = events.emit(
                "pc-prepared",
                Prepared {
                    base_step: matches!(done, Ok(true)),
                },
            );
        }
        done.map(|_| ())
    })
    .await?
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
    watch(&app, &shell, running);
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
    watch(&app, &shell, running);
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
        let text = serde_json::to_string(&Exited::new(&Ended { quick_exit: None }, None)).unwrap();
        assert_eq!(text, r#"{"quickExit":null}"#);
    }

    #[cfg(not(windows))]
    #[test]
    fn the_quick_exit_payload_is_the_one_of_the_contract() {
        let value =
            serde_json::to_value(Exited::new(&bbtag(), Some(Path::new("/Users/me")))).unwrap();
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
                }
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
            let value = serde_json::to_value(Exited::new(&ended, None)).unwrap();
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
            let text = serde_json::to_string(&Exited::new(&ended, None)).unwrap();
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
}
