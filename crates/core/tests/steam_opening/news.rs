//! STEAM-STARTING-1 run 2 (S5), the core's side: the page is told of a press before Steam is asked,
//! and what it is told never goes back (C6, C8 of the tech design). The fake Steam of `service`.

use super::*;
use std::sync::atomic::Ordering;

/// What the shell would send, in order; it is asked for as soon as the core has news.
fn told(bed: &Bed) -> Arc<Mutex<Vec<SteamPageStatus>>> {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let (to, of) = (sent.clone(), bed.clone());
    bed.a().on_steam_news(move || {
        let news = of.a().steam_news();
        to.lock().unwrap().extend(news);
    });
    sent
}

#[test]
fn the_opening_is_told_before_steam_is_asked() {
    for action in [OpenAction::Open, OpenAction::Uninstall] {
        let bed = Bed::new();
        let sent = told(&bed);
        let then = sent.clone();
        bed.during(move |_| {
            let sent = then.lock().unwrap();
            let opening = sent.last().and_then(|s| s.opening).expect("told already");
            assert_eq!(
                (opening.action, opening.stage),
                (action, OpenStage::Opening)
            );
        });
        match action {
            OpenAction::Open => bed.open(),
            OpenAction::Uninstall => bed.uninstall().unwrap(),
        }
        assert_eq!(bed.m().requests, 1);
    }
}

#[test]
fn a_joined_press_keeps_the_number_and_tells_the_new_text() {
    let bed = Bed::new();
    bed.times(&[(0.0, UP)]);
    let sent = told(&bed);
    bed.open();
    let first = sent.lock().unwrap().last().unwrap().opening.unwrap();
    bed.m().now = Duration::from_secs(5);
    bed.uninstall().unwrap();
    let last = sent.lock().unwrap().last().unwrap().opening.unwrap();
    assert_eq!(last.id, first.id);
    assert_eq!(last.action, OpenAction::Uninstall);
}

#[test]
fn a_failed_start_a_refusal_and_a_quit_are_told() {
    let bed = Bed::new();
    let sent = told(&bed);
    let last = || sent.lock().unwrap().last().cloned().unwrap();
    bed.answers(vec![
        issue(IssueKind::Other),
        issue(IssueKind::Cancelled),
        warm(),
    ]);
    assert!(bed.a().open_steam().is_err());
    assert_eq!(last().open_end.map(|e| e.result), Some(OpenResult::Closed));
    assert!(bed.a().open_steam().is_err());
    assert!(last().opening.is_none() && last().open_end.is_none());
    bed.open();
    assert!(last().opening.is_some());
    bed.a().steam_shutdown();
    assert!(last().opening.is_none() && last().open_end.is_none());
}

#[test]
fn a_start_by_play_and_a_sign_that_was_shown_are_told() {
    let bed = Bed::new();
    let sent = told(&bed);
    let last = || sent.lock().unwrap().last().cloned().unwrap();
    bed.answers(vec![cold(StartEngine::Leftover)]);
    assert!(bed.a().play_steam_game(GAME, &|_| {}).is_err());
    assert_eq!(last().engine_notice, EngineNotice::Leftover);
    bed.a().steam_sign_shown(SteamSign::Notice, None);
    assert_eq!(last().engine_notice, EngineNotice::Shown);
}

#[test]
fn what_is_told_has_growing_numbers_and_says_something_new_each_time() {
    let bed = Bed::new();
    let sent = told(&bed);
    bed.times(&[(0.0, UP), (30.0, HELPER), (60.0, WINDOW)]);
    bed.open();
    for _ in 0..3 {
        assert_eq!(bed.a().steam_news(), None, "only the number differs");
    }
    bed.uninstall().unwrap();
    let sent = sent.lock().unwrap();
    assert!(sent.len() >= 2);
    for pair in sent.windows(2) {
        assert!(pair[0].seq < pair[1].seq);
        assert!(!pair[0].says_the_same(&pair[1]));
    }
}

// the supervisor's look can take seconds (the sign-in check): what was sent meanwhile is newer
#[test]
fn a_look_that_became_old_is_made_again_and_not_told() {
    let bed = Bed::new();
    let old = bed.a().steam_watched_look().expect("a look");
    bed.times(&[(0.0, UP)]);
    bed.open();
    let sent = bed.a().steam_news().expect("the opening");
    assert_eq!(bed.a().steam_news_of(old), None, "nothing new since");
    assert!(sent.opening.is_some());
    bed.m().state = SteamState::Ready;
    let fresh = bed.a().steam_watched_look().expect("a look");
    let told = bed
        .a()
        .steam_news_of(fresh.clone())
        .expect("a look not told yet");
    assert_eq!(told.seq, fresh.seq);
}

// an answer to the page made after the look would make it drop the event for good
#[test]
fn a_look_older_than_an_answer_is_made_again() {
    let bed = Bed::new();
    bed.m().state = SteamState::Ready;
    let seen = bed.a().steam_watched_look().expect("a look");
    let answer = bed.a().steam_status();
    let told = bed.a().steam_news_of(seen).expect("ready is news");
    assert_eq!(told.state, SteamState::Ready);
    assert!(told.seq > answer.seq);
}

// C8: also a panic while the page is told of the press ends the opening
#[test]
fn a_panic_while_the_press_is_told_is_a_closed_opening() {
    let bed = Bed::new();
    let first = AtomicBool::new(true);
    bed.a().on_steam_news(move || {
        assert!(!first.swap(false, Ordering::SeqCst), "a bug in the shell");
    });
    let press = std::panic::AssertUnwindSafe(|| bed.a().open_steam());
    assert!(std::panic::catch_unwind(press).is_err());
    assert_eq!(bed.result(), Some(OpenResult::Closed));
}
