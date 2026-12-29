//! What the page is told about damaged data files and changes that are not saved (SEC-AUDIT-1.3,
//! ADR-014): the command and the event carry the same, always whole.

use super::blocking;
use crate::state::Shell;
use tauri::{AppHandle, Emitter, State};
use vuretro_library::adapters::{DataHealth, DataNotices};

const EVENT: &str = "data-notice";

/// Off the UI thread: a save that is running holds the notices until it is done.
#[tauri::command]
pub async fn data_notices(shell: State<'_, Shell>) -> Result<DataNotices, String> {
    let data = shell.data.clone();
    blocking(move || data.notices()).await
}

/// Tells the page after each change. It only emits: a save may come from inside `App`.
pub fn watch(app: AppHandle, data: &DataHealth) {
    data.on_change(move |notices| {
        let _ = app.emit(EVENT, notices);
    });
}

/// N41: the page and the app speak the same contract. A real store goes through one course; what it
/// says is `ui/src/lib/dataNotices.contract.json`, which the page's tests read too. After a wanted
/// change: `VURETRO_WRITE_CONTRACT=1 cargo test ... data`, then the page's tests.
#[cfg(test)]
mod tests {
    use super::super::steam_contract::every;
    use serde_json::{json, Value};
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use vuretro_core::model::{GameMeta, Settings};
    use vuretro_core::{paths::Paths, ports::Store};
    use vuretro_library::adapters::{DataFile, DataNotices, JsonStore, StartKind, Why};

    const FILE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ui/src/lib/dataNotices.contract.json"
    );
    const DATA: &str = "/Users/me/Library/Application Support/dev.vuvn.vuretro";

    /// A folder of this test alone, removed at the end.
    struct Folder(PathBuf);
    impl Folder {
        fn new() -> Folder {
            let name = format!("vuretro-data-contract-{}", std::process::id());
            let dir = std::env::temp_dir().join(name);
            std::fs::create_dir(&dir).unwrap();
            Folder(dir)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// With the paths of a made-up Mac, and one time in the names of the copies.
    fn for_file(mut notices: DataNotices, dir: &Path) -> Value {
        for show in notices.start.iter_mut().filter_map(|n| n.show.as_mut()) {
            let inside = Path::new(show.as_str()).strip_prefix(dir).unwrap();
            let mut parts: Vec<_> = inside.iter().map(|p| p.to_str().unwrap()).collect();
            if parts.first() == Some(&"damaged") {
                let stem = parts[1].split('-').next().unwrap();
                parts[1] = if stem == "library" {
                    "library-1798500000.json"
                } else {
                    "settings-1798500000.json"
                };
            }
            *show = format!("{DATA}/{}", parts.join("/"));
        }
        serde_json::to_value(notices).unwrap()
    }

    fn read_only(file: &Path, yes: bool) {
        let mut mode = std::fs::metadata(file).unwrap().permissions();
        mode.set_readonly(yes);
        std::fs::set_permissions(file, mode).unwrap();
    }

    #[test]
    fn the_contract_file_is_what_the_app_says() {
        let folder = Folder::new();
        let paths = Paths::new(&folder.0);
        let (library, settings) = (paths.library_file(), paths.settings_file());
        let store = JsonStore::new(paths);
        let health = store.health();
        let last = Arc::<Mutex<DataNotices>>::default();
        health.on_change({
            let last = last.clone();
            move |n| *last.lock().unwrap() = n.clone()
        });
        let mut told = Vec::new();
        let mut tell = |what: &str| {
            let now = health.notices();
            assert_eq!(*last.lock().unwrap(), now, "event and answer: {what}");
            told.push(json!({ "what": what, "notices": for_file(now, &folder.0) }));
        };

        tell("all is well");
        std::fs::write(
            &library,
            r#"{"/roms/a.nes": {"play_secs": 1}, "/b": 5, "/c": 5}"#,
        )
        .unwrap();
        std::fs::create_dir(&settings).unwrap();
        store.load_settings();
        let games: HashMap<String, GameMeta> = store.load_meta();
        tell("the library is damaged, the settings cannot be opened");
        store.save_settings(&Settings::default());
        store.save_settings(&Settings::default());
        tell("two saves of the settings were refused");
        read_only(&library, true);
        store.save_meta(&games);
        tell("the library cannot be written either");
        read_only(&library, false);
        store.save_meta(&games);
        tell("the library is saved, the settings still wait");
        std::fs::remove_dir(&settings).unwrap();
        store.save_settings(&Settings::default());
        tell("all is saved, the damage was not closed");

        let made = json!({
            "about": "Made by src-tauri/src/commands/data.rs; read by the tests of the page.",
            "files": every!(DataFile: Library, Settings),
            "kinds": every!(StartKind: Part, Whole, Unreadable, Away),
            "whys": every!(Why: DiskFull, CannotWrite, Unreadable, Away, Appeared, NotMarked),
            "told": told,
        });
        if std::env::var_os("VURETRO_WRITE_CONTRACT").is_some() {
            std::fs::write(FILE, serde_json::to_string_pretty(&made).unwrap() + "\n").unwrap();
            return;
        }
        let file = std::fs::read_to_string(FILE).expect("the contract file");
        let file: Value = serde_json::from_str(&file).unwrap();
        assert_eq!(made, file, "see the head of these tests");
    }

    /// The code of a function of this crate, up to the next one at the start of a line.
    fn code_of<'a>(file: &'a str, function: &str) -> &'a str {
        let code = file.split(function).nth(1).expect("the function");
        code.split("\n}\n").next().unwrap()
    }

    /// The glue that needs a running app: the page can ask, and is told.
    #[test]
    fn the_page_can_ask_and_is_told() {
        let main = include_str!("../main.rs");
        assert!(main.lines().any(|l| l.trim() == "data_notices,"));
        assert!(main.contains("commands::data::watch("));
        let ours = include_str!("data.rs");
        assert!(code_of(ours, "pub async fn data_notices").contains(".notices()"));
        let watch = code_of(ours, "pub fn watch");
        assert!(watch.contains(".on_change(") && watch.contains("emit(EVENT"));
    }

    /// REQ-DATA-20: no way out of the app is left without the last try. A restart passes two of
    /// them, or, when tauri cannot send its events, only the first.
    #[test]
    fn every_way_out_tries_once_more_to_save() {
        let exits = code_of(include_str!("../main.rs"), "\nfn on_run_event");
        let arm = |start: &str| {
            let arm = exits
                .split(start)
                .nth(1)
                .unwrap_or_else(|| panic!("{start}"));
            arm.trim_start()
                .trim_start_matches("return ")
                .starts_with("app.state::<Shell>().save_before_closing()")
        };
        assert!(arm("Exit::Allow =>"), "a quit that goes ahead");
        // the Dock and a logout of the Mac end the app without a request that could be held
        assert!(arm("tauri::RunEvent::Exit =>"), "an end without a request");
        let update = code_of(include_str!("update.rs"), "pub async fn install_update");
        let saves = update
            .find("save_before_closing")
            .expect("before a restart");
        assert!(saves < update.find("app.restart()").unwrap());
        assert!(update.find("download_and_install").unwrap() < saves);
    }
}
