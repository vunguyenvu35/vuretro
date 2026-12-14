//! The parts of safe, stoppable extraction that do not depend on the archive format
//! (WIZ-ARCHIVE step 3a): the one copy loop, the limits, the progress throttle, the write guard,
//! the sweep of links, and the pure decisions of the rar reader. `unpack` drives the formats.

#![allow(dead_code, unused_variables)] // red stubs: removed with the code

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use vuretro_core::archive_issue::ArchiveIssue;

/// The size of one piece of copying: the stop signal is looked at once per piece.
pub const CHUNK: usize = 1 << 20;

/// More entries than this are refused (REQ-WIZA-59).
pub const MAX_ENTRIES: u64 = 500_000;

/// What an unpack has done so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub files_done: u64,
    pub files_total: u64,
    pub bytes_done: u64,
    /// `None` when the list could not tell the sizes.
    pub bytes_total: Option<u64>,
}

/// When a report is sent (REQ-WIZA-24): not more often than `min_gap`, but at once after
/// `force_bytes` or `force_after`, and always at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportPolicy {
    pub min_gap: Duration,
    pub force_bytes: u64,
    pub force_after: Duration,
}

impl Default for ReportPolicy {
    fn default() -> Self {
        todo!()
    }
}

/// Pure: is it time to send a report? `since_last` is the time since the last one and
/// `bytes_since` the bytes written since then.
pub fn should_emit(policy: &ReportPolicy, since_last: Duration, bytes_since: u64) -> bool {
    todo!()
}

/// What the caller controls while an archive is unpacked.
pub struct Control<'a> {
    /// Looked at once per chunk (rar: once per entry).
    pub cancel: &'a AtomicBool,
    pub progress: &'a (dyn Fn(&Progress) + Sync),
    /// The sum of the sizes from the list; `None` when unknown (then there is no total limit).
    pub declared_total: Option<u64>,
    /// REQ-WIZA-33: what may be written beyond `declared_total`.
    pub margin: u64,
    pub report: ReportPolicy,
}

impl<'a> Control<'a> {
    pub fn new(cancel: &'a AtomicBool, progress: &'a (dyn Fn(&Progress) + Sync)) -> Self {
        todo!()
    }
}

/// What the unpack counted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Extracted {
    pub files: u64,
    pub bytes: u64,
    /// Link entries that were skipped (never created).
    pub links_skipped: u64,
    /// Links found in the tree afterwards and removed.
    pub links_removed: u64,
}

/// Why an unpack stopped. `Display` keeps the text the library import has always shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtractError {
    Cancelled,
    LargerThanDeclared,
    DiskFull,
    UnsafeName(String),
    NameCollision(String),
    Protected(String),
    Split,
    TooManyEntries(u64),
    UnsupportedFormat(String),
    Corrupt(String),
    Io(String),
}

impl std::fmt::Display for ExtractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl std::error::Error for ExtractError {}

impl ExtractError {
    /// The typed issue for the wizard.
    pub fn issue(&self) -> ArchiveIssue {
        todo!()
    }
}

impl From<ExtractError> for ArchiveIssue {
    fn from(e: ExtractError) -> Self {
        e.issue()
    }
}

/// A write error that says the disk is full, or any other I/O error.
pub fn classify_io(e: &std::io::Error) -> ExtractError {
    todo!()
}

/// A read error: broken data is `Corrupt`, anything else as `classify_io`.
pub fn classify_read(e: &std::io::Error) -> ExtractError {
    todo!()
}

/// The counters and the one buffer of an unpack.
pub struct Counters {
    pub files_done: u64,
    pub files_total: u64,
    pub bytes_done: u64,
    buf: Vec<u8>,
    last_emit: Instant,
    bytes_since: u64,
    dirty: bool,
}

impl Counters {
    pub fn new(files_total: u64) -> Self {
        todo!()
    }

    /// One file is complete.
    pub fn file_done(&mut self, ctl: &Control) {
        todo!()
    }

    /// Bytes that a reader (rar) wrote by itself.
    pub fn add_bytes(&mut self, n: u64, ctl: &Control) {
        todo!()
    }

    /// The last report of an unpack, always sent.
    pub fn finish(&mut self, ctl: &Control) {
        todo!()
    }
}

/// Copy `r` to `w` in 1 MiB pieces. Stops on the cancel flag, when the entry gives more than
/// `entry_declared`, when the total passes `declared_total + margin` (nothing beyond is
/// written), on a write error (`DiskFull` or `Io`), on a read error. Returns the bytes copied.
pub fn copy_limited<R: Read + ?Sized, W: Write + ?Sized>(
    r: &mut R,
    w: &mut W,
    entry_declared: Option<u64>,
    c: &mut Counters,
    ctl: &Control,
) -> Result<u64, ExtractError> {
    todo!()
}

/// The check on the number of entries (REQ-WIZA-59).
pub fn check_entry_count(n: u64) -> Result<(), ExtractError> {
    todo!()
}

/// The write guard: makes the folders of a file one by one under `root` and refuses a link or
/// a file where a folder has to be, so nothing is ever written through a link.
pub struct Guard {
    root: PathBuf,
    verified: Option<PathBuf>,
}

impl Guard {
    pub fn new(root: &Path) -> Self {
        todo!()
    }

    /// The full path of the file `rel`, with its folders made. `rel` has normal parts only.
    pub fn file_path(&mut self, rel: &Path) -> Result<PathBuf, ExtractError> {
        todo!()
    }

    /// Make the folder `rel` (and the ones above it), under the same rules.
    pub fn make_dir(&mut self, rel: &Path) -> Result<(), ExtractError> {
        todo!()
    }
}

/// Open `path` for writing, only if nothing is there (a link included): a second file of the
/// same name (on a case-insensitive disk also in other letters) is a `NameCollision`.
pub fn open_new(path: &Path, name: &str) -> Result<std::fs::File, ExtractError> {
    todo!()
}

/// Remove every link found under `dir` (not followed); how many.
pub fn sweep_links(dir: &Path) -> u64 {
    todo!()
}

/// Is the name one of a split archive (`a.part1.rar`, `a.7z.001`, `a.z01`, `a.r00`, `a.001`)?
pub fn is_split_name(name: &str) -> bool {
    todo!()
}

/// 7z: does the attribute word say a link (the unix mode in the high half, or a Windows
/// reparse point)?
pub fn is_7z_link(attr: u32) -> bool {
    todo!()
}

/// rar: does the attribute word say a unix symlink? (not verified on a real archive)
pub fn is_rar_link(attr: u32) -> bool {
    todo!()
}

pub fn map_7z_error(e: &sevenz_rust2::Error) -> ExtractError {
    todo!()
}

pub fn map_zip_error(e: &zip::result::ZipError) -> ExtractError {
    todo!()
}

/// What the rar reader knows about the next entry before it unpacks it.
#[derive(Debug, Clone)]
pub struct RarFacts {
    pub name: String,
    pub is_dir: bool,
    pub is_encrypted: bool,
    pub is_split: bool,
    pub unpacked_size: u64,
    pub file_attr: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RarAction {
    Extract,
    MakeDir,
    SkipLink,
}

/// The decision before a rar entry (the crate unpacks a whole entry in one call, so this is the
/// only place where the stop signal is looked at): cancel, unsafe name, protected, split,
/// links, and the byte limit are all decided here, from numbers.
pub fn rar_before(ctl: &Control, bytes_done: u64, f: &RarFacts) -> Result<RarAction, ExtractError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;
    use std::sync::atomic::Ordering;
    use std::sync::Mutex;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Zeros, handed out `step` bytes at a time; `on_read` runs before each read.
    struct Zeros<'a> {
        left: usize,
        step: usize,
        reads: usize,
        on_read: Option<&'a dyn Fn(usize)>,
    }

    impl<'a> Zeros<'a> {
        fn new(len: usize, step: usize) -> Self {
            Zeros {
                left: len,
                step,
                reads: 0,
                on_read: None,
            }
        }
    }

    impl Read for Zeros<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if let Some(f) = self.on_read {
                f(self.reads);
            }
            self.reads += 1;
            let n = self.left.min(self.step).min(buf.len());
            buf[..n].fill(0);
            self.left -= n;
            Ok(n)
        }
    }

    /// Counts what it is given; fails after `fail_after` bytes with the error `make` gives.
    struct Sink {
        got: usize,
        fail_after: usize,
        make: fn() -> io::Error,
    }

    impl Sink {
        fn ok() -> Self {
            Sink {
                got: 0,
                fail_after: usize::MAX,
                make: || io::Error::other("x"),
            }
        }
    }

    impl Write for Sink {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.got + buf.len() > self.fail_after {
                return Err((self.make)());
            }
            self.got += buf.len();
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn quiet(_: &Progress) {}

    // --- the throttle -------------------------------------------------------------------------

    #[test]
    fn the_policy_defaults_are_the_ones_of_the_design() {
        let p = ReportPolicy::default();
        assert_eq!(p.min_gap, ms(250));
        assert_eq!(p.force_bytes, 100_000_000);
        assert_eq!(p.force_after, Duration::from_secs(2));
    }

    #[test]
    fn a_report_is_due_after_250_ms_or_100_mb_or_2_s_and_not_before() {
        let p = ReportPolicy::default();
        // nothing written since the last report: nothing to say, until the 2 s heartbeat
        assert!(!should_emit(&p, ms(300), 0));
        assert!(should_emit(&p, ms(2000), 0));
        // not more often than 4 per second
        assert!(!should_emit(&p, ms(0), 10));
        assert!(!should_emit(&p, ms(249), 10));
        assert!(should_emit(&p, ms(250), 1));
        // 100 MB is reported at once, whatever the clock says
        assert!(!should_emit(&p, ms(10), 99_999_999));
        assert!(should_emit(&p, ms(10), 100_000_000));
    }

    #[test]
    fn a_fake_clock_makes_at_most_four_reports_in_a_second_of_steady_writing() {
        let p = ReportPolicy::default();
        let mut last = Duration::ZERO;
        let mut sent = 0;
        // a chunk every 10 ms for one second, 1 MB each: 100 MB in total
        for step in 1..=100u64 {
            let now = ms(step * 10);
            if should_emit(
                &p,
                now - last,
                1_000_000 * (now - last).as_millis() as u64 / 10,
            ) {
                sent += 1;
                last = now;
            }
        }
        assert!((3..=4).contains(&sent), "{sent}");
    }

    // --- copy_limited ---------------------------------------------------------------------------

    #[test]
    fn a_copy_is_exact_and_reports_grow_to_the_total() {
        let cancel = AtomicBool::new(false);
        let seen = Mutex::new(Vec::new());
        let rec = |p: &Progress| seen.lock().unwrap().push(p.clone());
        let mut ctl = Control::new(&cancel, &rec);
        ctl.report.min_gap = Duration::ZERO; // a report for every chunk
        let mut c = Counters::new(1);
        let total = 10 * CHUNK + 123;
        let mut sink = Sink::ok();
        let n = copy_limited(
            &mut Zeros::new(total, CHUNK),
            &mut sink,
            Some(total as u64),
            &mut c,
            &ctl,
        )
        .unwrap();
        c.file_done(&ctl);
        c.finish(&ctl);
        assert_eq!(n, total as u64);
        assert_eq!(sink.got, total);
        let seen = seen.lock().unwrap();
        assert!(seen.len() >= 3, "{}", seen.len());
        assert!(seen.windows(2).all(|w| w[0].bytes_done <= w[1].bytes_done));
        let last = seen.last().unwrap();
        assert_eq!(last.bytes_done, total as u64);
        assert_eq!(last.files_done, 1);
        assert_eq!(last.files_total, 1);
    }

    #[test]
    fn the_last_report_is_sent_even_when_the_throttle_held_all_the_others_back() {
        let cancel = AtomicBool::new(false);
        let seen = Mutex::new(Vec::new());
        let rec = |p: &Progress| seen.lock().unwrap().push(p.clone());
        let mut ctl = Control::new(&cancel, &rec);
        ctl.report.min_gap = Duration::from_secs(3600);
        ctl.report.force_after = Duration::from_secs(3600);
        ctl.declared_total = Some(4 * CHUNK as u64);
        let mut c = Counters::new(1);
        copy_limited(
            &mut Zeros::new(4 * CHUNK, CHUNK),
            &mut Sink::ok(),
            None,
            &mut c,
            &ctl,
        )
        .unwrap();
        c.file_done(&ctl);
        c.finish(&ctl);
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 1, "{seen:?}");
        assert_eq!(seen[0].bytes_done, 4 * CHUNK as u64);
        assert_eq!(seen[0].bytes_total, Some(4 * CHUNK as u64));
    }

    #[test]
    fn the_stop_flag_is_looked_at_every_chunk() {
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let mut c = Counters::new(1);
        let mut sink = Sink::ok();
        let set = |n: usize| {
            if n == 3 {
                cancel.store(true, Ordering::SeqCst);
            }
        };
        let mut r = Zeros::new(100 * CHUNK, CHUNK);
        r.on_read = Some(&set);
        let err = copy_limited(&mut r, &mut sink, None, &mut c, &ctl).unwrap_err();
        assert_eq!(err, ExtractError::Cancelled);
        // three chunks were copied, the fourth read saw the flag: it stopped within one chunk
        assert!(sink.got <= 4 * CHUNK, "{}", sink.got);
        assert!(r.reads <= 5, "{}", r.reads);
    }

    #[test]
    fn a_flag_that_is_set_before_the_first_chunk_writes_nothing() {
        let cancel = AtomicBool::new(true);
        let ctl = Control::new(&cancel, &quiet);
        let mut sink = Sink::ok();
        let err = copy_limited(
            &mut Zeros::new(CHUNK, CHUNK),
            &mut sink,
            None,
            &mut Counters::new(1),
            &ctl,
        )
        .unwrap_err();
        assert_eq!(err, ExtractError::Cancelled);
        assert_eq!(sink.got, 0);
    }

    #[test]
    fn an_entry_that_gives_more_than_it_declared_is_refused_and_writes_nothing_more() {
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let mut sink = Sink::ok();
        // says 1 KB, holds 10 MB
        let err = copy_limited(
            &mut Zeros::new(10 << 20, CHUNK),
            &mut sink,
            Some(1024),
            &mut Counters::new(1),
            &ctl,
        )
        .unwrap_err();
        assert_eq!(err, ExtractError::LargerThanDeclared);
        assert!(sink.got <= 1024, "{}", sink.got);
    }

    #[test]
    fn the_total_may_pass_the_list_by_the_margin_and_not_more() {
        let cancel = AtomicBool::new(false);
        let mut ctl = Control::new(&cancel, &quiet);
        ctl.declared_total = Some(1000);
        ctl.margin = 500;
        // exactly total + margin passes
        let mut sink = Sink::ok();
        copy_limited(
            &mut Zeros::new(1500, 40),
            &mut sink,
            None,
            &mut Counters::new(1),
            &ctl,
        )
        .unwrap();
        assert_eq!(sink.got, 1500);
        // one byte more does not, and no more than total + margin is ever written
        let mut sink = Sink::ok();
        let err = copy_limited(
            &mut Zeros::new(1501, 40),
            &mut sink,
            None,
            &mut Counters::new(1),
            &ctl,
        )
        .unwrap_err();
        assert_eq!(err, ExtractError::LargerThanDeclared);
        assert!(sink.got <= 1500, "{}", sink.got);
        // an unknown total has no limit
        ctl.declared_total = None;
        let mut sink = Sink::ok();
        copy_limited(
            &mut Zeros::new(5000, 40),
            &mut sink,
            None,
            &mut Counters::new(1),
            &ctl,
        )
        .unwrap();
        // the limit counts the whole unpack, not one entry
        ctl.declared_total = Some(1000);
        let mut c = Counters::new(2);
        copy_limited(
            &mut Zeros::new(1000, 100),
            &mut Sink::ok(),
            None,
            &mut c,
            &ctl,
        )
        .unwrap();
        let err = copy_limited(
            &mut Zeros::new(600, 100),
            &mut Sink::ok(),
            None,
            &mut c,
            &ctl,
        )
        .unwrap_err();
        assert_eq!(err, ExtractError::LargerThanDeclared);
    }

    #[test]
    fn a_full_disk_is_told_from_any_other_write_error() {
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let run = |make: fn() -> io::Error| {
            let mut sink = Sink {
                got: 0,
                fail_after: 3,
                make,
            };
            copy_limited(
                &mut Zeros::new(10, 10),
                &mut sink,
                None,
                &mut Counters::new(1),
                &ctl,
            )
            .unwrap_err()
        };
        assert_eq!(
            run(|| io::Error::new(io::ErrorKind::StorageFull, "no space left on device")),
            ExtractError::DiskFull
        );
        assert!(matches!(
            run(|| io::Error::new(io::ErrorKind::PermissionDenied, "denied")),
            ExtractError::Io(_)
        ));
        #[cfg(unix)]
        assert_eq!(
            run(|| io::Error::from_raw_os_error(28)),
            ExtractError::DiskFull
        );
        #[cfg(windows)]
        assert_eq!(
            run(|| io::Error::from_raw_os_error(112)),
            ExtractError::DiskFull
        );
    }

    #[test]
    fn broken_data_is_corrupt_and_other_read_errors_are_io() {
        assert!(matches!(
            classify_read(&io::Error::new(io::ErrorKind::InvalidData, "Invalid checksum")),
            ExtractError::Corrupt(d) if d.contains("checksum")
        ));
        assert!(matches!(
            classify_read(&io::Error::new(io::ErrorKind::UnexpectedEof, "eof")),
            ExtractError::Corrupt(_)
        ));
        assert!(matches!(
            classify_read(&io::Error::new(io::ErrorKind::PermissionDenied, "no")),
            ExtractError::Io(_)
        ));
        assert_eq!(
            classify_read(&io::Error::new(io::ErrorKind::StorageFull, "full")),
            ExtractError::DiskFull
        );
    }

    #[test]
    fn the_texts_of_the_old_errors_are_kept_for_the_library_import() {
        assert_eq!(
            ExtractError::UnsafeName("../evil.txt".into()).to_string(),
            "unsafe file name in the archive: ../evil.txt"
        );
        assert!(ExtractError::Corrupt("x".into())
            .to_string()
            .starts_with("cannot unpack it"));
        assert!(ExtractError::Io("x".into()).to_string().contains("x"));
    }

    #[test]
    fn every_error_maps_to_its_issue() {
        use ArchiveIssue as I;
        assert_eq!(ExtractError::Cancelled.issue(), I::Cancelled);
        assert_eq!(
            ExtractError::LargerThanDeclared.issue(),
            I::LargerThanDeclared
        );
        assert_eq!(ExtractError::DiskFull.issue(), I::DiskFull);
        assert_eq!(
            ExtractError::UnsafeName("a".into()).issue(),
            I::UnsafeName { name: "a".into() }
        );
        assert_eq!(
            ExtractError::NameCollision("a".into()).issue(),
            I::NameCollision { name: "a".into() }
        );
        assert_eq!(
            ExtractError::Protected("zip".into()).issue(),
            I::Protected {
                format: "zip".into()
            }
        );
        assert_eq!(ExtractError::Split.issue(), I::Split);
        assert_eq!(
            ExtractError::TooManyEntries(500_001).issue(),
            I::TooManyEntries { count: 500_001 }
        );
        assert_eq!(
            ExtractError::UnsupportedFormat("rar".into()).issue(),
            I::UnsupportedFormat {
                format: "rar".into()
            }
        );
        assert_eq!(
            ExtractError::Corrupt("d".into()).issue(),
            I::Corrupt { detail: "d".into() }
        );
        assert_eq!(
            ExtractError::Io("d".into()).issue(),
            I::Io { detail: "d".into() }
        );
        let from: ArchiveIssue = ExtractError::DiskFull.into();
        assert_eq!(from, I::DiskFull);
    }

    // --- the number of entries ------------------------------------------------------------------

    #[test]
    fn five_hundred_thousand_entries_pass_and_one_more_does_not() {
        assert!(check_entry_count(0).is_ok());
        assert!(check_entry_count(18_773).is_ok()); // BlazBlue
        assert!(check_entry_count(499_999).is_ok());
        assert!(check_entry_count(500_000).is_ok());
        assert_eq!(
            check_entry_count(500_001),
            Err(ExtractError::TooManyEntries(500_001))
        );
    }

    // --- names of split archives ----------------------------------------------------------------

    #[test]
    fn the_names_of_split_archives_are_known() {
        for n in [
            "a.part1.rar",
            "a.part01.rar",
            "A.PART001.RAR",
            "a.7z.001",
            "a.z01",
            "a.r00",
            "a.001",
            "dir/a.7z.002",
        ] {
            assert!(is_split_name(n), "{n}");
        }
        for n in [
            "a.rar",
            "a.zip",
            "a.7z",
            "game.part.zip",
            "a.z",
            "readme.txt",
            "a.001.txt",
        ] {
            assert!(!is_split_name(n), "{n}");
        }
    }

    // --- links ----------------------------------------------------------------------------------

    #[test]
    fn a_7z_attribute_word_tells_a_link() {
        let unix = |mode: u32| 0x8000 | (mode << 16);
        assert!(is_7z_link(unix(0o120777))); // unix symlink
        assert!(!is_7z_link(unix(0o100644))); // regular file
        assert!(!is_7z_link(unix(0o040755))); // folder
        assert!(is_7z_link(0x400 | 0x20)); // windows reparse point
        assert!(!is_7z_link(0x20)); // archive bit only
        assert!(!is_7z_link(0));
        // the high half means nothing without the unix flag
        assert!(!is_7z_link(0o120777 << 16));
    }

    #[test]
    fn a_rar_attribute_word_tells_a_unix_link() {
        assert!(is_rar_link(0o120777));
        assert!(!is_rar_link(0o100644));
        assert!(!is_rar_link(0x20));
        assert!(!is_rar_link(0));
    }

    #[cfg(unix)]
    #[test]
    fn the_sweep_removes_links_and_leaves_what_they_point_at() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("keep.txt"), "mine").unwrap();
        let tree = dir.path().join("staging");
        std::fs::create_dir_all(tree.join("a/b")).unwrap();
        std::fs::write(tree.join("a/real.txt"), "real").unwrap();
        std::os::unix::fs::symlink(&outside, tree.join("a/dirlink")).unwrap();
        std::os::unix::fs::symlink(outside.join("keep.txt"), tree.join("a/b/filelink")).unwrap();
        std::os::unix::fs::symlink("/nonexistent/target", tree.join("dangling")).unwrap();
        assert_eq!(sweep_links(&tree), 3);
        assert!(std::fs::symlink_metadata(tree.join("a/dirlink")).is_err());
        assert!(std::fs::symlink_metadata(tree.join("a/b/filelink")).is_err());
        assert!(std::fs::symlink_metadata(tree.join("dangling")).is_err());
        assert_eq!(std::fs::read(outside.join("keep.txt")).unwrap(), b"mine");
        assert_eq!(std::fs::read(tree.join("a/real.txt")).unwrap(), b"real");
        assert_eq!(sweep_links(&tree), 0);
    }

    // --- the write guard ------------------------------------------------------------------------

    #[test]
    fn the_guard_makes_the_folders_one_by_one() {
        let dir = tempfile::tempdir().unwrap();
        let mut g = Guard::new(dir.path());
        let p = g.file_path(Path::new("a/b/c.txt")).unwrap();
        assert_eq!(p, dir.path().join("a/b/c.txt"));
        assert!(dir.path().join("a/b").is_dir());
        assert!(!p.exists(), "the file itself is not made");
        // the same folder again, and a sibling
        g.file_path(Path::new("a/b/d.txt")).unwrap();
        g.file_path(Path::new("a/x/e.txt")).unwrap();
        g.make_dir(Path::new("empty/dir")).unwrap();
        assert!(dir.path().join("empty/dir").is_dir());
        g.file_path(Path::new("top.txt")).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_guard_refuses_a_link_where_a_folder_is_needed() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        let root = dir.path().join("root");
        std::fs::create_dir_all(&root).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("evil")).unwrap();
        let mut g = Guard::new(&root);
        let err = g.file_path(Path::new("evil/x.txt")).unwrap_err();
        assert!(matches!(err, ExtractError::UnsafeName(n) if n.contains("evil")));
        let err = g.make_dir(Path::new("evil/sub")).unwrap_err();
        assert!(matches!(err, ExtractError::UnsafeName(_)));
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    }

    #[test]
    fn the_guard_refuses_a_file_where_a_folder_is_needed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a"), "file").unwrap();
        let mut g = Guard::new(dir.path());
        assert!(matches!(
            g.file_path(Path::new("a/b.txt")).unwrap_err(),
            ExtractError::NameCollision(_)
        ));
    }

    #[test]
    fn a_file_is_opened_only_when_nothing_is_there() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f.txt");
        {
            let mut f = open_new(&p, "f.txt").unwrap();
            f.write_all(b"first").unwrap();
        }
        assert_eq!(
            open_new(&p, "f.txt").unwrap_err(),
            ExtractError::NameCollision("f.txt".into())
        );
        assert_eq!(std::fs::read(&p).unwrap(), b"first", "never overwritten");
        #[cfg(unix)]
        {
            let target = dir.path().join("target.txt");
            std::fs::write(&target, "mine").unwrap();
            let link = dir.path().join("link.txt");
            std::os::unix::fs::symlink(&target, &link).unwrap();
            assert!(open_new(&link, "link.txt").is_err());
            assert_eq!(
                std::fs::read(&target).unwrap(),
                b"mine",
                "not written through"
            );
        }
    }

    // --- error mappers --------------------------------------------------------------------------

    #[test]
    fn a_protected_7z_is_told_from_a_damaged_one() {
        use sevenz_rust2::Error as E;
        assert_eq!(
            map_7z_error(&E::PasswordRequired),
            ExtractError::Protected("7z".into())
        );
        assert_eq!(
            map_7z_error(&E::MaybeBadPassword(io::Error::other("x"))),
            ExtractError::Protected("7z".into())
        );
        assert!(matches!(
            map_7z_error(&E::ChecksumVerificationFailed),
            ExtractError::Corrupt(_)
        ));
        assert!(matches!(
            map_7z_error(&E::BadSignature([0; 6])),
            ExtractError::Corrupt(_)
        ));
        assert_eq!(
            map_7z_error(&E::Io(
                io::Error::new(io::ErrorKind::StorageFull, "full"),
                "".into()
            )),
            ExtractError::DiskFull
        );
        assert!(matches!(
            map_7z_error(&E::Other("unsafe entry path escapes destination: ../x".into())),
            ExtractError::UnsafeName(n) if n.contains("../x")
        ));
    }

    #[test]
    fn a_protected_zip_is_told_from_a_damaged_one() {
        use zip::result::ZipError as Z;
        assert_eq!(
            map_zip_error(&Z::UnsupportedArchive(Z::PASSWORD_REQUIRED)),
            ExtractError::Protected("zip".into())
        );
        assert_eq!(
            map_zip_error(&Z::InvalidPassword),
            ExtractError::Protected("zip".into())
        );
        assert!(matches!(
            map_zip_error(&Z::InvalidArchive("bad".into())),
            ExtractError::Corrupt(_)
        ));
        assert_eq!(
            map_zip_error(&Z::Io(io::Error::new(io::ErrorKind::StorageFull, "full"))),
            ExtractError::DiskFull
        );
    }

    // --- the rar decisions (no rar file exists to run them on: they are pure) -------------------

    fn rar(name: &str, size: u64) -> RarFacts {
        RarFacts {
            name: name.into(),
            is_dir: false,
            is_encrypted: false,
            is_split: false,
            unpacked_size: size,
            file_attr: 0x20,
        }
    }

    #[test]
    fn a_rar_entry_is_extracted_when_nothing_is_against_it() {
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        assert_eq!(
            rar_before(&ctl, 0, &rar("G/a.dat", 10)),
            Ok(RarAction::Extract)
        );
        let mut d = rar("G/sub", 0);
        d.is_dir = true;
        assert_eq!(rar_before(&ctl, 0, &d), Ok(RarAction::MakeDir));
        let mut l = rar("G/link", 5);
        l.file_attr = 0o120777;
        assert_eq!(rar_before(&ctl, 0, &l), Ok(RarAction::SkipLink));
    }

    #[test]
    fn a_rar_stops_between_entries_never_inside_one() {
        // the first entry is big; the flag is set while it is being unpacked
        let cancel = AtomicBool::new(false);
        let ctl = Control::new(&cancel, &quiet);
        let big = rar("G/big.pak", 10_000_000_000);
        assert_eq!(rar_before(&ctl, 0, &big), Ok(RarAction::Extract));
        cancel.store(true, Ordering::SeqCst); // pressed during the entry: nothing can act on it
                                              // ... the entry ends, and the next decision is the stop: not before, not after the
                                              // next entry starts
        assert_eq!(
            rar_before(&ctl, 10_000_000_000, &rar("G/next.dat", 1)),
            Err(ExtractError::Cancelled)
        );
        // a directory entry is also a place to stop
        let mut d = rar("G/d", 0);
        d.is_dir = true;
        assert_eq!(rar_before(&ctl, 0, &d), Err(ExtractError::Cancelled));
    }

    #[test]
    fn a_rar_refuses_what_is_not_safe_protected_split_or_too_big() {
        let cancel = AtomicBool::new(false);
        let mut ctl = Control::new(&cancel, &quiet);
        assert!(matches!(
            rar_before(&ctl, 0, &rar("../evil.exe", 1)),
            Err(ExtractError::UnsafeName(n)) if n == "../evil.exe"
        ));
        assert!(matches!(
            rar_before(&ctl, 0, &rar("/etc/passwd", 1)),
            Err(ExtractError::UnsafeName(_))
        ));
        let mut e = rar("G/a", 1);
        e.is_encrypted = true;
        assert_eq!(
            rar_before(&ctl, 0, &e),
            Err(ExtractError::Protected("rar".into()))
        );
        let mut s = rar("G/a", 1);
        s.is_split = true;
        assert_eq!(rar_before(&ctl, 0, &s), Err(ExtractError::Split));
        // the byte limit is decided before the entry is written: total + margin
        ctl.declared_total = Some(1000);
        ctl.margin = 100;
        assert_eq!(
            rar_before(&ctl, 0, &rar("G/a", 1100)),
            Ok(RarAction::Extract)
        );
        assert_eq!(
            rar_before(&ctl, 0, &rar("G/a", 1101)),
            Err(ExtractError::LargerThanDeclared)
        );
        assert_eq!(
            rar_before(&ctl, 600, &rar("G/b", 501)),
            Err(ExtractError::LargerThanDeclared)
        );
        assert_eq!(
            rar_before(&ctl, 600, &rar("G/b", 500)),
            Ok(RarAction::Extract)
        );
    }
}
