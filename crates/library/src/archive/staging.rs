//! Where an archive is unpacked and how much room there is: step 1 holds only the free-space
//! reading. It is behind a trait so that the rest is tested with numbers, not with a real disk.

use std::path::{Path, PathBuf};

/// The free space of the volume that holds a path.
pub trait FreeSpace {
    /// `(free bytes, name of the volume)`, or `None` when it cannot be read.
    fn free_on(&self, path: &Path) -> Option<(u64, String)>;
}

/// One mounted volume: where it is mounted, its name, and the bytes free on it.
pub type Mount = (PathBuf, String, u64);

/// The volume that holds `path`: the one with the longest mount point that is a parent of it.
pub fn volume_of(_path: &Path, _mounts: &[Mount]) -> Option<(u64, String)> {
    todo!()
}

/// The free space as the operating system says it (the `disk` feature of `sysinfo`).
pub struct SysinfoFreeSpace;

impl FreeSpace for SysinfoFreeSpace {
    fn free_on(&self, _path: &Path) -> Option<(u64, String)> {
        todo!()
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
}
