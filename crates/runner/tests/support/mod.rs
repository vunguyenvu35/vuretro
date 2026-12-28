//! The made-up core (`crates/test-core`), built for the tests that need a real core file.

use std::path::PathBuf;
use std::process::Command;

/// Build the made-up core and say where it is. It is a library of its own that no crate links,
/// so `cargo test` does not build it; it gets a target folder of its own inside the target folder,
/// so this never waits for the lock of a build that runs.
pub fn test_core() -> PathBuf {
    let me = std::env::current_exe().unwrap();
    // the target folder of this build is the nearest one above that cargo has marked
    let target = me
        .ancestors()
        .find(|dir| dir.join("CACHEDIR.TAG").exists())
        .expect("a test runs from cargo's target folder")
        .join("made-up-core");
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let status = Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--locked", "--offline"])
        .args(["-p", "vuretro-test-core", "--manifest-path"])
        .arg(manifest)
        .arg("--target-dir")
        .arg(&target)
        .env_remove("CARGO_BUILD_TARGET")
        .status()
        .unwrap();
    assert!(status.success(), "the made-up core does not build");
    target.join("debug").join(format!(
        "{}vuretro_test_core{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    ))
}
