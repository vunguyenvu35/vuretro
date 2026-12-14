//! Pure rules about the size of an archive: how much room unpacking needs, whether the disk has
//! it, and what the wait is called. No file, no disk, no clock: tested with plain numbers.
//! A GB is 10^9 bytes, as everywhere else in the app.

pub const MB: u64 = 1_000_000;
pub const GB: u64 = 1_000_000_000;
/// From this unpacked size the wait is called long (REQ-WIZA-20, 21; Q-09).
pub const LONG_WAIT_BYTES: u64 = 2 * GB;
/// The least margin kept free on top of the unpacked size (REQ-WIZA-30, Q-02).
pub const MARGIN_FLOOR: u64 = 500 * MB;

/// What the disk says to an unpack of `needed` bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceVerdict {
    Enough,
    /// `needed` includes the margin.
    NotEnough {
        needed: u64,
        free: u64,
    },
    /// The free space could not be read: said, and not a reason to stop.
    Unknown,
}

/// The unpacked size to plan for, and whether it is a guess (REQ-WIZA-32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Needed {
    pub bytes: u64,
    pub assumed: bool,
}

/// The margin kept free beyond `sum`: the larger of 5 % and 500 MB.
pub fn margin(sum: u64) -> u64 {
    (sum / 20).max(MARGIN_FLOOR)
}

/// The size to plan for when the archive does not say: its own size times 3.
pub fn assumed_size(archive_len: u64) -> u64 {
    archive_len.saturating_mul(3)
}

/// The sum of the sizes the list gave. When any is missing the whole figure is the guess
/// (`assumed_size`); a partial sum is never mixed with it (REQ-WIZA-32).
pub fn needed_size(sizes: &[Option<u64>], archive_len: u64) -> Needed {
    let known: u64 = sizes.iter().flatten().fold(0, |a, s| a.saturating_add(*s));
    if sizes.iter().any(Option::is_none) {
        Needed {
            bytes: assumed_size(archive_len),
            assumed: true,
        }
    } else {
        Needed {
            bytes: known,
            assumed: false,
        }
    }
}

/// `sum` plus its margin: what the person has to free (0 stays 0: nothing to write).
pub fn with_margin(sum: u64) -> u64 {
    if sum == 0 {
        0
    } else {
        sum.saturating_add(margin(sum))
    }
}

/// Is there room to unpack `sum` bytes (plus the margin) on a disk with `free` bytes?
pub fn space_verdict(sum: u64, free: Option<u64>) -> SpaceVerdict {
    if sum == 0 {
        return SpaceVerdict::Enough;
    }
    let Some(free) = free else {
        return SpaceVerdict::Unknown;
    };
    let needed = with_margin(sum);
    if free >= needed {
        SpaceVerdict::Enough
    } else {
        SpaceVerdict::NotEnough { needed, free }
    }
}

/// Bytes as GB with one decimal: `17.6`, `10.0`.
pub fn gb_one_decimal(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / GB as f64)
}

/// GB to the nearest whole one, and to one decimal below 10 GB with a whole number written
/// without the `.0` (`2`, `2.5`, `18`).
fn rounded_gb(bytes: u64) -> String {
    if bytes >= 10 * GB {
        return (bytes.saturating_add(GB / 2) / GB).to_string();
    }
    let tenths = bytes.saturating_add(GB / 20) / (GB / 10);
    if tenths.is_multiple_of(10) {
        (tenths / 10).to_string()
    } else {
        format!("{}.{}", tenths / 10, tenths % 10)
    }
}

/// Is the wait long enough to say so?
pub fn is_long_wait(unpacked: u64) -> bool {
    unpacked >= LONG_WAIT_BYTES
}

/// The line that says the files are being unpacked (T72): no duration is promised; from 2 GB the
/// size is named and the wait is called long.
pub fn unpack_text(unpacked: u64) -> String {
    if !is_long_wait(unpacked) {
        return "Unpacking the game's files".into();
    }
    format!(
        "Unpacking the game's files (about {} GB). This can take a long time.",
        rounded_gb(unpacked)
    )
}

/// REQ-WIZA-30: the stop when the disk is too small (the two figures are in GB, one decimal).
pub fn not_enough_text(needed: u64, free: u64, volume: &str) -> String {
    format!(
        "Not enough free space: about {} GB are needed, {} GB are free on {volume}",
        gb_one_decimal(needed),
        gb_one_decimal(free)
    )
}

/// REQ-WIZA-32 (T15): the size was guessed.
pub fn assumed_text(bytes: u64) -> String {
    format!(
        "The size could not be read; about {} GB is assumed",
        gb_one_decimal(bytes)
    )
}

// --- step 4a: the first guess from the names alone (REQ-WIZA-10, 11, 35, 52) -----------------------

use vuretro_core::pcprofile::{ArchiveIssue, ArchiveTight};

/// REQ-WIZA-35: is there less room left after unpacking than was unpacked? (Both in bytes.)
pub fn warn_after_unpack(unpacked: u64, free_after: u64) -> bool {
    free_after < unpacked
}

/// REQ-WIZA-35 as the plan carries it: `free` minus the unpacked size is the room left; `None`
/// when the disk could not be asked or the room is enough.
pub fn tight(unpacked: u64, free: Option<u64>) -> Option<ArchiveTight> {
    let free_after = free?.saturating_sub(unpacked);
    warn_after_unpack(unpacked, free_after).then_some(ArchiveTight {
        unpacked,
        free_after,
    })
}

fn ext_of(name: &str) -> String {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match file.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => ext.to_ascii_lowercase(),
        _ => String::new(),
    }
}

fn any_ext(names: &[String], exts: &[&str]) -> bool {
    names.iter().any(|n| exts.contains(&ext_of(n).as_str()))
}

/// Extensions of the ROMs and console discs the library import reads (REQ-WIZA-11).
const CONSOLE_EXTS: [&str; 35] = [
    "sfc", "smc", "fig", "nes", "fds", "gb", "gbc", "gba", "nds", "3ds", "md", "gen", "smd", "sms",
    "gg", "32x", "pce", "n64", "z64", "v64", "a26", "a78", "lnx", "ngp", "ngc", "ws", "wsc", "vb",
    "min", "cue", "chd", "pbp", "gdi", "ccd", "m3u",
];

/// Does the list hold something that can be installed or played under Windows: an `.exe`, an
/// `.msi`, or a PC disc image (`.iso`, `.mdf`, `.mds`)? REQ-WIZA-11, RULE-WIZA-01.
pub fn has_windows_program(names: &[String]) -> bool {
    any_ext(names, &["exe", "msi", "iso", "mdf", "mds"])
}

/// REQ-WIZA-52: nothing to install, and at least one archive inside.
pub fn is_nested_only(names: &[String]) -> bool {
    !has_windows_program(names) && any_ext(names, &["zip", "7z", "rar"])
}

/// REQ-WIZA-11: a ROM or a disc of a console is in the list, so the person is pointed to
/// "Add games".
pub fn console_hint(names: &[String]) -> bool {
    any_ext(names, &CONSOLE_EXTS)
}

/// The first guess from the names: `Ok` is "usable"; the issues are the ones the person is told.
/// A disc image the disc flow cannot read (`.mdf`, `.mds`, `.cue`, `.chd`) is named here, before 17 GB are unpacked.
pub fn first_guess(names: &[String]) -> Result<(), ArchiveIssue> {
    if any_ext(names, &["exe", "msi", "iso"]) {
        return Ok(());
    }
    // RULE-WIZA-22: the names cannot tell a PC disc from a console disc, so the same sentence
    // as `decide` gives after unpacking; the order is the same too
    let disc = if any_ext(names, &["mdf"]) {
        Some("mdf")
    } else if any_ext(names, &["mds"]) {
        Some("mds")
    } else if any_ext(names, &["cue"]) {
        Some(if any_ext(names, &["bin"]) {
            "bin+cue"
        } else {
            "cue"
        })
    } else if any_ext(names, &["chd"]) {
        Some("chd")
    } else {
        None
    };
    if let Some(ext) = disc {
        return Err(ArchiveIssue::UnsupportedDisc { ext: ext.into() });
    }
    if is_nested_only(names) {
        return Err(ArchiveIssue::Nested);
    }
    Err(ArchiveIssue::NoWindowsProgram {
        console_hint: console_hint(names),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_margin_is_five_percent_but_never_below_500_mb() {
        assert_eq!(margin(0), 500 * MB);
        assert_eq!(margin(GB), 500 * MB); // 5 % is 50 MB
        assert_eq!(margin(10 * GB), 500 * MB); // 5 % is exactly 500 MB
        assert_eq!(margin(20 * GB), GB); // 5 % wins
        assert_eq!(margin(u64::MAX), u64::MAX / 20);
    }

    #[test]
    fn too_little_room_is_refused_with_both_figures() {
        // BlazBlue: entries total 17.6 GB (archive 17.4 GB); 18.48 GB with the margin; 10 GB free
        let sum = 17_600_000_000;
        assert_eq!(with_margin(sum), 18_480_000_000);
        assert_eq!(with_margin(2 * GB), 2_500_000_000);
        let v = space_verdict(sum, Some(10 * GB));
        let SpaceVerdict::NotEnough { needed, free } = v else {
            panic!("{v:?}")
        };
        assert_eq!(needed, sum + margin(sum));
        assert_eq!(free, 10 * GB);
        let text = not_enough_text(needed, free, "Macintosh HD");
        assert_eq!(
            text,
            "Not enough free space: about 18.5 GB are needed, 10.0 GB are free on Macintosh HD"
        );
        // the bare file total is never what the person is told
        assert!(!text.contains("17.6"));
        // always one decimal, trailing zero kept (unlike the unpack text: "2", "2.5", "18")
        assert_eq!(gb_one_decimal(10 * GB), "10.0");
        assert_eq!(
            unpack_text(10 * GB),
            "Unpacking the game's files (about 10 GB). This can take a long time."
        );
    }

    #[test]
    fn exactly_the_needed_size_plus_the_margin_passes_and_one_byte_less_does_not() {
        let sum = 4 * GB;
        let need = sum + margin(sum);
        assert_eq!(space_verdict(sum, Some(need)), SpaceVerdict::Enough);
        assert_eq!(
            space_verdict(sum, Some(need - 1)),
            SpaceVerdict::NotEnough {
                needed: need,
                free: need - 1
            }
        );
    }

    #[test]
    fn nothing_to_write_needs_no_room_and_an_unreadable_disk_is_said_and_not_a_stop() {
        assert_eq!(space_verdict(0, Some(0)), SpaceVerdict::Enough);
        assert_eq!(space_verdict(0, None), SpaceVerdict::Enough);
        assert_eq!(space_verdict(5 * GB, None), SpaceVerdict::Unknown);
    }

    #[test]
    fn a_missing_size_makes_the_figure_a_guess_of_three_times_the_archive() {
        assert_eq!(assumed_size(2 * GB), 6 * GB);
        assert_eq!(assumed_size(u64::MAX), u64::MAX);
        assert_eq!(
            needed_size(&[Some(10), Some(20)], 99),
            Needed {
                bytes: 30,
                assumed: false
            }
        );
        // one entry whose size is not known makes the whole figure the guess: no partial sum
        assert_eq!(
            needed_size(&[Some(10), None], 1000),
            Needed {
                bytes: 3000,
                assumed: true
            }
        );
        assert_eq!(
            needed_size(&[Some(5000), None], 1000),
            Needed {
                bytes: 3000,
                assumed: true
            }
        );
        // an empty list is not a space matter
        assert_eq!(
            needed_size(&[], 1000),
            Needed {
                bytes: 0,
                assumed: false
            }
        );
        // the guess carries the margin like any other figure (REQ-WIZA-32): 2 GB archive, 6 GB
        // guessed, 5 % is 0.3 GB so the 500 MB floor is added; shown with the margin, one decimal
        let guess = assumed_size(2 * GB);
        assert_eq!(with_margin(guess), 6_500_000_000);
        assert_eq!(
            assumed_text(with_margin(guess)),
            "The size could not be read; about 6.5 GB is assumed"
        );
        assert_eq!(
            assumed_text(10 * GB),
            "The size could not be read; about 10.0 GB is assumed"
        );
        assert_eq!(with_margin(0), 0);
    }

    #[test]
    fn the_unpack_text_promises_no_time_and_names_the_size_from_two_gb() {
        assert_eq!(unpack_text(500 * MB), "Unpacking the game's files");
        assert_eq!(unpack_text(2 * GB - 1), "Unpacking the game's files");
        assert_eq!(
            unpack_text(2 * GB),
            "Unpacking the game's files (about 2 GB). This can take a long time."
        );
        assert_eq!(
            unpack_text(2_500_000_000),
            "Unpacking the game's files (about 2.5 GB). This can take a long time."
        );
        assert_eq!(
            unpack_text(17_600_000_000),
            "Unpacking the game's files (about 18 GB). This can take a long time."
        );
        for bytes in [0, 500 * MB, 2 * GB, 17_600_000_000, u64::MAX] {
            assert!(!unpack_text(bytes).contains("minute"), "{bytes}");
        }
        assert!(!is_long_wait(2 * GB - 1) && is_long_wait(2 * GB));
    }

    #[test]
    fn no_text_in_the_code_promises_a_minute_or_two() {
        let phrase = concat!("a minute", " or two");
        for (name, src) in [
            (
                "wine_installer.rs",
                include_str!("../adapters/wine_installer.rs"),
            ),
            ("unpack.rs", include_str!("../unpack.rs")),
            ("plan.rs", include_str!("plan.rs")),
        ] {
            assert!(!src.contains(phrase), "{name} still says {phrase:?}");
        }
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_warning_is_for_less_room_after_unpacking_than_was_unpacked() {
        // REQ-WIZA-35: 17.6 GB unpacked and 10 GB left: warns; 20 GB left: does not
        assert!(warn_after_unpack(17_600_000_000, 10 * GB));
        assert!(!warn_after_unpack(17_600_000_000, 20 * GB));
        // equal is enough; nothing unpacked never warns
        assert!(!warn_after_unpack(5 * GB, 5 * GB));
        assert!(warn_after_unpack(5 * GB, 5 * GB - 1));
        assert!(!warn_after_unpack(0, 0));
    }

    #[test]
    fn the_plan_carries_the_two_figures_of_the_warning_or_nothing() {
        let t = tight(17_600_000_000, Some(27_600_000_000)).unwrap();
        assert_eq!((t.unpacked, t.free_after), (17_600_000_000, 10 * GB));
        assert_eq!(tight(17_600_000_000, Some(37_600_000_000)), None);
        // a disk that was not asked says nothing
        assert_eq!(tight(17_600_000_000, None), None);
        // less free than unpacked cannot happen after the space check, but is not a panic
        let t = tight(5 * GB, Some(GB)).unwrap();
        assert_eq!(t.free_after, 0);
    }

    #[test]
    fn a_program_or_a_pc_disc_in_the_list_is_something_to_install() {
        for list in [
            &["a/Game.exe"][..],
            &["SETUP.MSI", "readme.txt"],
            &["game.iso", "game.nfo"],
            &["game.mdf", "game.mds"],
        ] {
            assert!(has_windows_program(&names(list)), "{list:?}");
        }
        for list in [
            &["readme.txt", "data.bin"][..],
            &["game.sfc"],
            &["a.cue"],
            &[],
        ] {
            assert!(!has_windows_program(&names(list)), "{list:?}");
        }
    }

    #[test]
    fn an_archive_of_archives_is_nested_and_a_game_with_a_side_archive_is_not() {
        assert!(is_nested_only(&names(&["inner.zip"])));
        assert!(is_nested_only(&names(&["a/b.7z", "x.txt", "c.RAR"])));
        assert!(!is_nested_only(&names(&["Game.exe", "extras.zip"])));
        assert!(!is_nested_only(&names(&["x.txt"])));
        assert!(!is_nested_only(&[]));
        // an installable disc image is not nothing
        assert!(!is_nested_only(&names(&["game.iso", "extra.zip"])));
    }

    #[test]
    fn a_rom_or_a_console_disc_adds_the_hint_to_add_games() {
        for n in [
            "game.sfc",
            "Game (Japan).nes",
            "a/b.GBA",
            "x.cue",
            "x.chd",
            "a.z64",
        ] {
            assert!(console_hint(&names(&[n])), "{n}");
        }
        for n in ["readme.txt", "game.iso", "Game.exe", "data.bin"] {
            assert!(!console_hint(&names(&[n])), "{n}");
        }
    }

    #[test]
    fn the_first_guess_names_what_is_wrong_before_anything_is_unpacked() {
        use vuretro_core::pcprofile::ArchiveIssue as I;
        assert_eq!(first_guess(&names(&["g/Game.exe", "g/d.pak"])), Ok(()));
        assert_eq!(first_guess(&names(&["game.iso", "game.nfo"])), Ok(()));
        assert_eq!(
            first_guess(&names(&["game.sfc"])),
            Err(I::NoWindowsProgram { console_hint: true })
        );
        assert_eq!(
            first_guess(&names(&["readme.txt", "data.bin"])),
            Err(I::NoWindowsProgram {
                console_hint: false
            })
        );
        assert_eq!(first_guess(&names(&["inner.zip"])), Err(I::Nested));
        // an empty archive has no program
        assert_eq!(
            first_guess(&[]),
            Err(I::NoWindowsProgram {
                console_hint: false
            })
        );
        // a disc the disc flow cannot read is named at once, not after 17 GB of unpacking
        assert_eq!(
            first_guess(&names(&["game.mdf", "game.mds"])),
            Err(I::UnsupportedDisc { ext: "mdf".into() })
        );
    }

    #[test]
    fn a_cue_or_a_chd_is_a_disc_not_supported_yet_at_the_plan_too() {
        // RULE-WIZA-22 (Q-16 = A): the same words as `decide` gives after unpacking
        use vuretro_core::pcprofile::ArchiveIssue as I;
        for (list, ext) in [
            (&["game.mdf", "game.mds"][..], "mdf"),
            (&["a/game.mds"], "mds"),
            (&["Game.cue", "Game.bin"], "bin+cue"),
            (&["Game.CUE", "track01.BIN"], "bin+cue"),
            (&["Game.cue"], "cue"),
            (&["Game.chd"], "chd"),
        ] {
            assert_eq!(
                first_guess(&names(list)),
                Err(I::UnsupportedDisc { ext: ext.into() }),
                "{list:?}"
            );
        }
        // a program or an .iso still wins
        assert_eq!(
            first_guess(&names(&["Game.exe", "Game.cue", "Game.bin"])),
            Ok(())
        );
        assert_eq!(first_guess(&names(&["g.iso", "g.cue"])), Ok(()));
        // a ROM alone keeps the console hint; a lone .bin has none
        assert_eq!(
            first_guess(&names(&["game.sfc"])),
            Err(I::NoWindowsProgram { console_hint: true })
        );
        assert_eq!(
            first_guess(&names(&["game.pbp"])),
            Err(I::NoWindowsProgram { console_hint: true })
        );
        assert_eq!(
            first_guess(&names(&["data.bin"])),
            Err(I::NoWindowsProgram {
                console_hint: false
            })
        );
    }
}
