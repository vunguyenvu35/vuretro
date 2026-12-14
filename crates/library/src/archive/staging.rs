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
