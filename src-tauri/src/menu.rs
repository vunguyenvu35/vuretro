//! The native menu bar and what its items do.

use crate::platform::open_external;
use crate::state::Shell;
use tauri::{Emitter, Manager};

pub fn build(app: &tauri::AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
    let item = |id: &str, text: &str, accel: Option<&str>| {
        let b = MenuItemBuilder::with_id(id, text);
        match accel {
            Some(a) => b.accelerator(a).build(app),
            None => b.build(app),
        }
    };

    let settings = item("view-settings", "Settings…", Some("CmdOrCtrl+,"))?;
    let quit = item("quit", "Quit Vuretro", Some("CmdOrCtrl+Q"))?;
    let app_menu = SubmenuBuilder::new(app, "Vuretro")
        .about(None)
        .separator()
        .item(&settings)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        // not the ready-made item: on macOS that one ends the app without `ExitRequested`, so
        // nothing could be asked and Steam would stay open (tech-design 11f of WIZ-ARCHIVE)
        .item(&quit)
        .build()?;

    let file = SubmenuBuilder::new(app, "File")
        .item(&item("import-roms", "Import Games…", Some("CmdOrCtrl+O"))?)
        .item(&item(
            "import-folder",
            "Import Folder…",
            Some("CmdOrCtrl+Shift+O"),
        )?)
        .item(&item(
            "import-bios",
            "Import BIOS Files…",
            Some("CmdOrCtrl+B"),
        )?)
        .separator()
        .item(&item("link-folder", "Link ROM Folder…", None)?)
        .item(&item("unlink-folder", "Unlink ROM Folder", None)?)
        .separator()
        .item(&item("run-demo", "Run Demo", None)?)
        .separator()
        .item(&item("open-data", "Show Data Folder", None)?)
        .item(&item("open-bios", "Show BIOS Folder", None)?)
        .separator()
        .close_window()
        .build()?;

    let edit = SubmenuBuilder::new(app, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .separator()
        .item(&item("find", "Find Game", Some("CmdOrCtrl+F"))?)
        .build()?;

    let view = SubmenuBuilder::new(app, "View")
        .item(&item(
            "view-home",
            "Home Screen",
            Some("CmdOrCtrl+Shift+H"),
        )?)
        .separator()
        .item(&item("view-library", "Library", Some("CmdOrCtrl+1"))?)
        .item(&item(
            "view-recent",
            "Recently Played",
            Some("CmdOrCtrl+2"),
        )?)
        .item(&item("view-favorites", "Favorites", Some("CmdOrCtrl+3"))?)
        .separator()
        .item(&item("view-cores", "Cores & BIOS", Some("CmdOrCtrl+4"))?)
        .item(&item("view-controls", "Controls", Some("CmdOrCtrl+5"))?)
        .separator()
        .item(&item("refresh", "Refresh Library", Some("CmdOrCtrl+R"))?)
        .separator()
        .fullscreen()
        .build()?;

    let window = SubmenuBuilder::new(app, "Window")
        .minimize()
        .maximize()
        .separator()
        .close_window()
        .build()?;

    let help = SubmenuBuilder::new(app, "Help")
        .item(&item("help-docs", "Vuretro Documentation", None)?)
        .item(&item("help-issue", "Report an Issue…", None)?)
        .separator()
        .item(&item("help-about", "About Vuretro", None)?)
        .item(&item("help-support", "Support Vuretro…", None)?)
        .build()?;

    MenuBuilder::new(app)
        .items(&[&app_menu, &file, &edit, &view, &window, &help])
        .build()
}

pub fn handle(app: &tauri::AppHandle, id: &str) {
    const REPO: &str = "https://github.com/vunguyenvu35/vuretro";
    let paths = app.state::<Shell>().app.paths().clone();
    match id {
        "quit" => app.exit(0),
        "open-data" => {
            let _ = std::fs::create_dir_all(paths.data_dir());
            open_external(&paths.data_dir().to_string_lossy());
        }
        "open-bios" => {
            let dir = paths.system_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_external(&dir.to_string_lossy());
        }
        "help-docs" => open_external(&format!("{REPO}#readme")),
        "help-issue" => open_external(&format!("{REPO}/issues/new")),
        // Everything else is the page's business.
        _ => {
            let _ = app.emit("menu", id.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    // The menu is built from an `AppHandle`, which a unit test cannot make, so these read the
    // source of `build` and check the items and accelerators it declares (UI-09-R2, D8).
    const SRC: &str = include_str!("menu.rs");

    /// Every `item("id", "Text", Some("accelerator"))` of `build`, as (id, accelerator).
    fn accelerators() -> Vec<(String, String)> {
        let build = SRC.split("pub fn build").nth(1).unwrap();
        let build = build.split("pub fn handle").next().unwrap();
        let flat: String = build.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut out = Vec::new();
        for part in flat.split("item(").skip(1) {
            let id = part.split('"').nth(1).unwrap_or("").to_string();
            if let Some(a) = part.split("Some(\"").nth(1) {
                let a = a.split('"').next().unwrap().to_string();
                out.push((id, a));
            }
        }
        out
    }

    #[test]
    fn view_menu_has_the_home_screen_item_with_ctrl_shift_h() {
        let got = accelerators();
        assert!(
            got.contains(&("view-home".to_string(), "CmdOrCtrl+Shift+H".to_string())),
            "{got:?}"
        );
        assert!(SRC.contains("\"Home Screen\""));
    }

    #[test]
    fn no_two_menu_items_share_an_accelerator() {
        let got = accelerators();
        assert!(got.len() >= 10, "the scan found too few items: {got:?}");
        let mut seen = std::collections::HashSet::new();
        for (id, a) in &got {
            assert!(seen.insert(a.to_lowercase()), "{id} repeats {a}");
        }
    }

    #[test]
    fn home_is_not_the_hide_shortcut_of_macos() {
        // Cmd+H is "Hide" on macOS: Home must use Shift as well
        assert!(!accelerators()
            .iter()
            .any(|(_, a)| a.eq_ignore_ascii_case("CmdOrCtrl+H")));
    }

    #[test]
    fn q6_quit_is_our_own_item_so_that_the_app_can_ask_and_close_steam_first() {
        // the ready-made item of macOS ends the app without `ExitRequested`
        let code = SRC.split("#[cfg(test)]").next().unwrap();
        assert!(!code.contains(".quit()"));
        let got = accelerators();
        assert!(
            got.contains(&("quit".to_string(), "CmdOrCtrl+Q".to_string())),
            "{got:?}"
        );
        assert!(code.contains("\"Quit Vuretro\""));
        assert!(code.contains("\"quit\" => app.exit(0)"));
    }
}
