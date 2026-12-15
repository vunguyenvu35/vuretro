use super::blocking;
use crate::platform;
use crate::state::Shell;
use tauri::{AppHandle, Emitter, Manager, State};
use vuretro_core::model::{NativeGame, NativeGameView};
use vuretro_core::pcprofile::PcBaseStatus;
use vuretro_core::service::Running;
use vuretro_library::adapters::{LINE_BASE_AGAIN, LINE_BASE_SKIPPED, LINE_BASE_STEP};

/// The payload of `pc-prepared`: whether a base step (the Windows runtimes) was tried in this run.
/// The page shows the failure notice only when it is `true`; a listener may ignore the payload.
#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prepared {
    pub base_step: bool,
}

/// Whether a line of a preparation says a base verb was run or skipped for a missing tool.
pub fn is_base_step_line(line: &str) -> bool {
    line == LINE_BASE_STEP || line == LINE_BASE_AGAIN || line.starts_with(LINE_BASE_SKIPPED)
}

/// Watch the game on its own thread, passing on what it reports, then tell the page it ended.
/// The keys that stop the open game from anywhere (a Windows game has no window to close, and
/// its window hides the one of the app). Taken only while a game is open.
pub const STOP_KEYS: &str = "CommandOrControl+Alt+Q";

fn watch(app: &AppHandle, shell: &Shell, running: Option<Running>) {
    let Some(running) = running else { return };
    let (app, core) = (app.clone(), shell.app.clone());
    // if another program holds the keys, the Stop button is still there
    let shortcut = tauri_plugin_global_shortcut::GlobalShortcutExt::global_shortcut(&app)
        .register(STOP_KEYS)
        .is_ok();
    std::thread::spawn(move || {
        // what the game reports while it plays (save slots used, screenshots, play time) goes
        // to the page as it happens
        core.watch(running, |event| {
            let _ = app.emit("game-event", event);
        });
        if shortcut {
            let _ = tauri_plugin_global_shortcut::GlobalShortcutExt::global_shortcut(&app)
                .unregister(STOP_KEYS);
        }
        let _ = app.emit("game-exited", ());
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
        prepared?;
        core.launch_game(path, slot)
    })
    .await??;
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
        std::thread::spawn(move || crate::front::raise_wine_game(asked));
    }
    if zoom {
        // a game that takes the whole display for its window is zoomed to what the screen holds
        std::thread::spawn(crate::front::zoom_wine_window);
    }
    Ok(())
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
        let _ = events.emit("pc-preparing", "Starting");
        let done = core.run_pc_installer(&path, |line| {
            let _ = events.emit("pc-preparing", line.trim());
        });
        if !matches!(&done, Err(e) if e == vuretro_core::service::PC_BUSY) {
            let _ = events.emit("pc-prepared", Prepared { base_step: false });
        }
        done
    })
    .await?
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
        assert!(is_base_step_line("Adding the Windows runtimes the game needs"));
        assert!(is_base_step_line("Trying the Windows components again"));
        assert!(is_base_step_line(
            "Not adding corefonts: the helper tool could not be downloaded"
        ));
        for other in [
            "Starting",
            "Installing corefonts (winetricks)",
            "Copying the game",
            "",
        ] {
            assert!(!is_base_step_line(other), "{other}");
        }
    }

    #[test]
    fn the_prepared_payload_is_camel_case() {
        let text = serde_json::to_string(&Prepared { base_step: true }).unwrap();
        assert_eq!(text, r#"{"baseStep":true}"#);
    }
}
