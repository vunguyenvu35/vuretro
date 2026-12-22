//! A reader of Valve's text KeyValues ("VDF") files, the format of Steam's
//! `libraryfolders.vdf` and `appmanifest_<appid>.acf` (STEAM-1 slice 2, tech design 5.1).
//!
//! The files come from a Windows program under Wine and are treated as untrusted: quoted and bare
//! keys and values, nested `{}` blocks, `//` comments and the escapes `\\ \" \n \t`; at most
//! [`MAX_DEPTH`] levels and [`MAX_BYTES`] per file. A malformed file is an error, never a panic.

use std::io::Read;
use std::path::Path;

/// The deepest nesting accepted.
pub const MAX_DEPTH: usize = 64;
/// The biggest file read.
pub const MAX_BYTES: u64 = 1024 * 1024;

/// A value: text, or a block of pairs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Block(Block),
}

/// The pairs of a block, in the order of the file (keys may repeat).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Block(pub Vec<(String, Value)>);

impl Block {
    /// The first value under `key`, whatever its case (Steam writes `appid` and `StateFlags`).
    pub fn get(&self, key: &str) -> Option<&Value> {
        let _ = key;
        todo!()
    }

    /// The first text under `key`.
    pub fn text(&self, key: &str) -> Option<&str> {
        let _ = key;
        todo!()
    }

    /// The first block under `key`.
    pub fn block(&self, key: &str) -> Option<&Block> {
        let _ = key;
        todo!()
    }
}

/// Why a text is not a KeyValues file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VdfError {
    /// Nested deeper than [`MAX_DEPTH`].
    TooDeep,
    /// Anything else: an open quote or block, a key without a value, a stray `}`.
    Malformed,
}

/// Read the pairs of a whole file's text.
pub fn parse(text: &str) -> Result<Block, VdfError> {
    let _ = text;
    todo!()
}

/// Read a file: only a regular file (not a link), at most [`MAX_BYTES`], text (invalid UTF-8 is
/// replaced). `None` for anything else.
pub fn read_file(path: &Path) -> Option<Block> {
    let _ = (path, std::io::empty().bytes());
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(b: &Block, k: &str) -> String {
        b.text(k).unwrap().to_string()
    }

    #[test]
    fn quoted_keys_values_blocks_comments_and_escapes() {
        let b = parse(
            "\u{feff}// a comment\n\"Root\"\n{\n\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\" // tail\n\t\"q\" \"say \\\"hi\\\"\\n\\tend\"\n\t\"Inner\" { \"a\" \"1\" \"a\" \"2\" }\n\tbare value\n\t\"empty\" \"\"\n}\n",
        )
        .unwrap();
        let root = b
            .block("root")
            .expect("keys are matched whatever their case");
        assert_eq!(text(root, "PATH"), "C:\\Program Files (x86)\\Steam");
        assert_eq!(text(root, "q"), "say \"hi\"\n\tend");
        assert_eq!(text(root.block("inner").unwrap(), "a"), "1", "first wins");
        assert_eq!(root.block("inner").unwrap().0.len(), 2);
        assert_eq!(text(root, "bare"), "value");
        assert_eq!(text(root, "empty"), "");
        assert_eq!(root.text("Inner"), None, "a block is not text");
        assert_eq!(root.block("path"), None, "a text is not a block");
    }

    #[test]
    fn an_unknown_escape_keeps_its_backslash() {
        let b = parse(r#""k" "a\qb""#).unwrap();
        assert_eq!(b.text("k"), Some(r"a\qb"));
    }

    #[test]
    fn a_comment_inside_quotes_is_text() {
        let b = parse(r#""k" "http://x""#).unwrap();
        assert_eq!(b.text("k"), Some("http://x"));
    }

    #[test]
    fn malformed_texts_are_errors_not_panics() {
        for bad in [
            "\"k\"",
            "\"k\" {",
            "\"k\" { \"a\" }",
            "}",
            "\"k\" \"v\" }",
            "\"open",
            "\"k\" \"v",
            "{ \"a\" \"b\" }",
            "\"k\" \"v\\",
        ] {
            assert_eq!(parse(bad), Err(VdfError::Malformed), "{bad:?}");
        }
        assert_eq!(parse("").unwrap(), Block::default());
        assert_eq!(parse("  // only a comment").unwrap(), Block::default());
    }

    #[test]
    fn nesting_is_capped() {
        let ok = format!(
            "{}\"leaf\" \"1\"{}",
            "\"k\" { ".repeat(MAX_DEPTH),
            " }".repeat(MAX_DEPTH)
        );
        assert!(parse(&ok).is_ok());
        let deep = format!(
            "{}\"leaf\" \"1\"{}",
            "\"k\" { ".repeat(MAX_DEPTH + 1),
            " }".repeat(MAX_DEPTH + 1)
        );
        assert_eq!(parse(&deep), Err(VdfError::TooDeep));
        // far deeper than the stack would take if it were not capped
        let hostile = "\"k\" {".repeat(200_000);
        assert_eq!(parse(&hostile), Err(VdfError::TooDeep));
    }

    #[test]
    fn files_are_read_only_when_regular_and_small() {
        let dir = tempfile::tempdir().unwrap();
        let good = dir.path().join("a.vdf");
        std::fs::write(&good, "\"k\" \"v\"").unwrap();
        assert_eq!(read_file(&good).unwrap().text("k"), Some("v"));

        let big = dir.path().join("big.vdf");
        let mut s = String::from("\"k\" \"");
        s.push_str(&"x".repeat(MAX_BYTES as usize));
        s.push('"');
        std::fs::write(&big, s).unwrap();
        assert!(read_file(&big).is_none(), "over the size cap");

        let bad = dir.path().join("bad.vdf");
        std::fs::write(&bad, "\"k\" {").unwrap();
        assert!(read_file(&bad).is_none());

        let latin = dir.path().join("latin.vdf");
        std::fs::write(&latin, b"\"k\" \"caf\xe9\"").unwrap();
        assert_eq!(read_file(&latin).unwrap().text("k"), Some("caf\u{fffd}"));

        assert!(read_file(dir.path()).is_none(), "a folder");
        assert!(read_file(&dir.path().join("missing.vdf")).is_none());
        #[cfg(unix)]
        {
            let link = dir.path().join("link.vdf");
            std::os::unix::fs::symlink(&good, &link).unwrap();
            assert!(read_file(&link).is_none(), "a link is not followed");
        }
    }
}
