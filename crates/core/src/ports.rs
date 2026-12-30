//! Ports: what the use cases need from the outside world. Adapters implement them
//! (`vuretro-library::adapters` for disk and processes); tests use fakes.

use crate::model::{
    BiosStatus, CoreOptionDef, GameEntry, GameMeta, ImportedBios, ImportedRom, MachineInfo,
    Settings, SlotInfo,
};
use crate::protocol::Event;
use crate::registry::System;
use crate::steam_opening::{Started, WindowAsk, WindowLook, WindowThere};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use vuretro_controls::{macros::MacroConfig, ControlsConfig};
use vuretro_settings::scoped::Overrides;
use vuretro_settings::GameSettings;

/// Persistence of the app's own data.
pub trait Store: Send + Sync {
    fn load_settings(&self) -> Settings;
    fn save_settings(&self, settings: &Settings);
    fn load_meta(&self) -> HashMap<String, GameMeta>;
    fn save_meta(&self, meta: &HashMap<String, GameMeta>);

    /// Key bindings and devices. Missing or broken files give the defaults.
    fn load_controls(&self) -> ControlsConfig;
    fn save_controls(&self, controls: &ControlsConfig) -> Result<(), String>;
    fn load_macros(&self) -> MacroConfig;
    fn save_macros(&self, macros: &MacroConfig) -> Result<(), String>;
    /// Per-system and per-game choices layered over the general settings.
    fn load_overrides(&self) -> Overrides;
    fn save_overrides(&self, overrides: &Overrides) -> Result<(), String>;
    /// Key bindings of one system, if it has its own.
    fn load_system_controls(&self, system: &str) -> Option<ControlsConfig>;
    fn save_system_controls(&self, system: &str, controls: &ControlsConfig) -> Result<(), String>;
    /// Key bindings of one game, if it has its own.
    fn load_game_controls(&self, rom: &Path) -> Option<ControlsConfig>;
    fn save_game_controls(&self, rom: &Path, controls: &ControlsConfig) -> Result<(), String>;
    fn remove_game_controls(&self, rom: &Path) -> Result<(), String>;
    /// Go back to the general key bindings for this system.
    fn remove_system_controls(&self, system: &str) -> Result<(), String>;
    /// Window size, sound and the like, shared with the runner.
    fn load_game_settings(&self) -> GameSettings;
    fn save_game_settings(&self, settings: &GameSettings) -> Result<(), String>;

    /// The save slots of a game that hold a save, in slot order.
    fn list_slots(&self, rom: &Path) -> Vec<SlotInfo>;
    fn read_slot_thumb(&self, rom: &Path, slot: u8) -> Option<Vec<u8>>;

    /// Keep downloaded cover art for a game (it wins over the screenshot preview).
    fn save_art(&self, rom: &Path, png: &[u8]) -> Result<(), String>;
    fn art_exists(&self, rom: &Path) -> bool;
    /// Use an image file the user chose as the game's cover (PNG or JPEG, validated).
    fn import_art(&self, rom: &Path, src: &Path) -> Result<(), String>;
    /// Forget downloaded or chosen cover art.
    fn remove_art(&self, rom: &Path);
    /// Bytes of a game's preview image, if it has one.
    fn read_cover(&self, rom: &Path) -> Option<Vec<u8>>;
    fn cover_exists(&self, rom: &Path) -> bool;
    /// Forget every picture kept for a game: its preview, its art and its program's icon.
    fn remove_cover(&self, rom: &Path);
    /// Delete the temporary files of a preview run.
    fn clear_cover_scratch(&self);
    /// Delete every screenshot preview (downloaded or chosen cover art is kept); returns how
    /// many were removed.
    fn remove_all_previews(&self) -> usize;
    /// The cheat file text of a game (empty if none).
    fn load_cheats(&self, rom: &Path) -> String;
    fn save_cheats(&self, rom: &Path, text: &str) -> Result<(), String>;
    /// Option overrides saved for a core (`key = value` file shared with the runner).
    fn load_core_options(&self, stem: &str) -> BTreeMap<String, String>;
    fn save_core_options(
        &self,
        stem: &str,
        options: &BTreeMap<String, String>,
    ) -> Result<(), String>;
    /// Make the little file the fake core plays, and return its path.
    fn ensure_demo_rom(&self) -> Result<PathBuf, String>;
}

/// The game collection and BIOS files on disk.
pub trait Catalog: Send + Sync {
    /// Games found under `dir` (empty if it does not exist).
    fn scan(&self, dir: &Path) -> Vec<GameEntry>;
    fn bios_status(&self, system: &'static System) -> Vec<BiosStatus>;
    fn import_bios(&self, src: &Path) -> Result<ImportedBios, String>;
    fn is_folder(&self, path: &Path) -> bool;
    /// BIOS files of known systems found in a folder (subfolders included), so an import of a
    /// whole collection can install them too.
    fn find_bios(&self, dir: &Path) -> Vec<PathBuf>;
    /// Copy one ROM into the app's library. `system` settles ambiguous archives.
    fn import_rom(&self, src: &Path, system: Option<&str>) -> Result<ImportedRom, String>;
    /// Copy every recognised ROM of a folder into the library.
    fn import_folder(&self, dir: &Path) -> Vec<(PathBuf, Result<ImportedRom, String>)>;
    /// Apply an IPS, UPS or BPS patch to a game and add the patched copy to the library.
    /// The original file is never changed.
    fn apply_patch(&self, rom: &Path, patch: &Path) -> Result<ImportedRom, String>;
    /// Official name of a ROM according to the user's DAT files, if they know it.
    fn identify(&self, path: &Path) -> Option<String>;
    /// Add a DAT file; returns how many dumps it lists.
    fn import_dat(&self, src: &Path) -> Result<usize, String>;
    /// Dumps known from the DAT files added so far.
    fn dat_entries(&self) -> usize;
    /// Delete a ROM from the library (never anything outside it).
    fn remove_rom(&self, path: &Path) -> Result<(), String>;
}

/// Finds the executables and cores the app needs.
pub trait Locator: Send + Sync {
    fn runner(&self) -> Option<PathBuf>;
    fn core(&self, stem: &str) -> Option<PathBuf>;
    /// The fake core used for the demo.
    fn test_core(&self) -> Option<PathBuf>;
}

/// Everything needed to start one game.
#[derive(Debug, Clone)]
pub struct LaunchSpec {
    pub runner: PathBuf,
    pub core: PathBuf,
    pub rom: PathBuf,
    pub system_dir: PathBuf,
    /// Save slot to load as the game starts.
    pub load_slot: Option<u8>,
    /// Id of the system, so the runner applies that system's settings and key bindings.
    pub system: String,
}

/// A program of its own to start (see [`crate::model::NativeGame`]).
#[derive(Debug, Clone)]
pub struct NativeSpec {
    pub exe: PathBuf,
    pub args: Vec<String>,
    /// The folder to start it in; the folder of the program when `None`.
    pub cwd: Option<PathBuf>,
    pub env: Vec<(String, String)>,
    /// A command (program and arguments, run with the same environment) that ends what the
    /// program started besides itself, for when the game is stopped from the app: Wine keeps a
    /// server running for the game.
    pub stop: Option<Vec<String>>,
    /// The window of the program is made as big as the screen allows (like a double click on its
    /// title bar) once it is open: for a game that takes the size of the whole display for its
    /// window. The app does it, for it is the app that has the permission to.
    pub zoom: bool,
    /// With `zoom`: a window that fits is put in the middle of its display (WIN-41).
    pub centre: bool,
}

/// A request to make a preview image without opening a window.
#[derive(Debug, Clone)]
pub struct CoverJob {
    /// The game's key (its path), echoed back to the UI.
    pub key: String,
    pub runner: PathBuf,
    pub core: PathBuf,
    pub rom: PathBuf,
    pub system_dir: PathBuf,
    pub scratch_dir: PathBuf,
    pub out: PathBuf,
}

/// How a game process ended.
#[derive(Debug, Clone, PartialEq)]
pub struct Exit {
    pub success: bool,
    /// The exit code, `None` when it ended by a signal (on Unix the app's own stop is a SIGKILL)
    /// or is not known. Read from the status, never from its text: a game's own code 9 is not the
    /// app's kill.
    pub code: Option<i32>,
    /// What to tell the user when it failed (the tail of the runner's log).
    pub detail: String,
}

/// A running game.
pub trait GameProcess: Send {
    /// `Some` once the process has ended.
    fn poll(&mut self) -> Result<Option<Exit>, String>;
    /// Block until it ends. Whatever it reported is available from `events` afterwards.
    fn wait(&mut self);
    /// End the game (the user asked to stop it). A console game is asked to close and may take a
    /// moment to save: `poll` says when it is gone, and ends one that does not answer. A process
    /// that cannot be stopped ignores it.
    fn stop(&mut self) {}
    /// What the game has reported since the last call (see [`crate::protocol`]), oldest first.
    /// A process that reports nothing gives an empty list.
    fn events(&mut self) -> Vec<Event> {
        Vec::new()
    }
    /// How long the game itself ran, when the process knows better than the time since it was
    /// started (a Steam game is followed by its own processes, found every few seconds:
    /// STEAM-1, ADR-010). `None`: the time since the start is used.
    fn ran_for(&self) -> Option<std::time::Duration> {
        None
    }
}

/// Starts runner processes.
pub trait Launcher: Send + Sync {
    fn spawn(&self, spec: &LaunchSpec) -> Result<Box<dyn GameProcess>, String>;
    /// Start a program of its own, with no runner and no core.
    fn spawn_native(&self, _spec: &NativeSpec) -> Result<Box<dyn GameProcess>, String> {
        Err("this build cannot start native games".into())
    }
    /// Run a game headless and keep its best frame. True when the image exists afterwards.
    fn capture_cover(&self, job: &CoverJob) -> bool;
    /// Ask a core which options it offers. Some cores announce most of them only once a game
    /// is loaded, so a sample `rom` of the core's system can be given.
    fn list_core_options(
        &self,
        runner: &Path,
        core: &Path,
        rom: Option<&Path>,
    ) -> Result<Vec<CoreOptionDef>, String>;
}

fn archive_unavailable() -> crate::pcprofile::ArchiveIssue {
    crate::pcprofile::ArchiveIssue::Io {
        detail: "this build cannot install Windows games".into(),
    }
}

/// The icon inside the program of a Windows game, kept for its tile (the program is only read).
pub trait PcArt: Send + Sync {
    /// What is kept for a game, without reading its program: `None` nothing is known yet,
    /// `Some(None)` the game has no usable icon, `Some(Some(png))` its icon.
    fn kept(&self, entry: &Path) -> Option<Option<Vec<u8>>>;
    /// The icon of a game, read from its program when nothing valid is kept (slow: disk).
    /// `None`: no usable icon.
    fn make(&self, entry: &Path) -> Option<Vec<u8>>;
}

/// Sets up a native game on this computer from its source (the Road Rash port): the tools it
/// needs, and the build. Everything slow reports what it is doing through `log`.
pub trait NativeInstaller: Send + Sync {
    /// The tools the build needs that this computer lacks (empty when it is ready).
    fn missing_tools(&self) -> Vec<String>;
    /// Install the missing tools, as far as this computer allows.
    fn install_tools(&self, log: &dyn Fn(&str)) -> Result<(), String>;
    /// Fetch the source, build it and import the game's data from `disc` (a disc image or the
    /// folder it was unpacked to). Afterwards the game is under `<data dir>/native/road-rash`
    /// with a `game.json`.
    fn install_road_rash(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<(), String>;
    /// Whether the runtime for Windows games (Wine) is on this computer.
    fn pc_ready(&self) -> bool;
    /// Fetch the runtime for Windows games. `log` gets progress lines, `  40%` among them.
    fn install_pc_runtime(&self, log: &dyn Fn(&str)) -> Result<(), String>;
    /// Make a Windows game from a disc image ready to start (the first time: an environment
    /// for it and its files from the disc; later: nothing to do) and say how to start it.
    fn prepare_pc_game(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<NativeSpec, String>;
    /// Try the base Windows components of a game again, now: the ones that failed, only those.
    /// `Ok(true)` when something was retried (also when it failed again: that is recorded),
    /// `Ok(false)` when nothing had failed. Slow: run it on a thread.
    fn retry_pc_base(&self, _disc: &Path, _log: &dyn Fn(&str)) -> Result<bool, String> {
        Err("this build cannot retry the Windows components".into())
    }
    /// The base Windows components of a game that failed (read from what the game remembers).
    fn pc_base_status(&self, _disc: &Path) -> crate::pcprofile::PcBaseStatus {
        crate::pcprofile::PcBaseStatus::default()
    }
    /// Whether Windows games see gamepads as raw HID devices (Wine's own way) instead of through
    /// SDL as Xbox-style pads; used by the next `prepare_pc_game`.
    fn set_pc_raw_gamepads(&self, _raw: bool) {}
    /// Run the installer of a Windows game's disc (the user follows it in its window) and make the
    /// program that it leaves the one that Play starts. Gives the name of that program.
    fn run_pc_installer(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<String, String>;
    /// Open a tool of Wine (`registry`, `config`, `console`, `tasks`) in the Windows of a game
    /// that was set up already, to look into it or change it. It opens in a window of its own.
    fn run_pc_tool(&self, _disc: &Path, _tool: &str) -> Result<(), String> {
        Err("this build has no tools for Windows games".into())
    }
    /// The drives of a Windows game besides `C:` that lead to a folder, as lower-case letters.
    fn pc_drives(&self, _disc: &Path) -> Vec<String> {
        Vec::new()
    }
    /// A folder of a Windows game that shows what is in it, when it exists: `c-drive`, `game`,
    /// `data` or `drive:<letter>`.
    fn pc_folder(&self, _disc: &Path, _which: &str) -> Option<std::path::PathBuf> {
        None
    }
    /// What the person chose for a Windows game, if they chose anything.
    fn pc_profile(&self, _disc: &Path) -> Option<crate::pcprofile::PcProfile> {
        None
    }
    /// Keep what the person chose for a Windows game (the next start of the game applies it).
    fn set_pc_profile(
        &self,
        _disc: &Path,
        _profile: &crate::pcprofile::PcProfile,
    ) -> Result<(), String> {
        Err("this build cannot keep settings of Windows games".into())
    }
    /// Look at an installer (a file, never run for this): its kind, and whether it can be run
    /// without questions.
    fn inspect_pc_installer(
        &self,
        _file: &Path,
    ) -> Result<crate::pcprofile::PcInstallerInfo, String> {
        Err("this build cannot install Windows games".into())
    }
    /// Install a Windows game from its installer into a Windows of its own, set it up as the
    /// profile says, and put a file for it in `entry_dir` (the folder of the library for Windows
    /// games). The first time this takes minutes.
    fn install_pc_game(
        &self,
        _file: &Path,
        _profile: &crate::pcprofile::PcProfile,
        _entry_dir: &Path,
        _log: &dyn Fn(&str),
    ) -> Result<crate::pcprofile::PcInstalled, String> {
        Err("this build cannot install Windows games".into())
    }
    /// End the installer that runs for the game named `name` (what the wizard was given).
    fn cancel_pc_install(&self, _name: &str) {}
    /// WIZ-ARCHIVE: read the list of an archive (nothing is unpacked or written) and say what
    /// unpacking it would take.
    fn inspect_pc_archive(
        &self,
        _file: &Path,
    ) -> Result<crate::pcprofile::ArchivePlan, crate::pcprofile::ArchiveIssue> {
        Err(archive_unavailable())
    }
    /// WIZ-ARCHIVE: unpack an archive into a staging folder and decide what it holds. Long.
    /// `cancel` is looked at while it works; `progress` gets the reports (the caller limits
    /// how often they go on). The staging stays until `install_pc_archive` or
    /// `discard_pc_archive`; after the outcome `ask` it waits for `resolve_pc_archive`.
    fn unpack_pc_archive(
        &self,
        _file: &Path,
        _name: &str,
        _cancel: &std::sync::atomic::AtomicBool,
        _progress: &(dyn Fn(&crate::pcprofile::ArchiveProgress) + Sync),
    ) -> Result<crate::pcprofile::ArchiveOutcome, crate::pcprofile::ArchiveIssue> {
        Err(archive_unavailable())
    }
    /// WIZ-ARCHIVE: answer the question of `job` with `choice`, the `rel` of one of its rows
    /// (compared with them, never used as a path). The answer is never `ask`. Short.
    fn resolve_pc_archive(
        &self,
        _job: &str,
        _choice: &str,
    ) -> Result<crate::pcprofile::ArchiveOutcome, crate::pcprofile::ArchiveIssue> {
        Err(archive_unavailable())
    }
    /// WIZ-ARCHIVE: once at start-up, in the background: take the staging lock and remove what a
    /// dead app left (REQ-WIZA-43). Never shows anything.
    fn start_up(&self) {}
    /// WIZ-ARCHIVE: remove the staging of a job that will not be installed (idempotent).
    fn discard_pc_archive(&self, _job: &str) {}
    /// WIZ-ARCHIVE: install from the staging of `job` (`pick` is the `rel` of the outcome) like
    /// `install_pc_game`; the staging is removed when this ends, whatever the result.
    fn install_pc_archive(
        &self,
        _job: &str,
        _pick: &str,
        _profile: &crate::pcprofile::PcProfile,
        _entry_dir: &Path,
        _log: &dyn Fn(&str),
    ) -> Result<crate::pcprofile::PcInstalled, crate::pcprofile::PcInstallError> {
        Err(archive_unavailable().into())
    }
    /// The archive formats the wizard may offer (empty: none yet).
    fn pc_archive_formats(&self) -> Vec<String> {
        Vec::new()
    }
    /// Delete what a Windows game keeps (its Windows and its files, however it was added); the file of the
    /// library is the caller's.
    fn remove_pc_game(&self, _entry: &Path) -> Result<(), String> {
        Ok(())
    }
    /// The programs that can be started for a Windows game (the likeliest first).
    fn pc_programs(&self, _disc: &Path) -> Vec<crate::pcprofile::PcProgram> {
        Vec::new()
    }
    /// The Windows path of a program that is a file of a Windows game (a file the person picked).
    fn pc_program_from_file(&self, _disc: &Path, _file: &Path) -> Result<String, String> {
        Err("this build cannot choose the program of a Windows game".into())
    }
    /// The Wine builds that can run a game.
    fn pc_engines(&self) -> Vec<crate::pcprofile::PcEngine> {
        Vec::new()
    }
    /// Add the Wine in a folder as an engine.
    fn add_pc_engine(&self, _folder: &Path) -> Result<crate::pcprofile::PcEngine, String> {
        Err("this build cannot add engines".into())
    }
    /// Import Apple's Game Porting Toolkit (D3DMetal) from the person's own `.dmg` or folder.
    fn import_gptk(&self, _source: &Path) -> Result<String, String> {
        Err("this build cannot import the Game Porting Toolkit".into())
    }
    /// Look for the Game Porting Toolkit where people keep it (Downloads, a mounted image) and
    /// import it. `Ok(None)`: imported already, or not found.
    fn auto_import_gptk(&self) -> Result<Option<String>, String> {
        Ok(None)
    }
    /// Take an engine that was added away.
    fn remove_pc_engine(&self, _id: &str) -> Result<(), String> {
        Err("this build cannot remove engines".into())
    }
    /// What the app keeps on the disk, with the biggest first. `library_pc` is the files of the
    /// Windows games of the library (their folders are told from the ones left behind by a game
    /// that was removed); `None` when the library cannot be read completely: then nothing is
    /// said to be left behind.
    fn storage_report(&self, _library_pc: Option<&[PathBuf]>) -> crate::storage::StorageReport {
        crate::storage::StorageReport::default()
    }
    /// Clean one of the things the report says can be (it is made again when needed); the room it
    /// gave back. `library_pc` as for `storage_report`.
    fn clean_storage(&self, _name: &str, _library_pc: Option<&[PathBuf]>) -> Result<u64, String> {
        Err("this build cannot clean the disk".into())
    }
}

/// Measures the computer the app runs on.
pub trait Machine: Send + Sync {
    fn info(&self) -> MachineInfo;
}

/// What to look up.
pub struct ArtQuery<'a> {
    /// Official game name (from a DAT file).
    pub name: &'a str,
    /// libretro-thumbnails folder of the system (empty: unknown).
    pub thumbnails: &'a str,
    /// ScreenScraper system id (0: unknown).
    pub screenscraper_id: u32,
    /// The user's ScreenScraper login, if they gave one.
    pub login: Option<(&'a str, &'a str)>,
}

/// A place cover art can be downloaded from.
pub trait ArtSource: Send + Sync {
    fn id(&self) -> &'static str;
    /// Box art (PNG or JPEG bytes); `Ok(None)` when this source has none or cannot be asked.
    fn boxart(&self, q: &ArtQuery) -> Result<Option<Vec<u8>>, String>;
}

/// Downloads cores into the app's own cores folder.
pub trait CoreInstaller: Send + Sync {
    /// Fetch and unpack core `stem` (e.g. `snes9x_libretro`). `progress` gets 0..=100.
    /// Returns the path of the installed file.
    fn install(&self, stem: &str, progress: &dyn Fn(u8)) -> Result<PathBuf, String>;
    /// Whether a newer build of the installed core `stem` is on offer. `Ok(false)` when it is
    /// not installed or the source cannot tell; an error when the source cannot be reached.
    fn update_available(&self, _stem: &str) -> Result<bool, String> {
        Ok(false)
    }
}

/// Backup files and exports written to a place the user chose.
pub trait Archive: Send + Sync {
    /// Zip the given data-folder entries into `dest`; what cannot be read is left out and told. A
    /// backup that lacks something never replaces a file: the summary has the name that was used.
    /// `cards`: also the shared memory cards.
    fn create_backup(
        &self,
        dest: &Path,
        includes: &[&str],
        cards: bool,
        app_version: &str,
        created: u64,
    ) -> Result<crate::backup::BackupSummary, String>;
    /// Read a backup's manifest, and what it says is missing, without restoring anything.
    fn inspect_backup(&self, src: &Path) -> Result<crate::backup::BackupContents, String>;
    /// Write the backup's files into the data folder (only safe, allowed entries). `safety`: the
    /// copy of what is there now, made for this restore alone; when the restore would replace
    /// something that it does not hold, nothing is restored and the copy is removed. A memory card
    /// that it does not hold is put aside first, or that card alone is not restored.
    fn restore_backup(
        &self,
        src: &Path,
        safety: &Path,
    ) -> Result<crate::backup::BackupSummary, crate::backup::RestoreFailed>;
    fn write_text(&self, dest: &Path, text: &str) -> Result<(), String>;
}

fn no_steam() -> crate::steam::SteamIssue {
    crate::steam::SteamIssue::new(crate::steam::IssueKind::NotMac)
}

/// Steam, the Windows client under Wine, in one shared setup (STEAM-1, ADR-008). Every method has
/// a body that says "this build has no Steam", so a build without it (not macOS) plugs nothing in.
/// State comes from a look at the processes of the Steam prefix, never from a credential file.
pub trait SteamHost: Send + Sync {
    /// One look at the setup and its processes; no Wine process is started.
    fn status(&self) -> crate::steam::SteamStatus {
        crate::steam::SteamStatus::unavailable()
    }
    /// Set Steam up, or finish a setup that stopped (long). `cancel` is looked at between steps;
    /// `progress` gets each step as it starts and the downloads' percentages.
    fn setup(
        &self,
        _cancel: &std::sync::atomic::AtomicBool,
        _progress: &(dyn Fn(crate::steam::SetupStep, Option<u8>) + Sync),
    ) -> Result<crate::steam::SteamStatus, crate::steam::SteamIssue> {
        Err(no_steam())
    }
    /// Start Steam with its window, or ask the running one to show it.
    fn open(&self) -> Result<(), crate::steam::SteamIssue> {
        Err(no_steam())
    }
    /// The bytes the setup takes, games included (slow: walks the folder).
    fn space(&self) -> u64 {
        0
    }
    /// Close Steam and delete the whole setup; the bytes given back.
    fn remove(&self) -> Result<u64, crate::steam::SteamIssue> {
        Err(no_steam())
    }
    /// Close Steam cleanly (its own shutdown first, then the prefix's server), bounded.
    fn shutdown(&self) {}
    /// Whether any process of the Steam prefix runs (the quit hook then shuts it down).
    fn has_processes(&self) -> bool {
        false
    }
    /// The installed games, read from Steam's manifests (cheap; slice 2): not-games and first
    /// downloads left out.
    fn games(&self) -> Vec<crate::steam_library::SteamGame> {
        Vec::new()
    }
    /// The newest modification time (unix seconds) and the count of the manifests, to tell
    /// when they changed; `None` when there is no Steam setup.
    fn games_stamp(&self) -> Option<(u64, usize)> {
        None
    }
    /// Ask Steam to uninstall a game (`steam://uninstall/<appid>`, starting Steam if needed;
    /// Steam asks the person). Deletes nothing itself.
    fn uninstall(&self, _app_id: u32) -> Result<(), crate::steam::SteamIssue> {
        Err(no_steam())
    }
    /// Whether someone is signed in to the running Steam (slice 3: the bounded `ActiveUser`
    /// check, compared with 0 in the adapter; the value never leaves it); `None` when it cannot
    /// be told.
    fn signed_in(&self) -> Option<bool> {
        None
    }
    /// Play `game` (slice 3, TD 6.2): wait for Steam (starting it if needed), hand the game to it
    /// and give the game's own process. `stop` cancels the waits; `log` gets the lines L1-L3.
    /// The use case has checked the game against `games()` already.
    fn launch(
        &self,
        _game: &crate::steam_library::SteamGame,
        _stop: &std::sync::atomic::AtomicBool,
        _log: &dyn Fn(&str),
    ) -> Result<Box<dyn GameProcess>, crate::steam::SteamIssue> {
        Err(no_steam())
    }
    // ---- STEAM-STARTING-1 and DEF-034 slice B (tech design section 6, ADR-013). The bodies below
    // serve a host that does not tell more: no notice, and a window that cannot be told.

    /// `open`, telling what it did.
    fn open_started(&self) -> Result<Started, crate::steam::SteamIssue> {
        self.open().map(|()| Started::HANDED_OVER)
    }
    /// `uninstall`, telling what it did.
    fn uninstall_started(&self, app_id: u32) -> Result<Started, crate::steam::SteamIssue> {
        self.uninstall(app_id).map(|()| Started::HANDED_OVER)
    }
    /// `launch`, telling `started` as soon as it has started Steam for the game (the launch may
    /// still fail or be stopped after that).
    fn launch_started(
        &self,
        game: &crate::steam_library::SteamGame,
        stop: &std::sync::atomic::AtomicBool,
        log: &dyn Fn(&str),
        _started: &dyn Fn(Started),
    ) -> Result<Box<dyn GameProcess>, crate::steam::SteamIssue> {
        self.launch(game, stop, log)
    }
    /// One look for Steam's window and its processes, twice a second during an opening. Never a
    /// title or a picture.
    fn window_look(&self, _ask: &WindowAsk) -> WindowLook {
        WindowLook {
            there: WindowThere::CannotTell,
            helper: false,
            odd: false,
            update: false,
            steam: self.steam_there(),
            server: self.has_processes(),
        }
    }
    /// Whether the `steam.exe` seen last still runs (one call on its PID and start time); `false`
    /// also when none is known: `steam_there` is asked then.
    fn steam_alive(&self) -> bool {
        false
    }
    /// Whether `steam.exe` or the app's own child runs (a look at the processes).
    fn steam_there(&self) -> bool {
        use crate::steam::SteamState::*;
        matches!(self.status().state, Starting | SignedOut | Ready | Stopping)
    }
    /// The log a failed opening points at, when there is one.
    fn log_path(&self) -> Option<String> {
        None
    }
}
