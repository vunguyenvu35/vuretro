//! BACKUP-OVERWRITE-1, O7 (REQ-BACKUP-04d, 09e): when the copy of the current state cannot be made
//! whole, nothing is restored. The real `App`, the real adapters, a temporary folder.
#![cfg(unix)]
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use vuretro_core::backup::BackupOptions;
use vuretro_core::{paths::Paths, service::App};
use vuretro_library::adapters::*;

fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let all = walkdir::WalkDir::new(dir).into_iter().map(Result::unwrap);
    all.filter(|e| e.file_type().is_file())
        .map(|e| (e.path().into(), fs::read(e.path()).unwrap_or_default()))
        .collect()
}

/// Screen spec, 3b. It never speaks of an older backup.
const NO_COPY: &str = "Vuretro could not make a copy of what you have now\nNothing was restored. Check that your account can change the “backups” folder, then restore again.";

#[test]
fn without_a_whole_safety_copy_nothing_is_restored() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::new(dir.path().join("data"));
    let p = paths.clone();
    let app = App::new(
        p.clone(),
        Box::new(JsonStore::new(p.clone())),
        Box::new(FsCatalog::new(p.clone())),
        Box::new(FsLocator::new(p.clone())),
        Box::new(ProcessLauncher::new(p.clone())),
    )
    .with_archive(Box::new(ZipBackup::new(p)));
    let save = |name: &str| paths.saves_dir().join(name);
    fs::create_dir_all(paths.saves_dir()).unwrap();
    fs::write(save("a.srm"), "in the backup").unwrap();
    let zip = dir.path().join("b.zip");
    let zip = zip.to_str().unwrap();
    let everything = BackupOptions {
        saves: true,
        covers: false,
    };
    app.create_backup(zip, everything).unwrap();
    fs::write(save("a.srm"), "newer").unwrap();
    fs::write(save("b.srm"), "cannot be read").unwrap();
    let chmod = |path: &Path, mode| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    let backups = paths.data_dir().join("backups");
    fs::create_dir_all(&backups).unwrap();

    chmod(&save("b.srm"), 0o000);
    if fs::read(save("b.srm")).is_ok() {
        return; // root reads everything
    }
    let before = files(paths.data_dir());
    let e = app.restore_backup(zip).unwrap_err();
    assert_eq!(e, NO_COPY);
    assert_eq!(files(paths.data_dir()), before);
    chmod(&save("b.srm"), 0o644);

    chmod(&backups, 0o555);
    let before = files(paths.data_dir());
    let e = app.restore_backup(zip).unwrap_err();
    assert_eq!(e, NO_COPY);
    assert_eq!(files(paths.data_dir()), before);
    chmod(&backups, 0o755);

    app.restore_backup(zip).unwrap();
    assert_eq!(fs::read(save("a.srm")).unwrap(), b"in the backup");
    assert_eq!(fs::read_dir(&backups).unwrap().count(), 1);
}
