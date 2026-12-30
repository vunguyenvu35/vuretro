//! The choices of a person for a Windows game that runs under Wine: the version of Windows it is
//! told it runs on, how its window is made, what it needs besides Wine. A `PcProfile` is kept
//! beside the game; the rules here say what a profile may hold. No I/O: the file is read and
//! written by the adapter, and applied by the code that sets the game up.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The versions of Windows that Wine can report, with the names the person sees. The first part
/// is what Wine's registry takes.
pub const WINDOWS_VERSIONS: [(&str, &str); 18] = [
    ("win11", "Windows 11"),
    ("win10", "Windows 10"),
    ("win81", "Windows 8.1"),
    ("win8", "Windows 8"),
    ("win7", "Windows 7"),
    ("win2008r2", "Windows 2008 R2"),
    ("win2008", "Windows 2008"),
    ("vista", "Windows Vista"),
    ("win2003", "Windows 2003"),
    ("winxp", "Windows XP"),
    ("win2k", "Windows 2000"),
    ("winme", "Windows ME"),
    ("win98", "Windows 98"),
    ("nt40", "Windows NT 4.0"),
    ("win95", "Windows 95"),
    ("win31", "Windows 3.1"),
    ("win30", "Windows 3.0"),
    ("win20", "Windows 2.0"),
];

/// A thing a game may need besides Wine, installed once into its Windows by `winetricks`.
pub struct Dependency {
    pub id: &'static str,
    pub label: &'static str,
    /// The verbs of `winetricks` that install it.
    pub verbs: &'static [&'static str],
}

/// The dependencies a person can pick. A closed list: a verb of a recipe is free, this is not.
pub const DEPENDENCIES: [Dependency; 4] = [
    Dependency {
        id: "vcrun2015",
        label: "Visual C++ 2015 runtime",
        verbs: &["vcrun2015"],
    },
    Dependency {
        id: "directx9",
        label: "DirectX 9 libraries (d3dx9)",
        verbs: &["d3dx9"],
    },
    Dependency {
        id: "openal",
        label: "OpenAL",
        verbs: &["openal"],
    },
    Dependency {
        id: "lavfilters",
        label: "LAV Filters (video in cutscenes)",
        verbs: &["lavfilters"],
    },
];

/// How the window of a game is made: `frame` (a window of its own, by cnc-ddraw), `desktop` (a
/// virtual desktop of Wine) or `zoom` (a window the app makes as big as the screen).
pub const WINDOW_MODES: [&str; 3] = ["frame", "desktop", "zoom"];
/// What draws Direct3D: Wine's own (`wined3d`), DXVK (`dxvk` for 10/11, `dxvk9` for 9), DXMT
/// (`dxmt`, 10/11 over Metal) or D3DMetal (the Game Porting Toolkit the person imported, Apple
/// chips only).
pub const RENDERERS: [&str; 5] = ["wined3d", "dxvk", "dxvk9", "dxmt", "d3dmetal"];

/// The sizes offered for the window of a game (`WxH`); any size from 320 to 7680 can be typed.
pub const WINDOW_SIZES: [&str; 6] = [
    "640x480",
    "800x600",
    "1024x768",
    "1280x960",
    "1600x1200",
    "1920x1440",
];
/// How the picture of a game is scaled to its window: `smooth` (OpenGL, which filters) or
/// `basic` (GDI: plain and fast).
pub const SCALINGS: [&str; 2] = ["smooth", "basic"];

/// Whether `size` is a window size as `WxH` with both between 320 and 7680.
pub fn valid_size(size: &str) -> bool {
    let Some((w, h)) = size.split_once('x') else {
        return false;
    };
    let ok = |n: &str| {
        n.len() <= 4
            && n.chars().all(|c| c.is_ascii_digit())
            && n.parse::<u32>().is_ok_and(|v| (320..=7680).contains(&v))
    };
    ok(w) && ok(h)
}

/// The installer a game was set up from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InstallerInfo {
    /// The file that was run.
    pub file: String,
    /// What kind it is (`setupfactory`, `installshield`, `inno`, `nsis`, `msi`, `unknown`).
    pub kind: String,
}

/// What a person chose for a game. A field left out (`None`, empty) means "as the recipe or the
/// app decides".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PcProfile {
    /// The name shown in the library.
    #[serde(default)]
    pub name: String,
    /// The Windows version Wine reports (a key of [`WINDOWS_VERSIONS`]).
    #[serde(default)]
    pub windows: Option<String>,
    /// How the window is made (one of [`WINDOW_MODES`]); the app picks when it is left out.
    #[serde(default)]
    pub window: Option<String>,
    /// What draws Direct3D (one of [`RENDERERS`]).
    #[serde(default)]
    pub renderer: Option<String>,
    /// Ids of [`DEPENDENCIES`].
    #[serde(default)]
    pub dependencies: Vec<String>,
    /// More entries for `WINEDLLOVERRIDES` (`quartz=n,b`).
    #[serde(default)]
    pub overrides: Vec<String>,
    /// More environment variables for the game's process.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// The id of the Wine that runs the game (see the engines of the adapter); the default one
    /// when it is left out.
    #[serde(default)]
    pub engine: Option<String>,
    /// The size of the window of the game, `WxH`: forced when it is set, else the game's own.
    #[serde(default)]
    pub size: Option<String>,
    /// Keep the proportions of the picture when it is scaled to the window (black bars where
    /// they differ). `None` is yes.
    #[serde(default)]
    pub keep_aspect: Option<bool>,
    /// How the picture is scaled (one of [`SCALINGS`]); the app picks when it is left out.
    #[serde(default)]
    pub scaling: Option<String>,
    /// Let the game see the files of the person (`Z:` and the folders of the user). Off: the
    /// Windows of the game only has what is in it.
    #[serde(default)]
    pub host_access: bool,
    /// What the person said the file they chose is: `true` a game that is there already (its
    /// folder is copied), `false` an installer (it is run). Only read when a game is installed;
    /// `None` leaves it to the app's guess.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preinstalled: Option<bool>,
    /// The installer the game was set up from, if it was.
    #[serde(default)]
    pub installer: Option<InstallerInfo>,
    /// The program that Play starts, a path on `C:`, when the game was installed.
    #[serde(default)]
    pub program: Option<String>,
    /// A note of the person (or of the app, about the game).
    #[serde(default)]
    pub notes: String,
}

fn plain(text: &str, extra: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

/// Whether `entry` is a DLL override as `WINEDLLOVERRIDES` takes it (`name=mode`).
pub fn valid_override(entry: &str) -> bool {
    entry
        .split_once('=')
        .is_some_and(|(name, mode)| plain(name, "_.-*") && plain(mode, ",_"))
}

/// Whether `name` may be set as an environment variable of a game: capitals, digits and `_`,
/// and not one the app owns.
pub fn valid_env_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && !["WINEPREFIX", "WINEDLLOVERRIDES", "WINEDEBUG", "WINESERVER"].contains(&name)
}

/// Whether `id` can name an engine (it becomes the name of a folder).
pub fn valid_engine_id(id: &str) -> bool {
    id.len() <= 64 && plain(id, "_.-") && !id.starts_with('.')
}

/// The verbs of `winetricks` for some dependency ids, each once, in order. An id that is not in
/// the list gives none.
pub fn dependency_verbs(ids: &[String]) -> Vec<&'static str> {
    let mut verbs: Vec<&'static str> = Vec::new();
    for id in ids {
        if let Some(d) = DEPENDENCIES.iter().find(|d| d.id == id) {
            for v in d.verbs {
                if !verbs.contains(v) {
                    verbs.push(v);
                }
            }
        }
    }
    verbs
}

impl PcProfile {
    /// Check what a person (or a file) put in the profile. Errors name the problem.
    pub fn validate(&self) -> Result<(), String> {
        let bad_text = |s: &str, max: usize| s.chars().count() > max || s.contains(['\0', '\r']);
        if bad_text(&self.name, 120) || self.name.contains('\n') {
            return Err("the name is too long or has a character it cannot have".into());
        }
        if bad_text(&self.notes, 4000) {
            return Err("the note is too long".into());
        }
        if let Some(w) = &self.windows {
            if !WINDOWS_VERSIONS.iter().any(|(k, _)| k == w) {
                return Err(format!("\"{w}\" is not a version of Windows"));
            }
        }
        if let Some(w) = &self.window {
            if !WINDOW_MODES.contains(&w.as_str()) {
                return Err(format!("a window is {}", WINDOW_MODES.join(", ")));
            }
        }
        if let Some(r) = &self.renderer {
            if !RENDERERS.contains(&r.as_str()) {
                return Err(format!("a renderer is {}", RENDERERS.join(", ")));
            }
        }
        if let Some(size) = &self.size {
            if !valid_size(size) {
                return Err(format!(
                    "\"{size}\" is not a window size: write it as 1024x768 (320 to 7680)"
                ));
            }
        }
        if let Some(sc) = &self.scaling {
            if !SCALINGS.contains(&sc.as_str()) {
                return Err(format!("a scaling is {}", SCALINGS.join(" or ")));
            }
        }
        if let Some(d) = self
            .dependencies
            .iter()
            .find(|d| !DEPENDENCIES.iter().any(|k| k.id == d.as_str()))
        {
            return Err(format!("\"{d}\" is not a dependency the app knows"));
        }
        if let Some(o) = self.overrides.iter().find(|o| !valid_override(o)) {
            return Err(format!("\"{o}\" is not a DLL override"));
        }
        if let Some((k, v)) = self
            .env
            .iter()
            .find(|(k, v)| !valid_env_name(k) || v.contains(['\n', '\r', '\0']))
        {
            return Err(format!("\"{k}={v}\" is not a variable a game may set"));
        }
        if let Some(e) = &self.engine {
            if !valid_engine_id(e) {
                return Err(format!("\"{e}\" is not the name of an engine"));
            }
        }
        if let Some(p) = &self.program {
            if p.contains(['\0', '\n', '\r']) {
                return Err("the program has a character it cannot have".into());
            }
        }
        Ok(())
    }
}

/// What the wizard learns from an installer file before it is run.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PcInstallerInfo {
    pub file: String,
    /// A name for the game, from the name of the file.
    pub name: String,
    /// `setupfactory`, `installshield`, `inno`, `nsis`, `msi` or `unknown`.
    pub kind: String,
    /// Whether it can be run without questions (otherwise the person follows it in a window).
    pub silent: bool,
    pub size: u64,
    /// The app's guess: the file is a game that is there already (no installer), whose folder is
    /// copied, rather than an installer to run. The person can say otherwise in the profile.
    pub preinstalled: bool,
}

/// One base Windows component (a `winetricks` verb) that was tried and failed, and why. `cause`
/// is a code: `tool-download`, `tool-refused`, `verb` or `timeout` (the page maps it to words).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BaseFailure {
    pub verb: String,
    pub cause: String,
}

/// What a game remembers about its base Windows components (BASE-RETRY): the failed ones, and
/// whether a log of the tries is kept.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct PcBaseStatus {
    pub failed: Vec<BaseFailure>,
    pub log: bool,
}

/// The result of installing a game.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PcInstalled {
    /// The file that stands for the game in the library.
    pub entry: String,
    /// The program that Play starts, a path on `C:`.
    pub program: String,
    /// Every program the installer left that could be the game, the first being the chosen one.
    pub programs: Vec<String>,
    /// What was kept for the game (the choices, with what the app decided where none was made).
    pub profile: PcProfile,
    /// Signs that the game checks for its original disc (see `pe_info::protection`).
    pub protection: Vec<String>,
    /// Things the person should know (what was suggested, what failed and was left).
    pub notes: Vec<String>,
    /// The Windows runtimes a game that came installed needs (REQ-WIZA-58) could not all be
    /// added: the game is added anyway, and the settings of the game can try again (T62).
    pub runtimes_failed: bool,
}

/// A program that can be started for a game.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PcProgram {
    /// Where it is, as Windows says it: a path on `C:` (the Windows of the game) or on `D:` (the
    /// files of its disc).
    pub path: String,
    pub size: u64,
    /// An uninstaller, a setup or a redistributable: not likely to be what to play.
    pub helper: bool,
}

/// A Wine that can run a game: the one the app fetched (`default`) or one the person added.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PcEngine {
    pub id: String,
    pub name: String,
    /// The program of Wine; empty when the engine is not on this computer yet.
    pub path: String,
    /// The one the app manages (fetched and checked by it); the others are the person's.
    pub builtin: bool,
}

/// What the UI needs to draw the choices: the lists above, as data.
#[derive(Debug, Clone, Serialize)]
pub struct PcOptions {
    pub windows: Vec<(String, String)>,
    pub window_modes: Vec<String>,
    pub renderers: Vec<String>,
    pub dependencies: Vec<(String, String)>,
    pub sizes: Vec<String>,
    pub scalings: Vec<String>,
    /// The archive formats the wizard takes besides installers and disc images (`zip`, `7z`,
    /// `rar`). Empty while the wizard cannot show them (WIZ-ARCHIVE 4a; 5a switches it on).
    pub archive_formats: Vec<String>,
}

impl PcOptions {
    pub fn current() -> PcOptions {
        PcOptions {
            windows: WINDOWS_VERSIONS
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            window_modes: WINDOW_MODES.iter().map(|s| s.to_string()).collect(),
            renderers: RENDERERS.iter().map(|s| s.to_string()).collect(),
            dependencies: DEPENDENCIES
                .iter()
                .map(|d| (d.id.to_string(), d.label.to_string()))
                .collect(),
            sizes: WINDOW_SIZES.iter().map(|s| s.to_string()).collect(),
            scalings: SCALINGS.iter().map(|s| s.to_string()).collect(),
            archive_formats: Vec::new(),
        }
    }
}

// --- WIZ-ARCHIVE: what can go wrong when an archive is unpacked ----------------------------------
// As plain data. It crosses the IPC border as `{ "kind": "...", ...fields }`; `Display` is the
// English sentence for logs and for callers that still want a string. The wizard's own words are
// the Designer's (screen-spec.md); the sentences here follow them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ArchiveIssue {
    NotReadable {
        format: String,
    },
    Protected {
        format: String,
    },
    Split,
    Nested,
    NoWindowsProgram {
        console_hint: bool,
    },
    NameInUse {
        name: String,
    },
    NotEnoughSpace {
        needed: u64,
        free: u64,
        volume: String,
    },
    TooManyEntries {
        count: u64,
    },
    UnsupportedFormat {
        format: String,
    },
    NoGameProgram {
        only_helpers: bool,
    },
    UnsupportedDisc {
        ext: String,
    },
    LargerThanDeclared,
    DiskFull,
    UnsafeName {
        name: String,
    },
    NameCollision {
        name: String,
    },
    Corrupt {
        detail: String,
    },
    CannotMove,
    Busy,
    /// Not shown as an error: the person pressed Cancel.
    Cancelled,
    /// `detail` is for the log only, never for the person's sentence.
    Io {
        detail: String,
    },
}

impl std::fmt::Display for ArchiveIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ArchiveIssue::*;
        match self {
            NotReadable { format } => write!(
                f,
                "This file cannot be read as a {format} archive. It may be damaged or not finished downloading"
            ),
            Protected { format } => write!(
                f,
                "This {format} archive is protected with a password. vuretro cannot unpack it yet"
            ),
            Split => f.write_str(
                "This archive is in several parts; join them first (not supported yet)",
            ),
            Nested => f.write_str(
                "This archive holds another archive. Unpack the inner one first (not supported yet)",
            ),
            NoWindowsProgram { console_hint: false } => {
                f.write_str("No Windows program was found inside this archive")
            }
            NoWindowsProgram { console_hint: true } => f.write_str(
                "No Windows program was found inside this archive. It looks like a console game: add it with Add games in the library",
            ),
            NameInUse { name } => write!(f, "A game named \"{name}\" is there already"),
            NotEnoughSpace {
                needed,
                free,
                volume,
            } => write!(
                f,
                "Not enough free space: about {} GB are needed, {} GB are free on {volume}",
                gb(*needed),
                gb(*free)
            ),
            TooManyEntries { count } => write!(f, "This archive has too many files ({count})"),
            UnsupportedFormat { format } => {
                write!(f, "This build of vuretro cannot read {format} archives")
            }
            NoGameProgram {
                only_helpers: true,
            } => f.write_str(
                "The archive unpacked, but it holds no game program: only setup helpers",
            ),
            NoGameProgram {
                only_helpers: false,
            } => f.write_str("The archive unpacked, but it holds no game program"),
            UnsupportedDisc { ext } => write!(
                f,
                "This archive holds a disc image in a format vuretro cannot read yet ({ext})"
            ),
            LargerThanDeclared => f.write_str("The archive is larger than it says"),
            DiskFull => f.write_str("The disk is full"),
            UnsafeName { name } => write!(
                f,
                "This archive has file names that are not safe (first one: {name}); nothing was unpacked"
            ),
            NameCollision { .. } => {
                f.write_str("The archive has two files that differ only in letter case")
            }
            Corrupt { .. } => f.write_str(
                "This archive cannot be unpacked. It may be damaged or not finished downloading",
            ),
            CannotMove => f.write_str("The unpacked folder cannot be moved to the library's disk"),
            Busy => f.write_str("Another archive is being unpacked"),
            Cancelled => f.write_str("Unpacking was cancelled. The partial files were deleted."),
            Io { .. } => f.write_str("Something went wrong while unpacking. Nothing was changed."),
        }
    }
}

/// Bytes as GB with one decimal (the figure of the space messages).
fn gb(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1_000_000_000.0)
}

impl std::error::Error for ArchiveIssue {}

// --- WIZ-ARCHIVE step 4a: the plan, the outcome, the progress ------------------------------------

/// REQ-WIZA-35: what is left after unpacking is less than what was unpacked.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArchiveTight {
    pub unpacked: u64,
    pub free_after: u64,
}

/// What the disk says to an unpack (the figures of REQ-WIZA-30 and 35).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArchiveSpace {
    /// The unpacked size with its margin.
    pub needed: u64,
    /// `None` when the disk could not be asked (said, and not a reason to stop).
    pub free: Option<u64>,
    pub volume: Option<String>,
    /// Set when `free` minus the unpacked size is below the unpacked size: for the installer
    /// and disc outcomes the page shows T22 (the plan cannot tell the outcome yet).
    pub warn_after_unpack: Option<ArchiveTight>,
}

/// What `inspect_pc_archive` learns from the list of an archive, before anything is written.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArchivePlan {
    pub file: String,
    /// `zip`, `7z` or `rar`.
    pub format: String,
    /// The proposed name of the game (RULE-WIZA-08); free (no game has it).
    pub name: String,
    pub entries: u64,
    /// The sum of the sizes of the list, or the guess when `size_assumed`.
    pub unpacked_bytes: u64,
    /// REQ-WIZA-32: the list gave no size; `unpacked_bytes` is three times the archive.
    pub size_assumed: bool,
    /// From 2 GB: the page says the wait is long (T13, T70).
    pub long_wait: bool,
    /// REQ-WIZA-57: the unpack is put beside the library, not in it (T60).
    pub moved_staging: bool,
    pub space: ArchiveSpace,
    /// `usable` (only that is returned as Ok: the other guesses are `ArchiveIssue`s).
    pub first_guess: String,
}

/// One row of the question of REQ-WIZA-15 (4b).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArchiveChoice {
    /// A path inside the unpacked archive, with `/`.
    pub rel: String,
    /// The size of the file.
    pub size: u64,
    /// `installer`, `program` or `disc`.
    pub what: String,
    pub preselected: bool,
}

/// What `unpack_pc_archive` found in the unpacked archive.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ArchiveOutcome {
    /// An installer: the wizard goes on as for a chosen installer, from this file.
    Installer {
        job: String,
        rel: String,
        info: PcInstallerInfo,
    },
    /// A game that is installed already: its folder is added as a game, no installer is run.
    Game {
        job: String,
        /// The game's folder inside the unpacked archive (empty: the top).
        root_rel: String,
        /// The program that Play starts, from the top of the archive.
        program_rel: String,
        name: String,
    },
    /// A disc image: it goes to the disc flow as if the person had chosen it.
    Disc {
        job: String,
        rel: String,
        info: PcInstallerInfo,
    },
    /// The choice the app cannot make: the page answers with `resolve_pc_archive`.
    Ask {
        job: String,
        choices: Vec<ArchiveChoice>,
    },
}

/// The event `pc-archive-progress`. `job` is known once the unpack has returned; the events of
/// the unpack itself leave it empty (the page has one job at a time).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArchiveProgress {
    pub job: Option<String>,
    /// `unpacking` or `checking`.
    pub phase: String,
    pub files_done: u64,
    pub files_total: u64,
    pub bytes_done: u64,
    pub bytes_total: Option<u64>,
}

/// The `Err` of `install_pc_archive`: an issue of the archive, or the text of every older
/// failure of an install (`untagged`: the page gets an object with `kind` or a string).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum PcInstallError {
    Issue(ArchiveIssue),
    Text(String),
}

impl From<String> for PcInstallError {
    fn from(s: String) -> Self {
        PcInstallError::Text(s)
    }
}

impl From<&str> for PcInstallError {
    fn from(s: &str) -> Self {
        PcInstallError::Text(s.to_string())
    }
}

impl From<ArchiveIssue> for PcInstallError {
    fn from(i: ArchiveIssue) -> Self {
        PcInstallError::Issue(i)
    }
}

impl std::fmt::Display for PcInstallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PcInstallError::Issue(i) => i.fmt(f),
            PcInstallError::Text(t) => f.write_str(t),
        }
    }
}

impl std::error::Error for PcInstallError {}

#[cfg(test)]
mod archive_issue_tests {
    use super::*;

    fn all() -> Vec<ArchiveIssue> {
        use ArchiveIssue::*;
        let s = |t: &str| t.to_string();
        vec![
            NotReadable { format: s("zip") },
            Protected { format: s("7z") },
            Split,
            Nested,
            NoWindowsProgram { console_hint: true },
            NameInUse { name: s("Game") },
            NotEnoughSpace {
                needed: 17_600_000_000,
                free: 10_000_000_000,
                volume: s("Macintosh HD"),
            },
            TooManyEntries { count: 500_001 },
            UnsupportedFormat { format: s("rar") },
            NoGameProgram { only_helpers: true },
            UnsupportedDisc { ext: s("mdf") },
            LargerThanDeclared,
            DiskFull,
            UnsafeName { name: s("../x") },
            NameCollision { name: s("Data/x") },
            Corrupt { detail: s("crc") },
            CannotMove,
            Busy,
            Cancelled,
            Io {
                detail: s("os error 5"),
            },
        ]
    }

    #[test]
    fn the_wire_shape_is_a_kind_and_its_fields_in_snake_case() {
        let j = |i: &ArchiveIssue| serde_json::to_value(i).unwrap();
        assert_eq!(
            j(&ArchiveIssue::Protected {
                format: "zip".into()
            }),
            serde_json::json!({"kind": "protected", "format": "zip"})
        );
        assert_eq!(
            j(&ArchiveIssue::DiskFull),
            serde_json::json!({"kind": "disk_full"})
        );
        assert_eq!(
            j(&ArchiveIssue::LargerThanDeclared),
            serde_json::json!({"kind": "larger_than_declared"})
        );
        assert_eq!(
            j(&ArchiveIssue::NameCollision { name: "a".into() }),
            serde_json::json!({"kind": "name_collision", "name": "a"})
        );
        assert_eq!(
            j(&ArchiveIssue::NoWindowsProgram {
                console_hint: false
            }),
            serde_json::json!({"kind": "no_windows_program", "console_hint": false})
        );
        for i in all() {
            let back: ArchiveIssue = serde_json::from_value(j(&i)).unwrap();
            assert_eq!(back, i);
        }
    }

    // WIZ-ARCHIVE 4b, A7: the question and its three answers, as section 6 has them, with `size`
    #[test]
    fn the_question_and_its_answers_have_the_wire_shape_of_the_design() {
        let j = |o: &ArchiveOutcome| serde_json::to_value(o).unwrap();
        let s = |t: &str| t.to_string();
        let info = || PcInstallerInfo {
            file: s("/data/x/setup.exe"),
            name: s("Pack"),
            kind: s("inno"),
            silent: true,
            size: 700,
            preinstalled: false,
        };
        let info_json = serde_json::json!({
            "file": "/data/x/setup.exe", "name": "Pack", "kind": "inno",
            "silent": true, "size": 700, "preinstalled": false
        });
        let row = |rel: &str, size, what: &str, preselected| ArchiveChoice {
            rel: s(rel),
            size,
            what: s(what),
            preselected,
        };
        assert_eq!(
            j(&ArchiveOutcome::Ask {
                job: s("j1"),
                choices: vec![
                    row("setup.exe", 700, "installer", true),
                    row("Game/game.exe", 42, "program", false),
                ],
            }),
            serde_json::json!({"kind": "ask", "job": "j1", "choices": [
                {"rel": "setup.exe", "size": 700, "what": "installer", "preselected": true},
                {"rel": "Game/game.exe", "size": 42, "what": "program", "preselected": false}
            ]})
        );
        assert_eq!(
            j(&ArchiveOutcome::Installer {
                job: s("j1"),
                rel: s("setup.exe"),
                info: info(),
            }),
            serde_json::json!({
                "kind": "installer", "job": "j1", "rel": "setup.exe", "info": info_json
            })
        );
        assert_eq!(
            j(&ArchiveOutcome::Disc {
                job: s("j1"),
                rel: s("game.iso"),
                info: info(),
            }),
            serde_json::json!({
                "kind": "disc", "job": "j1", "rel": "game.iso", "info": info_json
            })
        );
        assert_eq!(
            j(&ArchiveOutcome::Game {
                job: s("j1"),
                root_rel: s(""),
                program_rel: s("Game/game.exe"),
                name: s("Pack"),
            }),
            serde_json::json!({
                "kind": "game", "job": "j1", "root_rel": "",
                "program_rel": "Game/game.exe", "name": "Pack"
            })
        );
    }

    #[test]
    fn the_sentences_are_the_ones_of_the_spec() {
        use ArchiveIssue::*;
        assert_eq!(DiskFull.to_string(), "The disk is full");
        assert_eq!(
            LargerThanDeclared.to_string(),
            "The archive is larger than it says"
        );
        assert_eq!(
            NameCollision { name: "x".into() }.to_string(),
            "The archive has two files that differ only in letter case"
        );
        assert_eq!(
            TooManyEntries { count: 500_001 }.to_string(),
            "This archive has too many files (500001)"
        );
        assert_eq!(
            Split.to_string(),
            "This archive is in several parts; join them first (not supported yet)"
        );
        assert_eq!(
            Nested.to_string(),
            "This archive holds another archive. Unpack the inner one first (not supported yet)"
        );
        assert_eq!(
            Protected {
                format: "zip".into()
            }
            .to_string(),
            "This zip archive is protected with a password. vuretro cannot unpack it yet"
        );
        assert!(UnsafeName {
            name: "../evil.exe".into()
        }
        .to_string()
        .contains("../evil.exe"));
        assert_eq!(
            Cancelled.to_string(),
            "Unpacking was cancelled. The partial files were deleted."
        );
    }

    #[test]
    fn every_kind_has_a_sentence_and_the_log_detail_stays_out_of_it() {
        for i in all() {
            assert!(!i.to_string().trim().is_empty(), "{i:?}");
        }
        let io = ArchiveIssue::Io {
            detail: "secret path /Users/x".into(),
        };
        assert!(!io.to_string().contains("secret"), "{io}");
        let bad = ArchiveIssue::Corrupt {
            detail: "crc 12".into(),
        };
        assert!(!bad.to_string().contains("crc 12"), "{bad}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_profile_is_valid_and_means_leave_it_to_the_app() {
        let p = PcProfile::default();
        assert!(p.validate().is_ok());
        assert!(p.windows.is_none() && p.window.is_none() && p.engine.is_none());
        assert!(
            !p.host_access,
            "the files of the person are not shared by default"
        );
    }

    #[test]
    fn what_a_profile_may_hold_is_checked() {
        let ok = |f: &dyn Fn(&mut PcProfile)| {
            let mut p = PcProfile::default();
            f(&mut p);
            p.validate()
        };
        assert!(ok(&|p| p.windows = Some("winxp".into())).is_ok());
        assert!(ok(&|p| p.windows = Some("windows xp".into())).is_err());
        assert!(ok(&|p| p.window = Some("frame".into())).is_ok());
        assert!(ok(&|p| p.window = Some("fullscreen".into())).is_err());
        assert!(ok(&|p| p.renderer = Some("dxvk".into())).is_ok());
        assert!(ok(&|p| p.renderer = Some("dxmt".into())).is_ok());
        assert!(ok(&|p| p.renderer = Some("d3dmetal".into())).is_ok());
        assert!(ok(&|p| p.renderer = Some("metal".into())).is_err());
        assert!(ok(&|p| p.dependencies = vec!["openal".into()]).is_ok());
        assert!(ok(&|p| p.dependencies = vec!["rm -rf".into()]).is_err());
        assert!(ok(&|p| p.overrides = vec!["quartz=n,b".into()]).is_ok());
        assert!(ok(&|p| p.overrides = vec!["quartz".into()]).is_err());
        assert!(ok(&|p| {
            p.env.insert("WINEMSYNC".into(), "1".into());
        })
        .is_ok());
        assert!(ok(&|p| {
            p.env.insert("WINEPREFIX".into(), "/tmp".into());
        })
        .is_err());
        assert!(ok(&|p| p.engine = Some("sikarugir-10.0".into())).is_ok());
        assert!(ok(&|p| p.engine = Some("../x".into())).is_err());
        assert!(ok(&|p| p.name = "a".repeat(121)).is_err());
        assert!(ok(&|p| p.size = Some("1024x768".into())).is_ok());
        assert!(ok(&|p| p.size = Some("320x320".into())).is_ok());
        for bad in [
            "1024",
            "1024x",
            "x768",
            "10x10",
            "99999x768",
            "1024X768",
            "1024x768; rm",
            "-1x-1",
        ] {
            assert!(ok(&|p| p.size = Some(bad.into())).is_err(), "{bad}");
        }
        assert!(ok(&|p| p.scaling = Some("smooth".into())).is_ok());
        assert!(ok(&|p| p.scaling = Some("fancy".into())).is_err());
        assert!(ok(&|p| p.keep_aspect = Some(false)).is_ok());
    }

    #[test]
    fn the_version_list_has_xp_and_the_dependencies_give_their_verbs_once() {
        assert!(WINDOWS_VERSIONS
            .iter()
            .any(|(k, v)| *k == "winxp" && *v == "Windows XP"));
        let ids: Vec<String> = ["openal", "nonsense", "openal", "directx9"]
            .map(String::from)
            .to_vec();
        assert_eq!(dependency_verbs(&ids), ["openal", "d3dx9"]);
    }

    #[test]
    fn a_profile_round_trips_through_json_and_old_files_still_read() {
        let mut p = PcProfile {
            name: "Game".into(),
            windows: Some("winxp".into()),
            dependencies: vec!["openal".into()],
            ..PcProfile::default()
        };
        p.installer = Some(InstallerInfo {
            file: "/x/setup.exe".into(),
            kind: "inno".into(),
        });
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(serde_json::from_str::<PcProfile>(&json).unwrap(), p);
        // a file with only some of the fields is read, the rest is "as the app decides"
        let small: PcProfile = serde_json::from_str(r#"{"windows":"win98"}"#).unwrap();
        assert_eq!(small.windows.as_deref(), Some("win98"));
        assert!(small.dependencies.is_empty());
    }
}
