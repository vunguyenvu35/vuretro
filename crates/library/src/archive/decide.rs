//! The pure decisions about what an unpacked archive holds (WIZ-ARCHIVE). Step 1b: `game_root`,
//! the folder that is the game when an archive has loose notes and a folder (RULE-WIZA-07,
//! REQ-WIZA-18). Nothing here opens, reads or runs a file: it works on names only (REQ-WIZA-55).

/// One file of an unpacked archive: its path from the archive's top, with `/`, and its size.
/// Folders are implied by the paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub rel: String,
    pub size: u64,
}

/// The choice of `game_root`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRoot {
    /// The folder that is the game, from the archive's top (`a/b`); empty when it is the top.
    pub rel: String,
    /// Only when `rel` is empty: names at the top that are not part of the game (loose notes,
    /// scene or redistributable folders) and are removed before the move, never opened.
    pub prune: Vec<String>,
}

/// Loose files that are never part of a game (notes, links, scripts, pictures).
pub const IGNORED: [&str; 14] = [
    "url", "txt", "nfo", "diz", "bat", "cmd", "sfv", "md5", "jpg", "jpeg", "png", "lnk", "vbs",
    "ps1",
];

/// Whether a loose file is one of the ignored kinds (by its extension, case-insensitive).
pub fn is_ignored_file(name: &str) -> bool {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => {
            IGNORED.contains(&ext.to_ascii_lowercase().as_str())
        }
        _ => false,
    }
}

/// Folder names (lower case, the whole name) of scene releases' cracks, fixes and updates.
const SCENE_FOLDERS: [&str; 10] = [
    "crack",
    "fix",
    "update",
    "patch",
    "codex",
    "skidrow",
    "plaza",
    "reloaded",
    "hi2u",
    "onlinefix",
];

/// Whether a folder name is a scene or redistributable folder (case-insensitive). The scene names
/// match the whole name; the redistributable and installer families match by what they start
/// with or hold, so `Support` or `Update Game` are not taken for one.
pub fn is_scene_folder(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    SCENE_FOLDERS.contains(&n.as_str())
        || n.contains("redist")
        || n == "common files"
        || n == "installer"
        || n.starts_with("installshield")
}

/// How deep `game_root` follows single folders.
const MAX_DESCENT: usize = 3;

/// The folder of an unpacked archive that is the game: loose notes and scene folders are set
/// aside, and while exactly one real folder remains and no program sits at that level, that
/// folder is the game (at most three levels). Otherwise the top is the game, and the names to
/// remove from it are given. A scene-named folder is only set aside when something real is
/// beside it: a game that lives in one is kept.
pub fn game_root(files: &[File]) -> GameRoot {
    let mut rel = String::new();
    for depth in 0..=MAX_DESCENT {
        let mut loose: Vec<&str> = Vec::new();
        let mut dirs: Vec<&str> = Vec::new();
        for f in files {
            let inside = if rel.is_empty() {
                Some(f.rel.as_str())
            } else {
                f.rel
                    .strip_prefix(rel.as_str())
                    .and_then(|r| r.strip_prefix('/'))
            };
            let Some(inside) = inside.filter(|i| !i.is_empty()) else {
                continue;
            };
            match inside.split_once('/') {
                Some((dir, _)) => {
                    if !dirs.contains(&dir) {
                        dirs.push(dir);
                    }
                }
                None => loose.push(inside),
            }
        }
        let real_files: Vec<&str> = loose
            .iter()
            .copied()
            .filter(|n| !is_ignored_file(n))
            .collect();
        let (scene, real): (Vec<&str>, Vec<&str>) =
            dirs.iter().copied().partition(|d| is_scene_folder(d));
        let nothing_real = real.is_empty() && real_files.is_empty();
        // a scene-named folder with nothing real beside it is the candidate itself
        let candidates: &[&str] = if nothing_real { &scene } else { &real };
        let has_program = real_files
            .iter()
            .any(|n| n.to_ascii_lowercase().ends_with(".exe"));
        if let ([one], false, true) = (candidates, has_program, depth < MAX_DESCENT) {
            rel = if rel.is_empty() {
                one.to_string()
            } else {
                format!("{rel}/{one}")
            };
            continue;
        }
        let mut prune = Vec::new();
        if rel.is_empty() {
            prune.extend(
                loose
                    .iter()
                    .filter(|n| is_ignored_file(n))
                    .map(|n| n.to_string()),
            );
            if !nothing_real {
                prune.extend(scene.iter().map(|d| d.to_string()));
            }
        }
        return GameRoot { rel, prune };
    }
    unreachable!("the loop returns at its last level")
}

// --- step 4a: what the unpacked archive holds (REQ-WIZA-13 to 16, 19, 55) ------------------------

/// What the person is asked to pick between (4b): the kind of a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Installer,
    Program,
    Disc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub rel: String,
    pub what: Pick,
    pub preselected: bool,
}

/// Why nothing usable was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Nothing {
    /// No `.exe` or `.msi` at all.
    NoProgram,
    /// Programs exist but none is a game (helpers, scene or redistributable folders, or alone).
    OnlyHelpers,
    /// A disc image the disc flow cannot read (`bin+cue`, `mdf`, `chd`...).
    UnsupportedDisc(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// An installed game: its folder (empty: the top), the program (from the top), and the
    /// names to remove from the top before the move.
    Game {
        root: String,
        program: String,
        prune: Vec<String>,
    },
    Installer {
        rel: String,
    },
    Disc {
        rel: String,
    },
    /// At most 5, the likeliest first, one preselected.
    Ask(Vec<Choice>),
    Nothing(Nothing),
}

/// Decide what an unpacked archive holds, in the order of the design (4.2): disc, installed
/// markers, installer, game, ask, nothing. `probe(rel)` says whether the file has an installer's
/// signature; it is only given `.exe` names that look like installers, never a name that is
/// never read (`.bat`, `.url`...).
pub fn decide(_files: &[File], _game_name: &str, _probe: &dyn Fn(&str) -> bool) -> Decision {
    todo!("4a")
}

/// The proposed name of the game (RULE-WIZA-08): the game's folder when it says something, else
/// the archive's name with the release tags taken off; never empty.
pub fn propose_name(_top_folder: Option<&str>, _archive_stem: &str) -> String {
    todo!("4a")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(paths: &[&str]) -> Vec<File> {
        paths
            .iter()
            .map(|p| File {
                rel: p.to_string(),
                size: 1,
            })
            .collect()
    }

    fn root(paths: &[&str]) -> (String, Vec<String>) {
        let r = game_root(&tree(paths));
        let mut prune = r.prune;
        prune.sort();
        (r.rel, prune)
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn ignored_files_are_known_by_their_extension_in_any_case() {
        for n in [
            "a.url",
            "Read Me.txt",
            "Run Me!.bat",
            "x.NFO",
            "f.diz",
            "a.sfv",
            "a.md5",
            "p.JPG",
            "p.jpeg",
            "p.png",
            "a.lnk",
            "a.vbs",
            "a.ps1",
            "a.cmd",
        ] {
            assert!(is_ignored_file(n), "{n}");
        }
        for n in [
            "BBCF.exe",
            "steam_emu.ini",
            "data.bin",
            "txt",
            "a.txt.exe",
            "noext",
            ".hidden",
        ] {
            assert!(!is_ignored_file(n), "{n}");
        }
    }

    #[test]
    fn scene_and_redistributable_folders_are_known_in_any_case() {
        for n in [
            "Crack",
            "CRACK",
            "fix",
            "Update",
            "patch",
            "CODEX",
            "SKiDROW",
            "PLAZA",
            "Reloaded",
            "HI2U",
            "OnlineFix",
            "Redist",
            "_Redist",
            "redistributable",
            "VCRedist",
            "Common Files",
            "Installer",
            "InstallShield Installation Information",
        ] {
            assert!(is_scene_folder(n), "{n}");
        }
        for n in [
            "BlazBlue Centralfiction",
            "data",
            "Digital Extras",
            "Support",
            "Update Game",
        ] {
            assert!(!is_scene_folder(n), "{n}");
        }
    }

    #[test]
    fn the_blazblue_layout_gives_the_game_folder() {
        let (rel, prune) = root(&[
            "AnkerGames - Free Pre-installed PC Games.url",
            "Read Me.txt",
            "Run Me!.bat",
            "BlazBlue Centralfiction/BBCF.exe",
            "BlazBlue Centralfiction/data/a.bin",
            "BlazBlue Centralfiction/Digital Extras/x.jpg",
            "BlazBlue Centralfiction/steam_api.dll",
            "BlazBlue Centralfiction/steam_api.rne",
            "BlazBlue Centralfiction/steam_emu.ini",
        ]);
        assert_eq!(rel, "BlazBlue Centralfiction");
        assert!(prune.is_empty(), "nothing is pruned inside the game folder");
    }

    #[test]
    fn one_folder_alone_is_the_game() {
        assert_eq!(root(&["g/a.exe", "g/data/b.bin"]), ("g".into(), vec![]));
    }

    #[test]
    fn a_scene_folder_beside_the_game_folder_does_not_stop_the_descent() {
        let (rel, _) = root(&["Game/a.exe", "Game/b.dat", "Crack/a.exe", "REDIST/vc.exe"]);
        assert_eq!(rel, "Game");
    }

    #[test]
    fn files_at_the_top_make_the_top_the_game_and_the_loose_ones_are_pruned() {
        let (rel, prune) = root(&[
            "GAME.EXE",
            "data/x.bin",
            "Read Me.txt",
            "a.url",
            "Crack/c.exe",
            "Redist/v.exe",
        ]);
        assert_eq!(rel, "");
        assert_eq!(prune, names(&["Crack", "Read Me.txt", "Redist", "a.url"]));
    }

    #[test]
    fn a_program_at_the_top_stops_the_descent_even_with_one_folder() {
        let (rel, prune) = root(&["Game.exe", "data/a.bin", "data/b.bin"]);
        assert_eq!((rel.as_str(), prune.len()), ("", 0));
    }

    #[test]
    fn two_real_folders_make_the_top_the_game() {
        let (rel, prune) = root(&["a/x.exe", "b/y.bin", "notes.txt"]);
        assert_eq!(rel, "");
        assert_eq!(prune, names(&["notes.txt"]));
    }

    #[test]
    fn only_loose_files_make_the_top_the_game_and_ignored_ones_are_pruned() {
        let (rel, prune) = root(&["a.exe", "b.dat", "c.txt"]);
        assert_eq!(rel, "");
        assert_eq!(prune, names(&["c.txt"]));
        // only ignored files: nothing to descend into, the top it is
        assert_eq!(root(&["a.txt", "b.url"]).0, "");
    }

    #[test]
    fn nested_single_folders_are_followed_up_to_three_levels() {
        assert_eq!(root(&["a/b/g/x.exe", "a/b/g/y.dat"]).0, "a/b/g");
        assert_eq!(root(&["a/b/c/g/x.exe", "a/b/c/g/y.dat"]).0, "a/b/c");
        assert_eq!(root(&["x.txt", "a/readme.nfo", "a/b/g/x.exe"]).0, "a/b/g");
    }

    #[test]
    fn the_descent_stops_at_a_level_that_has_a_program() {
        assert_eq!(root(&["a/b/x.exe", "a/b/y.dat", "a/z.exe"]).0, "a");
        assert_eq!(root(&["a/x.EXE", "a/data/y.dat"]).0, "a");
    }

    #[test]
    fn folder_names_that_differ_only_in_case_are_two_folders() {
        assert_eq!(root(&["Game/a.exe", "game/b.exe"]), ("".into(), vec![]));
        // and a scene folder is known in any case, so the descent still happens
        assert_eq!(root(&["Game/a.exe", "cRaCk/b.exe"]).0, "Game");
    }

    #[test]
    fn a_folder_named_like_a_scene_folder_that_holds_the_game_is_the_game() {
        // nothing else real is beside it: it is not dropped, its content is the game
        assert_eq!(root(&["Fix/a.exe", "Fix/b.dat", "a.txt"]).0, "Fix");
        // two of them and nothing else: the top, and nothing is pruned (it would empty the game)
        let (rel, prune) = root(&["Crack/a.exe", "Update/b.exe"]);
        assert_eq!(rel, "");
        assert!(prune.is_empty(), "{prune:?}");
    }

    #[test]
    fn an_empty_archive_is_the_top() {
        assert_eq!(root(&[]), ("".into(), vec![]));
    }
}
