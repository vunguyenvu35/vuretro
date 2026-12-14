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

/// REQ-WIZA-35: is there less room left after unpacking than was unpacked? (Both in bytes.)
pub fn warn_after_unpack(_unpacked: u64, _free_after: u64) -> bool {
    todo!("4a")
}

/// REQ-WIZA-35 as the plan carries it: `free` minus the unpacked size is the room left; `None`
/// when the disk could not be asked or the room is enough.
pub fn tight(_unpacked: u64, _free: Option<u64>) -> Option<vuretro_core::pcprofile::ArchiveTight> {
    todo!("4a")
}

/// Does the list hold something that can be installed or played under Windows: an `.exe`, an
/// `.msi`, or a disc image (`.iso`, `.mdf`, a `.cue` with its `.bin`)? REQ-WIZA-11, RULE-WIZA-01.
pub fn has_windows_program(_names: &[String]) -> bool {
    todo!("4a")
}

/// REQ-WIZA-52: nothing to install, and at least one archive inside.
pub fn is_nested_only(_names: &[String]) -> bool {
    todo!("4a")
}

/// REQ-WIZA-11: a ROM or a disc of a console is in the list, so the person is pointed to
/// "Add games".
pub fn console_hint(_names: &[String]) -> bool {
    todo!("4a")
}

/// The first guess from the names: `Ok` is "usable"; the issues are the ones the person is told.
pub fn first_guess(_names: &[String]) -> Result<(), vuretro_core::pcprofile::ArchiveIssue> {
    todo!("4a")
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
}
