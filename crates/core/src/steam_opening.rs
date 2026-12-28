//! Steam is opening (STEAM-STARTING-1) and Steam runs without the Dock and menu bar fix (DEF-034
//! slice B): the states, their time limits and how they end (tech design sections 3 to 5, ADR-013).
//! No disk, process, window list or clock here: the service feeds looks and the time of each. All
//! in memory.

use crate::steam::{IssueKind, SteamStatus};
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
    /// Steam's window cannot be told: the card goes after an odd window was on screen for this
    /// long without a break.
    pub const CANNOT_TELL: Duration = Duration::from_secs(30);
    /// The list of windows cannot be read: the card goes this long after Steam's UI process was
    /// first seen (its window came 39 s after it in the one measured start; ruling W3).
    pub const UNREADABLE: Duration = Duration::from_secs(60);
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
    pub fn of(patched: bool, reason: Option<&str>) -> StartEngine {
        match reason {
            _ if patched => StartEngine::Fine,
            Some(Self::OVERRIDE) => StartEngine::Fine,
            Some(Self::NO_COPY) => StartEngine::Leftover,
            _ => StartEngine::Other,
        }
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
    /// The look itself failed: nothing is known.
    Failed,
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

impl WindowLook {
    /// A look that failed: it counts as a list that cannot be read, and never as a Steam that is
    /// gone.
    pub const FAILED: WindowLook = WindowLook {
        there: WindowThere::Failed,
        helper: false,
        odd: false,
        update: false,
        steam: true,
        server: true,
    };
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

impl SteamPageStatus {
    /// Whether the page would learn nothing from `other`: the number alone is no news.
    pub fn says_the_same(&self, other: &SteamPageStatus) -> bool {
        self.steam == other.steam
            && self.opening == other.opening
            && self.open_end == other.open_end
            && self.engine_notice == other.engine_notice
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

/// A press, from its begin until Steam was asked.
#[derive(Debug)]
pub struct Press {
    /// The opening it began or joined.
    id: u64,
    action: OpenAction,
    joined: bool,
    /// It counts in the opening's `uninstalls`.
    counted: bool,
}

/// What a tick has to look at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    Nothing,
    /// Steam's window, and with it its processes.
    Window(WindowAsk),
    /// Whether Steam still runs. `missing`: the last look did not find it.
    Run {
        missing: bool,
    },
}

/// The opening in progress. Times are the clock's.
#[derive(Debug)]
struct Current {
    id: u64,
    began: Duration,
    stage: OpenStage,
    /// What the press that began it asked for.
    asked: OpenAction,
    /// The uninstalls that joined it, passed their checks and did not fail.
    uninstalls: u32,
    /// Steam does not run yet, or was started for it.
    cold: bool,
    /// Since when a request is with Steam: only looks from then on can end the opening.
    handed: Option<Duration>,
    /// The presses without an answer: no failure while there is one (ruling R3).
    waiting: u32,
    /// A press failed, not refused or cancelled: the log of the first one that did.
    broke: Option<Option<String>>,
    next: Duration,
    helper_since: Option<Duration>,
    odd_since: Option<Duration>,
    gone_since: Option<Duration>,
    /// The last look, whether it saw the update window, and the time with it so far.
    looked: Duration,
    updating: bool,
    updated: Duration,
}

impl Current {
    fn action(&self) -> OpenAction {
        if self.uninstalls > 0 {
            OpenAction::Uninstall
        } else {
            self.asked
        }
    }

    fn found_cold(&mut self) {
        self.cold = true;
        self.stage = self.stage.max(OpenStage::Opening);
    }

    /// Take a look in: how the opening ends with it, or `None` and its stage goes on.
    fn look(&mut self, at: Duration, look: &WindowLook) -> Option<OpenResult> {
        if self.updating {
            self.updated += at.saturating_sub(self.looked);
        }
        self.looked = at;
        self.updating = look.update;
        if look.helper {
            self.helper_since.get_or_insert(at);
        }
        since(&mut self.odd_since, look.odd, at);
        since(&mut self.gone_since, !look.steam && !look.server, at);
        let ended = if self.handed.is_some_and(|h| at >= h) {
            self.ended(at, look)
        } else {
            None
        };
        if ended.is_none() {
            self.go_on(at);
        }
        ended
    }

    fn ended(&self, at: Duration, look: &WindowLook) -> Option<OpenResult> {
        let lasts =
            |from: Option<Duration>, limit| from.is_some_and(|f| at.saturating_sub(f) >= limit);
        let blind = matches!(look.there, WindowThere::CannotTell | WindowThere::Failed);
        if look.there == WindowThere::Yes {
            return Some(OpenResult::Window);
        }
        if self.waiting > 0 {
            return None;
        }
        if lasts(self.gone_since, limits::GONE) {
            return Some(OpenResult::Closed);
        }
        if lasts(self.odd_since, limits::CANNOT_TELL)
            || blind && lasts(self.helper_since, limits::UNREADABLE)
        {
            return Some(OpenResult::Unknown);
        }
        let waited = at.saturating_sub(self.began);
        let too_long = if blind {
            // an update cannot be seen; with the UI process there, only the 60 s apply
            self.helper_since.is_none() && waited >= limits::LONGEST
        } else {
            waited.saturating_sub(self.updated) >= limits::NO_WINDOW || waited >= limits::LONGEST
        };
        match too_long {
            false => None,
            // claim only what this look knows (R8)
            true if look.odd || look.there == WindowThere::Failed => Some(OpenResult::Unknown),
            true if !look.steam => Some(OpenResult::Closed),
            true => Some(OpenResult::NoWindow),
        }
    }

    fn go_on(&mut self, at: Duration) {
        let waited = at.saturating_sub(self.began);
        let by_time = if waited >= limits::SLOW {
            OpenStage::Slow
        } else if waited >= limits::QUIET {
            OpenStage::Opening
        } else {
            OpenStage::Quiet
        };
        self.stage = self.stage.max(by_time);
        self.next = at + limits::LOOK;
        // the last look before the card is made right at 3 s
        let quiet_ends = self.began + limits::QUIET;
        if at < quiet_ends {
            self.next = self.next.min(quiet_ends);
        }
    }
}

/// Keep since when `holds` holds without a break.
fn since(from: &mut Option<Duration>, holds: bool, at: Duration) {
    if holds {
        from.get_or_insert(at);
    } else {
        *from = None;
    }
}

/// The watch for a window that comes after `noWindow`.
#[derive(Debug)]
struct Late {
    id: u64,
    action: OpenAction,
    began: Duration,
    cold: bool,
    until: Duration,
    next: Duration,
}

/// A Steam run that has something to say: vuretro started it without the fix.
#[derive(Debug)]
struct Run {
    cause: EngineNotice,
    shown: bool,
    /// Not before a window was seen (C1).
    held: bool,
    gone_since: Option<Duration>,
    next: Duration,
}

/// The opening, its end and the Steam run: everything the signs are made of.
#[derive(Debug, Default)]
pub struct SteamSigns {
    last_id: u64,
    /// The openings up to this one ended because vuretro closed Steam.
    closed_to: u64,
    current: Option<Current>,
    end: Option<OpenEnd>,
    late: Option<Late>,
    run: Option<Run>,
}

impl SteamSigns {
    pub fn opening(&self) -> Option<Opening> {
        self.current.as_ref().map(|c| Opening {
            id: c.id,
            action: c.action(),
            stage: c.stage,
        })
    }

    pub fn end(&self) -> Option<&OpenEnd> {
        self.end.as_ref()
    }

    pub fn notice(&self) -> EngineNotice {
        match &self.run {
            None => EngineNotice::None,
            Some(run) if run.shown => EngineNotice::Shown,
            Some(run) if run.held => EngineNotice::None,
            Some(run) => run.cause,
        }
    }

    /// A press: a new opening, or the one in progress joined. `stopped`: Steam did not run when
    /// it was last seen.
    pub fn begin(&mut self, now: Duration, action: OpenAction, stopped: bool) -> Press {
        let joined = self.current.is_some();
        if !joined {
            self.last_id += 1;
            self.end = None;
            self.current = Some(Current {
                id: self.last_id,
                began: now,
                stage: if stopped {
                    OpenStage::Opening
                } else {
                    OpenStage::Quiet
                },
                asked: action,
                uninstalls: 0,
                cold: stopped,
                handed: None,
                waiting: 0,
                broke: None,
                next: now,
                helper_since: None,
                odd_since: None,
                gone_since: None,
                looked: now,
                updating: false,
                updated: Duration::ZERO,
            });
        }
        if let Some(c) = &mut self.current {
            c.waiting += 1;
        }
        Press {
            id: self.last_id,
            action,
            joined,
            counted: false,
        }
    }

    fn current_of(&mut self, id: u64) -> Option<&mut Current> {
        self.current.as_mut().filter(|c| c.id == id)
    }

    /// The press passed its checks, and Steam is asked next. `stopped`: Steam does not run.
    pub fn passed(&mut self, press: &mut Press, stopped: bool) {
        let Some(c) = self.current_of(press.id) else {
            return;
        };
        if stopped {
            c.found_cold();
        }
        if press.joined && press.action == OpenAction::Uninstall {
            c.uninstalls += 1;
            press.counted = true;
        }
    }

    /// Steam has the request of the press.
    pub fn handed_over(&mut self, now: Duration, press: &Press, started: Started) {
        // the window of a Steam that was just closing ended the opening while this press waited,
        // and now it started Steam anew: that is an opening too
        let over = self.current.is_none() && press.id > self.closed_to;
        let again = (started.cold && over).then(|| self.begin(now, press.action, true));
        let press = again.as_ref().unwrap_or(press);
        if let Some(c) = self.current_of(press.id) {
            c.waiting = c.waiting.saturating_sub(1);
            if started.cold {
                // what was seen before was not this Steam
                c.found_cold();
                c.handed = Some(now);
                (c.helper_since, c.odd_since, c.gone_since) = (None, None, None);
            } else {
                c.handed.get_or_insert(now);
            }
            self.late = None;
        }
        self.started(now, started, true);
    }

    /// The press was refused, cancelled or failed. The opening ends with it only if no press
    /// waits for its answer and none went well (R3): `closed` if any of them failed, without an
    /// end if all were refused or cancelled.
    pub fn failed(&mut self, press: &Press, kind: IssueKind, log: Option<String>) {
        use IssueKind::*;
        let Some(c) = self.current_of(press.id) else {
            return;
        };
        c.waiting = c.waiting.saturating_sub(1);
        if press.counted {
            c.uninstalls -= 1;
        }
        if !matches!(kind, NotSetUp | Busy | NotInstalled | Cancelled) {
            c.broke.get_or_insert(log);
        }
        if c.waiting > 0 || c.handed.is_some() {
            return;
        }
        let broke = c.broke.take();
        self.current = None;
        if let Some(log) = broke {
            self.finish(press.id, OpenResult::Closed, log);
            self.late = None;
        }
    }

    /// Play started Steam: such a run is not held.
    pub fn started_by_play(&mut self, now: Duration, started: Started) {
        self.started(now, started, false);
    }

    fn started(&mut self, now: Duration, started: Started, held: bool) {
        if !started.cold {
            return;
        }
        let cause = match started.engine {
            StartEngine::Fine => None,
            StartEngine::Leftover => Some(EngineNotice::Leftover),
            StartEngine::Other => Some(EngineNotice::Other),
        };
        self.run = cause.map(|cause| Run {
            cause,
            shown: false,
            held,
            gone_since: None,
            next: now + limits::RUN_LOOK,
        });
    }

    /// The end of opening `id`; the notice is held after a failure and released otherwise.
    fn finish(&mut self, id: u64, result: OpenResult, log: Option<String>) {
        self.end = Some(OpenEnd {
            id,
            result,
            log: log.filter(|_| result.is_failure()),
            log_shown: None,
        });
        self.hold(result.is_failure());
    }

    fn hold(&mut self, held: bool) {
        if let Some(run) = &mut self.run {
            run.held = held;
        }
    }

    /// What is to be looked at now.
    pub fn due(&self, now: Duration) -> Due {
        let ask = |id, action, began, cold| {
            Due::Window(WindowAsk {
                id,
                action,
                since: now.saturating_sub(began),
                cold,
            })
        };
        match (&self.current, &self.late) {
            (Some(c), _) if now >= c.next => return ask(c.id, c.action(), c.began, c.cold),
            (None, Some(l)) if now >= l.next => return ask(l.id, l.action, l.began, l.cold),
            _ => {}
        }
        match &self.run {
            Some(run) if now >= run.next => Due::Run {
                missing: run.gone_since.is_some(),
            },
            _ => Due::Nothing,
        }
    }

    /// How long until something is due; `None`: nothing is watched.
    pub fn next(&self, now: Duration) -> Option<Duration> {
        let window = match (&self.current, &self.late) {
            (Some(c), _) => Some(c.next),
            (None, late) => late.as_ref().map(|l| l.next),
        };
        let run = self.run.as_ref().map(|r| r.next);
        let next = window.into_iter().chain(run).min()?;
        Some(next.saturating_sub(now))
    }

    /// The look that was due for opening `id`, begun at `at`. `log`: what a failure points at.
    pub fn looked(&mut self, id: u64, at: Duration, look: &WindowLook, log: Option<String>) {
        self.run_looked(at, look.steam);
        if let Some(c) = self.current_of(id) {
            let Some(result) = c.look(at, look) else {
                return;
            };
            if result == OpenResult::NoWindow {
                self.late = Some(Late {
                    id,
                    action: c.action(),
                    began: c.began,
                    cold: c.cold,
                    until: at + limits::LATE,
                    next: at + limits::LATE_LOOK,
                });
            }
            self.current = None;
            self.finish(id, result, log);
            return;
        }
        let Some(late) = self.late.as_mut().filter(|l| l.id == id) else {
            return;
        };
        late.next = at + limits::LATE_LOOK;
        let over = at >= late.until;
        if look.there == WindowThere::Yes {
            self.late = None;
            self.hold(false);
            // a failure the person closed is never sent again (C2)
            if self.end.as_ref().is_some_and(|e| e.id == id) {
                self.finish(id, OpenResult::Window, None);
            }
        } else if over {
            self.late = None;
        }
    }

    /// Whether Steam (`steam.exe` or the app's child) runs, seen at `at`.
    pub fn run_looked(&mut self, at: Duration, steam: bool) {
        let Some(run) = &mut self.run else {
            return;
        };
        since(&mut run.gone_since, !steam, at);
        run.next = at
            + match steam {
                true => limits::RUN_LOOK,
                false => limits::MISSING_LOOK,
            };
        if run
            .gone_since
            .is_some_and(|g| at.saturating_sub(g) >= limits::GONE)
        {
            self.run = None;
        }
    }

    /// The page drew the notice, or its failure card was closed or replaced (C5).
    pub fn shown(&mut self, sign: SteamSign, id: Option<u64>) {
        match sign {
            SteamSign::Notice => {
                if let Some(run) = &mut self.run {
                    run.shown = true;
                }
            }
            SteamSign::Failure => {
                self.end
                    .take_if(|e| e.result.is_failure() && Some(e.id) == id);
            }
        }
    }

    /// vuretro itself closes Steam: the opening is over without an end, and so is the run. An old
    /// failure goes too: it would speak of a Steam that is no more (R6).
    pub fn closing(&mut self) {
        self.closed_to = self.last_id;
        self.current = None;
        self.end = None;
        self.late = None;
        self.run = None;
    }
}
