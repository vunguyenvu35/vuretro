//! Reading the saved game of a console game (`saves/<game>.srm`), and what to say when it is there
//! but cannot be read (REQ-SAVE-05).
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The bytes of a save, `None` when there is no such file. A link that leads nowhere is an error,
/// not a missing file: the disk with the save may only be unplugged.
pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound && fs::symlink_metadata(path).is_err() => {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

/// `path` as it is shown: with `~` for the home folder.
pub(crate) fn from_home(path: &Path) -> PathBuf {
    directories::BaseDirs::new()
        .and_then(|home| path.strip_prefix(home.home_dir()).ok())
        .map_or_else(|| path.to_path_buf(), |rest| Path::new("~").join(rest))
}

/// Why the game `title` was not started, with the way out, for a save at `path`.
pub fn unreadable(title: &str, path: &Path) -> String {
    let file = from_home(path);
    let game = path.file_stem().unwrap_or_default().to_string_lossy();
    format!(
        "vuretro cannot open the saved game of {title}, so the game was not started. Nothing was \
         changed. The file is {}. Let your account read it, then press Play again. To start the \
         game new, move the file to another folder, and also {game}.stateauto if it is there.",
        file.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_file_is_not_an_error_and_a_file_that_cannot_be_read_is() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("game.srm");
        assert_eq!(read(&file).unwrap(), None);
        fs::write(&file, b"").unwrap();
        assert_eq!(read(&file).unwrap(), Some(vec![]));
        fs::write(&file, b"save").unwrap();
        assert_eq!(read(&file).unwrap(), Some(b"save".to_vec()));
        assert!(read(dir.path()).is_err(), "a folder");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_that_leads_nowhere_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("game.srm");
        std::os::unix::fs::symlink("unplugged/game.srm", &file).unwrap();
        assert!(read(&file).is_err());
    }

    /// 05e
    #[test]
    fn the_message_names_the_game_the_file_and_the_ways_out() {
        let home = directories::BaseDirs::new().unwrap().home_dir().to_owned();
        let text = unreadable("Zelda", &home.join("saves").join("zelda (E).srm"));
        let file = Path::new("~").join("saves").join("zelda (E).srm");
        assert_eq!(
            text,
            format!(
                "vuretro cannot open the saved game of Zelda, so the game was not started. \
                 Nothing was changed. The file is {}. Let your account read it, then press Play \
                 again. To start the game new, move the file to another folder, and also \
                 zelda (E).stateauto if it is there.",
                file.display()
            )
        );
        let elsewhere = unreadable("Zelda", Path::new("/elsewhere/z.srm"));
        assert!(elsewhere.contains("The file is /elsewhere/z.srm."));
    }
}
