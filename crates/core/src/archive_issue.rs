//! What can go wrong when an archive is unpacked for the PC wizard (WIZ-ARCHIVE), as plain data.
//! It crosses the IPC border as `{ "kind": "...", ...fields }`; `Display` is the English
//! sentence for logs and for callers that still want a string. The wizard's own words are the
//! Designer's (screen-spec.md); the sentences here follow them.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ArchiveIssue {
    NotReadable {
        format: String,
    },
    Protected {
        format: String,
    },
    Split,
    Nested,
    NoWindowsProgram {
        console_hint: bool,
    },
    NameInUse {
        name: String,
    },
    NotEnoughSpace {
        needed: u64,
        free: u64,
        volume: String,
    },
    TooManyEntries {
        count: u64,
    },
    UnsupportedFormat {
        format: String,
    },
    NoGameProgram {
        only_helpers: bool,
    },
    UnsupportedDisc {
        ext: String,
    },
    LargerThanDeclared,
    DiskFull,
    UnsafeName {
        name: String,
    },
    NameCollision {
        name: String,
    },
    Corrupt {
        detail: String,
    },
    CannotMove,
    Busy,
    /// Not shown as an error: the person pressed Cancel.
    Cancelled,
    /// `detail` is for the log only, never for the person's sentence.
    Io {
        detail: String,
    },
}

impl std::fmt::Display for ArchiveIssue {
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl std::error::Error for ArchiveIssue {}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<ArchiveIssue> {
        use ArchiveIssue::*;
        let s = |t: &str| t.to_string();
        vec![
            NotReadable { format: s("zip") },
            Protected { format: s("7z") },
            Split,
            Nested,
            NoWindowsProgram { console_hint: true },
            NameInUse { name: s("Game") },
            NotEnoughSpace {
                needed: 17_600_000_000,
                free: 10_000_000_000,
                volume: s("Macintosh HD"),
            },
            TooManyEntries { count: 500_001 },
            UnsupportedFormat { format: s("rar") },
            NoGameProgram { only_helpers: true },
            UnsupportedDisc { ext: s("mdf") },
            LargerThanDeclared,
            DiskFull,
            UnsafeName { name: s("../x") },
            NameCollision { name: s("Data/x") },
            Corrupt { detail: s("crc") },
            CannotMove,
            Busy,
            Cancelled,
            Io {
                detail: s("os error 5"),
            },
        ]
    }

    #[test]
    fn the_wire_shape_is_a_kind_and_its_fields_in_snake_case() {
        let j = |i: &ArchiveIssue| serde_json::to_value(i).unwrap();
        assert_eq!(
            j(&ArchiveIssue::Protected {
                format: "zip".into()
            }),
            serde_json::json!({"kind": "protected", "format": "zip"})
        );
        assert_eq!(
            j(&ArchiveIssue::DiskFull),
            serde_json::json!({"kind": "disk_full"})
        );
        assert_eq!(
            j(&ArchiveIssue::LargerThanDeclared),
            serde_json::json!({"kind": "larger_than_declared"})
        );
        assert_eq!(
            j(&ArchiveIssue::NameCollision { name: "a".into() }),
            serde_json::json!({"kind": "name_collision", "name": "a"})
        );
        assert_eq!(
            j(&ArchiveIssue::NoWindowsProgram {
                console_hint: false
            }),
            serde_json::json!({"kind": "no_windows_program", "console_hint": false})
        );
        for i in all() {
            let back: ArchiveIssue = serde_json::from_value(j(&i)).unwrap();
            assert_eq!(back, i);
        }
    }

    #[test]
    fn the_sentences_are_the_ones_of_the_spec() {
        use ArchiveIssue::*;
        assert_eq!(DiskFull.to_string(), "The disk is full");
        assert_eq!(
            LargerThanDeclared.to_string(),
            "The archive is larger than it says"
        );
        assert_eq!(
            NameCollision { name: "x".into() }.to_string(),
            "The archive has two files that differ only in letter case"
        );
        assert_eq!(
            TooManyEntries { count: 500_001 }.to_string(),
            "This archive has too many files (500001)"
        );
        assert_eq!(
            Split.to_string(),
            "This archive is in several parts; join them first (not supported yet)"
        );
        assert_eq!(
            Nested.to_string(),
            "This archive holds another archive. Unpack the inner one first (not supported yet)"
        );
        assert_eq!(
            Protected {
                format: "zip".into()
            }
            .to_string(),
            "This zip archive is protected with a password. vuretro cannot unpack it yet"
        );
        assert!(UnsafeName {
            name: "../evil.exe".into()
        }
        .to_string()
        .contains("../evil.exe"));
        assert_eq!(
            Cancelled.to_string(),
            "Unpacking was cancelled. The partial files were deleted."
        );
    }

    #[test]
    fn every_kind_has_a_sentence_and_the_log_detail_stays_out_of_it() {
        for i in all() {
            assert!(!i.to_string().trim().is_empty(), "{i:?}");
        }
        let io = ArchiveIssue::Io {
            detail: "secret path /Users/x".into(),
        };
        assert!(!io.to_string().contains("secret"), "{io}");
        let bad = ArchiveIssue::Corrupt {
            detail: "crc 12".into(),
        };
        assert!(!bad.to_string().contains("crc 12"), "{bad}");
    }
}
