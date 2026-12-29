//! Settings of a game that are known to make it stutter on a Mac that runs it translated by
//! Rosetta, put right once, for the games that are known (see `data/game_fixes.json`). Nothing is guessed: a game
//! that is not in the list is left as it is.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// A setting in an `.ini`-like file that the game writes in the Documents of the Windows user.
/// The list is in `data/game_fixes.json`: to know a game, add an entry there.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Fix {
    /// A name of the mark kept in the game's `ready` file, so that it is done once and the person
    /// can turn the setting back on afterwards.
    pub id: String,
    /// The game, for people who read the list.
    pub game: String,
    /// The program of the game (file name, any case).
    pub program: String,
    /// The file, relative to a `Documents` folder (any case).
    pub file: String,
    pub section: String,
    pub key: String,
    pub value: String,
    /// Why, for the log.
    pub why: String,
}

static FIXES: OnceLock<Vec<Fix>> = OnceLock::new();

/// Every known fix.
pub fn all() -> &'static [Fix] {
    FIXES.get_or_init(|| {
        parse(include_str!("../../data/game_fixes.json"))
            .expect("data/game_fixes.json is valid (checked by tests)")
    })
}

/// Read a data file of fixes; errors name the problem.
pub fn parse(json: &str) -> Result<Vec<Fix>, String> {
    let fixes: Vec<Fix> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let mut seen = std::collections::HashSet::new();
    for f in &fixes {
        if !seen.insert(f.id.clone()) {
            return Err(format!("duplicate fix {}", f.id));
        }
        for (name, v) in [
            ("program", &f.program),
            ("file", &f.file),
            ("section", &f.section),
            ("key", &f.key),
        ] {
            if v.trim().is_empty() {
                return Err(format!("fix {} has no {name}", f.id));
            }
        }
    }
    Ok(fixes)
}

/// A game that is started in a window of its own (no Wine virtual desktop), which the app fits to
/// the screen. The list is in `data/game_windows.json`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct OwnWindow {
    pub game: String,
    /// The program of the game (file name, any case).
    pub program: String,
    /// More arguments for the program, for a game that has a switch for its window mode.
    #[serde(default)]
    pub args: Vec<String>,
    /// The app puts the window in the middle of its display (WIN-41).
    #[serde(default)]
    pub centre: bool,
    pub why: String,
}

static WINDOWS: OnceLock<Vec<OwnWindow>> = OnceLock::new();

/// Read the data file of the games that want their own window; errors name the problem.
pub fn parse_windows(json: &str) -> Result<Vec<OwnWindow>, String> {
    let list: Vec<OwnWindow> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    match list.iter().find(|w| w.program.trim().is_empty()) {
        Some(w) => Err(format!("{} has no program", w.game)),
        None => Ok(list),
    }
}

fn windows() -> &'static [OwnWindow] {
    WINDOWS.get_or_init(|| {
        parse_windows(include_str!("../../data/game_windows.json"))
            .expect("data/game_windows.json is valid (checked by tests)")
    })
}

/// Whether the program (a file name or a Windows path) is of a game that wants its own window.
pub fn own_window(program: &str) -> bool {
    let name = program.rsplit(['\\', '/']).next().unwrap_or(program);
    windows()
        .iter()
        .any(|w| w.program.eq_ignore_ascii_case(name))
}

/// The arguments a game that wants its own window is started with (none for most).
pub fn own_window_args(program: &str) -> Vec<String> {
    let name = program.rsplit(['\\', '/']).next().unwrap_or(program);
    windows()
        .iter()
        .find(|w| w.program.eq_ignore_ascii_case(name))
        .map(|w| w.args.clone())
        .unwrap_or_default()
}

/// Whether the window of a game that wants its own window is put in the middle of its display.
pub fn centres_window(program: &str) -> bool {
    let name = program.rsplit(['\\', '/']).next().unwrap_or(program);
    windows()
        .iter()
        .any(|w| w.centre && w.program.eq_ignore_ascii_case(name))
}

static DESKTOPS: OnceLock<Vec<OwnWindow>> = OnceLock::new();

/// Whether the program (a file name or a Windows path) is of a game that must run on the Wine
/// virtual desktop of its screen size, even if it was set up with a window frame (cnc-ddraw): a
/// game that loads `ddraw.dll` by its full path never uses the one of its folder. The list is in
/// `data/game_desktops.json`.
pub fn on_desktop(program: &str) -> bool {
    let name = program.rsplit(['\\', '/']).next().unwrap_or(program);
    DESKTOPS
        .get_or_init(|| {
            parse_windows(include_str!("../../data/game_desktops.json"))
                .expect("data/game_desktops.json is valid (checked by tests)")
        })
        .iter()
        .any(|w| w.program.eq_ignore_ascii_case(name))
}

/// The fixes that are for this program and not done yet.
pub fn pending(program: &str, marks: &[String]) -> Vec<&'static Fix> {
    let name = program.rsplit(['\\', '/']).next().unwrap_or(program);
    all()
        .iter()
        .filter(|f| f.program.eq_ignore_ascii_case(name) && !marks.contains(&f.id))
        .collect()
}

/// The file of a fix under the `drive_c/users/*/Documents` of a prefix, if the game made it.
pub fn find_file(prefix: &Path, fix: &Fix) -> Option<PathBuf> {
    let users = std::fs::read_dir(prefix.join("drive_c").join("users")).ok()?;
    for user in users.flatten() {
        for docs in ["Documents", "My Documents"] {
            if let Some(f) = super::pc_recipes::find_ci(&user.path().join(docs), &fix.file) {
                return Some(f);
            }
        }
    }
    None
}

/// `text` with `key=value` in `[section]` (added where it is not); `None` when it already is.
pub fn set_ini(text: &str, section: &str, key: &str, value: &str) -> Option<String> {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<String> = text.lines().map(String::from).collect();
    let header = format!("[{section}]");
    let mut in_section = false;
    let mut section_end = None;
    for i in 0..out.len() {
        let line = out[i].trim();
        if line.starts_with('[') {
            if in_section {
                break;
            }
            in_section = line.eq_ignore_ascii_case(&header);
            if in_section {
                section_end = Some(i + 1);
            }
        } else if in_section {
            section_end = Some(i + 1);
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case(key) {
                    if v.trim() == value {
                        return None;
                    }
                    out[i] = format!("{}={value}", k.trim());
                    return Some(join(&out, eol));
                }
            }
        }
    }
    match section_end {
        Some(at) => out.insert(at, format!("{key}={value}")),
        None => {
            out.push(header);
            out.push(format!("{key}={value}"));
        }
    }
    Some(join(&out, eol))
}

fn join(lines: &[String], eol: &str) -> String {
    let mut s = lines.join(eol);
    s.push_str(eol);
    s
}

/// Put right what is known for this program, when this Mac runs it translated; the marks of what
/// was done are added to `marks` (`true` when there are new ones). A file the game has not made
/// yet is left for later.
pub fn apply(
    prefix: &Path,
    program: &str,
    translated: bool,
    marks: &mut Vec<String>,
    log: &dyn Fn(&str),
) -> bool {
    if !translated {
        return false;
    }
    let mut changed = false;
    for fix in pending(program, marks) {
        let Some(file) = find_file(prefix, fix) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        if let Some(new) = set_ini(&text, &fix.section, &fix.key, &fix.value) {
            if std::fs::write(&file, new).is_err() {
                continue;
            }
            log(&format!("Set {}={}: {}", fix.key, fix.value, fix.why));
        }
        marks.push(fix.id.clone());
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_file_is_valid_and_has_nfs13() {
        assert!(all()
            .iter()
            .any(|f| f.program == "NFS13.exe" && f.key == "Reverb"));
        assert!(parse("[]").unwrap().is_empty());
        assert!(parse("{").is_err());
        let one = r#"{"id":"a","game":"g","program":"p.exe","file":"f","section":"s","key":"k","value":"v","why":"w"}"#;
        assert!(parse(&format!("[{one},{one}]"))
            .unwrap_err()
            .contains("duplicate"));
        assert!(parse(
            &one.replace(r#""key":"k""#, r#""key":" ""#)
                .replace('{', "[{")
                .replace('}', "}]")
        )
        .is_err());
    }

    #[test]
    fn the_games_that_want_their_own_window_are_listed() {
        assert!(own_window("GGST-Win64-Shipping.exe"));
        assert!(own_window("C:\\Games\\RED\\ggst-win64-shipping.EXE"));
        assert!(!own_window("NFS13.exe") && !own_window("GAME.EXE"));
        assert!(parse_windows("{").is_err());
        assert!(parse_windows(r#"[{"game":"g","program":" ","why":"w"}]"#).is_err());
    }

    #[test]
    fn a_game_in_its_own_window_may_be_given_arguments() {
        // KC Ultimate Masters has a `-win` switch: it opens in a window whatever it saved
        assert_eq!(own_window_args("C:\\KC\\KC Utimate Masters.exe"), ["-win"]);
        assert!(own_window("KC Utimate Masters.exe"));
        // GGST and the others get none
        assert!(own_window_args("GGST-Win64-Shipping.exe").is_empty());
        assert!(own_window_args("GAME.EXE").is_empty());
        // `args` is optional in the data file
        let list = parse_windows(r#"[{"game":"g","program":"p.exe","why":"w"}]"#).unwrap();
        assert!(list[0].args.is_empty());
    }

    // W4 (WIN-41, REQ-WIN-12)
    #[test]
    fn only_guilty_gear_strive_is_put_in_the_middle_of_its_display() {
        assert!(centres_window("GGST-Win64-Shipping.exe"));
        assert!(centres_window("C:\\Games\\RED\\ggst-win64-shipping.EXE"));
        assert!(!centres_window("KC Utimate Masters.exe") && !centres_window("GAME.EXE"));
        let games: Vec<_> = windows().iter().filter(|w| w.centre).collect();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].game, "Guilty Gear -Strive-");
        // `centre` is optional in the data file
        let list = r#"[{"game":"g","program":"p.exe","why":"w"},
            {"game":"h","program":"q.exe","centre":true,"why":"w"}]"#;
        let list = parse_windows(list).unwrap();
        assert_eq!((list[0].centre, list[1].centre), (false, true));
    }

    #[test]
    fn the_games_that_need_the_virtual_desktop_are_listed() {
        assert!(on_desktop("KC Utimate Masters.exe"));
        assert!(on_desktop(
            "C:\\Program Files (x86)\\KC Utimate Masters\\kc utimate masters.EXE"
        ));
        assert!(!on_desktop("GGST-Win64-Shipping.exe") && !on_desktop("GAME.EXE"));
    }

    #[test]
    fn changes_a_key_in_its_section_only() {
        let t = "[A]\nReverb=1\n[Sound]\nMusic=8\nReverb=1\n[B]\nX=1\n";
        let n = set_ini(t, "Sound", "Reverb", "0").unwrap();
        assert_eq!(n, "[A]\nReverb=1\n[Sound]\nMusic=8\nReverb=0\n[B]\nX=1\n");
    }

    #[test]
    fn says_nothing_when_it_is_already_so() {
        assert_eq!(set_ini("[Sound]\nReverb=0\n", "Sound", "Reverb", "0"), None);
    }

    #[test]
    fn adds_the_key_or_the_section() {
        assert_eq!(
            set_ini("[Sound]\nMusic=8\n[B]\nX=1\n", "Sound", "Reverb", "0").unwrap(),
            "[Sound]\nMusic=8\nReverb=0\n[B]\nX=1\n"
        );
        assert_eq!(
            set_ini("[B]\nX=1\n", "Sound", "Reverb", "0").unwrap(),
            "[B]\nX=1\n[Sound]\nReverb=0\n"
        );
    }

    #[test]
    fn keeps_windows_line_ends() {
        let n = set_ini("[Sound]\r\nReverb=1\r\n", "Sound", "Reverb", "0").unwrap();
        assert_eq!(n, "[Sound]\r\nReverb=0\r\n");
    }

    #[test]
    fn a_fix_is_for_its_program_and_done_once() {
        let m = vec![];
        assert_eq!(pending(r"C:\Games\nfs13.EXE", &m).len(), 1);
        assert!(pending("other.exe", &m).is_empty());
        assert!(pending("NFS13.exe", &["fix:nfs13-reverb".to_string()]).is_empty());
    }

    #[test]
    fn applies_once_to_the_file_the_game_made() {
        let dir = std::env::temp_dir().join(format!("vuretro-fix-{}", std::process::id()));
        let docs =
            dir.join("drive_c/users/u/Documents/Criterion Games/Need For Speed(TM) Most Wanted");
        std::fs::create_dir_all(&docs).unwrap();
        let file = docs.join("config.NFS13Save");
        std::fs::write(&file, "[Sound]\nReverb=1\n").unwrap();
        let mut marks = vec![];
        assert!(!apply(&dir, "NFS13.exe", false, &mut marks, &|_| {}));
        assert!(apply(&dir, "NFS13.exe", true, &mut marks, &|_| {}));
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "[Sound]\nReverb=0\n"
        );
        // the person turns it back on: it is not set again
        std::fs::write(&file, "[Sound]\nReverb=1\n").unwrap();
        assert!(!apply(&dir, "NFS13.exe", true, &mut marks, &|_| {}));
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "[Sound]\nReverb=1\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
