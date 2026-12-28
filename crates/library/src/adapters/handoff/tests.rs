//! H5 to H11, H17 (its fake half), H18 and H20 to H22 of the tech design PC-HANDOFF-1, section 8.
//! A fake machine and a fake clock: no process is started or looked at.

use super::super::wine_procs::matching::{WalkEnd, WalkStep};
use super::super::wine_procs::windows_macos::MacWindow;
use super::super::wine_procs::{ProcInfo, ProcSys, ServerDir};
use super::Handoff;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use vuretro_core::steam_play::Clock;

/// The wall clock when Play is pressed, in seconds.
const WALL: i64 = 1_000_000;
/// When the process Play started ends, in most tests (ms after Play).
const ENDED: u64 = 2_000;
const GAME: &str = r"C:\Game\game.exe";

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Ours,
    /// Another prefix's server.
    Other,
    /// Nothing mapped yet.
    Nothing,
    /// Its mappings take this many looks to walk; then it is ours.
    After(u64),
}

#[derive(Clone)]
struct P {
    pid: u32,
    /// Its start on the wall clock, in seconds from `WALL`.
    start: i64,
    cmd: String,
    /// What the process table still says, when that is not the truth.
    stale: Option<&'static str>,
    held: Held,
    /// The processor time it has used (ms), by the time since Play. By default it is busy.
    cpu: fn(u64) -> Option<u64>,
    /// Its window in the Mac's list, by the time since Play.
    window: fn(u64) -> Option<MacWindow>,
}

fn p(pid: u32, start: i64, cmd: &str) -> P {
    P {
        pid,
        start,
        cmd: cmd.into(),
        stale: None,
        held: Held::Ours,
        cpu: Some,
        window: |_| None,
    }
}

/// A Mac whose processes are a function of the time since Play (ms).
struct Mac {
    now: Mutex<u64>,
    /// How far the wall clock moved by itself (sleep, or set by hand), by time.
    shift: fn(u64) -> i64,
    procs: Box<dyn Fn(u64) -> Vec<P> + Send + Sync>,
    looks: Mutex<usize>,
    /// Looks at some processes only.
    asked: Mutex<usize>,
    checks: Mutex<usize>,
    signals: Mutex<usize>,
    /// When the list of windows can be read.
    lists: fn(u64) -> bool,
    /// When the prefix's folder can be read.
    readable: fn(u64) -> bool,
}

impl Mac {
    fn new(procs: impl Fn(u64) -> Vec<P> + Send + Sync + 'static) -> Mac {
        Mac {
            now: Mutex::new(0),
            shift: |_| 0,
            procs: Box::new(procs),
            looks: Mutex::new(0),
            asked: Mutex::new(0),
            checks: Mutex::new(0),
            signals: Mutex::new(0),
            lists: |_| true,
            readable: |_| true,
        }
    }
    fn at(&self) -> u64 {
        *self.now.lock().unwrap()
    }
    /// A process is not there before its start.
    fn there(&self) -> Vec<P> {
        let at = self.at();
        let mut procs = (self.procs)(at);
        procs.retain(|p| p.start * 1_000 <= at as i64);
        procs
    }
    fn info(p: P, fresh: bool) -> ProcInfo {
        let cmd = match p.stale {
            Some(stale) if !fresh => stale.to_string(),
            _ => p.cmd,
        };
        ProcInfo {
            pid: p.pid,
            wine: !cmd.contains("wineserver"),
            cmd: if cmd.is_empty() { vec![] } else { vec![cmd] },
            start_time: (WALL + p.start) as u64,
        }
    }
    fn held(&self, pid: u32) -> Held {
        self.there()
            .iter()
            .find(|p| p.pid == pid)
            .map_or(Held::Nothing, |p| p.held)
    }
}

impl Clock for Mac {
    fn now(&self) -> Duration {
        Duration::from_millis(self.at())
    }
    fn sleep(&self, d: Duration) {
        *self.now.lock().unwrap() += d.as_millis() as u64;
    }
}

impl ProcSys for Mac {
    fn processes(&self) -> Vec<ProcInfo> {
        *self.looks.lock().unwrap() += 1;
        self.there()
            .into_iter()
            .map(|p| Mac::info(p, false))
            .collect()
    }
    fn processes_of(&self, pids: &[u32]) -> Vec<ProcInfo> {
        *self.asked.lock().unwrap() += 1;
        self.there()
            .into_iter()
            .filter(|p| pids.contains(&p.pid))
            .map(|p| Mac::info(p, true))
            .collect()
    }
    fn server_dir(&self, _: &Path) -> Option<ServerDir> {
        (self.readable)(self.at()).then(|| ServerDir::new(501, 1, 2))
    }
    // a Windows process holds its server by mappings only
    fn descriptor_paths(&self, _: u32) -> Option<Vec<PathBuf>> {
        Some(Vec::new())
    }
    fn region_walk(
        &self,
        pid: u32,
        from: u64,
        _: u32,
        budget: Duration,
        hit: &dyn Fn(&Path) -> bool,
    ) -> WalkStep {
        let step = |end, next, spent| WalkStep {
            end,
            next,
            calls: 1,
            spent,
        };
        let server = match self.held(pid) {
            Held::Ours => "server-1-2",
            Held::Other => "server-1-99",
            Held::Nothing => return step(WalkEnd::Ended, from, Duration::ZERO),
            Held::After(looks) if from < looks => {
                return step(WalkEnd::TimeBound, from + 1, budget)
            }
            Held::After(_) => "server-1-2",
        };
        let path = format!("/private/tmp/.wine-501/{server}/tmpmap-1");
        let end = if hit(Path::new(&path)) {
            WalkEnd::Hit
        } else {
            WalkEnd::Ended
        };
        step(end, from + 1, Duration::from_micros(100))
    }
    fn now_secs(&self) -> u64 {
        let at = self.at();
        (WALL + (at / 1000) as i64 + (self.shift)(at)) as u64
    }
    fn cpu_time(&self, pid: u32, _: u64) -> Option<Duration> {
        let p = self.there().into_iter().find(|p| p.pid == pid)?;
        (p.cpu)(self.at()).map(Duration::from_millis)
    }
    fn mac_windows(&self) -> Option<Vec<MacWindow>> {
        let window = |p: P| (p.window)(self.at()).map(|w| MacWindow { pid: p.pid, ..w });
        (self.lists)(self.at()).then(|| self.there().into_iter().filter_map(window).collect())
    }
    fn signal_if(&self, _: u32, _: u64, _: bool) -> bool {
        *self.signals.lock().unwrap() += 1;
        true
    }
    fn alive(&self, pid: u32, start_time: u64) -> bool {
        *self.checks.lock().unwrap() += 1;
        self.there()
            .iter()
            .any(|p| p.pid == pid && (WALL + p.start) as u64 == start_time)
    }
}

/// Play was pressed on `mac`, and the process it started has ended at `ended`.
fn play_until(mac: Mac, ended: u64) -> (Arc<Mac>, Handoff) {
    let mac = Arc::new(mac);
    let handoff = Handoff::new(mac.clone(), mac.clone(), Path::new("/prefix"));
    assert_eq!(handoff.ran_for(), None, "the started process runs");
    *mac.now.lock().unwrap() = ended;
    (mac, handoff)
}

fn play(mac: Mac) -> (Arc<Mac>, Handoff) {
    play_until(mac, ENDED)
}

/// Ask every 100 ms, as the watch does, until the session is over: when that was. At most four
/// hours.
fn over_at(mac: &Mac, handoff: &mut Handoff) -> u64 {
    while !handoff.is_over() {
        assert!(mac.at() < 14_400_000, "never over");
        mac.sleep(Duration::from_millis(100));
    }
    mac.at()
}

fn ms(n: u64) -> Option<Duration> {
    Some(Duration::from_millis(n))
}

fn between(at: u64, from: u64, to: u64) {
    assert!((from..=to).contains(&at), "{at}, not {from}..={to}");
}

const SERVICES: [&str; 5] = ["services", "winedevice", "plugplay", "svchost", "rpcss"];

fn services(first_pid: u32, start: i64) -> Vec<P> {
    (first_pid..)
        .zip(SERVICES)
        .map(|(pid, name)| p(pid, start, &format!(r"C:\windows\system32\{name}.exe")))
        .collect()
}

fn wineserver() -> P {
    p(50, 0, "/x/bin/wineserver")
}

/// `game` from `from` to `to` (ms), beside the services.
fn game_between(from: u64, to: u64, game: P) -> Mac {
    Mac::new(move |t| {
        let mut v = services(60, 0);
        if (from..to).contains(&t) {
            v.push(game.clone());
        }
        v
    })
}

// ---- the item itself, H8, H17 ----

#[test]
fn a_game_that_outlives_its_launcher_keeps_the_session_open() {
    let (mac, mut h) = play(game_between(1_000, 1_800_000, p(200, 1, GAME)));
    assert!(!h.is_over());
    let (looks, asked) = (*mac.looks.lock().unwrap(), *mac.asked.lock().unwrap());
    while mac.at() < 1_799_900 {
        assert!(!h.is_over());
        mac.sleep(Duration::from_millis(100));
    }
    // while it runs only its own life is asked for, twice a second
    assert_eq!(*mac.looks.lock().unwrap(), looks);
    assert_eq!(*mac.asked.lock().unwrap(), asked);
    assert!(*mac.checks.lock().unwrap() <= 3_700, "{:?}", mac.checks);
    between(over_at(&mac, &mut h), 1_800_000, 1_801_000);
    assert!(h.handed_off() && h.ends_prefix());
    let ran = h.ran_for().unwrap().as_millis() as u64;
    between(ran, 1_800_000, 1_800_600);
    assert_eq!(
        h.take_notes(),
        [
            "the launcher ended; following 1 programs",
            "the session ended: no program left"
        ]
    );
    assert_eq!(h.take_notes(), Vec::<String>::new());
}

#[test]
fn a_chain_of_launchers_and_a_game_that_restarts_itself_are_one_session() {
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = services(60, 0);
        if (1_500..4_000).contains(&t) {
            v.push(p(200, 1, r"C:\Game\second.exe"));
        }
        if (3_900..6_000).contains(&t) {
            v.push(p(201, 3, GAME));
        }
        // the game started again: for a second it holds nothing yet
        if (5_900..20_000).contains(&t) {
            let mut again = p(202, 5, GAME);
            if t < 7_000 {
                again.held = Held::Nothing;
            }
            v.push(again);
        }
        v
    }));
    between(over_at(&mac, &mut h), 20_000, 20_600);
}

#[test]
fn a_game_shown_by_its_bare_name_holds_the_session_and_stop_ends_it() {
    for name in ["game.exe", "Game.exe -dx11", "\"My Game.exe\" -w"] {
        let (mac, mut h) = play(game_between(1_000, 60_000, p(200, 1, name)));
        while mac.at() < 30_000 {
            assert!(!h.is_over(), "{name}");
            mac.sleep(Duration::from_millis(100));
        }
        h.stop();
        assert!(h.is_over() && h.ends_prefix());
        assert_eq!(h.ran_for(), ms(30_000));
        assert_eq!(h.take_notes().last().unwrap(), "the session ended: stopped");
    }
}

// ---- H18: a process that has only just started ----

#[test]
fn a_new_game_that_shows_nothing_and_then_its_launchers_name_is_followed() {
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = services(60, 0);
        if (1_900..30_000).contains(&t) {
            let mut game = p(200, 1, GAME);
            (game.cmd, game.held) = match t {
                0..=2_300 => ("".into(), Held::Nothing),
                2_301..=3_000 => (r"C:\windows\system32\cmd.exe".into(), Held::Ours),
                _ => ("game.exe".into(), Held::Ours),
            };
            v.push(game);
        }
        v
    }));
    between(over_at(&mac, &mut h), 30_000, 30_600);
}

#[test]
fn before_the_end_the_names_are_asked_for_once_more() {
    // the table kept what the game's parent was: a helper, or even a service
    for stale in [
        r"C:\windows\system32\cmd.exe",
        r"C:\windows\system32\explorer.exe",
    ] {
        let mut game = p(200, 1, GAME);
        game.stale = Some(stale);
        let (mac, mut h) = play(game_between(1_000, 60_000, game));
        between(over_at(&mac, &mut h), 60_000, 65_600);
    }
}

#[test]
fn a_program_whose_name_never_shows_is_taken_for_the_game() {
    let (mac, mut h) = play(game_between(1_900, 60_000, p(200, 1, "")));
    between(over_at(&mac, &mut h), 60_000, 60_600);
    // also when it comes at the very end of the wait for a crash reporter
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![p(300, 1, r"C:\Game\crashpad_handler.exe")];
        if (6_800..60_000).contains(&t) {
            v.push(p(200, 6, if t < 9_000 { "" } else { GAME }));
        }
        v
    }));
    between(over_at(&mac, &mut h), 60_000, 65_600);
}

// ---- H5, H20: services ----

#[test]
fn services_never_keep_a_session_open() {
    for with_server in [true, false] {
        let (mac, mut h) = play(Mac::new(move |t| {
            // five of an earlier server and five of this one
            let mut v = services(60, -500);
            if t > 0 {
                v.extend(services(70, 0));
            }
            if with_server {
                v.push(wineserver());
            }
            v
        }));
        assert_eq!(over_at(&mac, &mut h), ENDED, "at the first look");
        assert!(h.ends_prefix() && !h.handed_off());
        assert_eq!(h.ran_for(), ms(ENDED));
        assert_eq!(h.take_notes(), Vec::<String>::new());
    }
}

#[test]
fn the_wine_of_another_prefix_adds_no_wait() {
    let mut other = p(200, 1, r"C:\Program Files (x86)\Steam\steam.exe");
    other.held = Held::Other;
    let (mac, mut h) = play(game_between(1_000, 60_000, other));
    assert_eq!(over_at(&mac, &mut h), ENDED);
}

// ---- H6, H7: helpers and updaters ----

#[test]
fn a_helper_left_behind_is_waited_for_five_seconds() {
    for name in [
        r"C:\Game\crashpad_handler.exe",
        r"C:\windows\system32\winedbg.exe",
        r"C:\windows\system32\cmd.exe",
        "cmd",
    ] {
        let (mac, mut h) = play(game_between(1_000, u64::MAX, p(200, 1, name)));
        assert_eq!(over_at(&mac, &mut h), ENDED + 5_000, "{name}");
        assert_eq!(h.ran_for(), ms(ENDED), "the wait is not play time");
        assert!(h.ends_prefix() && !h.handed_off());
    }
}

#[test]
fn an_updater_holds_until_the_game_was_seen() {
    let updater = || p(200, 1, r"C:\Game\Updater.exe");
    let (mac, mut h) = play(Mac::new(move |t| {
        let mut v = vec![updater()];
        if (600_000..700_000).contains(&t) {
            v.push(p(201, 600, GAME));
        }
        v
    }));
    between(over_at(&mac, &mut h), 705_000, 705_600);
    between(h.ran_for().unwrap().as_millis() as u64, 700_000, 700_500);
    // one that ends with nothing after it ends the session
    let (mac, mut h) = play(game_between(1_000, 40_000, updater()));
    between(over_at(&mac, &mut h), 40_000, 40_600);
}

// ---- H9: the time ----

#[test]
fn the_wait_is_never_in_the_time() {
    let reporter = || p(300, 1, r"C:\Game\crashpad_handler.exe");
    for ended in [14_999, 15_000] {
        // the launcher alone
        let (mac, mut h) = play_until(Mac::new(move |_| vec![reporter()]), ended);
        assert_eq!(over_at(&mac, &mut h), ended + 5_000);
        assert_eq!(h.ran_for(), ms(ended));
    }
    let (mac, mut h) = play(Mac::new(move |t| {
        let mut v = vec![reporter()];
        if t < 8_000 {
            v.push(p(200, 1, GAME));
        }
        v
    }));
    assert_eq!(over_at(&mac, &mut h), 13_000);
    assert_eq!(h.ran_for(), ms(8_000));
}

// ---- H10: what was there before Play ----

#[test]
fn an_older_program_does_not_hold_and_is_not_ended() {
    let old = |name: &'static str| Mac::new(move |_| vec![p(200, -900, name), wineserver()]);
    let (mac, mut h) = play(old(GAME));
    assert_eq!(over_at(&mac, &mut h), ENDED);
    assert!(!h.ends_prefix());
    h.stop();
    assert!(h.is_over() && h.ends_prefix(), "Stop ends both");

    let (mac, mut h) = play(old(r"C:\windows\system32\winedevice.exe"));
    assert_eq!(over_at(&mac, &mut h), ENDED);
    assert!(h.ends_prefix());
}

// ---- H11: a look that was cut short ----

fn undecided(start: i64, looks: u64) -> P {
    let mut game = p(200, start, GAME);
    game.held = Held::After(looks);
    game
}

#[test]
fn a_look_that_was_cut_short_goes_on_at_the_next() {
    let (mac, mut h) = play(game_between(1_000, 60_000, undecided(1, 20)));
    between(over_at(&mac, &mut h), 60_000, 60_600);
}

#[test]
fn a_new_program_that_stays_undecided_holds_the_session() {
    let (mac, mut h) = play(game_between(1_000, 60_000, undecided(1, u64::MAX)));
    between(over_at(&mac, &mut h), 60_000, 60_600);
    between(h.ran_for().unwrap().as_millis() as u64, 60_000, 60_600);
    assert!(h.ends_prefix() && h.handed_off());
    // a look every 250 ms for 5 s, then every 2 s
    assert!(*mac.looks.lock().unwrap() <= 52, "{:?}", mac.looks);

    // also after a program that was the prefix's for sure
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![undecided(1, u64::MAX)];
        if t < 8_000 {
            v.push(p(201, 1, GAME));
        }
        v.retain(|_| t < 60_000);
        v
    }));
    between(over_at(&mac, &mut h), 60_000, 60_600);

    let (mac, mut h) = play(game_between(1_000, u64::MAX, undecided(1, u64::MAX)));
    while mac.at() < 30_000 {
        assert!(!h.is_over());
        mac.sleep(Duration::from_millis(100));
    }
    h.stop();
    assert!(h.is_over() && h.ends_prefix(), "Stop frees it");
    assert_eq!(h.ran_for(), ms(30_000));
}

// the folder was moved while the game runs: nothing can be told, and the game is kept
#[test]
fn a_prefix_that_cannot_be_read_does_not_end_the_session() {
    let mut mac = game_between(1_000, 1_800_000, p(200, 1, GAME));
    mac.readable = |_| false;
    let (mac, mut h) = play(mac);
    between(over_at(&mac, &mut h), 1_800_000, 1_805_600);
    let ran = h.ran_for().unwrap().as_millis() as u64;
    between(ran, 1_800_000, 1_800_600);
}

#[test]
fn a_program_that_proves_to_be_another_prefixs_was_no_play_time() {
    let (mac, mut h) = play(Mac::new(|t| {
        let mut other = undecided(1, u64::MAX);
        if t > 20_000 {
            other.held = Held::Other;
        }
        vec![other]
    }));
    between(over_at(&mac, &mut h), 20_000, 22_600);
    assert_eq!(h.ran_for(), ms(ENDED));
    assert!(!h.handed_off(), "the exit status is the game's again");
}

#[test]
fn an_undecided_program_from_before_play_does_not_hold_and_is_not_ended() {
    let (mac, mut h) = play(game_between(0, u64::MAX, undecided(-900, u64::MAX)));
    assert_eq!(over_at(&mac, &mut h), ENDED + 5_000);
    assert!(!h.ends_prefix());
    assert_eq!(
        h.take_notes(),
        ["the session ended: the look was cut short"]
    );
}

#[test]
fn while_waiting_a_look_is_taken_every_quarter_of_a_second() {
    let reporter = p(200, 1, r"C:\Game\crashpad_handler.exe");
    let (mac, mut h) = play(game_between(1_000, u64::MAX, reporter));
    let before = *mac.looks.lock().unwrap();
    while !h.is_over() {
        mac.sleep(Duration::from_millis(50));
    }
    assert_eq!(mac.at(), ENDED + 5_000);
    let looks = *mac.looks.lock().unwrap() - before;
    between(looks as u64, 15, 21);
}

// ---- H21, H22: the clocks ----

#[test]
fn sleep_neither_ends_the_session_nor_counts_as_play() {
    // the Mac sleeps for an hour while the game is starting
    let mut mac = Mac::new(|t| {
        let mut v = services(60, 0);
        if (1_900..60_000).contains(&t) {
            let mut game = p(200, 1, GAME);
            if t < 4_000 {
                (game.cmd, game.held) = ("".into(), Held::Nothing);
            }
            v.push(game);
        }
        v
    });
    mac.shift = |t| if t < 2_500 { 0 } else { 3_600 };
    let (mac, mut h) = play(mac);
    between(over_at(&mac, &mut h), 60_000, 60_600);

    // and while it is played
    let mut mac = game_between(1_000, 60_000, p(200, 1, GAME));
    mac.shift = |t| if t < 30_000 { 0 } else { 3_600 };
    let (mac, mut h) = play(mac);
    over_at(&mac, &mut h);
    between(h.ran_for().unwrap().as_millis() as u64, 60_000, 60_500);
}

#[test]
fn a_wall_clock_set_back_makes_no_game_older_than_play() {
    let mut mac = game_between(5_500, 60_000, p(200, 5 - 3_600, GAME));
    mac.shift = |t| if t < 5_000 { 0 } else { -3_600 };
    let (mac, mut h) = play_until(mac, 10_000);
    between(over_at(&mac, &mut h), 60_000, 60_600);
    assert!(h.ends_prefix());
}

// ---- option B, section 9: a program that never did any work is let go ----

const MINUTE: u64 = 60_000;
/// A program is first seen when the launcher ended, and its first minute does not count.
const LET_GO: u64 = ENDED + 11 * MINUTE;

fn quiet(pid: u32, start: i64) -> P {
    let mut p = p(pid, start, r"C:\Game\tray.exe");
    p.cpu = |_| Some(300);
    p
}

/// Like `quiet`, with this use of the processor.
fn using(cpu: fn(u64) -> Option<u64>) -> P {
    P {
        cpu,
        ..quiet(200, 1)
    }
}

/// The session lasts until its program ends at three hours, and is not let go.
fn is_kept(ended: u64, program: P) {
    let (mac, mut h) = play_until(game_between(1_000, 180 * MINUTE, program), ended);
    between(over_at(&mac, &mut h), 180 * MINUTE, 180 * MINUTE + 600);
    assert!(!h.let_go() && h.ends_prefix());
}

// I1
#[test]
fn a_program_that_never_did_any_work_is_let_go_and_left_alone() {
    let (mac, mut h) = play(game_between(1_000, u64::MAX, quiet(200, 1)));
    // not a moment earlier: `over_at` asks every 100 ms
    assert_eq!(over_at(&mac, &mut h), LET_GO);
    assert!(h.let_go());
    assert!(!h.ends_prefix(), "`wineserver -k` does not run");
    assert_eq!(*mac.signals.lock().unwrap(), 0);
    assert_eq!(h.ran_for(), ms(ENDED + MINUTE), "without the ten minutes");
    assert_eq!(
        h.take_notes().last().unwrap(),
        "the session ended: 1 quiet programs were left alone"
    );
    assert!(h.is_over() && h.let_go(), "it stays so");
}

// I2: paused, minimised or in a menu for three hours, after a little play
#[test]
fn a_game_that_was_played_is_never_let_go() {
    // 1 % of a core for one minute is enough, also when it is the last one before the end
    is_kept(ENDED, using(|t| Some(t.clamp(120_000, 200_000) / 100)));
    is_kept(ENDED, using(|t| Some(t.clamp(540_000, 660_000) / 100)));
    // a game that always stays at 1 %
    is_kept(ENDED, using(|t| Some(t / 100)));
    // one that a quiet program stays beside
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![quiet(201, 1)];
        if t < 180 * MINUTE {
            v.push(using(|t| Some(t.min(200_000) / 50)));
        }
        v
    }));
    assert!(over_at(&mac, &mut h) >= 180 * MINUTE);
}

// I3
#[test]
fn after_the_game_a_quiet_program_is_let_go_ten_minutes_later() {
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![quiet(201, 1)];
        if t < 60 * MINUTE {
            v.push(p(200, 1, GAME));
        }
        v
    }));
    between(over_at(&mac, &mut h), 70 * MINUTE, 70 * MINUTE + 600);
    let ran = h.ran_for().unwrap().as_millis() as u64;
    between(ran, 60 * MINUTE, 60 * MINUTE + 600);
    assert!(h.let_go());
}

// I4
#[test]
fn work_in_the_first_minute_does_not_count_but_much_work_before_the_first_look_does() {
    let (mac, mut h) = play(game_between(
        1_000,
        u64::MAX,
        using(|t| Some(t.min(50_000))),
    ));
    assert_eq!(over_at(&mac, &mut h), LET_GO);
    // played while its launcher was still open
    is_kept(90_000, using(|_| Some(61_000)));
    // also when that is less than 1 % of a long time
    is_kept(110 * MINUTE, using(|_| Some(61_000)));
    // a short launcher: an ordinary start is no work, six seconds are
    let start = |used| play_until(game_between(1_000, u64::MAX, using(used)), 90_000);
    let (mac, mut h) = start(|_| Some(2_000));
    assert_eq!(over_at(&mac, &mut h), 90_000 + 11 * MINUTE);
    is_kept(90_000, using(|_| Some(6_000)));
    // a light game: little in all, but 1 % of the time since Play
    is_kept(20 * MINUTE, using(|_| Some(13_000)));
    let ended = 20 * MINUTE;
    let (mac, mut h) = play_until(game_between(1_000, u64::MAX, using(|_| Some(5_000))), ended);
    assert_eq!(over_at(&mac, &mut h), ended + 11 * MINUTE);
}

// I5
#[test]
fn a_new_program_or_an_unreadable_time_starts_the_count_again() {
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![quiet(200, 1)];
        if t >= 300_000 {
            v.push(quiet(201, 300));
        }
        v
    }));
    between(over_at(&mac, &mut h), 960_000, 1_022_000);
    assert_eq!(
        h.take_notes().last().unwrap(),
        "the session ended: 2 quiet programs were left alone"
    );
    let gap = |t: u64| (!(300_000..310_000).contains(&t)).then_some(300);
    let (mac, mut h) = play(game_between(1_000, u64::MAX, using(gap)));
    between(over_at(&mac, &mut h), 900_000, 1_022_000);
    is_kept(ENDED, using(|_| None));
    // the game itself comes after nine quiet minutes
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![quiet(200, 1)];
        if (600_000..180 * MINUTE).contains(&t) {
            v.push(p(201, 600, GAME));
        }
        v
    }));
    assert!(over_at(&mac, &mut h) >= 180 * MINUTE);
}

// I5: the game is there a second before the end, and does not hold the prefix's server yet
#[test]
fn a_game_that_only_just_started_is_not_overlooked_before_letting_go() {
    const COMES: u64 = LET_GO - 1_000;
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![quiet(200, 1)];
        if (COMES..180 * MINUTE).contains(&t) {
            let mut game = p(201, (COMES / 1_000) as i64, GAME);
            if t < COMES + 2_000 {
                game.held = Held::Nothing;
            }
            v.push(game);
        }
        v
    }));
    assert!(over_at(&mac, &mut h) >= 180 * MINUTE);
}

// I5 and H11: whether it is the prefix's takes more looks than there are minutes in the count
#[test]
fn while_a_program_is_undecided_a_quiet_one_is_not_let_go() {
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![quiet(200, 1)];
        if (300_000..180 * MINUTE).contains(&t) {
            let mut game = undecided(300, 15);
            game.pid = 201;
            v.push(game);
        }
        v
    }));
    assert!(over_at(&mac, &mut h) >= 180 * MINUTE);
}

// I5: also one that holds nothing by itself, such as a service: something is being started
#[test]
fn any_new_process_of_the_prefix_starts_the_count_again() {
    let (mac, mut h) = play(Mac::new(|t| {
        let mut v = vec![quiet(200, 1)];
        if t >= 300_000 {
            v.push(p(201, 300, r"C:\windows\system32\winedevice.exe"));
        }
        v
    }));
    assert_eq!(over_at(&mac, &mut h), ENDED + 15 * MINUTE);
}

// I5: Steam beside the game starts and ends its helpers all the time
#[test]
fn new_processes_of_another_prefix_do_not_start_the_count_again() {
    let (mac, mut h) = play(Mac::new(|t| {
        let minute = t / MINUTE;
        let mut other = p(
            300 + minute as u32,
            (minute * 60) as i64,
            r"C:\Steam\helper.exe",
        );
        other.held = Held::Other;
        vec![quiet(200, 1), other]
    }));
    assert_eq!(over_at(&mac, &mut h), LET_GO);
}

// the quiet program becomes a crash reporter in the very look before letting go, and a game that
// does not hold the prefix's server yet has just started
#[test]
fn nothing_is_let_go_when_nothing_is_held() {
    let (mac, mut h) = play(Mac::new(|t| {
        let mut old = quiet(200, 1);
        if t >= LET_GO {
            old.cmd = r"C:\Game\UnityCrashHandler64.exe".into();
        }
        let mut game = p(201, (LET_GO / 1_000) as i64, GAME);
        if t < LET_GO + 2_000 {
            game.held = Held::Nothing;
        }
        if t < 180 * MINUTE {
            vec![old, game]
        } else {
            vec![]
        }
    }));
    assert!(over_at(&mac, &mut h) >= 180 * MINUTE);
    assert!(!h.let_go());
}

// ---- I11: a program that showed a window ----

const WINDOW: MacWindow = MacWindow {
    pid: 0,
    layer: 0,
    width: 200.0,
    height: 150.0,
    alpha: 0.1,
    on_screen: true,
};

/// A program at 0.1 % of a core, with this window.
fn showing(window: fn(u64) -> Option<MacWindow>) -> P {
    P {
        window,
        ..using(|t| Some(t / 1_000))
    }
}

#[test]
fn a_program_that_once_showed_a_window_is_never_let_go() {
    // at the end of one minute only, the first and the last of the ten among them
    is_kept(ENDED, showing(|t| (t / MINUTE == 5).then_some(WINDOW)));
    is_kept(ENDED, showing(|t| (t / MINUTE == 1).then_some(WINDOW)));
    is_kept(ENDED, showing(|t| (t / MINUTE == 11).then_some(WINDOW)));
    // at the first look only
    is_kept(ENDED, showing(|t| (t < 10_000).then_some(WINDOW)));
    // a full-screen game is on a layer of its own
    let full_screen = |_| {
        Some(MacWindow {
            layer: 25,
            ..WINDOW
        })
    };
    is_kept(ENDED, showing(full_screen));
}

#[test]
fn a_window_that_nobody_can_see_keeps_nothing_open() {
    let unseen: [fn(u64) -> Option<MacWindow>; 5] = [
        |_| {
            Some(MacWindow {
                on_screen: false,
                ..WINDOW
            })
        },
        |_| {
            Some(MacWindow {
                alpha: 0.0,
                ..WINDOW
            })
        },
        |_| {
            Some(MacWindow {
                width: 100.0,
                height: 100.0,
                ..WINDOW
            })
        },
        |_| {
            Some(MacWindow {
                width: 199.0,
                ..WINDOW
            })
        },
        |_| {
            Some(MacWindow {
                height: 149.0,
                ..WINDOW
            })
        },
    ];
    for window in unseen {
        let (mac, mut h) = play(game_between(1_000, u64::MAX, showing(window)));
        assert_eq!(over_at(&mac, &mut h), LET_GO);
    }
    // the window of another program
    let (mac, mut h) = play(Mac::new(|_| {
        let mut finder = showing(|_| Some(WINDOW));
        (finder.pid, finder.held) = (300, Held::Other);
        vec![quiet(200, 1), finder]
    }));
    assert_eq!(over_at(&mac, &mut h), LET_GO);
}

#[test]
fn a_minute_without_the_list_of_windows_is_not_judged() {
    let mut mac = game_between(1_000, 180 * MINUTE, quiet(200, 1));
    mac.lists = |_| false;
    let (mac, mut h) = play(mac);
    assert!(over_at(&mac, &mut h) >= 180 * MINUTE);
    assert!(!h.let_go());
    // one minute: the count starts again at its end
    let mut mac = game_between(1_000, u64::MAX, quiet(200, 1));
    mac.lists = |t| t / MINUTE != 5;
    let (mac, mut h) = play(mac);
    assert_eq!(over_at(&mac, &mut h), ENDED + 15 * MINUTE);
}

// I6
#[test]
fn while_the_started_process_runs_nothing_is_counted() {
    let ended = 180 * MINUTE;
    let (mac, mut h) = play_until(game_between(1_000, u64::MAX, quiet(200, 1)), ended);
    assert_eq!(over_at(&mac, &mut h), ended + 11 * MINUTE);
}

// I9
#[test]
fn sleep_is_no_part_of_the_ten_minutes() {
    let mut mac = game_between(1_000, u64::MAX, quiet(200, 1));
    // an hour of sleep a minute before the end
    mac.shift = |t| if t < LET_GO - MINUTE { 0 } else { 3_600 };
    let (mac, mut h) = play(mac);
    assert_eq!(over_at(&mac, &mut h), LET_GO);
    assert_eq!(h.ran_for(), ms(ENDED + MINUTE));
}
