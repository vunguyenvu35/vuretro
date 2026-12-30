//! Which of the programs of an unpacked game is the one to start (REQ-WIZA-14, RULE-WIZA-04..06),
//! and which programs and folders are never the game (REQ-WIZA-55, RULE-WIZA-05). Pure: names and
//! sizes only; nothing is opened. The installer path (`rank_installed`) and the archive path
//! (`decide`) both rank with this, so the two agree.

/// Where a program stands, the likeliest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// Its name is like the game's.
    NameLike,
    Other,
    /// A launcher, updater, config tool...: above the helpers, not excluded.
    Demoted,
    /// Its name only looks like a helper's (`Dispatch`, `Patchwork`).
    Doubtful,
    Helper,
}

/// A program as ranking sees it: its path from the game's folder (with `/`) and its size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub rel: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ranked {
    pub rel: String,
    pub group: Group,
    pub size: u64,
}

/// Folder names (lower case, the whole name) that never hold the game, besides the scene and
/// redistributable folders of `decide::is_scene_folder`: RULE-WIZA-05. `Support` is not here.
const NEVER_FOLDERS: [&str; 15] = [
    "_commonredist",
    "commonredist",
    "_redist",
    "__installer",
    "dotnet",
    "vc",
    "physx",
    "easyanticheat",
    "battleye",
    "crash",
    "crashreporter",
    "digital extras",
    "bonus",
    "soundtrack",
    "redist",
];

/// Is the folder name one that never holds the game (scene extras, redistributables, anti-cheat,
/// bonus content)? Whole name, any case.
pub fn is_never_program_folder(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    NEVER_FOLDERS.contains(&n.as_str()) || crate::archive::decide::is_scene_folder(name)
}

fn parts(rel: &str) -> impl Iterator<Item = &str> {
    rel.split(['/', '\\']).filter(|p| !p.is_empty())
}

/// Is any folder of `rel` (all but the file name) a never-program folder?
pub fn in_never_folder(rel: &str) -> bool {
    let all: Vec<&str> = parts(rel).collect();
    all.split_last()
        .map(|(_, dirs)| dirs.iter().any(|d| is_never_program_folder(d)))
        .unwrap_or(false)
}

/// The stem of the file name of `rel`, lower case.
pub fn stem_of(rel: &str) -> String {
    let file = parts(rel).last().unwrap_or("").to_ascii_lowercase();
    match file.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem.to_string(),
        _ => file,
    }
}

/// Words that make a program a helper wherever they are in its name.
const HELPER_WORDS: [&str; 28] = [
    "unins",
    "uninst",
    "setup",
    "install",
    "update",
    "patch",
    "config",
    "readme",
    "dxsetup",
    "vcredist",
    "redist",
    "idriver",
    "isbew",
    "ikernel",
    "msiexec",
    "crashpad",
    "crashhandler",
    "crashreport",
    "crashsender",
    "bssndrpt",
    "dxwebsetup",
    "oalinst",
    "vc_redist",
    "notification_helper",
    "unarc",
    "beservice",
    "beclient",
    "easyanticheat",
];

/// Names that make a program a helper when they start it (a short word in the middle of a
/// real name does not).
const HELPER_STARTS: [&str; 5] = ["dotnetfx", "ndp", "physx", "xnafx", "7z"];

/// Is `rel` in a folder of an installer's own engine?
fn in_engine_folder(rel: &str) -> bool {
    let all: Vec<&str> = parts(rel).collect();
    all.split_last().is_some_and(|(_, dirs)| {
        dirs.iter().any(|d| {
            let d = d.to_ascii_lowercase();
            d == "common files" || d == "installer" || d.starts_with("installshield")
        })
    })
}

/// A helper, not the game: an uninstaller, a setup, a redistributable, a crash reporter, or the
/// engine of an installer (`Common Files`...). By the file name and the folders of `rel`.
pub fn is_helper(rel: &str) -> bool {
    let name = stem_of(rel);
    in_engine_folder(rel)
        || name.starts_with("newshortcut")
        || HELPER_WORDS.iter().any(|h| name.contains(h))
        || HELPER_STARTS.iter().any(|h| name.starts_with(h))
}

/// Whether a program can be ruled out as the game by its path below the game's folder: only such
/// a one is dropped or refused. Stricter than `is_helper`, which finds "patch" in `Dispatch.exe`
/// and only lowers the rank.
pub fn surely_no_game(rel: &str) -> bool {
    const STARTS: [&str; 21] = [
        "unins",
        "vcredist",
        "vc_redist",
        "dxsetup",
        "dxwebsetup",
        "dotnetfx",
        "oalinst",
        "unitycrashhandler",
        "crashpad",
        "crashhandler",
        "crashreport",
        "crashsender",
        "easyanticheat",
        "beservice",
        "beclient",
        "msiexec",
        "idriver",
        "isbew",
        "ikernel",
        "physx",
        "xnafx",
    ];
    const INSTALLERS: [&str; 5] = ["setup", "install", "installer", "uninstall", "uninstaller"];
    // these say it only when the name holds nothing else but what stands beside a version
    const UPKEEP: [&str; 6] = ["patch", "patcher", "update", "updater", "config", "readme"];
    const VERSION: [&str; 4] = ["x", "v", "win", "bit"];

    if in_engine_folder(rel) {
        return true;
    }
    let stem = stem_of(rel);
    let words: Vec<&str> = stem
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .collect();
    // `NDP472...`: .NET, by its number
    let net = stem
        .strip_prefix("ndp")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
    STARTS.iter().any(|s| stem.starts_with(s))
        || net
        || stem.contains("prereqsetup")
        || words.iter().any(|w| INSTALLERS.contains(w))
        || (words.iter().any(|w| UPKEEP.contains(w))
            && words
                .iter()
                .all(|w| UPKEEP.contains(w) || VERSION.contains(w)))
}

/// How sure it is that a program is a helper and not the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Helper {
    /// Never the game.
    Surely,
    /// The word stands by itself in the name (`GameConfig`), beside nothing but the game's name or
    /// a common word (`autopatch`), or it is a known tool: no game in an archive.
    Likely,
    /// The word is a part of a longer one (`Patchwork`): it may be the game.
    LooksLike,
    No,
}

/// How sure it is that the program `rel` is a helper of the game `game` (empty: not known). One
/// whose name only looks like a helper's is none when the game has that name.
pub fn how_helper(rel: &str, game: &str) -> Helper {
    // words that real names have in them: disPATCH, PATCHwork, lUNARCommander, CONFIGurator
    const IN_NAMES: [&str; 3] = ["patch", "config", "unarc"];
    if surely_no_game(rel) {
        return Helper::Surely;
    }
    if !is_helper(rel) {
        return Helper::No;
    }
    let stem = stem_of(rel);
    let known = stem.starts_with("newshortcut")
        || HELPER_STARTS.iter().any(|h| stem.starts_with(h))
        || HELPER_WORDS
            .iter()
            .any(|h| stem.contains(h) && !IN_NAMES.contains(h));
    let by_itself = words_of(rel)
        .iter()
        .any(|w| w == "patcher" || IN_NAMES.contains(&w.as_str()));
    // what is beside the word, in names that are one word of small letters
    const COMMON: [&str; 14] = [
        "v", "x", "w", "game", "auto", "hot", "win", "d3d", "dx", "video", "sound", "input", "key",
        "my",
    ];
    let (name, game_flat) = (flat(&stem), flat(game));
    let of_the_game = IN_NAMES.iter().any(|w| {
        let beside = name.replacen(w, "", 1);
        let beside = beside.trim_end_matches(|c: char| c.is_ascii_digit());
        beside != name && (COMMON.contains(&beside) || (beside.len() >= 3 && beside == game_flat))
    });
    if known || by_itself || of_the_game {
        Helper::Likely
    } else if has_name_of(rel, game) {
        Helper::No
    } else {
        Helper::LooksLike
    }
}

/// Whether a program has the name of the game: the game's name starts with it (from any of its
/// words on), or it is the game's name with something that is no helper's word
/// (`Dispatch-Win64-Shipping`).
fn has_name_of(rel: &str, game: &str) -> bool {
    let (name, game_flat) = (flat(&stem_of(rel)), flat(game));
    if name.len() < 3 || game_flat.len() < 3 {
        return false;
    }
    let words: Vec<String> = game
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(flat)
        .collect();
    let rest = name.replace(&game_flat, " ");
    (0..words.len()).any(|i| words[i..].concat().starts_with(&name))
        || (rest != name && !HELPER_WORDS.iter().any(|h| rest.contains(h)))
}

/// The words of a program's name, lower case: split where it is no letter and where a capital
/// begins a word (`BBCFConfig`: bbcf, config).
fn words_of(rel: &str) -> Vec<String> {
    let file = parts(rel).last().unwrap_or("");
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    let chars: Vec<char> = stem.chars().collect();
    let mut words = vec![String::new()];
    for (i, c) in chars.iter().enumerate() {
        let after_small = i > 0 && chars[i - 1].is_lowercase();
        let before_small = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
        if !c.is_alphabetic() || (c.is_uppercase() && (after_small || before_small)) {
            words.push(String::new());
        }
        if c.is_alphabetic() {
            if let Some(w) = words.last_mut() {
                w.extend(c.to_lowercase());
            }
        }
    }
    words.retain(|w| !w.is_empty());
    words
}

/// A redistributable, an uninstaller or the like: never an installer of the game, though its
/// name may say setup.
pub fn is_redistributable(stem: &str) -> bool {
    const WORDS: [&str; 13] = [
        "unins",
        "uninst",
        "vcredist",
        "vc_redist",
        "redist",
        "dxsetup",
        "dxwebsetup",
        "oalinst",
        "isbew",
        "ikernel",
        "idriver",
        "msiexec",
        "easyanticheat",
    ];
    let s = stem.to_ascii_lowercase();
    WORDS.iter().any(|w| s.contains(w))
        || ["dotnet", "ndp", "physx", "xnafx"]
            .iter()
            .any(|w| s.starts_with(w))
}

const DEMOTE_WORDS: [&str; 11] = [
    "launcher",
    "launch",
    "bootstrap",
    "updater",
    "patcher",
    "autorun",
    "config",
    "settings",
    "options",
    "crash",
    "report",
];

/// A launcher, bootstrapper, updater, configuration tool or crash reporter by its stem.
pub fn is_demoted(stem: &str) -> bool {
    demoted_for(stem, "")
}

/// As `is_demoted`, except for a word that is in the game's own name (`Crash Bandicoot`).
fn demoted_for(stem: &str, game_flat: &str) -> bool {
    let s = stem.to_ascii_lowercase();
    DEMOTE_WORDS
        .iter()
        .any(|w| s.contains(w) && !game_flat.contains(w))
}

fn flat(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase()
}

fn depth(rel: &str) -> usize {
    parts(rel).count().saturating_sub(1)
}

/// How many folders a program may sit below the shallowest one and still count as near the top.
pub const NEAR: usize = 2;

/// Is the program near the top of the others (REQ-WIZA-14 item 2)?
pub fn is_near(rel: &str, shallowest: usize) -> bool {
    depth(rel) - shallowest.min(depth(rel)) <= NEAR
}

/// The depth of the shallowest of the programs.
pub fn shallowest(programs: &[Program]) -> usize {
    programs.iter().map(|p| depth(&p.rel)).min().unwrap_or(0)
}

/// Every program, the likeliest game first: group (name like the game's, other, demoted,
/// doubtful, helper), then near the top before deep ones (depth counted from the shallowest program), then
/// the biggest, then the name (the last one first, as the installer path always did).
pub fn rank_programs(programs: &[Program], game: &str) -> Vec<Ranked> {
    let game_flat = flat(game);
    let top = shallowest(programs);
    let mut out: Vec<(Ranked, bool)> = programs
        .iter()
        .map(|p| {
            let stem = stem_of(&p.rel);
            let how = how_helper(&p.rel, game);
            let group = if matches!(how, Helper::Surely | Helper::Likely) {
                Group::Helper
            } else if how == Helper::LooksLike {
                Group::Doubtful
            } else if demoted_for(&stem, &game_flat) {
                Group::Demoted
            } else {
                let n = flat(&stem);
                // a stem of one or two letters is in too many names to say anything
                if n.len() >= 3
                    && !game_flat.is_empty()
                    && (game_flat.contains(&n) || n.contains(&game_flat))
                {
                    Group::NameLike
                } else {
                    Group::Other
                }
            };
            (
                Ranked {
                    rel: p.rel.clone(),
                    group,
                    size: p.size,
                },
                is_near(&p.rel, top),
            )
        })
        .collect();
    out.sort_by(|(a, na), (b, nb)| {
        a.group
            .cmp(&b.group)
            .then(nb.cmp(na))
            .then(b.size.cmp(&a.size))
            .then(b.rel.cmp(&a.rel))
    });
    out.into_iter().map(|(r, _)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progs(items: &[(&str, u64)]) -> Vec<Program> {
        items
            .iter()
            .map(|(r, s)| Program {
                rel: r.to_string(),
                size: *s,
            })
            .collect()
    }

    fn order(items: &[(&str, u64)], game: &str) -> Vec<String> {
        rank_programs(&progs(items), game)
            .into_iter()
            .map(|r| r.rel)
            .collect()
    }

    #[test]
    fn folders_that_never_hold_the_game_are_known_in_any_case() {
        for n in [
            "Crack",
            "FIX",
            "CODEX",
            "SKiDROW",
            "Redist",
            "_CommonRedist",
            "CommonRedist",
            "__Installer",
            "DotNet",
            "VC",
            "PhysX",
            "EasyAntiCheat",
            "BattlEye",
            "Crash",
            "CrashReporter",
            "Digital Extras",
            "Bonus",
            "Soundtrack",
            "Common Files",
            "InstallShield Installation Information",
        ] {
            assert!(is_never_program_folder(n), "{n}");
        }
        // `Support` is not on the list: some games keep real code there
        for n in [
            "Support",
            "Game",
            "Binaries",
            "Data",
            "vcpkg",
            "Update Game",
        ] {
            assert!(!is_never_program_folder(n), "{n}");
        }
    }

    #[test]
    fn a_program_under_such_a_folder_is_never_the_game_but_a_file_named_so_is_not_a_folder() {
        assert!(in_never_folder("Crack/Game.exe"));
        assert!(in_never_folder("Game/redist/vc.exe"));
        assert!(in_never_folder("a/Digital Extras/b/x.exe"));
        assert!(!in_never_folder("Crack.exe"));
        assert!(!in_never_folder("Game/Game.exe"));
        assert!(!in_never_folder("Game.exe"));
    }

    #[test]
    fn the_helpers_of_the_installer_path_are_still_helpers() {
        for n in [
            "unins000.exe",
            "Uninstall.exe",
            "setup.exe",
            "Install.exe",
            "update.exe",
            "patch.exe",
            "config.exe",
            "readme.exe",
            "dxsetup.exe",
            "vcredist_x64.exe",
            "idriver.exe",
            "isbew64.exe",
            "ikernel.exe",
            "msiexec.exe",
            "Common Files/x/game.exe",
            "Installer/{GUID}/NewShortcut1.exe",
        ] {
            assert!(is_helper(n), "{n}");
        }
        for n in ["BBCF.exe", "Game.exe", "Launcher.exe", "mindpalace.exe"] {
            assert!(!is_helper(n), "{n}");
        }
    }

    /// RULE-WIZA-05: one test per added helper name (a hypothesis until a real archive shows it).
    #[test]
    fn each_added_helper_name_is_a_helper() {
        for n in [
            "crashpad_handler.exe",
            "UnityCrashHandler32.exe",
            "UnityCrashHandler64.exe",
            "CrashReportClient.exe",
            "CrashReporter.exe",
            "crashsender.exe",
            "BsSndRpt.exe",
            "dotnetfx35.exe",
            "NDP472-KB4054530-x86-x64-AllOS-ENU.exe",
            "dxwebsetup.exe",
            "oalinst.exe",
            "PhysX_9.21.0713_SystemSoftware.exe",
            "vc_redist.x64.exe",
            "xnafx40_redist.msi",
            "EasyAntiCheat_Setup.exe",
            "EasyAntiCheat.exe",
            "BEService.exe",
            "BEClient.exe",
            "notification_helper.exe",
            "7z.exe",
            "unarc.exe",
        ] {
            assert!(is_helper(n), "{n}");
        }
        // a game whose name only contains a short helper word in the middle is not one
        for n in ["mind.exe", "Andpoint.exe", "Game7zip.exe"] {
            assert!(!is_helper(n), "{n}");
        }
    }

    #[test]
    fn a_game_named_like_a_helper_is_first_when_the_game_has_its_name() {
        for (program, game) in [
            ("G/Dispatch.exe", "Dispatch"),
            ("G/Dispatch-Win64-Shipping.exe", "Dispatch"),
            ("G/Patchwork.exe", "Patchwork Deluxe"),
            ("G/LunarCommander.exe", "Lunar Commander"),
            ("G/Configurator.exe", "The Configurator"),
        ] {
            let o = order(&[("G/Editor.exe", 900), (program, 10)], game);
            assert_eq!(o[0], program, "{game}");
        }
        // what helps the game stays behind, also when it has the game's name in it
        for (helper, game) in [
            ("G/DispatchPatch.exe", "Dispatch"),
            ("G/FooConfig.exe", "Foo"),
            ("G/unarc.exe", "Lunar Commander"),
            ("G/DispatchSetup.exe", "Dispatch"),
        ] {
            let o = order(&[("G/Editor.exe", 1), (helper, 900)], game);
            assert_eq!(o[0], "G/Editor.exe", "{helper}");
        }
    }

    #[test]
    fn a_name_that_only_looks_like_a_helper_is_after_a_launcher_and_before_the_helpers() {
        for n in ["Dispatch.exe", "Patchwork.exe", "LunarCommander.exe"] {
            let o = order(
                &[
                    ("unins000.exe", 900),
                    ("GameConfig.exe", 800),
                    ("Launcher.exe", 700),
                    (n, 10),
                    ("Editor.exe", 5),
                ],
                "Zed",
            );
            assert_eq!(o[..3], ["Editor.exe", "Launcher.exe", n], "{n}");
        }
    }

    // DEF-1: what an installer left is ranked with this too
    #[test]
    fn a_launcher_is_before_every_name_with_a_helpers_word() {
        for n in [
            "autopatch",
            "gamepatch",
            "hotpatch",
            "vpatch",
            "xpatch",
            "patchw32",
            "gameconfig",
            "winconfig",
            "d3dconfig",
            "autoconfig",
            "mygamepatch",
            "Dispatch",
            "Configurator",
        ] {
            let exe = format!("{n}.exe");
            let o = order(&[("Launcher.exe", 1), (&exe, 900)], "Zed");
            assert_eq!(o, ["Launcher.exe", exe.as_str()], "{n}");
            let o = order(&[("FooLauncher.exe", 1), (&exe, 900)], "Foo");
            assert_eq!(o[0], "FooLauncher.exe", "{n}");
        }
    }

    #[test]
    fn launchers_and_tools_are_demoted_by_their_names() {
        for n in [
            "FooLauncher",
            "launch",
            "Bootstrap",
            "updater",
            "Patcher",
            "autorun",
            "Config",
            "settings",
            "Options",
            "CrashHandler",
            "report",
        ] {
            assert!(is_demoted(n), "{n}");
        }
        for n in ["BBCF", "Game", "Foo", "Tools"] {
            assert!(!is_demoted(n), "{n}");
        }
    }

    #[test]
    fn the_one_program_is_the_game() {
        assert_eq!(
            order(&[("BBCF.exe", 8)], "BlazBlue Centralfiction"),
            ["BBCF.exe"]
        );
        assert!(rank_programs(&[], "x").is_empty());
    }

    #[test]
    fn a_name_like_the_games_comes_before_a_bigger_program() {
        let o = order(&[("G/Bar.exe", 500), ("G/Foo.exe", 10)], "Foo");
        assert_eq!(o, ["G/Foo.exe", "G/Bar.exe"]);
        let r = rank_programs(&progs(&[("G/Bar.exe", 500), ("G/Foo.exe", 10)]), "Foo");
        assert_eq!((r[0].group, r[1].group), (Group::NameLike, Group::Other));
    }

    #[test]
    fn a_launcher_is_demoted_above_the_helpers_but_not_excluded_and_a_big_launcher_does_not_win() {
        let o = order(
            &[
                ("G/Launcher.exe", 900),
                ("G/unins000.exe", 2000),
                ("G/Game.exe", 10),
            ],
            "Zed",
        );
        assert_eq!(o, ["G/Game.exe", "G/Launcher.exe", "G/unins000.exe"]);
        // the only program is a launcher: it is still there
        assert_eq!(order(&[("L.exe", 1)], "Zed"), ["L.exe"]);
    }

    #[test]
    fn a_stem_of_one_or_two_letters_is_not_a_name_match() {
        let r = rank_programs(&progs(&[("a.exe", 5), ("zz.exe", 9)]), "Pack");
        assert!(r.iter().all(|x| x.group == Group::Other), "{r:?}");
    }

    #[test]
    fn the_name_of_the_launcher_is_not_rescued_by_the_name_match() {
        let r = rank_programs(&progs(&[("FooLauncher.exe", 50), ("Other.exe", 5)]), "Foo");
        assert_eq!(r[0].rel, "Other.exe");
        assert_eq!(r[1].group, Group::Demoted);
    }

    #[test]
    fn a_word_that_is_in_the_games_own_name_does_not_demote() {
        let r = rank_programs(
            &progs(&[("CrashBandicoot.exe", 5), ("zz.exe", 900)]),
            "Crash Bandicoot",
        );
        assert_eq!(r[0].rel, "CrashBandicoot.exe");
        assert_eq!(r[0].group, Group::NameLike);
    }

    #[test]
    fn programs_near_the_top_come_before_deep_ones_whatever_their_size() {
        let o = order(
            &[
                ("g/a/b/c/d/Editor.exe", 9000),
                ("g/Game.exe", 10),
                ("g/Tools/Srv.exe", 20),
            ],
            "Zed",
        );
        assert_eq!(o, ["g/Tools/Srv.exe", "g/Game.exe", "g/a/b/c/d/Editor.exe"]);
    }

    #[test]
    fn depth_counts_from_the_shallowest_program_not_from_the_disk() {
        // after an installer every program is deep (`Program Files/X/...`): only the difference counts
        let o = order(
            &[
                ("Program Files/X/a/b/c/Big.exe", 900),
                ("Program Files/X/Game.exe", 10),
            ],
            "Zed",
        );
        assert_eq!(o[0], "Program Files/X/Game.exe");
    }

    #[test]
    fn equal_programs_are_told_by_size_then_by_the_name_that_comes_last() {
        assert_eq!(
            order(&[("a.exe", 5), ("b.exe", 5)], "Zed"),
            ["b.exe", "a.exe"]
        );
        assert_eq!(
            order(&[("a.exe", 6), ("b.exe", 5)], "Zed"),
            ["a.exe", "b.exe"]
        );
    }
}
