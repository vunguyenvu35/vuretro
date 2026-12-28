//! Steam is opening (STEAM-STARTING-1) and Steam runs without the Dock and menu bar fix (DEF-034
//! slice B): the states, their time limits and how they end (tech design sections 3 to 5, ADR-013).
//! No disk, process, window list or clock here: the service feeds looks and the time of each. All
//! in memory.

use crate::steam::SteamStatus;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// The time limits (tech design sections 3 and 4).
pub mod limits {
    use std::time::Duration;
    /// A Steam that already ran has this long to show its window before the card shows.
    pub const QUIET: Duration = Duration::from_secs(3);
    /// From here the card says that it takes longer than usual.
    pub const SLOW: Duration = Duration::from_secs(120);
    /// No window for this long, the time with Steam's update window left out: `noWindow`.
    pub const NO_WINDOW: Duration = Duration::from_secs(300);
    /// And never later than this after the press.
    pub const LONGEST: Duration = Duration::from_secs(900);
    /// Steam is gone when it was not seen for this long; a shorter gap is a restart.
    pub const GONE: Duration = Duration::from_secs(10);
    /// Steam's window cannot be told: the card goes this long after its UI process was first
    /// seen, or after an odd window was on screen without a break.
    pub const CANNOT_TELL: Duration = Duration::from_secs(30);
    /// How long the window is still looked for after `noWindow`.
    pub const LATE: Duration = Duration::from_secs(30 * 60);
    /// Between two looks for the window during an opening, and after `noWindow`.
    pub const LOOK: Duration = Duration::from_millis(500);
    pub const LATE_LOOK: Duration = Duration::from_secs(2);
    /// Between two looks at a Steam that runs without the fix, and at one that is missing.
    pub const RUN_LOOK: Duration = Duration::from_secs(2);
    pub const MISSING_LOOK: Duration = Duration::from_secs(1);
}

/// What the person pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OpenAction {
    Open,
    /// "Uninstall in Steam…".
    Uninstall,
}

/// How far an opening is. It only goes forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OpenStage {
    /// Steam already ran, and the press is less than 3 s ago.
    Quiet,
    Opening,
    Slow,
}

/// The opening in progress (`SteamStatus.opening` of the page).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Opening {
    /// Never used twice while vuretro runs.
    pub id: u64,
    pub action: OpenAction,
    pub stage: OpenStage,
}

/// How an opening ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OpenResult {
    /// Steam's window is there.
    Window,
    /// It cannot be told whether it is; no failure is claimed.
    Unknown,
    /// The start failed, or Steam was gone before its window came (F1).
    Closed,
    /// Steam runs without a window (F2).
    NoWindow,
}

impl OpenResult {
    pub fn is_failure(self) -> bool {
        matches!(self, OpenResult::Closed | OpenResult::NoWindow)
    }
}

/// The last opening's end (`SteamStatus.openEnd` of the page).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenEnd {
    pub id: u64,
    pub result: OpenResult,
    /// Full path of the log to show with a failure, when there is one.
    pub log: Option<String>,
    /// The same with the home folder written `~` (filled by the shell).
    pub log_shown: Option<String>,
}

/// Whether the page is to say that Steam runs without the fix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineNotice {
    /// Nothing to say, or not yet (held).
    #[default]
    None,
    /// Due: something still running prevented the copy.
    Leftover,
    /// Due: any other reason.
    Other,
    /// It was drawn in this Steam run.
    Shown,
}

/// A sign the page tells about (`steam_sign_shown`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SteamSign {
    /// The notice was drawn.
    Notice,
    /// The failure card was closed, or replaced by another message.
    Failure,
}

/// The engine a start of Steam used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartEngine {
    /// With the fix, or without it because the support override asks for that: nothing to say.
    Fine,
    /// Without it: something still running prevented the copy.
    Leftover,
    /// Without it, for any other reason.
    Other,
}

impl StartEngine {
    /// The reason of a copy that something still running prevented (the adapter's `NO_COPY`).
    pub const NO_COPY: &'static str = "no-copy";
    /// The reason of the support override.
    pub const OVERRIDE: &'static str = "override";

    /// From the adapter's choice: the patched copy, or why the stock engine.
    pub fn of(_patched: bool, _reason: Option<&str>) -> StartEngine {
        StartEngine::Fine
    }
}

/// What a request to Steam did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Started {
    /// It started Steam itself; else it was handed to the Steam that runs.
    pub cold: bool,
    /// The engine of a cold start.
    pub engine: StartEngine,
}

impl Started {
    /// The request went to a Steam that runs, or the adapter does not say.
    pub const HANDED_OVER: Started = Started {
        cold: false,
        engine: StartEngine::Fine,
    };
}

/// Whether Steam's window is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowThere {
    Yes,
    No,
    /// The Mac's list of windows could not be read.
    CannotTell,
}

/// What a look for Steam's window is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowAsk {
    /// The opening: another one starts the adapter's memory of windows and its log lines anew.
    pub id: u64,
    pub action: OpenAction,
    /// Since the press.
    pub since: Duration,
    /// Steam was started for this opening.
    pub cold: bool,
}

/// What one look for Steam's window saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowLook {
    pub there: WindowThere,
    /// `steamwebhelper.exe` runs.
    pub helper: bool,
    /// A window of Steam that does not fit the rule is on screen, and its UI process runs.
    pub odd: bool,
    /// Steam's own update window is on screen.
    pub update: bool,
    /// `steam.exe` or the app's own child runs.
    pub steam: bool,
    /// The Wine server of the Steam prefix runs. A leftover service counts for neither.
    pub server: bool,
}

/// `SteamStatus` as the page gets it (ADR-013): the look of the host, with the signs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamPageStatus {
    #[serde(flatten)]
    pub steam: SteamStatus,
    /// Grows with every status that is made; never reset while vuretro runs.
    pub seq: u64,
    pub opening: Option<Opening>,
    pub open_end: Option<OpenEnd>,
    pub engine_notice: EngineNotice,
}

impl std::ops::Deref for SteamPageStatus {
    type Target = SteamStatus;
    fn deref(&self) -> &SteamStatus {
        &self.steam
    }
}

/// What one tick of the watch did (`App::steam_opening_tick`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpeningTick {
    /// The page's fields changed: a status is to be sent.
    pub changed: bool,
    /// When the next tick is due; `None`: nothing to watch until the next start of Steam.
    pub next: Option<Duration>,
}
