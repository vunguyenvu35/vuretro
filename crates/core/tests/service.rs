//! Use-case tests with in-memory fakes: no disk, no processes, no Tauri.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use vuretro_controls::{macros::MacroConfig, ControlsConfig};
use vuretro_core::backup::BackupOptions;
use vuretro_core::model::*;
use vuretro_core::paths::Paths;
use vuretro_core::pcprofile::{
    ArchiveIssue, ArchiveOutcome, ArchiveProgress, PcInstallError, PcInstalled, PcProfile,
};
use vuretro_core::ports::*;
use vuretro_core::protocol::Event;
use vuretro_core::registry::{self, System};
use vuretro_core::service::App;
use vuretro_core::storage::StorageReport;
use vuretro_settings::scoped::{Override, Overrides};
use vuretro_settings::GameSettings;

// PLAY-LOCK-01: the game that is open, in the overview.
#[path = "play_lock/service.rs"]
mod play_lock;
// STEAM-1 slice 3: Play through Steam (the fakes of this file are shared with it).
// BACKUP-SYSTEM-1, B4: a game, a backup and a restore exclude one another.
#[path = "data_work/service.rs"]
mod data_work;
#[path = "steam_opening/answers.rs"]
mod steam_answers;
#[path = "steam_opening/service.rs"]
mod steam_opening;
#[path = "steam_play/service.rs"]
mod steam_play;

#[derive(Default)]
struct World {
    controls: Option<ControlsConfig>,
    game_settings: Option<GameSettings>,
    settings: Settings,
    meta: HashMap<String, GameMeta>,
    covers: HashSet<PathBuf>,
    scans: HashMap<PathBuf, Vec<GameEntry>>,
    bios_ok: bool,
    cores: HashSet<&'static str>,
    runner: bool,
    /// What a spawned runner does: `None` keeps running, `Some` ends at once.
    runner_exit: Option<Exit>,
    /// What a spawned runner reports (see `vuretro_core::protocol`), handed over once.
    runner_events: Vec<Event>,
    /// The runner ends (successfully) once it has been asked this many times whether it has.
    runner_ends_after_polls: Option<usize>,
    /// The exit code it then ends with (`None`: not known).
    runner_end_code: Option<i32>,
    /// What a process that follows its game says of its time.
    runner_ran_for: Option<Duration>,
    /// Its end is that it cannot be followed any more: the program runs on.
    runner_let_go: bool,
    /// A runner that is asked to stop closes properly: it is gone after this many more looks,
    /// and tells its play time just before (`None`: it is killed at once).
    runner_closes_after_polls: Option<usize>,
    removed: Vec<PathBuf>,
    spawned: Vec<LaunchSpec>,
    native_spawned: Vec<NativeSpec>,
    cover_ok: bool,
    scratch_cleared: bool,
    macros: MacroConfig,
    /// Saving macros fails (a full disk).
    macros_fail: bool,
    /// Keys of the previews the fake runner was asked to make, in order.
    captured: Vec<String>,
    core_options: HashMap<String, BTreeMap<String, String>>,
    offered: Vec<CoreOptionDef>,
    /// The sample ROM the last options request carried (`None` inside = no ROM).
    options_rom: Option<Option<PathBuf>>,
    slots: Vec<SlotInfo>,
    /// Official names the fake DAT knows, by file path.
    names: HashMap<PathBuf, String>,
    art: HashSet<PathBuf>,
    cheats: HashMap<PathBuf, String>,
    overrides: Overrides,
    system_controls: HashMap<String, ControlsConfig>,
    game_controls: HashMap<PathBuf, ControlsConfig>,
    /// What the fake finds when a folder is imported.
    folder_games: Vec<(PathBuf, Result<ImportedRom, String>)>,
    folder_bios: Vec<PathBuf>,
    /// What the fake archive was asked to do, in order.
    archive_calls: Vec<String>,
    /// Whether each backup was asked to take the memory cards.
    cards_asked: Vec<bool>,
    backup_format: u32,
    /// What a backup fails with.
    backup_fails: Option<String>,
    backup_name: Option<String>,
    backup_includes: Vec<String>,
    safety_used: Option<String>,
    /// What a restore stops with, after the safety copy.
    restore_fails: Option<vuretro_core::backup::RestoreFailed>,
    /// Runs while the archive makes a backup or restores one.
    while_archive_works: Option<Hook>,
    /// Runs before the play times are saved.
    before_meta_is_saved: Option<Hook>,
    art_calls: Vec<(String, String)>,
    dat_entries: usize,
}

type Hook = Arc<dyn Fn() + Send + Sync>;

/// Run a hook with the world unlocked, so that it can use the app and may panic.
fn run_hook(f: &Fake, which: impl Fn(&World) -> Option<Hook>) {
    let hook = which(&f.0.lock().unwrap());
    if let Some(hook) = hook {
        hook();
    }
}

#[derive(Clone, Default)]
struct Fake(Arc<Mutex<World>>);

impl Store for Fake {
    fn load_game_controls(&self, rom: &Path) -> Option<ControlsConfig> {
        self.0.lock().unwrap().game_controls.get(rom).cloned()
    }
    fn save_game_controls(&self, rom: &Path, c: &ControlsConfig) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .game_controls
            .insert(rom.to_path_buf(), c.clone());
        Ok(())
    }
    fn remove_game_controls(&self, rom: &Path) -> Result<(), String> {
        self.0.lock().unwrap().game_controls.remove(rom);
        Ok(())
    }
    fn load_overrides(&self) -> Overrides {
        self.0.lock().unwrap().overrides.clone()
    }
    fn save_overrides(&self, o: &Overrides) -> Result<(), String> {
        self.0.lock().unwrap().overrides = o.clone();
        Ok(())
    }
    fn load_system_controls(&self, system: &str) -> Option<ControlsConfig> {
        self.0.lock().unwrap().system_controls.get(system).cloned()
    }
    fn save_system_controls(&self, system: &str, c: &ControlsConfig) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .system_controls
            .insert(system.to_string(), c.clone());
        Ok(())
    }
    fn remove_system_controls(&self, system: &str) -> Result<(), String> {
        self.0.lock().unwrap().system_controls.remove(system);
        Ok(())
    }
    fn list_slots(&self, _: &Path) -> Vec<SlotInfo> {
        self.0.lock().unwrap().slots.clone()
    }
    fn read_slot_thumb(&self, _: &Path, slot: u8) -> Option<Vec<u8>> {
        (slot == 1).then(|| vec![0x89, b'P'])
    }
    fn load_cheats(&self, rom: &Path) -> String {
        self.0
            .lock()
            .unwrap()
            .cheats
            .get(rom)
            .cloned()
            .unwrap_or_default()
    }
    fn save_cheats(&self, rom: &Path, text: &str) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .cheats
            .insert(rom.to_path_buf(), text.to_string());
        Ok(())
    }
    fn load_core_options(&self, stem: &str) -> BTreeMap<String, String> {
        self.0
            .lock()
            .unwrap()
            .core_options
            .get(stem)
            .cloned()
            .unwrap_or_default()
    }
    fn save_core_options(&self, stem: &str, o: &BTreeMap<String, String>) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .core_options
            .insert(stem.to_string(), o.clone());
        Ok(())
    }
    fn load_settings(&self) -> Settings {
        self.0.lock().unwrap().settings.clone()
    }
    fn save_settings(&self, s: &Settings) {
        self.0.lock().unwrap().settings = s.clone();
    }
    fn load_meta(&self) -> HashMap<String, GameMeta> {
        self.0.lock().unwrap().meta.clone()
    }
    fn save_meta(&self, m: &HashMap<String, GameMeta>) {
        run_hook(self, |w| w.before_meta_is_saved.clone());
        self.0.lock().unwrap().meta = m.clone();
    }
    fn load_controls(&self) -> ControlsConfig {
        self.0.lock().unwrap().controls.clone().unwrap_or_default()
    }
    fn save_controls(&self, c: &ControlsConfig) -> Result<(), String> {
        self.0.lock().unwrap().controls = Some(c.clone());
        Ok(())
    }
    fn load_macros(&self) -> MacroConfig {
        self.0.lock().unwrap().macros.clone()
    }
    fn save_macros(&self, m: &MacroConfig) -> Result<(), String> {
        let mut w = self.0.lock().unwrap();
        if w.macros_fail {
            return Err("disk full".into());
        }
        w.macros = m.clone();
        Ok(())
    }
    fn load_game_settings(&self) -> GameSettings {
        self.0
            .lock()
            .unwrap()
            .game_settings
            .clone()
            .unwrap_or_default()
    }
    fn save_game_settings(&self, s: &GameSettings) -> Result<(), String> {
        self.0.lock().unwrap().game_settings = Some(s.clone());
        Ok(())
    }
    fn save_art(&self, rom: &Path, _png: &[u8]) -> Result<(), String> {
        self.0.lock().unwrap().art.insert(rom.to_path_buf());
        Ok(())
    }
    fn art_exists(&self, rom: &Path) -> bool {
        self.0.lock().unwrap().art.contains(rom)
    }
    fn import_art(&self, rom: &Path, src: &Path) -> Result<(), String> {
        if src.extension().is_some_and(|e| e == "png") {
            self.0.lock().unwrap().art.insert(rom.to_path_buf());
            Ok(())
        } else {
            Err("not a PNG or JPEG image".into())
        }
    }
    fn remove_art(&self, rom: &Path) {
        self.0.lock().unwrap().art.remove(rom);
    }
    fn read_cover(&self, rom: &Path) -> Option<Vec<u8>> {
        self.0
            .lock()
            .unwrap()
            .covers
            .contains(rom)
            .then(|| vec![1, 2, 3])
    }
    fn cover_exists(&self, rom: &Path) -> bool {
        self.0.lock().unwrap().covers.contains(rom)
    }
    fn remove_cover(&self, rom: &Path) {
        self.0.lock().unwrap().covers.remove(rom);
    }
    fn clear_cover_scratch(&self) {
        self.0.lock().unwrap().scratch_cleared = true;
    }
    fn remove_all_previews(&self) -> usize {
        let mut w = self.0.lock().unwrap();
        let n = w.covers.len();
        w.covers.clear();
        n
    }
    fn ensure_demo_rom(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from("/data/demo.test"))
    }
}

impl Catalog for Fake {
    fn apply_patch(&self, rom: &Path, patch: &Path) -> Result<ImportedRom, String> {
        match patch.extension().and_then(|e| e.to_str()) {
            Some("ips") if rom.starts_with("/data/roms") => Ok(ImportedRom {
                system: "gba",
                dest: rom.with_file_name("game [fix].gba"),
                already_there: false,
            }),
            Some("ips") => Ok(ImportedRom {
                system: "gba",
                dest: rom.with_file_name("game [fix].gba"),
                already_there: true,
            }),
            _ => Err("not a patch file (expected IPS, UPS or BPS)".into()),
        }
    }
    fn identify(&self, path: &Path) -> Option<String> {
        self.0.lock().unwrap().names.get(path).cloned()
    }
    fn import_dat(&self, src: &Path) -> Result<usize, String> {
        if src.extension().is_some_and(|e| e == "dat") {
            self.0.lock().unwrap().dat_entries += 3;
            Ok(3)
        } else {
            Err("no ROM entries found".into())
        }
    }
    fn dat_entries(&self) -> usize {
        self.0.lock().unwrap().dat_entries
    }
    fn scan(&self, dir: &Path) -> Vec<GameEntry> {
        self.0
            .lock()
            .unwrap()
            .scans
            .get(dir)
            .cloned()
            .unwrap_or_default()
    }
    fn bios_status(&self, system: &'static System) -> Vec<BiosStatus> {
        let ok = self.0.lock().unwrap().bios_ok;
        system
            .bios
            .iter()
            .map(|b| BiosStatus {
                system: system.id,
                file: b.file,
                required: b.required,
                note: b.note,
                state: if ok {
                    BiosState::Ok
                } else {
                    BiosState::Missing
                },
            })
            .collect()
    }
    fn import_bios(&self, src: &Path) -> Result<ImportedBios, String> {
        if src.ends_with("neogeo.zip") {
            Ok(ImportedBios {
                system: "neogeo",
                file: "neogeo.zip",
                verified: true,
            })
        } else {
            Err("not a BIOS".into())
        }
    }
    fn is_folder(&self, path: &Path) -> bool {
        path.extension().is_none()
    }
    fn import_rom(&self, src: &Path, _system: Option<&str>) -> Result<ImportedRom, String> {
        Ok(ImportedRom {
            system: "snes",
            dest: src.to_path_buf(),
            already_there: src.ends_with("dup.sfc"),
        })
    }
    fn find_bios(&self, _dir: &Path) -> Vec<PathBuf> {
        self.0.lock().unwrap().folder_bios.clone()
    }
    fn import_folder(&self, _dir: &Path) -> Vec<(PathBuf, Result<ImportedRom, String>)> {
        self.0.lock().unwrap().folder_games.clone()
    }
    fn remove_rom(&self, path: &Path) -> Result<(), String> {
        if path.starts_with("/data/roms") {
            self.0.lock().unwrap().removed.push(path.to_path_buf());
            Ok(())
        } else {
            Err("only ROMs imported into the library can be removed".into())
        }
    }
}

impl Locator for Fake {
    fn runner(&self) -> Option<PathBuf> {
        self.0.lock().unwrap().runner.then(|| "/bin/runner".into())
    }
    fn core(&self, stem: &str) -> Option<PathBuf> {
        let w = self.0.lock().unwrap();
        w.cores
            .iter()
            .find(|c| **c == stem)
            .map(|c| PathBuf::from(format!("/cores/{c}")))
    }
    fn test_core(&self) -> Option<PathBuf> {
        Some("/cores/test".into())
    }
}

struct FakeProcess {
    ran_for: Option<Duration>,
    let_go: bool,
    exit: Option<Exit>,
    events: Vec<Event>,
    ends_after_polls: Option<usize>,
    end_code: Option<i32>,
    closes_after_polls: Option<usize>,
    polls: usize,
}
impl GameProcess for FakeProcess {
    fn events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
    fn poll(&mut self) -> Result<Option<Exit>, String> {
        self.polls += 1;
        if let Some(n) = self.ends_after_polls {
            if self.polls > n && self.let_go {
                return Err("left alone".into());
            }
            if self.polls > n {
                return Ok(Some(Exit {
                    success: true,
                    code: self.end_code,
                    detail: String::new(),
                }));
            }
        }
        Ok(self.exit.clone())
    }
    fn wait(&mut self) {}
    fn ran_for(&self) -> Option<Duration> {
        self.ran_for
    }
    fn stop(&mut self) {
        if let Some(n) = self.closes_after_polls {
            self.ends_after_polls = Some(self.polls + n);
            self.events.push(Event::Exit { played_secs: 47 });
            return;
        }
        // as the real one: ended by a signal, so no exit code
        self.exit = Some(Exit {
            success: false,
            code: None,
            detail: String::new(),
        });
    }
}

impl Launcher for Fake {
    fn spawn(&self, spec: &LaunchSpec) -> Result<Box<dyn GameProcess>, String> {
        let mut w = self.0.lock().unwrap();
        w.spawned.push(spec.clone());
        Ok(Box::new(FakeProcess {
            exit: w.runner_exit.clone(),
            events: std::mem::take(&mut w.runner_events),
            ends_after_polls: w.runner_ends_after_polls,
            end_code: w.runner_end_code,
            ran_for: w.runner_ran_for,
            let_go: w.runner_let_go,
            closes_after_polls: w.runner_closes_after_polls,
            polls: 0,
        }))
    }
    fn spawn_native(&self, spec: &NativeSpec) -> Result<Box<dyn GameProcess>, String> {
        let mut w = self.0.lock().unwrap();
        w.native_spawned.push(spec.clone());
        Ok(Box::new(FakeProcess {
            exit: w.runner_exit.clone(),
            events: std::mem::take(&mut w.runner_events),
            ends_after_polls: w.runner_ends_after_polls,
            end_code: w.runner_end_code,
            ran_for: w.runner_ran_for,
            let_go: w.runner_let_go,
            closes_after_polls: w.runner_closes_after_polls,
            polls: 0,
        }))
    }
    fn capture_cover(&self, job: &CoverJob) -> bool {
        let mut w = self.0.lock().unwrap();
        w.captured.push(job.key.clone());
        w.cover_ok
    }
    fn list_core_options(
        &self,
        _: &Path,
        _: &Path,
        rom: Option<&Path>,
    ) -> Result<Vec<CoreOptionDef>, String> {
        let mut w = self.0.lock().unwrap();
        w.options_rom = Some(rom.map(Path::to_path_buf));
        Ok(w.offered.clone())
    }
}

fn app(fake: &Fake) -> App {
    App::new(
        Paths::new("/data"),
        Box::new(fake.clone()),
        Box::new(fake.clone()),
        Box::new(fake.clone()),
        Box::new(fake.clone()),
    )
    .with_launch_grace(Duration::from_millis(1))
}

fn entry(system: &str, path: &str) -> GameEntry {
    GameEntry {
        system: system.into(),
        title: "g".into(),
        path: path.into(),
        size: 1,
    }
}

fn ready_world() -> Fake {
    let f = Fake::default();
    {
        let mut w = f.0.lock().unwrap();
        w.runner = true;
        w.bios_ok = true;
        w.cores.extend(registry::systems().iter().map(|s| s.core));
    }
    f
}

#[test]
fn overview_merges_library_and_linked_folder_without_duplicates() {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.settings.rom_dir = Some("/linked".into());
        w.scans.insert(
            "/data/roms".into(),
            vec![entry("snes", "/data/roms/snes/a.sfc")],
        );
        w.scans.insert(
            "/linked".into(),
            vec![
                entry("snes", "/data/roms/snes/a.sfc"), // same file seen twice
                entry("snes", "/linked/b.sfc"),
            ],
        );
    }
    let o = app(&f).overview();
    assert_eq!(o.games.len(), 2);
    assert!(
        o.games
            .iter()
            .find(|g| g.path.ends_with("a.sfc"))
            .unwrap()
            .imported
    );
    assert!(
        !o.games
            .iter()
            .find(|g| g.path.ends_with("b.sfc"))
            .unwrap()
            .imported
    );
    assert_eq!(
        o.systems
            .iter()
            .find(|s| s.id == "snes")
            .unwrap()
            .game_count,
        2
    );
    assert!(o.runner_found && o.demo_available);
}

#[test]
fn overview_blocks_games_of_a_system_without_its_core() {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.cores.remove("snes9x_libretro");
        w.scans.insert(
            "/data/roms".into(),
            vec![entry("snes", "/data/roms/snes/a.sfc")],
        );
    }
    let o = app(&f).overview();
    assert!(o.games[0]
        .blocked
        .as_ref()
        .unwrap()
        .contains("not installed"));
}

#[test]
fn switching_a_system_off_persists_and_blocks_it() {
    let f = ready_world();
    f.0.lock().unwrap().scans.insert(
        "/data/roms".into(),
        vec![entry("snes", "/data/roms/snes/a.sfc")],
    );
    let a = app(&f);
    a.set_system_enabled("snes".into(), false);
    assert_eq!(f.0.lock().unwrap().settings.disabled, vec!["snes"]);
    assert_eq!(
        a.overview().games[0].blocked.as_deref(),
        Some("Super Nintendo is switched off")
    );
    a.set_system_enabled("snes".into(), true);
    assert!(f.0.lock().unwrap().settings.disabled.is_empty());
}

#[test]
fn favorites_toggle_and_persist() {
    let f = ready_world();
    let a = app(&f);
    assert!(a.toggle_favorite("/x".into()));
    assert!(f.0.lock().unwrap().meta["/x"].favorite);
    assert!(!a.toggle_favorite("/x".into()));
}

#[test]
fn import_reports_one_outcome_per_item() {
    let f = ready_world();
    let out = app(&f).import_roms(
        vec![
            "/in/new.sfc".into(),
            "/in/dup.sfc".into(),
            "/in/emptydir".into(),
        ],
        None,
    );
    assert_eq!(out[0].message, "added to snes");
    assert_eq!(out[1].message, "already in the library");
    assert!(!out[2].ok && out[2].message.contains("no games"));

    let b = app(&f).import_bios(vec!["/x/neogeo.zip".into(), "/x/other.bin".into()]);
    assert!(b[0].ok && b[0].message == "Installed neogeo.zip");
    assert!(!b[1].ok);
}

#[test]
fn removing_a_rom_forgets_its_meta_and_cover() {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.meta
            .insert("/data/roms/snes/a.sfc".into(), GameMeta::default());
        w.covers.insert("/data/roms/snes/a.sfc".into());
    }
    let a = app(&f);
    let out = a.remove_roms(vec![
        "/data/roms/snes/a.sfc".into(),
        "/elsewhere/b.sfc".into(),
    ]);
    assert!(out[0].ok && !out[1].ok);
    let w = f.0.lock().unwrap();
    assert!(w.meta.is_empty() && w.covers.is_empty());
}

// ---------- Steam games in the library (STEAM-1 slice 2) ----------

// one Steam port (TA ruling 1): the games are read through `SteamHost`, failures are `SteamIssue`
use vuretro_core::steam_library::{SteamEntry, SteamGame};

#[derive(Default)]
struct SteamLibWorld {
    games: Vec<SteamGame>,
    stamp: Option<(u64, usize)>,
    /// App IDs Steam was asked to uninstall, in order.
    uninstalls: Vec<u32>,
    uninstall_fails: Option<vuretro_core::steam::IssueKind>,
}

#[derive(Clone, Default)]
struct FakeSteamLib(Arc<Mutex<SteamLibWorld>>);

impl SteamHost for FakeSteamLib {
    fn games(&self) -> Vec<SteamGame> {
        self.0.lock().unwrap().games.clone()
    }
    fn games_stamp(&self) -> Option<(u64, usize)> {
        self.0.lock().unwrap().stamp
    }
    fn uninstall(&self, app_id: u32) -> Result<(), vuretro_core::steam::SteamIssue> {
        let mut w = self.0.lock().unwrap();
        if let Some(kind) = w.uninstall_fails {
            return Err(vuretro_core::steam::SteamIssue::new(kind));
        }
        w.uninstalls.push(app_id);
        Ok(())
    }
}

fn steam_game(app_id: u32, name: &str, installed: bool) -> SteamGame {
    SteamGame {
        app_id,
        name: name.into(),
        install_dir: PathBuf::from(format!(
            "/data/native/steam/prefix/drive_c/Program Files (x86)/Steam/steamapps/common/{name}"
        )),
        size: 5_000,
        installed,
    }
}

fn steam_world() -> (Fake, FakeSteamLib) {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.scans.insert(
            "/data/roms".into(),
            vec![entry("windows", "/data/roms/windows/a.pcgame")],
        );
    }
    let s = FakeSteamLib::default();
    {
        let mut w = s.0.lock().unwrap();
        w.games = vec![
            steam_game(620, "Portal 2", true),
            steam_game(1_145_360, "Hades", false),
        ];
        w.stamp = Some((100, 2));
    }
    (f, s)
}

#[test]
fn steam_games_are_listed_among_the_windows_games_with_their_keys() {
    let (f, s) = steam_world();
    let o = app(&f).with_steam(Box::new(s)).overview();
    let p = o.games.iter().find(|g| g.path == "steam:620").unwrap();
    assert_eq!(
        (p.system.as_str(), p.title.as_str()),
        ("windows", "Portal 2")
    );
    assert_eq!(p.source, Some("steam"));
    assert_eq!(
        p.steam,
        Some(SteamEntry {
            app_id: 620,
            playable: true
        })
    );
    assert!(!p.imported);
    let h = o.games.iter().find(|g| g.path == "steam:1145360").unwrap();
    assert!(!h.steam.unwrap().playable);
    let pc = o
        .games
        .iter()
        .find(|g| g.path.ends_with("a.pcgame"))
        .unwrap();
    assert_eq!((pc.source, pc.steam), (None, None));
    let windows = o.systems.iter().find(|s| s.id == "windows").unwrap();
    assert_eq!(windows.game_count, 3, "the sidebar counts the Steam games");
}

#[test]
fn without_steam_the_library_is_as_before() {
    let (f, _) = steam_world();
    let o = app(&f).overview();
    assert_eq!(o.games.len(), 1);
    assert!(o
        .games
        .iter()
        .all(|g| g.source.is_none() && g.steam.is_none()));
}

#[test]
fn a_game_gone_from_steam_leaves_the_library_and_keeps_its_play_time() {
    let (f, s) = steam_world();
    f.0.lock().unwrap().meta.insert(
        "steam:620".into(),
        GameMeta {
            play_secs: 3_600,
            favorite: true,
            tags: vec!["Puzzle".into()],
            ..Default::default()
        },
    );
    let a = app(&f).with_steam(Box::new(s.clone()));
    let o = a.overview();
    let p = o.games.iter().find(|g| g.path == "steam:620").unwrap();
    assert_eq!(p.play_secs, 3_600);
    assert!(o.collections.contains(&"Puzzle".to_string()));
    s.0.lock().unwrap().games.retain(|g| g.app_id != 620);
    let o = a.overview();
    assert!(o.games.iter().all(|g| g.path != "steam:620"));
    assert_eq!(f.0.lock().unwrap().meta["steam:620"].play_secs, 3_600);
}

#[test]
fn a_steam_key_is_never_removed_as_a_file() {
    let (f, s) = steam_world();
    f.0.lock()
        .unwrap()
        .meta
        .insert("steam:620".into(), GameMeta::default());
    let a = app(&f).with_steam(Box::new(s));
    assert!(a.remove_rom("steam:620").is_err());
    let out = a.remove_roms(vec!["steam:620".into()]);
    assert!(!out[0].ok);
    let w = f.0.lock().unwrap();
    assert!(w.removed.is_empty(), "nothing was deleted");
    assert!(w.meta.contains_key("steam:620"), "its record stays");
}

#[test]
fn uninstall_in_steam_asks_steam_and_deletes_nothing() {
    let (f, s) = steam_world();
    let a = app(&f).with_steam(Box::new(s.clone()));
    a.steam_uninstall_game("steam:620").unwrap();
    assert_eq!(s.0.lock().unwrap().uninstalls, vec![620]);
    let w = f.0.lock().unwrap();
    assert!(w.removed.is_empty() && w.covers.is_empty());
}

#[test]
fn uninstall_refuses_what_steam_does_not_list_and_tells_steams_failures() {
    let (f, s) = steam_world();
    let a = app(&f).with_steam(Box::new(s.clone()));
    assert_eq!(
        a.steam_uninstall_game("steam:999").unwrap_err().kind,
        vuretro_core::steam::IssueKind::NotInstalled
    );
    assert_eq!(
        a.steam_uninstall_game("/data/roms/windows/a.pcgame")
            .unwrap_err()
            .kind,
        vuretro_core::steam::IssueKind::NotInstalled
    );
    s.0.lock().unwrap().uninstall_fails = Some(vuretro_core::steam::IssueKind::SteamDidNotStart);
    assert_eq!(
        a.steam_uninstall_game("steam:620").unwrap_err().kind,
        vuretro_core::steam::IssueKind::SteamDidNotStart
    );
    assert!(s.0.lock().unwrap().uninstalls.is_empty());
    let none = app(&f);
    assert_eq!(
        none.steam_uninstall_game("steam:620").unwrap_err().kind,
        vuretro_core::steam::IssueKind::NotMac
    );
}

#[test]
fn the_manifests_changing_is_noticed_once_and_new_games_get_their_date() {
    let (f, s) = steam_world();
    let a = app(&f).with_steam(Box::new(s.clone()));
    assert!(!a.steam_games_tick(), "the first look only learns");
    assert!(!a.steam_games_tick(), "nothing changed");
    assert!(
        f.0.lock()
            .unwrap()
            .meta
            .get("steam:620")
            .is_none_or(|m| m.added_at == 0),
        "games already there are not new"
    );
    {
        let mut w = s.0.lock().unwrap();
        w.games.push(steam_game(400, "Portal", true));
        w.stamp = Some((150, 3));
    }
    assert!(a.steam_games_tick());
    assert!(!a.steam_games_tick());
    assert!(f.0.lock().unwrap().meta["steam:400"].added_at > 0);
    // an update rewrites a manifest: same count, newer time
    s.0.lock().unwrap().stamp = Some((160, 3));
    assert!(a.steam_games_tick());
    // Steam removed: no manifests left
    s.0.lock().unwrap().stamp = None;
    assert!(a.steam_games_tick());
    assert!(!app(&f).steam_games_tick(), "no Steam, nothing to tell");
}

#[test]
fn steams_status_counts_the_games_the_library_lists() {
    let (f, s) = steam_world();
    let a = app(&f).with_steam(Box::new(s.clone()));
    // TD 7.1: `SteamStatus.games` is the count of the Steam games listed (each app once)
    assert_eq!(a.steam_status().games, 2);
    s.0.lock()
        .unwrap()
        .games
        .push(steam_game(620, "Portal 2", true));
    assert_eq!(a.steam_status().games, 2, "an app found twice counts once");
    s.0.lock().unwrap().games.clear();
    assert_eq!(a.steam_status().games, 0);
    assert_eq!(app(&f).steam_status().games, 0, "no Steam");
}

#[test]
fn show_in_folder_of_a_steam_game_is_its_install_folder() {
    let (f, s) = steam_world();
    let a = app(&f).with_steam(Box::new(s));
    assert!(a
        .steam_game_dir("steam:620")
        .unwrap()
        .ends_with("steamapps/common/Portal 2"));
    assert_eq!(a.steam_game_dir("steam:999"), None);
    assert_eq!(a.steam_game_dir("/data/roms/windows/a.pcgame"), None);
}

#[test]
fn a_steam_games_cover_is_named_from_its_key() {
    let p = Paths::new("/data");
    assert_eq!(
        p.cover_file(Path::new("steam:1234560")),
        PathBuf::from("/data/covers/steam_1234560.png")
    );
}

#[test]
fn launch_rejects_missing_bios_and_core_before_spawning() {
    let f = ready_world();
    let a = app(&f);
    // Neo Geo needs its BIOS
    f.0.lock().unwrap().bios_ok = false;
    let err = a
        .launch_game("/data/roms/neogeo/g.zip".into(), None)
        .err()
        .unwrap();
    assert!(err.starts_with("BIOS missing"), "{err}");
    // PlayStation does not: the core has a built-in BIOS
    assert!(a.launch_game("/data/roms/psx/g.cue".into(), None).is_ok());
    let started = f.0.lock().unwrap().spawned.len();
    assert_eq!(started, 1, "only the PlayStation game started");

    {
        let mut w = f.0.lock().unwrap();
        w.bios_ok = true;
        w.cores.remove("pcsx_rearmed_libretro");
    }
    let err = a
        .launch_game("/data/roms/psx/g.cue".into(), None)
        .err()
        .unwrap();
    assert!(err.contains("not installed"), "{err}");

    let err = a.launch_game("/x/readme.txt".into(), None).err().unwrap();
    assert_eq!(err, "unknown system for this file");
    assert_eq!(
        f.0.lock().unwrap().spawned.len(),
        started,
        "nothing else started"
    );
}

#[test]
fn launch_reports_an_early_crash_with_the_log_tail() {
    let f = ready_world();
    f.0.lock().unwrap().runner_exit = Some(Exit {
        success: false,
        code: Some(1),
        detail: "bad rom".into(),
    });
    let err = app(&f)
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .err()
        .unwrap();
    assert_eq!(err, "bad rom");
}

#[test]
fn launch_tracks_play_time_until_exit() {
    let f = ready_world();
    let a = app(&f);
    let running = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .expect("still running after the grace period");
    let spawn = f.0.lock().unwrap().spawned[0].clone();
    assert_eq!(spawn.rom, PathBuf::from("/data/roms/snes/a.sfc"));
    assert_eq!(spawn.system_dir, PathBuf::from("/data/system"));
    assert!(f.0.lock().unwrap().meta["/data/roms/snes/a.sfc"].last_played > 0);

    a.wait_for_exit(running);
    assert!(f
        .0
        .lock()
        .unwrap()
        .meta
        .contains_key("/data/roms/snes/a.sfc"));
}

#[test]
fn demo_runs_without_tracking() {
    let f = ready_world();
    let a = app(&f);
    let running = a.launch_demo().unwrap().unwrap();
    a.wait_for_exit(running);
    assert!(f.0.lock().unwrap().meta.is_empty());
    assert_eq!(
        f.0.lock().unwrap().spawned[0].rom,
        PathBuf::from("/data/demo.test")
    );
}

#[test]
fn covers_are_planned_once_and_failures_are_not_retried() {
    let f = ready_world();
    let a = app(&f);
    let games = vec![
        ("/data/roms/snes/a.sfc".to_string(), "snes".to_string()),
        ("/data/roms/snes/b.sfc".to_string(), "snes".to_string()),
    ];
    f.0.lock()
        .unwrap()
        .covers
        .insert("/data/roms/snes/b.sfc".into()); // already has one

    assert!(
        a.request_covers(games.clone()),
        "one job: a worker must run"
    );
    // a second request while the first is running needs no second worker
    assert!(!a.request_covers(games.clone()));

    // the capture fails: reported nowhere, but remembered
    let made = Mutex::new(Vec::new());
    a.run_covers(|k| made.lock().unwrap().push(k.to_string()));
    assert!(made.lock().unwrap().is_empty());
    assert_eq!(f.0.lock().unwrap().captured, vec!["/data/roms/snes/a.sfc"]);
    assert!(f.0.lock().unwrap().scratch_cleared);
    assert!(!a.request_covers(games), "failed game is not retried");
}

#[test]
fn covers_that_succeed_are_announced() {
    let f = ready_world();
    f.0.lock().unwrap().cover_ok = true;
    let a = app(&f);
    assert!(a.request_covers(vec![("/g.sfc".into(), "snes".into())]));
    let made = Mutex::new(Vec::new());
    a.run_covers(|k| made.lock().unwrap().push(k.to_string()));
    assert_eq!(*made.lock().unwrap(), vec!["/g.sfc"]);
    // finished: a new worker may start for a new request
    assert!(a.request_covers(vec![("/h.sfc".into(), "snes".into())]));
}

fn snes(path: &str) -> (String, String) {
    (path.to_string(), "snes".to_string())
}

#[test]
fn a_newer_request_replaces_the_waiting_one_so_only_what_is_on_screen_is_made() {
    let f = ready_world();
    f.0.lock().unwrap().cover_ok = true;
    let a = app(&f);
    // the first screen of games asks; a worker is needed
    assert!(a.request_covers(vec![snes("/a"), snes("/b"), snes("/c")]));
    // before it gets to work the user scrolls: other games are on screen now
    assert!(
        !a.request_covers(vec![snes("/x"), snes("/y")]),
        "the worker is already running"
    );
    a.run_covers(|_| {});
    assert_eq!(
        f.0.lock().unwrap().captured,
        vec!["/x", "/y"],
        "the games scrolled past are not made, the new ones go in the order given"
    );
}

#[test]
fn an_empty_request_drops_what_was_waiting() {
    let f = ready_world();
    f.0.lock().unwrap().cover_ok = true;
    let a = app(&f);
    assert!(a.request_covers(vec![snes("/a"), snes("/b")]));
    // everything on screen already has a picture
    f.0.lock().unwrap().covers.insert("/n".into());
    assert!(!a.request_covers(vec![snes("/n")]));
    a.run_covers(|_| {});
    assert!(
        f.0.lock().unwrap().captured.is_empty(),
        "nothing is made for nothing"
    );
    // and the worker stopped: the next request starts a new one
    assert!(a.request_covers(vec![snes("/z")]));
}

#[test]
fn games_that_have_art_or_cannot_run_are_not_planned() {
    let f = ready_world();
    f.0.lock().unwrap().covers.insert("/has".into());
    f.0.lock().unwrap().cores.remove("snes9x_libretro");
    let a = app(&f);
    // no core for snes: nothing can be made, so no worker
    assert!(!a.request_covers(vec![snes("/has"), snes("/none")]));
}

#[test]
fn game_settings_are_clamped_before_saving() {
    let f = ready_world();
    let a = app(&f);
    let saved = a
        .set_game_settings(GameSettings {
            window_scale: 99,
            volume: 250,
            ..GameSettings::default()
        })
        .unwrap();
    assert_eq!((saved.window_scale, saved.volume), (8, 100));
    assert_eq!(f.0.lock().unwrap().game_settings.as_ref().unwrap(), &saved);
    assert_eq!(a.game_settings(), saved);
}

#[test]
fn controls_round_trip_and_save_errors_reach_the_caller() {
    let f = ready_world();
    let a = app(&f);
    assert_eq!(a.controls(), a.default_controls());
    let c = a.set_controls(a.default_controls()).unwrap();
    assert_eq!(a.controls(), c);
    // a macro store that fails: the error is not swallowed
    f.0.lock().unwrap().macros_fail = true;
    assert_eq!(
        a.set_macros(MacroConfig::default()).unwrap_err(),
        "disk full"
    );
}

struct FakeMachine(f32, u32);

impl Machine for FakeMachine {
    fn info(&self) -> MachineInfo {
        MachineInfo {
            cpu_name: "Test CPU".into(),
            cpu_cores: self.1,
            ram_gb: self.0,
            os: "test".into(),
        }
    }
}

#[test]
fn three_d_systems_are_off_by_default_judged_against_the_machine_and_blocked_without_a_renderer() {
    let f = ready_world();
    f.0.lock().unwrap().scans.insert(
        "/data/roms".into(),
        vec![entry("n64", "/data/roms/n64/g.z64")],
    );
    let a = app(&f).with_machine(Box::new(FakeMachine(4.0, 8)));
    let ov = a.overview();
    assert_eq!(ov.machine.as_ref().unwrap().cpu_cores, 8);
    let n64 = ov.systems.iter().find(|s| s.id == "n64").unwrap();
    assert!(
        n64.hardware && !n64.enabled,
        "off until the user turns it on"
    );
    let verdict = n64.assessment.as_ref().unwrap();
    assert_eq!(verdict.level, Level::Marginal, "{verdict:?}"); // 4 GB = the minimum
    assert!(ov
        .systems
        .iter()
        .find(|s| s.id == "nes")
        .unwrap()
        .assessment
        .is_none());

    a.set_system_enabled("n64".into(), true);
    assert_eq!(f.0.lock().unwrap().settings.hardware_on, vec!["n64"]);
    assert!(f.0.lock().unwrap().settings.disabled.is_empty());
    let ov = a.overview();
    assert!(ov.systems.iter().find(|s| s.id == "n64").unwrap().enabled);
    // switched on, but this build cannot draw 3D yet: the game says why
    assert!(ov.games[0]
        .blocked
        .as_deref()
        .unwrap()
        .contains("3D renderer"));
    a.set_system_enabled("n64".into(), false);
    assert!(f.0.lock().unwrap().settings.hardware_on.is_empty());

    // without a measurement there is no verdict
    let bare = app(&f).overview();
    assert!(bare.machine.is_none());
}

#[test]
fn a_system_can_be_switched_to_another_listed_core() {
    let f = ready_world();
    let a = app(&f);
    // default first
    let nes = |a: &App| {
        a.overview()
            .systems
            .into_iter()
            .find(|s| s.id == "nes")
            .unwrap()
    };
    assert_eq!(nes(&a).core, "fceumm_libretro");
    assert_eq!(nes(&a).core_choices.len(), 3);

    a.set_system_core("nes", "mesen_libretro").unwrap();
    assert_eq!(nes(&a).core, "mesen_libretro");
    assert_eq!(f.0.lock().unwrap().settings.cores["nes"], "mesen_libretro");
    // not installed -> the system reports its chosen core as missing
    f.0.lock().unwrap().cores.remove("mesen_libretro");
    assert!(!nes(&a).core_installed);

    // going back to the default clears the entry
    a.set_system_core("nes", "fceumm_libretro").unwrap();
    assert!(f.0.lock().unwrap().settings.cores.is_empty());
    // a core the registry does not list for that system is refused
    assert!(a.set_system_core("nes", "snes9x_libretro").is_err());
    assert!(a.set_system_core("nope", "x").is_err());
}

#[test]
fn a_game_can_run_on_a_core_of_its_own() {
    let f = ready_world();
    f.0.lock().unwrap().cores.insert("mesen_libretro");
    let a = app(&f);
    let (mine, other) = ("/data/roms/nes/a.nes", "/data/roms/nes/b.nes");
    let core_used = |path: &str| {
        // one game at a time: close it again
        if let Some(running) = a.launch_game(path.into(), None).unwrap() {
            a.wait_for_exit(running);
        }
        f.0.lock().unwrap().spawned.last().unwrap().core.clone()
    };
    assert_eq!(core_used(mine), PathBuf::from("/cores/fceumm_libretro"));

    a.set_game_core(mine.into(), Some("mesen_libretro".into()))
        .unwrap();
    assert_eq!(core_used(mine), PathBuf::from("/cores/mesen_libretro"));
    // the other games of the system keep the system's core
    assert_eq!(core_used(other), PathBuf::from("/cores/fceumm_libretro"));
    assert_eq!(
        f.0.lock().unwrap().meta[mine].core.as_deref(),
        Some("mesen_libretro")
    );

    // a core that cannot run the system is refused, and the pick stays
    assert!(a
        .set_game_core(mine.into(), Some("snes9x_libretro".into()))
        .is_err());
    assert_eq!(core_used(mine), PathBuf::from("/cores/mesen_libretro"));

    // back to the system's core
    a.set_game_core(mine.into(), None).unwrap();
    assert_eq!(core_used(mine), PathBuf::from("/cores/fceumm_libretro"));
}

#[test]
fn a_system_whose_chosen_core_is_missing_plays_with_another_installed_one() {
    let f = ready_world(); // only the default core of each system is installed
    let a = app(&f);
    a.set_system_core("nes", "mesen_libretro").unwrap(); // chosen, but not installed
    let path = "/data/roms/nes/a.nes";
    a.launch_game(path.into(), None).unwrap();
    assert_eq!(
        f.0.lock().unwrap().spawned.last().unwrap().core,
        PathBuf::from("/cores/fceumm_libretro")
    );
    // a core the user picked for the game itself is not swapped
    a.set_game_core(path.into(), Some("mesen_libretro".into()))
        .unwrap();
    let err = a.launch_game(path.into(), None).err().unwrap();
    assert!(err.contains("mesen_libretro not installed"), "{err}");
}

#[test]
fn only_one_game_can_be_open_at_a_time() {
    let f = ready_world();
    let a = app(&f);
    let first = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .expect("running");
    // a second one is refused while the first is open, and nothing is started for it
    let err = a
        .launch_game("/data/roms/snes/b.sfc".into(), None)
        .err()
        .unwrap();
    assert!(err.starts_with("a is already open"), "{err}");
    assert!(a.launch_demo().is_err());
    assert_eq!(f.0.lock().unwrap().spawned.len(), 1);

    // once the first is closed the place is free again
    a.wait_for_exit(first);
    assert!(a
        .launch_game("/data/roms/snes/b.sfc".into(), None)
        .unwrap()
        .is_some());
    assert_eq!(f.0.lock().unwrap().spawned.len(), 2);
}

#[test]
fn a_game_that_fails_to_start_does_not_keep_the_place() {
    let f = ready_world();
    f.0.lock().unwrap().runner_exit = Some(Exit {
        success: false,
        code: Some(1),
        detail: "bad rom".into(),
    });
    let a = app(&f);
    assert!(a.launch_game("/data/roms/snes/a.sfc".into(), None).is_err());
    f.0.lock().unwrap().runner_exit = None;
    assert!(a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .is_some());
}

struct FakeInstaller {
    fail: bool,
    calls: Arc<Mutex<Vec<String>>>,
}

impl CoreInstaller for FakeInstaller {
    fn install(&self, stem: &str, progress: &dyn Fn(u8)) -> Result<std::path::PathBuf, String> {
        self.calls.lock().unwrap().push(stem.to_string());
        progress(50);
        if self.fail {
            Err("download failed: offline".into())
        } else {
            Ok(format!("/data/cores/{stem}").into())
        }
    }
}

#[test]
fn the_cores_of_the_systems_that_are_on_and_missing_can_be_listed_for_one_download() {
    let f = Fake::default(); // no core is installed
    f.0.lock().unwrap().runner = true;
    let installer = || {
        Box::new(FakeInstaller {
            fail: false,
            calls: Arc::new(Mutex::new(Vec::new())),
        })
    };
    // a build that cannot download has nothing to list
    assert!(app(&f).missing_cores(true).is_empty());
    let a = app(&f).with_installer(installer());
    let all = a.missing_cores(false);
    assert!(all.iter().any(|c| c == "fceumm_libretro"));
    assert!(
        all.iter().enumerate().all(|(i, c)| !all[..i].contains(c)),
        "one entry for each core"
    );
    // a system that is switched off is left out, and a core that is there too
    a.set_system_enabled("nes".into(), false);
    f.0.lock().unwrap().cores.insert("snes9x_libretro");
    let some = a.missing_cores(false);
    assert!(!some
        .iter()
        .any(|c| c == "fceumm_libretro" || c == "snes9x_libretro"));
    // asked for, the systems that are off count too
    assert!(a.missing_cores(true).iter().any(|c| c == "fceumm_libretro"));
    // the installer that cannot tell has no updates
    assert_eq!(a.core_updates(), Ok(Vec::new()));
}

#[test]
fn play_knows_which_core_has_to_be_downloaded_first() {
    let installer = || {
        Box::new(FakeInstaller {
            fail: false,
            calls: Arc::new(Mutex::new(Vec::new())),
        })
    };
    let f = Fake::default(); // no core is installed
    {
        let mut w = f.0.lock().unwrap();
        w.runner = true;
        w.bios_ok = true;
    }
    let nes = "/data/roms/nes/a.nes";
    let a = app(&f).with_installer(installer());
    // nothing installed: the system's core is the one to get
    assert_eq!(a.core_to_install(nes).as_deref(), Some("fceumm_libretro"));
    // another core of the system is there: the game starts with it, nothing to get
    f.0.lock().unwrap().cores.insert("mesen_libretro");
    assert_eq!(a.core_to_install(nes), None);
    // a core chosen for the game alone is the one to get when it is missing
    f.0.lock().unwrap().cores.clear();
    a.set_game_core(nes.into(), Some("mesen_libretro".into()))
        .unwrap();
    assert_eq!(a.core_to_install(nes).as_deref(), Some("mesen_libretro"));
    // unknown files, and a build that cannot download, have nothing to get
    assert_eq!(a.core_to_install("/x/readme.txt"), None);
    assert_eq!(app(&f).core_to_install(nes), None);
}

#[test]
fn cores_install_through_the_port_and_only_known_ones() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let make = |fail| {
        app(&ready_world()).with_installer(Box::new(FakeInstaller {
            fail,
            calls: calls.clone(),
        }))
    };
    let seen = Mutex::new(Vec::new());
    make(false)
        .install_core("fceumm_libretro", |p| seen.lock().unwrap().push(p))
        .unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![50]);
    assert_eq!(*calls.lock().unwrap(), vec!["fceumm_libretro"]);

    // a name outside the registry never reaches the installer
    let err = make(false).install_core("../evil", |_| {}).unwrap_err();
    assert!(err.contains("not a core"));
    assert_eq!(calls.lock().unwrap().len(), 1);

    // failures reach the caller, and the core can be tried again afterwards
    let a = make(true);
    assert!(a
        .install_core("fceumm_libretro", |_| {})
        .unwrap_err()
        .contains("offline"));
    assert!(a
        .install_core("fceumm_libretro", |_| {})
        .unwrap_err()
        .contains("offline"));

    // without an installer the app says so
    assert!(app(&ready_world())
        .install_core("fceumm_libretro", |_| {})
        .unwrap_err()
        .contains("cannot download"));
}

fn offered(key: &str, values: &[&str]) -> CoreOptionDef {
    CoreOptionDef {
        key: key.into(),
        description: format!("{key} option"),
        values: values.iter().map(|v| v.to_string()).collect(),
        frontend_default: None,
    }
}

#[test]
fn core_options_merge_saved_choices_and_save_only_overrides() {
    let f = ready_world();
    f.0.lock().unwrap().offered = vec![
        offered("region", &["auto", "pal", "ntsc"]),
        offered("overscan", &["off", "on"]),
        offered("empty", &[]),
    ];
    let a = app(&f);
    let opts = a.core_options("snes9x_libretro").unwrap();
    assert_eq!(opts.len(), 2, "options without values are hidden");
    assert!(opts.iter().all(|o| o.value == o.default));

    a.set_core_options(
        "snes9x_libretro",
        [("region".to_string(), "pal".to_string())].into(),
    )
    .unwrap();
    let opts = a.core_options("snes9x_libretro").unwrap();
    assert_eq!(opts[0].value, "pal");
    assert_eq!(opts[1].value, "off");

    // a saved value the core no longer offers falls back to the default
    f.0.lock().unwrap().core_options.insert(
        "snes9x_libretro".into(),
        [("region".to_string(), "mars".to_string())].into(),
    );
    assert_eq!(a.core_options("snes9x_libretro").unwrap()[0].value, "auto");

    // unknown cores and values that cannot be stored are refused
    assert!(a.core_options("../x").is_err());
    assert!(a.set_core_options("../x", BTreeMap::new()).is_err());
    let bad = [("k".to_string(), "a\nb=1".to_string())].into();
    assert!(a.set_core_options("snes9x_libretro", bad).is_err());
    let bad = [("a=b".to_string(), "x".to_string())].into();
    assert!(a.set_core_options("snes9x_libretro", bad).is_err());
}

#[test]
fn core_options_need_the_core_to_be_installed() {
    let f = Fake::default();
    f.0.lock().unwrap().runner = true;
    let err = app(&f).core_options("snes9x_libretro").unwrap_err();
    assert!(err.contains("not installed"));
}

#[test]
fn a_game_starts_from_the_chosen_save_slot() {
    let f = ready_world();
    f.0.lock().unwrap().slots = vec![SlotInfo {
        slot: 2,
        saved_at: 5,
        has_thumb: true,
    }];
    let a = app(&f);
    assert_eq!(a.save_slots("/data/roms/snes/a.sfc")[0].slot, 2);
    assert_eq!(
        a.slot_thumbnail("/data/roms/snes/a.sfc", 1),
        Some(vec![0x89, b'P'])
    );

    // one game at a time: the first is closed before the next
    if let Ok(Some(first)) = a.launch_game("/data/roms/snes/a.sfc".into(), Some(2)) {
        a.wait_for_exit(first);
    }
    a.launch_game("/data/roms/snes/a.sfc".into(), None).ok();
    let spawned = f.0.lock().unwrap().spawned.clone();
    assert_eq!(spawned[0].load_slot, Some(2));
    assert_eq!(spawned[1].load_slot, None);
}

#[test]
fn games_get_official_names_from_dats_and_duplicates_are_flagged() {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.scans.insert(
            "/data/roms".into(),
            vec![
                entry("snes", "/data/roms/snes/a.sfc"),
                entry("snes", "/data/roms/snes/a copy.sfc"),
                entry("snes", "/data/roms/snes/b.sfc"),
            ],
        );
        w.names
            .insert("/data/roms/snes/a.sfc".into(), "Super A (USA)".into());
        w.names
            .insert("/data/roms/snes/a copy.sfc".into(), "Super A (USA)".into());
    }
    let a = app(&f);
    // no DAT added yet: nothing to look up
    assert_eq!(a.identify_games(), 0);
    assert!(a.overview().games.iter().all(|g| !g.identified));
    assert_eq!(a.overview().dat_entries, 0);

    let out = a.import_dats(vec!["/x/snes.dat".into(), "/x/readme.txt".into()]);
    assert!(out[0].ok && !out[1].ok);
    assert_eq!(a.identify_games(), 2);
    assert_eq!(a.identify_games(), 0, "already looked up: no second pass");

    let ov = a.overview();
    assert_eq!(ov.dat_entries, 3);
    let by = |p: &str| ov.games.iter().find(|g| g.path == p).unwrap().clone();
    let a1 = by("/data/roms/snes/a.sfc");
    assert_eq!(
        (a1.title.as_str(), a1.identified, a1.duplicate),
        ("Super A (USA)", true, true)
    );
    let b = by("/data/roms/snes/b.sfc");
    assert_eq!(
        (b.title.as_str(), b.identified, b.duplicate),
        ("g", false, false)
    );
    // the name is saved
    assert_eq!(
        f.0.lock().unwrap().meta["/data/roms/snes/a.sfc"]
            .name
            .as_deref(),
        Some("Super A (USA)")
    );
}

#[test]
fn collections_are_cleaned_saved_and_listed() {
    let f = ready_world();
    f.0.lock().unwrap().scans.insert(
        "/data/roms".into(),
        vec![entry("snes", "/data/roms/snes/a.sfc")],
    );
    let a = app(&f);
    let tags = a.set_tags(
        "/data/roms/snes/a.sfc".into(),
        vec![" RPG ".into(), "rpg".into(), "".into(), "Co-op".into()],
    );
    assert_eq!(tags, vec!["RPG", "Co-op"]);
    let ov = a.overview();
    assert_eq!(ov.games[0].tags, vec!["RPG", "Co-op"]);
    assert_eq!(ov.collections, vec!["Co-op", "RPG"]);
    assert!(a
        .set_tags("/data/roms/snes/a.sfc".into(), vec![])
        .is_empty());
    assert!(a.overview().collections.is_empty());
}

struct FakeArt {
    f: Fake,
    has: bool,
}

impl ArtSource for FakeArt {
    fn id(&self) -> &'static str {
        "fake"
    }
    fn boxart(&self, q: &ArtQuery) -> Result<Option<Vec<u8>>, String> {
        let (folder, name) = (q.thumbnails, q.name);
        self.f
            .0
            .lock()
            .unwrap()
            .art_calls
            .push((folder.to_string(), name.to_string()));
        Ok(self.has.then(|| b"\x89PNG".to_vec()))
    }
}

fn art_world() -> Fake {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.scans.insert(
            "/data/roms".into(),
            vec![
                entry("snes", "/data/roms/snes/a.sfc"),
                entry("snes", "/data/roms/snes/unnamed.sfc"),
            ],
        );
        w.meta.insert(
            "/data/roms/snes/a.sfc".into(),
            GameMeta {
                name: Some("Super A (USA)".into()),
                ..Default::default()
            },
        );
    }
    f
}

#[test]
fn art_is_only_downloaded_when_switched_on_and_only_for_named_games() {
    let f = art_world();
    let a = app(&f).with_art_source(Box::new(FakeArt {
        f: f.clone(),
        has: true,
    }));
    // off by default: nothing is sent anywhere
    assert_eq!(a.fetch_art(|_| {}), 0);
    assert!(f.0.lock().unwrap().art_calls.is_empty());

    a.set_fetch_art(true);
    assert!(a.overview().fetch_art);
    let made = Mutex::new(Vec::new());
    assert_eq!(a.fetch_art(|k| made.lock().unwrap().push(k.to_string())), 1);
    assert_eq!(*made.lock().unwrap(), vec!["/data/roms/snes/a.sfc"]);
    assert_eq!(
        f.0.lock().unwrap().art_calls,
        vec![(
            "Nintendo - Super Nintendo Entertainment System".to_string(),
            "Super A (USA)".to_string()
        )]
    );
    // art exists now: no second request
    assert_eq!(a.fetch_art(|_| {}), 0);
    assert_eq!(f.0.lock().unwrap().art_calls.len(), 1);
}

#[test]
fn games_the_server_has_no_art_for_are_not_asked_again() {
    let f = art_world();
    let a = app(&f).with_art_source(Box::new(FakeArt {
        f: f.clone(),
        has: false,
    }));
    a.set_fetch_art(true);
    assert_eq!(a.fetch_art(|_| {}), 0);
    assert_eq!(a.fetch_art(|_| {}), 0);
    assert_eq!(f.0.lock().unwrap().art_calls.len(), 1);
}

#[test]
fn cheats_are_saved_per_game_and_size_limited() {
    let f = ready_world();
    let a = app(&f);
    assert_eq!(a.cheats("/r/a.sfc"), "");
    a.set_cheats("/r/a.sfc", "7E0DBE05\n").unwrap();
    assert_eq!(a.cheats("/r/a.sfc"), "7E0DBE05\n");
    assert_eq!(a.cheats("/r/b.sfc"), "");
    assert!(a.set_cheats("/r/a.sfc", &"x".repeat(70_000)).is_err());
}

#[test]
fn a_chosen_cover_is_kept_and_never_replaced_by_a_download() {
    let f = art_world();
    let a = app(&f).with_art_source(Box::new(FakeArt {
        f: f.clone(),
        has: true,
    }));
    a.set_fetch_art(true);
    a.set_custom_art("/data/roms/snes/a.sfc", "/pics/mine.png")
        .unwrap();
    assert!(a
        .set_custom_art("/data/roms/snes/a.sfc", "/pics/doc.txt")
        .is_err());
    // a.sfc has a name and a server picture, but the user's choice wins
    assert_eq!(a.fetch_art(|_| {}), 0);
    assert!(f.0.lock().unwrap().art_calls.is_empty());
    a.clear_art("/data/roms/snes/a.sfc");
    assert_eq!(a.fetch_art(|_| {}), 1);
}

#[test]
fn image_types_are_told_by_their_first_bytes() {
    assert_eq!(image_mime(b"\x89PNG\r\n"), Some("image/png"));
    assert_eq!(image_mime(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
    assert_eq!(image_mime(b"GIF89a"), None);
}

struct Tagged {
    f: Fake,
    id: &'static str,
    has: bool,
}

impl ArtSource for Tagged {
    fn id(&self) -> &'static str {
        self.id
    }
    fn boxart(&self, q: &ArtQuery) -> Result<Option<Vec<u8>>, String> {
        self.f.0.lock().unwrap().art_calls.push((
            self.id.to_string(),
            format!("{}|{}|{:?}", q.name, q.screenscraper_id, q.login),
        ));
        Ok(self.has.then(|| vec![0xFF, 0xD8, 0xFF, 1]))
    }
}

#[test]
fn art_sources_are_tried_in_order_and_get_the_users_login() {
    let f = art_world();
    let a = app(&f)
        .with_art_source(Box::new(Tagged {
            f: f.clone(),
            id: "first",
            has: false,
        }))
        .with_art_source(Box::new(Tagged {
            f: f.clone(),
            id: "second",
            has: true,
        }));
    a.set_fetch_art(true);
    a.set_screenscraper("  me ".into(), "pw".into());
    let ov = a.overview();
    assert_eq!(ov.art_sources, vec!["first", "second"]);
    assert_eq!(ov.screenscraper_user.as_deref(), Some("me"));

    assert_eq!(a.fetch_art(|_| {}), 1);
    let calls = f.0.lock().unwrap().art_calls.clone();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, "first");
    assert!(
        calls[1]
            .1
            .contains("Super A (USA)|4|Some((\"me\", \"pw\"))"),
        "{calls:?}"
    );

    // an empty user name forgets the login
    a.set_screenscraper(String::new(), String::new());
    assert!(a.overview().screenscraper_user.is_none());
}

#[test]
fn a_system_can_override_window_crt_and_rewind_while_the_rest_stays_general() {
    let f = ready_world();
    let a = app(&f);
    a.set_game_settings(GameSettings {
        window_scale: 2,
        volume: 60,
        ..Default::default()
    })
    .unwrap();

    // everything: no overrides
    let all = a.scoped_settings(None).unwrap();
    assert_eq!(
        (all.effective.window_scale, all.inherited.window_scale),
        (2, 2)
    );
    assert!(all.overridden.is_empty());

    // a system: its own size and CRT, the general volume
    let gba = a
        .set_system_override(
            "gba",
            Override {
                window_scale: Some(5),
                crt: Some(true),
                ..Override::default()
            },
        )
        .unwrap();
    assert_eq!(
        (
            gba.effective.window_scale,
            gba.effective.crt,
            gba.effective.volume
        ),
        (5, true, 60)
    );
    assert_eq!(gba.inherited.window_scale, 2);
    assert_eq!(gba.overridden.window_scale, Some(5));
    assert!(a
        .scoped_settings(Some("psx"))
        .unwrap()
        .overridden
        .is_empty());

    // changing the general size later still reaches systems that did not override it
    a.set_game_settings(GameSettings {
        window_scale: 3,
        volume: 60,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        a.scoped_settings(Some("psx"))
            .unwrap()
            .effective
            .window_scale,
        3
    );
    assert_eq!(
        a.scoped_settings(Some("gba"))
            .unwrap()
            .effective
            .window_scale,
        5
    );

    // an empty override removes the system's entry; unknown systems are refused
    a.set_system_override("gba", Override::default()).unwrap();
    assert!(f.0.lock().unwrap().overrides.systems.is_empty());
    assert!(a.set_system_override("nope", Override::default()).is_err());
    assert!(a.scoped_settings(Some("nope")).is_err());
}

#[test]
fn a_system_can_have_its_own_key_bindings_and_go_back_to_the_general_ones() {
    let f = ready_world();
    let a = app(&f);
    let general = a.controls_for(None).unwrap();
    assert!(!general.custom);
    // no bindings of its own: the general ones, not marked custom
    let snes = a.controls_for(Some("snes")).unwrap();
    assert!(!snes.custom);

    let mut own = ControlsConfig::default();
    own.players[0].deadzone = 0.5;
    let saved = a.set_controls_for("snes", own.clone()).unwrap();
    assert!(saved.custom);
    assert_eq!(
        a.controls_for(Some("snes")).unwrap().config.players[0].deadzone,
        0.5
    );
    assert!(a.controls_for(Some("snes")).unwrap().custom);
    assert!(
        !a.controls_for(Some("gba")).unwrap().custom,
        "other systems are untouched"
    );

    let back = a.reset_controls_for("snes").unwrap();
    assert!(!back.custom);
    assert!(a.set_controls_for("nope", own).is_err());
}

#[test]
fn one_game_can_override_on_top_of_its_system_and_other_games_are_untouched() {
    let f = ready_world();
    let a = app(&f);
    a.set_game_settings(GameSettings {
        window_scale: 2,
        ..Default::default()
    })
    .unwrap();
    a.set_system_override(
        "snes",
        Override {
            window_scale: Some(4),
            ..Default::default()
        },
    )
    .unwrap();

    // a SNES game with no override of its own inherits the system's size
    let mario = "/data/roms/snes/Super Mario World.sfc";
    let g = a.game_override(mario);
    assert_eq!((g.effective.window_scale, g.inherited.window_scale), (4, 4));
    assert!(g.overridden.is_empty());

    // the game takes its own size and CRT; its system and sibling games keep theirs
    let g = a
        .set_game_override(
            mario,
            Override {
                window_scale: Some(6),
                crt: Some(true),
                ..Override::default()
            },
        )
        .unwrap();
    assert_eq!((g.effective.window_scale, g.effective.crt), (6, true));
    assert_eq!(
        g.inherited.window_scale, 4,
        "what it falls back to is the system's size"
    );
    assert!(f
        .0
        .lock()
        .unwrap()
        .overrides
        .games
        .contains_key("Super Mario World"));
    let other = a.game_override("/data/roms/snes/Zelda.sfc");
    assert_eq!(
        (other.effective.window_scale, other.effective.crt),
        (4, false)
    );
    assert_eq!(
        a.scoped_settings(Some("snes"))
            .unwrap()
            .effective
            .window_scale,
        4
    );
    // a game of another system inherits the general size
    assert_eq!(
        a.game_override("/data/roms/gba/Metroid.gba")
            .effective
            .window_scale,
        2
    );

    // clearing everything removes the entry
    a.set_game_override(mario, Override::default()).unwrap();
    assert!(f.0.lock().unwrap().overrides.games.is_empty());
}

#[test]
fn key_bindings_resolve_game_then_system_then_general() {
    let f = ready_world();
    let a = app(&f);
    let zelda = "/data/roms/snes/Zelda.sfc";
    let mario = "/data/roms/snes/Mario.sfc";
    let with_dz = |v: f32| {
        let mut c = ControlsConfig::default();
        c.players[0].deadzone = v;
        c
    };
    let dz = |s: ScopedControls| (s.config.players[0].deadzone, s.custom);
    let general = ControlsConfig::default().players[0].deadzone;

    // nothing customised: the general bindings, not marked custom
    assert_eq!(dz(a.controls_for_game(zelda)), (general, false));

    // the SNES has its own: every SNES game follows it, other systems do not
    a.set_controls_for("snes", with_dz(0.3)).unwrap();
    assert_eq!(
        dz(a.controls_for_game(zelda)),
        (0.3, false),
        "inherited, not the game's own"
    );
    assert_eq!(
        dz(a.controls_for_game("/data/roms/gba/Metroid.gba")),
        (general, false)
    );

    // a game of its own wins over its system, and only for that game
    let saved = a.set_controls_for_game(zelda, with_dz(0.7)).unwrap();
    assert!(saved.custom);
    assert_eq!(dz(a.controls_for_game(zelda)), (0.7, true));
    assert_eq!(dz(a.controls_for_game(mario)), (0.3, false));

    // dropping the game's bindings falls back to the system's
    assert_eq!(dz(a.reset_controls_for_game(zelda).unwrap()), (0.3, false));
}

#[test]
fn importing_a_collection_also_installs_the_bios_files_inside_it() {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.folder_games = vec![(
            PathBuf::from("/dl/Neo-Geo/mslug.zip"),
            Ok(ImportedRom {
                system: "neogeo",
                dest: "/data/roms/neogeo/mslug.zip".into(),
                already_there: false,
            }),
        )];
        w.folder_bios = vec![PathBuf::from("/dl/Neo-Geo/neogeo.zip")];
    }
    let out = app(&f).import_roms(vec!["/dl/Neo-Geo".into()], None);
    assert_eq!(out.len(), 2);
    assert!(out[0].ok && out[0].message.starts_with("added"));
    assert!(out[1].ok, "{out:?}");
    assert_eq!(out[1].message, "BIOS installed: neogeo.zip");

    // a folder that holds nothing but a BIOS is not an error
    f.0.lock().unwrap().folder_games.clear();
    let out = app(&f).import_roms(vec!["/dl/Neo-Geo".into()], None);
    assert_eq!(out.len(), 1);
    assert!(out[0].ok);

    // a folder with neither still says so
    f.0.lock().unwrap().folder_bios.clear();
    let out = app(&f).import_roms(vec!["/dl/Empty".into()], None);
    assert!(!out[0].ok && out[0].message.contains("no games"));
}

#[test]
fn a_bios_file_chosen_as_a_game_is_installed_as_a_bios_instead_of_refused() {
    let f = ready_world();
    let out = app(&f).import_roms(vec!["/dl/Neo-Geo/neogeo.zip".into()], None);
    assert!(out[0].ok, "{out:?}");
    assert_eq!(out[0].message, "BIOS installed: neogeo.zip");
}

struct FakeArchive(Fake);

impl Archive for FakeArchive {
    fn create_backup(
        &self,
        dest: &Path,
        includes: &[&str],
        cards: bool,
        _v: &str,
        _t: u64,
    ) -> Result<vuretro_core::backup::BackupSummary, String> {
        self.0 .0.lock().unwrap().archive_calls.push(format!(
            "create {} [{}]",
            // Windows joins paths with a backslash; compare with forward slashes everywhere
            dest.display().to_string().replace('\\', "/"),
            includes.join(",")
        ));
        self.0 .0.lock().unwrap().cards_asked.push(cards);
        run_hook(&self.0, |w| w.while_archive_works.clone());
        if let Some(e) = self.0 .0.lock().unwrap().backup_fails.clone() {
            return Err(e);
        }
        let w = self.0 .0.lock().unwrap();
        let asked = dest.to_string_lossy().into();
        Ok(vuretro_core::backup::BackupSummary {
            path: w.backup_name.clone().unwrap_or(asked),
            files: 3,
            bytes: 30,
            ..Default::default()
        })
    }
    fn inspect_backup(&self, _src: &Path) -> Result<vuretro_core::backup::BackupContents, String> {
        let format = self.0 .0.lock().unwrap().backup_format;
        Ok(vuretro_core::backup::BackupContents {
            manifest: vuretro_core::backup::BackupManifest {
                format,
                app_version: "1".into(),
                created: 5,
                includes: self.0 .0.lock().unwrap().backup_includes.clone(),
            },
            cards: vec![],
            missing: vec![],
            missing_more: 0,
        })
    }
    fn restore_backup(
        &self,
        src: &Path,
        safety: &Path,
    ) -> Result<vuretro_core::backup::BackupSummary, vuretro_core::backup::RestoreFailed> {
        run_hook(&self.0, |w| w.while_archive_works.clone());
        let mut w = self.0 .0.lock().unwrap();
        if let Some(e) = w.restore_fails.clone() {
            return Err(e);
        }
        w.safety_used = Some(safety.to_string_lossy().into());
        w.archive_calls.push(format!("restore {}", src.display()));
        w.meta.clear(); // the restored library file has no favorites
        Ok(vuretro_core::backup::BackupSummary {
            path: src.to_string_lossy().into(),
            files: 2,
            bytes: 20,
            ..Default::default()
        })
    }
    fn write_text(&self, dest: &Path, text: &str) -> Result<(), String> {
        self.0 .0.lock().unwrap().archive_calls.push(format!(
            "write {} {}",
            dest.display(),
            text.lines().count()
        ));
        Ok(())
    }
}

fn backup_app(f: &Fake) -> App {
    f.0.lock().unwrap().backup_format = vuretro_core::backup::FORMAT;
    app(f).with_archive(Box::new(FakeArchive(f.clone())))
}

#[test]
fn a_backup_includes_what_was_chosen() {
    let f = ready_world();
    let a = backup_app(&f);
    a.create_backup(
        "/out/b.zip",
        BackupOptions {
            saves: false,
            covers: true,
        },
    )
    .unwrap();
    assert_eq!(
        f.0.lock().unwrap().archive_calls,
        ["create /out/b.zip [settings.json,library.json,config,dats,covers]"]
    );
    // a build without an archive says so
    assert!(app(&ready_world())
        .create_backup("/x", BackupOptions::default())
        .unwrap_err()
        .text
        .contains("cannot write backups"));
}

#[test]
fn restoring_makes_a_safety_copy_first_and_reloads_what_the_app_holds() {
    let f = ready_world();
    let a = backup_app(&f);
    assert!(a.toggle_favorite("/x".into()), "a favorite in memory");
    let s = a.restore_backup("/in/b.zip").unwrap();
    assert_eq!(s.files, 2);
    let calls = f.0.lock().unwrap().archive_calls.clone();
    assert!(
        calls[0].starts_with("create /data/backups/before-restore-"),
        "{calls:?}"
    );
    assert!(calls[0].contains("saves"), "the safety copy includes saves");
    assert_eq!(calls[1], "restore /in/b.zip");
    // memory was reloaded from the restored files: the favorite is gone
    assert!(
        a.toggle_favorite("/x".into()),
        "toggling again starts from the restored state"
    );
}

// REQ-BACKUP-02a, 02c, 04c: the tick decides; the copy before a restore always has the cards
#[test]
fn memory_cards_go_with_the_tick_and_into_every_safety_copy() {
    let f = ready_world();
    let a = backup_app(&f);
    for saves in [true, false] {
        let options = BackupOptions {
            saves,
            covers: false,
        };
        a.create_backup("/out/b.zip", options).unwrap();
    }
    a.restore_backup("/in/b.zip").unwrap();
    assert_eq!(f.0.lock().unwrap().cards_asked, [true, false, true]);
}

// REQ-BACKUP-09e, 09f; screen spec, 3b
#[test]
fn a_restore_without_a_safety_copy_says_that_nothing_was_restored_and_why() {
    let cases = [
        (
            "Not enough room for the backup\nThe new backup needs room beside the older one. Free some space, or save it in another place.\nYour older backup is unchanged.",
            "Not enough room for a copy of what you have now\nNothing was restored. Free some space, then restore again.",
        ),
        (
            "cannot read a file: Permission denied\nYour older backup is unchanged.",
            "Vuretro could not make a copy of what you have now\nNothing was restored. Check that your account can change the “backups” folder, then restore again.",
        ),
        (
            "No backup was made: nothing could be read\nCheck that the Vuretro data folder can be opened, then back up again.",
            "Nothing was restored, and nothing was changed\nVuretro could not read what you have now, so it could not copy it first.\nCheck that the Vuretro data folder can be opened, then restore again.",
        ),
    ];
    for (cause, told) in cases {
        let f = ready_world();
        let a = backup_app(&f);
        f.0.lock().unwrap().backup_fails = Some(cause.into());
        assert_eq!(a.restore_backup("/in/b.zip").unwrap_err().text, told);
        let calls = f.0.lock().unwrap().archive_calls.clone();
        assert!(
            calls.len() == 1 && calls[0].starts_with("create "),
            "{calls:?}"
        );
        // a backup that the person asked for is told as the archive says it
        let e = a.create_backup("/out/b.zip", BackupOptions::default());
        assert_eq!(e.unwrap_err().text, cause);
    }
}

/// S13 of BACKUP-SYSTEM-1
#[test]
fn a_restore_uses_the_safety_copy_under_the_name_it_got() {
    let f = ready_world();
    let a = backup_app(&f);
    a.restore_backup("/in/b.zip").unwrap();
    let asked = f.0.lock().unwrap().safety_used.clone().unwrap();
    assert!(asked.contains("before-restore-"), "{asked}");
    f.0.lock().unwrap().backup_name = Some("/data/backups/another.zip".into());
    a.restore_backup("/in/b.zip").unwrap();
    let used = f.0.lock().unwrap().safety_used.clone();
    assert_eq!(used.as_deref(), Some("/data/backups/another.zip"));
}

/// S11: 10e
#[test]
fn the_safety_copy_has_the_covers_when_the_backup_has_them() {
    for covers in [false, true] {
        let f = ready_world();
        let a = backup_app(&f);
        if covers {
            f.0.lock().unwrap().backup_includes = vec!["settings.json".into(), "covers".into()];
        }
        a.restore_backup("/in/b.zip").unwrap();
        let calls = f.0.lock().unwrap().archive_calls.clone();
        assert_eq!(calls[0].contains("covers"), covers, "{calls:?}");
        assert!(calls[0].contains("saves"), "{calls:?}");
    }
}

#[test]
fn a_backup_from_a_newer_app_is_refused_before_anything_is_touched() {
    let f = ready_world();
    let a = backup_app(&f);
    f.0.lock().unwrap().backup_format = vuretro_core::backup::FORMAT + 1;
    let err = a.restore_backup("/in/b.zip").unwrap_err().text;
    assert!(err.contains("newer Vuretro"), "{err}");
    assert!(
        f.0.lock().unwrap().archive_calls.is_empty(),
        "no safety copy, no restore"
    );
    assert!(a.inspect_backup("/in/b.zip").is_err());
}

#[test]
fn the_library_can_be_exported_as_csv() {
    let f = ready_world();
    f.0.lock().unwrap().scans.insert(
        "/data/roms".into(),
        vec![
            entry("snes", "/data/roms/snes/a.sfc"),
            entry("snes", "/data/roms/snes/b.sfc"),
        ],
    );
    let a = backup_app(&f);
    assert_eq!(a.export_library("/out/games.csv").unwrap(), 2);
    assert_eq!(
        f.0.lock().unwrap().archive_calls,
        ["write /out/games.csv 3"],
        "header plus two games"
    );
}

#[test]
fn previews_can_be_made_again_and_failed_ones_are_retried() {
    let f = ready_world();
    f.0.lock()
        .unwrap()
        .covers
        .insert("/data/covers/a.png".into());
    f.0.lock()
        .unwrap()
        .covers
        .insert("/data/covers/b.png".into());
    let a = app(&f);
    assert_eq!(a.regenerate_previews(), 2);
    assert!(f.0.lock().unwrap().covers.is_empty());
    assert_eq!(a.regenerate_previews(), 0);
}

#[test]
fn applying_a_patch_reports_the_new_file_or_why_not() {
    let f = ready_world();
    let a = app(&f);
    let ok = a.apply_patch("/data/roms/gba/game.gba".into(), "/p/fix.ips".into());
    assert!(ok.ok);
    assert_eq!(ok.message, "added to gba as game [fix].gba");
    assert_eq!(ok.source, "/data/roms/gba/game.gba");

    let again = a.apply_patch("/elsewhere/game.gba".into(), "/p/fix.ips".into());
    assert!(again.ok && again.message == "already in the library");

    let bad = a.apply_patch("/data/roms/gba/game.gba".into(), "/p/notes.txt".into());
    assert!(!bad.ok);
    assert!(bad.message.contains("not a patch"));
}

#[test]
fn core_options_use_a_sample_game_and_show_the_runners_own_defaults() {
    let f = ready_world();
    f.0.lock().unwrap().scans.insert(
        "/data/roms".into(),
        vec![
            entry("gba", "/data/roms/gba/m.gba"),
            entry("neogeo", "/data/roms/neogeo/mslug.zip"),
        ],
    );
    let mut mode = offered("neogeo-mode", &["DIPSWITCH", "MVS", "AES"]);
    mode.frontend_default = Some("AES".into());
    let mut bad = offered("other", &["a", "b"]);
    bad.frontend_default = Some("not-a-value".into());
    f.0.lock().unwrap().offered = vec![mode, bad];
    let a = app(&f);

    let opts = a.core_options("fbneo_libretro").unwrap();
    // the sample is a game of the system that uses this core, not just any game
    assert_eq!(
        f.0.lock().unwrap().options_rom,
        Some(Some(PathBuf::from("/data/roms/neogeo/mslug.zip")))
    );
    // the runner's default is what is shown and what counts as "not changed"
    assert_eq!(
        (opts[0].default.as_str(), opts[0].value.as_str()),
        ("AES", "AES")
    );
    // a default the core does not list is ignored
    assert_eq!(opts[1].default, "a");

    // choosing the core's own first value is a real change: it is saved, so the runner
    // does not put its own default back
    a.set_core_options(
        "fbneo_libretro",
        [("neogeo-mode".to_string(), "DIPSWITCH".to_string())].into(),
    )
    .unwrap();
    let opts = a.core_options("fbneo_libretro").unwrap();
    assert_eq!(
        (opts[0].value.as_str(), opts[0].default.as_str()),
        ("DIPSWITCH", "AES")
    );

    // a core no game uses gets no sample
    f.0.lock().unwrap().scans.clear();
    a.core_options("snes9x_libretro").unwrap();
    assert_eq!(f.0.lock().unwrap().options_rom, Some(None));
}

#[test]
fn a_system_offers_its_recommended_look_and_applying_it_is_just_an_override() {
    let f = ready_world();
    let a = app(&f);
    assert!(
        a.scoped_settings(None).unwrap().recommended.is_none(),
        "not for all games"
    );
    assert!(
        a.game_override("/data/roms/gba/m.gba")
            .recommended
            .is_none(),
        "nor for a game"
    );
    assert!(
        a.scoped_settings(Some("n64"))
            .unwrap()
            .recommended
            .is_none(),
        "nor for 3D systems"
    );

    let s = a.scoped_settings(Some("gba")).unwrap();
    let rec = s.recommended.clone().expect("a handheld has one");
    assert_eq!(
        (rec.integer_scale, rec.lcd, rec.crt),
        (Some(true), Some(true), Some(false))
    );
    assert!(
        s.overridden.is_empty(),
        "nothing is changed until the player applies it"
    );

    // applying it is the ordinary override call, merged over what the system already had
    let mut mine = s.overridden.clone();
    mine.window_scale = Some(5);
    mine.integer_scale = rec.integer_scale;
    mine.lcd = rec.lcd;
    mine.crt = rec.crt;
    let after = a.set_system_override("gba", mine).unwrap();
    assert!(after.effective.integer_scale && after.effective.lcd && !after.effective.crt);
    assert_eq!(
        after.effective.window_scale, 5,
        "an unrelated choice is kept"
    );
    // and it can be undone
    let reset = a.set_system_override("gba", Override::default()).unwrap();
    assert!(reset.overridden.is_empty());
}

#[test]
fn a_move_is_compiled_for_the_card_and_a_bad_one_says_why() {
    let f = ready_world();
    let a = app(&f);
    let ok = a.compile_move("236P", false).unwrap();
    assert_eq!(ok.steps.len(), 3);
    assert_eq!(ok.total_ms, 150);
    assert_eq!(
        a.compile_move("236P", true).unwrap().steps[1].actions,
        ["down", "left"]
    );
    assert!(a
        .compile_move("cl.C > DM", false)
        .unwrap_err()
        .contains("\"M\""));
}

#[test]
fn choosing_the_macro_profile_of_a_game_is_saved_and_only_real_profiles_can_be_chosen() {
    use vuretro_controls::macros::Profile;
    let f = ready_world();
    let mut cfg = MacroConfig::default();
    cfg.profiles.insert(
        "fswords".into(),
        vec![
            Profile {
                id: "h".into(),
                name: "Haohmaru".into(),
                macros: vec![],
            },
            Profile {
                id: "n".into(),
                name: "Nakoruru".into(),
                macros: vec![],
            },
        ],
    );
    f.0.lock().unwrap().macros = cfg;
    let a = app(&f);

    let c = a
        .set_active_macro_profile("/roms/neogeo/FSwords.zip", Some("n".into()))
        .unwrap();
    assert_eq!(
        c.active["fswords"], "n",
        "the game is found by its file name"
    );
    assert_eq!(
        f.0.lock().unwrap().macros.active["fswords"],
        "n",
        "and it is saved"
    );

    assert!(a
        .set_active_macro_profile("fswords", Some("nobody".into()))
        .unwrap_err()
        .contains("does not exist"));
    assert_eq!(
        a.macros().active["fswords"],
        "n",
        "the refusal changed nothing"
    );

    let c = a.set_active_macro_profile("fswords", None).unwrap();
    assert!(
        c.active.is_empty(),
        "no profile: only the shared macros play"
    );
}

fn ready() -> Event {
    Event::Ready {
        core: "snes9x".into(),
        core_version: "1".into(),
        width: 256,
        height: 224,
        fps: 60.0,
        window: "opengl".into(),
        hardware_render: false,
    }
}

#[test]
fn a_game_that_says_it_is_ready_does_not_wait_out_the_grace_period() {
    let f = ready_world();
    f.0.lock().unwrap().runner_events = vec![ready()];
    // a grace period so long that waiting it out would be noticed
    let a = app(&f).with_launch_grace(Duration::from_secs(30));
    let began = std::time::Instant::now();
    let running = a.launch_game("/data/roms/snes/a.sfc".into(), None).unwrap();
    assert!(running.is_some());
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "took {:?}",
        began.elapsed()
    );
}

#[test]
fn play_time_is_what_the_runner_counted_not_how_long_the_process_lived() {
    let f = ready_world();
    f.0.lock().unwrap().runner_events = vec![
        ready(),
        Event::Progress { played_secs: 30 },
        Event::Exit { played_secs: 1832 },
    ];
    let a = app(&f);
    let running = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .unwrap();
    a.wait_for_exit(running);
    assert_eq!(
        f.0.lock().unwrap().meta["/data/roms/snes/a.sfc"].play_secs,
        1832
    );
}

#[test]
fn a_runner_that_reports_nothing_is_timed_by_the_app_as_before() {
    let f = ready_world();
    let a = app(&f);
    let running = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .unwrap();
    a.wait_for_exit(running);
    // it ended at once, so a second or two at most, and the game is still recorded
    assert!(f.0.lock().unwrap().meta["/data/roms/snes/a.sfc"].play_secs < 5);
}

#[test]
fn watching_hands_over_what_the_game_reports_while_it_plays_and_counts_the_play_time() {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.runner_ends_after_polls = Some(6); // well after the start-up check
        w.runner_events = vec![
            ready(),
            Event::State {
                action: vuretro_core::protocol::StateAction::Saved,
                slot: 2,
            },
            Event::Screenshot {
                path: "/shots/a.png".into(),
            },
            Event::Exit { played_secs: 77 },
        ];
    }
    let a = app(&f);
    let running = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .unwrap();
    let mut seen = Vec::new();
    a.watch(running, |e| seen.push(e.clone()));
    // the ready report was taken by the start-up check; the rest comes through here
    assert_eq!(seen.len(), 3, "{seen:?}");
    assert!(matches!(seen[0], Event::State { slot: 2, .. }));
    assert!(matches!(&seen[1], Event::Screenshot { path } if path == "/shots/a.png"));
    assert!(matches!(seen[2], Event::Exit { played_secs: 77 }));
    assert_eq!(
        f.0.lock().unwrap().meta["/data/roms/snes/a.sfc"].play_secs,
        77
    );
    // the place is free again
    assert!(a.launch_game("/data/roms/snes/a.sfc".into(), None).is_ok());
}

// DATA-SAFE-SAVES-1, A10 (10k) and the counting part of A11 (10b)
#[test]
fn a_game_that_takes_a_while_to_close_stays_open_until_it_is_gone_and_its_play_time_counts() {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.runner_closes_after_polls = Some(8);
        w.runner_events = vec![ready(), Event::Progress { played_secs: 30 }];
    }
    let a = Arc::new(app(&f));
    let rom = "/data/roms/snes/a.sfc";
    let running = a.launch_game(rom.into(), None).unwrap().unwrap();
    let (done, ended) = std::sync::mpsc::channel();
    let (told, heard) = std::sync::mpsc::channel();
    let watcher = a.clone();
    std::thread::spawn(move || {
        watcher.watch(running, |e| told.send(e.clone()).unwrap());
        done.send(()).unwrap();
    });
    assert!(a.stop_game());
    // it has heard the request (it tells its play time), but it is not gone yet
    while !matches!(
        heard.recv_timeout(Duration::from_secs(5)).unwrap(),
        Event::Exit { .. }
    ) {}
    let err = a
        .launch_game("/data/roms/snes/b.sfc".into(), None)
        .err()
        .expect("refused while the first one closes");
    assert!(err.starts_with("a is already open"), "{err}");
    assert!(ended.try_recv().is_err(), "it still counts as open");
    ended.recv_timeout(Duration::from_secs(10)).unwrap();
    assert_eq!(f.0.lock().unwrap().meta[rom].play_secs, 47);
    assert!(a
        .launch_game("/data/roms/snes/b.sfc".into(), None)
        .unwrap()
        .is_some());
}

#[test]
fn a_failed_start_shows_what_the_runner_said_not_a_log() {
    // (the adapter turns the runner's `error` event into the failure text; the app shows it
    // as it is)
    let f = ready_world();
    f.0.lock().unwrap().runner_exit = Some(Exit {
        success: false,
        code: Some(1),
        detail: "neogeo.zip is missing".into(),
    });
    let err = app(&f)
        .launch_game("/data/roms/neogeo/a.zip".into(), None)
        .err()
        .unwrap();
    assert_eq!(err, "neogeo.zip is missing");
}

// ---------- renaming a game, and emptying the Recent list ----------

fn world_with_games() -> Fake {
    let f = ready_world();
    f.0.lock().unwrap().scans.insert(
        "/data/roms".into(),
        vec![
            entry("snes", "/data/roms/snes/zelda_v2.sfc"),
            entry("snes", "/data/roms/snes/mario.sfc"),
        ],
    );
    f
}

fn title_of(a: &App, path: &str) -> (String, bool, String) {
    let o = a.overview();
    let g = o.games.iter().find(|g| g.path == path).expect("the game");
    (g.title.clone(), g.renamed, g.original_title.clone())
}

#[test]
fn a_game_can_be_given_a_name_of_its_own_and_get_its_old_one_back() {
    let f = world_with_games();
    let a = app(&f);
    let path = "/data/roms/snes/zelda_v2.sfc";
    assert_eq!(title_of(&a, path), ("g".into(), false, "g".into()));

    assert_eq!(
        a.rename_game(path.into(), Some("  The Legend of\tZelda\n ".into())),
        Ok(Some("The Legend of Zelda".into())),
        "trimmed, and white space made into single spaces"
    );
    assert_eq!(
        title_of(&a, path),
        ("The Legend of Zelda".into(), true, "g".into())
    );
    // kept with the library, and the file is not touched
    assert_eq!(
        f.0.lock().unwrap().meta[path].custom_name.as_deref(),
        Some("The Legend of Zelda")
    );

    // an empty name, or none, gives the old name back
    assert_eq!(a.rename_game(path.into(), Some("   ".into())), Ok(None));
    assert_eq!(title_of(&a, path), ("g".into(), false, "g".into()));
    a.rename_game(path.into(), Some("Zelda".into())).unwrap();
    assert_eq!(a.rename_game(path.into(), None), Ok(None));
    assert!(!title_of(&a, path).1);
}

#[test]
fn a_name_that_is_the_original_one_is_not_a_rename() {
    let f = world_with_games();
    let a = app(&f);
    let path = "/data/roms/snes/mario.sfc";
    a.rename_game(path.into(), Some("g".into())).unwrap();
    assert_eq!(title_of(&a, path), ("g".into(), false, "g".into()));
}

#[test]
fn a_name_that_is_too_long_is_refused_and_nothing_changes() {
    let f = world_with_games();
    let a = app(&f);
    let path = "/data/roms/snes/mario.sfc";
    a.rename_game(path.into(), Some("Mario".into())).unwrap();
    let too_long = "x".repeat(vuretro_core::service::MAX_GAME_NAME + 1);
    let err = a.rename_game(path.into(), Some(too_long)).unwrap_err();
    assert!(err.contains("at most"), "{err}");
    assert_eq!(title_of(&a, path).0, "Mario");
    // the longest allowed is fine
    let longest = "x".repeat(vuretro_core::service::MAX_GAME_NAME);
    assert!(a.rename_game(path.into(), Some(longest)).is_ok());
}

#[test]
fn renaming_a_game_does_not_hide_that_it_is_a_duplicate() {
    // two files with the same official title stay flagged, whatever the user calls them
    let f = world_with_games();
    {
        let mut w = f.0.lock().unwrap();
        for p in ["/data/roms/snes/zelda_v2.sfc", "/data/roms/snes/mario.sfc"] {
            w.meta.entry(p.into()).or_default().name = Some("Same Dump".into());
        }
    }
    let a = app(&f);
    a.rename_game("/data/roms/snes/mario.sfc".into(), Some("Mine".into()))
        .unwrap();
    let o = a.overview();
    assert!(o.games.iter().all(|g| g.duplicate), "both still flagged");
    let mine = o.games.iter().find(|g| g.title == "Mine").unwrap();
    assert_eq!(mine.original_title, "Same Dump");
}

#[test]
fn a_game_renamed_over_its_official_name_shows_the_users_and_keeps_the_official() {
    let f = world_with_games();
    let path = "/data/roms/snes/zelda_v2.sfc";
    f.0.lock()
        .unwrap()
        .meta
        .entry(path.into())
        .or_default()
        .name = Some("Official Name".into());
    let a = app(&f);
    assert_eq!(
        title_of(&a, path),
        ("Official Name".into(), false, "Official Name".into())
    );
    a.rename_game(path.into(), Some("My Name".into())).unwrap();
    assert_eq!(
        title_of(&a, path),
        ("My Name".into(), true, "Official Name".into())
    );
    a.rename_game(path.into(), None).unwrap();
    assert_eq!(title_of(&a, path).0, "Official Name");
}

#[test]
fn clearing_recent_forgets_when_games_were_played_and_keeps_everything_else() {
    let f = world_with_games();
    {
        let mut w = f.0.lock().unwrap();
        let m = w
            .meta
            .entry("/data/roms/snes/zelda_v2.sfc".into())
            .or_default();
        (m.last_played, m.play_secs, m.favorite) = (500, 3600, true);
        w.meta
            .entry("/data/roms/snes/mario.sfc".into())
            .or_default()
            .last_played = 700;
        w.meta
            .entry("/data/roms/snes/never.sfc".into())
            .or_default(); // never played
    }
    let a = app(&f);
    assert_eq!(a.clear_recent(), 2, "two games were on the list");
    let w = f.0.lock().unwrap();
    assert_eq!(w.meta["/data/roms/snes/zelda_v2.sfc"].last_played, 0);
    assert_eq!(w.meta["/data/roms/snes/mario.sfc"].last_played, 0);
    // what the games were is not touched
    let z = &w.meta["/data/roms/snes/zelda_v2.sfc"];
    assert_eq!((z.play_secs, z.favorite), (3600, true));
    drop(w);
    assert_eq!(
        a.overview()
            .games
            .iter()
            .filter(|g| g.last_played != 0)
            .count(),
        0
    );
    assert_eq!(a.clear_recent(), 0, "nothing left to clear");
}

/// A program that exists on every machine the tests run on, standing in for a game's program.
fn some_program() -> String {
    #[cfg(unix)]
    return "/bin/sh".into();
    #[cfg(not(unix))]
    return concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml").into();
}

#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_run_is_not_taken_as_a_native_game() {
    let f = Fake::default();
    let err = app(&f)
        .add_native_game(
            "Disc",
            concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
            vec![],
        )
        .unwrap_err();
    assert!(err.contains("not a program"), "{err}");
}

#[test]
fn a_native_game_is_added_once_and_started_without_a_runner_or_a_core() {
    let f = Fake::default(); // no runner, no core: a native game needs neither
    let a = app(&f);
    let game = a
        .add_native_game(
            "Road Rash (PC)",
            &some_program(),
            vec!["--assets".into(), "/roadrash".into()],
        )
        .unwrap();
    assert_eq!(game.id, "road-rash--pc");
    // adding it again by the same name changes it instead of listing it twice
    a.add_native_game("Road Rash (PC)", &some_program(), vec![])
        .unwrap();
    assert_eq!(a.native_games().len(), 1);
    a.add_native_game("Road Rash (PC)", &some_program(), vec!["--x".into()])
        .unwrap();
    let running = a.launch_native("road-rash--pc").unwrap();
    assert!(running.is_some(), "it keeps running");
    let w = f.0.lock().unwrap();
    assert!(w.spawned.is_empty(), "the libretro runner is not involved");
    assert_eq!(w.native_spawned.len(), 1);
    assert_eq!(w.native_spawned[0].args, vec!["--x".to_string()]);
}

#[test]
fn a_native_game_that_is_missing_or_unnamed_is_refused() {
    let f = Fake::default();
    let a = app(&f);
    assert!(a.add_native_game("  ", &some_program(), vec![]).is_err());
    assert!(a.add_native_game("X", "/nowhere/game", vec![]).is_err());
    assert!(a.launch_native("x").is_err(), "not in the library");
    assert!(f.0.lock().unwrap().native_spawned.is_empty());
}

#[test]
fn a_native_game_counts_as_the_one_open_game_and_can_be_removed() {
    let f = Fake::default();
    let a = app(&f);
    a.add_native_game("One", &some_program(), vec![]).unwrap();
    a.add_native_game("Two", &some_program(), vec![]).unwrap();
    let _open = a.launch_native("one").unwrap();
    let err = a.launch_native("two").err().unwrap();
    assert!(err.starts_with("One is already open"), "{err}");
    a.remove_native_game("two");
    assert_eq!(a.native_games().len(), 1);
}

#[cfg(unix)]
#[test]
fn installed_native_games_are_offered_from_their_manifest_until_added() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("vuretro-native-{}", std::process::id()));
    let make = |folder: &str, manifest: &str, runnable: bool| {
        let dir = root.join("native").join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("game.json"), manifest).unwrap();
        let exe = dir.join("play");
        std::fs::write(&exe, "#!/bin/sh\n").unwrap();
        let mode = if runnable { 0o755 } else { 0o644 };
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    make(
        "alpha",
        r#"{"name":"Alpha","exe":"play","args":["--data","{dir}/data"]}"#,
        true,
    );
    make("beta", r#"{"name":"Beta","exe":"play"}"#, true);
    make("broken", "not json", true);
    make("stuck", r#"{"name":"Stuck","exe":"play"}"#, false);

    let f = Fake::default();
    let a = App::new(
        Paths::new(root.to_str().unwrap()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
    );
    let found = a.found_native_games();
    let names: Vec<_> = found.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(
        names,
        ["Alpha", "Beta"],
        "broken and unrunnable ones are left out"
    );
    assert!(
        found[0].args[1].ends_with("native/alpha/data"),
        "{:?}",
        found[0].args
    );
    a.add_native_game(&found[0].name, &found[0].exe, found[0].args.clone())
        .unwrap();
    assert_eq!(
        a.found_native_games().len(),
        1,
        "Alpha is in the library now"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_game_folder_is_searched_for_its_program() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("vuretro-folder-{}", std::process::id()));
    let put = |path: &str, runnable: bool| {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "x").unwrap();
        let mode = if runnable { 0o755 } else { 0o644 };
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    put("mygame/build/mygame", true); // one level down, named like the folder
    put("mygame/build/helper", true);
    put("mygame/build/libx.dylib", true); // a library is not the game
    put("mygame/readme.txt", false);
    put("empty/data.bin", false);
    let f = Fake::default();
    let a = app(&f);
    let found = a
        .programs_in_folder(root.join("mygame").to_str().unwrap())
        .unwrap();
    assert_eq!(found.len(), 2);
    assert!(
        found[0].exe.ends_with("build/mygame"),
        "the one named like the folder is first"
    );
    assert_eq!(found[0].name, "mygame");
    assert!(a
        .programs_in_folder(root.join("empty").to_str().unwrap())
        .is_err());
    assert!(a.programs_in_folder("/nowhere").is_err());
    put("disc/GAME.iso", false);
    let err = a
        .programs_in_folder(root.join("disc").to_str().unwrap())
        .unwrap_err();
    assert!(err.contains("disc image"), "{err}");
    std::fs::remove_dir_all(&root).unwrap();
}

/// A native installer that does what the real one ends with: it puts a game in the folder of
/// native games.
struct FakeNative {
    root: PathBuf,
    missing: Vec<String>,
    fail: bool,
    runs: Arc<Mutex<Vec<String>>>,
}

/// How the fake installer writes down the library it was given.
fn library_text(library_pc: Option<&[PathBuf]>) -> String {
    match library_pc {
        None => "unknown".into(),
        Some(l) => l
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("|"),
    }
}

impl NativeInstaller for FakeNative {
    fn missing_tools(&self) -> Vec<String> {
        self.missing.clone()
    }
    fn install_tools(&self, log: &dyn Fn(&str)) -> Result<(), String> {
        log("installing the tools");
        self.runs.lock().unwrap().push("tools".into());
        Ok(())
    }
    fn pc_ready(&self) -> bool {
        self.runs.lock().unwrap().iter().any(|r| r == "runtime")
    }
    fn install_pc_runtime(&self, log: &dyn Fn(&str)) -> Result<(), String> {
        log("  50%");
        log("  100%");
        if self.fail {
            return Err("no wine".into());
        }
        self.runs.lock().unwrap().push("runtime".into());
        Ok(())
    }
    fn retry_pc_base(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<bool, String> {
        log("Trying the Windows components again");
        self.runs
            .lock()
            .unwrap()
            .push(format!("retry {}", disc.display()));
        Ok(true)
    }
    fn storage_report(&self, library_pc: Option<&[PathBuf]>) -> StorageReport {
        self.runs
            .lock()
            .unwrap()
            .push(format!("report {}", library_text(library_pc)));
        StorageReport::default()
    }
    fn clean_storage(&self, name: &str, library_pc: Option<&[PathBuf]>) -> Result<u64, String> {
        self.runs
            .lock()
            .unwrap()
            .push(format!("clean {name} {}", library_text(library_pc)));
        Ok(7)
    }
    fn remove_pc_game(&self, entry: &Path) -> Result<(), String> {
        self.runs
            .lock()
            .unwrap()
            .push(format!("remove {}", entry.display()));
        if entry.to_string_lossy().contains("locked") {
            return Err("cannot delete the game's folder".into());
        }
        Ok(())
    }
    fn run_pc_installer(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<String, String> {
        log("running the installer");
        if self.fail {
            return Err("no installer".into());
        }
        self.runs
            .lock()
            .unwrap()
            .push(format!("installer {}", disc.display()));
        Ok("GAME.EXE".into())
    }
    fn prepare_pc_game(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<NativeSpec, String> {
        if disc.to_string_lossy().contains("hold") {
            // a set-up that stays in progress until the test says "release"
            self.runs.lock().unwrap().push("holding".into());
            for _ in 0..500 {
                if self.runs.lock().unwrap().iter().any(|r| r == "release") {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        log("copying the game");
        let centre = disc.to_string_lossy().contains("centred");
        if disc.to_string_lossy().contains("counted") {
            // which preparation of this game it is
            let name = format!("prepare {}", disc.display());
            let before = self.runs.lock().unwrap();
            let n = before.iter().filter(|r| **r == name).count() + 1;
            log(&format!("preparation {n}"));
        }
        self.runs
            .lock()
            .unwrap()
            .push(format!("prepare {}", disc.display()));
        Ok(NativeSpec {
            exe: "/wine".into(),
            args: vec!["game.exe".into()],
            cwd: Some(self.root.join("pc/g/game")),
            env: vec![("WINEPREFIX".into(), "/p".into())],
            stop: None,
            zoom: centre,
            centre,
        })
    }

    fn install_pc_game(
        &self,
        file: &Path,
        profile: &PcProfile,
        entry_dir: &Path,
        _log: &dyn Fn(&str),
    ) -> Result<PcInstalled, String> {
        self.runs
            .lock()
            .unwrap()
            .push(format!("install {}", file.display()));
        Ok(PcInstalled {
            entry: entry_dir.join("g.pcgame").to_string_lossy().into_owned(),
            program: "C:\\GAME.EXE".into(),
            programs: vec![],
            profile: profile.clone(),
            protection: vec![],
            notes: vec![],
            runtimes_failed: false,
        })
    }

    fn unpack_pc_archive(
        &self,
        file: &Path,
        _name: &str,
        cancel: &std::sync::atomic::AtomicBool,
        progress: &(dyn Fn(&ArchiveProgress) + Sync),
    ) -> Result<ArchiveOutcome, ArchiveIssue> {
        self.runs
            .lock()
            .unwrap()
            .push(format!("unpack {}", file.display()));
        // a file named `panic` makes the unpack panic (its cancel flag must not outlive it)
        if file.to_string_lossy().contains("panic") {
            panic!("the unpack panicked");
        }
        // a file named `wait` runs until it is cancelled
        if file.to_string_lossy().contains("wait") {
            for _ in 0..500 {
                if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    return Err(ArchiveIssue::Cancelled);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            return Err(ArchiveIssue::Io {
                detail: "never cancelled".into(),
            });
        }
        progress(&ArchiveProgress {
            job: None,
            phase: "unpacking".into(),
            files_done: 1,
            files_total: 1,
            bytes_done: 5,
            bytes_total: Some(5),
        });
        Ok(ArchiveOutcome::Game {
            job: "j1".into(),
            root_rel: "G".into(),
            program_rel: "G/g.exe".into(),
            name: "G".into(),
        })
    }
    fn resolve_pc_archive(&self, job: &str, choice: &str) -> Result<ArchiveOutcome, ArchiveIssue> {
        self.runs
            .lock()
            .unwrap()
            .push(format!("resolve {job} {choice}"));
        // like the real one: the question is over, whatever the answer was
        if choice.contains("..") {
            return Err(ArchiveIssue::Io {
                detail: "not a row".into(),
            });
        }
        Ok(ArchiveOutcome::Game {
            job: job.into(),
            root_rel: "G".into(),
            program_rel: choice.into(),
            name: "G".into(),
        })
    }
    fn discard_pc_archive(&self, job: &str) {
        self.runs.lock().unwrap().push(format!("discard {job}"));
    }
    fn start_up(&self) {
        self.runs.lock().unwrap().push("start_up".into());
    }
    fn install_pc_archive(
        &self,
        job: &str,
        pick: &str,
        profile: &PcProfile,
        entry_dir: &Path,
        _log: &dyn Fn(&str),
    ) -> Result<PcInstalled, PcInstallError> {
        self.runs
            .lock()
            .unwrap()
            .push(format!("install-archive {job} {pick}"));
        Ok(PcInstalled {
            entry: entry_dir.join("g.pcgame").to_string_lossy().into_owned(),
            program: "C:\\GAME.EXE".into(),
            programs: vec![],
            profile: profile.clone(),
            protection: vec![],
            notes: vec![],
            runtimes_failed: false,
        })
    }
    fn pc_archive_formats(&self) -> Vec<String> {
        vec!["zip".into(), "7z".into()]
    }

    fn install_road_rash(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<(), String> {
        log("building");
        self.runs
            .lock()
            .unwrap()
            .push(format!("build {}", disc.display()));
        if self.fail {
            return Err("cmake failed".into());
        }
        let dir = self.root.join("native/road-rash");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("rr-game"), "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir.join("rr-game"), std::fs::Permissions::from_mode(0o755))
                .unwrap();
        }
        std::fs::write(dir.join("cover.png"), b"\x89PNG....").unwrap();
        std::fs::write(
            dir.join("game.json"),
            r#"{"name":"Road Rash","exe":"rr-game","args":["--assets","{dir}/ROADRASH"],"cover":"cover.png"}"#,
        )
        .unwrap();
        Ok(())
    }
}

#[cfg(unix)]
fn native_world(
    name: &str,
    missing: Vec<String>,
    fail: bool,
) -> (App, PathBuf, Arc<Mutex<Vec<String>>>) {
    let root = std::env::temp_dir().join(format!("vuretro-native-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let f = Fake::default();
    let runs = Arc::new(Mutex::new(Vec::new()));
    let app = App::new(
        Paths::new(root.to_str().unwrap()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
    )
    .with_native_installer(Box::new(FakeNative {
        root: root.clone(),
        missing,
        fail,
        runs: runs.clone(),
    }));
    (app, root, runs)
}

#[cfg(unix)]
#[test]
fn installing_road_rash_builds_it_and_adds_it_to_the_library_with_its_picture() {
    let (app, root, runs) = native_world("ok", vec![], false);
    let disc = root.join("disc.iso");
    std::fs::write(&disc, "x").unwrap();
    let logged = Mutex::new(Vec::new());
    let game = app
        .install_road_rash(disc.to_str().unwrap(), |l| {
            logged.lock().unwrap().push(l.to_string())
        })
        .unwrap();
    assert_eq!(game.id, "road-rash");
    assert!(
        game.args[1].ends_with("native/road-rash/ROADRASH"),
        "{:?}",
        game.args
    );
    assert_eq!(app.native_games().len(), 1);
    assert_eq!(logged.lock().unwrap().as_slice(), ["building"]);
    assert_eq!(runs.lock().unwrap().len(), 1);
    assert!(
        app.found_native_games().is_empty(),
        "it is in the library now"
    );
    assert_eq!(app.native_cover("road-rash").unwrap(), b"\x89PNG....");
    assert!(app.native_cover("nope").is_none());
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_failed_install_adds_nothing_and_a_missing_disc_is_refused() {
    let (app, root, _) = native_world("fail", vec![], true);
    let disc = root.join("d.iso");
    std::fs::write(&disc, "x").unwrap();
    assert_eq!(
        app.install_road_rash(disc.to_str().unwrap(), |_| {})
            .unwrap_err(),
        "cmake failed"
    );
    assert!(app.native_games().is_empty());
    assert!(app.install_road_rash("/nowhere.iso", |_| {}).is_err());
    // after a failure it can be tried again
    assert_eq!(
        app.install_road_rash(disc.to_str().unwrap(), |_| {})
            .unwrap_err(),
        "cmake failed"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn the_missing_tools_are_reported_and_a_cover_outside_the_native_folder_is_not_read() {
    let (ready, root, runs) = native_world("tools", vec!["cmake".into(), "SDL3".into()], false);
    assert_eq!(ready.native_tools_missing().unwrap(), ["cmake", "SDL3"]);
    ready.install_native_tools(|_| {}).unwrap();
    assert_eq!(runs.lock().unwrap().as_slice(), ["tools"]);
    // a game whose picture is some other file of the disk
    let secret = root.join("secret.txt");
    std::fs::write(&secret, "private").unwrap();
    std::fs::create_dir_all(root.join("native")).unwrap();
    let exe = std::env::temp_dir().join("sh-for-test");
    let _ = std::fs::remove_file(&exe);
    std::os::unix::fs::symlink("/bin/sh", &exe).unwrap();
    ready
        .add_native_game_with(
            "Spy",
            exe.to_str().unwrap(),
            vec![],
            Some(secret.to_string_lossy().into_owned()),
        )
        .unwrap();
    assert!(
        ready.native_cover("spy").is_none(),
        "only pictures in the native folder are read"
    );
    // a build that cannot set up native games says so
    let f = Fake::default();
    let plain = app(&f);
    assert!(plain.native_tools_missing().is_err());
    std::fs::remove_dir_all(root).unwrap();
}

/// A library whose ROM folder is `/roms`, with a Windows game on a disc image in it.
fn pc_world(fail: bool) -> (App, Fake, Arc<Mutex<Vec<String>>>) {
    let f = Fake::default();
    let runs = Arc::new(Mutex::new(Vec::new()));
    let app = App::new(
        Paths::new("/data"),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
    )
    .with_launch_grace(Duration::from_millis(1))
    .with_native_installer(Box::new(FakeNative {
        root: PathBuf::from("/data"),
        missing: vec![],
        fail,
        runs: runs.clone(),
    }));
    app.set_rom_dir(Some("/roms".into()));
    (app, f, runs)
}

#[test]
fn a_windows_disc_image_in_the_pc_folder_belongs_to_the_pc_system() {
    let sys = vuretro_core::detect::detect_system(
        Path::new("/roms"),
        Path::new("/roms/pc/Road Rash.iso"),
    )
    .unwrap();
    assert_eq!(sys.id, "windows");
    assert_eq!(sys.runtime, "wine");
    // so are the archives of games, in the folder of the system
    for name in ["Mega Man X8.zip", "game.7z"] {
        let path = format!("/roms/pc/{name}");
        let sys = vuretro_core::detect::detect_system(Path::new("/roms"), Path::new(&path));
        assert_eq!(sys.map(|s| s.id), Some("windows"), "{name}");
    }
    // an archive outside it needs a system folder to be told from the archives of other systems
    assert!(
        vuretro_core::detect::detect_system(Path::new("/roms"), Path::new("/roms/game.zip"))
            .is_none()
    );
    // an image elsewhere is never guessed to be a Windows game
    assert!(vuretro_core::detect::detect_system(
        Path::new("/roms"),
        Path::new("/roms/Road Rash.iso")
    )
    .is_none_or(|s| s.id != "windows"));
}

/// DEF-012: the Windows of a game that came as an archive or a disc image went on taking room
/// after the game was removed; every Windows game takes its folder with it.
#[test]
fn removing_any_windows_game_takes_its_windows_and_files_with_it() {
    let (app, _f, runs) = pc_world(false);
    for path in [
        "/data/roms/pc/Mega Man X8.zip",
        "/data/roms/pc/Road Rash.iso",
        "/data/roms/pc/My Game.pcgame",
    ] {
        let out = app.remove_roms(vec![path.into()]);
        assert!(out[0].ok, "{path}: {}", out[0].message);
    }
    let runs = runs.lock().unwrap().clone();
    assert_eq!(
        runs,
        vec![
            "remove /data/roms/pc/Mega Man X8.zip",
            "remove /data/roms/pc/Road Rash.iso",
            "remove /data/roms/pc/My Game.pcgame",
        ]
    );
}

#[test]
fn removing_a_rom_of_another_system_or_outside_the_library_leaves_the_windows_folders_alone() {
    let (app, _f, runs) = pc_world(false);
    let out = app.remove_roms(vec![
        "/data/roms/snes/mega-man-x8.sfc".into(),
        "/elsewhere/pc/Mega Man X8.zip".into(),
    ]);
    assert!(out[0].ok && !out[1].ok);
    assert!(runs.lock().unwrap().is_empty());
}

#[test]
fn a_windows_folder_that_cannot_be_deleted_is_told_not_hidden() {
    let (app, _f, _runs) = pc_world(false);
    let out = app.remove_roms(vec!["/data/roms/pc/locked.zip".into()]);
    assert!(!out[0].ok);
    assert!(
        out[0].message.contains("cannot delete"),
        "{}",
        out[0].message
    );
}

#[test]
fn wine_is_fetched_like_a_core_and_then_the_game_starts_in_it() {
    let (app, f, runs) = pc_world(false);
    let rom = "/roms/pc/roadrash.iso";
    assert_eq!(app.core_to_install(rom).as_deref(), Some("wine"));
    // playing before it is there says what to do instead of failing in the dark
    assert!(app.launch_game(rom.into(), None).is_err());
    let seen = Mutex::new(Vec::new());
    app.install_core("wine", |p| seen.lock().unwrap().push(p))
        .unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![50, 100]);
    assert_eq!(app.core_to_install(rom), None);

    app.launch_game(rom.into(), None).unwrap();
    let spawned = f.0.lock().unwrap().native_spawned.clone();
    assert_eq!(spawned.len(), 1);
    assert_eq!(spawned[0].exe, Path::new("/wine"));
    assert!(runs
        .lock()
        .unwrap()
        .iter()
        .any(|r| r == "prepare /roms/pc/roadrash.iso"));
}

#[test]
fn a_failed_wine_download_is_reported_and_can_be_tried_again() {
    let (app, _, runs) = pc_world(true);
    assert_eq!(app.install_core("wine", |_| {}).unwrap_err(), "no wine");
    assert_eq!(app.install_core("wine", |_| {}).unwrap_err(), "no wine");
    assert!(runs.lock().unwrap().is_empty());
    assert!(app.core_to_install("/roms/pc/a.iso").is_some());
}

#[test]
fn a_windows_game_is_prepared_ahead_of_play_with_what_it_does_told_and_other_games_are_not() {
    let (app, _, runs) = pc_world(false);
    let rom = "/roms/pc/roadrash.iso";
    // nothing to prepare before Wine is there
    assert!(!app.prepare_pc(rom, |_| {}).unwrap());
    app.install_core("wine", |_| {}).unwrap();
    let told = Mutex::new(Vec::new());
    assert!(app
        .prepare_pc(rom, |l| told.lock().unwrap().push(l.to_string()))
        .unwrap());
    assert_eq!(*told.lock().unwrap(), vec!["copying the game"]);
    assert!(runs
        .lock()
        .unwrap()
        .iter()
        .any(|r| r.starts_with("prepare ")));
    // a game of another system is left alone
    assert!(!app.prepare_pc("/roms/psx/a.cue", |_| {}).unwrap());
}

// REN-04 (R28, ADR-017): one Play prepares twice, and the game that runs has what the last one said
#[test]
fn a_running_windows_game_has_the_lines_of_its_last_preparation_and_a_console_game_has_none() {
    let (pc, _, _) = pc_world(false);
    pc.install_core("wine", |_| {}).unwrap();
    let rom = "/roms/pc/counted.iso";
    let told = Mutex::new(Vec::new());
    pc.prepare_pc(rom, |l| told.lock().unwrap().push(l.to_string()))
        .unwrap();
    assert_eq!(told.lock().unwrap()[1], "preparation 1");
    let running = pc.launch_game(rom.into(), None).unwrap().expect("it runs");
    assert_eq!(
        running.setup_lines(),
        ["copying the game", "preparation 2"],
        "the last preparation, and only that one"
    );
    pc.wait_for_exit(running);
    let demo = app(&ready_world()).launch_demo().unwrap().unwrap();
    assert!(demo.setup_lines().is_empty());
}

// RAISE-WRONG-WINE-1 (R6, REQ-FRONT-01, -03): only a Windows game says whose windows are its own
#[test]
fn a_running_windows_game_names_its_prefix_and_every_other_game_has_none() {
    let (pc, _, _) = pc_world(false);
    pc.install_core("wine", |_| {}).unwrap();
    let running = pc
        .launch_game("/roms/pc/roadrash.iso".into(), None)
        .unwrap()
        .expect("it runs");
    assert_eq!(running.wine_prefix(), Some(Path::new("/p")));
    pc.wait_for_exit(running);

    let a = app(&ready_world());
    let demo = a.launch_demo().unwrap().unwrap();
    assert_eq!(demo.wine_prefix(), None);
    a.wait_for_exit(demo);
    let console = a.launch_game("/data/roms/snes/a.sfc".into(), None);
    let console = console.unwrap().unwrap();
    assert_eq!(console.wine_prefix(), None);
    a.wait_for_exit(console);
    a.add_native_game("Own", &some_program(), vec![]).unwrap();
    let native = a.launch_native("own").unwrap().unwrap();
    assert_eq!(native.wine_prefix(), None);
}

// WIN-41: the running game says whether its window is to be centred
#[test]
fn a_running_windows_game_says_whether_its_window_is_centred() {
    let (pc, _, _) = pc_world(false);
    pc.install_core("wine", |_| {}).unwrap();
    for (rom, centre) in [
        ("/roms/pc/centred.iso", true),
        ("/roms/pc/roadrash.iso", false),
    ] {
        let running = pc.launch_game(rom.into(), None).unwrap().expect("it runs");
        assert_eq!((running.zoom(), running.centre()), (centre, centre));
        pc.wait_for_exit(running);
    }
}

// STEAM-KEYFOCUS-1 (tech design 9 M1, T10): the shell yields the front to Wine only when
// `prepare_pc` says `true`, which it does for a Windows game each time Wine is ready
#[test]
fn preparing_a_windows_game_says_true_each_time_wine_is_ready() {
    let (app, _, _) = pc_world(false);
    let rom = "/roms/pc/roadrash.iso";
    app.install_core("wine", |_| {}).unwrap();
    assert!(app.prepare_pc(rom, |_| {}).unwrap());
    assert!(app.prepare_pc(rom, |_| {}).unwrap());
    assert!(!app.prepare_pc("/roms/psx/a.cue", |_| {}).unwrap());
}

// BASE-RETRY: the retry is refused with PC_BUSY, and says nothing, while a game runs or this game
// is being set up; only Windows games have one
#[test]
fn the_retry_of_the_windows_components_is_refused_while_a_game_runs_and_only_for_windows_games() {
    use vuretro_core::service::PC_BUSY;
    let (app, _, runs) = pc_world(false);
    let app = Arc::new(app);
    let rom = "/roms/pc/roadrash.iso";
    assert!(app.retry_pc_base("/roms/psx/a.cue", |_| {}).is_err());
    app.install_core("wine", |_| {}).unwrap();
    let told = Mutex::new(Vec::new());
    // a game runs: refused, no line, nothing run
    let running = app.launch_game(rom.into(), None).unwrap().expect("it runs");
    assert_eq!(
        app.retry_pc_base(rom, |l| told.lock().unwrap().push(l.to_string()))
            .unwrap_err(),
        PC_BUSY
    );
    assert!(told.lock().unwrap().is_empty());
    assert!(!runs.lock().unwrap().iter().any(|r| r.starts_with("retry ")));
    let (done, ended) = std::sync::mpsc::channel();
    let watcher = app.clone();
    std::thread::spawn(move || {
        watcher.watch(running, |_| {});
        done.send(()).unwrap();
    });
    assert!(app.stop_game());
    ended.recv_timeout(Duration::from_secs(5)).unwrap();
    // nothing runs: it goes through and the lines come
    assert!(app
        .retry_pc_base(rom, |l| told.lock().unwrap().push(l.to_string()))
        .unwrap());
    assert_eq!(
        *told.lock().unwrap(),
        vec!["Trying the Windows components again"]
    );
    assert!(runs
        .lock()
        .unwrap()
        .iter()
        .any(|r| r == &format!("retry {rom}")));
}

// BASE-RETRY (DEF-BASERETRY-02): while this game is being set up the retry is refused with PC_BUSY,
// says nothing, runs nothing; when the set-up ends the claim is free and the retry goes through
#[test]
fn the_retry_is_refused_while_this_game_is_being_set_up_and_goes_through_after() {
    use vuretro_core::service::PC_BUSY;
    let (app, _, runs) = pc_world(false);
    let app = Arc::new(app);
    app.install_core("wine", |_| {}).unwrap();
    let rom = "/roms/pc/hold.iso";
    let preparing = {
        let app = app.clone();
        std::thread::spawn(move || app.prepare_pc(rom, |_| {}))
    };
    let waited = std::time::Instant::now();
    while !runs.lock().unwrap().iter().any(|r| r == "holding") {
        assert!(
            waited.elapsed() < Duration::from_secs(5),
            "the set-up never started"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let told = Mutex::new(Vec::new());
    assert_eq!(
        app.retry_pc_base(rom, |l| told.lock().unwrap().push(l.to_string()))
            .unwrap_err(),
        PC_BUSY
    );
    assert!(
        told.lock().unwrap().is_empty(),
        "no event while it is refused"
    );
    assert!(!runs.lock().unwrap().iter().any(|r| r.starts_with("retry ")));
    runs.lock().unwrap().push("release".into());
    assert!(preparing.join().unwrap().unwrap());
    // the claim is free again
    assert!(app.retry_pc_base(rom, |_| {}).unwrap());
    assert!(runs
        .lock()
        .unwrap()
        .iter()
        .any(|r| r == &format!("retry {rom}")));
}

#[test]
fn stopping_the_open_game_ends_it_and_frees_the_place() {
    let (app, _, _) = pc_world(false);
    let app = Arc::new(app);
    // nothing is open: nothing to stop
    assert!(!app.stop_game());
    app.install_core("wine", |_| {}).unwrap();
    let running = app
        .launch_game("/roms/pc/roadrash.iso".into(), None)
        .unwrap()
        .expect("it keeps running");
    let (done, ended) = std::sync::mpsc::channel();
    let watcher = app.clone();
    std::thread::spawn(move || {
        watcher.watch(running, |_| {});
        done.send(()).unwrap();
    });
    assert!(app.stop_game(), "a game is open");
    ended
        .recv_timeout(Duration::from_secs(5))
        .expect("the watcher ends the game that was asked to stop");
    assert!(!app.stop_game(), "and the place is free again");
    assert!(app
        .launch_game("/roms/pc/roadrash.iso".into(), None)
        .is_ok());
}

#[test]
fn the_installer_of_a_windows_disc_is_run_once_at_a_time_and_only_for_windows_games() {
    let (app, _, runs) = pc_world(false);
    let rom = "/roms/pc/game.iso";
    // Wine is needed first
    assert!(app
        .run_pc_installer(rom, |_| {})
        .unwrap_err()
        .contains("Wine"));
    app.install_core("wine", |_| {}).unwrap();
    let told = Mutex::new(Vec::new());
    let program = app
        .run_pc_installer(rom, |l| told.lock().unwrap().push(l.to_string()))
        .unwrap();
    assert_eq!(program, "GAME.EXE");
    assert_eq!(*told.lock().unwrap(), vec!["running the installer"]);
    assert!(runs
        .lock()
        .unwrap()
        .iter()
        .any(|r| r == "installer /roms/pc/game.iso"));
    // a game of another system has no such installer
    assert!(app
        .run_pc_installer("/roms/psx/a.cue", |_| {})
        .unwrap_err()
        .contains("not a Windows game"));
}

/// STO-18: the disk report and Clean must know which folders of `native/pc` a game of the library
/// uses; the core hands over the Windows games of the library (its own and the linked folder).
#[test]
fn the_disk_report_and_clean_are_told_the_windows_games_of_the_library() {
    let (app, f, runs) = pc_world(false);
    {
        let mut w = f.0.lock().unwrap();
        w.scans.insert(
            "/data/roms".into(),
            vec![
                entry("windows", "/data/roms/pc/Mega Man X8.zip"),
                entry("snes", "/data/roms/snes/a.sfc"),
            ],
        );
        w.scans.insert(
            "/roms".into(),
            vec![
                entry("windows", "/roms/pc/Road Rash.iso"),
                entry("windows", "/data/roms/pc/Mega Man X8.zip"), // seen twice
            ],
        );
    }
    app.storage_report();
    assert_eq!(app.clean_storage("leftover:old"), Ok(7));
    let runs = runs.lock().unwrap().clone();
    let games = "/data/roms/pc/Mega Man X8.zip|/roms/pc/Road Rash.iso";
    assert_eq!(
        runs,
        vec![
            format!("report {games}"),
            format!("clean leftover:old {games}")
        ]
    );
}

#[test]
fn a_linked_folder_that_is_not_there_makes_the_library_unknown_so_nothing_is_left_behind() {
    let (app, f, runs) = pc_world(false);
    f.0.lock().unwrap().scans.insert(
        "/data/roms".into(),
        vec![entry("windows", "/data/roms/pc/Mega Man X8.zip")],
    );
    // an unplugged drive: its games would look removed
    app.set_rom_dir(Some("/gone.d".into()));
    app.storage_report();
    assert!(app.clean_storage("leftover:mega-man-x8").is_ok());
    let runs = runs.lock().unwrap().clone();
    assert_eq!(
        runs,
        vec!["report unknown", "clean leftover:mega-man-x8 unknown"]
    );
}

// ---------- UI-12: the date a game was added ----------

fn added(f: &Fake, path: &str) -> u64 {
    f.0.lock().unwrap().meta.get(path).map_or(0, |m| m.added_at)
}

#[test]
fn a_rom_import_writes_the_date_added_once_and_a_repeat_keeps_it() {
    let f = ready_world();
    let a = app(&f);
    a.import_roms(vec!["/in/new.sfc".into(), "/in/dup.sfc".into()], None);
    assert!(added(&f, "/in/new.sfc") > 0, "a new game is dated");
    assert!(
        !f.0.lock().unwrap().meta.contains_key("/in/dup.sfc"),
        "a file that was there already is not a new game"
    );
    // a later import of the same file never moves the date
    f.0.lock()
        .unwrap()
        .meta
        .get_mut("/in/new.sfc")
        .unwrap()
        .added_at = 5;
    a.import_roms(vec!["/in/new.sfc".into()], None);
    assert_eq!(added(&f, "/in/new.sfc"), 5);
}

#[test]
fn a_folder_import_dates_each_new_game_but_not_the_ones_already_there_or_failed() {
    let f = ready_world();
    {
        let rom = |p: &str, already_there| {
            (
                PathBuf::from(p),
                Ok(ImportedRom {
                    system: "snes",
                    dest: PathBuf::from(format!("/data/roms/snes/{p}")),
                    already_there,
                }),
            )
        };
        let mut w = f.0.lock().unwrap();
        w.folder_games = vec![
            rom("a.sfc", false),
            rom("b.sfc", true),
            (PathBuf::from("c.sfc"), Err("broken".into())),
        ];
    }
    app(&f).import_roms(vec!["/in/folder".into()], None);
    assert!(added(&f, "/data/roms/snes/a.sfc") > 0);
    assert_eq!(added(&f, "/data/roms/snes/b.sfc"), 0);
    assert_eq!(added(&f, "/data/roms/snes/c.sfc"), 0);
}

#[test]
fn a_patched_copy_is_dated_and_an_existing_copy_is_not() {
    let f = ready_world();
    let a = app(&f);
    // the fake makes a new copy for a ROM of the library and "finds it there" for any other
    a.apply_patch("/data/roms/gba/game.gba".into(), "/p/fix.ips".into());
    assert!(added(&f, "/data/roms/gba/game [fix].gba") > 0);
    a.apply_patch("/elsewhere/game.gba".into(), "/p/fix.ips".into());
    assert_eq!(added(&f, "/elsewhere/game [fix].gba"), 0);
    assert!(!f
        .0
        .lock()
        .unwrap()
        .meta
        .contains_key("/elsewhere/game [fix].gba"));
}

#[cfg(unix)]
#[test]
fn an_installed_windows_game_is_dated_at_install_and_a_reinstall_keeps_the_date() {
    let root = std::env::temp_dir().join(format!("vuretro-native-{}-pc-dated", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let f = Fake::default();
    let app = App::new(
        Paths::new(root.to_str().unwrap()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
    )
    .with_native_installer(Box::new(FakeNative {
        root: root.clone(),
        missing: vec![],
        fail: false,
        runs: Arc::new(Mutex::new(Vec::new())),
    }));
    app.set_pc_install_agreed(true);
    let done = app
        .install_pc_game("/in/setup.exe", PcProfile::default(), |_| {})
        .unwrap();
    let t = added(&f, &done.entry);
    assert!(t > 0, "the entry of the game has a date");
    f.0.lock()
        .unwrap()
        .meta
        .get_mut(&done.entry)
        .unwrap()
        .added_at = 5;
    app.install_pc_game("/in/setup.exe", PcProfile::default(), |_| {})
        .unwrap();
    assert_eq!(added(&f, &done.entry), 5);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_overview_carries_the_date_added_and_zero_for_games_without_one() {
    let f = ready_world();
    {
        let mut w = f.0.lock().unwrap();
        w.scans.insert(
            "/data/roms".into(),
            vec![
                entry("snes", "/data/roms/snes/a.sfc"),
                entry("snes", "/data/roms/snes/b.sfc"),
            ],
        );
        w.meta.insert(
            "/data/roms/snes/a.sfc".into(),
            GameMeta {
                added_at: 1_700_000_000,
                ..Default::default()
            },
        );
    }
    let o = app(&f).overview();
    let by = |p: &str| o.games.iter().find(|g| g.path == p).unwrap().added_at;
    assert_eq!(by("/data/roms/snes/a.sfc"), 1_700_000_000);
    assert_eq!(by("/data/roms/snes/b.sfc"), 0);
}

// ---------- UI-13: last played and play time of native games ----------

#[test]
fn a_native_game_never_launched_has_zero_last_played_and_play_time() {
    let f = Fake::default();
    let a = app(&f);
    a.add_native_game("Road Rash (PC)", &some_program(), vec![])
        .unwrap();
    let v = a.native_games_view();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].game.id, "road-rash--pc");
    assert_eq!((v[0].last_played, v[0].play_secs), (0, 0));
}

#[test]
fn a_native_game_carries_last_played_after_launch_and_play_time_after_exit() {
    let f = Fake::default();
    let a = app(&f);
    a.add_native_game("Road Rash (PC)", &some_program(), vec![])
        .unwrap();
    f.0.lock().unwrap().runner_events = vec![Event::Exit { played_secs: 42 }];
    let running = a.launch_native("road-rash--pc").unwrap().unwrap();
    let v = a.native_games_view();
    assert!(v[0].last_played > 0, "set at the start");
    assert_eq!(v[0].play_secs, 0, "not yet counted");
    f.0.lock().unwrap().runner_exit = None;
    a.wait_for_exit(running);
    let v = a.native_games_view();
    assert!(v[0].last_played > 0);
    assert!(v[0].play_secs >= 42, "{}", v[0].play_secs);
    // the list of plain games is unchanged
    assert_eq!(a.native_games()[0].id, "road-rash--pc");
}

#[test]
fn the_native_view_serialises_flat_with_the_new_fields_added() {
    let f = Fake::default();
    let a = app(&f);
    a.add_native_game("Road Rash (PC)", &some_program(), vec![])
        .unwrap();
    let json = serde_json::to_value(a.native_games_view()).unwrap();
    let g = &json[0];
    // the fields the Programs view reads stay where they were
    for k in ["id", "name", "exe", "args"] {
        assert!(g.get(k).is_some(), "{k} is missing: {g}");
    }
    assert_eq!(g["last_played"], 0);
    assert_eq!(g["play_secs"], 0);
}

#[cfg(unix)]
#[test]
fn an_archive_unpack_hands_its_reports_on_and_one_runs_at_a_time() {
    let (app, root, runs) = native_world("archive-busy", vec![], false);
    let app = Arc::new(app);
    let seen = Mutex::new(Vec::new());
    let outcome = app
        .unpack_pc_archive("/dl/g.zip", "G", &|p| {
            seen.lock().unwrap().push(p.bytes_done)
        })
        .unwrap();
    assert!(matches!(outcome, ArchiveOutcome::Game { .. }));
    assert_eq!(seen.lock().unwrap().as_slice(), [5]);
    assert!(!app.archive_job_running());

    // a second unpack while one runs is Busy, and the first one is the one that is stopped
    let a2 = app.clone();
    let first = std::thread::spawn(move || a2.unpack_pc_archive("/dl/wait.zip", "W", &|_| {}));
    let started = std::time::Instant::now();
    while !app.archive_job_running() {
        assert!(started.elapsed() < Duration::from_secs(5), "never started");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        app.unpack_pc_archive("/dl/g.zip", "G", &|_| {})
            .unwrap_err(),
        ArchiveIssue::Busy
    );
    app.cancel_pc_archive();
    assert_eq!(first.join().unwrap().unwrap_err(), ArchiveIssue::Cancelled);
    assert!(!app.archive_job_running());
    // and after it, the next one starts with a clean flag
    assert!(app.unpack_pc_archive("/dl/g.zip", "G", &|_| {}).is_ok());
    assert_eq!(
        runs.lock()
            .unwrap()
            .iter()
            .filter(|r| r.starts_with("unpack"))
            .count(),
        3,
        "the Busy one never reached the installer"
    );
    std::fs::remove_dir_all(root).unwrap();
}

// WIZ-ARCHIVE 4b, A6
#[cfg(unix)]
#[test]
fn an_answer_during_an_install_is_busy_and_the_question_stays_open() {
    let (app, root, runs) = native_world("archive-resolve", vec![], false);
    app.set_pc_install_agreed(true);
    let during = Mutex::new(Vec::new());
    // the install speaks while it holds its claim: the answer comes in the middle of it
    app.install_pc_archive("j1", "G/g.exe", PcProfile::default(), |_| {
        during
            .lock()
            .unwrap()
            .push(app.resolve_pc_archive("j2", "B/b.exe"))
    })
    .unwrap();
    let during = during.into_inner().unwrap();
    assert!(!during.is_empty(), "the install said nothing");
    for got in during {
        assert_eq!(got.unwrap_err(), ArchiveIssue::Busy);
    }
    let resolved = |runs: &Mutex<Vec<String>>| -> Vec<String> {
        let runs = runs.lock().unwrap();
        let of = runs.iter().filter(|r| r.starts_with("resolve"));
        of.cloned().collect()
    };
    assert!(
        resolved(&runs).is_empty(),
        "the installer, which ends a question it is asked about, was not called"
    );
    assert!(
        !runs.lock().unwrap().iter().any(|r| r == "discard j2"),
        "nothing was thrown away"
    );
    // the install is over: the same answer goes through, and gives its claim back
    let outcome = app.resolve_pc_archive("j2", "B/b.exe").unwrap();
    assert!(
        matches!(&outcome, ArchiveOutcome::Game { job, program_rel, .. } if job == "j2" && program_rel == "B/b.exe"),
        "{outcome:?}"
    );
    assert_eq!(resolved(&runs), ["resolve j2 B/b.exe"]);
    assert_eq!(
        app.resolve_pc_archive("j3", "../x").unwrap_err(),
        ArchiveIssue::Io {
            detail: "not a row".into()
        }
    );
    assert!(app.unpack_pc_archive("/dl/g.zip", "G", &|_| {}).is_ok());
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_panicking_unpack_gives_the_job_back_and_the_next_one_has_a_clean_flag() {
    // WIZ-ARCHIVE-4A-CANCELRESET
    let (app, root, _runs) = native_world("archive-panic", vec![], false);
    let app = Arc::new(app);
    let a2 = app.clone();
    let died =
        std::thread::spawn(move || a2.unpack_pc_archive("/dl/panic.zip", "P", &|_| {})).join();
    assert!(died.is_err(), "the fake panics");
    assert!(
        !app.archive_job_running(),
        "a dead job is not running: the close guard must not ask for it"
    );
    // a cancel with nothing running must not carry over to the next job
    app.cancel_pc_archive();
    assert!(app.unpack_pc_archive("/dl/g.zip", "G", &|_| {}).is_ok());
    assert!(!app.archive_job_running());
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn start_up_goes_to_the_port_once() {
    let (app, root, runs) = native_world("archive-startup", vec![], false);
    app.start_up();
    assert_eq!(runs.lock().unwrap().as_slice(), ["start_up"]);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_cancel_with_nothing_running_does_nothing_and_a_discard_goes_to_the_port() {
    let (app, root, runs) = native_world("archive-discard", vec![], false);
    app.cancel_pc_archive();
    app.discard_pc_archive("j9");
    assert_eq!(runs.lock().unwrap().as_slice(), ["discard j9"]);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn installing_from_an_archive_needs_the_agreement_gets_wine_and_adds_the_game() {
    let (app, root, runs) = native_world("archive-install", vec![], false);
    // not agreed: refused, and the unpacked files are discarded
    let err = app
        .install_pc_archive("j1", "G/g.exe", PcProfile::default(), |_| {})
        .unwrap_err();
    assert!(err.to_string().contains("Agree"), "{err}");
    assert_eq!(runs.lock().unwrap().as_slice(), ["discard j1"]);
    app.set_pc_install_agreed(true);
    let done = app
        .install_pc_archive("j2", "G/g.exe", PcProfile::default(), |_| {})
        .unwrap();
    assert!(done.entry.ends_with("g.pcgame"));
    let runs = runs.lock().unwrap();
    assert_eq!(&runs[1..], ["runtime", "install-archive j2 G/g.exe"]);
    drop(runs);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_failed_runtime_discards_the_unpacked_archive() {
    let (app, root, runs) = native_world("archive-runtime-fail", vec![], true);
    app.set_pc_install_agreed(true);
    let err = app
        .install_pc_archive("j3", "G/g.exe", PcProfile::default(), |_| {})
        .unwrap_err();
    assert_eq!(err.to_string(), "no wine");
    assert!(runs.lock().unwrap().iter().any(|r| r == "discard j3"));
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn the_archive_formats_come_from_the_installer_and_are_empty_without_one() {
    let (app, root, _) = native_world("archive-formats", vec![], false);
    assert_eq!(app.pc_options().archive_formats, ["zip", "7z"]);
    std::fs::remove_dir_all(root).unwrap();
    let f = Fake::default();
    let bare = App::new(
        Paths::new("/nowhere"),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
    );
    assert!(bare.pc_options().archive_formats.is_empty());
    assert_eq!(
        bare.inspect_pc_archive("/x.zip").unwrap_err().to_string(),
        "Something went wrong while unpacking. Nothing was changed."
    );
}

#[test]
fn the_plan_the_outcome_and_the_errors_cross_the_border_as_the_page_reads_them() {
    use vuretro_core::pcprofile::{ArchivePlan, ArchiveSpace};
    let plan = ArchivePlan {
        file: "/dl/a.zip".into(),
        format: "zip".into(),
        name: "A".into(),
        entries: 3,
        unpacked_bytes: 9,
        size_assumed: false,
        long_wait: false,
        moved_staging: false,
        space: ArchiveSpace {
            needed: 500_000_009,
            free: Some(1),
            volume: Some("HD".into()),
            warn_after_unpack: None,
        },
        first_guess: "usable".into(),
    };
    let j = serde_json::to_value(&plan).unwrap();
    assert_eq!(j["space"]["warn_after_unpack"], serde_json::Value::Null);
    assert_eq!(j["long_wait"], false);
    let outcome = ArchiveOutcome::Game {
        job: "j".into(),
        root_rel: "G".into(),
        program_rel: "G/g.exe".into(),
        name: "G".into(),
    };
    let j = serde_json::to_value(&outcome).unwrap();
    assert_eq!(j["kind"], "game");
    assert_eq!(j["program_rel"], "G/g.exe");
    // the error of an install is either an object with `kind` or the old string
    let issue = serde_json::to_value(PcInstallError::from(ArchiveIssue::CannotMove)).unwrap();
    assert_eq!(issue["kind"], "cannot_move");
    let text = serde_json::to_value(PcInstallError::from("no wine")).unwrap();
    assert_eq!(text, "no wine");
    let progress = serde_json::to_value(ArchiveProgress {
        job: None,
        phase: "unpacking".into(),
        files_done: 1,
        files_total: 2,
        bytes_done: 3,
        bytes_total: None,
    })
    .unwrap();
    assert_eq!(progress["bytes_total"], serde_json::Value::Null);
    assert_eq!(progress["phase"], "unpacking");
}

// ---------- UI-PCART step 4: the icons of Windows games on their tiles ----------

#[derive(Clone, Default)]
struct FakePcArt {
    /// What is kept: a game that is not here is not known.
    kept: Arc<Mutex<HashMap<PathBuf, Option<Vec<u8>>>>>,
    /// What reading the program of a game gives.
    programs: Arc<Mutex<HashMap<PathBuf, Option<Vec<u8>>>>>,
    made: Arc<Mutex<Vec<PathBuf>>>,
}

impl PcArt for FakePcArt {
    fn kept(&self, entry: &Path) -> Option<Option<Vec<u8>>> {
        self.kept.lock().unwrap().get(entry).cloned()
    }
    fn make(&self, entry: &Path) -> Option<Vec<u8>> {
        self.made.lock().unwrap().push(entry.to_path_buf());
        let icon = self.programs.lock().unwrap().get(entry).cloned().flatten();
        self.kept
            .lock()
            .unwrap()
            .insert(entry.to_path_buf(), icon.clone());
        icon
    }
}

fn icon_world() -> (App, Fake, FakePcArt) {
    let f = Fake::default();
    let art = FakePcArt::default();
    let app = App::new(
        Paths::new("/data"),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
    )
    .with_launch_grace(Duration::from_millis(1))
    .with_pc_art(Box::new(art.clone()));
    app.set_rom_dir(Some("/roms".into()));
    (app, f, art)
}

#[test]
fn the_kept_icons_tell_an_icon_from_no_icon_from_not_known_and_read_no_program() {
    let (app, _f, art) = icon_world();
    art.kept
        .lock()
        .unwrap()
        .insert("/roms/pc/A.pcgame".into(), Some(vec![1, 2, 3]));
    art.kept
        .lock()
        .unwrap()
        .insert("/roms/pc/B.pcgame".into(), None);
    let got = app.pc_icons(vec![
        "/roms/pc/A.pcgame".into(),
        "/roms/pc/B.pcgame".into(),
        "/roms/pc/C.pcgame".into(),
    ]);
    assert_eq!(got.len(), 2);
    assert_eq!(got["/roms/pc/A.pcgame"], Some(vec![1, 2, 3]));
    assert_eq!(got["/roms/pc/B.pcgame"], None);
    assert!(!got.contains_key("/roms/pc/C.pcgame"));
    assert!(art.made.lock().unwrap().is_empty(), "never reads a program");
}

#[test]
fn only_windows_games_get_an_icon() {
    let (app, _f, art) = icon_world();
    art.kept
        .lock()
        .unwrap()
        .insert("/roms/snes/a.sfc".into(), Some(vec![9]));
    assert!(app.pc_icons(vec!["/roms/snes/a.sfc".into()]).is_empty());
    assert!(!app.request_pc_icons(vec!["/roms/snes/a.sfc".into()]));
    assert!(art.made.lock().unwrap().is_empty());
}

#[test]
fn a_build_without_the_reader_shows_no_icons_and_starts_no_worker() {
    let f = ready_world();
    let a = app(&f);
    a.set_rom_dir(Some("/roms".into()));
    assert!(a.pc_icons(vec!["/roms/pc/A.pcgame".into()]).is_empty());
    assert!(!a.request_pc_icons(vec!["/roms/pc/A.pcgame".into()]));
    a.run_pc_icons(|_, _| panic!("nothing to read"));
}

#[test]
fn icons_are_read_one_at_a_time_in_order_and_each_is_announced_with_its_result() {
    let (app, _f, art) = icon_world();
    art.programs
        .lock()
        .unwrap()
        .insert("/roms/pc/A.pcgame".into(), Some(vec![7]));
    art.programs
        .lock()
        .unwrap()
        .insert("/roms/pc/B.pcgame".into(), None);
    let games = vec![
        "/roms/pc/A.pcgame".to_string(),
        "/roms/pc/B.pcgame".to_string(),
    ];
    assert!(app.request_pc_icons(games.clone()), "a worker must run");
    assert!(!app.request_pc_icons(games), "a worker runs already");
    let done = Mutex::new(Vec::new());
    app.run_pc_icons(|k, has| done.lock().unwrap().push((k.to_string(), has)));
    assert_eq!(
        *done.lock().unwrap(),
        vec![
            ("/roms/pc/A.pcgame".to_string(), true),
            ("/roms/pc/B.pcgame".to_string(), false)
        ]
    );
    // the result is kept, so the next look at the screen needs no reading
    let got = app.pc_icons(vec!["/roms/pc/A.pcgame".into(), "/roms/pc/B.pcgame".into()]);
    assert_eq!(got["/roms/pc/A.pcgame"], Some(vec![7]));
    assert_eq!(got["/roms/pc/B.pcgame"], None);
    // and a game that was looked at is asked for again (its program may have changed)
    assert!(app.request_pc_icons(vec!["/roms/pc/A.pcgame".into()]));
}

#[test]
fn a_new_request_replaces_the_one_still_waiting() {
    let (app, _f, art) = icon_world();
    assert!(app.request_pc_icons(vec!["/roms/pc/A.pcgame".into(), "/roms/pc/B.pcgame".into()]));
    // scrolled: only C is on screen now; the worker is not started twice
    assert!(!app.request_pc_icons(vec!["/roms/pc/C.pcgame".into()]));
    app.run_pc_icons(|_, _| {});
    assert_eq!(
        *art.made.lock().unwrap(),
        vec![PathBuf::from("/roms/pc/C.pcgame")]
    );
    // an empty screen drops what waits and starts nothing
    assert!(!app.request_pc_icons(vec![]));
}

/// REQ-PCART-26: the picture kept for a game goes when the game is removed (the store drops
/// the preview, the art and the icon in one call).
#[test]
fn removing_a_windows_game_forgets_its_pictures_in_the_store() {
    let (app, f, _art) = icon_world();
    f.0.lock()
        .unwrap()
        .covers
        .insert("/data/roms/pc/A.pcgame".into());
    f.0.lock()
        .unwrap()
        .covers
        .insert("/data/roms/pc/B.pcgame".into());
    let out = app.remove_roms(vec!["/data/roms/pc/A.pcgame".into()]);
    assert!(out[0].ok, "{}", out[0].message);
    let w = f.0.lock().unwrap();
    assert!(!w.covers.contains(Path::new("/data/roms/pc/A.pcgame")));
    assert!(w.covers.contains(Path::new("/data/roms/pc/B.pcgame")));
}

#[test]
fn a_reader_that_panics_does_not_stop_later_icon_requests() {
    struct Boom;
    impl PcArt for Boom {
        fn kept(&self, _: &Path) -> Option<Option<Vec<u8>>> {
            None
        }
        fn make(&self, _: &Path) -> Option<Vec<u8>> {
            panic!("the reader failed");
        }
    }
    let f = Fake::default();
    let app = App::new(
        Paths::new("/data"),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
    )
    .with_pc_art(Box::new(Boom));
    app.set_rom_dir(Some("/roms".into()));
    assert!(app.request_pc_icons(vec!["/roms/pc/A.pcgame".into()]));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| app.run_pc_icons(|_, _| {})));
    assert!(r.is_err());
    assert!(
        app.request_pc_icons(vec!["/roms/pc/B.pcgame".into()]),
        "a new worker may start"
    );
}

// ---------- PC-QUICKEXIT-1: a Windows game that closes right after it starts ----------

use vuretro_core::quickexit::Cause;

/// A Windows game world on a temporary data folder: the program folder of the fake installer
/// (`<root>/pc/g/game`) and `<root>/logs/native.log` exist, Wine is set up.
fn quick_world(tag: &str) -> (Arc<App>, PathBuf, Fake) {
    quick_world_with(tag, |a| a)
}

fn quick_world_with(tag: &str, tune: impl FnOnce(App) -> App) -> (Arc<App>, PathBuf, Fake) {
    let root = std::env::temp_dir().join(format!("vuretro-qxs-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("pc/g/game")).unwrap();
    std::fs::create_dir_all(root.join("logs")).unwrap();
    std::fs::write(
        root.join("logs/native.log"),
        "[mvk-info] MoltenVK version 1.2.9\n",
    )
    .unwrap();
    let f = Fake::default();
    let app = App::new(
        Paths::new(root.to_str().unwrap()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
        Box::new(f.clone()),
    )
    .with_launch_grace(Duration::from_millis(1))
    .with_native_installer(Box::new(FakeNative {
        root: root.clone(),
        missing: vec![],
        fail: false,
        runs: Arc::new(Mutex::new(Vec::new())),
    }));
    let app = tune(app);
    app.set_rom_dir(Some("/roms".into()));
    app.install_core("wine", |_| {}).unwrap();
    (Arc::new(app), root, f)
}

const QX_ROM: &str = "/roms/pc/BBTAG.iso";

fn native_log(root: &Path) -> String {
    std::fs::read_to_string(root.join("logs/native.log")).unwrap()
}

/// The game ends by itself on the watcher's third look at it, with this exit code.
fn ends_by_itself(f: &Fake, code: Option<i32>) {
    let mut w = f.0.lock().unwrap();
    w.runner_ends_after_polls = Some(5);
    w.runner_end_code = code;
}

// tech design 10 row 6 (REQ-QEXIT-01, -04, -09, -15)
#[test]
fn a_windows_game_that_ends_by_itself_at_once_is_a_quick_exit_with_its_cause_and_log_line() {
    let (app, root, f) = quick_world("onlinefix");
    for name in ["OnlineFix.dll", "OnlineFix.ini", "game.exe", "winmm.dll"] {
        std::fs::write(root.join("pc/g/game").join(name), b"").unwrap();
    }
    ends_by_itself(&f, Some(9));
    let running = app
        .launch_game(QX_ROM.into(), None)
        .unwrap()
        .expect("it runs");
    let ended = app.watch(running, |_| {});
    let quick = ended.quick_exit.expect("a quick exit");
    assert_eq!(quick.game, QX_ROM);
    assert!(quick.run_secs < 15, "{}", quick.run_secs);
    assert_eq!(
        quick.cause,
        Cause::OnlineFix(vec!["OnlineFix.dll".into(), "OnlineFix.ini".into()])
    );
    assert_eq!(quick.log, root.join("logs/native.log"));
    let log = native_log(&root);
    let last = log.lines().last().unwrap();
    assert!(log.starts_with("[mvk-info]"), "the launch's output is kept");
    assert!(
        last.starts_with("[vuretro] The game closed by itself "),
        "{last}"
    );
    assert!(last.contains("exit status 9)"), "{last}");
    assert!(last.contains("OnlineFix.dll, OnlineFix.ini"), "{last}");
    // nothing else changes: the play time is counted, the place is free
    assert!(f.0.lock().unwrap().meta.contains_key(QX_ROM));
    assert!(!app.stop_game(), "the place is free again");
    std::fs::remove_dir_all(root).unwrap();
}

// PC-HANDOFF-1, H15: the launcher ended long before, and the process followed the game
#[test]
fn a_followed_game_is_judged_and_counted_by_its_own_time() {
    for (ran, card) in [
        (Duration::from_secs(8), true),
        (Duration::from_millis(14_999), true),
        (Duration::from_millis(15_000), false),
        (Duration::from_secs(30 * 60), false),
    ] {
        let (app, root, f) = quick_world(&format!("followed-{}", ran.as_millis()));
        ends_by_itself(&f, None);
        f.0.lock().unwrap().runner_ran_for = Some(ran);
        let running = app
            .launch_game(QX_ROM.into(), None)
            .unwrap()
            .expect("it runs");
        let quick = app.watch(running, |_| {}).quick_exit;
        assert_eq!(
            quick.as_ref().map(|q| q.run_secs),
            card.then_some(ran.as_secs())
        );
        let said = native_log(&root).contains(&format!("{} s after it started", ran.as_secs()));
        assert_eq!(said, card);
        if card {
            assert!(native_log(&root).contains("exit status not known"));
        }
        let secs = f.0.lock().unwrap().meta[QX_ROM].play_secs;
        assert_eq!(secs, ran.as_secs());
        assert!(!app.stop_game(), "one end, and the place is free");
        std::fs::remove_dir_all(root).unwrap();
    }
}

// PC-HANDOFF-1, I7 and I10: a quiet program was left alone after a launcher of 2 s
#[test]
fn a_program_that_is_let_go_shows_no_card_and_frees_the_place() {
    let (app, root, f) = quick_world("let-go");
    std::fs::write(root.join("pc/g/game/OnlineFix.dll"), b"").unwrap();
    ends_by_itself(&f, Some(0));
    {
        let mut w = f.0.lock().unwrap();
        w.runner_ran_for = Some(Duration::from_secs(2));
        w.runner_let_go = true;
    }
    let before = native_log(&root);
    let play = || {
        app.launch_game(QX_ROM.into(), None)
            .unwrap()
            .expect("it runs")
    };
    assert_eq!(app.watch(play(), |_| {}).quick_exit, None);
    assert_eq!(native_log(&root), before, "no line that the game closed");
    assert_eq!(f.0.lock().unwrap().meta[QX_ROM].play_secs, 2);
    assert!(!app.stop_game(), "none is open");
    // and another game can be opened at once
    app.watch(play(), |_| {});
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn with_no_threshold_the_same_run_is_not_a_quick_exit_and_the_log_is_unchanged() {
    let (app, root, f) = quick_world_with("zero", |a| a.with_quick_exit_after(Duration::ZERO));
    std::fs::write(root.join("pc/g/game/OnlineFix.dll"), b"").unwrap();
    ends_by_itself(&f, Some(0));
    let before = native_log(&root);
    let running = app
        .launch_game(QX_ROM.into(), None)
        .unwrap()
        .expect("it runs");
    assert_eq!(app.watch(running, |_| {}).quick_exit, None);
    assert_eq!(native_log(&root), before);
    std::fs::remove_dir_all(root).unwrap();
}

// tech design 6: a game's own code 9 is a quick exit, whatever the status; the no-cause line says so
#[test]
fn a_game_that_ends_by_itself_with_no_cause_found_is_a_quick_exit_with_no_known_cause() {
    let (app, root, f) = quick_world("unknown");
    std::fs::write(root.join("pc/g/game/game.exe"), b"").unwrap();
    ends_by_itself(&f, None);
    let running = app
        .launch_game(QX_ROM.into(), None)
        .unwrap()
        .expect("it runs");
    let quick = app.watch(running, |_| {}).quick_exit.expect("a quick exit");
    assert_eq!(quick.cause, Cause::Unknown);
    let log = native_log(&root);
    let last = log.lines().last().unwrap();
    assert!(
        last.ends_with("exit status not known). No known cause."),
        "{last}"
    );
    std::fs::remove_dir_all(root).unwrap();
}

// tech design 10 row 7 (REQ-QEXIT-02, -15): the person's stop, a SIGKILL with no code, is never one
#[test]
fn a_game_the_person_stopped_is_not_a_quick_exit_and_nothing_else_changes() {
    let (app, root, f) = quick_world("stop");
    std::fs::write(root.join("pc/g/game/OnlineFix.dll"), b"").unwrap();
    let before = native_log(&root);
    let running = app
        .launch_game(QX_ROM.into(), None)
        .unwrap()
        .expect("it keeps running");
    let (done, ended) = std::sync::mpsc::channel();
    let watcher = app.clone();
    std::thread::spawn(move || {
        done.send(watcher.watch(running, |_| {})).unwrap();
    });
    assert!(app.stop_game());
    let ended = ended.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(ended.quick_exit, None);
    assert_eq!(native_log(&root), before, "no line for a stopped run");
    assert!(
        f.0.lock().unwrap().meta.contains_key(QX_ROM),
        "play time counted"
    );
    assert!(!app.stop_game(), "the place is free again");
    std::fs::remove_dir_all(root).unwrap();
}

// tech design 10 row 8 (REQ-QEXIT-13): only Windows games
#[test]
fn a_console_game_that_ends_at_once_is_not_a_quick_exit() {
    let f = ready_world();
    f.0.lock().unwrap().runner_ends_after_polls = Some(5);
    let a = app(&f);
    let running = a
        .launch_game("/data/roms/snes/a.sfc".into(), None)
        .unwrap()
        .unwrap();
    assert_eq!(a.watch(running, |_| {}).quick_exit, None);
}

#[cfg(unix)]
#[test]
fn a_native_program_that_ends_at_once_is_not_a_quick_exit() {
    let f = Fake::default();
    f.0.lock().unwrap().runner_ends_after_polls = Some(5);
    let a = app(&f);
    a.add_native_game("Sh", "/bin/sh", vec![]).unwrap();
    let running = a.launch_native("sh").unwrap().expect("it runs");
    assert_eq!(a.watch(running, |_| {}).quick_exit, None);
}

// tech design 10 row 8 (REQ-QEXIT-14): an end inside the start-up grace keeps today's answer
#[test]
fn a_windows_game_that_fails_while_it_starts_keeps_its_error_and_gets_no_line() {
    let (app, root, f) = quick_world("grace");
    std::fs::write(root.join("pc/g/game/OnlineFix.dll"), b"").unwrap();
    f.0.lock().unwrap().runner_exit = Some(Exit {
        success: false,
        code: Some(9),
        detail: "wine: Unhandled page fault".into(),
    });
    let before = native_log(&root);
    assert_eq!(
        app.launch_game(QX_ROM.into(), None).err().unwrap(),
        "wine: Unhandled page fault"
    );
    f.0.lock().unwrap().runner_exit = Some(Exit {
        success: true,
        code: Some(0),
        detail: String::new(),
    });
    assert!(app.launch_game(QX_ROM.into(), None).unwrap().is_none());
    assert_eq!(native_log(&root), before);
    std::fs::remove_dir_all(root).unwrap();
}

// ---- STEAM-1 slice 1: the Steam use cases with a fake host (no Wine, no Steam, no network) ----

use vuretro_core::steam::{IssueKind, SetupStep, SteamIssue, SteamState, SteamStatus};

#[derive(Default)]
struct SteamWorld {
    state: Option<SteamState>,
    /// What `setup` answers (default: signed out).
    setup_result: Option<Result<SteamStatus, SteamIssue>>,
    /// `setup` waits until this is false (to see what happens meanwhile).
    hold: bool,
    setup_calls: usize,
    /// The cancel flag `setup` was given was set when it ended.
    saw_cancel: bool,
    opened: usize,
    removed: usize,
    shutdowns: usize,
    processes: bool,
    /// A setup is inside `setup` now; `shutdown` notes whether it saw one.
    setup_running: bool,
    shutdown_saw_setup: bool,
    /// `setup` takes this long to let go once it saw the stop (a Wine step ending).
    let_go_ms: u64,
    status_calls: usize,
}

#[derive(Clone, Default)]
struct FakeSteam(Arc<Mutex<SteamWorld>>);

fn status_of(state: SteamState) -> SteamStatus {
    SteamStatus {
        available: true,
        state,
        games: 0,
    }
}

impl SteamHost for FakeSteam {
    fn status(&self) -> SteamStatus {
        let mut w = self.0.lock().unwrap();
        w.status_calls += 1;
        status_of(w.state.unwrap_or(SteamState::NotSetUp))
    }
    fn setup(
        &self,
        cancel: &std::sync::atomic::AtomicBool,
        progress: &(dyn Fn(SetupStep, Option<u8>) + Sync),
    ) -> Result<SteamStatus, SteamIssue> {
        {
            let mut w = self.0.lock().unwrap();
            w.setup_calls += 1;
            w.setup_running = true;
        }
        let result = self.setup_inner(cancel, progress);
        let let_go = self.0.lock().unwrap().let_go_ms;
        std::thread::sleep(Duration::from_millis(let_go));
        self.0.lock().unwrap().setup_running = false;
        result
    }
    fn open(&self) -> Result<(), SteamIssue> {
        self.0.lock().unwrap().opened += 1;
        Ok(())
    }
    fn space(&self) -> u64 {
        2_200_000_000
    }
    fn remove(&self) -> Result<u64, SteamIssue> {
        self.0.lock().unwrap().removed += 1;
        Ok(2_200_000_000)
    }
    fn shutdown(&self) {
        let mut w = self.0.lock().unwrap();
        w.shutdowns += 1;
        w.shutdown_saw_setup = w.setup_running;
    }
    fn has_processes(&self) -> bool {
        self.0.lock().unwrap().processes
    }
}

impl FakeSteam {
    fn setup_inner(
        &self,
        cancel: &std::sync::atomic::AtomicBool,
        progress: &(dyn Fn(SetupStep, Option<u8>) + Sync),
    ) -> Result<SteamStatus, SteamIssue> {
        progress(SetupStep::Space, None);
        progress(SetupStep::Engine, Some(40));
        while self.0.lock().unwrap().hold {
            if cancel.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let mut w = self.0.lock().unwrap();
        w.saw_cancel = cancel.load(std::sync::atomic::Ordering::SeqCst);
        if w.saw_cancel {
            return Err(SteamIssue::new(IssueKind::Cancelled));
        }
        w.setup_result
            .clone()
            .unwrap_or(Ok(status_of(SteamState::SignedOut)))
    }
}

fn steam_app(steam: &FakeSteam) -> App {
    app(&ready_world()).with_steam(Box::new(steam.clone()))
}

// REQ-STEAM-01: a build without Steam answers "unavailable" and "notMac", and starts nothing
#[test]
fn a_build_without_steam_says_so_and_refuses_every_steam_action() {
    let a = app(&ready_world());
    assert_eq!(a.steam_status().steam, SteamStatus::unavailable());
    assert_eq!(
        a.setup_steam(&|_, _| {}).unwrap_err().kind,
        IssueKind::NotMac
    );
    assert_eq!(a.open_steam().unwrap_err().kind, IssueKind::NotMac);
    assert_eq!(a.remove_steam().unwrap_err().kind, IssueKind::NotMac);
    assert_eq!(a.steam_space(), 0);
    assert!(!a.steam_needs_shutdown());
    a.steam_shutdown();
    a.cancel_steam_setup();
    assert_eq!(a.steam_tick(), None, "nothing to report, ever");
}

// REQ-STEAM-06: one setup at a time; while it runs the state is settingUp and Remove is refused
#[test]
fn one_steam_setup_at_a_time_and_nothing_else_changes_the_setup_meanwhile() {
    let steam = FakeSteam::default();
    steam.0.lock().unwrap().hold = true;
    let a = Arc::new(steam_app(&steam));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let runner = {
        let (a, seen) = (a.clone(), seen.clone());
        std::thread::spawn(move || a.setup_steam(&move |s, p| seen.lock().unwrap().push((s, p))))
    };
    while steam.0.lock().unwrap().setup_calls == 0 {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(a.steam_status().state, SteamState::SettingUp);
    assert_eq!(a.setup_steam(&|_, _| {}).unwrap_err().kind, IssueKind::Busy);
    assert_eq!(a.remove_steam().unwrap_err().kind, IssueKind::Busy);
    assert_eq!(a.open_steam().unwrap_err().kind, IssueKind::Busy);
    steam.0.lock().unwrap().hold = false;
    let done = runner.join().unwrap().unwrap();
    assert_eq!(done.state, SteamState::SignedOut);
    assert_eq!(steam.0.lock().unwrap().setup_calls, 1);
    assert_eq!(steam.0.lock().unwrap().removed, 0);
    assert_eq!(
        seen.lock().unwrap()[..2],
        [(SetupStep::Space, None), (SetupStep::Engine, Some(40))]
    );
    // the claim is given back
    steam.0.lock().unwrap().state = Some(SteamState::Stopped);
    assert_eq!(a.steam_status().state, SteamState::Stopped);
    assert_eq!(a.remove_steam().unwrap(), 2_200_000_000);
}

#[test]
fn stop_setup_reaches_the_running_setup_and_a_later_setup_starts_fresh() {
    let steam = FakeSteam::default();
    steam.0.lock().unwrap().hold = true;
    let a = Arc::new(steam_app(&steam));
    let runner = {
        let a = a.clone();
        std::thread::spawn(move || a.setup_steam(&|_, _| {}))
    };
    while steam.0.lock().unwrap().setup_calls == 0 {
        std::thread::sleep(Duration::from_millis(2));
    }
    a.cancel_steam_setup();
    assert_eq!(
        runner.join().unwrap().unwrap_err().kind,
        IssueKind::Cancelled
    );
    assert!(steam.0.lock().unwrap().saw_cancel);
    // the next setup gets a flag of its own, not the old one
    steam.0.lock().unwrap().hold = false;
    assert!(a.setup_steam(&|_, _| {}).is_ok());
    assert!(!steam.0.lock().unwrap().saw_cancel);
}

// REQ-STEAM-07: a failed setup gives its issue and leaves the claim free for a retry
#[test]
fn a_failed_setup_gives_its_issue_and_can_be_tried_again() {
    let steam = FakeSteam::default();
    steam.0.lock().unwrap().setup_result = Some(Err(SteamIssue::new(
        IssueKind::InstallerUnverified,
    )
    .with_log("/data/logs/steam-setup.log")));
    let a = steam_app(&steam);
    let e = a.setup_steam(&|_, _| {}).unwrap_err();
    assert_eq!(e.kind, IssueKind::InstallerUnverified);
    assert_eq!(e.log.as_deref(), Some("/data/logs/steam-setup.log"));
    steam.0.lock().unwrap().setup_result = None;
    assert_eq!(
        a.setup_steam(&|_, _| {}).unwrap().state,
        SteamState::SignedOut
    );
    assert_eq!(steam.0.lock().unwrap().setup_calls, 2);
}

// REQ-STEAM-14: Open Steam needs a whole setup
#[test]
fn open_steam_needs_a_setup_and_then_asks_the_host() {
    let steam = FakeSteam::default();
    let a = steam_app(&steam);
    for state in [SteamState::NotSetUp, SteamState::Incomplete] {
        steam.0.lock().unwrap().state = Some(state);
        assert_eq!(a.open_steam().unwrap_err().kind, IssueKind::NotSetUp);
    }
    assert_eq!(steam.0.lock().unwrap().opened, 0);
    for state in [SteamState::Stopped, SteamState::SignedOut] {
        steam.0.lock().unwrap().state = Some(state);
        a.open_steam().unwrap();
    }
    assert_eq!(steam.0.lock().unwrap().opened, 2);
    assert_eq!(a.steam_space(), 2_200_000_000);
}

// REQ-STEAM-26: quitting closes Steam only when a process of its prefix runs, and stops a setup
#[test]
fn quitting_closes_steam_and_stops_a_running_setup() {
    let steam = FakeSteam::default();
    let a = Arc::new(steam_app(&steam));
    assert!(!a.steam_needs_shutdown());
    steam.0.lock().unwrap().processes = true;
    assert!(a.steam_needs_shutdown());
    steam.0.lock().unwrap().hold = true;
    let runner = {
        let a = a.clone();
        std::thread::spawn(move || a.setup_steam(&|_, _| {}))
    };
    while steam.0.lock().unwrap().setup_calls == 0 {
        std::thread::sleep(Duration::from_millis(2));
    }
    a.steam_shutdown();
    assert_eq!(
        runner.join().unwrap().unwrap_err().kind,
        IssueKind::Cancelled
    );
    assert_eq!(steam.0.lock().unwrap().shutdowns, 1);
}

// the supervisor (tech design 4.4): an event only when the state changed
#[test]
fn the_supervisor_reports_a_state_only_when_it_changed() {
    let steam = FakeSteam::default();
    let a = steam_app(&steam);
    steam.0.lock().unwrap().state = Some(SteamState::Stopped);
    let told = a.steam_tick().map(|s| s.steam);
    assert_eq!(told, Some(status_of(SteamState::Stopped)));
    assert_eq!(a.steam_tick(), None);
    steam.0.lock().unwrap().state = Some(SteamState::SignedOut);
    let told = a.steam_tick().map(|s| s.steam);
    assert_eq!(told, Some(status_of(SteamState::SignedOut)));
    assert_eq!(a.steam_tick(), None);
}

// Steam alone holds no lock (REQ-STEAM-17): a setup does not take the playing slot
#[test]
fn a_steam_setup_does_not_take_the_one_playing_slot() {
    let steam = FakeSteam::default();
    steam.0.lock().unwrap().hold = true;
    let f = ready_world();
    let a = Arc::new(app(&f).with_steam(Box::new(steam.clone())));
    let runner = {
        let a = a.clone();
        std::thread::spawn(move || a.setup_steam(&|_, _| {}))
    };
    while steam.0.lock().unwrap().setup_calls == 0 {
        std::thread::sleep(Duration::from_millis(2));
    }
    a.add_native_game("Sh", "/bin/sh", vec![]).unwrap();
    // the fake game ends by itself, so the watch below returns
    f.0.lock().unwrap().runner_ends_after_polls = Some(1);
    let running = a.launch_native("sh");
    steam.0.lock().unwrap().hold = false;
    assert!(running.is_ok(), "another game starts while Steam is set up");
    if let Ok(Some(r)) = running {
        a.watch(r, |_| {});
    }
    runner.join().unwrap().unwrap();
}

// TA conformance should-fix 3: quitting lets a running setup let go before Steam is closed
#[test]
fn quitting_waits_for_a_running_setup_to_let_go_before_closing_steam() {
    let steam = FakeSteam::default();
    {
        let mut w = steam.0.lock().unwrap();
        w.hold = true;
        w.let_go_ms = 150;
    }
    let a = Arc::new(steam_app(&steam));
    let runner = {
        let a = a.clone();
        std::thread::spawn(move || a.setup_steam(&|_, _| {}))
    };
    while steam.0.lock().unwrap().setup_calls == 0 {
        std::thread::sleep(Duration::from_millis(2));
    }
    a.steam_shutdown();
    let w = steam.0.lock().unwrap();
    assert_eq!(w.shutdowns, 1);
    assert!(
        !w.shutdown_saw_setup,
        "Steam was closed while the setup still ran"
    );
    drop(w);
    assert_eq!(
        runner.join().unwrap().unwrap_err().kind,
        IssueKind::Cancelled
    );
}

// TA conformance should-fix 1: whether the app has a Steam is known without a process probe
#[test]
fn whether_there_is_a_steam_is_known_without_looking_at_processes() {
    assert!(!app(&ready_world()).has_steam());
    let steam = FakeSteam::default();
    let a = steam_app(&steam);
    assert!(a.has_steam());
    assert_eq!(steam.0.lock().unwrap().status_calls, 0);
}
