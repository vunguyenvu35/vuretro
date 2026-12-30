//! Writing a data file so that it is always one whole version, the old or the new (SEC-AUDIT-1.2),
//! and keeping a copy of one that was not understood (SEC-AUDIT-1.3).
//! Knows nothing of the content.
use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

/// A temporary file of a save that is still running is never this old.
const LEFTOVER_AGE: Duration = Duration::from_secs(24 * 60 * 60);

/// Replaces `path` by what `write` puts in the file, which it can also read back. The bytes go to
/// a temporary file in the same folder, are forced to the disk, and take the name in one step. On any error the old file is as
/// it was and the temporary file is gone.
///
/// The new file keeps the mode of the old one. A file that may not be written is refused: a rename
/// asks only for the permission of the folder. A link is followed and stays a link.
pub fn replace(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let name = |file: &mut File| write(file).map(|()| Name::This);
    replace_or_beside(path, name, |_, _| None).map(|_| ())
}

/// The name that a finished file takes.
pub enum Name {
    /// The one that was asked for, also when a file has it.
    This,
    /// That one only when it is free, else the first free one beside it.
    Free,
}

/// As [`replace`], but `write` says at its end which name the file takes. `beside` gives the
/// names to try, from 1 on, for the name of the file that is there. Returns the path that was
/// used; with [`Name::Free`] no file is ever replaced.
pub fn replace_or_beside(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<Name>,
    beside: impl Fn(&OsStr, u32) -> Option<OsString>,
) -> io::Result<PathBuf> {
    let target = real_path(path)?;
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)?;
    }
    let old = match fs::metadata(&target) {
        Ok(m) => Some(m),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if let Some(old) = old.as_ref().filter(|m| m.is_file()) {
        if old.permissions().readonly() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        // asks the system as a write does (owner, access lists); changes nothing
        OpenOptions::new().write(true).open(&target)?;
    }
    let (tmp, mut file) = create_tmp(&target, old.is_some())?;
    let written = write(&mut file)
        .and_then(|name| match &old {
            Some(old) if cfg!(unix) && old.is_file() => {
                file.set_permissions(old.permissions()).map(|()| name)
            }
            _ => Ok(name),
        })
        .and_then(|name| sync(&file).map(|()| name));
    drop(file); // Windows does not rename an open file
    let done = written.and_then(|name| match name {
        Name::This => fs::rename(&tmp, &target).map(|()| target),
        Name::Free => {
            let free = take_free_name(&target, beside)?;
            fs::rename(&tmp, &free)
                .inspect_err(|_| {
                    let _ = fs::remove_file(&free); // our own empty one
                })
                .map(|()| free)
        }
    });
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done
}

/// Makes an empty file of the first free name: `target`, or one of `beside`. What has a name, also
/// a folder or a link that leads nowhere, keeps it. (A hard link would do it in one step, but not
/// every disk has them.)
fn take_free_name(
    target: &Path,
    beside: impl Fn(&OsStr, u32) -> Option<OsString>,
) -> io::Result<PathBuf> {
    let name = target.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let mut path = target.to_path_buf();
    for n in 1.. {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            // Windows has another error for a folder
            Err(e) if fs::symlink_metadata(&path).is_err() => return Err(e),
            Err(_) => {}
        }
        match beside(name, n) {
            Some(other) => path.set_file_name(other),
            None => break,
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// The longest start of `text` that has at most `room` bytes and only whole letters.
pub fn cut(text: &str, room: usize) -> &str {
    &text[..text.floor_char_boundary(room)]
}

/// Forces the file to the disk. Some drives, mostly in a network, do not know the full sync: the
/// plain one must do there, and a drive that knows none is written to as before.
pub fn sync(file: &File) -> io::Result<()> {
    sync_with(|| file.sync_all(), || plain_sync(file))
}

fn sync_with(
    full: impl FnOnce() -> io::Result<()>,
    plain: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    match full() {
        Err(e) if is_not_supported(&e) => match plain() {
            Err(e) if is_not_supported(&e) => Ok(()),
            done => done,
        },
        done => done,
    }
}

fn is_not_supported(e: &io::Error) -> bool {
    // `ENOTTY`, and the `ENOTSUP` of macOS, have no kind of their own
    let number = |n| e.raw_os_error() == Some(n);
    (cfg!(unix) && number(25))
        || (cfg!(target_os = "macos") && number(45))
        || matches!(
            e.kind(),
            io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput
        )
}

/// On macOS `sync_all` asks the drive itself to empty its cache; this one does not.
#[cfg(target_os = "macos")]
fn plain_sync(file: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    loop {
        // SAFETY: the descriptor is open as long as `file` is borrowed
        if unsafe { libc::fsync(file.as_raw_fd()) } == 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn plain_sync(file: &File) -> io::Result<()> {
    file.sync_data()
}

/// Removes what a stopped save of `path` left behind: our own exact names, older than a day. Files
/// whose long names begin alike share these names; at that age no save of any of them is running.
pub fn sweep_tmp(path: &Path) {
    let Ok(target) = real_path(path) else { return };
    let (Some(dir), Some(name)) = (target.parent(), target.file_name()) else {
        return;
    };
    let name = part_for_tmp(name);
    let (Some(name), Ok(entries)) = (name.to_str(), fs::read_dir(dir)) else {
        return;
    };
    for entry in entries.flatten() {
        let ours = entry
            .file_name()
            .to_str()
            .is_some_and(|n| is_tmp_of(name, n));
        // `metadata` of an entry does not follow a link
        let old = || {
            entry
                .metadata()
                .ok()
                .filter(|m| m.is_file())
                .and_then(|m| SystemTime::now().duration_since(m.modified().ok()?).ok())
                .is_some_and(|age| age > LEFTOVER_AGE)
        };
        if ours && old() {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// The file itself, or the one a link leads to; an error for a link that leads nowhere.
fn real_path(path: &Path) -> io::Result<PathBuf> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_symlink() => fs::canonicalize(path),
        _ => Ok(path.to_path_buf()),
    }
}

/// The longest name that a disk takes: 255 bytes on Linux, 255 UTF-16 units, which are never more
/// than the bytes, on macOS and Windows.
pub const LONGEST_NAME: usize = 255;
/// `.`, and `.<pid>-<n>.tmp` with the largest numbers.
const AROUND_NAME: usize = 1 + 1 + 10 + 1 + 20 + 4;

/// What a temporary file of `name` has of that name: all of it, or of a long name as many whole
/// letters from its start as leave room for the rest.
fn part_for_tmp(name: &OsStr) -> Cow<'_, OsStr> {
    const ROOM: usize = LONGEST_NAME - AROUND_NAME;
    if name.len() <= ROOM {
        return name.into();
    }
    let name = name.to_string_lossy();
    let end = name.floor_char_boundary(ROOM);
    OsString::from(&name[..end]).into()
}

/// A new file `.<name>.<pid>-<n>.tmp` beside `target`; a long name is cut. `private`: only for this account until it
/// gets the mode of the file it replaces.
fn create_tmp(target: &Path, private: bool) -> io::Result<(PathBuf, File)> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let name = part_for_tmp(target.file_name().ok_or(io::ErrorKind::InvalidInput)?);
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let mut tmp = OsString::from(".");
        tmp.push(&name);
        tmp.push(format!(".{}-{n}.tmp", std::process::id()));
        let tmp = target.with_file_name(tmp);
        match options.open(&tmp) {
            // left by an earlier process that had our number
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            opened => return opened.map(|f| (tmp, f)),
        }
    }
}

/// So many copies of one file and kind are kept: the oldest and the newest ones.
const COPIES: usize = 5;

/// Keeps `bytes`, a file that was not understood, as `<dir>/<stem>-<unix seconds>.json` and
/// returns the name, and whether the copy is new: bytes equal to those of the newest copy are not
/// copied again. Only this account can open the folder and the copy.
pub(crate) fn keep_copy(
    bytes: &[u8],
    dir: &Path,
    stem: &str,
    now: SystemTime,
) -> io::Result<(String, bool)> {
    make_private_dir(dir)?;
    let before = copies(dir, stem)?;
    let mut at = (
        now.duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
        1,
    );
    if let Some((newest, name)) = before.last() {
        if fs::read(dir.join(name)).is_ok_and(|b| b == bytes) {
            return Ok((name.clone(), false));
        }
        // also with a clock that was set back, the new copy comes after the others: else the next
        // copy would push it out before older ones
        if at <= *newest {
            at = (newest.0, newest.1.saturating_add(1));
        }
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let (name, mut file) = loop {
        let name = match at {
            (secs, 1) => format!("{stem}-{secs}.json"),
            (secs, n) => format!("{stem}-{secs}-{n}.json"),
        };
        match options.open(dir.join(&name)) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => at.1 += 1,
            opened => break (name, opened?),
        }
    };
    if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(dir.join(&name));
        return Err(e);
    }
    // with the new one there is one more than `before`
    let too_many = (before.len() + 1).saturating_sub(COPIES);
    for (_, old) in before.iter().skip(1).take(too_many) {
        let _ = fs::remove_file(dir.join(old));
    }
    Ok((name, true))
}

fn make_private_dir(dir: &Path) -> io::Result<()> {
    if !dir.is_dir() {
        fs::create_dir_all(dir)?;
    }
    #[cfg(unix)]
    fs::set_permissions(dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    Ok(())
}

/// The copies with exactly our names, the oldest first, each with its time and number.
fn copies(dir: &Path, stem: &str) -> io::Result<Vec<((u64, u64), String)>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)?.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let at = name
            .strip_prefix(stem)
            .and_then(|n| n.strip_prefix('-'))
            .and_then(|n| n.strip_suffix(".json"))
            .and_then(|n| match n.split_once('-') {
                Some((secs, n)) => Some((secs.parse().ok()?, n.parse().ok()?)),
                None => Some((n.parse().ok()?, 1)),
            });
        if let (Some(at), true) = (at, entry.file_type().is_ok_and(|t| t.is_file())) {
            found.push((at, name));
        }
    }
    found.sort();
    Ok(found)
}

/// Whether `name` is one of our temporary files, of any file.
pub fn is_tmp(name: &str) -> bool {
    let of = name.strip_prefix('.').and_then(|n| n.strip_suffix(".tmp"));
    of.and_then(|n| n.rsplit_once('.'))
        .is_some_and(|(of, _)| !of.is_empty() && is_tmp_of(of, name))
}

fn is_tmp_of(name: &str, candidate: &str) -> bool {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    candidate
        .strip_prefix('.')
        .and_then(|c| c.strip_prefix(name))
        .and_then(|c| c.strip_prefix('.'))
        .and_then(|c| c.strip_suffix(".tmp"))
        .and_then(|c| c.split_once('-'))
        .is_some_and(|(pid, n)| number(pid) && number(n))
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// O8 of BACKUP-SYSTEM-1
    #[cfg(unix)]
    #[test]
    fn a_drive_without_the_full_sync_gets_the_plain_one_and_a_real_error_stays() {
        let os = |n: i32| move || Err(io::Error::from_raw_os_error(n));
        const EIO: i32 = 5;
        let not_supported = match cfg!(target_os = "macos") {
            true => [22, 25, 45, 102],
            false => [22, 25, 95, 38],
        };
        for n in not_supported {
            let plain = std::cell::Cell::new(false);
            let ok = || {
                plain.set(true);
                Ok(())
            };
            sync_with(os(n), ok).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(plain.get(), "{n}");
            sync_with(os(n), os(n)).unwrap_or_else(|e| panic!("{n} twice: {e}"));
            let e = sync_with(os(n), os(EIO)).unwrap_err();
            assert_eq!(e.raw_os_error(), Some(EIO), "{n}");
        }
        for n in [EIO, 28, 13] {
            let e = sync_with(os(n), || panic!("no second sync")).unwrap_err();
            assert_eq!(e.raw_os_error(), Some(n));
        }
        let (_dir, file) = folder();
        sync(&File::create(&file).unwrap()).unwrap();
        plain_sync(&File::create(&file).unwrap()).unwrap();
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

    /// Games with long names, in letters of one to four bytes, up to the longest name that a disk
    /// of 255 bytes takes. `é` here is two characters.
    fn long_names() -> Vec<String> {
        let mut names = Vec::new();
        for letter in ["a", "ế", "e\u{301}", "日", "😀"] {
            for bytes in [200, 214, 215, 225, 235, 240, 251] {
                names.push(format!("{}.srm", letter.repeat(bytes / letter.len())));
            }
        }
        names
    }

    // DATA-SAFE-SAVES-1, C1: the temporary name is longer than the name itself
    #[test]
    fn a_file_with_a_long_name_is_replaced_through_a_name_that_every_disk_takes() {
        for name in long_names() {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join(&name);
            for bytes in [b"old", b"new"] {
                replace(&file, |f| {
                    let mut all = names(dir.path());
                    all.retain(|n| *n != name);
                    assert_eq!(all.len(), 1, "{name}");
                    assert!(all[0].len() <= 255, "{name}: {}", all[0]);
                    assert!(is_tmp(&all[0]), "{name}: {}", all[0]);
                    f.write_all(bytes)
                })
                .unwrap_or_else(|e| panic!("{} bytes, {name}: {e}", name.len()));
                assert_eq!(fs::read(&file).unwrap(), bytes);
                assert_eq!(names(dir.path()), [name.as_str()]);
            }
        }
    }

    // C1, B14
    #[test]
    fn what_a_stopped_save_of_a_long_name_left_is_swept_and_a_fresh_one_is_not() {
        for name in long_names() {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join(&name);
            let left = |age: u64| {
                let (tmp, f) = create_tmp(&file, false).unwrap();
                f.set_modified(SystemTime::now() - Duration::from_secs(age * 3600))
                    .unwrap();
                tmp.file_name().unwrap().to_str().unwrap().to_owned()
            };
            let (_, fresh) = (left(25), left(1));
            sweep_tmp(&file);
            assert_eq!(names(dir.path()), [fresh], "{name}");
        }
    }

    // C1: a leftover of another game stays, and short names are used whole
    #[test]
    fn only_a_long_name_is_cut_and_only_its_own_leftovers_match() {
        let tmp = |name: &str| {
            let dir = tempfile::tempdir().unwrap();
            let (tmp, _) = create_tmp(&dir.path().join(name), false).unwrap();
            tmp.file_name().unwrap().to_str().unwrap().to_owned()
        };
        let longest = "a".repeat(218);
        for name in ["library.json", "ready", "Pokémon 日本.srm", &longest] {
            assert!(tmp(name).starts_with(&format!(".{name}.")), "{name}");
        }
        // cut between two letters: what is left is the start of the name
        for name in long_names().iter().filter(|name| name.len() > 218) {
            let tmp = tmp(name);
            let part = tmp[1..].rsplitn(3, '.').last().unwrap();
            assert!(name.starts_with(part), "{name}: {tmp}");
            assert!(part.len() > 214, "{name}: {tmp}");
        }
        let long = "a".repeat(240);
        assert!(!is_tmp_of(
            &format!("b{long}.srm"),
            &tmp(&format!("{long}.srm"))
        ));
        assert!(!is_tmp_of("a.srm", &tmp(&format!("{long}.srm"))));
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
