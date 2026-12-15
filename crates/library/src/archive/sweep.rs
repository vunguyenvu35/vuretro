//! Step 3b: the lock that says "this app is alive" and the start-up sweep of what a dead app left
//! (REQ-WIZA-43, ADR-004 C1, tech design 3.4 and 11b R1). Nothing here is shown to the person:
//! the only output is one log line, and only when something was removed.

use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};

/// The lock file, a direct child of `native/pc`.
pub const LOCK_FILE: &str = ".staging.lock";

/// The lock of the staging folder, held for the life of the process: the operating system gives
/// it back when the process dies, so "the app that made the folder is gone" is exact.
#[derive(Debug)]
pub struct StagingLock {
    _file: std::fs::File,
}

/// The answer of `take_lock`.
#[derive(Debug)]
pub enum Locked {
    Held(StagingLock),
    /// Another app instance holds it: do not sweep, do not stage.
    Contended,
}

/// Open (make if needed) `<pc_dir>/.staging.lock` and try to take it. A lock file left by a
/// crash is not a lock: only a live holder blocks.
pub fn take_lock(pc_dir: &Path) -> std::io::Result<Locked> {
    std::fs::create_dir_all(pc_dir)?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(pc_dir.join(LOCK_FILE))?;
    // The descriptor is close-on-exec (std opens every file so), so a started program never keeps
    // the lock. But between fork and exec a child holds a copy for an instant, so another thread
    // starting a game or an installer can make a free lock look taken: look again for a short
    // while before saying that a live app holds it.
    for attempt in 0..=LOCK_RETRIES {
        match file.try_lock() {
            Ok(()) => return Ok(Locked::Held(StagingLock { _file: file })),
            Err(std::fs::TryLockError::WouldBlock) if attempt < LOCK_RETRIES => {
                std::thread::sleep(LOCK_RETRY_WAIT)
            }
            Err(std::fs::TryLockError::WouldBlock) => return Ok(Locked::Contended),
            Err(std::fs::TryLockError::Error(e)) => return Err(e),
        }
    }
    Ok(Locked::Contended)
}

const LOCK_RETRIES: u32 = 20;
const LOCK_RETRY_WAIT: std::time::Duration = std::time::Duration::from_millis(10);

/// What a sweep did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Swept {
    /// Folders removed.
    pub removed: u32,
    /// Sum of the lengths of the files that were in them.
    pub bytes: u64,
    /// Names (and why) of what looked like ours but did not validate, and was left.
    pub left: Vec<String>,
}

/// The one log line of a sweep that removed something.
pub fn removed_line(bytes: u64) -> String {
    format!(
        "Removed {:.1} GB of half-unpacked files",
        bytes as f64 / 1e9
    )
}

fn is_job(text: &str) -> bool {
    text.len() == 16 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// What a direct child of `native/pc` is, by its name alone.
enum Kind<'a> {
    Arc(&'a str),
    Del,
    Iso,
    Ptr(&'a str),
    Other,
}

fn kind_of(name: &str) -> Kind<'_> {
    if let Some(rest) = name.strip_prefix(".arc-") {
        if is_job(rest) {
            return Kind::Arc(rest);
        }
        if let Some(job) = rest.strip_suffix(".ptr") {
            if is_job(job) {
                return Kind::Ptr(job);
            }
        }
    } else if let Some(rest) = name.strip_prefix(".del-") {
        if is_job(rest) {
            return Kind::Del;
        }
    } else if let Some(rest) = name.strip_prefix(".iso-") {
        if !rest.is_empty() {
            return Kind::Iso;
        }
    }
    Kind::Other
}

/// The marker of the folder parses, is version 1 and names `job`.
fn marker_is(dir: &Path, job: &str) -> bool {
    let path = dir.join("marker.json");
    let Ok(meta) = std::fs::symlink_metadata(&path) else {
        return false;
    };
    if !meta.file_type().is_file() || meta.len() > 64 * 1024 {
        return false;
    }
    std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice::<crate::archive::staging::Marker>(&b).ok())
        .is_some_and(|m| m.v == 1 && m.job == job)
}

fn is_empty_dir(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|mut it| it.next().is_none())
}

/// Sum of the lengths of the files below `dir`; links are neither followed nor counted.
fn size_of(dir: &Path) -> u64 {
    walkdir::WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

/// Remove a folder that was validated; the freed size is the answer.
fn remove(dir: &Path) -> Option<u64> {
    let bytes = size_of(dir);
    match std::fs::remove_dir_all(dir) {
        Ok(()) => Some(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(bytes),
        Err(e) => {
            log::warn!("cannot remove {}: {e}", dir.display());
            None
        }
    }
}

enum Pointed {
    /// The folder was removed (the pointer goes next).
    Removed(u64),
    /// Nothing to remove (the target is gone): the pointer goes.
    Gone,
    /// Does not validate: everything stays.
    Left(String),
}

/// Rule 6: the target of `.arc-<job>.ptr`.
fn follow_ptr(ptr: &Path, job: &str) -> Pointed {
    let Ok(meta) = std::fs::symlink_metadata(ptr) else {
        return Pointed::Gone;
    };
    if !meta.file_type().is_file() || meta.len() > 4096 {
        return Pointed::Left("not a small file".into());
    }
    let Ok(text) = std::fs::read_to_string(ptr) else {
        return Pointed::Left("not text".into());
    };
    let text = text.trim_end_matches(['\n', '\r']);
    let target = Path::new(text);
    if text.is_empty() || !target.is_absolute() {
        return Pointed::Left("not an absolute path".into());
    }
    match std::fs::symlink_metadata(target) {
        Ok(m) if m.file_type().is_dir() => {}
        Ok(_) => return Pointed::Left("the target is not a real folder".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // a volume that is not mounted is not a folder that is gone
            return match target.parent() {
                Some(parent) if parent.is_dir() => Pointed::Gone,
                _ => Pointed::Left("its volume is not there".into()),
            };
        }
        Err(e) => return Pointed::Left(format!("cannot read the target: {e}")),
    }
    let name = target.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name != format!(".arc-{job}") && name != format!(".del-{job}") {
        return Pointed::Left("the target has another name".into());
    }
    if !(marker_is(target, job) || is_empty_dir(target)) {
        return Pointed::Left("the target has no marker of this job".into());
    }
    match remove(target) {
        Some(bytes) => Pointed::Removed(bytes),
        None => Pointed::Left("cannot remove the target".into()),
    }
}

/// Remove what a dead app left under `pc_dir` (rules 1 to 6 of the design). The lock is a
/// parameter: it proves that no live app owns what is removed.
pub fn sweep(pc_dir: &Path, _lock: &StagingLock) -> Swept {
    let mut out = Swept::default();
    let Ok(entries) = std::fs::read_dir(pc_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let path = entry.path();
        let kind = kind_of(&name);
        if matches!(kind, Kind::Other) {
            continue;
        }
        // rule 1: nothing is followed; a link with our name is ignored
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        let ft = meta.file_type();
        if ft.is_symlink() {
            out.left.push(format!("{name}: a link"));
            continue;
        }
        let is_ptr = matches!(kind, Kind::Ptr(_));
        if is_ptr != ft.is_file() || (!is_ptr && !ft.is_dir()) {
            out.left
                .push(format!("{name}: not the kind of entry it should be"));
            continue;
        }
        let removed = match kind {
            Kind::Arc(job) => {
                if marker_is(&path, job) || is_empty_dir(&path) {
                    remove(&path)
                } else {
                    out.left.push(format!("{name}: no marker of its own"));
                    None
                }
            }
            Kind::Del | Kind::Iso => remove(&path),
            Kind::Ptr(job) => match follow_ptr(&path, job) {
                Pointed::Removed(bytes) => {
                    let _ = std::fs::remove_file(&path);
                    Some(bytes)
                }
                Pointed::Gone => {
                    let _ = std::fs::remove_file(&path);
                    None
                }
                Pointed::Left(why) => {
                    out.left.push(format!("{name}: {why}"));
                    None
                }
            },
            Kind::Other => None,
        };
        if let Some(bytes) = removed {
            out.removed += 1;
            out.bytes += bytes;
        }
    }
    if out.removed > 0 {
        log::info!("{}", removed_line(out.bytes));
    }
    for line in &out.left {
        log::warn!("start-up cleanup left {line}");
    }
    out
}

/// Held while the sweep runs; an unpack waits for it, so the sweep never meets a staging that
/// this very process just made.
#[derive(Clone, Default)]
pub struct Gate {
    inner: Arc<(Mutex<bool>, Condvar)>,
}

/// Dropping it opens the gate.
pub struct Hold {
    gate: Gate,
}

impl Drop for Hold {
    fn drop(&mut self) {
        let (closed, cv) = &*self.gate.inner;
        *closed.lock().unwrap_or_else(|e| e.into_inner()) = false;
        cv.notify_all();
    }
}

impl Gate {
    pub fn new() -> Gate {
        Gate::default()
    }

    /// Close the gate until the returned value is dropped.
    pub fn hold(&self) -> Hold {
        *self.inner.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
        Hold { gate: self.clone() }
    }

    /// Return when the gate is open.
    pub fn wait(&self) {
        let (closed, cv) = &*self.inner;
        let mut guard = closed.lock().unwrap_or_else(|e| e.into_inner());
        while *guard {
            guard = cv.wait(guard).unwrap_or_else(|e| e.into_inner());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::staging::Marker;
    use std::path::PathBuf;

    const JOB: &str = "0123456789abcdef";
    const JOB2: &str = "fedcba9876543210";

    fn pc(root: &Path) -> PathBuf {
        let pc = root.join("native").join("pc");
        std::fs::create_dir_all(&pc).unwrap();
        pc
    }

    fn lock(pc: &Path) -> StagingLock {
        match take_lock(pc).unwrap() {
            Locked::Held(l) => l,
            Locked::Contended => panic!("nobody else holds it"),
        }
    }

    fn marker(job: &str, v: u32) -> Vec<u8> {
        serde_json::to_vec(&Marker {
            v,
            job: job.into(),
            started: 1,
            archive: "/nowhere/Game.zip".into(),
            app: "1".into(),
        })
        .unwrap()
    }

    /// A staging folder as `Staging::create` and an unpack make it: marker, content, `bytes` of data.
    fn staging(at: &Path, name: &str, job: &str, bytes: usize) -> PathBuf {
        let dir = at.join(name);
        std::fs::create_dir_all(dir.join("content/sub")).unwrap();
        std::fs::write(dir.join("marker.json"), marker(job, 1)).unwrap();
        std::fs::write(dir.join("content/sub/data.bin"), vec![7u8; bytes]).unwrap();
        dir
    }

    fn names(pc: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(pc)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n != LOCK_FILE)
            .collect();
        v.sort();
        v
    }

    // --- the lock ------------------------------------------------------------------------------

    #[test]
    fn a_second_handle_cannot_take_the_lock_while_the_first_lives() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let first = take_lock(&pc).unwrap();
        assert!(matches!(first, Locked::Held(_)));
        assert!(matches!(take_lock(&pc).unwrap(), Locked::Contended));
        assert!(pc.join(LOCK_FILE).is_file());
        drop(first);
        assert!(matches!(take_lock(&pc).unwrap(), Locked::Held(_)));
    }

    #[test]
    fn a_process_started_beside_the_lock_does_not_make_it_look_taken() {
        // between fork and exec a child holds a copy of every descriptor, so another thread
        // starting a program (a game, an installer, another test) can hold a released lock for
        // an instant: the lock must still be won
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let spawner = {
            let stop = stop.clone();
            std::thread::spawn(move || {
                while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                    let _ = std::process::Command::new("true").status();
                }
            })
        };
        for _ in 0..300 {
            let first = take_lock(&pc).unwrap();
            assert!(matches!(first, Locked::Held(_)));
            drop(first);
            assert!(
                matches!(take_lock(&pc).unwrap(), Locked::Held(_)),
                "a released lock looked taken"
            );
        }
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        spawner.join().unwrap();
    }

    #[test]
    fn a_lock_file_left_by_a_crash_does_not_block() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        std::fs::write(pc.join(LOCK_FILE), "pid 4242").unwrap();
        assert!(matches!(take_lock(&pc).unwrap(), Locked::Held(_)));
    }

    #[test]
    fn the_lock_makes_the_folder_when_it_is_not_there_yet() {
        let dir = tempfile::tempdir().unwrap();
        let pc = dir.path().join("native").join("pc");
        assert!(matches!(take_lock(&pc).unwrap(), Locked::Held(_)));
        assert!(pc.join(LOCK_FILE).is_file());
    }

    // --- rule 2: .arc-<job> ----------------------------------------------------------------------

    #[test]
    fn an_arc_folder_with_its_own_marker_is_removed_and_counted() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        staging(&pc, &format!(".arc-{JOB}"), JOB, 1000);
        let kept = pc.join("mygame");
        std::fs::create_dir_all(&kept).unwrap();
        std::fs::write(kept.join("g.exe"), "x").unwrap();
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 1);
        assert!(
            swept.bytes >= 1000 && swept.bytes < 1000 + 4096,
            "{swept:?}"
        );
        assert!(swept.left.is_empty());
        assert_eq!(names(&pc), ["mygame"]);
        assert!(kept.join("g.exe").is_file());
    }

    #[test]
    fn an_empty_arc_folder_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        std::fs::create_dir(pc.join(format!(".arc-{JOB}"))).unwrap();
        assert_eq!(sweep(&pc, &lock).removed, 1);
        assert!(names(&pc).is_empty());
    }

    #[test]
    fn an_arc_folder_that_does_not_validate_is_left_and_named() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        // marker of another job
        staging(&pc, &format!(".arc-{JOB}"), JOB2, 10);
        // marker of another version
        let v2 = staging(&pc, &format!(".arc-{JOB2}"), JOB2, 10);
        std::fs::write(v2.join("marker.json"), marker(JOB2, 2)).unwrap();
        // marker that is not json
        let bad = pc.join(".arc-aaaaaaaaaaaaaaaa");
        std::fs::create_dir_all(bad.join("content")).unwrap();
        std::fs::write(bad.join("marker.json"), "{ not json").unwrap();
        // files but no marker
        let nomarker = pc.join(".arc-bbbbbbbbbbbbbbbb");
        std::fs::create_dir_all(&nomarker).unwrap();
        std::fs::write(nomarker.join("precious.txt"), "mine").unwrap();
        // the marker is a folder
        let odd = pc.join(".arc-cccccccccccccccc");
        std::fs::create_dir_all(odd.join("marker.json")).unwrap();
        let before = names(&pc);
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 0);
        assert_eq!(swept.bytes, 0);
        assert_eq!(swept.left.len(), 5, "{:?}", swept.left);
        assert_eq!(names(&pc), before);
        assert!(nomarker.join("precious.txt").is_file());
    }

    #[test]
    fn names_that_are_not_the_strict_pattern_are_never_touched() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        for name in [
            ".arc-xyz",
            ".arc-0123456789abcde",   // 15
            ".arc-0123456789abcdef0", // 17
            ".arc-0123456789ABCDEF",  // upper case
            ".arc-0123456789abcdeg",
            ".arc-",
            "arc-0123456789abcdef",
            ".del-xyz",
            ".del-0123456789abcdeF",
            "mygame",
            ".hidden",
        ] {
            let d = pc.join(name);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("f"), "x").unwrap();
        }
        let before = names(&pc);
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 0, "{swept:?}");
        assert_eq!(names(&pc), before);
    }

    #[test]
    fn only_direct_children_are_considered() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let game = pc.join("mygame");
        std::fs::create_dir_all(&game).unwrap();
        let inner = staging(&game, &format!(".arc-{JOB}"), JOB, 10);
        std::fs::create_dir_all(game.join(".iso-x")).unwrap();
        assert_eq!(sweep(&pc, &lock).removed, 0);
        assert!(inner.is_dir());
        assert!(game.join(".iso-x").is_dir());
    }

    #[test]
    fn a_file_with_a_staging_name_is_not_a_folder_and_stays() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        std::fs::write(pc.join(format!(".arc-{JOB}")), "file").unwrap();
        std::fs::write(pc.join(format!(".del-{JOB}")), "file").unwrap();
        std::fs::write(pc.join(".iso-x"), "file").unwrap();
        assert_eq!(sweep(&pc, &lock).removed, 0);
        assert_eq!(names(&pc).len(), 3);
    }

    // --- rule 3: .iso-* and .del-<job> -------------------------------------------------------------

    #[test]
    fn iso_and_del_folders_are_removed_without_a_marker() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let iso = pc.join(".iso-some-game");
        std::fs::create_dir_all(iso.join("deep")).unwrap();
        std::fs::write(iso.join("deep/a.bin"), vec![1u8; 500]).unwrap();
        let del = pc.join(format!(".del-{JOB}"));
        std::fs::create_dir_all(&del).unwrap();
        std::fs::write(del.join("b.bin"), vec![1u8; 300]).unwrap();
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 2);
        assert!(swept.bytes >= 800, "{swept:?}");
        assert!(names(&pc).is_empty());
    }

    // --- rule 1 and 4: links ----------------------------------------------------------------------

    #[cfg(unix)]
    #[test]
    fn a_link_with_a_staging_name_is_ignored_and_its_target_survives() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let outside = staging(dir.path(), "outside", JOB, 50);
        std::os::unix::fs::symlink(&outside, pc.join(format!(".arc-{JOB}"))).unwrap();
        std::os::unix::fs::symlink(&outside, pc.join(format!(".del-{JOB2}"))).unwrap();
        std::os::unix::fs::symlink(&outside, pc.join(".iso-x")).unwrap();
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 0, "{swept:?}");
        assert!(outside.join("content/sub/data.bin").is_file());
        assert!(pc.join(format!(".arc-{JOB}")).symlink_metadata().is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_inside_a_staging_folder_is_unlinked_and_never_followed() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let precious = dir.path().join("precious");
        std::fs::create_dir_all(&precious).unwrap();
        std::fs::write(precious.join("keep.txt"), "keep").unwrap();
        let st = staging(&pc, &format!(".arc-{JOB}"), JOB, 10);
        std::os::unix::fs::symlink(&precious, st.join("content/link-to-dir")).unwrap();
        std::os::unix::fs::symlink(precious.join("keep.txt"), st.join("content/link-to-file"))
            .unwrap();
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 1);
        assert!(
            swept.bytes < 4096,
            "a link target is not counted: {swept:?}"
        );
        assert!(precious.join("keep.txt").is_file());
        assert!(names(&pc).is_empty());
    }

    // --- the archive and the rest of the disk ------------------------------------------------------

    #[test]
    fn the_archive_named_in_a_marker_is_never_touched() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let archive = dir.path().join("Game.zip");
        std::fs::write(&archive, "zip bytes").unwrap();
        let st = staging(&pc, &format!(".arc-{JOB}"), JOB, 10);
        let m = Marker {
            v: 1,
            job: JOB.into(),
            started: 1,
            archive: archive.to_string_lossy().into_owned(),
            app: "1".into(),
        };
        std::fs::write(st.join("marker.json"), serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(sweep(&pc, &lock).removed, 1);
        assert_eq!(std::fs::read(&archive).unwrap(), b"zip bytes");
    }

    #[test]
    fn a_missing_folder_and_an_empty_one_sweep_to_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        assert_eq!(sweep(&pc, &lock), Swept::default());
        assert_eq!(sweep(&dir.path().join("nope"), &lock), Swept::default());
        assert!(pc.join(LOCK_FILE).is_file(), "the lock file itself stays");
    }

    #[test]
    fn the_log_line_says_the_freed_size_in_gb() {
        assert_eq!(
            removed_line(17_600_000_000),
            "Removed 17.6 GB of half-unpacked files"
        );
        assert_eq!(
            removed_line(1_000_000_000),
            "Removed 1.0 GB of half-unpacked files"
        );
        // under 0.05 GB it still says something true and short
        assert_eq!(
            removed_line(2_000_000),
            "Removed 0.0 GB of half-unpacked files"
        );
    }

    // --- rule 6: the pointer file of a staging beside another volume -------------------------------

    fn ptr(pc: &Path, job: &str, content: &str) -> PathBuf {
        let p = pc.join(format!(".arc-{job}.ptr"));
        std::fs::write(&p, content).unwrap();
        p
    }

    #[test]
    fn a_pointer_to_a_valid_staging_removes_the_folder_and_then_the_pointer() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let elsewhere = dir.path().join("mounted");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let st = staging(&elsewhere, &format!(".arc-{JOB}"), JOB, 2000);
        let p = ptr(&pc, JOB, &format!("{}\n", st.display()));
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 1);
        assert!(swept.bytes >= 2000);
        assert!(!st.exists());
        assert!(!p.exists());
        assert!(elsewhere.is_dir(), "only the staging goes, not its parent");
    }

    #[test]
    fn a_pointer_may_name_the_retired_folder() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let elsewhere = dir.path().join("mounted");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let st = staging(&elsewhere, &format!(".del-{JOB}"), JOB, 10);
        let p = ptr(&pc, JOB, &st.to_string_lossy());
        assert_eq!(sweep(&pc, &lock).removed, 1);
        assert!(!st.exists() && !p.exists());
    }

    #[test]
    fn a_pointer_whose_target_is_gone_is_removed() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        std::fs::create_dir_all(dir.path().join("mounted")).unwrap();
        let gone = dir.path().join("mounted").join(format!(".arc-{JOB}"));
        let p = ptr(&pc, JOB, &gone.to_string_lossy());
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 0);
        assert!(!p.exists());
    }

    #[test]
    fn a_pointer_into_a_volume_that_is_not_mounted_is_kept_for_when_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let away = dir.path().join("not-mounted").join(format!(".arc-{JOB}"));
        let p = ptr(&pc, JOB, &away.to_string_lossy());
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 0);
        assert_eq!(swept.left.len(), 1);
        assert!(p.exists());
    }

    #[test]
    fn a_pointer_that_does_not_validate_is_left_with_its_target() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let el = dir.path().join("mounted");
        std::fs::create_dir_all(&el).unwrap();
        // target has the marker of another job
        let a = staging(&el, &format!(".arc-{JOB}"), JOB2, 10);
        ptr(&pc, JOB, &a.to_string_lossy());
        // target with a name that is not .arc-<same job>
        let b = staging(&el, "mygame", JOB2, 10);
        ptr(&pc, JOB2, &b.to_string_lossy());
        // target with files and no marker
        let c = el.join(".arc-aaaaaaaaaaaaaaaa");
        std::fs::create_dir_all(&c).unwrap();
        std::fs::write(c.join("x"), "x").unwrap();
        ptr(&pc, "aaaaaaaaaaaaaaaa", &c.to_string_lossy());
        // a relative path, an empty pointer, a huge one
        ptr(&pc, "bbbbbbbbbbbbbbbb", "mounted/.arc-bbbbbbbbbbbbbbbb");
        ptr(&pc, "cccccccccccccccc", "");
        ptr(&pc, "dddddddddddddddd", &"x".repeat(100_000));
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 0, "{swept:?}");
        assert_eq!(swept.left.len(), 6, "{:?}", swept.left);
        assert!(a.is_dir() && b.is_dir() && c.is_dir());
        assert_eq!(names(&pc).len(), 6);
    }

    #[cfg(unix)]
    #[test]
    fn a_pointer_that_is_a_link_or_names_a_link_is_left() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        let real = staging(dir.path(), "real", JOB, 10);
        // the pointer is a link to a file that holds a good path
        let good = dir.path().join("good.txt");
        let target = staging(
            &dir.path().join("mounted-a"),
            &format!(".arc-{JOB}"),
            JOB,
            10,
        );
        std::fs::write(&good, target.to_string_lossy().as_bytes()).unwrap();
        std::os::unix::fs::symlink(&good, pc.join(format!(".arc-{JOB}.ptr"))).unwrap();
        // the pointer names a link called .arc-<job2> that leads to a valid staging
        let el = dir.path().join("mounted-b");
        std::fs::create_dir_all(&el).unwrap();
        let link = el.join(format!(".arc-{JOB2}"));
        std::os::unix::fs::symlink(&real, &link).unwrap();
        ptr(&pc, JOB2, &link.to_string_lossy());
        let swept = sweep(&pc, &lock);
        assert_eq!(swept.removed, 0, "{swept:?}");
        assert!(target.is_dir() && real.is_dir());
    }

    #[test]
    fn nothing_removed_means_nothing_logged_in_the_result() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc(dir.path());
        let lock = lock(&pc);
        std::fs::create_dir_all(pc.join("mygame")).unwrap();
        let swept = sweep(&pc, &lock);
        assert_eq!((swept.removed, swept.bytes), (0, 0));
    }

    // --- the gate -----------------------------------------------------------------------------------

    #[test]
    fn an_unpack_waits_while_the_sweep_holds_the_gate() {
        let gate = Gate::new();
        gate.wait(); // open: returns at once
        let hold = gate.hold();
        let waited = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let t = {
            let (gate, waited) = (gate.clone(), waited.clone());
            std::thread::spawn(move || {
                gate.wait();
                waited.store(true, std::sync::atomic::Ordering::SeqCst);
            })
        };
        std::thread::sleep(std::time::Duration::from_millis(150));
        assert!(
            !waited.load(std::sync::atomic::Ordering::SeqCst),
            "it went through a closed gate"
        );
        drop(hold);
        t.join().unwrap();
        assert!(waited.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[test]
    fn the_gate_opens_when_the_sweep_thread_panics() {
        let gate = Gate::new();
        let hold = gate.hold();
        let t = std::thread::spawn(move || {
            let _hold = hold;
            panic!("the sweep failed");
        });
        let _ = t.join();
        gate.wait();
    }
}
