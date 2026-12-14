//! The tile picture of a Windows game: the icon inside its own program, read without running or
//! changing the program, kept in the data folder as a PNG of the icon's own size (`covers/<entry>.icon`).
//! A file of no bytes says "this program has no usable icon" so it is not read again.

use std::path::{Path, PathBuf};
use vuretro_core::paths::Paths;

/// Where the program of a game is.
pub enum ExeSource {
    /// A game of the library that was set up by the app: its entry (the `.pcgame` file, a disc
    /// image or an archive); the program is the one that Play starts.
    Entry(PathBuf),
    /// A program of this computer that was added as it is (a native game): its id and its file.
    Host { id: String, exe: PathBuf },
}

/// The icon of a game that is kept, if there is one. Never reads a program.
pub fn cached_icon(_paths: &Paths, _key: &Path) -> Option<Vec<u8>> {
    None
}

/// The icon of a game, made when the kept one is missing or older than the program. `None`: no icon.
pub fn icon_for(_paths: &Paths, _source: &ExeSource) -> Option<Vec<u8>> {
    None
}

/// Keep the icon of `exe` for the game `entry`, before the app changes it. Best effort.
pub fn cache_icon(_paths: &Paths, _entry: &Path, _exe: &Path, _log: &dyn Fn(&str)) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pe_icon::fixtures::*;
    use std::time::{Duration, SystemTime};

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vuretro-pc-art-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn set_time(file: &Path, t: SystemTime) {
        std::fs::File::options()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(t)
            .unwrap();
    }

    fn mtime(file: &Path) -> SystemTime {
        std::fs::metadata(file).unwrap().modified().unwrap()
    }

    fn halves(n: usize) -> Vec<u8> {
        dib_true(
            n,
            n,
            24,
            |x, _| {
                if x < n / 2 {
                    [250, 0, 0, 255]
                } else {
                    [0, 0, 250, 255]
                }
            },
            |_, _| false,
        )
    }

    fn with_icon(n: usize) -> Vec<u8> {
        exe_with(&[vec![entry(n, n, 24, halves(n))]])
    }

    fn decode(png_bytes: &[u8]) -> (u32, u32, Vec<u8>) {
        let mut r = png::Decoder::new(png_bytes).read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).unwrap();
        (info.width, info.height, buf[..info.buffer_size()].to_vec())
    }

    struct Setup {
        dir: PathBuf,
        paths: Paths,
        exe: PathBuf,
        source: ExeSource,
    }

    fn setup(name: &str, exe_bytes: &[u8]) -> Setup {
        let dir = temp(name);
        let paths = Paths::new(dir.join("data"));
        std::fs::create_dir_all(dir.join("data/covers")).unwrap();
        let exe = dir.join("Game.exe");
        std::fs::write(&exe, exe_bytes).unwrap();
        let source = ExeSource::Host {
            id: "g".into(),
            exe: exe.clone(),
        };
        Setup {
            dir,
            paths,
            exe,
            source,
        }
    }

    fn cache_of(s: &Setup) -> PathBuf {
        s.paths.icon_file(Path::new("native:g"))
    }

    #[test]
    fn the_icon_is_made_once_as_a_png_of_its_own_size_and_kept() {
        let s = setup("make", &with_icon(48));
        let bytes = icon_for(&s.paths, &s.source).expect("an icon");
        let (w, h, px) = decode(&bytes);
        assert_eq!((w, h), (48, 48));
        assert_eq!(&px[..4], [250, 0, 0, 255]);
        assert_eq!(std::fs::read(cache_of(&s)).unwrap(), bytes);
        assert_eq!(cached_icon(&s.paths, Path::new("native:g")), Some(bytes));
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn a_kept_icon_is_shown_without_reading_the_program_again() {
        let s = setup("hit", &with_icon(48));
        let first = icon_for(&s.paths, &s.source).unwrap();
        // the program is now junk, but older than the kept icon: it must not be read
        std::fs::write(&s.exe, b"junk").unwrap();
        set_time(&s.exe, mtime(&cache_of(&s)) - Duration::from_secs(60));
        assert_eq!(icon_for(&s.paths, &s.source), Some(first));
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn a_program_that_changed_gives_a_new_icon() {
        let s = setup("changed", &with_icon(48));
        let first = icon_for(&s.paths, &s.source).unwrap();
        std::fs::write(&s.exe, with_icon(32)).unwrap();
        set_time(&s.exe, mtime(&cache_of(&s)) + Duration::from_secs(60));
        let second = icon_for(&s.paths, &s.source).unwrap();
        assert_ne!(first, second);
        assert_eq!(decode(&second).0, 32);
        assert_eq!(std::fs::read(cache_of(&s)).unwrap(), second, "kept again");
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn a_program_that_is_gone_keeps_its_last_icon_and_one_never_seen_has_none() {
        let s = setup("gone", &with_icon(48));
        let first = icon_for(&s.paths, &s.source).unwrap();
        std::fs::remove_file(&s.exe).unwrap();
        assert_eq!(icon_for(&s.paths, &s.source), Some(first.clone()));
        assert_eq!(std::fs::read(cache_of(&s)).unwrap(), first, "not deleted");
        let other = ExeSource::Host {
            id: "other".into(),
            exe: s.dir.join("Nothing.exe"),
        };
        assert_eq!(icon_for(&s.paths, &other), None);
        assert!(!s.paths.icon_file(Path::new("native:other")).exists());
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn a_program_without_an_icon_is_remembered_as_a_file_of_no_bytes() {
        let s = setup("none", &exe_with(&[]));
        assert_eq!(icon_for(&s.paths, &s.source), None);
        assert_eq!(std::fs::metadata(cache_of(&s)).unwrap().len(), 0);
        assert_eq!(cached_icon(&s.paths, Path::new("native:g")), None);
        // not read again while the program is not newer
        std::fs::write(&s.exe, with_icon(48)).unwrap();
        set_time(&s.exe, mtime(&cache_of(&s)) - Duration::from_secs(60));
        assert_eq!(icon_for(&s.paths, &s.source), None);
        // but when it changes, it is read again
        set_time(&s.exe, mtime(&cache_of(&s)) + Duration::from_secs(60));
        assert!(icon_for(&s.paths, &s.source).is_some());
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn a_damaged_or_half_written_kept_icon_is_made_again_never_shown() {
        let s = setup("corrupt", &with_icon(48));
        let good = icon_for(&s.paths, &s.source).unwrap();
        for bad in [b"not a png".to_vec(), good[..good.len() / 2].to_vec()] {
            std::fs::write(cache_of(&s), &bad).unwrap();
            assert_eq!(cached_icon(&s.paths, Path::new("native:g")), None);
            assert_eq!(icon_for(&s.paths, &s.source), Some(good.clone()));
            assert_eq!(std::fs::read(cache_of(&s)).unwrap(), good);
        }
        // no partial file is left beside it
        let left: Vec<_> = std::fs::read_dir(s.dir.join("data/covers"))
            .unwrap()
            .collect();
        assert_eq!(left.len(), 1);
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn a_program_that_is_damaged_gives_no_icon_and_no_panic() {
        let mut exe = with_icon(48);
        exe.truncate(0x430);
        let s = setup("damaged", &exe);
        assert_eq!(icon_for(&s.paths, &s.source), None);
        std::fs::write(&s.exe, b"MZ").unwrap();
        set_time(&s.exe, SystemTime::now() + Duration::from_secs(60));
        assert_eq!(icon_for(&s.paths, &s.source), None);
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn a_program_over_the_read_cap_is_read_through_its_resources_only() {
        let exe = with_icon(48);
        let s = setup("big", &exe);
        // the same program, with a hole of zeros (no disk used) so that it is over the cap
        let file = std::fs::File::options().write(true).open(&s.exe).unwrap();
        file.set_len((97 << 20) + exe.len() as u64).unwrap();
        drop(file);
        let bytes = icon_for(&s.paths, &s.source).expect("the icon of a big program");
        assert_eq!(decode(&bytes).0, 48);
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn the_program_is_never_changed_by_reading_its_icon() {
        let s = setup("readonly", &with_icon(48));
        let before = std::fs::read(&s.exe).unwrap();
        let time = mtime(&s.exe);
        icon_for(&s.paths, &s.source).unwrap();
        assert_eq!(std::fs::read(&s.exe).unwrap(), before);
        assert_eq!(mtime(&s.exe), time);
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn the_program_of_a_set_up_game_is_the_one_that_play_starts() {
        let dir = temp("entry");
        let paths = Paths::new(dir.join("data"));
        std::fs::create_dir_all(dir.join("data/covers")).unwrap();
        let entry = dir.join("roms/My Game.pcgame");
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        std::fs::write(&entry, "{}").unwrap();
        let root = paths.native_dir().join("pc/my-game");
        // installed on C:
        let bin = root.join("prefix/drive_c/Games/My Game");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("Play.EXE"), with_icon(32)).unwrap();
        std::fs::write(
            root.join("ready"),
            "C:\\games\\my game\\play.exe\n800x600\nframed\n",
        )
        .unwrap();
        let got = icon_for(&paths, &ExeSource::Entry(entry.clone())).expect("icon from C:");
        assert_eq!(decode(&got).0, 32);
        assert!(
            paths.icon_file(&entry).exists(),
            "kept under the entry's name"
        );
        // a program on the CD drive (the folder of the game)
        let entry2 = dir.join("roms/Disc Game.pcgame");
        let root2 = paths.native_dir().join("pc/disc-game");
        std::fs::create_dir_all(root2.join("game/Sub")).unwrap();
        std::fs::write(root2.join("game/Sub/Run.exe"), with_icon(48)).unwrap();
        std::fs::write(root2.join("ready"), "D:\\SUB\\RUN.EXE\n640x480\ndesktop\n").unwrap();
        let got = icon_for(&paths, &ExeSource::Entry(entry2)).expect("icon from D:");
        assert_eq!(decode(&got).0, 48);
        // an entry that is not set up: no icon, no error
        let none = ExeSource::Entry(dir.join("roms/Nothing.pcgame"));
        assert_eq!(icon_for(&paths, &none), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cache_icon_keeps_the_icon_best_effort_and_logs_a_failure() {
        let s = setup("pre", &with_icon(48));
        let lines = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| lines.borrow_mut().push(l.to_string());
        cache_icon(&s.paths, Path::new("native:g"), &s.exe, &log);
        assert_eq!(decode(&std::fs::read(cache_of(&s)).unwrap()).0, 48);
        assert!(lines.borrow().is_empty());
        // a program that cannot be read: nothing is written, one line is logged, no panic
        cache_icon(
            &s.paths,
            Path::new("native:x"),
            &s.dir.join("Missing.exe"),
            &log,
        );
        assert!(!s.paths.icon_file(Path::new("native:x")).exists());
        assert_eq!(lines.borrow().len(), 1);
        std::fs::remove_dir_all(s.dir).unwrap();
    }

    #[test]
    fn an_exe_the_app_patched_is_not_read_for_its_icon_and_the_kept_one_stays() {
        let s = setup("patched", &crate::pe_icon::tests::program());
        let key = Path::new("native:g");
        cache_icon(&s.paths, key, &s.exe, &|_| {});
        let kept = std::fs::read(cache_of(&s)).unwrap();
        assert!(!kept.is_empty());
        let mut bytes = std::fs::read(&s.exe).unwrap();
        crate::pe_icon::mac_style_icon(&mut bytes).unwrap();
        std::fs::write(&s.exe, bytes).unwrap();
        set_time(&s.exe, mtime(&cache_of(&s)) + Duration::from_secs(60));
        // asking again (newer program, but it is the app's own icon): the same bytes
        assert_eq!(icon_for(&s.paths, &s.source), Some(kept.clone()));
        assert_eq!(std::fs::read(cache_of(&s)).unwrap(), kept);
        // and saving the icon again does not replace it with the app's picture
        cache_icon(&s.paths, key, &s.exe, &|_| {});
        assert_eq!(std::fs::read(cache_of(&s)).unwrap(), kept);
        // patched and nothing kept: the first picture is gone, so no icon
        std::fs::remove_file(cache_of(&s)).unwrap();
        assert_eq!(icon_for(&s.paths, &s.source), None);
        std::fs::remove_dir_all(s.dir).unwrap();
    }
}
