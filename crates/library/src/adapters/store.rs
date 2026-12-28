use super::safe_file;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use vuretro_controls::{macros, macros::MacroConfig, ControlsConfig};
use vuretro_core::model::{GameMeta, Settings, SlotInfo, SAVE_SLOTS};
use vuretro_core::paths::Paths;
use vuretro_core::ports::Store;
use vuretro_settings::scoped::Overrides;
use vuretro_settings::GameSettings;

/// Keeps the app's data as JSON files (and preview images) under the data folder.
pub struct JsonStore {
    paths: Paths,
    /// Saves of the library and the settings follow one another (R13).
    saving: Mutex<()>,
}

/// `logs/data.log` is emptied before the next line when it is larger than this.
const LOG_LIMIT: u64 = 256 * 1024;

impl JsonStore {
    pub fn new(paths: Paths) -> Self {
        JsonStore {
            paths,
            saving: Mutex::new(()),
        }
    }

    fn save<T: Serialize>(&self, path: &Path, value: &T) {
        self.save_with(path, value, |f, bytes| f.write_all(bytes));
    }

    /// `write` puts the bytes in the file; the tests pass one that fails.
    fn save_with<T: Serialize>(
        &self,
        path: &Path,
        value: &T,
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    ) {
        // a lock that a panic left behind is taken over: a save must not stop the app
        let _one = self.saving.lock().unwrap_or_else(|e| e.into_inner());
        let saved = serde_json::to_vec_pretty(value)
            .map_err(io::Error::from)
            .and_then(|bytes| safe_file::replace(path, |f| write(f, &bytes)));
        if let Err(e) = saved {
            self.log(path, &format!("not saved, {}", error_kind(&e)));
        }
    }

    /// One line in `logs/data.log`: the app has no other log. `what` never holds a key or a value
    /// of the file, nor the text of a parser's error, which can quote them (R9).
    fn log(&self, file: &Path, what: &str) {
        let path = self.paths.logs_dir().join("data.log");
        let full = std::fs::metadata(&path).is_ok_and(|m| m.len() > LOG_LIMIT);
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let time = httpdate::fmt_http_date(std::time::SystemTime::now());
        let _ = std::fs::create_dir_all(self.paths.logs_dir());
        let mut options = std::fs::OpenOptions::new();
        if full {
            options.write(true).truncate(true);
        } else {
            options.append(true).create(true);
        }
        let _ = options
            .open(&path)
            .and_then(|mut f| f.write_all(format!("{time} {name}: {what}\n").as_bytes()));
    }
}

/// The system's kind and number of an error, never its text.
fn error_kind(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(n) => format!("{:?} (os error {n})", e.kind()),
        None => format!("{:?}", e.kind()),
    }
}

fn read_json<T: for<'a> Deserialize<'a> + Default>(path: &Path) -> T {
    safe_file::sweep_tmp(path);
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

impl Store for JsonStore {
    fn load_settings(&self) -> Settings {
        read_json(&self.paths.settings_file())
    }
    fn save_settings(&self, settings: &Settings) {
        self.save(&self.paths.settings_file(), settings);
    }
    fn load_meta(&self) -> HashMap<String, GameMeta> {
        read_json(&self.paths.library_file())
    }
    fn save_meta(&self, meta: &HashMap<String, GameMeta>) {
        self.save(&self.paths.library_file(), meta);
    }
    fn load_controls(&self) -> ControlsConfig {
        vuretro_controls::load(&self.paths.controls_file())
    }
    fn save_controls(&self, controls: &ControlsConfig) -> Result<(), String> {
        vuretro_controls::save(&self.paths.controls_file(), controls)
    }
    fn load_macros(&self) -> MacroConfig {
        macros::load(&self.paths.macros_file())
    }
    fn save_macros(&self, config: &MacroConfig) -> Result<(), String> {
        macros::save(&self.paths.macros_file(), config)
    }
    fn load_overrides(&self) -> Overrides {
        vuretro_settings::scoped::load_overrides(&self.paths.overrides_file())
    }
    fn save_overrides(&self, overrides: &Overrides) -> Result<(), String> {
        vuretro_settings::scoped::save_overrides(&self.paths.overrides_file(), overrides)
    }
    fn load_system_controls(&self, system: &str) -> Option<ControlsConfig> {
        let path = self.paths.system_controls_file(system);
        path.is_file().then(|| vuretro_controls::load(&path))
    }
    fn save_system_controls(&self, system: &str, controls: &ControlsConfig) -> Result<(), String> {
        vuretro_controls::save(&self.paths.system_controls_file(system), controls)
    }
    fn load_game_controls(&self, rom: &Path) -> Option<ControlsConfig> {
        let path = self.paths.game_controls_file(rom);
        path.is_file().then(|| vuretro_controls::load(&path))
    }
    fn save_game_controls(&self, rom: &Path, controls: &ControlsConfig) -> Result<(), String> {
        vuretro_controls::save(&self.paths.game_controls_file(rom), controls)
    }
    fn remove_game_controls(&self, rom: &Path) -> Result<(), String> {
        match std::fs::remove_file(self.paths.game_controls_file(rom)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
    fn remove_system_controls(&self, system: &str) -> Result<(), String> {
        match std::fs::remove_file(self.paths.system_controls_file(system)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        }
    }
    fn load_game_settings(&self) -> GameSettings {
        vuretro_settings::load(&self.paths.game_settings_file())
    }
    fn save_game_settings(&self, settings: &GameSettings) -> Result<(), String> {
        vuretro_settings::save(&self.paths.game_settings_file(), settings)
    }
    fn read_cover(&self, rom: &Path) -> Option<Vec<u8>> {
        std::fs::read(self.paths.art_file(rom))
            .or_else(|_| std::fs::read(self.paths.cover_file(rom)))
            .ok()
    }
    fn cover_exists(&self, rom: &Path) -> bool {
        self.paths.art_file(rom).exists() || self.paths.cover_file(rom).exists()
    }
    fn remove_cover(&self, rom: &Path) {
        let _ = std::fs::remove_file(self.paths.cover_file(rom));
        let _ = std::fs::remove_file(self.paths.art_file(rom));
        // the icon of its program, and a part that a crash left beside it
        let icon = self.paths.icon_file(rom);
        let _ = std::fs::remove_file(&icon);
        let mut part = icon.into_os_string();
        part.push(".tmp");
        let _ = std::fs::remove_file(part);
    }
    fn save_art(&self, rom: &Path, png: &[u8]) -> Result<(), String> {
        let path = self.paths.art_file(rom);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, png).map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
    fn art_exists(&self, rom: &Path) -> bool {
        self.paths.art_file(rom).exists()
    }
    fn import_art(&self, rom: &Path, src: &Path) -> Result<(), String> {
        let bytes =
            std::fs::read(src).map_err(|e| format!("cannot read {}: {e}", src.display()))?;
        if bytes.len() > vuretro_core::model::MAX_ART_BYTES {
            return Err("image is larger than 8 MB".into());
        }
        if vuretro_core::model::image_mime(&bytes).is_none() {
            return Err("not a PNG or JPEG image".into());
        }
        self.save_art(rom, &bytes)
    }
    fn remove_art(&self, rom: &Path) {
        let _ = std::fs::remove_file(self.paths.art_file(rom));
    }
    fn load_cheats(&self, rom: &Path) -> String {
        std::fs::read_to_string(self.paths.cheats_file(rom)).unwrap_or_default()
    }
    fn save_cheats(&self, rom: &Path, text: &str) -> Result<(), String> {
        let path = self.paths.cheats_file(rom);
        if text.trim().is_empty() {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    Err(format!("cannot remove {}: {e}", path.display()))
                }
                _ => Ok(()),
            };
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
    fn load_core_options(&self, stem: &str) -> BTreeMap<String, String> {
        std::fs::read_to_string(self.paths.core_options_file(stem))
            .map(|t| vuretro_settings::core_options::parse_config(&t))
            .unwrap_or_default()
    }

    fn save_core_options(
        &self,
        stem: &str,
        options: &BTreeMap<String, String>,
    ) -> Result<(), String> {
        let path = self.paths.core_options_file(stem);
        if options.is_empty() {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    Err(format!("cannot reset {}: {e}", path.display()))
                }
                _ => Ok(()),
            };
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(
            &path,
            vuretro_settings::core_options::render_config(options),
        )
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }

    fn list_slots(&self, rom: &Path) -> Vec<SlotInfo> {
        (1..=SAVE_SLOTS)
            .filter_map(|slot| {
                let modified = std::fs::metadata(self.paths.state_file(rom, slot))
                    .ok()?
                    .modified()
                    .ok()?;
                Some(SlotInfo {
                    slot,
                    saved_at: modified
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0),
                    has_thumb: self.paths.state_thumb(rom, slot).is_file(),
                })
            })
            .collect()
    }

    fn read_slot_thumb(&self, rom: &Path, slot: u8) -> Option<Vec<u8>> {
        if !(1..=SAVE_SLOTS).contains(&slot) {
            return None;
        }
        std::fs::read(self.paths.state_thumb(rom, slot)).ok()
    }

    fn remove_all_previews(&self) -> usize {
        let Some(dir) = self
            .paths
            .cover_file(Path::new("x"))
            .parent()
            .map(Path::to_path_buf)
        else {
            return 0;
        };
        let Ok(entries) = std::fs::read_dir(dir) else {
            return 0;
        };
        entries
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
            .filter(|e| std::fs::remove_file(e.path()).is_ok())
            .count()
    }
    fn clear_cover_scratch(&self) {
        let _ = std::fs::remove_dir_all(self.paths.cover_scratch_dir());
    }
    fn ensure_demo_rom(&self) -> Result<PathBuf, String> {
        let rom = self.paths.demo_rom();
        std::fs::create_dir_all(self.paths.data_dir()).map_err(|e| e.to_string())?;
        std::fs::write(&rom, b"test").map_err(|e| e.to_string())?;
        Ok(rom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chosen_images_are_validated_and_win_over_the_screenshot() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStore::new(Paths::new(dir.path().join("data")));
        let rom = Path::new("/roms/a.sfc");
        let good = dir.path().join("pic.jpg");
        std::fs::write(&good, [0xFF, 0xD8, 0xFF, 0xE0, 1, 2]).unwrap();
        let bad = dir.path().join("pic.png");
        std::fs::write(&bad, b"not an image").unwrap();

        assert!(store
            .import_art(rom, &bad)
            .unwrap_err()
            .contains("not a PNG or JPEG"));
        assert!(!store.art_exists(rom));
        store.import_art(rom, &good).unwrap();
        assert!(store.art_exists(rom));
        assert_eq!(store.read_cover(rom).unwrap()[..3], [0xFF, 0xD8, 0xFF]);
        store.remove_art(rom);
        assert!(store.read_cover(rom).is_none());
    }

    fn tmp_of(icon: &Path) -> PathBuf {
        let mut p = icon.as_os_str().to_owned();
        p.push(".tmp");
        PathBuf::from(p)
    }

    /// REQ-PCART-26: no file is left for a game that is not in the library.
    #[test]
    fn forgetting_a_game_removes_its_preview_its_art_and_its_program_icon() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let store = JsonStore::new(paths.clone());
        let (a, b) = (
            Path::new("/roms/pc/A.pcgame"),
            Path::new("/roms/pc/B.pcgame"),
        );
        std::fs::create_dir_all(dir.path().join("data/covers")).unwrap();
        for rom in [a, b] {
            for f in [
                paths.cover_file(rom),
                paths.art_file(rom),
                paths.icon_file(rom),
                tmp_of(&paths.icon_file(rom)),
            ] {
                std::fs::write(f, b"x").unwrap();
            }
        }
        store.remove_cover(a);
        assert!(
            !tmp_of(&paths.icon_file(a)).exists(),
            "the part left by a crash goes too"
        );
        assert!(tmp_of(&paths.icon_file(b)).exists());
        assert!(!paths.cover_file(a).exists());
        assert!(!paths.art_file(a).exists());
        assert!(!paths.icon_file(a).exists());
        assert!(paths.icon_file(b).exists(), "another game's icon stays");
        // the folder holds only what belongs to the other game
        assert_eq!(
            std::fs::read_dir(dir.path().join("data/covers"))
                .unwrap()
                .count(),
            4
        );
    }

    #[test]
    fn making_all_previews_again_keeps_the_program_icons() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data"));
        let store = JsonStore::new(paths.clone());
        let rom = Path::new("/roms/pc/A.pcgame");
        std::fs::create_dir_all(dir.path().join("data/covers")).unwrap();
        std::fs::write(paths.cover_file(rom), b"x").unwrap();
        std::fs::write(paths.icon_file(rom), b"x").unwrap();
        assert_eq!(store.remove_all_previews(), 1);
        assert!(paths.icon_file(rom).exists());
    }

    #[test]
    fn settings_and_meta_round_trip_and_missing_files_give_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStore::new(Paths::new(dir.path()));
        assert_eq!(store.load_settings(), Settings::default());
        assert!(store.load_meta().is_empty());

        let s = Settings {
            rom_dir: Some("/roms".into()),
            disabled: vec!["psx".into()],
            cores: [("nes".to_string(), "mesen_libretro".to_string())].into(),
            fetch_art: true,
            auto_install_cores: true,
            pc_raw_gamepads: true,
            pc_install_agreed: true,
            hardware_on: vec!["n64".into()],
            screenscraper: Some(vuretro_core::model::ScreenScraperLogin {
                user: "me".into(),
                password: "pw".into(),
            }),
            native_games: vec![vuretro_core::model::NativeGame {
                id: "rr".into(),
                name: "Road Rash".into(),
                exe: "/games/rr-game".into(),
                args: vec!["--assets".into(), "/games/ROADRASH".into()],
                cover: Some("/games/cover.jpg".into()),
            }],
        };
        store.save_settings(&s);
        assert_eq!(store.load_settings(), s);

        let mut m = HashMap::new();
        m.insert(
            "/a".to_string(),
            GameMeta {
                last_played: 1,
                play_secs: 2,
                favorite: true,
                name: Some("Official".into()),
                tags: vec!["Favorites 2".into()],
                core: Some("mame2003_libretro".into()),
                custom_name: Some("Metal Slug \u{2014} my copy".into()),
                added_at: 1_700_000_000,
            },
        );
        store.save_meta(&m);
        assert_eq!(store.load_meta(), m);
    }

    #[test]
    fn a_library_file_from_before_games_could_be_renamed_still_loads() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::create_dir_all(paths.library_file().parent().unwrap()).unwrap();
        // what an older version wrote: no `custom_name`, nor the fields added before it
        std::fs::write(
            paths.library_file(),
            r#"{"/a": {"last_played": 7, "play_secs": 90, "favorite": true}}"#,
        )
        .unwrap();
        let meta = JsonStore::new(paths).load_meta();
        let m = &meta["/a"];
        assert_eq!((m.last_played, m.play_secs, m.favorite), (7, 90, true));
        assert_eq!(m.custom_name, None);
    }

    #[test]
    fn a_library_file_from_before_the_date_added_still_loads_with_no_date() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::create_dir_all(paths.library_file().parent().unwrap()).unwrap();
        std::fs::write(
            paths.library_file(),
            r#"{"/a": {"last_played": 7, "play_secs": 90, "favorite": true, "tags": ["x"]}}"#,
        )
        .unwrap();
        let store = JsonStore::new(paths);
        assert_eq!(store.load_meta()["/a"].added_at, 0);
        // and the date survives a save and a load
        let mut m = store.load_meta();
        m.get_mut("/a").unwrap().added_at = 1_700_000_000;
        store.save_meta(&m);
        assert_eq!(store.load_meta()["/a"].added_at, 1_700_000_000);
    }

    #[test]
    fn broken_json_falls_back_to_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::write(paths.settings_file(), "{ not json").unwrap();
        assert_eq!(JsonStore::new(paths).load_settings(), Settings::default());
    }

    fn played(n: usize, secs: u64) -> HashMap<String, GameMeta> {
        (0..n)
            .map(|i| {
                let m = GameMeta {
                    play_secs: secs,
                    ..Default::default()
                };
                (format!("/roms/game-{i}.nes"), m)
            })
            .collect()
    }

    fn log_of(paths: &Paths) -> String {
        std::fs::read_to_string(paths.logs_dir().join("data.log")).unwrap_or_default()
    }

    fn leftovers(dir: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "tmp"))
            .collect()
    }

    /// T11, REQ-DATA-07a, 08a, 09a
    #[test]
    fn a_save_on_a_full_disk_keeps_the_old_file_and_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let store = JsonStore::new(paths.clone());
        store.save_meta(&played(3, 1));
        assert_eq!(log_of(&paths), "", "a good save writes no line");

        store.save_with(&paths.library_file(), &played(3, 2), |f, bytes| {
            f.write_all(&bytes[..bytes.len() / 2])?;
            Err(io::ErrorKind::StorageFull.into())
        });
        assert_eq!(store.load_meta(), played(3, 1));
        assert!(leftovers(dir.path()).is_empty());
        let log = log_of(&paths);
        assert_eq!(log.lines().count(), 1, "{log:?}");
        assert!(
            log.ends_with(" library.json: not saved, StorageFull\n"),
            "{log:?}"
        );
        let time = log.split(" library.json").next().unwrap();
        assert!(httpdate::parse_http_date(time).is_ok(), "{time:?}");

        store.save_meta(&played(3, 3));
        assert_eq!(store.load_meta(), played(3, 3));
        assert_eq!(log_of(&paths), log);
    }

    /// REQ-DATA-09, 11b: the settings are reported under their own name, and nothing of them.
    #[test]
    fn a_failed_save_of_the_settings_is_reported_without_their_content() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        std::fs::write(paths.settings_file(), "{}").unwrap();
        let mut mode = std::fs::metadata(paths.settings_file())
            .unwrap()
            .permissions();
        mode.set_readonly(true);
        std::fs::set_permissions(paths.settings_file(), mode).unwrap();
        JsonStore::new(paths.clone()).save_settings(&Settings {
            rom_dir: Some("/made-up-folder".into()),
            screenscraper: Some(vuretro_core::model::ScreenScraperLogin {
                user: "made-up-user".into(),
                password: "s3cret-made-up".into(),
            }),
            ..Default::default()
        });
        assert_eq!(
            std::fs::read_to_string(paths.settings_file()).unwrap(),
            "{}"
        );
        let log = log_of(&paths);
        assert!(
            log.contains(" settings.json: not saved, PermissionDenied"),
            "{log:?}"
        );
        assert!(!log.contains("made-up"), "{log:?}");
    }

    /// N3, REQ-DATA-09c
    #[test]
    fn a_log_that_grew_too_large_is_emptied_before_the_next_line() {
        for (size, lines) in [(256 * 1024 + 1, 1), (256 * 1024, 2)] {
            let dir = tempfile::tempdir().unwrap();
            let paths = Paths::new(dir.path());
            std::fs::create_dir_all(paths.logs_dir()).unwrap();
            let mut old = "x".repeat(size - 1);
            old.push('\n');
            std::fs::write(paths.logs_dir().join("data.log"), old).unwrap();
            std::fs::create_dir(paths.library_file()).unwrap();
            JsonStore::new(paths.clone()).save_meta(&played(1, 1));
            let log = log_of(&paths);
            assert_eq!(log.lines().count(), lines, "{size}");
            assert!(log.lines().last().unwrap().contains("not saved"));
        }
    }

    /// T15, REQ-DATA-13
    #[test]
    fn saves_at_the_same_time_leave_one_whole_version() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let stores = [JsonStore::new(paths.clone()), JsonStore::new(paths.clone())];
        // each version has its own number in every entry, and its own length
        let whole = |bytes: &[u8]| {
            let m: HashMap<String, GameMeta> = serde_json::from_slice(bytes).expect("a whole file");
            let secs = m.values().next().unwrap().play_secs;
            assert!(m.values().all(|g| g.play_secs == secs));
            assert_eq!(m.len(), 100 + secs as usize);
        };
        stores[0].save_meta(&played(100, 0));
        let saving = std::sync::atomic::AtomicUsize::new(4);
        std::thread::scope(|s| {
            for t in 0..4usize {
                let (store, saving) = (&stores[t % 2], &saving);
                s.spawn(move || {
                    for i in 0..50 {
                        let n = t * 50 + i;
                        store.save_meta(&played(100 + n, n as u64));
                    }
                    saving.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                });
            }
            s.spawn(|| {
                while saving.load(std::sync::atomic::Ordering::SeqCst) > 0 {
                    whole(&std::fs::read(paths.library_file()).unwrap());
                }
            });
        });
        whole(&std::fs::read(paths.library_file()).unwrap());
        assert!(leftovers(dir.path()).is_empty());
        assert_eq!(log_of(&paths), "");
    }

    /// T17, REQ-DATA-14: for both files, when the app loads.
    #[test]
    fn loading_removes_what_a_stopped_save_left_a_day_ago() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStore::new(Paths::new(dir.path()));
        for name in [
            ".library.json.9-1.tmp",
            ".settings.json.9-2.tmp",
            "library.json.bak",
        ] {
            File::create(dir.path().join(name))
                .unwrap()
                .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(90_000))
                .unwrap();
        }
        std::fs::write(dir.path().join(".library.json.9-3.tmp"), "fresh").unwrap();
        store.load_settings();
        store.load_meta();
        assert_eq!(
            leftovers(dir.path()),
            [dir.path().join(".library.json.9-3.tmp")]
        );
        assert!(dir.path().join("library.json.bak").exists());
    }
}
