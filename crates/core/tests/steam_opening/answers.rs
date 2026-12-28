//! STEAM-STARTING-1, rulings R3 and R6 (tech design section 5.2): an opening does not fail while one
//! of its presses has no answer, and closing Steam takes an old failure away. On the pure states,
//! because here a second press waits while the first one is answered.

use std::time::Duration;
use vuretro_core::steam::IssueKind;
use vuretro_core::steam_opening::*;

const UP: WindowLook = WindowLook {
    there: WindowThere::No,
    helper: false,
    odd: false,
    update: false,
    steam: true,
    server: true,
};
const GONE: WindowLook = WindowLook {
    steam: false,
    server: false,
    ..UP
};
const WINDOW: WindowLook = WindowLook {
    there: WindowThere::Yes,
    helper: true,
    ..UP
};
const COLD: Started = Started {
    cold: true,
    engine: StartEngine::Other,
};
const REFUSALS: [IssueKind; 4] = [
    IssueKind::NotSetUp,
    IssueKind::Busy,
    IssueKind::NotInstalled,
    IssueKind::Cancelled,
];

fn s(secs: u64) -> Duration {
    Duration::from_secs(secs)
}

fn press(signs: &mut SteamSigns, at: u64, action: OpenAction) -> Press {
    let mut press = signs.begin(s(at), action, true);
    signs.passed(&mut press, true);
    press
}

/// An Open Steam and an Uninstall that joined it; neither has an answer.
fn two_presses() -> (SteamSigns, Press, Press) {
    let mut signs = SteamSigns::default();
    let first = press(&mut signs, 0, OpenAction::Open);
    let joined = press(&mut signs, 1, OpenAction::Uninstall);
    (signs, first, joined)
}

fn fail(signs: &mut SteamSigns, press: &Press, log: &str) {
    signs.failed(press, IssueKind::SteamDidNotStart, Some(log.into()));
}

fn look(signs: &mut SteamSigns, id: u64, at: u64, look: &WindowLook) {
    signs.looked(id, s(at), look, None);
}

#[test]
fn the_first_press_fails_while_a_joined_one_starts_steam() {
    let (mut signs, first, joined) = two_presses();
    let id = signs.opening().unwrap().id;
    fail(&mut signs, &first, "first.log");
    assert_eq!(
        (signs.opening().map(|o| o.id), signs.end()),
        (Some(id), None)
    );
    signs.handed_over(s(5), &joined, COLD);
    assert_eq!(
        (signs.opening().map(|o| o.id), signs.end()),
        (Some(id), None)
    );
    assert_eq!(signs.notice(), EngineNotice::None, "held until the window");
    look(&mut signs, id, 40, &WINDOW);
    let end = signs.end().unwrap();
    assert_eq!((end.id, end.result), (id, OpenResult::Window));
    assert_eq!(signs.notice(), EngineNotice::Other);
}

#[test]
fn the_first_press_fails_after_a_joined_one_went_well() {
    for kind in REFUSALS.into_iter().chain([IssueKind::Other]) {
        let (mut signs, first, joined) = two_presses();
        signs.handed_over(s(5), &joined, COLD);
        signs.failed(&first, kind, None);
        let opening = signs.opening().expect("Steam opens");
        assert_eq!(opening.action, OpenAction::Uninstall);
        assert_eq!(signs.end(), None, "{kind:?}");
        // and it can still end
        look(&mut signs, opening.id, 6, &GONE);
        look(&mut signs, opening.id, 16, &GONE);
        assert_eq!(signs.end().unwrap().result, OpenResult::Closed);
    }
}

#[test]
fn when_every_press_failed_it_is_closed_with_the_first_log() {
    let (mut signs, first, joined) = two_presses();
    fail(&mut signs, &joined, "joined.log");
    let opening = signs.opening().expect("the first press still waits");
    assert_eq!(opening.action, OpenAction::Open);
    fail(&mut signs, &first, "first.log");
    assert_eq!(signs.opening(), None);
    let end = signs.end().unwrap();
    assert_eq!((end.id, end.result), (opening.id, OpenResult::Closed));
    assert_eq!(end.log.as_deref(), Some("joined.log"), "the first failure");
}

#[test]
fn a_refusal_ends_it_as_closed_only_when_another_press_failed() {
    for kind in REFUSALS {
        // a failure, then a refusal, and the other way round
        for refused_last in [true, false] {
            let (mut signs, first, joined) = two_presses();
            if refused_last {
                fail(&mut signs, &first, "a.log");
                signs.failed(&joined, kind, None);
            } else {
                signs.failed(&first, kind, None);
                assert!(signs.opening().is_some(), "the joined press waits");
                fail(&mut signs, &joined, "a.log");
            }
            let end = signs.end().expect("a press failed");
            assert_eq!(
                (end.result, end.log.as_deref()),
                (OpenResult::Closed, Some("a.log"))
            );
            assert_eq!(signs.opening(), None);
        }
        // all refused: nothing is left
        let (mut signs, first, joined) = two_presses();
        signs.failed(&first, kind, None);
        assert!(signs.opening().is_some());
        signs.failed(&joined, kind, None);
        assert_eq!((signs.opening(), signs.end()), (None, None), "{kind:?}");
    }
}

#[test]
fn nothing_but_the_window_ends_it_while_a_press_waits() {
    let begin = || {
        let mut signs = SteamSigns::default();
        let first = press(&mut signs, 0, OpenAction::Open);
        signs.handed_over(s(0), &first, COLD);
        let id = signs.opening().unwrap().id;
        look(&mut signs, id, 20, &GONE);
        // Steam closed itself; this press is starting it again
        let joined = press(&mut signs, 29, OpenAction::Open);
        look(&mut signs, id, 30, &GONE);
        assert_eq!(signs.end(), None, "gone for 10 s");
        (signs, joined, id)
    };
    let (mut signs, joined, id) = begin();
    signs.handed_over(s(35), &joined, COLD);
    look(&mut signs, id, 36, &UP);
    assert_eq!(
        (signs.opening().map(|o| o.id), signs.end()),
        (Some(id), None)
    );
    look(&mut signs, id, 60, &WINDOW);
    assert_eq!(signs.end().unwrap().result, OpenResult::Window);
    assert_eq!(signs.notice(), EngineNotice::Other, "due after the gap");

    let (mut signs, _joined, id) = begin();
    look(&mut signs, id, 900, &UP);
    assert_eq!(signs.end(), None, "no window for 900 s");
    assert_eq!(signs.opening().unwrap().stage, OpenStage::Slow);
    look(&mut signs, id, 901, &WINDOW);
    assert_eq!(signs.end().unwrap().result, OpenResult::Window);

    // the answer was a failure: Steam is still gone
    let (mut signs, joined, id) = begin();
    fail(&mut signs, &joined, "a.log");
    look(&mut signs, id, 31, &GONE);
    assert_eq!(signs.end().unwrap().result, OpenResult::Closed);
}

#[test]
fn closing_steam_takes_an_old_failure_away() {
    let mut signs = SteamSigns::default();
    let first = press(&mut signs, 0, OpenAction::Open);
    signs.handed_over(s(0), &first, COLD);
    let id = signs.opening().unwrap().id;
    look(&mut signs, id, 300, &UP);
    assert_eq!(signs.end().unwrap().result, OpenResult::NoWindow);
    signs.closing();
    assert_eq!((signs.opening(), signs.end()), (None, None));
    assert_eq!(signs.next(s(301)), None);
}
