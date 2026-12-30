//! vuretro desktop app. The UI (Svelte, `ui/`) talks to the commands in `commands/`; games
//! run in a separate `vuretro-runner` process so a crashing core never takes the UI down.
//!
//! This file only wires things together: adapters from `vuretro-library` are plugged into
//! the use cases of `vuretro-core`, and those are handed to Tauri.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod closeguard;
mod commands;
mod front;
mod gamepad;
mod menu;
mod platform;
mod state;

use closeguard::{CloseGuard, LastTry, Verdict};
use state::Shell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use vuretro_core::paths::Paths;
use vuretro_core::service::App;
use vuretro_library::adapters::{
    BuildbotInstaller, DataHealth, DevLogin, FsCatalog, FsLocator, JsonStore, PcArtFiles,
    ProcessLauncher, RoadRashInstaller, ScreenScraperArt, SysMachine, ThumbnailsArt, ZipBackup,
};

fn app_paths() -> Paths {
    vuretro_library::adapters::system_paths()
        .unwrap_or_else(|| Paths::new(PathBuf::from("vuretro-data")))
}

/// The Dock icon of Windows games: the app's own icon with the badge of the system, as the
/// games of the other systems have (see the runner's `appicon`).
fn pc_icon() -> Option<Vec<u8>> {
    const ICON_PNG: &[u8] = include_bytes!("../icons/128x128@2x.png");
    let mut reader = png::Decoder::new(ICON_PNG).read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let size = info.width as usize;
    if info.color_type != png::ColorType::Rgba
        || info.bit_depth != png::BitDepth::Eight
        || info.width != info.height
        || size != 256
    {
        return None;
    }
    buf.truncate(size * size * 4);
    let badge = vuretro_play::badge::for_system("windows")?;
    vuretro_play::badge::draw(&mut buf, size, &badge);
    Some(buf)
}

fn pc_installer(paths: Paths) -> RoadRashInstaller {
    let installer = RoadRashInstaller::new(paths);
    match pc_icon() {
        Some(icon) => installer.with_pc_icon(icon),
        None => installer,
    }
}

fn build_app() -> (App, DataHealth) {
    let paths = app_paths();
    let store = JsonStore::new(paths.clone());
    let data = store.health();
    let app = App::new(
        paths.clone(),
        Box::new(store),
        Box::new(FsCatalog::new(paths.clone())),
        Box::new(FsLocator::new(paths.clone())),
        Box::new(ProcessLauncher::new(paths.clone())),
    )
    .with_installer(Box::new(BuildbotInstaller::new(paths.clone())))
    .with_native_installer(Box::new(pc_installer(paths.clone())))
    .with_archive(Box::new(ZipBackup::new(paths.clone())))
    .with_pc_art(Box::new(PcArtFiles::new(paths.clone())))
    .with_machine(Box::new(SysMachine))
    .with_art_source(Box::new(ThumbnailsArt::new()));
    // STEAM-1: Steam runs on macOS only; elsewhere `App` answers `unavailable` / `notMac`. The
    // one adapter sets Steam up, lists its games and plays them (slices 1-3)
    #[cfg(target_os = "macos")]
    let app = app.with_steam(Box::new(vuretro_library::adapters::SteamAdapter::new(
        app_paths(),
    )));
    // ScreenScraper needs developer credentials issued to the project; without them it is off.
    let app = match DevLogin::from_env() {
        Some(dev) => app.with_art_source(Box::new(ScreenScraperArt::new(dev))),
        None => app,
    };
    (app, data)
}

/// REQ-WIZA-44: ask once whether to quit while an archive is being unpacked (the Designer's S14
/// strings). Until the page shows this as its own dialog (step 5b) the question is the system's,
/// with the same words.
fn ask_to_quit(app: &tauri::AppHandle, guard: &Arc<CloseGuard>) {
    use tauri::Manager;
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
    let (handle, guard) = (app.clone(), guard.clone());
    app.dialog()
        .message(closeguard::MESSAGE)
        .title(closeguard::TITLE)
        .buttons(MessageDialogButtons::OkCancelCustom(
            closeguard::QUIT_LABEL.into(),
            closeguard::KEEP_LABEL.into(),
        ))
        .show(move |quit| {
            if quit {
                guard.quit_chosen();
                // it must not go on writing while Steam closes; what is left of the partial files
                // goes at the next start
                handle.state::<Shell>().app.cancel_pc_archive();
                handle.exit(0);
            } else {
                guard.keep_chosen();
            }
        });
}

fn main() {
    let pad_names_file = app_paths().config_dir().join("pad_names.json");
    let (app, data) = build_app();
    let shell = Shell {
        app: Arc::new(app),
        data,
        last_try: LastTry::default(),
        pads: Arc::new(Mutex::new(Vec::new())),
        dongle_waiting: Arc::default(),
        pad_names: Arc::new(Mutex::new(vuretro_controls::padnames::load(
            &pad_names_file,
        ))),
        pad_names_file,
    };
    let guard = Arc::new(CloseGuard::new());
    let pads = shell.pads.clone();
    let pad_names = shell.pad_names.clone();
    let dongle_waiting = shell.dongle_waiting.clone();

    use commands::{
        backup::*, config::*, cores::*, covers::*, data::data_notices, launch::*, library::*,
        pc::*, steam::*, steam_library::*, steam_play::*, update::*,
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // the shortcut that stops the open game (see `commands::launch::STOP_KEYS`)
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        use tauri::Manager;
                        app.state::<Shell>().app.stop_game();
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(shell)
        .menu(menu::build)
        .on_menu_event(|app, event| menu::handle(app, event.id().as_ref()))
        .on_window_event({
            let guard = guard.clone();
            move |window, event| {
                use tauri::Manager;
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    // asked here, while the window is still there
                    let app = window.app_handle();
                    match guard.request(app.state::<Shell>().app.archive_job_running()) {
                        Verdict::Allow => {}
                        Verdict::Hold => api.prevent_close(),
                        Verdict::Ask => {
                            api.prevent_close();
                            ask_to_quit(app, &guard);
                        }
                    }
                }
            }
        })
        .setup(move |app| {
            use tauri::Manager;
            let core = app.state::<Shell>().app.clone();
            // the staging lock and the sweep of what a dead app left (REQ-WIZA-43); returns at once
            core.start_up();
            commands::steam::watch(app.handle().clone(), core);
            commands::data::watch(app.handle().clone(), &app.state::<Shell>().data);
            gamepad::spawn(
                app.handle().clone(),
                pads.clone(),
                pad_names.clone(),
                dongle_waiting.clone(),
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_overview,
            play_steam_game,
            list_native_games,
            found_native_games,
            native_tools_missing,
            install_native_tools,
            install_road_rash,
            native_covers,
            programs_in_folder,
            add_native_game,
            remove_native_game,
            launch_native,
            set_rom_dir,
            set_system_enabled,
            set_system_core,
            install_core,
            set_auto_install_cores,
            set_pc_raw_gamepads,
            missing_cores,
            core_updates,
            get_core_options,
            get_save_slots,
            import_dats,
            set_fetch_art,
            set_custom_art,
            regenerate_previews,
            set_screenscraper,
            clear_art,
            fetch_art,
            identify_games,
            set_tags,
            rename_game,
            rename_pad,
            clear_recent,
            set_game_core,
            reset_mame_inputs,
            get_cheats,
            set_cheats,
            get_controls_for,
            set_controls_for,
            reset_controls_for,
            get_scoped_settings,
            set_system_override,
            get_game_override,
            open_url,
            check_update,
            install_update,
            set_game_override,
            get_controls_for_game,
            create_backup,
            inspect_backup,
            restore_backup,
            export_library,
            set_controls_for_game,
            reset_controls_for_game,
            get_slot_thumbnail,
            set_core_options,
            toggle_favorite,
            import_bios,
            import_roms,
            apply_patch,
            remove_rom,
            reveal_path,
            steam_uninstall_game,
            remove_roms,
            launch_game,
            stop_game,
            run_pc_installer,
            retry_pc_base,
            pc_base_status,
            run_pc_tool,
            open_pc_folder,
            pc_drives,
            pc_options,
            pc_programs,
            pc_program_from_file,
            pc_folder_path,
            get_pc_profile,
            set_pc_profile,
            pc_engines,
            add_pc_engine,
            import_gptk,
            auto_import_gptk,
            remove_pc_engine,
            storage_report,
            clean_storage,
            set_pc_install_agreed,
            inspect_pc_installer,
            install_pc_game,
            cancel_pc_install,
            inspect_pc_archive,
            unpack_pc_archive,
            resolve_pc_archive,
            cancel_pc_archive,
            discard_pc_archive,
            install_pc_archive,
            launch_demo,
            get_controls,
            set_controls,
            default_controls,
            get_game_settings,
            get_macros,
            set_macro_profile,
            compile_move,
            set_macros,
            get_covers,
            generate_covers,
            get_pc_icons,
            generate_pc_icons,
            set_game_settings,
            steam_status,
            setup_steam,
            cancel_steam_setup,
            open_steam,
            steam_space,
            remove_steam,
            steam_sign_shown,
            data_notices,
        ])
        .build(tauri::generate_context!())
        .expect("error while running vuretro")
        .run(move |app, event| on_run_event(app, event, &guard));
}

/// Steam was closed for the quit (the next request to quit passes).
static STEAM_CLOSED: AtomicBool = AtomicBool::new(false);
/// Steam is being closed for the quit.
static STEAM_CLOSING: AtomicBool = AtomicBool::new(false);

/// A request to quit: `closeguard::on_exit` decides, this carries it out. Closing Steam
/// (STEAM-1, REQ-STEAM-26) hides the windows first; the wait is bounded by the adapter.
///
/// A restart by an update passes at once (tauri ignores `prevent_exit` for it): no window is
/// hidden and Steam is left running; the new version finds it by its processes and takes it over.
fn on_run_event(app: &tauri::AppHandle, event: tauri::RunEvent, guard: &Arc<CloseGuard>) {
    use closeguard::{on_exit, Exit, SteamQuit};
    use tauri::Manager;
    let (code, api) = match event {
        tauri::RunEvent::ExitRequested { code, api, .. } => (code, api),
        // also without a request: "Quit" in the Dock and a logout end the app at once
        tauri::RunEvent::Exit => return app.state::<Shell>().save_before_closing(),
        _ => return,
    };
    let core = app.state::<Shell>().app.clone();
    let steam = if STEAM_CLOSED.load(Ordering::SeqCst) {
        SteamQuit::Closed
    } else if STEAM_CLOSING.load(Ordering::SeqCst) {
        SteamQuit::Closing
    } else {
        SteamQuit::Idle
    };
    let restart = code == Some(tauri::RESTART_EXIT_CODE);
    if restart {
        // an unpack that began while the update was downloaded
        core.cancel_pc_archive();
    }
    let unpack = || guard.request(core.archive_job_running());
    match on_exit(steam, restart, unpack, || core.steam_needs_shutdown()) {
        Exit::Allow => app.state::<Shell>().save_before_closing(),
        Exit::Hold => api.prevent_exit(),
        Exit::Ask => {
            api.prevent_exit();
            ask_to_quit(app, guard);
        }
        Exit::CloseSteam => {
            api.prevent_exit();
            STEAM_CLOSING.store(true, Ordering::SeqCst);
            for window in app.webview_windows().values() {
                let _ = window.hide();
            }
            let app = app.clone();
            std::thread::spawn(move || {
                core.steam_shutdown();
                STEAM_CLOSED.store(true, Ordering::SeqCst);
                app.exit(0);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_icon_of_windows_games_is_the_app_icon_with_the_badge_of_the_system() {
        let icon = super::pc_icon().expect("the app icon decodes");
        assert_eq!(icon.len(), 256 * 256 * 4);
        // for trying the icon on a real game (see the ignored test of the library)
        if let Some(out) = std::env::var_os("VURETRO_DUMP_ICON") {
            std::fs::write(out, &icon).unwrap();
        }
        let plain = {
            let mut reader =
                png::Decoder::new(include_bytes!("../icons/128x128@2x.png").as_slice())
                    .read_info()
                    .unwrap();
            let mut buf = vec![0; reader.output_buffer_size()];
            reader.next_frame(&mut buf).unwrap();
            buf.truncate(256 * 256 * 4);
            buf
        };
        assert_ne!(icon, plain, "the badge is drawn on it");
    }
}
