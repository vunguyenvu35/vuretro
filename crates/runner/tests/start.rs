//! A game starts and plays: the real runner and the made-up core, without a window, in a temporary
//! folder. Unix only, for the reason given in `stop.rs`.
#![cfg(unix)]

mod support;

use std::process::Command;

/// GENESIS-CRASH-1: Mega Drive, Master System and Game Gear games ended the runner at the start.
#[test]
fn a_game_plays_when_the_core_says_with_null_that_it_has_no_discs() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    std::fs::write(at("game.test"), "test").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vuretro-runner"))
        .env_remove("XDG_DATA_HOME")
        .env("HOME", at("home"))
        .env("VURETRO_TEST_NO_DISCS", "1")
        .env("VURETRO_TEST_MARK", at("played"))
        .args(["--headless-frames", "60", "--core"])
        .arg(support::test_core())
        .arg("--rom")
        .arg(at("game.test"))
        .arg("--system-dir")
        .arg(at("system"))
        .arg("--save-dir")
        .arg(at("saves"))
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{}: {log}", out.status);
    assert!(at("played").is_file(), "30 frames were played: {log}");
}
