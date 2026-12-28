//! PLAY-LOCK-01 (REQ-LOCK-09): the overview says which game is open, so that the page knows it
//! after a reload too. Read as the page reads it, from the JSON. A Steam game, which has a long
//! start, is in `steam_play/service.rs`.

use super::*;
use serde_json::{json, Value};

const A: &str = "/data/roms/snes/a.sfc";

/// `playing` of the overview as the page gets it. The field is always there.
pub fn playing(a: &App) -> Value {
    serde_json::to_value(a.overview())
        .unwrap()
        .get("playing")
        .expect("the overview has the field")
        .clone()
}

#[test]
fn a_console_game_is_named_with_its_key_until_it_ends() {
    let f = ready_world();
    let a = app(&f);
    assert!(playing(&a).is_null(), "nothing is open at the start");
    let running = a.launch_game(A.into(), None).unwrap().expect("running");
    let open = json!({"title": "a", "key": A, "open": true});
    assert_eq!(playing(&a), open);
    // a second game that is refused changes nothing, and the refusal is worded as before
    let refused = a.launch_game("/data/roms/snes/b.sfc".into(), None);
    assert_eq!(
        refused.err().unwrap(),
        "a is already open. Close it before you open another game."
    );
    assert_eq!(playing(&a), open);
    a.wait_for_exit(running);
    assert!(playing(&a).is_null(), "it ended");
}

#[test]
fn a_game_that_is_stopped_is_named_no_more() {
    let f = ready_world();
    let a = app(&f);
    f.0.lock().unwrap().runner_closes_after_polls = Some(1);
    let running = a.launch_game(A.into(), None).unwrap().expect("running");
    assert!(a.stop_game());
    assert_eq!(playing(&a)["key"], A, "it is open until it is gone");
    a.watch(running, |_| {});
    assert!(playing(&a).is_null());
}

#[test]
fn a_windows_game_is_named_with_the_key_the_page_plays_it_by() {
    let (a, root, _f) = quick_world("play-lock");
    let running = a.launch_game(QX_ROM.into(), None).unwrap().expect("runs");
    let now = playing(&a);
    assert_eq!((&now["key"], &now["open"]), (&json!(QX_ROM), &json!(true)));
    a.wait_for_exit(running);
    assert!(playing(&a).is_null());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_native_game_is_named_with_its_native_key() {
    let f = Fake::default();
    let a = app(&f);
    a.add_native_game("One", &some_program(), vec![]).unwrap();
    let running = a.launch_native("one").unwrap().expect("running");
    assert_eq!(
        playing(&a),
        json!({"title": "One", "key": "native:one", "open": true})
    );
    a.wait_for_exit(running);
    assert!(playing(&a).is_null());
}

#[test]
fn the_demo_is_open_without_a_key_and_still_adds_no_play_time() {
    let f = ready_world();
    let a = app(&f);
    let running = a.launch_demo().unwrap().expect("running");
    assert_eq!(
        playing(&a),
        json!({"title": "demo", "key": null, "open": true})
    );
    a.wait_for_exit(running);
    assert!(playing(&a).is_null());
    assert!(f.0.lock().unwrap().meta.is_empty());
}

#[test]
fn a_game_that_fails_or_ends_as_it_starts_is_not_named() {
    let f = ready_world();
    let a = app(&f);
    for success in [false, true] {
        f.0.lock().unwrap().runner_exit = Some(Exit {
            success,
            code: Some(i32::from(!success)),
            detail: "bad rom".into(),
        });
        let started = a.launch_game(A.into(), None);
        assert_eq!(started.is_ok(), success);
        assert!(playing(&a).is_null(), "ended with success: {success}");
    }
}

/// A Windows game that is being set up for Play, as the page gets it: the slot is still empty.
fn set_up() -> Value {
    let title = Path::new(QX_ROM).file_stem().unwrap().to_str().unwrap();
    json!({"title": title, "key": QX_ROM, "open": false})
}

#[test]
fn a_windows_game_that_is_set_up_for_play_counts_as_starting() {
    let (a, root, _f) = quick_world("play-lock-setup");
    let seen = Mutex::new(vec![]);
    let look = |_: &str| seen.lock().unwrap().push(playing(&a));
    assert!(a.prepare_pc(QX_ROM, look).unwrap());
    assert_eq!(*seen.lock().unwrap(), [set_up()]);
    assert!(
        playing(&a).is_null(),
        "it is set up, and nothing started it"
    );

    // a panic while it works
    let work = std::panic::AssertUnwindSafe(|| a.prepare_pc(QX_ROM, |_| panic!("on purpose")));
    assert!(std::panic::catch_unwind(work).is_err());
    assert!(playing(&a).is_null());

    // trying the components again and the installer of a disc are not Play
    seen.lock().unwrap().clear();
    a.retry_pc_base(QX_ROM, look).unwrap();
    a.run_pc_installer(QX_ROM, look).unwrap();
    assert_eq!(*seen.lock().unwrap(), [Value::Null, Value::Null]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_game_that_is_open_is_named_before_one_that_is_set_up() {
    let (a, root, _f) = quick_world("play-lock-both");
    let running = a.launch_game(QX_ROM.into(), None).unwrap().expect("runs");
    let seen = Mutex::new(vec![]);
    a.prepare_pc(QX_ROM, |_| seen.lock().unwrap().push(playing(&a)))
        .unwrap();
    assert_eq!(seen.lock().unwrap()[0]["open"], true);
    a.wait_for_exit(running);
    assert!(playing(&a).is_null());
    std::fs::remove_dir_all(root).unwrap();
}

/// An installer whose set-up fails.
struct Broken;
impl NativeInstaller for Broken {
    fn missing_tools(&self) -> Vec<String> {
        vec![]
    }
    fn install_tools(&self, _log: &dyn Fn(&str)) -> Result<(), String> {
        Ok(())
    }
    fn install_road_rash(&self, _disc: &Path, _log: &dyn Fn(&str)) -> Result<(), String> {
        Ok(())
    }
    fn pc_ready(&self) -> bool {
        true
    }
    fn install_pc_runtime(&self, _log: &dyn Fn(&str)) -> Result<(), String> {
        Ok(())
    }
    fn prepare_pc_game(&self, _disc: &Path, log: &dyn Fn(&str)) -> Result<NativeSpec, String> {
        log("copying the game");
        Err("no room on the disk".into())
    }
    fn run_pc_installer(&self, _disc: &Path, _log: &dyn Fn(&str)) -> Result<String, String> {
        Err("no installer".into())
    }
}

#[test]
fn a_set_up_that_fails_leaves_nothing_named() {
    let (a, root, _f) = quick_world_with("play-lock-broken", |a| {
        a.with_native_installer(Box::new(Broken))
    });
    let seen = Mutex::new(vec![]);
    let failed = a.prepare_pc(QX_ROM, |_| seen.lock().unwrap().push(playing(&a)));
    assert_eq!(failed.unwrap_err(), "no room on the disk");
    assert_eq!(*seen.lock().unwrap(), [set_up()]);
    assert!(playing(&a).is_null());
    std::fs::remove_dir_all(root).unwrap();
}
