//! SEC-AUDIT-1.2: what the person changed is not lost through a save that failed. The real `App`,
//! the real adapters and real files in a temporary folder.
use vuretro_core::{paths::Paths, service::App};
use vuretro_library::adapters::*;

fn app(p: &Paths) -> App {
    App::new(
        p.clone(),
        Box::new(JsonStore::new(p.clone())),
        Box::new(FsCatalog::new(p.clone())),
        Box::new(FsLocator::new(p.clone())),
        Box::new(ProcessLauncher::new(p.clone())),
    )
}

/// N2, REQ-DATA-08
#[test]
fn a_change_whose_save_failed_is_saved_with_the_next_change() {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::new(dir.path());
    let a = app(&p);
    // a folder in the place of the file: no save can work
    std::fs::create_dir(p.library_file()).unwrap();
    assert!(a.toggle_favorite("/roms/a.nes".into()));
    let log = std::fs::read_to_string(p.logs_dir().join("data.log")).unwrap_or_default();
    assert_eq!(
        log.lines().count(),
        1,
        "the failed save is reported: {log:?}"
    );

    std::fs::remove_dir(p.library_file()).unwrap();
    assert!(a.toggle_favorite("/roms/b.nes".into()));
    let text = std::fs::read_to_string(p.library_file()).unwrap();
    let file: serde_json::Value = serde_json::from_str(&text).unwrap();
    for game in ["/roms/a.nes", "/roms/b.nes"] {
        assert_eq!(file[game]["favorite"], true, "{game}");
    }
}
