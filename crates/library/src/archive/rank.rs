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

/// Is the folder name one that never holds the game (scene extras, redistributables, anti-cheat,
/// bonus content)? Whole name, any case.
pub fn is_never_program_folder(_name: &str) -> bool {
    todo!("4a")
}

/// Is any folder of `rel` (all but the file name) a never-program folder?
pub fn in_never_folder(_rel: &str) -> bool {
    todo!("4a")
}

/// A helper, not the game: an uninstaller, a setup, a redistributable, a crash reporter, or the
/// engine of an installer (`Common Files`...). By the file name and the folders of `rel`.
pub fn is_helper(_rel: &str) -> bool {
    todo!("4a")
}

/// A launcher, bootstrapper, updater, configuration tool or crash reporter by its stem.
pub fn is_demoted(_stem: &str) -> bool {
    todo!("4a")
}

/// Every program, the likeliest game first: group (name like the game's, other, demoted,
/// helper), then depth 0 to 2 from the shallowest before deeper ones, then the biggest, then the
/// name (the last one first, as the installer path always did).
pub fn rank_programs(_programs: &[Program], _game: &str) -> Vec<Ranked> {
    todo!("4a")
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
