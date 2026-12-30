//! Use cases of the app. `App` owns the in-memory state and talks to the outside world
//! only through the ports in `ports`, so everything here runs in tests with fakes.

use crate::backup::{
    self, BackupContents, BackupError, BackupErrorCode, BackupOptions, BackupSummary,
};
use crate::detect;
use crate::model::{
    assess, CoreChoice, CoreOptionView, MachineInfo, NativeGame, NativeGameView, ScopedControls,
    ScopedSettings, SlotInfo,
};
use crate::model::{
    game_views, CompiledMove, GameMeta, Outcome, Overview, PlayingView, Settings, SystemView,
};
use crate::paths::Paths;
use crate::pcprofile::{
    ArchiveIssue, ArchiveOutcome, ArchivePlan, ArchiveProgress, PcEngine, PcInstallError,
    PcInstalled, PcInstallerInfo, PcOptions, PcProfile, PcProgram,
};
use crate::ports::{
    Archive, ArtQuery, ArtSource, Catalog, CoreInstaller, CoverJob, GameProcess, LaunchSpec,
    Launcher, Locator, Machine, NativeInstaller, NativeSpec, PcArt, Store,
};
use crate::protocol::Event;
use crate::quickexit;
use crate::registry::{systems, System};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use vuretro_controls::{macros::MacroConfig, ControlsConfig};
use vuretro_settings::core_options::is_storable;
use vuretro_settings::GameSettings;

mod steam;
mod steam_library;

/// How long a freshly started game is watched for an immediate failure.
const LAUNCH_GRACE: Duration = Duration::from_millis(1500);
/// Whether the runner can draw 3D (GPU) systems. Switch on when it can.
const HARDWARE_RENDERER: bool = false;
/// A native program says nothing when it is up, so it is only given this long to fail early.
const NATIVE_GRACE: Duration = Duration::from_millis(600);
const LAUNCH_POLL: Duration = Duration::from_millis(50);
/// How often a running game is asked what it reports.
const WATCH_POLL: Duration = Duration::from_millis(100);

/// The longest name a game can be given, in characters.
pub const MAX_GAME_NAME: usize = 120;

/// A name as it is kept: line breaks, tabs and other control characters become spaces, and
/// runs of white space become one.
fn tidy_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn archive_unavailable() -> ArchiveIssue {
    ArchiveIssue::Io {
        detail: "this build cannot install Windows games".into(),
    }
}

// Playing a Steam game (STEAM-1 slice 3): `play_steam_game` and its host.
mod steam_play;

/// What setting a game up says when it is being set up already (by an earlier press of Play).
pub const PC_BUSY: &str = "this game is already being set up: wait for it to finish";

/// What the claim of a set-up for Play starts with; the path of the game follows. Trying the
/// components again and the installer of a disc do not make it.
const PLAY_CLAIM: &str = "play:";

/// What the claim of a backup or a restore starts with; which of the two follows.
const DATA_CLAIM: &str = "data:";

/// Work on the person's data that no game may run beside (REQ-BACKUP-07).
#[derive(Clone, Copy)]
enum DataWork {
    Backup,
    Restore,
}

impl DataWork {
    /// The one that works now, if one does.
    fn of(claims: &HashSet<String>) -> Option<DataWork> {
        let name = claims.iter().find_map(|k| k.strip_prefix(DATA_CLAIM))?;
        [DataWork::Backup, DataWork::Restore]
            .into_iter()
            .find(|w| w.name() == name)
    }

    fn name(self) -> &'static str {
        match self {
            DataWork::Backup => "backup",
            DataWork::Restore => "restore",
        }
    }

    /// Why Play does nothing now (screen spec of BACKUP-SYSTEM-1, T8).
    fn no_play(self) -> String {
        format!("Wait until the {} is done, then play.", self.name())
    }

    /// The same for the page of core options.
    fn no_options(self) -> String {
        let name = self.name();
        format!("Wait until the {name} is done, then open this page again.")
    }

    /// Why this work does not begin during a game (T7).
    fn after_game(self, game: Option<String>) -> BackupError {
        let then = match self {
            DataWork::Backup => "back up",
            DataWork::Restore => "restore",
        };
        let title = game.as_deref().unwrap_or("the game");
        BackupError {
            code: BackupErrorCode::GameOpen,
            text: format!("Close {title} first, then {then}."),
            game,
            cards_kept: Vec::new(),
            left_out: Vec::new(),
        }
    }

    /// Why no other backup or restore begins during one (T14).
    fn working() -> BackupError {
        BackupError {
            code: BackupErrorCode::Working,
            game: None,
            text: "A backup or a restore is still running. Wait until it is done, then try again."
                .into(),
            cards_kept: Vec::new(),
            left_out: Vec::new(),
        }
    }
}

/// A claim on something that only one thing at a time may do (setting a game up, getting a
/// core): given back when it is dropped, however the work ended.
struct Busy<'a> {
    set: &'a Mutex<HashSet<String>>,
    key: String,
}

impl<'a> Busy<'a> {
    fn claim(set: &'a Mutex<HashSet<String>>, key: &str) -> Option<Busy<'a>> {
        Busy::claim_in(set, &mut set.lock().unwrap(), key)
    }

    /// The same for a caller that holds the lock of `set`, because it looked at other claims
    /// first. The claim must not be dropped while that lock is held.
    fn claim_in(
        set: &'a Mutex<HashSet<String>>,
        held: &mut HashSet<String>,
        key: &str,
    ) -> Option<Busy<'a>> {
        let key = key.to_string();
        // made only when it is new: a claim that is made and dropped takes away the other one
        held.insert(key.clone()).then(|| Busy { set, key })
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        // a panic elsewhere may have poisoned the lock: the claim is still given back
        self.set
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.key);
    }
}

/// The path of the game that Play is setting up, if one is.
fn set_up_path(claims: &HashSet<String>) -> Option<&str> {
    claims.iter().find_map(|k| k.strip_prefix(PLAY_CLAIM))
}

/// The title of a game that is known by its file.
fn title_of(path: &str) -> Option<String> {
    let name = Path::new(path).file_stem()?;
    Some(name.to_string_lossy().into_owned())
}

/// The cancel flag of the archive job that runs, given back when the job ends, also when it
/// panics (a dead job is not running, and its flag must not reach the next one).
struct CancelSlot<'a>(&'a Mutex<Option<Arc<AtomicBool>>>);

impl<'a> CancelSlot<'a> {
    fn fill(slot: &'a Mutex<Option<Arc<AtomicBool>>>, flag: Arc<AtomicBool>) -> CancelSlot<'a> {
        *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(flag);
        CancelSlot(slot)
    }
}

impl Drop for CancelSlot<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// A game that is running; hand it back to [`App::wait_for_exit`] on a thread.
pub struct Running {
    process: Box<dyn GameProcess>,
    track: Option<String>,
    started: Instant,
    /// What the runner has said about how long the game was played.
    played_secs: Option<u64>,
    /// Reports that came in while the start was being watched, for `watch` to hand over.
    pending: Vec<Event>,
    /// The window of the game is to be made as big as the screen allows (see `NativeSpec::zoom`).
    zoom: bool,
    /// A window that fits is put in the middle of its display (see `NativeSpec::centre`).
    centre: bool,
    /// The folder a Windows game was started from (`None` for every other kind of game): where a
    /// quick exit's cause is looked for (PC-QUICKEXIT-1).
    program_dir: Option<PathBuf>,
    /// The Wine prefix a Windows game of the library was started in (`None` for every other kind of
    /// game): only a window of this prefix is the game's (RAISE-WRONG-WINE-1).
    wine_prefix: Option<PathBuf>,
    /// What the last preparation of a Windows game said (none for every other kind of game). What
    /// a line means is for the caller to know (ADR-017).
    setup_lines: Vec<String>,
}

/// How a watched game ended, for the page (`game-exited`, ADR-007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ended {
    /// A Windows game that closed by itself right after it started, and why; `None` otherwise.
    pub quick_exit: Option<quickexit::QuickExit>,
}

impl Running {
    /// Whether the window of the game is to be made as big as the screen allows once it is open.
    pub fn zoom(&self) -> bool {
        self.zoom
    }

    /// Whether a window of the game that fits is to be put in the middle of its display.
    pub fn centre(&self) -> bool {
        self.centre
    }

    /// The Wine prefix of a Windows game started from the library; `None` for every other game.
    pub fn wine_prefix(&self) -> Option<&Path> {
        self.wine_prefix.as_deref()
    }

    /// The lines of the preparation this game was started with: the last one, just before the start.
    pub fn setup_lines(&self) -> &[String] {
        &self.setup_lines
    }

    /// Take in what the runner reported.
    fn note(&mut self, event: &Event) {
        if let Event::Progress { played_secs } | Event::Exit { played_secs } = event {
            self.played_secs = Some(*played_secs);
        }
    }
}

/// Previews waiting to be made, and whether a worker is making them.
#[derive(Default)]
struct CoverQueue {
    pending: std::collections::VecDeque<CoverJob>,
    running: bool,
}

/// Windows games whose tile icon is waiting to be read, and whether a worker is reading them.
#[derive(Default)]
struct IconQueue {
    pending: std::collections::VecDeque<String>,
    running: bool,
}

/// A native game's program must be a file the system can run (not a disc image or a folder).
fn check_program(exe: &str) -> Result<(), String> {
    let path = Path::new(exe);
    if !path.is_file() {
        return Err(format!("{exe} is not there (or is not a file)"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = path
            .metadata()
            .map_err(|e| e.to_string())?
            .permissions()
            .mode();
        if mode & 0o111 == 0 {
            return Err(format!(
                "{exe} is not a program (it cannot be run). Choose the game's program, not its data or disc image."
            ));
        }
    }
    Ok(())
}

/// Programs in a game's folder the user chose, so they need not find the file themselves. A
/// `game.json` settles it. Otherwise every file the system can run, in the folder or one
/// level down (a build folder), except libraries and scripts of the system; the one named
/// like the folder comes first.
fn programs_in(dir: &Path) -> Vec<NativeGame> {
    if let Some(game) = read_native_manifest(dir) {
        return vec![game];
    }
    let folder = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut files = Vec::new();
    let look = |d: &Path, files: &mut Vec<PathBuf>| {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            files.push(e.path());
        }
    };
    look(dir, &mut files);
    let subdirs: Vec<PathBuf> = files.iter().filter(|p| p.is_dir()).cloned().collect();
    for d in subdirs {
        look(&d, &mut files);
    }
    let skip = [
        "dylib", "so", "a", "dll", "o", "txt", "md", "json", "py", "sh", "bat", "ps1",
    ];
    let mut found: Vec<NativeGame> = files
        .into_iter()
        .filter(|p| p.is_file())
        .filter(|p| {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            !skip.contains(&ext.as_str())
        })
        .filter(|p| check_program(&p.to_string_lossy()).is_ok())
        .map(|p| NativeGame {
            id: String::new(),
            name: folder.clone(),
            exe: p.to_string_lossy().into_owned(),
            args: Vec::new(),
            cover: None,
        })
        .collect();
    let stem = |g: &NativeGame| {
        Path::new(&g.exe)
            .file_stem()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    let key = folder.to_lowercase();
    found.sort_by_key(|g| {
        (
            !stem(g).contains(&key) && !key.contains(&stem(g)),
            g.exe.clone(),
        )
    });
    found
}

/// The game described by `<dir>/game.json`, if it is there, readable and its program can run.
fn read_native_manifest(dir: &Path) -> Option<NativeGame> {
    #[derive(serde::Deserialize)]
    struct Manifest {
        name: String,
        exe: String,
        #[serde(default)]
        args: Vec<String>,
        /// A picture, as a path from the folder of the game.
        #[serde(default)]
        cover: Option<String>,
    }
    let m: Manifest =
        serde_json::from_str(&std::fs::read_to_string(dir.join("game.json")).ok()?).ok()?;
    let here = dir.to_string_lossy();
    let exe = dir.join(&m.exe).to_string_lossy().into_owned();
    check_program(&exe).ok()?;
    Some(NativeGame {
        id: dir.file_name()?.to_string_lossy().into_owned(),
        name: m.name,
        exe,
        args: m.args.iter().map(|a| a.replace("{dir}", &here)).collect(),
        cover: m
            .cover
            .map(|c| dir.join(c))
            .filter(|c| c.is_file())
            .map(|c| c.to_string_lossy().into_owned()),
    })
}

pub struct App {
    paths: Paths,
    store: Box<dyn Store>,
    catalog: Box<dyn Catalog>,
    locator: Box<dyn Locator>,
    launcher: Box<dyn Launcher>,
    installer: Option<Box<dyn CoreInstaller>>,
    native_installer: Option<Box<dyn NativeInstaller>>,
    archive: Option<Box<dyn Archive>>,
    /// What this computer offers, measured once at start-up.
    machine: Option<MachineInfo>,
    art: Vec<Box<dyn ArtSource>>,
    /// Games the art server had nothing for (not asked again until restart).
    art_missing: Mutex<HashSet<String>>,
    /// Cores being downloaded right now.
    installing: Mutex<HashSet<String>>,
    /// The game that is starting or open now: only one can be at a time.
    playing: Mutex<Option<InSlot>>,
    /// The user asked to stop the game that is open; its watcher ends it.
    stop_requested: AtomicBool,
    /// The sign-in watch after a Steam setup (STEAM-1 slice 3).
    steam_watch: steam_play::SteamWatch,
    launch_grace: Duration,
    /// A Windows game that ends by itself sooner than this was a quick exit.
    quick_exit_after: Duration,
    settings: Mutex<Settings>,
    meta: Mutex<HashMap<String, GameMeta>>,
    /// A background run that makes preview images is going.
    covers: Mutex<CoverQueue>,
    /// What reads the icons inside Windows programs for their tiles, if this build has it.
    pc_art: Option<Box<dyn PcArt>>,
    /// A background run that reads those icons is going.
    pc_icons: Mutex<IconQueue>,
    /// Games a preview could not be made for (not retried until the app restarts).
    cover_failed: Mutex<HashSet<String>>,
    /// Games already looked up in the DAT files (cleared when a DAT is added).
    identify_checked: Mutex<HashSet<String>>,
    /// The stop flag of the archive unpack that is running (WIZ-ARCHIVE), if one is.
    archive_cancel: Mutex<Option<Arc<AtomicBool>>>,
    /// What the last look at Steam's manifests saw (`steam_games_tick`).
    steam_seen: Mutex<steam_library::Seen>,
    /// Steam, the Windows client (STEAM-1), when this build has it.
    steam: Option<Box<dyn crate::ports::SteamHost>>,
    /// The stop flag of the Steam setup that runs, if one does.
    steam_cancel: Mutex<Option<Arc<AtomicBool>>>,
    /// The Steam status the supervisor last reported (`steam_news_of`, `steam_news`).
    steam_last: Mutex<Option<crate::steam_opening::SteamPageStatus>>,
    /// The opening of Steam and the notice of its run (STEAM-STARTING-1, DEF-034). Never held
    /// while the host is asked.
    steam_signs: Mutex<crate::steam_opening::SteamSigns>,
    /// The number of the last Steam status; held over the whole look, so that a status with a
    /// greater number never tells something older.
    steam_seq: Mutex<u64>,
    /// Called when a press, a Play or the page changed what the signs of Steam say.
    steam_news: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>>,
}

/// The game in the one playing slot (PLAY-LOCK-01).
struct InSlot {
    title: String,
    key: Option<String>,
    /// Handed over as [`Running`]; `false` while it starts.
    open: bool,
}

impl From<&InSlot> for PlayingView {
    fn from(game: &InSlot) -> Self {
        PlayingView {
            title: game.title.clone(),
            key: game.key.clone(),
            open: game.open,
        }
    }
}

impl App {
    pub fn new(
        paths: Paths,
        store: Box<dyn Store>,
        catalog: Box<dyn Catalog>,
        locator: Box<dyn Locator>,
        launcher: Box<dyn Launcher>,
    ) -> Self {
        let settings = Mutex::new(store.load_settings());
        let meta = Mutex::new(store.load_meta());
        App {
            paths,
            store,
            catalog,
            locator,
            launcher,
            installer: None,
            native_installer: None,
            archive: None,
            machine: None,
            art: Vec::new(),
            art_missing: Mutex::new(HashSet::new()),
            installing: Mutex::new(HashSet::new()),
            playing: Mutex::new(None),
            stop_requested: AtomicBool::new(false),
            steam_watch: Default::default(),
            launch_grace: LAUNCH_GRACE,
            quick_exit_after: quickexit::QUICK_EXIT,
            settings,
            meta,
            covers: Mutex::new(CoverQueue::default()),
            pc_art: None,
            pc_icons: Mutex::new(IconQueue::default()),
            cover_failed: Mutex::new(HashSet::new()),
            identify_checked: Mutex::new(HashSet::new()),
            archive_cancel: Mutex::new(None),
            steam_seen: Mutex::new(steam_library::Seen::default()),
            steam: None,
            steam_cancel: Mutex::new(None),
            steam_last: Mutex::new(None),
            steam_signs: Default::default(),
            steam_seq: Mutex::new(0),
            steam_news: Default::default(),
        }
    }

    /// Let the app show the icon of a Windows game's program on its tile.
    pub fn with_pc_art(mut self, art: Box<dyn PcArt>) -> Self {
        self.pc_art = Some(art);
        self
    }

    /// Let the app write backups and exports.
    pub fn with_archive(mut self, archive: Box<dyn Archive>) -> Self {
        self.archive = Some(archive);
        self
    }

    fn archive(&self) -> Result<&dyn Archive, String> {
        self.archive
            .as_deref()
            .ok_or_else(|| "this build cannot write backups".to_string())
    }

    /// Claim the person's data for a backup or a restore, given back when it is dropped. Refused
    /// while a game is open, starting or being set up for Play, or while other such work goes on.
    /// Both locks are held for the look and the claim, `playing` first as in `begin`: whoever comes
    /// second sees the other.
    fn begin_data_work(&self, work: DataWork) -> Result<Busy<'_>, BackupError> {
        let playing = self.playing.lock().unwrap();
        let mut claims = self.installing.lock().unwrap();
        if DataWork::of(&claims).is_some() {
            return Err(DataWork::working());
        }
        if let Some(game) = playing.as_ref() {
            return Err(work.after_game(Some(game.title.clone())));
        }
        if let Some(path) = set_up_path(&claims) {
            return Err(work.after_game(title_of(path)));
        }
        let key = format!("{DATA_CLAIM}{}", work.name());
        Busy::claim_in(&self.installing, &mut claims, &key).ok_or_else(DataWork::working)
    }

    /// Back up settings, favorites, controls, cheats and the rest of what the user set up
    /// (and, if chosen, saves with the memory cards, and cover pictures). ROMs, BIOS files and cores are never
    /// included: they are big, and they are the user's own files.
    pub fn create_backup(
        &self,
        dest: &str,
        options: BackupOptions,
    ) -> Result<BackupSummary, BackupError> {
        let _working = self.begin_data_work(DataWork::Backup)?;
        let made = self.archive()?.create_backup(
            Path::new(dest),
            &options.includes(),
            options.saves,
            env!("CARGO_PKG_VERSION"),
            now(),
        );
        Ok(made?)
    }

    /// What a backup file holds, before restoring it.
    pub fn inspect_backup(&self, src: &str) -> Result<BackupContents, String> {
        let contents = self.archive()?.inspect_backup(Path::new(src))?;
        backup::check_manifest(&contents.manifest)?;
        Ok(contents)
    }

    /// Restore a backup. A safety copy of the current state is made first, next to the data
    /// (`backups/before-restore-<time>.zip`), and what the app holds in memory is reloaded.
    /// A refused restore removes that copy again, so it must never have the name of another one.
    pub fn restore_backup(&self, src: &str) -> Result<BackupSummary, BackupError> {
        let _working = self.begin_data_work(DataWork::Restore)?;
        let archive = self.archive()?;
        let contents = self.inspect_backup(src)?;
        let copies = self.paths.data_dir().join("backups");
        let safety = (now()..)
            .map(|time| copies.join(format!("before-restore-{time}.zip")))
            // a link that leads nowhere has its name too
            .find(|path| std::fs::symlink_metadata(path).is_err())
            .ok_or_else(|| "no free name for the copy".to_string())?;
        let safety = archive
            .create_backup(
                &safety,
                &BackupOptions {
                    saves: true,
                    // large, so only when the restore replaces them
                    covers: contents.manifest.includes.iter().any(|i| i == "covers"),
                }
                .includes(),
                true,
                env!("CARGO_PKG_VERSION"),
                now(),
            )
            .map_err(|e| backup::no_safety_copy(&e))?;
        let summary = archive.restore_backup(Path::new(src), Path::new(&safety.path))?;
        *self.settings.lock().unwrap() = self.store.load_settings();
        *self.meta.lock().unwrap() = self.store.load_meta();
        Ok(summary)
    }

    /// Write the library as a CSV spreadsheet.
    pub fn export_library(&self, dest: &str) -> Result<usize, String> {
        let ov = self.overview();
        let name = |id: &str| {
            ov.systems
                .iter()
                .find(|s| s.id == id)
                .map_or_else(|| id.to_string(), |s| s.name.to_string())
        };
        let csv = backup::library_csv(&ov.games, name);
        self.archive()?.write_text(Path::new(dest), &csv)?;
        Ok(ov.games.len())
    }

    /// Measure the computer so 3D systems can be judged against it.
    pub fn with_machine(mut self, machine: Box<dyn Machine>) -> Self {
        self.machine = Some(machine.info());
        self
    }

    /// Let the app download cores itself.
    pub fn with_native_installer(mut self, installer: Box<dyn NativeInstaller>) -> Self {
        self.native_installer = Some(installer);
        self
    }

    pub fn with_installer(mut self, installer: Box<dyn CoreInstaller>) -> Self {
        self.installer = Some(installer);
        self
    }

    /// Add a place to download cover art from; sources are tried in the order added.
    pub fn with_art_source(mut self, art: Box<dyn ArtSource>) -> Self {
        self.art.push(art);
        self
    }

    /// Save the user's ScreenScraper login; an empty user name forgets it.
    pub fn set_screenscraper(&self, user: String, password: String) {
        let user = user.trim().to_string();
        self.settings.lock().unwrap().screenscraper =
            (!user.is_empty()).then_some(crate::model::ScreenScraperLogin { user, password });
        self.save_settings();
    }

    /// How Windows games see gamepads: `raw` is what Wine does by itself, otherwise through SDL.
    /// Takes effect the next time a game is started.
    pub fn set_pc_raw_gamepads(&self, raw: bool) {
        self.settings.lock().unwrap().pc_raw_gamepads = raw;
        self.save_settings();
    }

    /// The person agreed to the risk of running installers of Windows games (asked once).
    pub fn set_pc_install_agreed(&self, agreed: bool) {
        self.settings.lock().unwrap().pc_install_agreed = agreed;
        self.save_settings();
    }

    pub fn set_auto_install_cores(&self, enabled: bool) {
        self.settings.lock().unwrap().auto_install_cores = enabled;
        self.save_settings();
    }

    /// The cores not on this computer yet, one for each (the one the user chose for the system), in
    /// the order of the systems: those of the systems that are switched on, and with `include_off`
    /// those of the others too (a 3D system that cannot be drawn yet is left out). A Windows
    /// system gives its runtime (`wine`). Empty when this build cannot download.
    pub fn missing_cores(&self, include_off: bool) -> Vec<String> {
        if self.installer.is_none() {
            return Vec::new();
        }
        let settings = self.settings.lock().unwrap().clone();
        let mut out: Vec<String> = Vec::new();
        for sys in systems() {
            let on = if sys.hardware {
                settings.hardware_on.iter().any(|d| d == sys.id)
            } else {
                !settings.disabled.iter().any(|d| d == sys.id)
            };
            let core = settings.core_for(sys);
            let wanted = on || (include_off && (!sys.hardware || HARDWARE_RENDERER));
            if wanted && !self.core_present(sys, core) && !out.iter().any(|c| c == core) {
                if !sys.runtime.is_empty() && self.native_installer.is_none() {
                    continue;
                }
                out.push(core.to_string());
            }
        }
        out
    }

    /// The installed cores for which a newer build is on offer. Slow (asks the server about each
    /// one): run it on a thread. An error when the server cannot be reached.
    pub fn core_updates(&self) -> Result<Vec<String>, String> {
        let Some(installer) = self.installer.as_ref() else {
            return Ok(Vec::new());
        };
        let mut out: Vec<String> = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        for sys in systems().iter().filter(|s| s.runtime.is_empty()) {
            for core in sys.all_cores() {
                if seen.contains(&core) || self.locator.core(core).is_none() {
                    continue;
                }
                seen.push(core);
                if installer.update_available(core)? {
                    out.push(core.to_string());
                }
            }
        }
        Ok(out)
    }

    pub fn set_fetch_art(&self, enabled: bool) {
        self.settings.lock().unwrap().fetch_art = enabled;
        self.save_settings();
    }

    /// Download box art for games that have an official name. Does nothing unless the user
    /// switched it on. Slow: run it on a thread. `on_made` gets the key of each game that
    /// now has art; returns how many.
    pub fn fetch_art(&self, on_made: impl Fn(&str)) -> usize {
        if self.art.is_empty() {
            return 0;
        }
        let settings = self.settings.lock().unwrap().clone();
        if !settings.fetch_art {
            return 0;
        }
        let mut made = 0;
        for g in self.scan_all(&settings) {
            let key = g.path.to_string_lossy().into_owned();
            let name = self
                .meta
                .lock()
                .unwrap()
                .get(&key)
                .and_then(|m| m.name.clone());
            let sys = crate::registry::by_id(&g.system);
            let folder = sys.map(|s| s.thumbnails).unwrap_or("");
            let ss_id = sys.map(|s| s.screenscraper).unwrap_or(0);
            let (Some(name), false) = (name, folder.is_empty() && ss_id == 0) else {
                continue;
            };
            if self.store.art_exists(&g.path)
                || !self.art_missing.lock().unwrap().insert(key.clone())
            {
                continue;
            }
            let query = ArtQuery {
                name: &name,
                thumbnails: folder,
                screenscraper_id: ss_id,
                login: settings
                    .screenscraper
                    .as_ref()
                    .map(|l| (l.user.as_str(), l.password.as_str())),
            };
            // first source that has a picture wins
            let found = self.art.iter().find_map(|src| match src.boxart(&query) {
                Ok(Some(img)) if crate::model::image_mime(&img).is_some() => Some(img),
                _ => None,
            });
            if let Some(img) = found {
                if self.store.save_art(&g.path, &img).is_ok() {
                    self.art_missing.lock().unwrap().remove(&key);
                    on_made(&key);
                    made += 1;
                }
            }
        }
        made
    }

    /// Download a core the registry knows. Slow: run it on a thread. `progress` gets 0..=100.
    pub fn install_core(&self, stem: &str, progress: impl Fn(u8)) -> Result<(), String> {
        if !systems().iter().any(|s| s.all_cores().any(|c| c == stem)) {
            return Err(format!("{stem} is not a core vuretro knows"));
        }
        if let Some(sys) = systems().iter().find(|s| s.runtime == stem) {
            // A runtime, not a libretro core: the app sets it up itself.
            let installer = self
                .native_installer
                .as_ref()
                .ok_or("this build cannot set up Windows games")?;
            let Some(_busy) = Busy::claim(&self.installing, stem) else {
                return Err(format!("{} is already being set up", sys.name));
            };
            let result = installer.install_pc_runtime(&|line: &str| {
                if let Some(n) = line
                    .trim()
                    .strip_suffix('%')
                    .and_then(|n| n.parse::<u8>().ok())
                {
                    progress(n.min(100));
                }
            });
            return result;
        }
        let installer = self
            .installer
            .as_ref()
            .ok_or("this build cannot download cores")?;
        let Some(_busy) = Busy::claim(&self.installing, stem) else {
            return Err(format!("{stem} is already being installed"));
        };
        installer.install(stem, &progress).map(|_| ())
    }

    /// Change how long a new game is watched for an immediate failure (tests).
    pub fn with_launch_grace(mut self, grace: Duration) -> Self {
        self.launch_grace = grace;
        self
    }

    /// Change the run time under which a Windows game that ends by itself is a quick exit
    /// (tests; the app keeps [`quickexit::QUICK_EXIT`]).
    pub fn with_quick_exit_after(mut self, after: Duration) -> Self {
        self.quick_exit_after = after;
        self
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    fn save_settings(&self) {
        self.store.save_settings(&self.settings.lock().unwrap());
    }

    fn save_meta(&self) {
        self.store.save_meta(&self.meta.lock().unwrap());
    }

    // ---------- library overview ----------

    /// The app's own library plus, if the user still links one, that folder read in place.
    fn scan_all(&self, settings: &Settings) -> Vec<crate::model::GameEntry> {
        let mut scanned = self.catalog.scan(&self.paths.roms_dir());
        if let Some(dir) = settings.rom_dir.as_deref() {
            for g in self.catalog.scan(Path::new(dir)) {
                if !scanned.iter().any(|x| x.path == g.path) {
                    scanned.push(g);
                }
            }
        }
        scanned
    }

    /// The files of the Windows games of the library (the app's own and the linked folder), for
    /// telling the folders they use from the ones a removed game left behind. `None` when the
    /// library cannot be read completely (a linked folder that is not there, an unplugged drive):
    /// its games would look removed.
    fn library_windows_games(&self) -> Option<Vec<PathBuf>> {
        let settings = self.settings.lock().unwrap().clone();
        if let Some(dir) = settings.rom_dir.as_deref().filter(|d| !d.is_empty()) {
            if !self.catalog.is_folder(Path::new(dir)) {
                return None;
            }
        }
        Some(
            self.scan_all(&settings)
                .into_iter()
                .filter(|g| g.system == "windows")
                .map(|g| g.path)
                .collect(),
        )
    }

    /// Whether what runs `sys` is on this computer: its core, or Wine for Windows games.
    fn core_present(&self, sys: &System, core: &str) -> bool {
        if sys.runtime.is_empty() {
            self.locator.core(core).is_some()
        } else {
            self.native_installer.as_ref().is_some_and(|n| n.pc_ready())
        }
    }

    /// Everything the library screen shows. Scans the disk, so it can take a moment.
    pub fn overview(&self) -> Overview {
        let settings = self.settings.lock().unwrap().clone();
        let meta = self.meta.lock().unwrap().clone();
        let system_dir = self.paths.system_dir();
        let roms_dir = self.paths.roms_dir();

        let scanned = self.scan_all(&settings);
        let steam = self.steam_games();

        let systems: Vec<SystemView> = systems()
            .iter()
            .filter(|s| s.enabled)
            .map(|s| {
                let mut view = SystemView::new(
                    s,
                    &settings,
                    self.core_present(s, settings.core_for(s)),
                    s.all_cores()
                        .map(|c| CoreChoice {
                            name: c,
                            installed: self.core_present(s, c),
                        })
                        .collect(),
                    self.catalog.bios_status(s),
                    scanned.iter().filter(|g| g.system == s.id).count()
                        + if s.id == crate::steam_library::SYSTEM {
                            steam.len()
                        } else {
                            0
                        },
                );
                if s.hardware {
                    view.renderer_ready = HARDWARE_RENDERER;
                    view.assessment = self.machine.as_ref().map(|m| assess(s, m));
                }
                view
            })
            .collect();
        let mut collections: Vec<String> = scanned
            .iter()
            .filter_map(|g| meta.get(g.path.to_string_lossy().as_ref()))
            .chain(
                steam
                    .iter()
                    .filter_map(|g| meta.get(&crate::steam_library::key(g.app_id))),
            )
            .flat_map(|m| m.tags.iter().cloned())
            .collect();
        collections.sort();
        collections.dedup();
        let mut games = game_views(scanned, &systems, &meta, &roms_dir);
        games.extend(crate::steam_library::steam_views(&steam, &systems, &meta));
        // asked last: the scan above can take longer than a game
        let playing = self.playing.lock().unwrap().as_ref().map(PlayingView::from);
        let playing = playing.or_else(|| self.set_up_for_play());

        Overview {
            data_dir: self.paths.data_dir().to_string_lossy().into_owned(),
            system_dir: system_dir.to_string_lossy().into_owned(),
            rom_dir: settings.rom_dir,
            systems,
            games,
            runner_found: self.locator.runner().is_some(),
            demo_available: self.locator.test_core().is_some(),
            machine: self.machine.clone(),
            dat_entries: self.catalog.dat_entries(),
            fetch_art: settings.fetch_art,
            auto_install_cores: settings.auto_install_cores,
            pc_raw_gamepads: settings.pc_raw_gamepads,
            pc_install_agreed: settings.pc_install_agreed,
            art_sources: self.art.iter().map(|a| a.id()).collect(),
            screenscraper_user: settings.screenscraper.as_ref().map(|l| l.user.clone()),
            collections,
            playing,
        }
    }

    /// The Windows game that Play is setting up (`prepare_pc`), which takes minutes before the game
    /// has the playing slot: for the page it is starting (PLAY-LOCK-01).
    fn set_up_for_play(&self) -> Option<PlayingView> {
        let claims = self.installing.lock().unwrap();
        let path = set_up_path(&claims)?;
        Some(PlayingView {
            title: title_of(path)?,
            key: Some(path.to_string()),
            open: false,
        })
    }

    // ---------- settings and favorites ----------

    pub fn set_rom_dir(&self, path: Option<String>) {
        self.settings.lock().unwrap().rom_dir = path;
        self.save_settings();
    }

    /// The options a core offers, with the saved choices. Slow (starts the runner): use a thread.
    pub fn core_options(&self, stem: &str) -> Result<Vec<CoreOptionView>, String> {
        self.check_core_name(stem)?;
        // it starts a core in the folders of the saves and the memory cards
        if let Some(work) = DataWork::of(&self.installing.lock().unwrap()) {
            return Err(work.no_options());
        }
        let runner = self.locator.runner().ok_or("runner not found")?;
        let core = self
            .locator
            .core(stem)
            .ok_or_else(|| format!("core {stem} not installed"))?;
        // a game of a system that uses this core, so cores that announce their options only
        // after loading one (FBNeo) can tell them; never one that would play on a shared card
        let settings = self.settings.lock().unwrap().clone();
        let sample = self
            .scan_all(&settings)
            .into_iter()
            .find(|g| {
                crate::registry::by_id(&g.system).is_some_and(|s| {
                    !backup::has_shared_card(s.id) && s.all_cores().any(|c| c == stem)
                })
            })
            .map(|g| g.path);
        let defs = self
            .launcher
            .list_core_options(&runner, &core, sample.as_deref())?;
        Ok(CoreOptionView::merge(
            defs,
            &self.store.load_core_options(stem),
        ))
    }

    /// Save the options that differ from the core's defaults (an empty map resets them all).
    pub fn set_core_options(
        &self,
        stem: &str,
        overrides: BTreeMap<String, String>,
    ) -> Result<(), String> {
        self.check_core_name(stem)?;
        if let Some(bad) = overrides
            .iter()
            .find(|(k, v)| k.is_empty() || !is_storable(k) || !is_storable(v) || k.contains('='))
        {
            return Err(format!("cannot save option {:?}", bad.0));
        }
        self.store.save_core_options(stem, &overrides)
    }

    fn check_core_name(&self, stem: &str) -> Result<(), String> {
        if systems().iter().any(|s| s.all_cores().any(|c| c == stem)) {
            Ok(())
        } else {
            Err(format!("{stem} is not a core vuretro knows"))
        }
    }

    /// The slots of a game that hold a save.
    /// Forget every screenshot preview so they are made again (with the current rules for what
    /// makes a good one). Cover art that was downloaded or chosen is kept.
    pub fn regenerate_previews(&self) -> usize {
        let n = self.store.remove_all_previews();
        self.cover_failed.lock().unwrap().clear();
        n
    }

    /// Use a picture the user chose as the game's cover.
    pub fn set_custom_art(&self, path: &str, image: &str) -> Result<(), String> {
        self.store.import_art(Path::new(path), Path::new(image))
    }

    /// Drop downloaded or chosen cover art; the screenshot preview comes back.
    pub fn clear_art(&self, path: &str) {
        self.store.remove_art(Path::new(path));
    }

    /// The cheat codes of a game as text (see `vuretro_settings::cheats`).
    pub fn cheats(&self, path: &str) -> String {
        self.store.load_cheats(Path::new(path))
    }

    /// Save a game's cheat codes; they apply the next time it starts.
    pub fn set_cheats(&self, path: &str, text: &str) -> Result<(), String> {
        if text.len() > 64 * 1024 {
            return Err("cheat list is too long".into());
        }
        self.store.save_cheats(Path::new(path), text)
    }

    pub fn save_slots(&self, path: &str) -> Vec<SlotInfo> {
        self.store.list_slots(Path::new(path))
    }

    /// The picture taken when a slot was saved.
    pub fn slot_thumbnail(&self, path: &str, slot: u8) -> Option<Vec<u8>> {
        self.store.read_slot_thumb(Path::new(path), slot)
    }

    /// Pick which core runs a system. Only cores the registry lists for it are accepted.
    pub fn set_system_core(&self, id: &str, core: &str) -> Result<(), String> {
        let sys = crate::registry::by_id(id).ok_or("unknown system")?;
        if !sys.all_cores().any(|c| c == core) {
            return Err(format!("{core} cannot run {}", sys.name));
        }
        {
            let mut s = self.settings.lock().unwrap();
            if core == sys.core {
                s.cores.remove(id);
            } else {
                s.cores.insert(id.to_string(), core.to_string());
            }
        }
        self.save_settings();
        Ok(())
    }

    pub fn set_system_enabled(&self, id: String, enabled: bool) {
        {
            let mut s = self.settings.lock().unwrap();
            // 3D systems are off unless listed; the others are on unless listed
            let hardware = crate::registry::by_id(&id).is_some_and(|sys| sys.hardware);
            if hardware {
                s.hardware_on.retain(|d| *d != id);
                if enabled {
                    s.hardware_on.push(id);
                }
                drop(s);
                self.save_settings();
                return;
            }
            s.disabled.retain(|d| *d != id);
            if !enabled {
                s.disabled.push(id);
            }
        }
        self.save_settings();
    }

    /// Flip the favorite flag; returns the new value.
    pub fn toggle_favorite(&self, path: String) -> bool {
        let fav = {
            let mut meta = self.meta.lock().unwrap();
            let m = meta.entry(path).or_default();
            m.favorite = !m.favorite;
            m.favorite
        };
        self.save_meta();
        fav
    }

    /// Give a game a name of the user's own in the library, or take it back (`None`, or a
    /// name with nothing in it). The file on disk is not touched. Returns the name now kept.
    pub fn rename_game(
        &self,
        path: String,
        name: Option<String>,
    ) -> Result<Option<String>, String> {
        let name = name.map(|n| tidy_name(&n)).filter(|n| !n.is_empty());
        if let Some(n) = &name {
            if n.chars().count() > MAX_GAME_NAME {
                return Err(format!(
                    "a name can have at most {MAX_GAME_NAME} characters"
                ));
            }
        }
        self.meta
            .lock()
            .unwrap()
            .entry(path)
            .or_default()
            .custom_name = name.clone();
        self.save_meta();
        Ok(name)
    }

    /// Empty the Recent list. The games stay in the library, with their play time; only the
    /// time they were last played is forgotten. Returns how many games were on the list.
    pub fn clear_recent(&self) -> usize {
        let cleared = {
            let mut meta = self.meta.lock().unwrap();
            let mut n = 0;
            for m in meta.values_mut().filter(|m| m.last_played != 0) {
                m.last_played = 0;
                n += 1;
            }
            n
        };
        if cleared > 0 {
            self.save_meta();
        }
        cleared
    }

    // ---------- controls, macros and game settings ----------
    // Saved as given after `sanitized()`; the sanitized value is returned so the UI shows
    // what was really stored.

    pub fn controls(&self) -> ControlsConfig {
        self.store.load_controls()
    }

    pub fn default_controls(&self) -> ControlsConfig {
        ControlsConfig::default()
    }

    pub fn set_controls(&self, config: ControlsConfig) -> Result<ControlsConfig, String> {
        let config = config.sanitized();
        self.store.save_controls(&config)?;
        Ok(config)
    }

    pub fn macros(&self) -> MacroConfig {
        self.store.load_macros()
    }

    /// Check a move or combo written in fighting-game notation and show what it would play.
    pub fn compile_move(&self, notation: &str, mirror: bool) -> Result<CompiledMove, String> {
        let steps = vuretro_controls::moves::compile(notation, mirror)?;
        let total_ms = vuretro_controls::moves::total_ms(&steps);
        Ok(CompiledMove { steps, total_ms })
    }

    /// Choose which macro profile of a game plays (`None`: only the shared ones). `game` is
    /// the game's path; profiles are told apart by file name like the macros.
    pub fn set_active_macro_profile(
        &self,
        game: &str,
        profile: Option<String>,
    ) -> Result<MacroConfig, String> {
        let key = vuretro_controls::macros::game_key(game);
        let mut config = self.store.load_macros();
        match profile {
            Some(id) => {
                let exists = config
                    .profiles
                    .get(&key)
                    .is_some_and(|l| l.iter().any(|p| p.id == id));
                if !exists {
                    return Err("that macro profile does not exist".into());
                }
                config.active.insert(key, id);
            }
            None => {
                config.active.remove(&key);
            }
        }
        self.set_macros(config)
    }

    pub fn set_macros(&self, config: MacroConfig) -> Result<MacroConfig, String> {
        let config = config.sanitized();
        self.store.save_macros(&config)?;
        Ok(config)
    }

    fn known_system(system: &str) -> Result<(), String> {
        crate::registry::by_id(system)
            .map(|_| ())
            .ok_or_else(|| format!("unknown system {system}"))
    }

    /// Settings for everything (`None`) or for one system. A system shows what it overrides
    /// and what it would otherwise inherit.
    pub fn scoped_settings(&self, system: Option<&str>) -> Result<ScopedSettings, String> {
        let base = self.store.load_game_settings();
        let Some(system) = system else {
            return Ok(ScopedSettings {
                effective: base.clone(),
                inherited: base,
                overridden: Default::default(),
                recommended: None,
            });
        };
        Self::known_system(system)?;
        let ov = self
            .store
            .load_overrides()
            .systems
            .remove(system)
            .unwrap_or_default();
        Ok(ScopedSettings {
            effective: ov.apply(base.clone()),
            inherited: base,
            overridden: ov,
            recommended: crate::registry::by_id(system)
                .and_then(crate::model::recommended_override),
        })
    }

    /// Replace what one system overrides (`None` fields inherit again).
    pub fn set_system_override(
        &self,
        system: &str,
        ov: vuretro_settings::scoped::Override,
    ) -> Result<ScopedSettings, String> {
        Self::known_system(system)?;
        let mut all = self.store.load_overrides();
        all.set_system(system, ov);
        self.store.save_overrides(&all)?;
        self.scoped_settings(Some(system))
    }

    /// What a game would use if it overrode nothing: general settings plus its system's.
    fn system_of(&self, rom: &Path) -> Option<&'static crate::registry::System> {
        let rom_dir = self
            .settings
            .lock()
            .unwrap()
            .rom_dir
            .clone()
            .unwrap_or_default();
        detect::detect_system(Path::new(&rom_dir), rom)
    }

    fn inherited_for(&self, rom: &Path) -> GameSettings {
        let base = self.store.load_game_settings();
        match self.system_of(rom) {
            Some(sys) => {
                let mut o = self.store.load_overrides();
                o.games.clear();
                o.resolve(
                    &base,
                    vuretro_settings::scoped::Scope {
                        system: sys.id,
                        game: "",
                    },
                )
            }
            None => base,
        }
    }

    /// Settings of one game: what applies, what it would inherit from its system, and what
    /// the game itself overrides. Games are told apart by file name without extension.
    pub fn game_override(&self, path: &str) -> ScopedSettings {
        let rom = Path::new(path);
        let key = Self::game_key(rom);
        let inherited = self.inherited_for(rom);
        let ov = self
            .store
            .load_overrides()
            .games
            .remove(&key)
            .unwrap_or_default();
        ScopedSettings {
            effective: ov.apply(inherited.clone()),
            inherited,
            overridden: ov,
            recommended: None,
        }
    }

    /// Replace what one game overrides (`None` fields inherit again).
    pub fn set_game_override(
        &self,
        path: &str,
        ov: vuretro_settings::scoped::Override,
    ) -> Result<ScopedSettings, String> {
        let mut all = self.store.load_overrides();
        all.set_game(&Self::game_key(Path::new(path)), ov);
        self.store.save_overrides(&all)?;
        Ok(self.game_override(path))
    }

    /// The runner names a game by its file name without extension; so does the override.
    fn game_key(rom: &Path) -> String {
        rom.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Key bindings for everything (`None`) or for one system.
    pub fn controls_for(&self, system: Option<&str>) -> Result<ScopedControls, String> {
        let Some(system) = system else {
            return Ok(ScopedControls {
                config: self.store.load_controls(),
                custom: false,
            });
        };
        Self::known_system(system)?;
        Ok(match self.store.load_system_controls(system) {
            Some(config) => ScopedControls {
                config,
                custom: true,
            },
            None => ScopedControls {
                config: self.store.load_controls(),
                custom: false,
            },
        })
    }

    /// Key bindings of one game: its own if it has them, else its system's, else the general
    /// ones. `custom` says the game has its own.
    pub fn controls_for_game(&self, path: &str) -> ScopedControls {
        let rom = Path::new(path);
        if let Some(config) = self.store.load_game_controls(rom) {
            return ScopedControls {
                config,
                custom: true,
            };
        }
        let inherited = self
            .system_of(rom)
            .and_then(|s| self.store.load_system_controls(s.id))
            .unwrap_or_else(|| self.store.load_controls());
        ScopedControls {
            config: inherited,
            custom: false,
        }
    }

    pub fn set_controls_for_game(
        &self,
        path: &str,
        config: ControlsConfig,
    ) -> Result<ScopedControls, String> {
        let config = config.sanitized();
        self.store.save_game_controls(Path::new(path), &config)?;
        Ok(ScopedControls {
            config,
            custom: true,
        })
    }

    /// Drop a game's own key bindings: it follows its system again.
    pub fn reset_controls_for_game(&self, path: &str) -> Result<ScopedControls, String> {
        self.store.remove_game_controls(Path::new(path))?;
        Ok(self.controls_for_game(path))
    }

    /// Give a system key bindings of its own.
    pub fn set_controls_for(
        &self,
        system: &str,
        config: ControlsConfig,
    ) -> Result<ScopedControls, String> {
        Self::known_system(system)?;
        let config = config.sanitized();
        self.store.save_system_controls(system, &config)?;
        Ok(ScopedControls {
            config,
            custom: true,
        })
    }

    /// Drop a system's own key bindings: it uses the general ones again.
    pub fn reset_controls_for(&self, system: &str) -> Result<ScopedControls, String> {
        Self::known_system(system)?;
        self.store.remove_system_controls(system)?;
        self.controls_for(Some(system))
    }

    pub fn game_settings(&self) -> GameSettings {
        self.store.load_game_settings()
    }

    pub fn set_game_settings(&self, settings: GameSettings) -> Result<GameSettings, String> {
        let settings = settings.sanitized();
        self.store.save_game_settings(&settings)?;
        Ok(settings)
    }

    // ---------- importing and removing ----------

    pub fn import_bios(&self, paths: Vec<String>) -> Vec<Outcome> {
        paths
            .into_iter()
            .map(|p| match self.catalog.import_bios(Path::new(&p)) {
                Ok(r) => Outcome::ok(p, format!("Installed {}", r.file)),
                Err(message) => Outcome::failed(p, message),
            })
            .collect()
    }

    /// Install one BIOS file; the message starts with "BIOS installed" so the page can tell.
    fn install_bios(&self, file: &Path) -> Outcome {
        let source = file.to_string_lossy().into_owned();
        match self.catalog.import_bios(file) {
            Ok(r) => Outcome::ok(source, format!("BIOS installed: {}", r.file)),
            Err(message) => Outcome::failed(source, message),
        }
    }

    /// Add DAT files (No-Intro, Redump style XML) so games get their official names.
    pub fn import_dats(&self, paths: Vec<String>) -> Vec<Outcome> {
        let out = paths
            .into_iter()
            .map(|p| match self.catalog.import_dat(Path::new(&p)) {
                Ok(n) => Outcome::ok(p, format!("{n} dumps added")),
                Err(message) => Outcome::failed(p, message),
            })
            .collect();
        self.identify_checked.lock().unwrap().clear();
        out
    }

    /// Look games up in the DAT files and remember their official names. Slow (reads
    /// files): run it on a thread. Returns how many games got a name now.
    pub fn identify_games(&self) -> usize {
        if self.catalog.dat_entries() == 0 {
            return 0;
        }
        let settings = self.settings.lock().unwrap().clone();
        let mut found = 0;
        for g in self.scan_all(&settings) {
            let key = g.path.to_string_lossy().into_owned();
            let known = self
                .meta
                .lock()
                .unwrap()
                .get(&key)
                .is_some_and(|m| m.name.is_some());
            if known || !self.identify_checked.lock().unwrap().insert(key.clone()) {
                continue;
            }
            if let Some(name) = self.catalog.identify(&g.path) {
                self.meta.lock().unwrap().entry(key).or_default().name = Some(name);
                found += 1;
            }
        }
        if found > 0 {
            self.save_meta();
        }
        found
    }

    /// Put a game in collections (replaces its list). Names are trimmed; blanks and repeats go.
    pub fn set_tags(&self, path: String, tags: Vec<String>) -> Vec<String> {
        let mut clean: Vec<String> = Vec::new();
        for t in tags {
            let t: String = t.trim().chars().take(40).collect();
            if !t.is_empty() && !clean.iter().any(|c| c.eq_ignore_ascii_case(&t)) {
                clean.push(t);
            }
        }
        self.meta.lock().unwrap().entry(path).or_default().tags = clean.clone();
        self.save_meta();
        clean
    }

    /// Run one game on a core other than its system's (`None` goes back to the system's).
    /// Only cores the registry lists for the game's system are accepted.
    pub fn set_game_core(&self, path: String, core: Option<String>) -> Result<(), String> {
        let rom_dir = self
            .settings
            .lock()
            .unwrap()
            .rom_dir
            .clone()
            .unwrap_or_default();
        let sys = detect::detect_system(Path::new(&rom_dir), Path::new(&path))
            .ok_or("unknown system for this file")?;
        let core = match core.filter(|c| !c.is_empty()) {
            Some(c) if sys.all_cores().any(|k| k == c) => Some(c),
            Some(c) => return Err(format!("{c} cannot run {}", sys.name)),
            None => None,
        };
        self.meta.lock().unwrap().entry(path).or_default().core = core;
        self.save_meta();
        Ok(())
    }

    /// The core a game runs on: its own pick, else the one of its system.
    fn core_of(&self, path: &str, sys: &System) -> &'static str {
        let own = self
            .meta
            .lock()
            .unwrap()
            .get(path)
            .and_then(|m| m.core.clone());
        own.and_then(|c| sys.all_cores().find(|k| *k == c))
            .unwrap_or_else(|| self.settings.lock().unwrap().core_for(sys))
    }

    /// Write the date a game was added to the library, once: a game that has one keeps it.
    fn stamp_added(&self, path: &Path) {
        {
            let mut meta = self.meta.lock().unwrap();
            let m = meta.entry(path.to_string_lossy().into_owned()).or_default();
            if m.added_at != 0 {
                return;
            }
            m.added_at = now();
        }
        self.save_meta();
    }

    /// Copy ROM files, or every ROM found inside the folders given, into the app's library.
    /// `system` is the system chosen in the sidebar; it settles archives (.zip) whose
    /// system cannot be told from the file.
    pub fn import_roms(&self, paths: Vec<String>, system: Option<String>) -> Vec<Outcome> {
        let describe = |r: Result<crate::model::ImportedRom, String>, source: String| match r {
            Ok(i) if i.already_there => Outcome::ok(source, "already in the library"),
            Ok(i) => {
                self.stamp_added(&i.dest);
                Outcome::ok(source, format!("added to {}", i.system))
            }
            Err(message) => Outcome::failed(source, message),
        };
        let mut out = Vec::new();
        for p in paths {
            let path = PathBuf::from(&p);
            if self.catalog.is_folder(&path) {
                let results = self.catalog.import_folder(&path);
                // BIOS files in the collection are not games: install them where cores look
                let bios = self.catalog.find_bios(&path);
                if results.is_empty() && bios.is_empty() {
                    out.push(Outcome::failed(p, "no games it recognizes in that folder"));
                }
                for (src, r) in results {
                    out.push(describe(r, src.to_string_lossy().into_owned()));
                }
                for file in bios {
                    out.push(self.install_bios(&file));
                }
            } else if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(detect::is_bios_file)
            {
                // chosen by mistake as a game: it is a BIOS, so treat it as one
                out.push(self.install_bios(&path));
            } else {
                out.push(describe(
                    self.catalog.import_rom(&path, system.as_deref()),
                    p,
                ));
            }
        }
        out
    }

    /// Make a patched copy of a game (a translation or ROM hack shared as an IPS, UPS or
    /// BPS file) in the library. The original game is left as it is.
    pub fn apply_patch(&self, rom: String, patch: String) -> Outcome {
        match self.catalog.apply_patch(Path::new(&rom), Path::new(&patch)) {
            Ok(i) if i.already_there => Outcome::ok(rom, "already in the library"),
            Ok(i) => {
                self.stamp_added(&i.dest);
                let file = i
                    .dest
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                Outcome::ok(rom, format!("added to {} as {file}", i.system))
            }
            Err(message) => Outcome::failed(rom, message),
        }
    }

    /// Delete an imported ROM together with its bookkeeping and preview.
    fn remove_one(&self, path: &str) -> Result<(), String> {
        // a Steam game is no file of the library: Steam uninstalls it (REQ-STEAM-13)
        if crate::steam_library::is_key(path) {
            return Err("a Steam game is uninstalled in Steam".into());
        }
        let rom_dir = self.settings.lock().unwrap().rom_dir.clone();
        let is_pc = detect::detect_system(Path::new(&rom_dir.unwrap_or_default()), Path::new(path))
            .is_some_and(|s| s.runtime == "wine");
        self.catalog.remove_rom(Path::new(path))?;
        // a Windows game keeps a Windows and files of its own, whatever way it was added: they go
        // with it, and a failure is told
        let gone = match &self.native_installer {
            Some(installer) if is_pc => installer.remove_pc_game(Path::new(path)),
            _ => Ok(()),
        };
        self.meta.lock().unwrap().remove(path);
        self.store.remove_cover(Path::new(path));
        gone
    }

    pub fn remove_rom(&self, path: &str) -> Result<(), String> {
        let r = self.remove_one(path);
        self.save_meta();
        r
    }

    /// Remove several imported ROMs at once; one result per game.
    pub fn remove_roms(&self, paths: Vec<String>) -> Vec<Outcome> {
        let out = paths
            .into_iter()
            .map(|p| match self.remove_one(&p) {
                Ok(()) => Outcome::ok(p, "removed"),
                Err(message) => Outcome::failed(p, message),
            })
            .collect();
        self.save_meta();
        out
    }

    // ---------- preview images ----------

    /// Preview images that exist, as raw PNG bytes keyed by game path.
    pub fn covers(&self, paths: Vec<String>) -> HashMap<String, Vec<u8>> {
        paths
            .into_iter()
            .filter_map(|p| {
                let bytes = self.store.read_cover(Path::new(&p))?;
                Some((p, bytes))
            })
            .collect()
    }

    /// Ask for previews of the games on screen. A game that already has a picture (downloaded,
    /// chosen, or made before) is skipped; the rest are made one at a time in the background,
    /// in the order given. **A new request replaces the one still waiting**: scrolling to other
    /// games makes those the next ones made, and the ones scrolled past are dropped. Returns
    /// true when the caller must start a worker thread that calls [`App::run_covers`]; false
    /// when nothing is needed or a worker is already running and will pick the new list up.
    pub fn request_covers(&self, games: Vec<(String, String)>) -> bool {
        let jobs = self.plan_covers(games);
        let mut q = self.covers.lock().unwrap();
        q.pending = jobs.into();
        if q.pending.is_empty() || q.running {
            return false;
        }
        q.running = true;
        true
    }

    // ---------- icons of Windows games ----------

    /// What is kept of the tile icons of these games, without reading any program: a game that
    /// is not in the map is not known yet; `None` is "no usable icon" (the tile is generated);
    /// `Some(png)` is the icon. Only Windows games are looked at.
    pub fn pc_icons(&self, paths: Vec<String>) -> HashMap<String, Option<Vec<u8>>> {
        let Some(art) = &self.pc_art else {
            return HashMap::new();
        };
        paths
            .into_iter()
            .filter(|p| self.is_pc_entry(p))
            .filter_map(|p| {
                let kept = art.kept(Path::new(&p))?;
                Some((p, kept))
            })
            .collect()
    }

    /// Ask for the icons of the Windows games on screen (other games are ignored). They are read
    /// one at a time in the background, in the order given, and a game whose kept icon is still
    /// valid costs one look at its program. **A new request replaces the one still waiting.**
    /// Returns true when the caller must start a worker thread that calls
    /// [`App::run_pc_icons`]; false when nothing is needed or a worker is running already.
    pub fn request_pc_icons(&self, games: Vec<String>) -> bool {
        if self.pc_art.is_none() {
            return false;
        }
        let wanted: Vec<String> = games.into_iter().filter(|p| self.is_pc_entry(p)).collect();
        let mut q = self.pc_icons.lock().unwrap();
        q.pending = wanted.into();
        if q.pending.is_empty() || q.running {
            return false;
        }
        q.running = true;
        true
    }

    /// The worker of [`App::request_pc_icons`] (slow: run it on a thread). `on_done` gets the
    /// path of each game that was looked at and whether it has an icon.
    pub fn run_pc_icons(&self, on_done: impl Fn(&str, bool)) {
        let Some(art) = &self.pc_art else {
            return;
        };
        // a reader that panics must not leave the queue marked as running for ever
        struct Running<'a>(&'a Mutex<IconQueue>, bool);
        impl Drop for Running<'_> {
            fn drop(&mut self) {
                if self.1 {
                    if let Ok(mut q) = self.0.lock() {
                        q.running = false;
                    }
                }
            }
        }
        let mut guard = Running(&self.pc_icons, true);
        loop {
            let game = {
                let mut q = self.pc_icons.lock().unwrap();
                match q.pending.pop_front() {
                    Some(g) => g,
                    None => {
                        q.running = false;
                        guard.1 = false;
                        break;
                    }
                }
            };
            let icon = art.make(Path::new(&game));
            on_done(&game, icon.is_some());
        }
    }

    /// Whether a path is a game of the library that runs through Wine.
    fn is_pc_entry(&self, path: &str) -> bool {
        let rom_dir = self.settings.lock().unwrap().rom_dir.clone();
        detect::detect_system(Path::new(&rom_dir.unwrap_or_default()), Path::new(path))
            .is_some_and(|s| s.runtime == "wine")
    }

    /// `games` are `(path, system id)` pairs.
    fn plan_covers(&self, games: Vec<(String, String)>) -> Vec<CoverJob> {
        let Some(runner) = self.locator.runner() else {
            return Vec::new();
        };
        let mut jobs = Vec::new();
        for (path, system) in games {
            // a preview must not play on the person's only card, also not when the system is unlocked
            if backup::has_shared_card(&system) {
                continue;
            }
            let rom = PathBuf::from(&path);
            let failed = self.cover_failed.lock().unwrap().contains(&path);
            let core = systems()
                .iter()
                .find(|s| s.id == system)
                .and_then(|s| self.locator.core(self.core_of(&path, s)));
            if let (false, false, Some(core)) = (failed, self.store.cover_exists(&rom), core) {
                jobs.push(CoverJob {
                    key: path,
                    out: self.paths.cover_file(&rom),
                    runner: runner.clone(),
                    core,
                    rom,
                    system_dir: self.paths.system_dir(),
                    scratch_dir: self.paths.cover_scratch_dir(),
                });
            }
        }
        jobs
    }

    /// The worker of [`App::request_covers`] (slow: run it on a thread). Makes each waiting
    /// preview in turn until none is left; `on_made` gets the key of each game whose image now
    /// exists. A request that arrives meanwhile changes what is made next.
    pub fn run_covers(&self, on_made: impl Fn(&str)) {
        loop {
            let job = {
                let mut q = self.covers.lock().unwrap();
                match q.pending.pop_front() {
                    Some(job) => job,
                    None => {
                        // decided under the lock, so a request cannot slip in unseen
                        q.running = false;
                        break;
                    }
                }
            };
            if self.launcher.capture_cover(&job) {
                on_made(&job.key);
            } else {
                self.cover_failed.lock().unwrap().insert(job.key);
            }
        }
        self.store.clear_cover_scratch();
    }

    // ---------- launching ----------

    /// Start a game from the library. `Ok(None)` means it already finished successfully.
    pub fn launch_game(&self, path: String, slot: Option<u8>) -> Result<Option<Running>, String> {
        // a Steam game is played through Steam only (`play_steam_game`; TA conformance slice 3, M4)
        if crate::steam_library::is_key(&path) {
            return Err("A Steam game is played through Steam, not started from its file.".into());
        }
        let rom_dir = self
            .settings
            .lock()
            .unwrap()
            .rom_dir
            .clone()
            .unwrap_or_default();
        let rom = PathBuf::from(&path);
        let sys = detect::detect_system(Path::new(&rom_dir), &rom)
            .ok_or("unknown system for this file")?;
        if sys.runtime == "wine" {
            return self.launch_pc(&path);
        }
        if !crate::model::bios_ready(&self.catalog.bios_status(sys)) {
            return Err("BIOS missing: add it in Cores & BIOS".into());
        }
        let chosen = self.core_of(&path, sys);
        let own = self
            .meta
            .lock()
            .unwrap()
            .get(&path)
            .is_some_and(|m| m.core.is_some());
        // The system's core may still be downloading (or was never installed): play with
        // another of its cores that is there rather than not at all. A core picked for this
        // game alone is the user's decision, so that one is never swapped.
        let core = match self.locator.core(chosen) {
            Some(c) => c,
            None if !own => sys
                .all_cores()
                .find_map(|c| self.locator.core(c))
                .ok_or_else(|| {
                    format!("core {chosen} not installed (install it in Cores & BIOS)")
                })?,
            None => {
                return Err(format!(
                    "core {chosen} not installed (install it in Cores & BIOS)"
                ))
            }
        };
        self.start(&core, &rom, Some(path), slot, sys.id)
    }

    /// The core a game needs that is not on this computer yet and could be downloaded, so the
    /// caller can fetch it before launching. `None` when the game can start as it is: its core
    /// (or, for a game with no core of its own, another of its system's) is installed, the
    /// system is unknown, or this build cannot download cores.
    pub fn core_to_install(&self, path: &str) -> Option<String> {
        let rom_dir = self
            .settings
            .lock()
            .unwrap()
            .rom_dir
            .clone()
            .unwrap_or_default();
        let sys = detect::detect_system(Path::new(&rom_dir), Path::new(path))?;
        if sys.runtime == "wine" {
            let installer = self.native_installer.as_ref()?;
            return (!installer.pc_ready()).then(|| sys.core.to_string());
        }
        self.installer.as_ref()?;
        let chosen = self.core_of(path, sys);
        let own = self
            .meta
            .lock()
            .unwrap()
            .get(path)
            .is_some_and(|m| m.core.is_some());
        let usable = if own {
            self.locator.core(chosen).is_some()
        } else {
            sys.all_cores().any(|c| self.locator.core(c).is_some())
        };
        (!usable).then(|| chosen.to_string())
    }

    /// Make a Windows game ready ahead of Play, telling what it does through `log`: the first
    /// time this takes minutes, and Play then starts it at once. `Ok(true)` when it is a Windows
    /// game that was made ready; `Ok(false)` when it is not a Windows game or Wine is not set up
    /// yet. Slow: run it on a thread.
    pub fn prepare_pc(&self, path: &str, log: impl Fn(&str)) -> Result<bool, String> {
        let rom_dir = self
            .settings
            .lock()
            .unwrap()
            .rom_dir
            .clone()
            .unwrap_or_default();
        let is_pc = detect::detect_system(Path::new(&rom_dir), Path::new(path))
            .is_some_and(|s| s.runtime == "wine");
        let Some(installer) = self.native_installer.as_ref().filter(|_| is_pc) else {
            return Ok(false);
        };
        if !installer.pc_ready() {
            return Ok(false);
        }
        // looked at and claimed under one lock: a backup sees the set-up, or the set-up sees it
        let (_busy, _starting) = {
            let mut claims = self.installing.lock().unwrap();
            if let Some(work) = DataWork::of(&claims) {
                return Err(work.no_play());
            }
            let mut claim = |key: &str| Busy::claim_in(&self.installing, &mut claims, key);
            let Some(busy) = claim(&format!("pc:{path}")) else {
                return Err(PC_BUSY.into());
            };
            (busy, claim(&format!("{PLAY_CLAIM}{path}")))
        };
        installer.set_pc_raw_gamepads(self.settings.lock().unwrap().pc_raw_gamepads);
        installer
            .prepare_pc_game(Path::new(path), &log)
            .map(|_| true)
    }

    /// Try the base Windows components of a game again at once (BASE-RETRY): only those that
    /// failed. Refused with [`PC_BUSY`], and no `log` line, while a game runs or this game is being
    /// set up. `Ok(true)` when something was retried. Slow: run it on a thread.
    pub fn retry_pc_base(&self, path: &str, log: impl Fn(&str)) -> Result<bool, String> {
        let installer = self
            .pc_installer_of(path)
            .ok_or("this is not a Windows game")?;
        if self.playing.lock().unwrap().is_some() {
            return Err(PC_BUSY.into());
        }
        let Some(_busy) = Busy::claim(&self.installing, &format!("pc:{path}")) else {
            return Err(PC_BUSY.into());
        };
        installer.retry_pc_base(Path::new(path), &log)
    }

    /// The base Windows components of a game that failed, for the notice and the menu item.
    pub fn pc_base_status(&self, path: &str) -> crate::pcprofile::PcBaseStatus {
        self.pc_installer_of(path)
            .map(|i| i.pc_base_status(Path::new(path)))
            .unwrap_or_default()
    }

    /// Run the installer of the disc of a Windows game, which the user follows in its window, and
    /// make the program that it leaves the one that Play starts. Gives the name of that program.
    /// Slow (as long as the installer): run it on a thread. One at a time for a game.
    pub fn run_pc_installer(&self, path: &str, log: impl Fn(&str)) -> Result<String, String> {
        let rom_dir = self
            .settings
            .lock()
            .unwrap()
            .rom_dir
            .clone()
            .unwrap_or_default();
        let is_pc = detect::detect_system(Path::new(&rom_dir), Path::new(path))
            .is_some_and(|s| s.runtime == "wine");
        let installer = self
            .native_installer
            .as_ref()
            .filter(|_| is_pc)
            .ok_or("this is not a Windows game")?;
        if !installer.pc_ready() {
            return Err("Wine is not set up yet: press Play on a Windows game to get it".into());
        }
        let Some(_busy) = Busy::claim(&self.installing, &format!("pc:{path}")) else {
            return Err(PC_BUSY.into());
        };
        installer.run_pc_installer(Path::new(path), &log)
    }

    /// The installer of the runtime for Windows games, when `path` is a Windows game of the
    /// library.
    fn pc_installer_of(&self, path: &str) -> Option<&dyn NativeInstaller> {
        let rom_dir = self
            .settings
            .lock()
            .unwrap()
            .rom_dir
            .clone()
            .unwrap_or_default();
        let is_pc = detect::detect_system(Path::new(&rom_dir), Path::new(path))
            .is_some_and(|s| s.runtime == "wine");
        self.native_installer.as_deref().filter(|_| is_pc)
    }

    /// Open a tool of Wine (`registry`, `config`, `console`, `tasks`) in the Windows of a game that
    /// was set up already, to look into it. It opens in its own window and is not waited for.
    pub fn run_pc_tool(&self, path: &str, tool: &str) -> Result<(), String> {
        self.pc_installer_of(path)
            .ok_or("this is not a Windows game")?
            .run_pc_tool(Path::new(path), tool)
    }

    /// The drives of a Windows game besides `C:` that lead to a folder, as lower-case letters.
    pub fn pc_drives(&self, path: &str) -> Vec<String> {
        self.pc_installer_of(path)
            .map(|i| i.pc_drives(Path::new(path)))
            .unwrap_or_default()
    }

    /// A folder of a Windows game that shows what is in it (`c-drive`, `game` or `data`), when it
    /// exists.
    pub fn pc_folder(&self, path: &str, which: &str) -> Option<PathBuf> {
        self.pc_installer_of(path)?
            .pc_folder(Path::new(path), which)
    }

    /// What the person chose for a Windows game of the library.
    pub fn pc_profile(&self, path: &str) -> Option<PcProfile> {
        self.pc_installer_of(path)?.pc_profile(Path::new(path))
    }

    /// Keep what the person chose for a Windows game; its next start puts it into effect.
    pub fn set_pc_profile(&self, path: &str, profile: &PcProfile) -> Result<(), String> {
        profile.validate()?;
        self.pc_installer_of(path)
            .ok_or("this is not a Windows game")?
            .set_pc_profile(Path::new(path), profile)
    }

    /// The programs that can be started for a Windows game of the library (the likeliest first).
    pub fn pc_programs(&self, path: &str) -> Vec<PcProgram> {
        self.pc_installer_of(path)
            .map(|i| i.pc_programs(Path::new(path)))
            .unwrap_or_default()
    }

    /// The Windows path of a file of a Windows game that the person picked as its program.
    pub fn pc_program_from_file(&self, path: &str, file: &str) -> Result<String, String> {
        self.pc_installer_of(path)
            .ok_or("this is not a Windows game")?
            .pc_program_from_file(Path::new(path), Path::new(file))
    }

    /// The lists the choices of a Windows game are made from.
    pub fn pc_options(&self) -> PcOptions {
        let mut options = PcOptions::current();
        if let Some(installer) = &self.native_installer {
            options.archive_formats = installer.pc_archive_formats();
        }
        options
    }

    /// The Wine builds that can run a game.
    pub fn pc_engines(&self) -> Vec<PcEngine> {
        self.native_installer
            .as_ref()
            .map(|i| i.pc_engines())
            .unwrap_or_default()
    }

    /// Add the Wine in a folder as an engine.
    pub fn add_pc_engine(&self, folder: &str) -> Result<PcEngine, String> {
        self.native_installer
            .as_ref()
            .ok_or("this build cannot add engines")?
            .add_pc_engine(Path::new(folder))
    }

    /// Import Apple's Game Porting Toolkit (D3DMetal) from a `.dmg` or folder of the person's own.
    pub fn import_gptk(&self, source: &str) -> Result<String, String> {
        self.native_installer
            .as_ref()
            .ok_or("this build cannot import the Game Porting Toolkit")?
            .import_gptk(Path::new(source))
    }

    /// Import the Game Porting Toolkit if it is on the computer where people keep it, without
    /// being asked where: `Ok(None)` when it is imported already or not found.
    pub fn auto_import_gptk(&self) -> Result<Option<String>, String> {
        match self.native_installer.as_ref() {
            Some(n) => n.auto_import_gptk(),
            None => Ok(None),
        }
    }

    /// Take an engine that was added away.
    pub fn remove_pc_engine(&self, id: &str) -> Result<(), String> {
        self.native_installer
            .as_ref()
            .ok_or("this build cannot remove engines")?
            .remove_pc_engine(id)
    }

    /// What the app keeps on the disk, with the biggest first. Slow on a big library: run it off
    /// the main thread.
    pub fn storage_report(&self) -> crate::storage::StorageReport {
        self.native_installer
            .as_ref()
            .map(|n| n.storage_report(self.library_windows_games().as_deref()))
            .unwrap_or_default()
    }

    /// Clean one of the things the report says can be cleaned; the room it gave back.
    pub fn clean_storage(&self, name: &str) -> Result<u64, String> {
        self.native_installer
            .as_ref()
            .ok_or("this build cannot clean the disk")?
            .clean_storage(name, self.library_windows_games().as_deref())
    }

    /// Look at an installer file (it is not run) before the wizard goes on.
    pub fn inspect_pc_installer(&self, file: &str) -> Result<PcInstallerInfo, String> {
        self.native_installer
            .as_ref()
            .ok_or("this build cannot install Windows games")?
            .inspect_pc_installer(Path::new(file))
    }

    /// Install a Windows game from its installer, as the profile says, and add it to the
    /// library. Slow (as long as the installer): run it on a thread. One at a time.
    pub fn install_pc_game(
        &self,
        file: &str,
        profile: PcProfile,
        log: impl Fn(&str),
    ) -> Result<PcInstalled, String> {
        profile.validate()?;
        let installer = self
            .native_installer
            .as_ref()
            .ok_or("this build cannot install Windows games")?;
        if !self.settings.lock().unwrap().pc_install_agreed {
            return Err("Agree to the risk of running an installer first".into());
        }
        let Some(_busy) = Busy::claim(&self.installing, "pc-install") else {
            return Err(PC_BUSY.into());
        };
        if !installer.pc_ready() {
            installer.install_pc_runtime(&|line: &str| log(line))?;
        }
        let entry_dir = self.paths.roms_dir().join("pc");
        let installed = installer.install_pc_game(Path::new(file), &profile, &entry_dir, &log)?;
        self.stamp_added(Path::new(&installed.entry));
        Ok(installed)
    }

    /// Read the list of an archive and say what unpacking it takes (nothing is written).
    pub fn inspect_pc_archive(&self, file: &str) -> Result<ArchivePlan, ArchiveIssue> {
        self.native_installer
            .as_ref()
            .ok_or_else(archive_unavailable)?
            .inspect_pc_archive(Path::new(file))
    }

    /// Unpack an archive into a staging folder and decide what it holds. Slow: run it on a
    /// thread. One job at a time (`Busy`); `cancel_pc_archive` stops it.
    pub fn unpack_pc_archive(
        &self,
        file: &str,
        name: &str,
        progress: &(dyn Fn(&ArchiveProgress) + Sync),
    ) -> Result<ArchiveOutcome, ArchiveIssue> {
        let installer = self
            .native_installer
            .as_ref()
            .ok_or_else(archive_unavailable)?;
        let Some(_busy) = Busy::claim(&self.installing, "pc-install") else {
            return Err(ArchiveIssue::Busy);
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let _slot = CancelSlot::fill(&self.archive_cancel, cancel.clone());
        installer.unpack_pc_archive(Path::new(file), name, &cancel, progress)
    }

    /// Stop the archive unpack that runs (no argument: one job at a time).
    pub fn cancel_pc_archive(&self) {
        if let Some(flag) = self
            .archive_cancel
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            flag.store(true, Ordering::Relaxed);
        }
    }

    /// Start-up work of the archive wizard (lock and sweep of leftovers); returns at once.
    pub fn start_up(&self) {
        if let Some(installer) = &self.native_installer {
            installer.start_up();
        }
    }

    /// Whether an archive is being unpacked (the close guard of 3b asks).
    pub fn archive_job_running(&self) -> bool {
        self.archive_cancel
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_some()
    }

    /// Answer the question of `job` (the outcome `ask`) with `choice`, the `rel` of one of its
    /// rows. Short, but it reads a file: run it on a thread. `Busy` while an unpack or an install
    /// goes on; the question is then still open.
    pub fn resolve_pc_archive(
        &self,
        job: &str,
        choice: &str,
    ) -> Result<ArchiveOutcome, ArchiveIssue> {
        let installer = self
            .native_installer
            .as_ref()
            .ok_or_else(archive_unavailable)?;
        // before the installer is asked: it ends the question, whatever the answer
        let Some(_busy) = Busy::claim(&self.installing, "pc-install") else {
            return Err(ArchiveIssue::Busy);
        };
        installer.resolve_pc_archive(job, choice)
    }

    /// Remove the staging of a job that will not be installed.
    pub fn discard_pc_archive(&self, job: &str) {
        if let Some(installer) = &self.native_installer {
            installer.discard_pc_archive(job);
        }
    }

    /// Install what the unpacked archive of `job` holds (`pick` is the `rel` of its outcome),
    /// as the profile says, and add it to the library. Slow, like `install_pc_game`.
    pub fn install_pc_archive(
        &self,
        job: &str,
        pick: &str,
        profile: PcProfile,
        log: impl Fn(&str),
    ) -> Result<PcInstalled, PcInstallError> {
        let installer = self
            .native_installer
            .as_ref()
            .ok_or_else(archive_unavailable)?;
        if let Err(e) = profile.validate() {
            installer.discard_pc_archive(job);
            return Err(e.into());
        }
        if !self.settings.lock().unwrap().pc_install_agreed {
            installer.discard_pc_archive(job);
            return Err("Agree to the risk of running an installer first".into());
        }
        let Some(_busy) = Busy::claim(&self.installing, "pc-install") else {
            return Err(PC_BUSY.into());
        };
        if !installer.pc_ready() {
            if let Err(e) = installer.install_pc_runtime(&|line: &str| log(line)) {
                installer.discard_pc_archive(job);
                return Err(e.into());
            }
        }
        let entry_dir = self.paths.roms_dir().join("pc");
        let installed = installer.install_pc_archive(job, pick, &profile, &entry_dir, &log)?;
        self.stamp_added(Path::new(&installed.entry));
        Ok(installed)
    }

    /// End the installer that runs for the game `name` (the wizard's Cancel).
    pub fn cancel_pc_install(&self, name: &str) {
        if let Some(installer) = &self.native_installer {
            installer.cancel_pc_install(name);
        }
    }

    /// Start a Windows game from a disc image: made ready the first time (slow), then run
    /// under Wine like any other game of the library.
    fn launch_pc(&self, path: &str) -> Result<Option<Running>, String> {
        let installer = self
            .native_installer
            .as_ref()
            .ok_or("this build cannot run Windows games")?;
        if !installer.pc_ready() {
            return Err("Wine is not set up yet: press Play again to get it".into());
        }
        let title = Path::new(path)
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        let zoom = std::cell::Cell::new(false);
        let centre = std::cell::Cell::new(false);
        let dir = std::cell::RefCell::new(None);
        let prefix = std::cell::RefCell::new(None);
        let said = std::cell::RefCell::new(Vec::new());
        let mut running = self.begin(title, Some(path.to_string()), false, || {
            let spec = installer.prepare_pc_game(Path::new(path), &|line| {
                said.borrow_mut().push(line.to_string())
            })?;
            zoom.set(spec.zoom);
            centre.set(spec.centre);
            // the folder it is started in: the one asked for, else the program's own (as spawn_native)
            *dir.borrow_mut() = spec
                .cwd
                .clone()
                .or_else(|| spec.exe.parent().map(Path::to_path_buf));
            let own = spec.env.iter().find(|(name, _)| name == "WINEPREFIX");
            *prefix.borrow_mut() = own.map(|(_, path)| PathBuf::from(path));
            self.launcher.spawn_native(&spec)
        })?;
        if let Some(r) = running.as_mut() {
            r.zoom = zoom.get();
            r.centre = centre.get();
            r.program_dir = dir.into_inner();
            r.wine_prefix = prefix.into_inner();
            r.setup_lines = said.into_inner();
        }
        Ok(running)
    }

    // ---------- native games ----------

    /// The programs the user added to the library as games of their own.
    pub fn native_games(&self) -> Vec<NativeGame> {
        self.settings.lock().unwrap().native_games.clone()
    }

    /// The native games with when each was last started and how long it was played, from the
    /// bookkeeping under `native:<id>` (zeros for a game that never was).
    pub fn native_games_view(&self) -> Vec<NativeGameView> {
        let meta = self.meta.lock().unwrap();
        self.native_games()
            .into_iter()
            .map(|game| {
                let m = meta.get(&format!("native:{}", game.id));
                NativeGameView {
                    last_played: m.map_or(0, |m| m.last_played),
                    play_secs: m.map_or(0, |m| m.play_secs),
                    game,
                }
            })
            .collect()
    }

    /// Add a program (or change the one with the same name). `exe` must be a file that exists.
    pub fn add_native_game(
        &self,
        name: &str,
        exe: &str,
        args: Vec<String>,
    ) -> Result<NativeGame, String> {
        self.add_native_game_with(name, exe, args, None)
    }

    /// Like [`add_native_game`](App::add_native_game), with a picture for the library.
    pub fn add_native_game_with(
        &self,
        name: &str,
        exe: &str,
        args: Vec<String>,
        cover: Option<String>,
    ) -> Result<NativeGame, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("the game needs a name".into());
        }
        let id: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        check_program(exe)?;
        let game = NativeGame {
            id: id.trim_matches('-').to_string(),
            name: name.to_string(),
            exe: exe.to_string(),
            args,
            cover,
        };
        {
            let mut s = self.settings.lock().unwrap();
            match s.native_games.iter_mut().find(|g| g.id == game.id) {
                Some(existing) => *existing = game.clone(),
                None => s.native_games.push(game.clone()),
            }
        }
        self.save_settings();
        Ok(game)
    }

    /// Native games installed under `<data>/native/<folder>/` and not yet in the library, so
    /// the page can offer them instead of asking for paths. A folder is a game when it holds
    /// a `game.json`: `{"name": "...", "exe": "program", "args": ["--data", "{dir}/data"]}`.
    /// `exe` is relative to the folder and `{dir}` in an argument stands for the folder.
    pub fn found_native_games(&self) -> Vec<NativeGame> {
        let Ok(entries) = std::fs::read_dir(self.paths.native_dir()) else {
            return Vec::new();
        };
        let have = self.native_games();
        let mut found: Vec<NativeGame> = entries
            .flatten()
            .filter_map(|e| read_native_manifest(&e.path()))
            .filter(|g| !have.iter().any(|h| h.exe == g.exe))
            .collect();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        found
    }

    /// The programs the user could mean by a game folder (see `programs_in`): none when the
    /// folder holds nothing that can be run.
    pub fn programs_in_folder(&self, dir: &str) -> Result<Vec<NativeGame>, String> {
        let dir = Path::new(dir);
        if !dir.is_dir() {
            return Err(format!("{} is not a folder", dir.display()));
        }
        let found = programs_in(dir);
        if found.is_empty() {
            let disc = std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .any(|e| {
                    let ext = e
                        .path()
                        .extension()
                        .and_then(|x| x.to_str())
                        .map(str::to_lowercase);
                    matches!(ext.as_deref(), Some("iso" | "bin" | "cue" | "chd" | "img"))
                });
            return Err(if disc {
                "That folder holds a disc image, not a program: a disc needs a native port to \
                 play it. For Road Rash (PC) run scripts/build-road-rash.sh with the disc image. \
                 For a console game use Add games instead."
                    .into()
            } else {
                "No program found in that folder. Choose the folder of the game itself.".into()
            });
        }
        Ok(found)
    }

    /// The tools that building a native game needs and this computer lacks. An error when this
    /// build cannot set native games up.
    pub fn native_tools_missing(&self) -> Result<Vec<String>, String> {
        Ok(self
            .native_installer
            .as_ref()
            .ok_or("this build cannot set up native games")?
            .missing_tools())
    }

    /// Install the missing tools. Slow: run it on a thread.
    pub fn install_native_tools(&self, log: impl Fn(&str)) -> Result<(), String> {
        self.native_installer
            .as_ref()
            .ok_or("this build cannot set up native games")?
            .install_tools(&log)
    }

    /// Build the native Road Rash port from its source, import the disc the user has and add the
    /// game to the library. Slow: run it on a thread. One at a time.
    pub fn install_road_rash(&self, disc: &str, log: impl Fn(&str)) -> Result<NativeGame, String> {
        let installer = self
            .native_installer
            .as_ref()
            .ok_or("this build cannot set up native games")?;
        if !Path::new(disc).exists() {
            return Err(format!("{disc} is not there"));
        }
        if !self
            .installing
            .lock()
            .unwrap()
            .insert("native:road-rash".into())
        {
            return Err("Road Rash is already being installed".into());
        }
        let done = installer.install_road_rash(Path::new(disc), &log);
        self.installing.lock().unwrap().remove("native:road-rash");
        done?;
        let game = self
            .found_native_games()
            .into_iter()
            .find(|g| g.id == "road-rash")
            .ok_or("the build finished but the game is not where it should be")?;
        self.add_native_game_with(&game.name, &game.exe, game.args, game.cover)
    }

    /// The picture of a native game, when it has one inside the folder of native games (nothing
    /// else on the disk is read, and no more than 8 MB).
    pub fn native_cover(&self, id: &str) -> Option<Vec<u8>> {
        let cover = self
            .native_games()
            .into_iter()
            .find(|g| g.id == id)?
            .cover?;
        let (cover, root) = (
            std::fs::canonicalize(cover).ok()?,
            std::fs::canonicalize(self.paths.native_dir()).ok()?,
        );
        if !cover.starts_with(root) || std::fs::metadata(&cover).ok()?.len() > 8 << 20 {
            return None;
        }
        std::fs::read(cover).ok()
    }

    /// Take a program out of the library (the program itself is not touched).
    pub fn remove_native_game(&self, id: &str) {
        self.settings
            .lock()
            .unwrap()
            .native_games
            .retain(|g| g.id != id);
        self.save_settings();
    }

    /// Start a native game. `Ok(None)` means it already finished successfully.
    pub fn launch_native(&self, id: &str) -> Result<Option<Running>, String> {
        let game = self
            .native_games()
            .into_iter()
            .find(|g| g.id == id)
            .ok_or("unknown game")?;
        check_program(&game.exe)?;
        let key = format!("native:{}", game.id);
        self.begin(game.name.clone(), Some(key), false, || {
            self.launcher.spawn_native(&NativeSpec {
                exe: PathBuf::from(&game.exe),
                args: game.args.clone(),
                cwd: None,
                env: Vec::new(),
                stop: None,
                zoom: false,
                centre: false,
            })
        })
    }

    /// Run the fake test core so the app can be tried without any ROM.
    pub fn launch_demo(&self) -> Result<Option<Running>, String> {
        let core = self
            .locator
            .test_core()
            .ok_or("test core not built. Run `make build` first.")?;
        let rom = self.store.ensure_demo_rom()?;
        self.start(&core, &rom, None, None, "")
    }

    fn start(
        &self,
        core: &Path,
        rom: &Path,
        track: Option<String>,
        load_slot: Option<u8>,
        system: &str,
    ) -> Result<Option<Running>, String> {
        let runner = self
            .locator
            .runner()
            .ok_or("vuretro-runner not found. Run `make build` first.")?;
        let name = rom
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "a game".into());
        self.begin(name, track, true, || {
            self.launcher.spawn(&LaunchSpec {
                runner,
                core: core.to_path_buf(),
                rom: rom.to_path_buf(),
                system_dir: self.paths.system_dir(),
                load_slot,
                system: system.to_string(),
            })
        })
    }

    /// Take the one place for a game, start it with `spawn` and watch its first moments.
    /// `reports` says whether the process tells when it is up (a runner does, a native
    /// program does not, and is not waited for).
    fn begin(
        &self,
        name: String,
        track: Option<String>,
        reports: bool,
        spawn: impl FnOnce() -> Result<Box<dyn GameProcess>, String>,
    ) -> Result<Option<Running>, String> {
        // One game at a time: two windows would fight over the sound, the gamepad and the
        // saves of the same game. The place is taken before the game starts, so two quick
        // presses of Play cannot both get through.
        {
            let mut playing = self.playing.lock().unwrap();
            if let Some(open) = playing.as_ref() {
                return Err(format!(
                    "{} is already open. Close it before you open another game.",
                    open.title
                ));
            }
            if let Some(work) = DataWork::of(&self.installing.lock().unwrap()) {
                return Err(work.no_play());
            }
            *playing = Some(InSlot {
                title: name,
                key: track.clone(),
                open: false,
            });
            self.stop_requested.store(false, Ordering::SeqCst);
        }
        // The place is given back on every way out, a panic included (TA conformance STEAM-1
        // slice 3, S5): only a game handed over as `Running` keeps it.
        struct Slot<'a>(&'a Mutex<Option<InSlot>>, bool);
        impl Drop for Slot<'_> {
            fn drop(&mut self) {
                if self.1 {
                    *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
                }
            }
        }
        let mut slot = Slot(&self.playing, true);
        let mut process = spawn()?;

        // Failing fast (missing BIOS, bad file) should be reported, not silently ignored. The
        // game is up as soon as it says so; one that says nothing is given a moment.
        let started = Instant::now();
        let mut early = Vec::new();
        loop {
            let mut ready = false;
            for event in process.events() {
                if matches!(event, Event::Ready { .. }) {
                    ready = true;
                } else {
                    early.push(event);
                }
            }
            let polled = process.poll();
            let exit = polled?;
            if let Some(exit) = exit {
                return if exit.success {
                    Ok(None)
                } else {
                    Err(exit.detail)
                };
            }
            let grace = if reports {
                self.launch_grace
            } else {
                NATIVE_GRACE.min(self.launch_grace)
            };
            if ready || started.elapsed() >= grace {
                break;
            }
            std::thread::sleep(LAUNCH_POLL.min(self.launch_grace));
        }

        if let Some(key) = &track {
            self.meta
                .lock()
                .unwrap()
                .entry(key.clone())
                .or_default()
                .last_played = now();
        }
        self.save_meta();
        let mut running = Running {
            process,
            track,
            started,
            played_secs: None,
            pending: Vec::new(),
            zoom: false,
            centre: false,
            program_dir: None,
            wine_prefix: None,
            setup_lines: Vec::new(),
        };
        for event in &early {
            running.note(event);
        }
        running.pending = early;
        if let Some(game) = self.playing.lock().unwrap().as_mut() {
            game.open = true;
        }
        slot.1 = false;
        Ok(Some(running))
    }

    /// Block until the game ends, then add its play time to the library.
    pub fn wait_for_exit(&self, mut running: Running) {
        running.process.wait();
        for event in running.process.events() {
            running.note(&event);
        }
        self.finish(running);
    }

    /// Like [`wait_for_exit`](App::wait_for_exit), but hands `on_event` everything the game
    /// reports while it plays (save slots used, screenshots, play time), as it happens. Says how it
    /// ended: a Windows game that closed by itself right after it started is a quick exit, and its
    /// log gets a line that says so (PC-QUICKEXIT-1).
    pub fn watch(&self, mut running: Running, mut on_event: impl FnMut(&Event)) -> Ended {
        for event in std::mem::take(&mut running.pending) {
            on_event(&event);
        }
        // the person asked it to stop (the Stop button or the stop keys): never a quick exit
        let mut stopped = false;
        // when it was seen to end by itself, and its exit code
        let mut ended: Option<(Instant, Option<i32>)> = None;
        loop {
            if self.stop_requested.swap(false, Ordering::SeqCst) {
                stopped = true;
                running.process.stop();
            }
            for event in running.process.events() {
                running.note(&event);
                on_event(&event);
            }
            match running.process.poll() {
                Ok(None) => std::thread::sleep(WATCH_POLL),
                Ok(Some(exit)) => {
                    ended = Some((Instant::now(), exit.code));
                    break;
                }
                // no longer possible to ask: it is over, but not known to have ended by itself
                Err(_) => break,
            }
        }
        running.process.wait();
        for event in running.process.events() {
            running.note(&event);
            on_event(&event);
        }
        // Stop pressed just as it ended counts as a stop (and leaves no stale request behind)
        stopped |= self.stop_requested.swap(false, Ordering::SeqCst);
        // checked before the place is freed: no other launch can make a new log meanwhile
        let quick_exit = self.quick_exit(&running, ended, stopped);
        self.finish(running);
        Ended { quick_exit }
    }

    /// Whether a Windows game ended by itself right after it started, and why; the line that says
    /// so is added to its log. Reads one folder's names and the end of the app's own log, nothing
    /// else, and only after such an end.
    fn quick_exit(
        &self,
        running: &Running,
        ended: Option<(Instant, Option<i32>)>,
        stopped: bool,
    ) -> Option<quickexit::QuickExit> {
        let dir = running.program_dir.as_ref()?;
        let (at, code) = ended?;
        // a game followed by its own processes (Steam) knows how long it ran; the others are timed
        // from their start
        let run = running
            .process
            .ran_for()
            .unwrap_or_else(|| at.saturating_duration_since(running.started));
        if !quickexit::is_quick(run, stopped, self.quick_exit_after) {
            return None;
        }
        let log = self.paths.native_log();
        let cause = quickexit::inspect(dir, &log);
        // the message is shown even when the log cannot be written to
        let _ = quickexit::append_line(&log, &quickexit::log_line(run, code, &cause));
        Some(quickexit::QuickExit {
            game: running.track.clone().unwrap_or_default(),
            run_secs: run.as_secs(),
            cause,
            log,
        })
    }

    /// Ask the open game to end (a Windows game has no window to close). `false` when no game
    /// is open.
    pub fn stop_game(&self) -> bool {
        let open = self.playing.lock().unwrap().is_some();
        if open {
            self.stop_requested.store(true, Ordering::SeqCst);
        }
        open
    }

    /// The game is over: free the place and add the play time. The time is what the runner
    /// counted (the game running, not paused); a runner that reported none is timed from here.
    fn finish(&self, running: Running) {
        // The place is free only after the play time is saved: a restore that began in between
        // would have its library replaced by the one in memory. Freed after a panic too.
        struct Over<'a>(&'a App);
        impl Drop for Over<'_> {
            fn drop(&mut self) {
                *self.0.playing.lock().unwrap_or_else(|e| e.into_inner()) = None;
                self.0.steam_watch.forget_open();
            }
        }
        let _over = Over(self);
        if let Some(key) = running.track {
            let secs = running
                .played_secs
                .or_else(|| running.process.ran_for().map(|d| d.as_secs()))
                .unwrap_or_else(|| running.started.elapsed().as_secs());
            self.meta.lock().unwrap().entry(key).or_default().play_secs += secs;
            self.save_meta();
        }
    }
}

#[cfg(test)]
mod busy_tests {
    use super::*;

    #[test]
    fn a_claim_is_given_back_however_the_work_ended() {
        let set = Mutex::new(HashSet::new());
        {
            let first = Busy::claim(&set, "pc:/a.iso");
            assert!(first.is_some());
            assert!(Busy::claim(&set, "pc:/a.iso").is_none(), "one at a time");
            assert!(
                Busy::claim(&set, "pc:/b.iso").is_some(),
                "another game is free"
            );
        }
        assert!(
            Busy::claim(&set, "pc:/a.iso").is_some(),
            "given back when dropped"
        );
        // work that panicked gives it back too, though the lock is poisoned by then
        let shared = std::sync::Arc::new(Mutex::new(HashSet::new()));
        let inner = shared.clone();
        let _ = std::thread::spawn(move || {
            let _busy = Busy::claim(&inner, "k").unwrap();
            let _held = inner.lock().unwrap();
            panic!("the work failed");
        })
        .join();
        assert!(shared.lock().is_err(), "the lock is poisoned");
        let set = shared.lock().unwrap_or_else(|e| e.into_inner());
        assert!(!set.contains("k"));
    }
}
