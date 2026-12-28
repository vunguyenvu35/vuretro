//! Steam, the Windows client run under Wine (STEAM-1, ADR-008, ADR-009): the rules that need no
//! disk, process or network. The setup plan and its order, the free-space verdict, the state of
//! the setup as the page sees it, the time limits, and the payloads of the commands and events
//! (INTERFACE-SPEC 2.8). The adapter (`vuretro-library::adapters::steam`) does the work.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The only engine Steam runs on (RULE-WINE-20; Staging draws a black window, RULE-WINE-09). The
/// same id as the library's pinned Sikarugir engine; nothing the person sets changes it.
pub const STEAM_ENGINE: &str = "sikarugir-10.0";

/// Free space the setup needs on the data volume (DE Q-24: 2.2 GB measured after the first
/// update, about 1.8 times that for the next one).
pub const SETUP_NEEDS: u64 = 4_000_000_000;
/// And the engine, when it is not on the Mac yet (0.96 GB unpacked, RULE-WINE-33).
pub const ENGINE_NEEDS: u64 = 1_000_000_000;

/// The version of `state.json` this app writes and understands (DATA-DICTIONARY 12.6).
pub const STATE_VERSION: u32 = 1;

/// Winetricks verbs the Steam setup runs (DE Q-22: none). Kept as a list so the plan's rule
/// "Windows 10 after every winetricks step" holds if G-1 ever adds one.
pub const WINETRICKS_VERBS: &[&str] = &[];

/// Time limits (tech design 6.5), used by the setup, the shutdown and Play.
pub mod limits {
    use std::time::Duration;
    /// Setup: from the first start of Steam to its login UI process.
    pub const FIRST_START: Duration = Duration::from_secs(300);
    /// Play: start to Ready with a saved login (slice 3).
    pub const READY: Duration = Duration::from_secs(210);
    /// Play: waiting for the person to sign in (slice 3).
    pub const SIGN_IN: Duration = Duration::from_secs(600);
    /// Play: after `-applaunch`, until a game process is seen (slice 3).
    pub const GAME_START: Duration = Duration::from_secs(180);
    /// Steam gone this soon after its start counts as "did not start".
    pub const EARLY_END: Duration = Duration::from_secs(10);
    /// Play: how often a wait looks at Steam (processes; the sign-in check once Steam is up).
    pub const POLL: Duration = Duration::from_secs(2);
    /// Play: how often the game's processes are looked at while it plays.
    pub const FOLLOW_PROBE: Duration = Duration::from_secs(2);
    /// Play: the game has ended when none of its processes was seen for this long.
    pub const END_DEBOUNCE: Duration = Duration::from_secs(5);
    /// Play: Stop sends SIGTERM, then SIGKILL after this long.
    pub const STOP_GRACE: Duration = Duration::from_secs(3);
    /// Play: the `steam.exe -applaunch` hand-off process (TD 6.2 c), ended when it hangs.
    pub const HAND_OFF: Duration = Duration::from_secs(30);
    /// Play: the `reg query` of `ActiveUser` (TD 6.5), ended when it hangs.
    pub const SIGN_IN_CHECK: Duration = Duration::from_secs(5);
    /// The silent installer (`/S`).
    pub const INSTALL: Duration = Duration::from_secs(120);
    /// `winecfg /v win10`, and `wineserver -w` after it.
    pub const WINDOWS10: Duration = Duration::from_secs(10);
    /// Shutdown: the `steam.exe -shutdown` hand-off process.
    pub const SHUTDOWN_HANDOFF: Duration = Duration::from_secs(10);
    /// Shutdown: Steam's own end after it was asked.
    pub const SHUTDOWN_STEAM: Duration = Duration::from_secs(20);
    /// Shutdown: `wineserver -w` after `wineserver -k`.
    pub const SHUTDOWN_SERVER: Duration = Duration::from_secs(5);
    /// Remove Steam: `wineserver -w` after `wineserver -k`.
    pub const REMOVE_SERVER: Duration = Duration::from_secs(10);
    /// Shutdown: `wineserver -k` itself (it only signals).
    pub const SHUTDOWN_KILL: Duration = Duration::from_secs(2);
    /// Shutdown: what is left after `wineserver -k` is ended by force, and given this long to go
    /// (DEF-034).
    pub const SHUTDOWN_LEFTOVER: Duration = Duration::from_secs(2);
    /// Shutdown: how long a start of Steam under way is given to give up; what it takes is taken
    /// off Steam's own time (DEF-034).
    pub const SHUTDOWN_START: Duration = Duration::from_secs(5);
    /// Quit: how long a running setup is given to let go after Stop, before Steam is closed.
    pub const SHUTDOWN_SETUP: Duration = Duration::from_secs(3);
    /// Quit: the whole wait for Steam, everything included (ADR-008).
    pub const QUIT: Duration = Duration::from_secs(35);

    /// The wait for Steam's own end at quit: what the 35 s leave after the other steps, at
    /// most `SHUTDOWN_STEAM`.
    pub fn quit_steam_wait() -> Duration {
        let others =
            SHUTDOWN_SETUP + SHUTDOWN_HANDOFF + SHUTDOWN_KILL + SHUTDOWN_SERVER + SHUTDOWN_LEFTOVER;
        QUIT.saturating_sub(others).min(SHUTDOWN_STEAM)
    }
}

/// The state of the Steam setup as the page sees it (`SteamStatus.state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SteamState {
    /// This build has no Steam (not macOS).
    Unavailable,
    NotSetUp,
    /// Marks missing, or a `state.json` of another version.
    Incomplete,
    SettingUp,
    Stopped,
    Starting,
    /// Running, not known to be signed in.
    SignedOut,
    Ready,
    Stopping,
}

/// What `steam_status` and the `steam-state` event carry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SteamStatus {
    pub available: bool,
    pub state: SteamState,
    /// How many installed Steam games were found.
    pub games: u32,
}

impl SteamStatus {
    /// What a build without Steam answers.
    pub fn unavailable() -> SteamStatus {
        SteamStatus {
            available: false,
            state: SteamState::Unavailable,
            games: 0,
        }
    }
}

/// The closed list of Steam failures (`SteamIssue.kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum IssueKind {
    NotMac,
    Busy,
    NotSetUp,
    NoSpace,
    EngineDownload,
    InstallerDownload,
    InstallerUnverified,
    InstallFailed,
    SteamDidNotStart,
    NoWindow,
    NotReady,
    NotSignedIn,
    NotInstalled,
    GameDidNotStart,
    Cancelled,
    Other,
}

/// A Steam failure for the page: a kind and the log to show. Never a raw Wine or Steam line,
/// exit code or hash (REQ-STEAM-24); those go to the log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamIssue {
    pub kind: IssueKind,
    /// Bytes, only for `noSpace`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free: Option<u64>,
    /// Full path of the log to show, when there is one.
    pub log: Option<String>,
    /// The same with the home folder written `~` (filled by the shell).
    pub log_shown: Option<String>,
}

impl SteamIssue {
    pub fn new(kind: IssueKind) -> SteamIssue {
        SteamIssue {
            kind,
            needed: None,
            free: None,
            log: None,
            log_shown: None,
        }
    }

    /// The same issue, pointing at a log.
    pub fn with_log(mut self, log: impl Into<String>) -> SteamIssue {
        self.log = Some(log.into());
        self
    }
}

/// A step of the setup as the page names it (`steam-setup-progress.step`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SetupStep {
    Space,
    Engine,
    Prefix,
    Windows10,
    Download,
    Install,
    FirstStart,
}

/// The `steam-setup-progress` payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SetupProgress {
    pub step: SetupStep,
    pub percent: Option<u8>,
}

/// One step of the plan the adapter runs (tech design 3.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanStep {
    Space,
    Engine,
    Prefix,
    Winetricks(String),
    Windows10,
    Download,
    Install,
    FirstStart,
}

impl PlanStep {
    /// The mark written to `state.json` when the step is done (`None`: no mark).
    pub fn mark(&self) -> Option<String> {
        match self {
            PlanStep::Space | PlanStep::Download => None,
            PlanStep::Engine => Some("engine".into()),
            PlanStep::Prefix => Some("prefix".into()),
            PlanStep::Winetricks(verb) => Some(format!("winetricks:{verb}")),
            PlanStep::Windows10 => Some("windows10".into()),
            PlanStep::Install => Some("installer".into()),
            PlanStep::FirstStart => Some("client".into()),
        }
    }

    /// The step the page shows for it.
    pub fn shown(&self) -> SetupStep {
        match self {
            PlanStep::Space => SetupStep::Space,
            PlanStep::Engine => SetupStep::Engine,
            PlanStep::Prefix | PlanStep::Winetricks(_) => SetupStep::Prefix,
            PlanStep::Windows10 => SetupStep::Windows10,
            PlanStep::Download => SetupStep::Download,
            PlanStep::Install => SetupStep::Install,
            PlanStep::FirstStart => SetupStep::FirstStart,
        }
    }
}

/// `state.json` (version 1, DATA-DICTIONARY 12.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupRecord {
    pub version: u32,
    pub engine: String,
    #[serde(default)]
    pub done: Vec<String>,
    #[serde(default)]
    pub installer_sha256: Option<String>,
    #[serde(default)]
    pub created: u64,
}

/// The marks of a whole setup, in order.
pub const ALL_MARKS: [&str; 5] = ["engine", "prefix", "windows10", "installer", "client"];

impl SetupRecord {
    /// A new record of this version, made at `created`.
    pub fn new(created: u64) -> SetupRecord {
        SetupRecord {
            version: STATE_VERSION,
            engine: STEAM_ENGINE.to_string(),
            done: Vec::new(),
            installer_sha256: None,
            created,
        }
    }

    /// Read the file's text; `None` when it is not a record (a missing or broken file reads as
    /// "not set up").
    pub fn parse(text: &str) -> Option<SetupRecord> {
        serde_json::from_str(text).ok()
    }

    /// The `version` of a `state.json`, read on its own (a newer file may not fit the rest of
    /// version 1); `None` when the text has no number `version`.
    pub fn stored_version(text: &str) -> Option<u32> {
        let value: serde_json::Value = serde_json::from_str(text).ok()?;
        let v = value.get("version")?.as_u64()?;
        u32::try_from(v).ok()
    }

    /// The text written to the file.
    pub fn to_text(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Whether every step is done, in a file of this version.
    pub fn complete(&self) -> bool {
        self.version == STATE_VERSION && ALL_MARKS.iter().all(|m| self.done.iter().any(|d| d == m))
    }
}

/// The marks that still hold: when the prefix's `system.reg` is missing, everything after the
/// engine is made again.
pub fn effective_done(done: &[String], system_reg: bool) -> Vec<String> {
    if system_reg {
        return done.to_vec();
    }
    done.iter().filter(|m| *m == "engine").cloned().collect()
}

/// The steps to run, in order, from the marks already done (`effective_done` first). `space`
/// always comes first; `windows10` comes after every winetricks step and runs again when one of
/// them is not done; the download runs only when the install is not done. Empty when nothing is
/// left.
pub fn setup_plan(done: &[String], verbs: &[&str]) -> Vec<PlanStep> {
    let has = |m: &str| done.iter().any(|d| d == m);
    let mut steps = Vec::new();
    if !has("engine") {
        steps.push(PlanStep::Engine);
    }
    if !has("prefix") {
        steps.push(PlanStep::Prefix);
    }
    let mut verb_left = false;
    for verb in verbs {
        let step = PlanStep::Winetricks(verb.to_string());
        if !step.mark().is_some_and(|m| has(&m)) {
            steps.push(step);
            verb_left = true;
        }
    }
    // a verb such as vcrun2015 leaves Windows 7 behind (RULE-WINE-07): Windows 10 comes after it
    if verb_left || !has("windows10") {
        steps.push(PlanStep::Windows10);
    }
    if !has("installer") {
        steps.push(PlanStep::Download);
        steps.push(PlanStep::Install);
    }
    if !has("client") {
        steps.push(PlanStep::FirstStart);
    }
    if !steps.is_empty() {
        steps.insert(0, PlanStep::Space);
    }
    steps
}

/// What the adapter does for each step of the plan.
pub trait SetupWork {
    /// Run one step; `percent` gets a download's progress.
    fn run(&mut self, step: &PlanStep, percent: &dyn Fn(Option<u8>)) -> Result<(), SteamIssue>;
    /// Keep a mark (written to `state.json` at once).
    fn record(&mut self, mark: &str) -> Result<(), SteamIssue>;
}

/// Run the plan in order. `cancel` is looked at before every step; a failed step stops the run
/// and leaves the marks of the steps before it (REQ-STEAM-07). `progress` gets each step as it
/// starts, and the downloads' percentages.
pub fn run_plan(
    plan: &[PlanStep],
    work: &mut dyn SetupWork,
    cancel: &AtomicBool,
    progress: &dyn Fn(SetupStep, Option<u8>),
) -> Result<(), SteamIssue> {
    for step in plan {
        if cancel.load(Ordering::SeqCst) {
            return Err(SteamIssue::new(IssueKind::Cancelled));
        }
        let shown = step.shown();
        progress(shown, None);
        work.run(step, &|p| progress(shown, p))?;
        if let Some(mark) = step.mark() {
            work.record(&mark)?;
        }
    }
    Ok(())
}

/// Whether there is room for the setup (REQ-STEAM-05): `free` the bytes free on the data volume
/// (`None` when it cannot be read: that does not block).
pub fn space_verdict(free: Option<u64>, engine_present: bool) -> Result<(), SteamIssue> {
    let needed = SETUP_NEEDS + if engine_present { 0 } else { ENGINE_NEEDS };
    match free {
        Some(free) if free < needed => Err(SteamIssue {
            needed: Some(needed),
            free: Some(free),
            ..SteamIssue::new(IssueKind::NoSpace)
        }),
        _ => Ok(()),
    }
}

/// One look at the processes of the Steam prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Probe {
    /// `steam.exe` runs.
    pub steam: bool,
    /// Steam's UI process (`steamwebhelper.exe`) runs.
    pub helper: bool,
    /// Any process of the prefix runs (setup steps, the server...).
    pub any: bool,
}

/// The state from the record, the probe and what the app is doing. `signed_in` is `None` when it
/// was not asked: a running Steam is then `signedOut`. The status always passes `None`; the
/// sign-in is found by the watch (`steam_sign_in_tick`).
pub fn derive_state(
    record: Option<&SetupRecord>,
    probe: &Probe,
    stopping: bool,
    signed_in: Option<bool>,
) -> SteamState {
    let Some(record) = record else {
        return SteamState::NotSetUp;
    };
    if !record.complete() {
        return SteamState::Incomplete;
    }
    if stopping {
        return SteamState::Stopping;
    }
    match (probe.steam, probe.helper, signed_in) {
        (false, _, _) => SteamState::Stopped,
        (true, false, _) => SteamState::Starting,
        (true, true, Some(true)) => SteamState::Ready,
        (true, true, _) => SteamState::SignedOut,
    }
}

/// Lets the setup's progress through at most four times a second (ADR-004 throttling): a new
/// step always passes; a percentage passes when it changed and 250 ms went by.
#[derive(Debug, Default)]
pub struct ProgressGate {
    last: Option<(SetupStep, Option<u8>, u64)>,
}

/// The least time between two percentages.
pub const PROGRESS_GAP: Duration = Duration::from_millis(250);

impl ProgressGate {
    /// Whether to send this report, at `now_ms`.
    pub fn admit(&mut self, step: SetupStep, percent: Option<u8>, now_ms: u64) -> bool {
        let pass = match self.last {
            None => true,
            Some((s, _, _)) if s != step => true,
            Some((_, p, _)) if p == percent => false,
            Some(_) if percent == Some(100) => true,
            Some((_, _, at)) => now_ms.saturating_sub(at) >= PROGRESS_GAP.as_millis() as u64,
        };
        if pass {
            self.last = Some((step, percent, now_ms));
        }
        pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // TA conformance must-fix 2: the version is read before anything else of the file
    #[test]
    fn the_version_of_a_state_file_is_read_on_its_own() {
        assert_eq!(
            SetupRecord::stored_version(r#"{"version":1,"engine":"x","done":[]}"#),
            Some(1)
        );
        assert_eq!(
            SetupRecord::stored_version(r#"{"version":2,"done":{"a":1},"created":"yesterday"}"#),
            Some(2)
        );
        assert_eq!(SetupRecord::stored_version(r#"{"version":"1"}"#), None);
        assert_eq!(SetupRecord::stored_version("not json"), None);
        assert_eq!(SetupRecord::stored_version("{}"), None);
    }

    // TA conformance must-fix 1: the quit waits add up to 35 s at most (ADR-008)
    #[test]
    fn the_quit_waits_add_up_to_the_35_seconds_of_adr_008() {
        use limits::*;
        let wait = quit_steam_wait();
        assert!(
            wait > Duration::from_secs(5),
            "Steam still gets time to close: {wait:?}"
        );
        assert!(wait <= SHUTDOWN_STEAM);
        let after = SHUTDOWN_KILL + SHUTDOWN_SERVER + SHUTDOWN_LEFTOVER;
        assert!(SHUTDOWN_SETUP + SHUTDOWN_HANDOFF + wait + after <= QUIT);
        // a start under way is waited for within Steam's own time
        assert!(SHUTDOWN_START < wait);
    }
    use std::cell::RefCell;

    fn marks(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_setup_uses_the_sikarugir_engine_and_nothing_the_person_set() {
        assert_eq!(STEAM_ENGINE, "sikarugir-10.0");
        assert_eq!(SetupRecord::new(5).engine, "sikarugir-10.0");
    }

    #[test]
    fn a_new_setup_runs_every_step_in_order() {
        assert_eq!(
            setup_plan(&[], &[]),
            vec![
                PlanStep::Space,
                PlanStep::Engine,
                PlanStep::Prefix,
                PlanStep::Windows10,
                PlanStep::Download,
                PlanStep::Install,
                PlanStep::FirstStart,
            ]
        );
    }

    #[test]
    fn windows_10_comes_after_every_winetricks_step() {
        let plan = setup_plan(&[], &["vcrun2015", "corefonts"]);
        let win10 = plan.iter().position(|s| *s == PlanStep::Windows10).unwrap();
        let prefix = plan.iter().position(|s| *s == PlanStep::Prefix).unwrap();
        assert!(prefix < win10);
        for (i, s) in plan.iter().enumerate() {
            if matches!(s, PlanStep::Winetricks(_)) {
                assert!(i < win10, "{s:?} after Windows 10 in {plan:?}");
            }
        }
        // Windows 10 done but a verb is not: it runs again, after the verb
        let plan = setup_plan(&marks(&["engine", "prefix", "windows10"]), &["vcrun2015"]);
        assert_eq!(
            plan[..3],
            [
                PlanStep::Space,
                PlanStep::Winetricks("vcrun2015".into()),
                PlanStep::Windows10
            ]
        );
    }

    #[test]
    fn a_plan_resumes_from_every_subset_of_marks() {
        // every prefix of the marks (a setup stops at a step and keeps the ones before it)
        for n in 0..=ALL_MARKS.len() {
            let done = marks(&ALL_MARKS[..n]);
            let plan = setup_plan(&done, &[]);
            for step in &plan {
                if let Some(m) = step.mark() {
                    assert!(!done.contains(&m), "{m} is done and planned again ({n})");
                }
            }
            if n == ALL_MARKS.len() {
                assert!(plan.is_empty(), "a whole setup has nothing left: {plan:?}");
            } else {
                assert_eq!(plan[0], PlanStep::Space, "space first ({n})");
            }
            // the download only goes with the install
            let dl = plan.contains(&PlanStep::Download);
            assert_eq!(dl, plan.contains(&PlanStep::Install), "{plan:?}");
        }
        // only the client missing: the first start alone
        assert_eq!(
            setup_plan(&marks(&ALL_MARKS[..4]), &[]),
            vec![PlanStep::Space, PlanStep::FirstStart]
        );
    }

    #[test]
    fn the_marks_after_the_engine_are_dropped_when_the_prefix_has_no_registry() {
        let all = marks(&ALL_MARKS);
        assert_eq!(effective_done(&all, false), marks(&["engine"]));
        assert_eq!(effective_done(&all, true), all);
        assert_eq!(effective_done(&[], false), Vec::<String>::new());
        let plan = setup_plan(&effective_done(&all, false), &[]);
        assert_eq!(plan[1], PlanStep::Prefix);
    }

    #[test]
    fn each_step_has_its_mark_and_its_shown_step() {
        assert_eq!(PlanStep::Space.mark(), None);
        assert_eq!(PlanStep::Engine.mark().as_deref(), Some("engine"));
        assert_eq!(PlanStep::Prefix.mark().as_deref(), Some("prefix"));
        assert_eq!(
            PlanStep::Winetricks("x".into()).mark().as_deref(),
            Some("winetricks:x")
        );
        assert_eq!(PlanStep::Windows10.mark().as_deref(), Some("windows10"));
        assert_eq!(PlanStep::Download.mark(), None);
        assert_eq!(PlanStep::Install.mark().as_deref(), Some("installer"));
        assert_eq!(PlanStep::FirstStart.mark().as_deref(), Some("client"));
        assert_eq!(PlanStep::Winetricks("x".into()).shown(), SetupStep::Prefix);
        assert_eq!(PlanStep::FirstStart.shown(), SetupStep::FirstStart);
    }

    /// Records what was run; fails at one step.
    struct Work {
        ran: RefCell<Vec<PlanStep>>,
        recorded: Vec<String>,
        fail_at: Option<PlanStep>,
        cancel_after: Option<(PlanStep, &'static AtomicBool)>,
    }

    impl SetupWork for Work {
        fn run(&mut self, step: &PlanStep, percent: &dyn Fn(Option<u8>)) -> Result<(), SteamIssue> {
            self.ran.borrow_mut().push(step.clone());
            if *step == PlanStep::Engine {
                percent(Some(40));
            }
            if let Some((s, flag)) = &self.cancel_after {
                if s == step {
                    flag.store(true, Ordering::SeqCst);
                }
            }
            if self.fail_at.as_ref() == Some(step) {
                return Err(SteamIssue::new(IssueKind::InstallerUnverified));
            }
            Ok(())
        }
        fn record(&mut self, mark: &str) -> Result<(), SteamIssue> {
            self.recorded.push(mark.to_string());
            Ok(())
        }
    }

    fn work(fail_at: Option<PlanStep>) -> Work {
        Work {
            ran: RefCell::new(Vec::new()),
            recorded: Vec::new(),
            fail_at,
            cancel_after: None,
        }
    }

    #[test]
    fn the_install_never_runs_after_a_failed_verification_and_earlier_marks_stay() {
        let mut w = work(Some(PlanStep::Download));
        let seen = RefCell::new(Vec::new());
        let r = run_plan(
            &setup_plan(&[], &[]),
            &mut w,
            &AtomicBool::new(false),
            &|s, p| seen.borrow_mut().push((s, p)),
        );
        assert_eq!(r.unwrap_err().kind, IssueKind::InstallerUnverified);
        assert!(!w.ran.borrow().contains(&PlanStep::Install));
        assert_eq!(w.recorded, marks(&["engine", "prefix", "windows10"]));
        let seen = seen.into_inner();
        assert_eq!(seen[0], (SetupStep::Space, None));
        assert!(seen.contains(&(SetupStep::Engine, Some(40))));
        assert_eq!(seen.last(), Some(&(SetupStep::Download, None)));
    }

    #[test]
    fn a_whole_run_records_every_mark_in_order() {
        let mut w = work(None);
        run_plan(
            &setup_plan(&[], &[]),
            &mut w,
            &AtomicBool::new(false),
            &|_, _| {},
        )
        .unwrap();
        assert_eq!(w.recorded, marks(&ALL_MARKS));
    }

    #[test]
    fn a_cancel_stops_at_the_next_step_boundary() {
        static FLAG: AtomicBool = AtomicBool::new(false);
        FLAG.store(false, Ordering::SeqCst);
        let mut w = work(None);
        w.cancel_after = Some((PlanStep::Prefix, &FLAG));
        let r = run_plan(&setup_plan(&[], &[]), &mut w, &FLAG, &|_, _| {});
        assert_eq!(r.unwrap_err().kind, IssueKind::Cancelled);
        assert_eq!(w.ran.borrow().last(), Some(&PlanStep::Prefix));
        assert_eq!(w.recorded, marks(&["engine", "prefix"]));
    }

    #[test]
    fn too_little_space_gives_both_numbers_and_an_unknown_value_goes_on() {
        let e = space_verdict(Some(3_000_000_000), true).unwrap_err();
        assert_eq!(e.kind, IssueKind::NoSpace);
        assert_eq!(e.needed, Some(SETUP_NEEDS));
        assert_eq!(e.free, Some(3_000_000_000));
        let e = space_verdict(Some(4_500_000_000), false).unwrap_err();
        assert_eq!(e.needed, Some(SETUP_NEEDS + ENGINE_NEEDS));
        assert!(space_verdict(Some(4_500_000_000), true).is_ok());
        assert!(space_verdict(Some(SETUP_NEEDS), true).is_ok());
        assert!(space_verdict(None, false).is_ok());
    }

    #[test]
    fn state_json_reads_writes_and_refuses_what_is_not_a_record() {
        let text = r#"{"version":1,"engine":"sikarugir-10.0","done":["engine","prefix","windows10","installer","client"],"installer_sha256":"7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb","created":1797800000,"later":true}"#;
        let r = SetupRecord::parse(text).unwrap();
        assert!(r.complete());
        assert_eq!(r.created, 1797800000);
        assert_eq!(SetupRecord::parse(&r.to_text()), Some(r.clone()));
        let v: serde_json::Value = serde_json::from_str(&r.to_text()).unwrap();
        assert_eq!(v["version"], 1);
        assert_eq!(v["engine"], "sikarugir-10.0");
        // defaults of the optional fields
        let r = SetupRecord::parse(r#"{"version":1,"engine":"sikarugir-10.0"}"#).unwrap();
        assert!(r.done.is_empty() && r.installer_sha256.is_none() && r.created == 0);
        assert!(!r.complete());
        for bad in ["", "{", "[]", r#"{"engine":"x"}"#, r#"{"version":1}"#] {
            assert_eq!(SetupRecord::parse(bad), None, "{bad}");
        }
        // a newer version is read but never complete
        let newer = SetupRecord::parse(
            r#"{"version":2,"engine":"x","done":["engine","prefix","windows10","installer","client"]}"#,
        )
        .unwrap();
        assert!(!newer.complete());
    }

    #[test]
    fn the_state_follows_the_record_and_the_processes() {
        let whole = SetupRecord {
            done: marks(&ALL_MARKS),
            ..SetupRecord::new(1)
        };
        let half = SetupRecord {
            done: marks(&["engine"]),
            ..SetupRecord::new(1)
        };
        let none = Probe::default();
        let up = Probe {
            steam: true,
            helper: true,
            any: true,
        };
        let early = Probe {
            steam: true,
            helper: false,
            any: true,
        };
        assert_eq!(derive_state(None, &none, false, None), SteamState::NotSetUp);
        assert_eq!(
            derive_state(Some(&half), &none, false, None),
            SteamState::Incomplete
        );
        assert_eq!(
            derive_state(Some(&whole), &none, false, None),
            SteamState::Stopped
        );
        assert_eq!(
            derive_state(Some(&whole), &early, false, None),
            SteamState::Starting
        );
        assert_eq!(
            derive_state(Some(&whole), &up, false, None),
            SteamState::SignedOut
        );
        assert_eq!(
            derive_state(Some(&whole), &up, false, Some(true)),
            SteamState::Ready
        );
        assert_eq!(
            derive_state(Some(&whole), &up, true, None),
            SteamState::Stopping
        );
        let newer = SetupRecord {
            version: 2,
            ..whole.clone()
        };
        assert_eq!(
            derive_state(Some(&newer), &up, false, None),
            SteamState::Incomplete
        );
    }

    #[test]
    fn progress_goes_out_at_most_four_times_a_second_and_every_new_step_passes() {
        let mut g = ProgressGate::default();
        assert!(g.admit(SetupStep::Engine, None, 0));
        assert!(!g.admit(SetupStep::Engine, Some(1), 10), "too soon");
        assert!(g.admit(SetupStep::Engine, Some(2), 260));
        assert!(!g.admit(SetupStep::Engine, Some(2), 600), "unchanged");
        assert!(
            !g.admit(SetupStep::Engine, Some(3), 400),
            "too soon after 260"
        );
        assert!(g.admit(SetupStep::Engine, Some(3), 520));
        assert!(g.admit(SetupStep::Prefix, None, 701), "a new step");
        assert!(
            g.admit(SetupStep::Prefix, Some(100), 710),
            "the last percentage"
        );
    }

    #[test]
    fn the_payloads_have_the_contract_names() {
        let s = serde_json::to_value(SteamStatus {
            available: true,
            state: SteamState::NotSetUp,
            games: 0,
        })
        .unwrap();
        assert_eq!(
            s,
            serde_json::json!({"available": true, "state": "notSetUp", "games": 0})
        );
        let mut i = SteamIssue::new(IssueKind::NoSpace);
        i.needed = Some(5);
        i.free = Some(1);
        assert_eq!(
            serde_json::to_value(&i).unwrap(),
            serde_json::json!({"kind": "noSpace", "needed": 5, "free": 1, "log": null, "logShown": null})
        );
        let i = SteamIssue::new(IssueKind::InstallerUnverified).with_log("/l/steam-setup.log");
        assert_eq!(
            serde_json::to_value(&i).unwrap(),
            serde_json::json!({"kind": "installerUnverified", "log": "/l/steam-setup.log", "logShown": null})
        );
        let kinds = [
            (IssueKind::NotMac, "notMac"),
            (IssueKind::Busy, "busy"),
            (IssueKind::NotSetUp, "notSetUp"),
            (IssueKind::EngineDownload, "engineDownload"),
            (IssueKind::InstallerDownload, "installerDownload"),
            (IssueKind::InstallFailed, "installFailed"),
            (IssueKind::SteamDidNotStart, "steamDidNotStart"),
            (IssueKind::NoWindow, "noWindow"),
            (IssueKind::NotReady, "notReady"),
            (IssueKind::NotSignedIn, "notSignedIn"),
            (IssueKind::NotInstalled, "notInstalled"),
            (IssueKind::GameDidNotStart, "gameDidNotStart"),
            (IssueKind::Cancelled, "cancelled"),
            (IssueKind::Other, "other"),
        ];
        for (k, name) in kinds {
            assert_eq!(serde_json::to_value(k).unwrap(), serde_json::json!(name));
        }
        for (st, name) in [
            (SteamState::Unavailable, "unavailable"),
            (SteamState::Incomplete, "incomplete"),
            (SteamState::SettingUp, "settingUp"),
            (SteamState::Stopped, "stopped"),
            (SteamState::Starting, "starting"),
            (SteamState::SignedOut, "signedOut"),
            (SteamState::Ready, "ready"),
            (SteamState::Stopping, "stopping"),
        ] {
            assert_eq!(serde_json::to_value(st).unwrap(), serde_json::json!(name));
        }
        assert_eq!(
            serde_json::to_value(SetupProgress {
                step: SetupStep::FirstStart,
                percent: None
            })
            .unwrap(),
            serde_json::json!({"step": "firstStart", "percent": null})
        );
        assert_eq!(
            serde_json::to_value(SetupStep::Windows10).unwrap(),
            serde_json::json!("windows10")
        );
    }
}
