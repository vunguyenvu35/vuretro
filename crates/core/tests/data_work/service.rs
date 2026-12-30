//! BACKUP-SYSTEM-1, run B4 (REQ-BACKUP-07, tech design 5 and 7, G1 to G7): a game, a backup and a
//! restore exclude one another. In-memory fakes; the hook of the fake archive is the work.

use super::steam_play::{play_the_steam_game, with_a_steam_game};
use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Barrier};
use std::time::Instant;
use vuretro_core::backup::{
    BackupError, BackupErrorCode as Code, CardKept, Console, LeftOut, RestoreFailed, Why,
};
use vuretro_core::steam::IssueKind;

const CONSOLE: &str = "/data/roms/snes/a.sfc";
const WINDOWS: &str = "/roms/pc/roadrash.iso";
/// The fake set-up of this one goes on until `release` is in `runs`.
const HELD: &str = "/roms/pc/hold.iso";
const AFTER_BACKUP: &str = "Wait until the backup is done, then play.";
const AFTER_RESTORE: &str = "Wait until the restore is done, then play.";

struct Bed {
    a: Arc<App>,
    f: Fake,
    runs: Arc<Mutex<Vec<String>>>,
}

/// An app that can play a game of every kind and make backups.
fn bed(steam_waits_for: Option<Arc<AtomicBool>>) -> Bed {
    let (a, f, runs) = pc_world(false);
    {
        let mut w = f.0.lock().unwrap();
        w.runner = true;
        w.bios_ok = true;
        w.cores.extend(registry::systems().iter().map(|s| s.core));
        w.backup_format = vuretro_core::backup::FORMAT;
    }
    let a = a.with_archive(Box::new(FakeArchive(f.clone())));
    let a = with_a_steam_game(a, steam_waits_for);
    a.install_core("wine", |_| {}).unwrap();
    a.add_native_game("One", &some_program(), vec![]).unwrap();
    let a = Arc::new(a);
    Bed { a, f, runs }
}

fn wait_until(what: &str, is: impl Fn() -> bool) {
    let from = Instant::now();
    while !is() {
        assert!(from.elapsed() < Duration::from_secs(5), "never: {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn back_up(a: &App) -> Result<(), BackupError> {
    a.create_backup("/out/b.zip", BackupOptions::default())
        .map(|_| ())
}

fn restore(a: &App) -> Result<(), BackupError> {
    a.restore_backup("/in/b.zip").map(|_| ())
}

/// Press Play on a game of every kind and close what starts. What each answered, `None`: it started.
fn play_all(a: &App) -> Vec<(&'static str, Option<String>)> {
    let closed = |started: Result<Option<vuretro_core::service::Running>, String>| {
        started
            .map(|r| r.into_iter().for_each(|r| a.wait_for_exit(r)))
            .err()
    };
    vec![
        ("console", closed(a.launch_game(CONSOLE.into(), None))),
        ("set-up", a.prepare_pc(WINDOWS, |_| {}).err()),
        ("windows", closed(a.launch_game(WINDOWS.into(), None))),
        ("native", closed(a.launch_native("one"))),
        ("demo", closed(a.launch_demo())),
        (
            "steam",
            play_the_steam_game(a).err().map(|k| format!("{k:?}")),
        ),
    ]
}

fn all_play(b: &Bed, when: &str) {
    for (kind, refused) in play_all(&b.a) {
        assert_eq!(refused, None, "{kind} {when}");
    }
}

/// 07b: both refuse, name the game, and nothing was written.
fn both_refuse(b: &Bed, game: &str) {
    let text = |then: &str| format!("Close {game} first, then {then}.");
    for (e, text) in [
        (back_up(&b.a).unwrap_err(), text("back up")),
        (restore(&b.a).unwrap_err(), text("restore")),
    ] {
        assert_eq!((e.code, e.game.as_deref()), (Code::GameOpen, Some(game)));
        assert_eq!(e.text, text);
        assert!(e.cards_kept.is_empty() && e.left_out.is_empty());
    }
    assert!(b.f.0.lock().unwrap().archive_calls.is_empty(), "{game}");
}

fn both_work(b: &Bed, when: &str) {
    assert_eq!(back_up(&b.a), Ok(()), "{when}");
    assert_eq!(restore(&b.a), Ok(()), "{when}");
    b.f.0.lock().unwrap().archive_calls.clear();
}

/// G1, G3
#[test]
fn an_open_game_stops_both_until_it_is_closed() {
    let b = bed(None);
    type Start = fn(&App) -> Result<Option<vuretro_core::service::Running>, String>;
    let games: [(&str, Start); 4] = [
        ("a", |a| a.launch_game(CONSOLE.into(), None)),
        ("roadrash", |a| a.launch_game(WINDOWS.into(), None)),
        ("One", |a| a.launch_native("one")),
        ("demo", |a| a.launch_demo()),
    ];
    for (title, start) in games {
        let running = start(&b.a).unwrap().expect(title);
        both_refuse(&b, title);
        // 07e: the list of the library can be written
        b.a.export_library("/out/l.csv").unwrap();
        b.f.0.lock().unwrap().archive_calls.clear();
        b.a.wait_for_exit(running);
        both_work(&b, title);
    }
}

/// G1, G3
#[test]
fn a_steam_game_that_waits_for_steam_stops_both() {
    let release = Arc::new(AtomicBool::new(false));
    let b = bed(Some(release.clone()));
    let a = b.a.clone();
    let game = std::thread::spawn(move || play_the_steam_game(&a));
    wait_until("Steam starts", || b.a.steam_game_in_slot());
    both_refuse(&b, "Dota 2");
    release.store(true, SeqCst);
    game.join().unwrap().unwrap();
    both_work(&b, "after the Steam game");
}

/// G1, G3
#[test]
fn a_windows_game_that_is_being_set_up_stops_both() {
    let b = bed(None);
    let a = b.a.clone();
    let set_up = std::thread::spawn(move || a.prepare_pc(HELD, |_| {}));
    let has = |what: &str| b.runs.lock().unwrap().iter().any(|r| r == what);
    wait_until("the set-up", || has("holding"));
    both_refuse(&b, "hold");
    b.runs.lock().unwrap().push("release".into());
    assert_eq!(set_up.join().unwrap(), Ok(true));
    both_work(&b, "after the set-up");
}

/// G3
#[test]
fn both_work_after_a_game_that_was_stopped_failed_or_ended_at_once() {
    let b = bed(None);
    let running = b.a.launch_game(CONSOLE.into(), None).unwrap().unwrap();
    assert!(b.a.stop_game());
    b.a.watch(running, |_| {});
    both_work(&b, "stopped");
    for success in [false, true] {
        b.f.0.lock().unwrap().runner_exit = Some(Exit {
            success,
            code: None,
            detail: "bad rom".into(),
        });
        let started = b.a.launch_game(CONSOLE.into(), None);
        assert_eq!(started.is_ok(), success);
        both_work(&b, "ended while it started");
    }
}

/// G3: the play time of a game is part of the game. Were the place free before it is saved, the save
/// could go over a library that was restored in between.
#[test]
fn a_game_is_over_only_when_its_play_time_is_saved() {
    let b = bed(None);
    let running = b.a.launch_game(CONSOLE.into(), None).unwrap().unwrap();
    let answers = Arc::new(Mutex::new(Vec::new()));
    let (app, told) = (Arc::downgrade(&b.a), answers.clone());
    b.f.0.lock().unwrap().before_meta_is_saved = Some(Arc::new(move || {
        // not a restore: were it let through, it would wait for the library that is being saved
        let answer = back_up(&app.upgrade().unwrap()).map_err(|e| e.code);
        told.lock().unwrap().push(answer);
    }));
    b.a.wait_for_exit(running);
    b.f.0.lock().unwrap().before_meta_is_saved = None;
    assert_eq!(*answers.lock().unwrap(), [Err(Code::GameOpen)]);
    both_work(&b, "after it");
}

/// What the hook of the archive saw, for each time the archive worked.
type Seen = Arc<Mutex<Vec<Vec<(&'static str, Option<String>)>>>>;

/// While the archive works Play is pressed on every kind of game, and then the work may break.
fn play_during_the_work(b: &Bed, breaks: bool) -> Seen {
    let seen = Seen::default();
    let (app, told) = (Arc::downgrade(&b.a), seen.clone());
    b.f.0.lock().unwrap().while_archive_works = Some(Arc::new(move || {
        let answers = play_all(&app.upgrade().unwrap());
        told.lock().unwrap().push(answers);
        assert!(!breaks, "the archive broke");
    }));
    seen
}

fn all_refused(seen: &Seen, times: usize, text: &str) {
    let seen = std::mem::take(&mut *seen.lock().unwrap());
    assert_eq!(seen.len(), times);
    for (kind, answer) in seen.into_iter().flatten() {
        // Steam's refusals are kinds; the page has the words
        let steam = format!("{:?}", IssueKind::Busy);
        let want = if kind == "steam" { &steam } else { text };
        assert_eq!(answer.as_deref(), Some(want), "{kind}");
    }
}

fn nothing_was_started(b: &Bed) {
    let w = b.f.0.lock().unwrap();
    assert!(w.spawned.is_empty() && w.native_spawned.is_empty());
    let runs = b.runs.lock().unwrap();
    assert!(!runs.iter().any(|r| r.starts_with("prepare ")), "{runs:?}");
}

/// G2, G7: 07c
#[test]
fn no_game_starts_during_a_backup_or_a_restore_and_all_do_after_it() {
    let b = bed(None);
    let seen = play_during_the_work(&b, false);
    assert_eq!(back_up(&b.a), Ok(()));
    all_refused(&seen, 1, AFTER_BACKUP);
    // the safety copy is a part of the restore
    assert_eq!(restore(&b.a), Ok(()));
    all_refused(&seen, 2, AFTER_RESTORE);
    nothing_was_started(&b);
    b.f.0.lock().unwrap().while_archive_works = None;
    all_play(&b, "after both");
}

/// G2
#[test]
fn games_start_again_after_an_error() {
    let b = bed(None);
    let seen = play_during_the_work(&b, false);
    b.f.0.lock().unwrap().backup_fails = Some("no".into());
    assert_eq!(back_up(&b.a).unwrap_err().text, "no");
    all_refused(&seen, 1, AFTER_BACKUP);
    assert_eq!(restore(&b.a).unwrap_err().code, Code::Failed);
    all_refused(&seen, 1, AFTER_RESTORE);
    {
        let mut w = b.f.0.lock().unwrap();
        w.backup_fails = None;
        w.restore_fails = Some("no".to_string().into());
    }
    assert_eq!(restore(&b.a).unwrap_err().text, "no");
    all_refused(&seen, 2, AFTER_RESTORE);
    nothing_was_started(&b);
    b.f.0.lock().unwrap().while_archive_works = None;
    all_play(&b, "after the errors");
    // a file that is no backup of this version
    b.f.0.lock().unwrap().backup_format += 1;
    assert_eq!(restore(&b.a).unwrap_err().code, Code::Failed);
    all_play(&b, "after the refused file");
}

/// G2
#[test]
fn games_and_backups_work_again_after_a_panic() {
    let b = bed(None);
    let seen = play_during_the_work(&b, true);
    assert!(catch_unwind(AssertUnwindSafe(|| back_up(&b.a))).is_err());
    all_refused(&seen, 1, AFTER_BACKUP);
    assert!(catch_unwind(AssertUnwindSafe(|| restore(&b.a))).is_err());
    all_refused(&seen, 1, AFTER_RESTORE);
    nothing_was_started(&b);
    b.f.0.lock().unwrap().while_archive_works = None;
    all_play(&b, "after the panics");
    both_work(&b, "after the panics");
}

/// A backup or a restore while another one works, as after a reload of the page.
#[test]
fn a_backup_and_a_restore_exclude_one_another() {
    let b = bed(None);
    let answers = Arc::new(Mutex::new(Vec::new()));
    let (app, told) = (Arc::downgrade(&b.a), answers.clone());
    b.f.0.lock().unwrap().while_archive_works = Some(Arc::new(move || {
        let a = app.upgrade().unwrap();
        // were it let through, this hook would run inside itself
        if told.lock().unwrap().len() < 8 {
            told.lock().unwrap().push(None);
            let both = [back_up(&a).err(), restore(&a).err()];
            told.lock().unwrap().extend(both);
        }
    }));
    assert_eq!(back_up(&b.a), Ok(()));
    let calls = b.f.0.lock().unwrap().archive_calls.clone();
    assert_eq!(calls.len(), 1, "{calls:?}");
    let answers = answers.lock().unwrap();
    assert_eq!(answers.len(), 3);
    for e in answers.iter().flatten() {
        assert_eq!((e.code, e.game.as_ref()), (Code::Working, None));
        let t14 = "A backup or a restore is still running. Wait until it is done, then try again.";
        assert_eq!(e.text, t14);
    }
    assert_eq!(answers.iter().flatten().count(), 2);
}

/// G4: 07b, 07c
#[test]
fn play_and_a_backup_at_the_same_moment_never_both_get_through() {
    const ROUNDS: usize = 200;
    let b = bed(None);
    let (playing, working) = (Arc::<AtomicBool>::default(), Arc::<AtomicBool>::default());
    let both = Arc::<AtomicUsize>::default();
    let (p, w, n) = (playing.clone(), working.clone(), both.clone());
    b.f.0.lock().unwrap().while_archive_works = Some(Arc::new(move || {
        w.store(true, SeqCst);
        std::thread::sleep(Duration::from_micros(300));
        n.fetch_add(p.load(SeqCst) as usize, SeqCst);
        w.store(false, SeqCst);
    }));
    let start = Arc::new(Barrier::new(2));
    let (done, finished) = mpsc::channel();
    let (a, at, tell) = (b.a.clone(), start.clone(), done.clone());
    let seen = both.clone();
    std::thread::spawn(move || {
        let mut won = Vec::new();
        for _ in 0..ROUNDS {
            at.wait();
            let started = a.launch_game(CONSOLE.into(), None);
            won.push(started.is_ok());
            if let Ok(Some(running)) = started {
                playing.store(true, SeqCst);
                seen.fetch_add(working.load(SeqCst) as usize, SeqCst);
                std::thread::sleep(Duration::from_micros(300));
                playing.store(false, SeqCst);
                a.wait_for_exit(running);
            }
            // the other way in: the set-up of a Windows game
            let _ = a.prepare_pc(WINDOWS, |_| {});
        }
        tell.send(won).unwrap();
    });
    let a = b.a.clone();
    std::thread::spawn(move || {
        let mut won = Vec::new();
        for round in 0..ROUNDS {
            start.wait();
            let work = if round % 2 == 0 { back_up } else { restore };
            won.push(work(&a).is_ok());
        }
        done.send(won).unwrap();
    });
    let limit = Duration::from_secs(60);
    let one = finished.recv_timeout(limit).expect("a deadlock");
    let two = finished.recv_timeout(limit).expect("a deadlock");
    assert_eq!(both.load(SeqCst), 0, "a game ran during the work");
    assert_eq!((one.len(), two.len()), (ROUNDS, ROUNDS));
    b.f.0.lock().unwrap().while_archive_works = None;
    both_work(&b, "after the rounds");
    all_play(&b, "after the rounds");
}

/// G5: 07f. A preview would play on the person's only card.
#[test]
fn no_preview_is_made_of_the_consoles_with_a_shared_card() {
    let f = ready_world();
    let a = app(&f);
    let game = |system: &str| (format!("/roms/{system}/a.chd"), system.to_string());
    assert!(!a.request_covers(vec![game("dreamcast"), game("ps2")]));
    assert!(a.request_covers(vec![game("dreamcast"), game("psx"), game("ps2")]));
    a.run_covers(|_| {});
    assert_eq!(f.0.lock().unwrap().captured, ["/roms/psx/a.chd"]);
}

/// G6: 07f
#[test]
fn the_page_of_options_starts_no_game_of_the_consoles_with_a_shared_card() {
    let f = ready_world();
    let games = ["dreamcast", "ps2", "snes"];
    let games = games.map(|s| entry(s, &format!("/data/roms/{s}/a.chd")));
    let scans = [("/data/roms".into(), games.to_vec())];
    f.0.lock().unwrap().scans.extend(scans);
    let a = app(&f);
    for (system, sample) in [
        ("dreamcast", None),
        ("ps2", None),
        ("snes", Some("/data/roms/snes/a.chd")),
    ] {
        for core in registry::by_id(system).unwrap().all_cores() {
            f.0.lock().unwrap().cores.insert(core);
            a.core_options(core).unwrap();
            let used = f.0.lock().unwrap().options_rom.take();
            assert_eq!(used, Some(sample.map(PathBuf::from)), "{core}");
        }
    }
}

/// G6: 07f. The words are of the screen spec, section "TA".
#[test]
fn the_page_of_options_starts_no_core_during_the_work() {
    let b = bed(None);
    let answers = Arc::new(Mutex::new(Vec::new()));
    let (app, told) = (Arc::downgrade(&b.a), answers.clone());
    b.f.0.lock().unwrap().while_archive_works = Some(Arc::new(move || {
        let answer = app.upgrade().unwrap().core_options("snes9x_libretro");
        told.lock().unwrap().push(answer.err());
    }));
    back_up(&b.a).unwrap();
    restore(&b.a).unwrap();
    let backup = "Wait until the backup is done, then open this page again.";
    let restored = "Wait until the restore is done, then open this page again.";
    let want = [backup, restored, restored].map(|t| Some(t.to_string()));
    assert_eq!(*answers.lock().unwrap(), want);
    assert_eq!(b.f.0.lock().unwrap().options_rom, None, "no core ran");
    b.a.core_options("snes9x_libretro").unwrap();
}

/// D-1: a restore that stopped says where the old cards are; the JSON is what the page reads.
#[test]
fn what_a_stopped_restore_put_aside_reaches_the_page() {
    let kept = CardKept {
        console: Console::Ps2,
        file: "Mcd001.ps2".into(),
        kept: "before-restore-7-Mcd001.ps2".into(),
        show: "/data/backups/before-restore-7-Mcd001.ps2".into(),
    };
    let lost = LeftOut::new("saves/a.srm", false, Why::Unreadable).unwrap();
    let b = bed(None);
    b.f.0.lock().unwrap().restore_fails = Some(RestoreFailed {
        text: "cannot write x\nline two".into(),
        cards_kept: vec![kept],
        left_out: vec![lost.clone()],
    });
    let e = restore(&b.a).unwrap_err();
    assert_eq!(
        serde_json::to_value(&e).unwrap(),
        serde_json::json!({
            "code": "failed",
            "game": null,
            "text": "cannot write x\nline two",
            "cards_kept": [{
                "console": "ps2",
                "file": "Mcd001.ps2",
                "kept": "before-restore-7-Mcd001.ps2",
                "show": "/data/backups/before-restore-7-Mcd001.ps2",
            }],
            "left_out": [serde_json::to_value(&lost).unwrap()],
        })
    );
    let codes = [Code::GameOpen, Code::Working].map(|c| serde_json::to_value(c).unwrap());
    assert_eq!(codes, ["gameOpen", "working"]);
}
