//! "Reset game settings" for the games of `data/game_desktops.json` that name a settings file:
//! the file is moved aside with a `.bak` name, and the game writes its own default the next time.
//! Nothing is shipped and nothing is deleted. The path is built here from the game's folder and
//! the data file; it never comes from the page.

use std::path::{Path, PathBuf};

/// The settings file of the game that runs `program`, under the game's folder `root`, when the
/// program is listed with one.
pub fn settings_file(root: &Path, program: &str) -> Option<PathBuf> {
    let rel = super::game_fixes::reset_file(program)?;
    Some(
        rel.split('/')
            .fold(root.join("prefix").join("drive_c"), |dir, part| {
                dir.join(part)
            }),
    )
}

/// Whether there is a settings file to put aside for the game that runs `program`.
pub fn offer(root: &Path, program: &str) -> bool {
    settings_file(root, program).is_some_and(|f| f.is_file())
}

/// Move the settings file aside. Gives the backup it made, `Ok(None)` when there was no file, and
/// an error for a game that is not listed.
pub fn reset(root: &Path, program: &str) -> Result<Option<PathBuf>, String> {
    let file = settings_file(root, program).ok_or("this game has no settings to reset")?;
    if !file.is_file() {
        return Ok(None);
    }
    // an older backup is kept: `.bak`, then `.bak2`, `.bak3`...
    let name = file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let backup = (1..)
        .map(|n| match n {
            1 => file.with_file_name(format!("{name}.bak")),
            n => file.with_file_name(format!("{name}.bak{n}")),
        })
        .find(|b| !b.exists())
        .expect("a free name");
    std::fs::rename(&file, &backup).map_err(|e| format!("could not put the file aside: {e}"))?;
    Ok(Some(backup))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KC: &str = "C:\\Program Files (x86)\\KC Utimate Masters\\KC Utimate Masters.exe";
    const REL: &str = "Program Files (x86)/Yu-Gi-Oh! Power of Chaos Common/system.dat";

    fn root(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vuretro-reset-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn put(root: &Path, bytes: &[u8]) -> PathBuf {
        let f = root.join("prefix").join("drive_c").join(REL);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, bytes).unwrap();
        f
    }

    #[test]
    fn the_file_is_moved_aside_and_kept_as_a_backup() {
        let r = root("move");
        let f = put(&r, b"window");
        assert!(offer(&r, KC));
        let bak = reset(&r, KC).unwrap().expect("a backup");
        assert!(!f.exists(), "the game writes its default again");
        assert_eq!(std::fs::read(&bak).unwrap(), b"window");
        assert_eq!(bak.file_name().unwrap(), "system.dat.bak");
        assert!(!offer(&r, KC), "nothing left to put aside");
    }

    #[test]
    fn an_older_backup_is_never_overwritten() {
        let r = root("older");
        let f = put(&r, b"one");
        let first = reset(&r, KC).unwrap().unwrap();
        std::fs::write(&f, b"two").unwrap();
        let second = reset(&r, KC).unwrap().unwrap();
        assert_ne!(first, second);
        assert_eq!(std::fs::read(&first).unwrap(), b"one");
        assert_eq!(std::fs::read(&second).unwrap(), b"two");
    }

    #[test]
    fn a_missing_file_is_nothing_to_do() {
        let r = root("missing");
        assert!(!offer(&r, KC));
        assert_eq!(reset(&r, KC).unwrap(), None);
        assert!(!r.join("prefix").exists(), "nothing is created");
    }

    #[test]
    fn only_listed_games_are_reset() {
        let r = root("other");
        let f = put(&r, b"x");
        assert!(!offer(&r, "R:\\GAME.EXE"));
        assert!(reset(&r, "R:\\GAME.EXE").is_err());
        assert!(f.exists(), "an unlisted game is not touched");
        assert_eq!(settings_file(&r, "R:\\GAME.EXE"), None);
    }

    #[test]
    fn the_program_name_is_matched_in_any_case() {
        let r = root("case");
        put(&r, b"x");
        assert!(offer(&r, "c:\\x\\kc utimate masters.EXE"));
    }
}
