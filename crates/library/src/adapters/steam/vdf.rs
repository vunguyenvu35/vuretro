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
        self.0
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v)
    }

    /// The first text under `key`.
    pub fn text(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Value::Text(t) => Some(t),
            Value::Block(_) => None,
        }
    }

    /// The first block under `key`.
    pub fn block(&self, key: &str) -> Option<&Block> {
        match self.get(key)? {
            Value::Block(b) => Some(b),
            Value::Text(_) => None,
        }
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
    let mut lexer = Lexer {
        chars: text
            .strip_prefix('\u{feff}')
            .unwrap_or(text)
            .chars()
            .peekable(),
    };
    // An explicit stack instead of recursion: the depth cap is checked before anything grows.
    let mut stack: Vec<(String, Block)> = Vec::new();
    let mut current = Block::default();
    loop {
        match lexer.next()? {
            None if stack.is_empty() => return Ok(current),
            None => return Err(VdfError::Malformed),
            Some(Token::Close) => {
                let (key, mut parent) = stack.pop().ok_or(VdfError::Malformed)?;
                parent.0.push((key, Value::Block(current)));
                current = parent;
            }
            Some(Token::Open) => return Err(VdfError::Malformed),
            Some(Token::Word(key)) => match lexer.next()? {
                Some(Token::Word(value)) => current.0.push((key, Value::Text(value))),
                Some(Token::Open) => {
                    if stack.len() >= MAX_DEPTH {
                        return Err(VdfError::TooDeep);
                    }
                    stack.push((key, std::mem::take(&mut current)));
                }
                _ => return Err(VdfError::Malformed),
            },
        }
    }
}

enum Token {
    Word(String),
    Open,
    Close,
}

struct Lexer<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl Lexer<'_> {
    /// The next token; `Ok(None)` at the end. Comments and `[$CONDITION]` marks are skipped.
    fn next(&mut self) -> Result<Option<Token>, VdfError> {
        loop {
            let Some(&c) = self.chars.peek() else {
                return Ok(None);
            };
            match c {
                c if c.is_whitespace() => {
                    self.chars.next();
                }
                '/' => {
                    self.chars.next();
                    if self.chars.peek() == Some(&'/') {
                        for c in self.chars.by_ref() {
                            if c == '\n' {
                                break;
                            }
                        }
                    } else {
                        return Ok(Some(Token::Word(self.bare(String::from("/")))));
                    }
                }
                '[' => {
                    // a platform condition after a key or value ("[$WIN32]"): not a token
                    for c in self.chars.by_ref() {
                        if c == ']' {
                            break;
                        }
                    }
                }
                '{' => {
                    self.chars.next();
                    return Ok(Some(Token::Open));
                }
                '}' => {
                    self.chars.next();
                    return Ok(Some(Token::Close));
                }
                '"' => {
                    self.chars.next();
                    return self.quoted().map(|w| Some(Token::Word(w)));
                }
                _ => return Ok(Some(Token::Word(self.bare(String::new())))),
            }
        }
    }

    fn quoted(&mut self) -> Result<String, VdfError> {
        let mut out = String::new();
        loop {
            match self.chars.next().ok_or(VdfError::Malformed)? {
                '"' => return Ok(out),
                '\\' => match self.chars.next().ok_or(VdfError::Malformed)? {
                    '\\' => out.push('\\'),
                    '"' => out.push('"'),
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    other => {
                        out.push('\\');
                        out.push(other);
                    }
                },
                c => out.push(c),
            }
        }
    }

    fn bare(&mut self, mut out: String) -> String {
        while let Some(&c) = self.chars.peek() {
            if c.is_whitespace() || matches!(c, '{' | '}' | '"') {
                break;
            }
            out.push(c);
            self.chars.next();
        }
        out
    }
}

/// Read a file: only one the credential guard allows (`steam_root` is the resolved Steam install
/// root), a regular file (not a symbolic link, and on Unix not a file with several hard links),
/// at most [`MAX_BYTES`], text (invalid UTF-8 is replaced).
/// `None` for anything else.
pub fn read_file(path: &Path, steam_root: &Path) -> Option<Block> {
    // the credential guard first (tech design 4.2, D5): a refused file is never opened
    if super::guard::is_credential(path, steam_root) {
        return None;
    }
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_file() || meta.len() > MAX_BYTES {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    // D5b (tech design 4.2): a file with more than one link may share its bytes with a file the
    // guard refuses (a hard link to Steam's login file); Steam does not write its manifests so.
    // Read from the open file, so the check covers the file actually read.
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let opened = file.metadata().ok()?;
        if !opened.is_file() || opened.nlink() > 1 || opened.len() > MAX_BYTES {
            return None;
        }
    }
    let mut bytes = Vec::new();
    // the file may grow between the look and the read: never more than the cap
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_BYTES {
        return None;
    }
    parse(&String::from_utf8_lossy(&bytes)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(b: &Block, k: &str) -> String {
        b.text(k).unwrap().to_string()
    }

    /// Real files from gate G-1 B0, account values blanked (fixtures/README.md).
    const SPACEWAR: &str = include_str!("fixtures/appmanifest_480.acf");
    const REDIST: &str = include_str!("fixtures/appmanifest_228980.acf");
    const LIBRARY_FOLDERS: &str = include_str!("fixtures/libraryfolders.vdf");
    const LIBRARY_FOLDERS_EMPTY: &str = include_str!("fixtures/libraryfolders_before_install.vdf");

    #[test]
    fn the_real_g1_files_parse_and_keys_are_found_whatever_their_case() {
        for real in [SPACEWAR, REDIST, LIBRARY_FOLDERS, LIBRARY_FOLDERS_EMPTY] {
            assert!(!real.contains("//"), "real files have no comment line");
            assert!(parse(real).is_ok());
        }
        let file = parse(SPACEWAR).unwrap();
        let app = file.block("appstate").unwrap();
        // the real key is `Universe`
        assert_eq!(text(app, "universe"), "1");
        assert_eq!(text(app, "UNIVERSE"), "1");
        assert_eq!(text(app, "Universe"), "1");
        assert_eq!(text(app, "AppID"), "480");
        // doubled backslashes are one backslash
        assert_eq!(
            text(app, "LauncherPath"),
            "C:\\Program Files (x86)\\Steam\\steam.exe"
        );
        // blocks the library does not use are kept as blocks and skipped by key lookups
        for b in [
            "InstallScripts",
            "SharedDepots",
            "MountedConfig",
            "UserConfig",
        ] {
            assert!(app.block(b).is_some(), "{b}");
        }
        assert_eq!(text(app.block("SharedDepots").unwrap(), "229006"), "228980");
        assert_eq!(text(app, "StateFlags"), "4");
        let redist = parse(REDIST).unwrap();
        let redist = redist.block("AppState").unwrap();
        assert!(
            redist.block("UserConfig").unwrap().0.is_empty(),
            "empty UserConfig {{}}"
        );
        assert!(redist.block("MountedConfig").unwrap().0.is_empty());
        assert_eq!(text(redist, "installdir"), "Steamworks Shared");
    }

    #[test]
    fn the_real_libraryfolders_apps_hold_zeros_and_an_empty_apps_block_parses() {
        let file = parse(LIBRARY_FOLDERS).unwrap();
        let lib = file.block("libraryfolders").unwrap().block("0").unwrap();
        assert_eq!(text(lib, "path"), "C:\\Program Files (x86)\\Steam");
        let apps = lib.block("apps").unwrap();
        assert_eq!(text(apps, "480"), "0");
        assert_eq!(text(apps, "228980"), "0");
        let empty = parse(LIBRARY_FOLDERS_EMPTY).unwrap();
        let lib = empty.block("libraryfolders").unwrap().block("0").unwrap();
        assert!(lib.block("apps").unwrap().0.is_empty());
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
        // the guard comes first: a credential file is never opened, however well formed
        std::fs::create_dir_all(dir.path().join("Config")).unwrap();
        let login = dir.path().join("Config/loginusers.vdf");
        std::fs::write(&login, "\"users\" { }").unwrap();
        assert!(read_file(&login, dir.path()).is_none());
        std::fs::write(dir.path().join("Config/other.vdf"), "\"k\" \"v\"").unwrap();
        assert!(read_file(&dir.path().join("Config/other.vdf"), dir.path()).is_none());
        let good = dir.path().join("a.vdf");
        std::fs::write(&good, "\"k\" \"v\"").unwrap();
        assert_eq!(read_file(&good, dir.path()).unwrap().text("k"), Some("v"));

        let big = dir.path().join("big.vdf");
        let mut s = String::from("\"k\" \"");
        s.push_str(&"x".repeat(MAX_BYTES as usize));
        s.push('"');
        std::fs::write(&big, s).unwrap();
        assert!(read_file(&big, dir.path()).is_none(), "over the size cap");

        let bad = dir.path().join("bad.vdf");
        std::fs::write(&bad, "\"k\" {").unwrap();
        assert!(read_file(&bad, dir.path()).is_none());

        let latin = dir.path().join("latin.vdf");
        std::fs::write(&latin, b"\"k\" \"caf\xe9\"").unwrap();
        assert_eq!(
            read_file(&latin, dir.path()).unwrap().text("k"),
            Some("caf\u{fffd}")
        );

        assert!(read_file(dir.path(), dir.path()).is_none(), "a folder");
        assert!(read_file(&dir.path().join("missing.vdf"), dir.path()).is_none());
        #[cfg(unix)]
        {
            let link = dir.path().join("link.vdf");
            std::os::unix::fs::symlink(&good, &link).unwrap();
            assert!(
                read_file(&link, dir.path()).is_none(),
                "a link is not followed"
            );
        }
    }
}
