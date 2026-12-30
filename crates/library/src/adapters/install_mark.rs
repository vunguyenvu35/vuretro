//! The mark of an install at work: the file `installing` in the folder of the game. The app that
//! installs holds a lock on it to the end; the system gives the lock back however the app ends. A
//! mark that nobody holds is an install that did not finish (WIZ-ARCHIVE-CRASH). It also holds the
//! program of Wine that runs the installer, in its first line, so that Cancel can end it. The second
//! line says whether the install got its lock. Without one nobody can tell later whether it still
//! runs, so it counts as at work for ever. A mark with one line is from an older vuretro, which took
//! no lock: it counts as at work for a day.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

const NAME: &str = "installing";

/// The second line of the mark of an install that goes on without a lock.
const NO_LOCK: &str = "no lock";

/// The second line of the mark of an install that got its lock.
const LOCKED: &str = "locked";

/// How long a mark of an older vuretro counts as at work.
const OLD_MARK: Duration = Duration::from_secs(24 * 60 * 60);

/// How often the folder is looked at again for what came into it while it was deleted.
const ROUNDS: u32 = 3;

/// A look at a mark takes its lock for a moment, and so does a program that is just being started
/// (its copy of the open file goes a moment later): asked again before the lock counts as taken.
const TRIES: u32 = 20;
const WAIT: Duration = Duration::from_millis(10);

/// How a lock is asked for (the tests give other answers).
type Ask<'a> = &'a dyn Fn(&File) -> Result<(), TryLockError>;

/// The mark, held until this is dropped. Only `finish` takes the file away.
#[derive(Debug)]
pub(super) struct Held {
    file: File,
    path: PathBuf,
}

impl Held {
    /// The install came to its end: the mark goes, unless the file there is another install's.
    pub(super) fn finish(self) {
        if still_there(&self).is_ok() {
            let _ = std::fs::remove_file(&self.path);
        }
        drop(self.file);
    }

    /// Delete the folder of the game, the mark last. The first error stops it, and the mark stays: what
    /// is left is still an install that did not finish.
    pub(super) fn remove_folder(self) -> io::Result<()> {
        self.remove_folder_with(&delete_entry)
    }

    pub(super) fn remove_folder_with(
        self,
        delete: &dyn Fn(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        still_there(&self)?;
        let root = self.path.parent().ok_or(io::ErrorKind::NotFound)?;
        let mut round = 0;
        loop {
            let others = std::fs::read_dir(root)?
                .map(|entry| entry.map(|e| e.path()))
                .filter(|entry| !entry.as_ref().is_ok_and(|path| *path == self.path))
                .collect::<io::Result<Vec<PathBuf>>>()?;
            if others.is_empty() {
                break;
            }
            if round == ROUNDS {
                return Err(io::ErrorKind::DirectoryNotEmpty.into());
            }
            round += 1;
            for entry in &others {
                delete(entry)?;
            }
        }
        gone(std::fs::remove_file(&self.path))?;
        drop(self.file);
        gone(std::fs::remove_dir(root))
    }
}

/// What is not there any more is no error for a deletion.
fn gone(deleted: io::Result<()>) -> io::Result<()> {
    match deleted {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Delete one entry of a folder: a link itself, never what it points to.
pub(super) fn delete_entry(path: &Path) -> io::Result<()> {
    gone(std::fs::symlink_metadata(path).and_then(|meta| {
        if meta.is_dir() {
            std::fs::remove_dir_all(path)
        } else {
            std::fs::remove_file(path)
        }
    }))
}

/// Whether a program holds the lock of `file`, or that cannot be found out.
pub(super) fn may_be_held(file: &Path) -> bool {
    match std::fs::symlink_metadata(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return false,
        Ok(meta) if meta.is_file() => {}
        _ => return true,
    }
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(file)
        .map_or(true, |file| ask_again(&file, &File::try_lock).is_err())
}

/// What the mark in the folder of a game tells.
#[derive(Debug)]
pub(super) enum State {
    /// There is no mark.
    None,
    /// An install holds it, or that cannot be found out.
    AtWork,
    /// Nobody held it. It is held now, so that nothing else takes the folder while this is kept.
    Unfinished(#[allow(dead_code)] Held),
}

/// Mark the folder `root`, which was just made, for an install with `wine`. A failure leaves no mark.
pub(super) fn hold(root: &Path, wine: &Path) -> io::Result<Held> {
    hold_with(root, wine, &File::try_lock)
}

pub(super) fn hold_with(root: &Path, wine: &Path, ask: Ask) -> io::Result<Held> {
    let path = root.join(NAME);
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)?;
    let mut held = Held { file, path };
    let made = match ask_again(&held.file, ask) {
        Ok(()) => Ok(LOCKED),
        Err(TryLockError::Error(e)) if has_no_locks(&e) => Ok(NO_LOCK),
        Err(TryLockError::Error(e)) => Err(e),
        Err(TryLockError::WouldBlock) => Err(io::ErrorKind::WouldBlock.into()),
    }
    .and_then(|how| {
        let text = format!("{}\n{how}\n", wine.to_string_lossy());
        held.file.write_all(text.as_bytes())
    })
    .and_then(|()| still_there(&held));
    match made {
        Ok(()) => Ok(held),
        Err(e) => {
            held.finish();
            Err(e)
        }
    }
}

/// Whether the folder `root` has a mark, and whether an install holds it.
pub(super) fn state(root: &Path) -> State {
    state_with(root, &File::try_lock)
}

fn state_with(root: &Path, ask: Ask) -> State {
    let path = root.join(NAME);
    match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return State::None,
        Ok(meta) if meta.is_file() => {}
        // not a file the app made, or it cannot be seen
        _ => return State::AtWork,
    }
    let Ok(file) = OpenOptions::new().read(true).write(true).open(&path) else {
        return State::AtWork;
    };
    if ask_again(&file, ask).is_err() {
        return State::AtWork;
    }
    let mut held = Held { file, path };
    // the lock counts only on the file that is in the folder: the install may have ended meanwhile,
    // or another one may have come
    match is_there(&held) {
        Ok(true) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return State::None,
        Ok(false) | Err(_) => return State::AtWork,
    }
    let mut text = String::new();
    // an empty mark is one that is being made: it does not say yet whether it got its lock
    if held.file.read_to_string(&mut text).is_err() || text.trim().is_empty() {
        return State::AtWork;
    }
    let unfinished = match text.lines().nth(1) {
        Some(how) => how == LOCKED,
        None => is_old(&held.file),
    };
    if unfinished {
        State::Unfinished(held)
    } else {
        State::AtWork
    }
}

/// Whether a mark of an older vuretro was written more than a day ago. A time in the future, or
/// none, says nothing.
fn is_old(mark: &File) -> bool {
    mark.metadata()
        .and_then(|meta| meta.modified())
        .is_ok_and(|written| written.elapsed().is_ok_and(|age| age > OLD_MARK))
}

/// The program of Wine that the install in `root` works with.
pub(super) fn wine_of(root: &Path) -> Option<PathBuf> {
    let wine = std::fs::read_to_string(root.join(NAME)).ok()?;
    let wine = wine.lines().next().unwrap_or_default().trim();
    (!wine.is_empty()).then(|| PathBuf::from(wine))
}

fn ask_again(file: &File, ask: Ask) -> Result<(), TryLockError> {
    for _ in 1..TRIES {
        match ask(file) {
            Err(TryLockError::WouldBlock) => std::thread::sleep(WAIT),
            answer => return answer,
        }
    }
    ask(file)
}

/// Whether a disk said that it has no locks (some network disks). `File` tells only a part of these
/// errors by their kind: ENOTSUP, EOPNOTSUPP, ENOSYS, ENOLCK.
fn has_no_locks(e: &io::Error) -> bool {
    let codes: &[i32] = if cfg!(target_os = "macos") {
        &[45, 102, 78, 77]
    } else if cfg!(target_os = "linux") {
        &[95, 38, 37]
    } else {
        &[]
    };
    e.kind() == io::ErrorKind::Unsupported || e.raw_os_error().is_some_and(|c| codes.contains(&c))
}

/// An error when the file that is held is not the one in the folder: a Clean may have taken the
/// folder away between the making of the file and its lock.
fn still_there(held: &Held) -> io::Result<()> {
    if is_there(held)? {
        Ok(())
    } else {
        Err(io::ErrorKind::NotFound.into())
    }
}

/// Whether the file in the folder is the one that is held; an error when there is none, or it cannot
/// be seen.
fn is_there(held: &Held) -> io::Result<bool> {
    let there = std::fs::symlink_metadata(&held.path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let ours = held.file.metadata()?;
        Ok((ours.dev(), ours.ino()) == (there.dev(), there.ino()))
    }
    #[cfg(not(unix))]
    Ok(there.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &File) -> Result<(), TryLockError> {
        Err(TryLockError::Error(io::ErrorKind::Unsupported.into()))
    }

    #[test]
    fn a_mark_is_at_work_while_it_is_held_and_unfinished_after() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(matches!(state(root), State::None));
        let held = hold(root, Path::new("/x/wine")).unwrap();
        assert!(matches!(state(root), State::AtWork));
        assert_eq!(wine_of(root).as_deref(), Some(Path::new("/x/wine")));
        drop(held);
        assert!(matches!(state(root), State::Unfinished(_)));
        // the look gave the lock back, and left the mark
        let State::Unfinished(held) = state(root) else {
            panic!("still unfinished");
        };
        assert!(matches!(state(root), State::AtWork));
        held.finish();
        assert!(matches!(state(root), State::None));
        assert_eq!(wine_of(root), None);
    }

    /// E1 (REQ-LO-10 c, REQ-LO-19): a disk without locks. The install goes on, and counts as at work.
    #[test]
    fn on_a_disk_without_locks_an_install_goes_on_and_counts_as_at_work() {
        let dir = tempfile::tempdir().unwrap();
        let held = hold_with(dir.path(), Path::new("/x/wine"), &none).unwrap();
        assert!(matches!(state_with(dir.path(), &none), State::AtWork));
        drop(held);
        assert!(matches!(state_with(dir.path(), &none), State::AtWork));
    }

    /// Any other answer is no reason to go on, nor to call an install unfinished.
    #[test]
    fn a_lock_that_fails_stops_the_install_and_leaves_no_mark() {
        let dir = tempfile::tempdir().unwrap();
        let broken = |_: &File| Err(TryLockError::Error(io::Error::other("a broken disk")));
        let e = hold_with(dir.path(), Path::new("/x/wine"), &broken).unwrap_err();
        assert_eq!(e.to_string(), "a broken disk");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        std::fs::write(dir.path().join(NAME), "/x/wine").unwrap();
        assert!(matches!(state_with(dir.path(), &broken), State::AtWork));
        // a mark that is there already is another install's
        assert!(hold(dir.path(), Path::new("/y/wine")).is_err());
        assert_eq!(wine_of(dir.path()).as_deref(), Some(Path::new("/x/wine")));
    }

    /// The mark is there before the lock and the text are.
    #[test]
    fn a_mark_that_says_nothing_yet_is_at_work() {
        let dir = tempfile::tempdir().unwrap();
        let early = |_: &File| {
            assert!(matches!(state(dir.path()), State::AtWork));
            Ok(())
        };
        hold_with(dir.path(), Path::new("/x/wine"), &early).unwrap();
    }

    #[test]
    fn what_is_not_a_plain_file_is_never_an_unfinished_install() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(NAME)).unwrap();
        assert!(matches!(state(dir.path()), State::AtWork));
        #[cfg(unix)]
        {
            let other = tempfile::tempdir().unwrap();
            std::fs::write(other.path().join("file"), "").unwrap();
            std::os::unix::fs::symlink(other.path().join("file"), other.path().join(NAME)).unwrap();
            assert!(matches!(state(other.path()), State::AtWork));
        }
    }

    /// The folder went away, and another came, before the lock was there.
    #[cfg(unix)]
    #[test]
    fn a_mark_whose_folder_was_cleaned_meanwhile_does_not_hold() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("game");
        std::fs::create_dir(&root).unwrap();
        let cleaned = |_: &File| {
            std::fs::remove_dir_all(&root).unwrap();
            Ok(())
        };
        assert!(hold_with(&root, Path::new("/x/wine"), &cleaned).is_err());
        assert!(!root.exists());
        // another install made its folder there: its mark is not ours to take away
        std::fs::create_dir(&root).unwrap();
        let replaced = |_: &File| {
            std::fs::rename(&root, dir.path().join("old")).unwrap();
            std::fs::create_dir(&root).unwrap();
            std::fs::write(root.join(NAME), "/y/wine").unwrap();
            Ok(())
        };
        assert!(hold_with(&root, Path::new("/x/wine"), &replaced).is_err());
        assert_eq!(wine_of(&root).as_deref(), Some(Path::new("/y/wine")));
    }

    /// DEF-036: the install ended, or another took its place, while its lock was waited for.
    #[cfg(unix)]
    #[test]
    fn a_mark_that_goes_while_its_lock_is_waited_for_is_not_unfinished() {
        let dir = tempfile::tempdir().unwrap();
        let mark = dir.path().join(NAME);
        drop(hold(dir.path(), Path::new("/x/wine")).unwrap());
        let ended = |_: &File| {
            std::fs::remove_file(&mark).unwrap();
            Ok(())
        };
        assert!(matches!(state_with(dir.path(), &ended), State::None));

        drop(hold(dir.path(), Path::new("/x/wine")).unwrap());
        let replaced = |_: &File| {
            std::fs::rename(&mark, dir.path().join("old")).unwrap();
            std::fs::write(&mark, "/y/wine\nlocked\n").unwrap();
            Ok(())
        };
        assert!(matches!(state_with(dir.path(), &replaced), State::AtWork));
    }

    /// DEF-037: what is left is still an install that did not finish.
    #[test]
    fn a_deletion_that_stops_halfway_keeps_the_mark() {
        let dir = tempfile::tempdir().unwrap();
        let held = hold(dir.path(), Path::new("/x/wine")).unwrap();
        for name in ["a", "b", "c"] {
            std::fs::write(dir.path().join(name), "x").unwrap();
        }
        let calls = std::cell::Cell::new(0);
        let second_fails = |entry: &Path| {
            calls.set(calls.get() + 1);
            if calls.get() == 2 {
                return Err(io::Error::other("the second one"));
            }
            delete_entry(entry)
        };
        let e = held.remove_folder_with(&second_fails).unwrap_err();
        assert_eq!(e.to_string(), "the second one");
        assert_eq!(calls.get(), 2, "the first error stops it");
        assert!(dir.path().join(NAME).is_file());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
        assert!(matches!(state(dir.path()), State::Unfinished(_)));
    }

    /// The second gap of test round 1; also what comes into the folder meanwhile goes.
    #[test]
    fn the_mark_is_held_until_all_else_is_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("game");
        std::fs::create_dir_all(root.join("prefix/deep")).unwrap();
        std::fs::write(root.join("prefix/deep/file"), "x").unwrap();
        std::fs::write(root.join("wine-command.log"), "x").unwrap();
        let held = hold(&root, Path::new("/x/wine")).unwrap();
        let calls = std::cell::Cell::new(0);
        let look = |entry: &Path| {
            assert!(root.join(NAME).is_file());
            assert!(matches!(state(&root), State::AtWork));
            if calls.replace(calls.get() + 1) == 0 {
                std::fs::write(root.join(".DS_Store"), "x").unwrap();
            }
            delete_entry(entry)
        };
        held.remove_folder_with(&look).unwrap();
        assert_eq!(calls.get(), 3);
        assert!(!root.exists());

        // something that comes back each time: given up, with the mark
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("again"), "x").unwrap();
        let held = hold(&root, Path::new("/x/wine")).unwrap();
        assert!(held.remove_folder_with(&|_| Ok(())).is_err());
        assert!(matches!(state(&root), State::Unfinished(_)));
    }

    /// DEF-039: such a mark was never locked, also while its install runs.
    #[test]
    fn a_mark_of_an_older_vuretro_is_unfinished_only_after_a_day() {
        let dir = tempfile::tempdir().unwrap();
        let mark = dir.path().join(NAME);
        std::fs::write(&mark, "/x/wine").unwrap();
        let now = std::time::SystemTime::now();
        let hour = Duration::from_secs(3600);
        let at = |time| {
            let file = OpenOptions::new().write(true).open(&mark).unwrap();
            file.set_modified(time).unwrap();
            drop(file);
            state(dir.path())
        };
        assert!(matches!(at(now), State::AtWork));
        assert!(matches!(at(now - 23 * hour), State::AtWork));
        assert!(matches!(at(now + hour), State::AtWork), "in the future");
        assert!(matches!(at(now + 48 * hour), State::AtWork));
        assert!(matches!(at(now - 25 * hour), State::Unfinished(_)));
        assert_eq!(wine_of(dir.path()).as_deref(), Some(Path::new("/x/wine")));
    }

    /// DEF-039: only a mark that says that it was locked is unfinished once its lock is free.
    #[test]
    fn a_mark_says_whether_it_was_locked() {
        let dir = tempfile::tempdir().unwrap();
        let mark = dir.path().join(NAME);
        drop(hold(dir.path(), Path::new("/x/wine")).unwrap());
        assert_eq!(std::fs::read_to_string(&mark).unwrap(), "/x/wine\nlocked\n");
        assert!(matches!(state(dir.path()), State::Unfinished(_)));
        for other in ["no lock", "lock", "locked by", ""] {
            std::fs::write(&mark, format!("/x/wine\n{other}\n")).unwrap();
            assert!(matches!(state(dir.path()), State::AtWork), "{other:?}");
            assert_eq!(wine_of(dir.path()).as_deref(), Some(Path::new("/x/wine")));
        }
    }

    const HOLD_IN: &str = "VURETRO_TEST_HOLD_MARK";

    /// Not a test by itself: the app of C7, in a process of its own.
    #[test]
    fn stand_in_for_an_app_that_installs() {
        let Some(root) = std::env::var_os(HOLD_IN) else {
            return;
        };
        let _held = hold(Path::new(&root), Path::new("/x/wine")).unwrap();
        std::fs::write(Path::new(&root).join("ready"), "").unwrap();
        std::thread::sleep(Duration::from_secs(60));
    }

    /// C7 (REQ-LO-10 b): the app is killed.
    #[test]
    fn an_app_that_is_killed_leaves_an_unfinished_install() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "adapters::install_mark::tests::stand_in_for_an_app_that_installs",
            ])
            .env(HOLD_IN, dir.path())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let until = std::time::Instant::now() + Duration::from_secs(30);
        while !dir.path().join("ready").exists() && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        let at_work = matches!(state(dir.path()), State::AtWork);
        app.kill().unwrap();
        app.wait().unwrap();
        assert!(at_work, "held by the other process");
        assert!(matches!(state(dir.path()), State::Unfinished(_)));
    }
}
