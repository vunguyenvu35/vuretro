use crate::scan::{scan_listed, GameEntry, Listing};
use std::ffi::OsString;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use vuretro_core::paths::Paths;
use vuretro_core::ports::{NativeInstaller, NativeSpec};

/// Where the source of the native port is fetched from, and nowhere else.
const REPO: &str = "https://github.com/arkits/road-rash";

/// Where a program started from the dock does not look: the folders of Homebrew and the like.
const EXTRA_PATH: &[&str] = &[
    "/opt/homebrew/bin",
    "/opt/homebrew/sbin",
    "/usr/local/bin",
    "/usr/bin",
    "/bin",
    "/usr/sbin",
    "/sbin",
];

/// The search path of the programs we start: the one we have and the usual extra ones.
pub(super) fn search_path() -> OsString {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(EXTRA_PATH.iter().map(PathBuf::from));
    // every folder once, in the order they were first named
    let mut seen = std::collections::HashSet::new();
    dirs.retain(|d| seen.insert(d.clone()));
    std::env::join_paths(dirs).unwrap_or_default()
}

/// A program of that name on the search path.
pub(super) fn find_tool(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&search_path())
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

/// Whether the SDL 3 library the port draws and plays with is installed.
fn has_sdl3() -> bool {
    let libs = [
        "/opt/homebrew/lib",
        "/usr/local/lib",
        "/usr/lib",
        "/usr/lib64",
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
    ];
    libs.iter().any(|d| {
        std::fs::read_dir(d).is_ok_and(|rd| {
            rd.flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("libSDL3."))
        })
    })
}

/// The text of the `game.json` that makes the installed port show up as a game.
fn manifest(cover: Option<&str>) -> String {
    let mut m = serde_json::json!({
        "name": "Road Rash",
        "exe": "rr-game",
        "args": ["--assets", "{dir}/ROADRASH"],
    });
    if let Some(c) = cover {
        m["cover"] = serde_json::Value::String(c.to_string());
    }
    m.to_string()
}

/// Run a command, passing on every line it prints (output and errors alike) to `log`. On
/// failure the error holds the last lines it printed.
pub(super) fn run(cmd: &mut Command, log: &dyn Fn(&str)) -> Result<(), String> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    let mut child = cmd
        .env("PATH", search_path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {program}: {e}"))?;
    let (to, lines) = channel::<String>();
    let readers: Vec<_> = [
        child
            .stdout
            .take()
            .map(|o| (Box::new(o) as Box<dyn std::io::Read + Send>, to.clone())),
        child
            .stderr
            .take()
            .map(|o| (Box::new(o) as Box<dyn std::io::Read + Send>, to.clone())),
    ]
    .into_iter()
    .flatten()
    .map(|(out, to)| {
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if to.send(line).is_err() {
                    break;
                }
            }
        })
    })
    .collect();
    drop(to);
    let mut last: Vec<String> = Vec::new();
    for line in lines {
        let line = line.trim_end().to_string();
        if !line.is_empty() {
            log(&line);
            last.push(line);
            if last.len() > 6 {
                last.remove(0);
            }
        }
    }
    for r in readers {
        let _ = r.join();
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} failed ({status}): {}", last.join(" / ")))
    }
}

/// Builds the native Road Rash port from its source into `<data dir>/native/road-rash`.
pub struct RoadRashInstaller {
    paths: Paths,
    /// The Dock icon of Windows games: 256x256 red, green, blue, alpha bytes.
    pc_icon: Option<Vec<u8>>,
    /// Gamepads of Windows games are raw HID devices, not SDL ones (see the setting).
    raw_gamepads: std::sync::atomic::AtomicBool,
    /// Archives that were unpacked and wait to be installed or discarded (WIZ-ARCHIVE), by job.
    jobs: std::sync::Mutex<std::collections::HashMap<String, crate::archive::job::Job>>,
    /// Archives that were unpacked and wait for an answer (4b), by job. Apart from `jobs`, so that
    /// nothing can install one. Locked before `jobs` when both are.
    asking: std::sync::Mutex<std::collections::HashMap<String, crate::archive::job::Question>>,
    /// Why the library was not known completely at the last look, as the log has it.
    unread: std::sync::Mutex<Option<String>>,
    /// The staging lock of this app instance (WIZ-ARCHIVE 3b), taken by `start_up`.
    staging_lock: std::sync::Mutex<StagingLockState>,
    /// Closed while the start-up sweep runs; an unpack waits for it.
    sweep_gate: crate::archive::sweep::Gate,
}

/// Who holds the staging lock.
enum StagingLockState {
    /// `start_up` did not run (tools and tests): nothing is blocked.
    NotTaken,
    /// Kept for the life of the installer: the lock is given back when it is dropped.
    Held(#[allow(dead_code)] std::sync::Arc<crate::archive::sweep::StagingLock>),
    /// Another app instance holds it: this one does not sweep and does not stage.
    Contended,
    /// The lock file cannot be opened: no sweep; staging is left to fail on its own.
    Unavailable,
}

/// Whether the wizard offers archives: on since the page (5a) and the unpack are in.
const ARCHIVE_FORMATS_VISIBLE: bool = true;

/// The archive formats to offer (none when not visible).
fn archive_formats(visible: bool) -> Vec<String> {
    if visible {
        crate::unpack::SUPPORTED
            .iter()
            .map(|s| s.to_string())
            .collect()
    } else {
        Vec::new()
    }
}

/// The names of the games of the library, as the installer's own rule has them.
struct LibraryNames<'a> {
    paths: &'a Paths,
    entry_dir: PathBuf,
}

impl crate::archive::job::Names for LibraryNames<'_> {
    fn taken(&self, name: &str) -> bool {
        super::wine_installer::name_taken(self.paths, &self.entry_dir, name)
    }

    fn destination(&self, name: &str) -> PathBuf {
        super::wine_installer::game_folder(self.paths, &self.entry_dir, name)
    }
}

/// Why the games of `folder` are not all known, for the log: the folder or link, and the kind of
/// error. `None` when they are.
fn unread(folder: &Path, listing: Listing, may_be_empty: bool) -> Option<String> {
    let (path, why) = match listing {
        Listing::Whole => return None,
        Listing::Empty if may_be_empty => return None,
        Listing::Empty => (folder.to_path_buf(), "no file in it".to_string()),
        Listing::Not(path, error) => (path, super::store::error_kind(&error)),
    };
    let shown = crate::saves::from_home(&path);
    // a name cannot begin a line of its own
    let shown = shown.to_string_lossy().replace(char::is_control, "?");
    Some(format!("{shown}, {why}"))
}

/// The games in the app's own library and in the linked folder. An error: they are not all known, with
/// the reason for the log when a folder is it.
fn known_games(paths: &Paths) -> Result<Vec<GameEntry>, Option<String>> {
    if super::storage::link_is_unsaved(paths) {
        return Err(None);
    }
    let linked = super::store::linked_folder_on_disk(paths)
        .ok_or(None)?
        .map(PathBuf::from);
    let roms = paths.roms_dir();
    let (mut games, listing) = scan_listed(&roms);
    // an empty library of its own is normal for someone who links a folder
    let mut reason = unread(&roms, listing, linked.is_some());
    if let Some(linked) = &linked {
        let (more, listing) = scan_listed(linked);
        games.extend(more);
        reason = reason.or_else(|| unread(linked, listing, false));
    }
    match reason {
        None => Ok(games),
        reason => Err(reason),
    }
}

/// Whether the games are all known and none uses the folder `native/pc/<id>`: only then Disk space
/// offers that folder for cleaning.
pub(super) fn surely_unused(paths: &Paths, id: &str) -> bool {
    known_games(paths).is_ok_and(|games| {
        !games
            .iter()
            .any(|g| g.system == "windows" && super::wine_installer::game_id(&g.path) == id)
    })
}

impl RoadRashInstaller {
    pub fn new(paths: Paths) -> Self {
        RoadRashInstaller {
            paths,
            pc_icon: None,
            raw_gamepads: std::sync::atomic::AtomicBool::new(false),
            jobs: std::sync::Mutex::new(std::collections::HashMap::new()),
            asking: std::sync::Mutex::new(std::collections::HashMap::new()),
            unread: std::sync::Mutex::new(None),
            staging_lock: std::sync::Mutex::new(StagingLockState::NotTaken),
            sweep_gate: crate::archive::sweep::Gate::new(),
        }
    }

    /// The files of the Windows games of the library as it is now, on the disk and in `library_pc`, and
    /// whether they are all known. They are not when a game that is there could look removed: the
    /// settings file on the disk does not say for certain which folder is linked (SEC-AUDIT-1.3, R14),
    /// the app's own library or that folder cannot be read whole (SCAN-UNREADABLE-1), or one of them
    /// has a Windows game that is not among `library_pc`. Nor are they while a linked folder waits to
    /// be saved (R16).
    fn windows_games(&self, library_pc: Option<&[PathBuf]>) -> (Vec<PathBuf>, bool) {
        let known = match known_games(&self.paths) {
            Ok(games) => games,
            Err(reason) => {
                if reason.is_some() {
                    self.tell_unread(reason);
                }
                return (Vec::new(), false);
            }
        };
        self.tell_unread(None);
        let Some(library) = library_pc else {
            return (Vec::new(), false);
        };
        let listed: std::collections::HashSet<&PathBuf> = library.iter().collect();
        let mut games = library.to_vec();
        games.extend(
            known
                .into_iter()
                .filter(|g| g.system == "windows" && !listed.contains(&g.path))
                .map(|g| g.path),
        );
        let whole = games.len() == library.len();
        (games, whole)
    }

    /// One line in `logs/data.log` when the reason is another one than the last time.
    fn tell_unread(&self, reason: Option<String>) {
        let mut told = self.unread.lock().unwrap_or_else(|e| e.into_inner());
        if *told == reason {
            return;
        }
        if let Some(reason) = &reason {
            let time = httpdate::fmt_http_date(std::time::SystemTime::now());
            let line = format!("{time} library not known: {reason}\n");
            if super::store::append_log(&self.paths, &line).is_err() {
                return; // tried again at the next look
            }
        }
        *told = reason;
    }

    /// Return when the start-up sweep is over (tests and the unpack wait for it).
    pub fn wait_for_sweep(&self) {
        self.sweep_gate.wait();
    }

    /// Take an unpacked archive that waits, away from the table.
    fn take_job(&self, job: &str) -> Option<crate::archive::job::Job> {
        self.jobs.lock().unwrap().remove(job)
    }

    /// The archives that wait for an answer. A panic while a file was read does not close them.
    fn questions(
        &self,
    ) -> std::sync::MutexGuard<'_, std::collections::HashMap<String, crate::archive::job::Question>>
    {
        self.asking.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Answer a question; `info` reads the staged installer or disc.
    fn answer_with(
        &self,
        job: &str,
        choice: &str,
        info: &dyn Fn(&Path) -> Result<vuretro_core::pcprofile::PcInstallerInfo, String>,
    ) -> Result<vuretro_core::pcprofile::ArchiveOutcome, vuretro_core::pcprofile::ArchiveIssue>
    {
        // held until the job is in its new place: a discard that comes meanwhile finds it there
        let mut asking = self.questions();
        let Some(question) = asking.remove(job) else {
            return Err(vuretro_core::pcprofile::ArchiveIssue::Io {
                detail: "this unpacked archive is not there any more: choose the file again".into(),
            });
        };
        let (outcome, job) = crate::archive::job::resolve(question, choice, info)?;
        self.jobs
            .lock()
            .unwrap()
            .insert(job.staging.job().to_string(), job);
        Ok(outcome)
    }

    /// The icon that Windows games get in the Dock (256x256 pixels of red, green, blue and alpha
    /// bytes), instead of one drawn from the icon inside the game's program.
    pub fn with_pc_icon(mut self, rgba: Vec<u8>) -> Self {
        self.pc_icon = Some(rgba);
        self
    }
}

impl NativeInstaller for RoadRashInstaller {
    fn missing_tools(&self) -> Vec<String> {
        let mut missing = Vec::new();
        if find_tool("git").is_none() {
            missing.push("git".to_string());
        }
        if find_tool("cmake").is_none() {
            missing.push("cmake".to_string());
        }
        if ["c++", "clang++", "g++"]
            .iter()
            .all(|c| find_tool(c).is_none())
        {
            missing.push("a C++ compiler".to_string());
        }
        if !has_sdl3() {
            missing.push("SDL3".to_string());
        }
        missing
    }

    fn install_tools(&self, log: &dyn Fn(&str)) -> Result<(), String> {
        if cfg!(windows) {
            return Err("Setting the tools up is not done for Windows yet".into());
        }
        if !cfg!(target_os = "macos") {
            return Err("Install git, cmake, a C++ compiler and SDL 3 with your package manager (SDL 3 is recent: a newer release of your distribution may be needed)".into());
        }
        let missing = self.missing_tools();
        if missing.iter().any(|m| m == "git" || m == "a C++ compiler") {
            return Err("Install the command line tools of Apple first: run `xcode-select --install` in a terminal".into());
        }
        let packages: Vec<&str> = missing
            .iter()
            .filter_map(|m| match m.as_str() {
                "cmake" => Some("cmake"),
                "SDL3" => Some("sdl3"),
                _ => None,
            })
            .collect();
        if packages.is_empty() {
            return Ok(());
        }
        let brew =
            find_tool("brew").ok_or("Homebrew is needed to install them: see https://brew.sh")?;
        log(&format!("brew install {}", packages.join(" ")));
        run(Command::new(brew).arg("install").args(&packages), log)
    }

    fn pc_ready(&self) -> bool {
        super::wine_installer::ready(&self.paths)
    }

    fn install_pc_runtime(&self, log: &dyn Fn(&str)) -> Result<(), String> {
        super::wine_installer::install_runtime(&self.paths, log)
    }

    fn run_pc_installer(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<String, String> {
        super::wine_installer::run_installer(&self.paths, disc, self.pc_icon.as_deref(), log)
    }

    fn pc_profile(&self, disc: &Path) -> Option<vuretro_core::pcprofile::PcProfile> {
        super::pc_profile::read(&super::wine_installer::game_root(&self.paths, disc))
    }

    fn set_pc_profile(
        &self,
        disc: &Path,
        profile: &vuretro_core::pcprofile::PcProfile,
    ) -> Result<(), String> {
        super::pc_profile::write(
            &super::wine_installer::game_root(&self.paths, disc),
            profile,
        )
    }

    fn inspect_pc_installer(
        &self,
        file: &Path,
    ) -> Result<vuretro_core::pcprofile::PcInstallerInfo, String> {
        let mut info = super::wine_installer::inspect_installer(file)?;
        // the name offered is one that no game of the library has (the entries are in `pc`)
        info.name = super::wine_installer::unique_name(
            &self.paths,
            &self.paths.roms_dir().join("pc"),
            &info.name,
        );
        Ok(info)
    }

    fn install_pc_game(
        &self,
        file: &Path,
        profile: &vuretro_core::pcprofile::PcProfile,
        entry_dir: &Path,
        log: &dyn Fn(&str),
    ) -> Result<vuretro_core::pcprofile::PcInstalled, String> {
        // the start-up sweep removes `.iso-*`: never run an install beside it
        self.sweep_gate.wait();
        super::wine_installer::install_game(&self.paths, file, profile, entry_dir, log)
    }

    fn cancel_pc_install(&self, name: &str) {
        super::wine_installer::cancel_install(&self.paths, name);
    }

    fn inspect_pc_archive(
        &self,
        file: &Path,
    ) -> Result<vuretro_core::pcprofile::ArchivePlan, vuretro_core::pcprofile::ArchiveIssue> {
        let names = LibraryNames {
            paths: &self.paths,
            entry_dir: self.paths.roms_dir().join("pc"),
        };
        let pc_dir = self.paths.native_dir().join("pc");
        let env = crate::archive::job::Env {
            pc_dir: &pc_dir,
            free: &crate::archive::staging::SysinfoFreeSpace,
            vols: &crate::archive::staging::RealVolumes,
            names: &names,
            app: env!("CARGO_PKG_VERSION"),
        };
        crate::archive::job::inspect(&env, file)
    }

    fn start_up(&self) {
        use crate::archive::sweep::{sweep, take_lock, Locked};
        let mut state = self.staging_lock.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(*state, StagingLockState::Held(_)) {
            return;
        }
        let pc_dir = self.paths.native_dir().join("pc");
        match take_lock(&pc_dir) {
            Ok(Locked::Held(lock)) => {
                let lock = std::sync::Arc::new(lock);
                *state = StagingLockState::Held(lock.clone());
                // closed here, not in the thread: no unpack can slip in before the sweep starts
                let hold = self.sweep_gate.hold();
                std::thread::spawn(move || {
                    sweep(&pc_dir, &lock);
                    drop(lock);
                    drop(hold);
                });
            }
            Ok(Locked::Contended) => {
                log::info!("another vuretro holds the staging lock: no cleanup, no unpacking here");
                *state = StagingLockState::Contended;
            }
            Err(e) => {
                log::warn!("cannot open the staging lock: {e}");
                *state = StagingLockState::Unavailable;
            }
        }
    }

    fn unpack_pc_archive(
        &self,
        file: &Path,
        name: &str,
        cancel: &std::sync::atomic::AtomicBool,
        progress: &(dyn Fn(&vuretro_core::pcprofile::ArchiveProgress) + Sync),
    ) -> Result<vuretro_core::pcprofile::ArchiveOutcome, vuretro_core::pcprofile::ArchiveIssue>
    {
        use crate::archive::job::Waiting;
        if matches!(
            *self.staging_lock.lock().unwrap_or_else(|e| e.into_inner()),
            StagingLockState::Contended
        ) {
            return Err(vuretro_core::pcprofile::ArchiveIssue::Busy);
        }
        self.sweep_gate.wait();
        // a job that was never installed or discarded is not coming back: one at a time
        let stale: Vec<_> = self.jobs.lock().unwrap().drain().map(|(_, j)| j).collect();
        for job in stale {
            job.discard();
        }
        let unanswered: Vec<_> = self.questions().drain().map(|(_, q)| q).collect();
        for question in unanswered {
            question.discard();
        }
        let names = LibraryNames {
            paths: &self.paths,
            entry_dir: self.paths.roms_dir().join("pc"),
        };
        let pc_dir = self.paths.native_dir().join("pc");
        let env = crate::archive::job::Env {
            pc_dir: &pc_dir,
            free: &crate::archive::staging::SysinfoFreeSpace,
            vols: &crate::archive::staging::RealVolumes,
            names: &names,
            app: env!("CARGO_PKG_VERSION"),
        };
        let (outcome, waiting) = crate::archive::job::unpack(
            &env,
            file,
            name,
            cancel,
            progress,
            &super::wine_installer::looks_like_installer,
            &super::wine_installer::inspect_installer,
        )?;
        match waiting {
            Waiting::Job(job) => {
                let id = job.staging.job().to_string();
                self.jobs.lock().unwrap().insert(id, job);
            }
            Waiting::Question(question) => {
                let id = question.staging.job().to_string();
                self.questions().insert(id, question);
            }
        }
        Ok(outcome)
    }

    fn resolve_pc_archive(
        &self,
        job: &str,
        choice: &str,
    ) -> Result<vuretro_core::pcprofile::ArchiveOutcome, vuretro_core::pcprofile::ArchiveIssue>
    {
        self.answer_with(job, choice, &super::wine_installer::inspect_installer)
    }

    fn discard_pc_archive(&self, job: &str) {
        let question = self.questions().remove(job);
        if let Some(question) = question {
            question.discard();
        }
        if let Some(job) = self.take_job(job) {
            job.discard();
        }
    }

    fn install_pc_archive(
        &self,
        job: &str,
        pick: &str,
        profile: &vuretro_core::pcprofile::PcProfile,
        entry_dir: &Path,
        log: &dyn Fn(&str),
    ) -> Result<vuretro_core::pcprofile::PcInstalled, vuretro_core::pcprofile::PcInstallError> {
        // installer and disc outcomes also unpack a disc beside the games (`.iso-*`)
        self.sweep_gate.wait();
        let Some(job) = self.take_job(job) else {
            return Err(
                "this unpacked archive is not there any more: choose the file again".into(),
            );
        };
        super::wine_installer::install_from_job(
            &self.paths,
            &job,
            pick,
            profile,
            entry_dir,
            &crate::archive::staging::RealVolumes,
            log,
        )
    }

    fn pc_archive_formats(&self) -> Vec<String> {
        archive_formats(ARCHIVE_FORMATS_VISIBLE)
    }

    fn remove_pc_game(&self, entry: &Path) -> Result<(), String> {
        super::wine_installer::remove_installed(&self.paths, entry)
    }

    fn pc_programs(&self, disc: &Path) -> Vec<vuretro_core::pcprofile::PcProgram> {
        super::wine_installer::list_programs(&self.paths, disc)
    }

    fn pc_program_from_file(&self, disc: &Path, file: &Path) -> Result<String, String> {
        super::wine_installer::program_from_file(&self.paths, disc, file)
    }

    fn pc_engines(&self) -> Vec<vuretro_core::pcprofile::PcEngine> {
        super::engines::list(&self.paths)
    }

    fn add_pc_engine(&self, folder: &Path) -> Result<vuretro_core::pcprofile::PcEngine, String> {
        super::engines::add(&self.paths, folder)
    }

    fn import_gptk(&self, source: &Path) -> Result<String, String> {
        super::gptk::import(&self.paths, source)
    }

    fn auto_import_gptk(&self) -> Result<Option<String>, String> {
        super::gptk::auto_import(&self.paths).transpose()
    }

    fn remove_pc_engine(&self, id: &str) -> Result<(), String> {
        super::engines::remove(&self.paths, id)
    }

    fn storage_report(
        &self,
        library_pc: Option<&[std::path::PathBuf]>,
    ) -> vuretro_core::storage::StorageReport {
        super::storage::report_with(&self.paths, &|| self.windows_games(library_pc))
    }

    fn clean_storage(
        &self,
        name: &str,
        library_pc: Option<&[std::path::PathBuf]>,
    ) -> Result<u64, String> {
        let freed =
            super::storage::clean_with(&self.paths, name, &|| self.windows_games(library_pc))?;
        if name == "logs" {
            // the reason went with the log: the next look tells it again
            *self.unread.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        Ok(freed)
    }

    fn run_pc_tool(&self, disc: &Path, tool: &str) -> Result<(), String> {
        super::wine_installer::run_tool(&self.paths, disc, tool)
    }

    fn pc_drives(&self, disc: &Path) -> Vec<String> {
        super::wine_installer::pc_drives(&self.paths, disc)
    }

    fn pc_folder(&self, disc: &Path, which: &str) -> Option<std::path::PathBuf> {
        super::wine_installer::tool_folder(&self.paths, disc, which)
    }

    fn prepare_pc_game(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<NativeSpec, String> {
        super::wine_installer::prepare_with(
            &self.paths,
            disc,
            self.pc_icon.as_deref(),
            self.raw_gamepads.load(std::sync::atomic::Ordering::Relaxed),
            log,
        )
    }

    fn retry_pc_base(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<bool, String> {
        super::wine_installer::retry_base(&self.paths, disc, log)
    }

    fn pc_base_status(&self, disc: &Path) -> vuretro_core::pcprofile::PcBaseStatus {
        super::wine_installer::base_status(&self.paths, disc)
    }

    fn set_pc_raw_gamepads(&self, raw: bool) {
        self.raw_gamepads
            .store(raw, std::sync::atomic::Ordering::Relaxed);
    }

    fn install_road_rash(&self, disc: &Path, log: &dyn Fn(&str)) -> Result<(), String> {
        if cfg!(windows) {
            return Err("Building the port is not done for Windows yet".into());
        }
        let missing = self.missing_tools();
        if !missing.is_empty() {
            return Err(format!("these are missing first: {}", missing.join(", ")));
        }
        let (git, cmake) = (
            find_tool("git").ok_or("git is missing")?,
            find_tool("cmake").ok_or("cmake is missing")?,
        );
        let out = self.paths.native_dir().join("road-rash");
        let src = self.paths.native_dir().join("road-rash-src");
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;

        log("1/4 Fetching the source of the port");
        if src.join(".git").is_dir() {
            run(
                Command::new(&git)
                    .arg("-C")
                    .arg(&src)
                    .args(["pull", "--ff-only"]),
                log,
            )?;
        } else {
            run(
                Command::new(&git)
                    .args(["clone", "--depth", "1", REPO])
                    .arg(&src),
                log,
            )?;
        }

        log("2/4 Setting the build up");
        let build = src.join("build");
        let mut configure = Command::new(&cmake);
        configure
            .arg("-S")
            .arg(&src)
            .arg("-B")
            .arg(&build)
            .arg("-DCMAKE_BUILD_TYPE=Release");
        let prefixes: Vec<&str> = ["/opt/homebrew", "/usr/local"]
            .into_iter()
            .filter(|p| Path::new(p).is_dir())
            .collect();
        if !prefixes.is_empty() {
            configure.arg(format!("-DCMAKE_PREFIX_PATH={}", prefixes.join(";")));
        }
        run(&mut configure, log)?;

        log("3/4 Building the game (a few minutes)");
        let jobs = std::thread::available_parallelism().map_or(4, |n| n.get());
        run(
            Command::new(&cmake)
                .arg("--build")
                .arg(&build)
                .args(["--target", "rr-game", "rr-import", "--parallel"])
                .arg(jobs.to_string()),
            log,
        )?;
        let program = out.join("rr-game");
        std::fs::copy(build.join("rr-game"), &program)
            .map_err(|e| format!("the build made no rr-game: {e}"))?;

        log("4/4 Reading the game's data from your disc");
        let data = out.join("ROADRASH");
        if data.exists() {
            std::fs::remove_dir_all(&data).map_err(|e| e.to_string())?;
        }
        run(
            Command::new(build.join("rr-import")).arg(disc).arg(&data),
            log,
        )?;
        let cover = "ROADRASH/IMAGES/SPLASH.RRI";
        let cover = out.join(cover).is_file().then_some(cover);
        std::fs::write(out.join("game.json"), manifest(cover)).map_err(|e| e.to_string())?;
        log("Done");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usual_extra_folders_are_searched_even_when_the_path_is_short() {
        let path = search_path();
        let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
        assert!(dirs.contains(&PathBuf::from("/opt/homebrew/bin")));
        assert!(dirs.contains(&PathBuf::from("/usr/local/bin")));
        let mut seen = std::collections::HashSet::new();
        assert!(
            dirs.iter().all(|d| seen.insert(d.clone())),
            "no folder twice"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_tool_is_found_by_name_and_a_missing_one_is_not() {
        assert!(find_tool("sh").is_some());
        assert!(find_tool("no-such-tool-for-vuretro").is_none());
    }

    #[test]
    fn the_manifest_names_the_program_and_the_data_and_the_picture_when_there_is_one() {
        let with: serde_json::Value = serde_json::from_str(&manifest(Some("a/b.jpg"))).unwrap();
        assert_eq!(with["exe"], "rr-game");
        assert_eq!(with["args"][1], "{dir}/ROADRASH");
        assert_eq!(with["cover"], "a/b.jpg");
        let without: serde_json::Value = serde_json::from_str(&manifest(None)).unwrap();
        assert!(without.get("cover").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn the_lines_a_command_prints_are_passed_on_and_a_failure_says_what_it_last_said() {
        let seen = std::sync::Mutex::new(Vec::new());
        let log = |l: &str| seen.lock().unwrap().push(l.to_string());
        run(
            Command::new("sh").args(["-c", "echo one; echo two >&2"]),
            &log,
        )
        .unwrap();
        let mut got = seen.lock().unwrap().clone();
        got.sort();
        assert_eq!(got, ["one", "two"]);
        let err = run(
            Command::new("sh").args(["-c", "echo about to fail; exit 3"]),
            &|_| {},
        )
        .unwrap_err();
        assert!(
            err.contains("about to fail") && err.contains("failed"),
            "{err}"
        );
        assert!(run(&mut Command::new("/no/such/program"), &|_| {}).is_err());
    }

    // building the port is not done on Windows: it says so before it looks at the tools
    #[cfg(unix)]
    #[test]
    fn a_missing_tool_stops_the_install_before_anything_is_started() {
        let installer = RoadRashInstaller::new(Paths::new("/nonexistent-vuretro"));
        if installer.missing_tools().is_empty() {
            return; // a machine that has everything: nothing to check here
        }
        assert!(installer
            .install_road_rash(Path::new("/nowhere.iso"), &|_| {})
            .unwrap_err()
            .contains("missing"));
    }

    #[test]
    fn the_wizard_is_offered_the_archive_formats_of_the_unpacker() {
        const { assert!(ARCHIVE_FORMATS_VISIBLE) };
        let offered = RoadRashInstaller::new(Paths::new("/nowhere")).pc_archive_formats();
        let want: Vec<String> = crate::unpack::SUPPORTED
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(offered, want);
        for f in ["zip", "7z", "rar"] {
            assert!(offered.iter().any(|o| o == f), "{f} missing: {offered:?}");
        }
        assert!(archive_formats(false).is_empty());
    }

    #[test]
    fn an_archive_command_on_a_missing_job_says_so_and_discard_is_idempotent() {
        let r = RoadRashInstaller::new(Paths::new("/nowhere"));
        r.discard_pc_archive("nope");
        let err = r
            .install_pc_archive(
                "nope",
                "x.exe",
                &vuretro_core::pcprofile::PcProfile::default(),
                Path::new("/nowhere/roms/pc"),
                &|_| {},
            )
            .unwrap_err();
        assert!(err.to_string().contains("not there any more"), "{err}");
    }

    #[test]
    fn the_adapter_looks_unpacks_keeps_the_job_and_discards_it() {
        use vuretro_core::pcprofile::ArchiveOutcome;
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let file = dir.path().join("Cool-Game-FitGirl.zip");
        crate::archive::fixtures::zip_with(
            &file,
            &[
                ("Cool Game/cool.exe", "MZ"),
                ("Cool Game/a.pak", "a"),
                ("Cool Game/steam_emu.ini", "i"),
            ],
        );
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        let plan = r.inspect_pc_archive(&file).unwrap();
        assert_eq!((plan.name.as_str(), plan.entries), ("Cool Game", 3));
        assert!(!data.join("native").exists(), "inspecting writes nothing");
        let seen = std::sync::Mutex::new(0);
        let outcome = r
            .unpack_pc_archive(
                &file,
                &plan.name,
                &std::sync::atomic::AtomicBool::new(false),
                &|_| *seen.lock().unwrap() += 1,
            )
            .unwrap();
        let ArchiveOutcome::Game {
            job, program_rel, ..
        } = outcome
        else {
            panic!("{outcome:?}")
        };
        assert_eq!(program_rel, "Cool Game/cool.exe");
        assert!(*seen.lock().unwrap() >= 1);
        let staging = data.join("native/pc").join(format!(".arc-{job}"));
        assert!(staging.join("content/Cool Game/cool.exe").is_file());
        // a second unpack drops the one that waited: one at a time
        let again = r
            .unpack_pc_archive(
                &file,
                &plan.name,
                &std::sync::atomic::AtomicBool::new(false),
                &|_| {},
            )
            .unwrap();
        assert!(!staging.exists(), "the stale one is gone");
        let ArchiveOutcome::Game { job: second, .. } = again else {
            panic!()
        };
        r.discard_pc_archive(&second);
        r.discard_pc_archive(&second);
        assert!(!data
            .join("native/pc")
            .join(format!(".arc-{second}"))
            .exists());
    }

    // --- step 4b: the question -------------------------------------------------------------------

    /// An installer with a signature and a game beside it: a question.
    fn question_zip(dir: &Path) -> PathBuf {
        let file = dir.join("Both.zip");
        crate::archive::fixtures::zip_with(
            &file,
            &[
                (
                    "setup.exe",
                    "MZ... This installation was built with Inno Setup.",
                ),
                ("Game/game.exe", "MZ"),
                ("Game/a.dat", "a"),
                ("Game/b.dat", "b"),
            ],
        );
        file
    }

    /// Unpack `file` up to the question: the job and its staging folder.
    fn ask(r: &RoadRashInstaller, data: &Path, file: &Path) -> (String, PathBuf) {
        let outcome = r
            .unpack_pc_archive(file, "My Game", &quiet_cancel(), &|_| {})
            .unwrap();
        let vuretro_core::pcprofile::ArchiveOutcome::Ask { job, choices } = outcome else {
            panic!("{outcome:?}")
        };
        assert_eq!(choices.len(), 2, "{choices:?}");
        let staging = data.join("native/pc").join(format!(".arc-{job}"));
        assert!(staging.join("content/setup.exe").is_file());
        (job, staging)
    }

    fn install(r: &RoadRashInstaller, data: &Path, job: &str, pick: &str) -> Result<(), String> {
        r.install_pc_archive(
            job,
            pick,
            &vuretro_core::pcprofile::PcProfile::default(),
            &data.join("roms/pc"),
            &|_| {},
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    }

    fn is_io<T: std::fmt::Debug>(got: Result<T, vuretro_core::pcprofile::ArchiveIssue>) {
        assert!(
            matches!(got, Err(vuretro_core::pcprofile::ArchiveIssue::Io { .. })),
            "{got:?}"
        );
    }

    // A3
    #[test]
    fn a_picked_installer_is_read_and_waits_for_the_install() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let file = question_zip(dir.path());
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        let (job, staging) = ask(&r, &data, &file);
        let outcome = r.resolve_pc_archive(&job, "setup.exe").unwrap();
        let vuretro_core::pcprofile::ArchiveOutcome::Installer { job: id, rel, info } = outcome
        else {
            panic!("{outcome:?}")
        };
        assert_eq!((&id, rel.as_str()), (&job, "setup.exe"));
        assert_eq!(
            (info.kind.as_str(), info.name.as_str()),
            ("inno", "My Game")
        );
        assert!(staging.is_dir());
        // answered once: the question is over, and what was picked is left alone
        is_io(r.resolve_pc_archive(&job, "Game/game.exe"));
        assert!(staging.is_dir());
        r.discard_pc_archive(&job);
        assert!(!staging.exists());
    }

    /// A discard that comes while the answer is being read waits, and then finds the job.
    #[test]
    fn a_discard_during_an_answer_waits_and_removes_the_files() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let file = question_zip(dir.path());
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        let (job, staging) = ask(&r, &data, &file);
        std::thread::scope(|s| {
            let read = |p: &Path| {
                assert!(
                    r.asking.try_lock().is_err(),
                    "the questions are held while the answer is read"
                );
                s.spawn(|| r.discard_pc_archive(&job));
                super::super::wine_installer::inspect_installer(p)
            };
            r.answer_with(&job, "setup.exe", &read).unwrap();
        });
        assert!(!staging.exists());
        is_io(r.resolve_pc_archive(&job, "setup.exe"));
    }

    // A4
    #[test]
    fn a_wrong_answer_removes_the_staging_and_an_unknown_job_touches_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let file = question_zip(dir.path());
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        for bad in ["../x", "/etc/hosts", "Game/a.dat"] {
            let (job, staging) = ask(&r, &data, &file);
            is_io(r.resolve_pc_archive("no-such-job", "setup.exe"));
            assert!(staging.is_dir(), "another job is not touched");
            is_io(r.resolve_pc_archive(&job, bad));
            assert!(!staging.exists(), "{bad}");
            is_io(r.resolve_pc_archive(&job, "setup.exe"));
        }
    }

    // A5
    #[test]
    fn an_open_question_cannot_be_installed_and_stays_open() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let file = question_zip(dir.path());
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        let (job, staging) = ask(&r, &data, &file);
        let before = crate::archive::fixtures::listing(&data);
        for pick in ["setup.exe", "Game/game.exe", ""] {
            let err = install(&r, &data, &job, pick).unwrap_err();
            assert!(err.contains("not there any more"), "{err}");
        }
        assert_eq!(crate::archive::fixtures::listing(&data), before);
        assert!(r.resolve_pc_archive(&job, "Game/game.exe").is_ok());
        assert!(staging.is_dir());
    }

    // A5
    #[test]
    fn an_open_question_goes_with_a_discard_and_with_the_next_unpack() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let file = question_zip(dir.path());
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        let (job, staging) = ask(&r, &data, &file);
        r.discard_pc_archive(&job);
        assert!(!staging.exists());
        r.discard_pc_archive(&job);
        is_io(r.resolve_pc_archive(&job, "setup.exe"));

        let (old, first) = ask(&r, &data, &file);
        let (_, second) = ask(&r, &data, &file);
        assert!(!first.exists(), "the old question went with its files");
        assert!(second.is_dir());
        is_io(r.resolve_pc_archive(&old, "setup.exe"));
        assert!(second.is_dir());
    }

    // --- step 3b: lock and sweep ----------------------------------------------------------------

    fn leftover(pc: &Path, job: &str) -> PathBuf {
        let d = pc.join(format!(".arc-{job}"));
        std::fs::create_dir_all(d.join("content")).unwrap();
        let m = crate::archive::staging::Marker {
            v: 1,
            job: job.into(),
            started: 1,
            archive: "/nowhere/a.zip".into(),
            app: "1".into(),
        };
        std::fs::write(d.join("marker.json"), serde_json::to_vec(&m).unwrap()).unwrap();
        std::fs::write(d.join("content/big.bin"), vec![0u8; 4096]).unwrap();
        d
    }

    fn game_zip(dir: &Path) -> PathBuf {
        let file = dir.join("Cool-Game.zip");
        crate::archive::fixtures::zip_with(
            &file,
            &[
                ("Cool Game/cool.exe", "MZ"),
                ("Cool Game/a.pak", "a"),
                ("Cool Game/steam_emu.ini", "i"),
            ],
        );
        file
    }

    fn quiet_cancel() -> std::sync::atomic::AtomicBool {
        std::sync::atomic::AtomicBool::new(false)
    }

    #[test]
    fn start_up_removes_what_a_dead_app_left_and_keeps_the_games() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let pc = data.join("native/pc");
        std::fs::create_dir_all(pc.join("mygame")).unwrap();
        std::fs::write(pc.join("mygame/g.exe"), "x").unwrap();
        let old = leftover(&pc, "0123456789abcdef");
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        r.start_up();
        r.wait_for_sweep();
        assert!(!old.exists());
        assert!(pc.join("mygame/g.exe").is_file());
    }

    /// C8 (REQ-LO-12 a): neither a new start nor the opening of Disk space deletes an install that
    /// did not finish.
    #[test]
    fn start_up_and_the_report_delete_nothing_of_an_unfinished_install() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let game = data.join("native/pc/cut-off");
        std::fs::create_dir_all(game.join("prefix/drive_c")).unwrap();
        std::fs::write(game.join("prefix/drive_c/half.bin"), vec![1u8; 50_000]).unwrap();
        drop(super::super::install_mark::hold(&game, Path::new("/x/wine")).unwrap());
        // the library is known to be whole: no folder is linked, and there is a game
        std::fs::write(data.join("settings.json"), "{}").unwrap();
        std::fs::create_dir_all(data.join("roms/nes")).unwrap();
        std::fs::write(data.join("roms/nes/a.nes"), "x").unwrap();
        let before = crate::archive::fixtures::listing(&game);
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        r.start_up();
        r.wait_for_sweep();
        let report = r.storage_report(Some(&[]));
        let row = report.items.iter().find(|i| i.label == "cut-off").unwrap();
        assert_eq!(row.group, "unfinished");
        assert_eq!(crate::archive::fixtures::listing(&game), before);
    }

    /// REQ-LO-16: the message for a taken name sends the person to Disk space only when the folder
    /// is listed there.
    #[cfg(unix)]
    #[test]
    fn a_taken_name_names_disk_space_only_when_the_folder_is_listed_there() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let game = data.join("native/pc/cut-off");
        std::fs::create_dir_all(&game).unwrap();
        drop(super::super::install_mark::hold(&game, Path::new("/x/wine")).unwrap());
        std::fs::write(game.join("half.bin"), vec![1u8; 50_000]).unwrap();
        let setup = dir.path().join("setup.exe");
        std::fs::write(&setup, "MZ").unwrap();
        let profile = vuretro_core::pcprofile::PcProfile {
            name: "Cut Off".into(),
            ..Default::default()
        };
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        let look = |case: &str, library: &[PathBuf], listed: bool| {
            let report = r.storage_report(Some(library));
            let row = report.items.iter().find(|i| i.label == "cut-off").unwrap();
            assert_eq!(row.group == "unfinished", listed, "{case}: the row");
            let entries = dir.path().join("elsewhere");
            let e = r
                .install_pc_game(&setup, &profile, &entries, &|_| {})
                .unwrap_err();
            assert_eq!(e.contains("Disk space"), listed, "{case}: {e}");
            assert_eq!(e.contains("may hold its saves"), !listed, "{case}: {e}");
        };
        look("no settings file", &[], false);
        std::fs::write(data.join("settings.json"), "{}").unwrap();
        look("an empty library", &[], false);
        std::fs::create_dir_all(data.join("roms/nes")).unwrap();
        std::fs::write(data.join("roms/nes/a.nes"), "x").unwrap();
        look("a library with a game", &[], true);
        // a game of the library whose folder it is, by another name
        let owner = data.join("roms/pc/Cut-Off!.pcgame");
        std::fs::create_dir_all(owner.parent().unwrap()).unwrap();
        std::fs::write(&owner, "").unwrap();
        look("the folder of a game", std::slice::from_ref(&owner), false);
        std::fs::remove_file(&owner).unwrap();
        look("that game is gone", &[], true);
        std::fs::write(game.join("kept"), "").unwrap();
        look("kept", &[], false);
    }

    #[test]
    fn a_second_app_instance_does_not_sweep_and_does_not_stage() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let pc = data.join("native/pc");
        std::fs::create_dir_all(&pc).unwrap();
        let file = game_zip(dir.path());
        let first = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        let second = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        first.start_up();
        first.wait_for_sweep();
        // a staging of the live first instance, made after its sweep
        let live = leftover(&pc, "aaaaaaaaaaaaaaaa");
        second.start_up();
        second.wait_for_sweep();
        assert!(live.exists(), "the second instance must not sweep");
        let got = second.unpack_pc_archive(&file, "Cool Game", &quiet_cancel(), &|_| {});
        assert_eq!(
            got.unwrap_err(),
            vuretro_core::pcprofile::ArchiveIssue::Busy
        );
        assert!(live.exists());
        // the first one can still unpack
        assert!(first
            .unpack_pc_archive(&file, "Cool Game", &quiet_cancel(), &|_| {})
            .is_ok());
    }

    #[test]
    fn when_the_first_instance_is_gone_the_next_one_takes_over() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let pc = data.join("native/pc");
        std::fs::create_dir_all(&pc).unwrap();
        let file = game_zip(dir.path());
        let first = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        first.start_up();
        first.wait_for_sweep();
        drop(first);
        let old = leftover(&pc, "0123456789abcdef");
        let second = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        second.start_up();
        second.wait_for_sweep();
        assert!(!old.exists());
        assert!(second
            .unpack_pc_archive(&file, "Cool Game", &quiet_cancel(), &|_| {})
            .is_ok());
    }

    #[test]
    fn without_start_up_an_unpack_still_works() {
        // tests and tools that never call start_up
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let file = game_zip(dir.path());
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        assert!(r
            .unpack_pc_archive(&file, "Cool Game", &quiet_cancel(), &|_| {})
            .is_ok());
    }

    #[test]
    fn an_install_waits_for_the_start_up_sweep_and_goes_on_when_it_is_over() {
        // D6: the sweep removes `.iso-*`, so an installer run must not start while it runs
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let r = std::sync::Arc::new(RoadRashInstaller::new(Paths::new(data.to_str().unwrap())));
        let started = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let hold = r.sweep_gate.hold();
        let t = {
            let (r, started) = (r.clone(), started.clone());
            std::thread::spawn(move || {
                // the file does not exist: the install ends in an error, after the wait
                let _ = r.install_pc_game(
                    Path::new("/nowhere/setup.exe"),
                    &vuretro_core::pcprofile::PcProfile::default(),
                    &data.join("roms/pc"),
                    &|_| started.store(true, std::sync::atomic::Ordering::SeqCst),
                );
                started.store(true, std::sync::atomic::Ordering::SeqCst);
            })
        };
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(
            !started.load(std::sync::atomic::Ordering::SeqCst),
            "it did not wait"
        );
        drop(hold);
        t.join().unwrap();
        assert!(started.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[test]
    fn an_archive_install_waits_for_the_start_up_sweep_too() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let r = std::sync::Arc::new(RoadRashInstaller::new(Paths::new(data.to_str().unwrap())));
        let finished = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let hold = r.sweep_gate.hold();
        let t = {
            let (r, finished) = (r.clone(), finished.clone());
            std::thread::spawn(move || {
                // no such job: it ends in an error, but only after the wait
                let _ = r.install_pc_archive(
                    "no-such-job",
                    "",
                    &vuretro_core::pcprofile::PcProfile::default(),
                    &data.join("roms/pc"),
                    &|_| {},
                );
                finished.store(true, std::sync::atomic::Ordering::SeqCst);
            })
        };
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(
            !finished.load(std::sync::atomic::Ordering::SeqCst),
            "it did not wait"
        );
        drop(hold);
        t.join().unwrap();
        assert!(finished.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[test]
    fn an_install_with_the_gate_open_goes_on_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let r = RoadRashInstaller::new(Paths::new(data.to_str().unwrap()));
        let started = std::time::Instant::now();
        let _ = r.install_pc_game(
            Path::new("/nowhere/setup.exe"),
            &vuretro_core::pcprofile::PcProfile::default(),
            &data.join("roms/pc"),
            &|_| {},
        );
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }

    /// DEF-036: the app's list of games is older than the game that was just installed.
    #[test]
    fn clean_reads_the_library_after_it_took_the_mark() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path().join("data").to_str().unwrap());
        let entries = paths.roms_dir().join("pc");
        std::fs::create_dir_all(&entries).unwrap();
        std::fs::write(paths.settings_file(), "{}").unwrap();
        std::fs::write(entries.join("Own Tale.pcgame"), "x").unwrap();
        let folder = paths.native_dir().join("pc/own-tale");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("save"), "mine").unwrap();
        let r = RoadRashInstaller::new(paths);
        let refused = |name: &str| {
            assert_eq!(
                r.clean_storage(name, Some(&[])).unwrap_err(),
                "A game of the library uses this folder"
            );
            assert_eq!(
                std::fs::read_to_string(folder.join("save")).unwrap(),
                "mine"
            );
        };
        refused("leftover:own-tale");
        drop(super::super::install_mark::hold(&folder, Path::new("/x/wine")).unwrap());
        refused("unfinished:own-tale");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
    }
}
