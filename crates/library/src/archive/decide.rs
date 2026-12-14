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

    // --- step 4a ------------------------------------------------------------------------------

    fn files(items: &[&str]) -> Vec<File> {
        items
            .iter()
            .map(|p| File {
                rel: p.to_string(),
                size: 100,
            })
            .collect()
    }

    /// A probe that says "installer" for the given names and panics for a name that must never
    /// be read (REQ-WIZA-55: `.bat`, `.cmd`, `.url`, `.lnk`, `.vbs`, `.ps1`).
    fn probe_for<'a>(yes: &'a [&'a str]) -> impl Fn(&str) -> bool + 'a {
        move |rel: &str| {
            let l = rel.to_ascii_lowercase();
            for bad in [".bat", ".cmd", ".url", ".lnk", ".vbs", ".ps1"] {
                assert!(!l.ends_with(bad), "the probe was given {rel}");
            }
            yes.contains(&rel)
        }
    }

    fn decided(items: &[&str], name: &str, yes: &[&str]) -> Decision {
        decide(&files(items), name, &probe_for(yes))
    }

    fn game(root: &str, program: &str) -> Decision {
        Decision::Game {
            root: root.into(),
            program: program.into(),
            prune: vec![],
        }
    }

    #[test]
    fn the_blazblue_shaped_archive_is_an_installed_game_with_bbcf_and_nothing_is_probed() {
        let d = decided(
            &[
                "AnkerGames - Free Pre-installed PC Games.url",
                "Read Me.txt",
                "Run Me!.bat",
                "BlazBlue Centralfiction/BBCF.exe",
                "BlazBlue Centralfiction/data/a.bin",
                "BlazBlue Centralfiction/Digital Extras/x.jpg",
                "BlazBlue Centralfiction/steam_api.dll",
                "BlazBlue Centralfiction/steam_api.rne",
                "BlazBlue Centralfiction/steam_emu.ini",
            ],
            "BlazBlue Centralfiction",
            // the probe would say yes to the exe, but an installed game is never probed
            &["BlazBlue Centralfiction/BBCF.exe"],
        );
        assert_eq!(
            d,
            game(
                "BlazBlue Centralfiction",
                "BlazBlue Centralfiction/BBCF.exe"
            )
        );
    }

    #[test]
    fn an_installer_with_its_data_beside_it_is_an_installer() {
        assert_eq!(
            decided(
                &["setup.exe", "data1.cab", "data1.hdr", "readme.txt"],
                "G",
                &["setup.exe"]
            ),
            Decision::Installer {
                rel: "setup.exe".into()
            }
        );
        // a name that does not say setup, beside `.bin` payload at the top
        assert_eq!(
            decided(&["Foo.exe", "foo-1.bin", "foo-2.bin"], "G", &["Foo.exe"]),
            Decision::Installer {
                rel: "Foo.exe".into()
            }
        );
    }

    #[test]
    fn an_msi_is_an_installer_without_being_probed() {
        let d = decide(&files(&["game.msi", "readme.txt"]), "G", &|_| {
            panic!("an msi is not probed")
        });
        assert_eq!(
            d,
            Decision::Installer {
                rel: "game.msi".into()
            }
        );
    }

    #[test]
    fn a_program_whose_probe_says_unknown_is_not_an_installer_even_if_it_says_setup() {
        // a game that embeds an installer string: the probe says no
        let d = decided(
            &[
                "Game/setup_helper.exe",
                "Game/game.exe",
                "Game/a.dat",
                "Game/b.dat",
            ],
            "Game",
            &[],
        );
        assert_eq!(d, game("Game", "Game/game.exe"));
    }

    #[test]
    fn an_installer_is_never_a_helper_of_the_installed_kind() {
        // uninstallers, redistributables and the like are not installers of the game
        let d = decided(
            &[
                "unins000.exe",
                "vcredist_x64.exe",
                "dxsetup.exe",
                "readme.txt",
            ],
            "G",
            &["unins000.exe", "vcredist_x64.exe", "dxsetup.exe"],
        );
        assert_eq!(d, Decision::Nothing(Nothing::OnlyHelpers));
    }

    #[test]
    fn a_disc_image_goes_to_the_disc_flow_and_notes_beside_it_are_ignored() {
        assert_eq!(
            decided(&["game.iso", "game.nfo", "file_id.diz"], "G", &[]),
            Decision::Disc {
                rel: "game.iso".into()
            }
        );
        // two levels down is still in reach
        assert_eq!(
            decided(&["a/b/game.ISO"], "G", &[]),
            Decision::Disc {
                rel: "a/b/game.ISO".into()
            }
        );
        // a program that is only in a crack folder does not stop it
        assert_eq!(
            decided(&["game.iso", "Crack/game.exe"], "G", &[]),
            Decision::Disc {
                rel: "game.iso".into()
            }
        );
    }

    #[test]
    fn an_iso_beside_a_real_game_program_is_the_game() {
        let d = decided(
            &[
                "Game/game.exe",
                "Game/data.pak",
                "Game/x.dll",
                "Game/disc.iso",
            ],
            "Game",
            &[],
        );
        assert_eq!(d, game("Game", "Game/game.exe"));
    }

    #[test]
    fn a_disc_the_disc_flow_cannot_read_is_named() {
        for (items, ext) in [
            (&["game.mdf", "game.mds"][..], "mdf"),
            (&["a/game.mds"], "mds"),
            (&["Game.cue", "Game.bin"], "bin+cue"),
            (&["Game.cue"], "cue"),
            (&["Game.chd"], "chd"),
        ] {
            assert_eq!(
                decided(items, "G", &[]),
                Decision::Nothing(Nothing::UnsupportedDisc(ext.into())),
                "{items:?}"
            );
        }
    }

    #[test]
    fn an_archive_with_no_program_and_no_disc_has_nothing_usable() {
        assert_eq!(
            decided(&["readme.txt", "data.bin"], "G", &[]),
            Decision::Nothing(Nothing::NoProgram)
        );
        assert_eq!(
            decided(&[], "G", &[]),
            Decision::Nothing(Nothing::NoProgram)
        );
    }

    #[test]
    fn programs_that_are_all_helpers_say_so() {
        assert_eq!(
            decided(
                &["Redist/vcredist_x64.exe", "unins000.exe", "notes.txt"],
                "G",
                &[]
            ),
            Decision::Nothing(Nothing::OnlyHelpers)
        );
    }

    #[test]
    fn a_lone_program_is_not_an_installed_game_and_is_not_blamed_on_helpers() {
        // no two items beside it: the test of `is_preinstalled`
        assert_eq!(
            decided(&["Game.exe"], "Game", &[]),
            Decision::Nothing(Nothing::NoProgram)
        );
        // loose notes do not count as items beside it (REQ-WIZA-18)
        assert_eq!(
            decided(&["Game.exe", "x.url", "Read Me.txt"], "Game", &[]),
            Decision::Nothing(Nothing::NoProgram)
        );
        assert_eq!(
            decided(&["Game.exe", "data.pak", "x.dll"], "Game", &[]),
            game("", "Game.exe")
        );
    }

    #[test]
    fn installed_markers_make_the_folder_a_game_and_win_over_an_installer_beside_it() {
        for marker in [
            "unins000.dat",
            "goggame-123456.info",
            "goglog.ini",
            "steam_emu.ini",
            "steam_appid.txt",
            "x.rne",
        ] {
            let m = format!("Game/{marker}");
            let d = decided(
                &["setup.exe", "Game/game.exe", &m, "Game/data.pak"],
                "Game",
                &["setup.exe"],
            );
            assert_eq!(d, game("Game", "Game/game.exe"), "{marker}");
        }
    }

    #[test]
    fn a_scene_folder_program_is_never_the_game_nor_offered() {
        let d = decided(
            &[
                "Crack/Game.exe",
                "Game/Game.exe",
                "Game/x.dat",
                "Game/y.dat",
            ],
            "Game",
            &[],
        );
        assert_eq!(d, game("Game", "Game/Game.exe"));
        // nothing but the crack: nothing usable, and the crack is not run
        assert_eq!(
            decided(
                &["Crack/Game.exe", "Crack/a.dll", "Crack/b.dll"],
                "Game",
                &[]
            ),
            Decision::Nothing(Nothing::OnlyHelpers)
        );
        // in the question it is never a row
        let d = decided(
            &[
                "Crack/Game.exe",
                "A/a.exe",
                "A/x.dat",
                "A/y.dat",
                "B/b.exe",
                "B/x.dat",
                "B/y.dat",
            ],
            "Pack",
            &[],
        );
        let Decision::Ask(rows) = d else {
            panic!("{d:?}")
        };
        assert!(rows.iter().all(|r| !r.rel.starts_with("Crack")), "{rows:?}");
    }

    #[test]
    fn a_launcher_beside_the_game_does_not_make_it_ambiguous() {
        let items = [
            "Game/Launcher.exe",
            "Game/Foo.exe",
            "Game/a.dat",
            "Game/b.dat",
        ];
        assert_eq!(decided(&items, "Foo", &[]), game("Game", "Game/Foo.exe"));
        // no name match, but the launcher is not a candidate: the one other program is the game
        assert_eq!(decided(&items, "Zed", &[]), game("Game", "Game/Foo.exe"));
        // the launcher alone is the game
        assert_eq!(
            decided(
                &["Game/Launcher.exe", "Game/a.dat", "Game/b.dat"],
                "Zed",
                &[]
            ),
            game("Game", "Game/Launcher.exe")
        );
    }

    #[test]
    fn a_program_far_down_is_not_a_second_candidate() {
        let d = decided(
            &["g/Foo.exe", "g/a.dat", "g/b.dat", "g/a/b/c/d/Other.exe"],
            "Zed",
            &[],
        );
        assert_eq!(d, game("g", "g/Foo.exe"));
    }

    #[test]
    fn two_programs_and_a_name_that_picks_one_is_not_a_question() {
        let items = [
            "A/alpha.exe",
            "A/x.dat",
            "A/y.dat",
            "B/beta.exe",
            "B/x.dat",
            "B/y.dat",
        ];
        assert_eq!(decided(&items, "Alpha", &[]), game("", "A/alpha.exe"));
    }

    #[test]
    fn two_programs_and_no_name_to_tell_them_is_a_question_with_one_preselected() {
        let items = [
            "A/alpha.exe",
            "A/x.dat",
            "A/y.dat",
            "B/beta.exe",
            "B/x.dat",
            "B/y.dat",
        ];
        let Decision::Ask(rows) = decided(&items, "Pack", &[]) else {
            panic!()
        };
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.iter().filter(|r| r.preselected).count(), 1);
        assert!(
            rows[0].preselected,
            "the likeliest is first and preselected"
        );
        assert!(rows.iter().all(|r| r.what == Pick::Program));
    }

    #[test]
    fn an_installer_and_a_game_together_are_a_question_installer_first() {
        let Decision::Ask(rows) = decided(
            &["setup.exe", "Game/game.exe", "Game/a.dat", "Game/b.dat"],
            "Game",
            &["setup.exe"],
        ) else {
            panic!()
        };
        assert_eq!(rows[0].rel, "setup.exe");
        assert_eq!(rows[0].what, Pick::Installer);
        assert!(rows[0].preselected);
        assert_eq!(rows[1].rel, "Game/game.exe");
        assert_eq!(rows[1].what, Pick::Program);
        assert!(!rows[1].preselected);
    }

    #[test]
    fn two_installers_are_a_question() {
        let Decision::Ask(rows) = decided(
            &["a/setup.exe", "b/setup.exe"],
            "G",
            &["a/setup.exe", "b/setup.exe"],
        ) else {
            panic!()
        };
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.what == Pick::Installer));
    }

    #[test]
    fn the_question_never_has_more_than_five_rows() {
        let mut items: Vec<String> = Vec::new();
        for i in 0..8 {
            items.push(format!("g{i}/p{i}.exe"));
            items.push(format!("g{i}/x.dat"));
            items.push(format!("g{i}/y.dat"));
        }
        let refs: Vec<&str> = items.iter().map(String::as_str).collect();
        let Decision::Ask(rows) = decided(&refs, "Pack", &[]) else {
            panic!()
        };
        assert_eq!(rows.len(), 5);
        assert_eq!(rows.iter().filter(|r| r.preselected).count(), 1);
    }

    #[test]
    fn at_most_eight_files_are_probed_and_only_exes_that_look_like_installers() {
        use std::cell::RefCell;
        let calls = RefCell::new(Vec::<String>::new());
        let mut items: Vec<String> = (0..12).map(|i| format!("s{i}/setup.exe")).collect();
        items.push("Game/game.exe".into());
        items.push("Run Me!.bat".into());
        let fs: Vec<File> = items
            .iter()
            .map(|p| File {
                rel: p.clone(),
                size: 1,
            })
            .collect();
        let probe = |rel: &str| {
            assert!(!rel.ends_with(".bat"));
            calls.borrow_mut().push(rel.to_string());
            false
        };
        let _ = decide(&fs, "G", &probe);
        let calls = calls.borrow();
        assert!(calls.len() <= 8, "{calls:?}");
        assert!(calls.iter().all(|c| c.ends_with("setup.exe")), "{calls:?}");
    }

    #[test]
    fn a_bat_a_url_and_the_like_are_never_read_in_the_whole_decision() {
        // BlazBlue also has one: the panicking probe would have failed any call with it
        for ext in ["bat", "cmd", "url", "lnk", "vbs", "ps1"] {
            let name = format!("Run Me!.{ext}");
            let d = decided(&["Setup.exe", &name, "data1.cab"], "G", &["Setup.exe"]);
            assert_eq!(
                d,
                Decision::Installer {
                    rel: "Setup.exe".into()
                },
                "{ext}"
            );
        }
    }

    #[test]
    fn the_top_loose_notes_are_pruned_from_a_game_at_the_top() {
        let d = decided(
            &[
                "Game.exe",
                "data/a.pak",
                "data/b.pak",
                "Read Me.txt",
                "x.url",
                "Crack/c.exe",
            ],
            "Game",
            &[],
        );
        let Decision::Game {
            root,
            program,
            mut prune,
        } = d
        else {
            panic!("{d:?}")
        };
        prune.sort();
        assert_eq!((root.as_str(), program.as_str()), ("", "Game.exe"));
        assert_eq!(prune, ["Crack", "Read Me.txt", "x.url"]);
    }

    #[test]
    fn the_name_is_the_game_folder_when_it_says_something() {
        assert_eq!(
            propose_name(
                Some("BlazBlue Centralfiction"),
                "BlazBlue-Centralfiction-AnkerGames"
            ),
            "BlazBlue Centralfiction"
        );
        assert_eq!(propose_name(Some("Game X. "), "zzz"), "Game X");
    }

    #[test]
    fn an_unhelpful_folder_falls_back_to_the_archive_name_without_its_tails() {
        for folder in [
            None,
            Some("Game"),
            Some("game"),
            Some("Files"),
            Some("Setup"),
            Some("INSTALL"),
            Some("CODEX"),
            Some("SKIDROW"),
            Some("PLAZA"),
        ] {
            assert_eq!(
                propose_name(folder, "BlazBlue-Centralfiction-AnkerGames"),
                "BlazBlue Centralfiction",
                "{folder:?}"
            );
        }
    }

    #[test]
    fn the_release_tags_come_off_the_archive_name() {
        for (stem, want) in [
            ("Cool_Game-FitGirl", "Cool Game"),
            ("Cool Game [FitGirl Repack]", "Cool Game"),
            ("Some.Game.v1.2.3-GOG", "Some Game"),
            ("Some.Game-GOG-Rip", "Some Game"),
            ("Game_Name_Build_12345", "Game Name"),
            ("Big-Game-unpackgames", "Big Game"),
            ("Big-Game-unpackgames.com", "Big Game"),
            ("Big Game-Repack", "Big Game"),
            ("Big_Game-ElAmigos", "Big Game"),
            ("Big_Game-Portable", "Big Game"),
            ("Big.Game-www.site.com", "Big Game"),
            ("Big Game.", "Big Game"),
        ] {
            assert_eq!(propose_name(None, stem), want, "{stem}");
        }
    }

    #[test]
    fn the_name_is_never_empty() {
        assert_eq!(propose_name(None, ""), "Game");
        assert_eq!(propose_name(None, "-GOG"), "Game");
        assert_eq!(propose_name(Some("."), ""), "Game");
        assert_eq!(propose_name(Some("Game"), "Game"), "Game");
    }
}
