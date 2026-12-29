//! Where an archive is unpacked and how much room there is. Step 1 holds the free-space reading,
//! step 3a the staging folder `.arc-<job>/{marker.json, content/}` under `native/pc` and the
//! checks that make a move a rename. The lock and the start-up sweep are step 3b. Everything that
//! touches the machine is behind a trait (`FreeSpace`, `Volumes`) so that the rest is tested with
//! numbers and fakes.

use crate::archive::extract::{classify_io, Control, ExtractError, Extracted};
use std::path::{Path, PathBuf};
use vuretro_core::pcprofile::ArchiveIssue;

/// The free space of the volume that holds a path.
pub trait FreeSpace {
    /// `(free bytes, name of the volume)`, or `None` when it cannot be read.
    fn free_on(&self, path: &Path) -> Option<(u64, String)>;
}

/// One mounted volume: where it is mounted, its name, and the bytes free on it.
pub type Mount = (PathBuf, String, u64);

/// The volume that holds `path`: the one with the longest mount point that is a parent of it.
pub fn volume_of(path: &Path, mounts: &[Mount]) -> Option<(u64, String)> {
    mounts
        .iter()
        .filter(|(mount, _, _)| path.starts_with(mount))
        .max_by_key(|(mount, _, _)| mount.as_os_str().len())
        .map(|(_, name, free)| (*free, name.clone()))
}

/// `path`, or the nearest parent of it that exists.
fn nearest_existing(path: &Path) -> Option<&Path> {
    path.ancestors().find(|p| p.exists())
}

/// Windows gives a real path as `\\?\C:\x`; the list of volumes says `C:\`.
fn without_verbatim(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        let text = path.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            if !rest.starts_with("UNC\\") {
                return PathBuf::from(rest);
            }
        }
    }
    path
}

/// The free space as the operating system says it (the `disk` feature of `sysinfo`).
pub struct SysinfoFreeSpace;

impl FreeSpace for SysinfoFreeSpace {
    fn free_on(&self, path: &Path) -> Option<(u64, String)> {
        // the folder may not be made yet: the nearest one that exists is on the same volume
        let real = std::fs::canonicalize(nearest_existing(path)?).ok()?;
        let real = without_verbatim(real);
        let disks = sysinfo::Disks::new_with_refreshed_list_specifics(
            sysinfo::DiskRefreshKind::nothing().with_storage(),
        );
        let mounts: Vec<Mount> = disks
            .list()
            .iter()
            .map(|d| {
                let name = d.name().to_string_lossy().into_owned();
                let name = if name.is_empty() {
                    d.mount_point().display().to_string()
                } else {
                    name
                };
                (d.mount_point().to_path_buf(), name, d.available_space())
            })
            .collect();
        volume_of(&real, &mounts)
    }
}

/// Which volume a path is on, as an id. Behind a trait so that "different volumes" is testable.
pub trait Volumes {
    /// The device of `path`, or of the nearest parent of it that exists (a folder that is not
    /// made yet is where its parent is); `None` when it cannot be read.
    fn device(&self, path: &Path) -> Option<u64>;
}

/// The devices as the operating system says (unix `st_dev`). Windows has no staging to place
/// (`install_game` refuses there), so every path is the same device.
pub struct RealVolumes;

impl Volumes for RealVolumes {
    #[cfg(unix)]
    fn device(&self, path: &Path) -> Option<u64> {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(nearest_existing(path)?)
            .ok()
            .map(|m| m.dev())
    }

    #[cfg(not(unix))]
    fn device(&self, _path: &Path) -> Option<u64> {
        Some(0)
    }
}

/// Are `a` and `b` on one volume? When a device cannot be read the answer is no: the caller
/// never copies silently.
pub fn same_volume(v: &dyn Volumes, a: &Path, b: &Path) -> bool {
    match (v.device(a), v.device(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// Where to put the staging so that moving the game in is a rename (REQ-WIZA-57): in `pc_dir`,
/// the parent of every game folder, unless the destination is on another volume; then beside
/// the destination, and the answer says so (`true`) for the person to be told.
pub fn staging_parent(v: &dyn Volumes, pc_dir: &Path, destination: &Path) -> (PathBuf, bool) {
    if same_volume(v, pc_dir, destination) {
        return (pc_dir.to_path_buf(), false);
    }
    let beside = nearest_existing(destination).unwrap_or(pc_dir);
    (beside.to_path_buf(), true)
}

/// `marker.json`, version 1.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Marker {
    pub v: u32,
    pub job: String,
    pub started: u64,
    pub archive: String,
    pub app: String,
}

/// 16 hex characters from the clock, the process, a counter and the random keys of the std
/// hasher (no new crate).
fn new_job() -> String {
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    h.write_u128(nanos);
    h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    h.write_u32(std::process::id());
    format!("{:016x}", h.finish())
}

fn io_issue(e: &std::io::Error) -> ArchiveIssue {
    classify_io(e).issue()
}

/// One staging folder: `<parent>/.arc-<job>/{marker.json, content/}`.
#[derive(Debug)]
pub struct Staging {
    root: PathBuf,
    job: String,
    /// `<pc_dir>/.arc-<job>.ptr`, when the staging is beside another volume (11b R1).
    ptr: Option<PathBuf>,
}

impl Staging {
    /// Make the folder under `parent` (which must exist): the marker first, then `content/`.
    pub fn create(parent: &Path, archive: &Path, app: &str) -> Result<Staging, ArchiveIssue> {
        let mut last = None;
        for _ in 0..8 {
            let job = new_job();
            let root = parent.join(format!(".arc-{job}"));
            match std::fs::create_dir(&root) {
                Ok(()) => {
                    let started = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let marker = Marker {
                        v: 1,
                        job: job.clone(),
                        started,
                        archive: archive.to_string_lossy().into_owned(),
                        app: app.to_string(),
                    };
                    let made = serde_json::to_vec(&marker)
                        .map_err(std::io::Error::other)
                        .and_then(|json| std::fs::write(root.join("marker.json"), json))
                        .and_then(|()| std::fs::create_dir(root.join("content")));
                    return match made {
                        Ok(()) => Ok(Staging {
                            root,
                            job,
                            ptr: None,
                        }),
                        Err(e) => {
                            let _ = std::fs::remove_dir_all(&root);
                            Err(io_issue(&e))
                        }
                    };
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = Some(e),
                Err(e) => return Err(io_issue(&e)),
            }
        }
        Err(last.map(|e| io_issue(&e)).unwrap_or(ArchiveIssue::Io {
            detail: "no free staging name".into(),
        }))
    }

    pub fn job(&self) -> &str {
        &self.job
    }

    /// The pointer file `<pc_dir>/.arc-<job>.ptr`, when the staging is beside another volume.
    pub fn ptr(&self) -> Option<&Path> {
        self.ptr.as_deref()
    }

    /// Write `<pc_dir>/.arc-<job>.ptr` (one line: where the staging is) so that the start-up
    /// sweep, which reads only `pc_dir`, can find a staging that is beside another volume.
    pub fn attach_ptr(&mut self, pc_dir: &Path) -> std::io::Result<()> {
        let path = pc_dir.join(format!(".arc-{}.ptr", self.job));
        let root = std::path::absolute(&self.root)?;
        std::fs::write(&path, format!("{}\n", root.display()))?;
        self.ptr = Some(path);
        Ok(())
    }

    fn drop_ptr(&self) {
        if let Some(ptr) = &self.ptr {
            if let Err(e) = std::fs::remove_file(ptr) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    log::warn!("cannot remove {}: {e}", ptr.display());
                }
            }
        }
    }

    /// Delete a folder this staging `retire`d, on a thread; the pointer goes with it.
    pub fn delete_retired(&self, retired: PathBuf) -> std::thread::JoinHandle<()> {
        let ptr = self.ptr.clone();
        std::thread::spawn(move || match std::fs::remove_dir_all(&retired) {
            Ok(()) => {
                if let Some(ptr) = ptr {
                    let _ = std::fs::remove_file(ptr);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Some(ptr) = ptr {
                    let _ = std::fs::remove_file(ptr);
                }
            }
            Err(e) => log::warn!("cannot delete {}: {e}", retired.display()),
        })
    }

    /// `.arc-<job>`.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Where the archive is unpacked.
    pub fn content(&self) -> PathBuf {
        self.root.join("content")
    }

    /// Delete it now (a failure: the message waits for it). Links inside are removed, never
    /// followed.
    pub fn remove_now(&self) -> std::io::Result<()> {
        match std::fs::remove_dir_all(&self.root) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
            Ok(()) => {}
        }
        // the pointer goes last: while the folder is there, it is the way to find it
        self.drop_ptr();
        Ok(())
    }

    /// Fast cancel: one rename to `.del-<job>`, so that no `.arc-*` path is left at once.
    /// The caller deletes the returned path with `delete_retired`.
    pub fn retire(&self) -> std::io::Result<PathBuf> {
        let to = self.root.with_file_name(format!(".del-{}", self.job));
        std::fs::rename(&self.root, &to)?;
        // the pointer follows the folder to its new name, until `delete_retired` is done
        if let Some(ptr) = &self.ptr {
            let abs = std::path::absolute(&to).unwrap_or_else(|_| to.clone());
            if let Err(e) = std::fs::write(ptr, format!("{}\n", abs.display())) {
                log::warn!("cannot update {}: {e}", ptr.display());
            }
        }
        Ok(to)
    }
}

/// Delete a retired folder on its own thread.
pub fn delete_in_background(path: PathBuf) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        if let Err(e) = std::fs::remove_dir_all(&path) {
            if e.kind() != std::io::ErrorKind::NotFound {
                log::warn!("cannot delete {}: {e}", path.display());
            }
        }
    })
}

/// A move by rename and nothing else: when the two are not on one volume, or the rename says
/// so, it is `CannotMove` and nothing is copied, whatever the size.
pub fn move_dir(v: &dyn Volumes, src: &Path, dst: &Path) -> Result<(), ArchiveIssue> {
    if !same_volume(v, src, dst) {
        return Err(ArchiveIssue::CannotMove);
    }
    std::fs::rename(src, dst).map_err(|e| {
        if e.kind() == std::io::ErrorKind::CrossesDevices {
            ArchiveIssue::CannotMove
        } else {
            io_issue(&e)
        }
    })
}

/// What an unpack leaves: the staging with the files in it.
#[derive(Debug)]
pub struct Staged {
    pub staging: Staging,
    pub extracted: Extracted,
    /// The staging was put beside the destination, not in `pc_dir` (tell the person).
    pub moved_staging: bool,
}

/// Unpack `archive` into a new staging folder. A failure removes the folder at once; a cancel
/// retires it (one rename) and deletes it on a thread; a success leaves it for the caller.
pub fn run_unpack(
    pc_dir: &Path,
    destination: &Path,
    archive: &Path,
    ctl: &Control,
    vols: &dyn Volumes,
    app: &str,
) -> Result<Staged, ArchiveIssue> {
    run_unpack_with(pc_dir, destination, archive, ctl, vols, app, &|_| {})
}

/// `run_unpack`, and `on_staged` is called once with the staging, after the folder (and its
/// `.ptr`, when it is beside another volume) is made and before the first byte is unpacked: the
/// first moment the job id is known (11c point 1).
pub fn run_unpack_with(
    pc_dir: &Path,
    destination: &Path,
    archive: &Path,
    ctl: &Control,
    vols: &dyn Volumes,
    app: &str,
    on_staged: &dyn Fn(&Staging),
) -> Result<Staged, ArchiveIssue> {
    crate::unpack::precheck(archive).map_err(|e| e.issue())?;
    let (parent, moved_staging) = staging_parent(vols, pc_dir, destination);
    std::fs::create_dir_all(&parent).map_err(|e| io_issue(&e))?;
    let mut staging = Staging::create(&parent, archive, app)?;
    if moved_staging {
        if let Err(e) = staging.attach_ptr(pc_dir) {
            remove_logged(&staging);
            return Err(io_issue(&e));
        }
    }
    on_staged(&staging);
    match crate::unpack::extract_with(archive, &staging.content(), ctl) {
        Ok(extracted) => Ok(Staged {
            staging,
            extracted,
            moved_staging,
        }),
        Err(ExtractError::Cancelled) => {
            match staging.retire() {
                Ok(retired) => {
                    staging.delete_retired(retired);
                }
                Err(_) => remove_logged(&staging),
            }
            Err(ArchiveIssue::Cancelled)
        }
        Err(e) => {
            remove_logged(&staging);
            Err(e.issue())
        }
    }
}

fn remove_logged(staging: &Staging) {
    if let Err(e) = staging.remove_now() {
        log::warn!("cannot remove {}: {e}", staging.root().display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mounts() -> Vec<Mount> {
        vec![
            (PathBuf::from("/"), "Macintosh HD".into(), 100),
            (PathBuf::from("/System/Volumes/Data"), "Data".into(), 200),
            (PathBuf::from("/Volumes/Games"), "Games".into(), 300),
        ]
    }

    #[test]
    fn the_longest_mount_point_that_holds_the_path_wins() {
        let m = mounts();
        assert_eq!(
            volume_of(Path::new("/Volumes/Games/native/pc"), &m),
            Some((300, "Games".into()))
        );
        assert_eq!(
            volume_of(Path::new("/System/Volumes/Data/Users/a"), &m),
            Some((200, "Data".into()))
        );
        assert_eq!(
            volume_of(Path::new("/Users/a/data"), &m),
            Some((100, "Macintosh HD".into()))
        );
        // the order of the list does not matter
        let mut r = m.clone();
        r.reverse();
        assert_eq!(
            volume_of(Path::new("/Volumes/Games"), &r),
            Some((300, "Games".into()))
        );
    }

    #[test]
    fn a_folder_that_only_starts_with_the_same_letters_is_not_inside_the_volume() {
        assert_eq!(
            volume_of(Path::new("/Volumes/GamesBackup/x"), &mounts()),
            Some((100, "Macintosh HD".into()))
        );
    }

    #[test]
    fn no_volume_holds_it_or_there_are_none() {
        assert_eq!(volume_of(Path::new("/x"), &[]), None);
        let only = vec![(PathBuf::from("/Volumes/A"), "A".into(), 1)];
        assert_eq!(volume_of(Path::new("/Users/a"), &only), None);
        assert_eq!(volume_of(Path::new("relative/path"), &mounts()), None);
    }

    #[test]
    fn the_real_reading_finds_the_volume_of_a_folder_that_is_not_made_yet_and_is_quick() {
        let dir = tempfile::tempdir().unwrap();
        let later = dir.path().join("native").join("pc").join("game");
        let started = std::time::Instant::now();
        let got = SysinfoFreeSpace.free_on(&later);
        let took = started.elapsed();
        eprintln!("free_on took {took:?}: {got:?}");
        let (free, name) = got.expect("this machine tells the free space of its temp folder");
        assert!(free > 0, "{free}");
        assert!(!name.is_empty());
        // the budget is 100 ms; a test must not fail on a slow machine, so it only guards against
        // a call that hangs
        assert!(took < std::time::Duration::from_secs(5), "{took:?}");
    }

    // --- step 3a: the staging folder ------------------------------------------------------------

    use crate::archive::extract::Progress;
    use crate::archive::fixtures::*;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Devices by path prefix (the longest one wins), for "different volumes".
    struct FakeVolumes(Vec<(PathBuf, u64)>);

    impl Volumes for FakeVolumes {
        fn device(&self, path: &Path) -> Option<u64> {
            self.0
                .iter()
                .filter(|(p, _)| path.starts_with(p))
                .max_by_key(|(p, _)| p.as_os_str().len())
                .map(|(_, d)| *d)
        }
    }

    fn quiet(_: &Progress) {}

    /// `<tmp>/native/pc` and `<tmp>/native` listing helpers.
    fn pc_dir(root: &Path) -> PathBuf {
        let pc = root.join("native").join("pc");
        std::fs::create_dir_all(&pc).unwrap();
        pc
    }

    fn arcs(pc: &Path, prefix: &str) -> Vec<String> {
        std::fs::read_dir(pc)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(prefix))
            .collect()
    }

    #[test]
    fn the_staging_has_a_marker_and_a_content_folder_beside_the_games() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let archive = dir.path().join("Game.zip");
        std::fs::write(&archive, "x").unwrap();
        let st = Staging::create(&pc, &archive, "9.9.9").unwrap();
        let name = st
            .root()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let job = name.strip_prefix(".arc-").expect("the name is .arc-<job>");
        assert_eq!(job.len(), 16);
        assert!(
            job.bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "{job}"
        );
        assert_eq!(st.job(), job);
        assert!(st.content().is_dir());
        assert_eq!(st.content(), st.root().join("content"));
        let marker: Marker =
            serde_json::from_slice(&std::fs::read(st.root().join("marker.json")).unwrap()).unwrap();
        assert_eq!(marker.v, 1);
        assert_eq!(marker.job, job);
        assert_eq!(marker.archive, archive.to_string_lossy());
        assert_eq!(marker.app, "9.9.9");
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert!(
            marker.started <= now && now - marker.started < 60,
            "{}",
            marker.started
        );
        // the marker is a file beside content/, so an archive cannot collide with it
        assert!(st.root().join("marker.json").is_file());
    }

    #[test]
    fn the_job_ids_are_not_repeated() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let mut seen = std::collections::HashSet::new();
        for _ in 0..200 {
            let st = Staging::create(&pc, Path::new("a.zip"), "1").unwrap();
            assert!(seen.insert(st.job().to_string()));
        }
    }

    #[test]
    fn the_staging_is_beside_the_games_on_the_same_volume() {
        // REQ-WIZA-40: the parent of the staging is the parent of a game's folder, and the device
        // ids are the same
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let game = pc.join("blazblue");
        let st = Staging::create(&pc, Path::new("a.zip"), "1").unwrap();
        assert_eq!(st.root().parent(), game.parent());
        assert!(
            same_volume(&RealVolumes, st.root(), &game),
            "a game folder that is not made yet"
        );
        let (parent, moved) = staging_parent(&RealVolumes, &pc, &game);
        assert_eq!((parent.as_path(), moved), (pc.as_path(), false));
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(
                std::fs::metadata(st.root()).unwrap().dev(),
                std::fs::metadata(&pc).unwrap().dev()
            );
        }
    }

    #[test]
    fn different_devices_are_not_one_volume_and_an_unreadable_one_is_not_either() {
        let v = FakeVolumes(vec![
            (PathBuf::from("/data"), 1),
            (PathBuf::from("/data/mounted"), 2),
        ]);
        assert!(same_volume(
            &v,
            Path::new("/data/native/pc"),
            Path::new("/data/native/pc/x/y")
        ));
        assert!(!same_volume(
            &v,
            Path::new("/data/native/pc"),
            Path::new("/data/mounted/pc")
        ));
        assert!(
            !same_volume(&v, Path::new("/data/x"), Path::new("/elsewhere/y")),
            "unreadable"
        );
    }

    #[test]
    fn a_destination_on_another_volume_gets_the_staging_beside_it_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let elsewhere = dir.path().join("mounted");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let v = FakeVolumes(vec![(dir.path().to_path_buf(), 1), (elsewhere.clone(), 2)]);
        let dest = elsewhere.join("game-folder-not-made-yet");
        let (parent, moved) = staging_parent(&v, &pc, &dest);
        assert_eq!((parent, moved), (elsewhere.clone(), true));
        let (parent, moved) = staging_parent(&v, &pc, &pc.join("game"));
        assert_eq!((parent, moved), (pc, false));
    }

    #[test]
    fn a_move_across_volumes_is_refused_and_nothing_is_copied() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a/content/G");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("f.dat"), "data").unwrap();
        let other = dir.path().join("b");
        std::fs::create_dir_all(&other).unwrap();
        let dst = other.join("G");
        let v = FakeVolumes(vec![(dir.path().join("a"), 1), (other.clone(), 2)]);
        assert_eq!(move_dir(&v, &src, &dst), Err(ArchiveIssue::CannotMove));
        assert!(!dst.exists(), "no copy of any size was made");
        assert_eq!(
            std::fs::read(src.join("f.dat")).unwrap(),
            b"data",
            "the source is untouched"
        );
        // one volume: a rename
        let v = FakeVolumes(vec![(dir.path().to_path_buf(), 1)]);
        move_dir(&v, &src, &dst).unwrap();
        assert_eq!(std::fs::read(dst.join("f.dat")).unwrap(), b"data");
        assert!(!src.exists());
    }

    #[test]
    fn remove_now_leaves_nothing_and_does_not_follow_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let st = Staging::create(&pc, Path::new("a.zip"), "1").unwrap();
        std::fs::create_dir_all(st.content().join("G/deep")).unwrap();
        std::fs::write(st.content().join("G/deep/f"), "x").unwrap();
        #[cfg(unix)]
        {
            let outside = dir.path().join("outside");
            std::fs::create_dir_all(&outside).unwrap();
            std::fs::write(outside.join("keep"), "mine").unwrap();
            std::os::unix::fs::symlink(&outside, st.content().join("G/link")).unwrap();
        }
        st.remove_now().unwrap();
        assert!(arcs(&pc, ".arc-").is_empty());
        #[cfg(unix)]
        assert_eq!(
            std::fs::read(dir.path().join("outside/keep")).unwrap(),
            b"mine"
        );
        // a second call is not an error (idempotent)
        st.remove_now().unwrap();
    }

    #[test]
    fn retire_leaves_no_arc_path_at_once_and_the_thread_removes_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let st = Staging::create(&pc, Path::new("a.zip"), "1").unwrap();
        std::fs::write(st.content().join("f"), "x").unwrap();
        let retired = st.retire().unwrap();
        assert!(arcs(&pc, ".arc-").is_empty());
        assert_eq!(
            retired.file_name().unwrap().to_string_lossy(),
            format!(".del-{}", st.job())
        );
        assert!(retired.is_dir());
        delete_in_background(retired.clone()).join().unwrap();
        assert!(!retired.exists());
        assert!(arcs(&pc, ".").is_empty(), "{:?}", arcs(&pc, "."));
    }

    fn app_listing(root: &Path) -> Vec<String> {
        listing(&root.join("native"))
    }

    #[test]
    fn an_unpack_leaves_only_the_staging_and_the_files_in_content() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let archive = dir.path().join("Game.zip");
        zip_with(&archive, &[("G/BBCF.exe", "exe"), ("G/data/a.pac", "pac")]);
        let before = app_listing(dir.path());
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let staged = run_unpack(&pc, &pc.join("game"), &archive, &ctl, &RealVolumes, "1").unwrap();
        assert!(!staged.moved_staging);
        assert_eq!(staged.extracted.files, 2);
        let content = staged.staging.content();
        assert_eq!(tree(&content).len(), 2);
        let after: Vec<String> = app_listing(dir.path())
            .into_iter()
            .filter(|p| !before.contains(p))
            .collect();
        let root = staged.staging.root().to_string_lossy().into_owned();
        assert!(
            after.iter().all(|p| p.starts_with(&root)),
            "only staging paths are new: {after:?}"
        );
        assert_eq!(arcs(&pc, ".arc-").len(), 1);
        staged.staging.remove_now().unwrap();
        assert_eq!(app_listing(dir.path()), before);
    }

    #[test]
    fn every_failure_leaves_the_listing_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        std::fs::create_dir_all(pc.join("existing-game")).unwrap();
        std::fs::write(pc.join("existing-game/f"), "keep").unwrap();
        let data: &[u8] = b"x";
        let mut cases: Vec<(&str, PathBuf, Option<u64>)> = Vec::new();
        let p = dir.path().join("lie.zip");
        lying_zip(&p, "G/big.dat", 4 << 20, 100);
        cases.push(("larger", p, Some(100)));
        let p = dir.path().join("enc.zip");
        raw_zip_flags(&p, &[("G/a", 0, data.to_vec(), data)], 1);
        cases.push(("protected", p, None));
        let p = dir.path().join("evil.zip");
        raw_zip(
            &p,
            &[
                ("G/a", 0, data.to_vec(), data),
                ("../evil", 0, data.to_vec(), data),
            ],
        );
        cases.push(("unsafe", p, None));
        let p = dir.path().join("bad.zip");
        std::fs::write(&p, "not a zip").unwrap();
        cases.push(("corrupt", p, None));
        let p = dir.path().join("a.part1.rar");
        std::fs::write(&p, "x").unwrap();
        cases.push(("split", p, None));
        let p = dir.path().join("cut.zip");
        let frame = zstd_frame(b"hello zstd");
        raw_zip(&p, &[("G/b.pac", 93, frame[..8].to_vec(), b"hello zstd")]);
        cases.push(("cut zstd", p, None));
        for (what, archive, total) in cases {
            let before = app_listing(dir.path());
            let kept = size_and_mtime(&archive);
            let cancel = AtomicBool::new(false);
            let mut ctl = Control::new(&cancel, &quiet);
            ctl.declared_total = total;
            ctl.margin = 0;
            let got = run_unpack(&pc, &pc.join("game"), &archive, &ctl, &RealVolumes, "1");
            assert!(got.is_err(), "{what}");
            assert_eq!(app_listing(dir.path()), before, "{what}");
            assert_eq!(
                size_and_mtime(&archive),
                kept,
                "{what}: the archive is untouched"
            );
        }
        // and the issue is the typed one
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let enc = dir.path().join("enc.zip");
        assert_eq!(
            run_unpack(&pc, &pc.join("game"), &enc, &ctl, &RealVolumes, "1").unwrap_err(),
            ArchiveIssue::Protected {
                format: "zip".into()
            }
        );
    }

    #[test]
    fn a_cancel_returns_fast_leaves_no_arc_path_and_the_library_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        std::fs::create_dir_all(pc.join("existing-game")).unwrap();
        let archive = dir.path().join("many.zip");
        many_zip(&archive, 2000);
        let seven = dir.path().join("many.7z");
        many_seven(&seven, 2000);
        for a in [&archive, &seven] {
            let before = app_listing(dir.path());
            let kept = size_and_mtime(a);
            let cancel = AtomicBool::new(false);
            let press = |p: &Progress| {
                if p.files_done >= 100 {
                    cancel.store(true, Ordering::SeqCst);
                }
            };
            let mut ctl = Control::new(&cancel, &press);
            ctl.report.min_gap = std::time::Duration::ZERO;
            let started = std::time::Instant::now();
            let got = run_unpack(&pc, &pc.join("game"), a, &ctl, &RealVolumes, "1");
            assert_eq!(got.unwrap_err(), ArchiveIssue::Cancelled, "{a:?}");
            eprintln!(
                "{a:?}: cancel after 100 of 2000 files returned in {:?}",
                started.elapsed()
            );
            assert!(
                started.elapsed() < std::time::Duration::from_secs(5),
                "{:?}",
                started.elapsed()
            );
            assert!(arcs(&pc, ".arc-").is_empty(), "{a:?}: no .arc- path");
            // the delete runs on a thread: wait for it, then the listing is the one before
            let t = std::time::Instant::now();
            while arcs(&pc, ".del-").len() + arcs(&pc, ".arc-").len() > 0
                && t.elapsed() < std::time::Duration::from_secs(10)
            {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            assert_eq!(app_listing(dir.path()), before, "{a:?}");
            assert_eq!(size_and_mtime(a), kept);
        }
    }

    #[test]
    fn a_staging_that_had_to_move_is_reported_and_used() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let elsewhere = dir.path().join("mounted");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let v = FakeVolumes(vec![(dir.path().to_path_buf(), 1), (elsewhere.clone(), 2)]);
        let archive = dir.path().join("a.zip");
        zip_with(&archive, &[("G/a", "x")]);
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let staged = run_unpack(&pc, &elsewhere.join("game"), &archive, &ctl, &v, "1").unwrap();
        assert!(staged.moved_staging);
        assert_eq!(staged.staging.root().parent(), Some(elsewhere.as_path()));
        // no staging folder in pc_dir; only the pointer file (11b R1) names it
        assert!(arcs(&pc, ".arc-").iter().all(|n| n.ends_with(".ptr")));
    }

    #[test]
    fn nothing_is_made_when_the_staging_cannot_be() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("no-such-parent").join("deeper");
        let err = Staging::create(&missing, Path::new("a.zip"), "1").unwrap_err();
        assert!(matches!(err, ArchiveIssue::Io { .. }), "{err:?}");
        let _: HashMap<(), ()> = HashMap::new();
    }

    // --- step 3b: the pointer file and the on_staged hook ------------------------------------------

    fn ptr_files(pc: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(pc)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "ptr"))
            .collect()
    }

    /// `pc`, a folder on "another volume" and the fake devices that say so.
    fn beside_another_volume(dir: &Path) -> (PathBuf, PathBuf, FakeVolumes) {
        let pc = pc_dir(dir);
        let elsewhere = dir.join("mounted");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let v = FakeVolumes(vec![(dir.to_path_buf(), 1), (elsewhere.clone(), 2)]);
        (pc, elsewhere, v)
    }

    #[test]
    fn on_staged_is_called_once_before_the_first_byte_with_the_job_id() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let archive = dir.path().join("a.zip");
        zip_with(&archive, &[("G/a", "x"), ("G/b", "y")]);
        let order = std::sync::Mutex::new(Vec::<String>::new());
        let cancel = AtomicBool::new(false);
        let report = |p: &Progress| {
            order
                .lock()
                .unwrap()
                .push(format!("progress {}", p.files_done))
        };
        let mut ctl = Control::new(&cancel, &report);
        ctl.report.min_gap = std::time::Duration::ZERO;
        let hook = |st: &Staging| {
            let content: Vec<_> = std::fs::read_dir(st.content()).unwrap().collect();
            assert!(content.is_empty(), "nothing is unpacked yet");
            assert!(st.root().join("marker.json").is_file());
            order.lock().unwrap().push(format!("staged {}", st.job()));
        };
        let staged = run_unpack_with(
            &pc,
            &pc.join("game"),
            &archive,
            &ctl,
            &RealVolumes,
            "1",
            &hook,
        )
        .unwrap();
        let order = order.lock().unwrap();
        assert_eq!(order[0], format!("staged {}", staged.staging.job()));
        assert_eq!(order.iter().filter(|l| l.starts_with("staged")).count(), 1);
        assert!(order.len() > 1, "{order:?}");
    }

    #[test]
    fn on_staged_is_not_called_when_there_is_no_staging() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let bad = dir.path().join("bad.zip");
        std::fs::write(&bad, "not an archive at all").unwrap();
        let split = dir.path().join("a.part1.rar");
        std::fs::write(&split, "x").unwrap();
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let called = std::sync::atomic::AtomicU32::new(0);
        let hook = |_: &Staging| {
            called.fetch_add(1, Ordering::SeqCst);
        };
        let got = run_unpack_with(&pc, &pc.join("g"), &split, &ctl, &RealVolumes, "1", &hook);
        assert!(got.is_err());
        assert_eq!(called.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_staging_in_pc_dir_has_no_pointer() {
        let dir = tempfile::tempdir().unwrap();
        let pc = pc_dir(dir.path());
        let archive = dir.path().join("a.zip");
        zip_with(&archive, &[("G/a", "x")]);
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let staged = run_unpack(&pc, &pc.join("game"), &archive, &ctl, &RealVolumes, "1").unwrap();
        assert!(staged.staging.ptr().is_none());
        assert!(ptr_files(&pc).is_empty());
    }

    #[test]
    fn a_staging_beside_another_volume_gets_a_pointer_before_extraction_and_loses_it_at_the_end() {
        let dir = tempfile::tempdir().unwrap();
        let (pc, elsewhere, v) = beside_another_volume(dir.path());
        let archive = dir.path().join("a.zip");
        zip_with(&archive, &[("G/a", "x")]);
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let seen = std::sync::Mutex::new(None);
        let hook = |st: &Staging| {
            let p = st
                .ptr()
                .expect("the pointer is made before the hook")
                .to_path_buf();
            let text = std::fs::read_to_string(&p).unwrap();
            *seen.lock().unwrap() = Some((p, text.trim_end().to_string(), st.root().to_path_buf()));
        };
        let staged =
            run_unpack_with(&pc, &elsewhere.join("game"), &archive, &ctl, &v, "1", &hook).unwrap();
        assert!(staged.moved_staging);
        let (p, text, root) = seen.lock().unwrap().take().unwrap();
        assert_eq!(p, pc.join(format!(".arc-{}.ptr", staged.staging.job())));
        assert_eq!(text, root.to_string_lossy());
        assert_eq!(staged.staging.ptr(), Some(p.as_path()));
        assert!(p.is_file());
        // the normal end of the job: the staging is removed (install moved the game, or discard)
        staged.staging.remove_now().unwrap();
        assert!(!root.exists());
        assert!(
            ptr_files(&pc).is_empty(),
            "the pointer goes with the folder"
        );
    }

    #[test]
    fn a_failure_beside_another_volume_leaves_no_staging_and_no_pointer() {
        let dir = tempfile::tempdir().unwrap();
        let (pc, elsewhere, v) = beside_another_volume(dir.path());
        let enc = dir.path().join("enc.zip");
        raw_zip_flags(&enc, &[("G/a", 0, b"x".to_vec(), b"x")], 1);
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let got = run_unpack(&pc, &elsewhere.join("game"), &enc, &ctl, &v, "1");
        assert!(got.is_err());
        assert!(ptr_files(&pc).is_empty());
        assert!(arcs(&elsewhere, ".arc-").is_empty());
        assert!(arcs(&pc, ".arc-").is_empty());
    }

    #[test]
    fn a_cancel_beside_another_volume_leaves_nothing_after_the_background_delete() {
        let dir = tempfile::tempdir().unwrap();
        let (pc, elsewhere, v) = beside_another_volume(dir.path());
        let archive = dir.path().join("many.zip");
        many_zip(&archive, 500);
        let cancel = AtomicBool::new(false);
        let press = |p: &Progress| {
            if p.files_done >= 20 {
                cancel.store(true, Ordering::SeqCst);
            }
        };
        let mut ctl = Control::new(&cancel, &press);
        ctl.report.min_gap = std::time::Duration::ZERO;
        let got = run_unpack(&pc, &elsewhere.join("game"), &archive, &ctl, &v, "1");
        assert_eq!(got.unwrap_err(), ArchiveIssue::Cancelled);
        let t = std::time::Instant::now();
        while (!ptr_files(&pc).is_empty()
            || !arcs(&elsewhere, ".arc-").is_empty()
            || !arcs(&elsewhere, ".del-").is_empty())
            && t.elapsed() < std::time::Duration::from_secs(10)
        {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(ptr_files(&pc).is_empty(), "{:?}", ptr_files(&pc));
        assert!(arcs(&elsewhere, ".arc-").is_empty());
        assert!(arcs(&elsewhere, ".del-").is_empty());
    }

    #[test]
    fn a_retired_staging_beside_another_volume_is_pointed_at_by_its_new_name_until_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let (pc, elsewhere, v) = beside_another_volume(dir.path());
        let archive = dir.path().join("a.zip");
        zip_with(&archive, &[("G/a", "x")]);
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let staged = run_unpack(&pc, &elsewhere.join("game"), &archive, &ctl, &v, "1").unwrap();
        let p = staged.staging.ptr().unwrap().to_path_buf();
        let retired = staged.staging.retire().unwrap();
        // if the app died now, the sweep must still find the folder through the pointer
        assert_eq!(
            std::fs::read_to_string(&p).unwrap().trim_end(),
            retired.to_string_lossy()
        );
        staged
            .staging
            .delete_retired(retired.clone())
            .join()
            .unwrap();
        assert!(!retired.exists());
        assert!(!p.exists());
    }

    #[test]
    fn a_pointer_that_cannot_be_written_stops_the_unpack_and_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let (pc, elsewhere, v) = beside_another_volume(dir.path());
        let archive = dir.path().join("a.zip");
        zip_with(&archive, &[("G/a", "x")]);
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        // the pointer goes into `pc`: make it read-only
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&pc, std::fs::Permissions::from_mode(0o555)).unwrap();
            let got = run_unpack(&pc, &elsewhere.join("game"), &archive, &ctl, &v, "1");
            std::fs::set_permissions(&pc, std::fs::Permissions::from_mode(0o755)).unwrap();
            if std::fs::write(pc.join("probe"), "x").is_ok() {
                return; // running as a user that ignores permissions
            }
            assert!(matches!(got, Err(ArchiveIssue::Io { .. })), "{got:?}");
            assert!(
                arcs(&elsewhere, ".arc-").is_empty(),
                "the staging is removed"
            );
        }
    }
}
