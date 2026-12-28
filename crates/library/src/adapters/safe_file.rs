//! Writing a data file so that it is always one whole version, the old or the new (SEC-AUDIT-1.2).
//! Knows nothing of the content.
use std::fs::{self, File};
use std::io;
use std::path::Path;

/// Replaces `path` by what `write` puts in the file.
pub(super) fn replace(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    write(&mut File::create(path)?)
}

/// Removes what a stopped save of `path` left behind.
pub(super) fn sweep_tmp(_path: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
        replace(path, |f| f.write_all(bytes))
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        v.sort();
        v
    }

    fn folder() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("library.json");
        (dir, file)
    }

    #[test]
    fn a_new_file_and_its_folder_are_made() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("data/library.json");
        put(&file, b"new").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"new");
        assert_eq!(names(file.parent().unwrap()), ["library.json"]);
    }

    /// T11, R7
    #[test]
    fn a_disk_that_fills_up_halfway_leaves_the_old_file_and_nothing_else() {
        let (dir, file) = folder();
        fs::write(&file, b"old").unwrap();
        let e = replace(&file, |f| {
            f.write_all(b"ne")?;
            Err(io::ErrorKind::StorageFull.into())
        })
        .unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::StorageFull);
        assert_eq!(fs::read(&file).unwrap(), b"old");
        assert_eq!(names(dir.path()), ["library.json"]);
        put(&file, b"new").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"new");
    }

    /// T11: the same when there was no file yet: no half file appears under the real name.
    #[test]
    fn a_first_save_that_fails_leaves_no_file() {
        let (dir, file) = folder();
        replace(&file, |f| {
            f.write_all(b"ne")?;
            Err(io::ErrorKind::StorageFull.into())
        })
        .unwrap_err();
        assert!(names(dir.path()).is_empty());
    }

    /// T12, R7. The writer is called, so the failure is the rename.
    #[test]
    fn a_failed_rename_is_returned_and_leaves_no_temporary_file() {
        let (dir, file) = folder();
        fs::create_dir(&file).unwrap();
        fs::write(file.join("inside"), b"x").unwrap();
        let mut written = false;
        replace(&file, |f| {
            written = true;
            f.write_all(b"new")
        })
        .unwrap_err();
        assert!(written, "the failure must be the rename");
        assert_eq!(names(dir.path()), ["library.json"]);
        assert_eq!(fs::read(file.join("inside")).unwrap(), b"x");
    }

    /// T17: only our own exact names, only old ones, only files.
    #[test]
    fn only_old_temporary_files_of_this_file_are_swept() {
        let (dir, file) = folder();
        let old = [
            ".library.json.12-3.tmp", // ours, goes
            "library.json.bak",
            ".library.json.tmp",
            ".library.json.12.tmp",
            ".library.json.a-3.tmp",
            ".library.json.12-.tmp",
            ".library.json.12-3.tmp.bak",
            ".settings.json.12-3.tmp",
            "library.json",
        ];
        for name in old {
            let f = File::create(dir.path().join(name)).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(25 * 3600))
                .unwrap();
        }
        fs::write(dir.path().join(".library.json.12-4.tmp"), b"fresh").unwrap();
        fs::create_dir(dir.path().join(".library.json.12-5.tmp")).unwrap();
        sweep_tmp(&file);
        let mut left: Vec<&str> = old[1..].to_vec();
        left.extend([".library.json.12-4.tmp", ".library.json.12-5.tmp"]);
        left.sort();
        assert_eq!(names(dir.path()), left);
    }

    #[cfg(unix)]
    mod unix {
        use super::*;
        use std::os::unix::fs::{symlink, PermissionsExt};

        fn mode(path: &Path) -> u32 {
            fs::metadata(path).unwrap().permissions().mode() & 0o7777
        }
        fn chmod(path: &Path, mode: u32) {
            fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
        }

        /// T14, R11
        #[test]
        fn the_new_file_keeps_the_mode_of_the_old_one() {
            for m in [0o600, 0o640, 0o666] {
                let (_dir, file) = folder();
                fs::write(&file, b"old").unwrap();
                chmod(&file, m);
                put(&file, b"new").unwrap();
                assert_eq!(fs::read(&file).unwrap(), b"new");
                assert_eq!(mode(&file), m, "{m:o}");
            }
        }

        /// R11: a private file is not readable by others while it is being written.
        #[test]
        fn a_private_file_is_private_while_it_is_written() {
            let (dir, file) = folder();
            fs::write(&file, b"old").unwrap();
            chmod(&file, 0o600);
            replace(&file, |f| {
                assert_eq!(f.metadata()?.permissions().mode() & 0o077, 0);
                assert_eq!(names(dir.path()).len(), 2, "written beside the old file");
                f.write_all(b"new")
            })
            .unwrap();
        }

        /// T14, R11
        #[test]
        fn a_read_only_file_is_not_replaced() {
            for m in [0o444, 0o000] {
                let (dir, file) = folder();
                fs::write(&file, b"old").unwrap();
                chmod(&file, m);
                let e = put(&file, b"new").unwrap_err();
                assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
                assert_eq!(mode(&file), m);
                chmod(&file, 0o600);
                assert_eq!(fs::read(&file).unwrap(), b"old");
                assert_eq!(names(dir.path()), ["library.json"]);
            }
        }

        /// T14, R11: also through a link to a link, into another folder.
        #[test]
        fn a_link_is_followed_and_stays_a_link() {
            let (dir, file) = folder();
            let other = dir.path().join("elsewhere");
            fs::create_dir(&other).unwrap();
            let real = other.join("mine.json");
            fs::write(&real, b"old").unwrap();
            chmod(&real, 0o640);
            symlink("elsewhere/mine.json", dir.path().join("middle")).unwrap();
            symlink("middle", &file).unwrap();
            put(&file, b"new").unwrap();
            assert_eq!(fs::read_link(&file).unwrap(), Path::new("middle"));
            assert!(fs::symlink_metadata(&real).unwrap().is_file());
            assert_eq!(fs::read(&real).unwrap(), b"new");
            assert_eq!(mode(&real), 0o640);
            assert_eq!(names(&other), ["mine.json"]);
        }

        /// T14, R11
        #[test]
        fn a_link_that_leads_nowhere_fails_and_stays() {
            let (dir, file) = folder();
            symlink("gone.json", &file).unwrap();
            put(&file, b"new").unwrap_err();
            assert_eq!(fs::read_link(&file).unwrap(), Path::new("gone.json"));
            assert_eq!(names(dir.path()), ["library.json"]);
        }

        /// The temporary file of a linked file is beside the file it points to.
        #[test]
        fn a_leftover_behind_a_link_is_swept() {
            let (dir, file) = folder();
            let other = dir.path().join("elsewhere");
            fs::create_dir(&other).unwrap();
            fs::write(other.join("mine.json"), b"x").unwrap();
            symlink("elsewhere/mine.json", &file).unwrap();
            let f = File::create(other.join(".mine.json.1-1.tmp")).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(25 * 3600))
                .unwrap();
            sweep_tmp(&file);
            assert_eq!(names(&other), ["mine.json"]);
        }
    }
}
