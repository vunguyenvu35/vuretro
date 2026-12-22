//! Which processes belong to the Steam prefix, and what each one is (tech design 4.2). A process is
//! tied to the prefix only by positive evidence (TA conformance slice 3, M3):
//! - `WINEPREFIX=<steam prefix>` in its environment (`EnvPrefix`, primary), or
//! - its program in Unix form under `<prefix>/` (`UnixProgram`), compared by path components.
//!
//! The Windows form (`C:\Program Files (x86)\Steam\steam.exe`) is the same in every Wine
//! prefix, so it alone never makes a process ours. `OurPrefix` (the default) takes either rule.
//! If G-1 B2 shows neither can be read, Play cannot follow the game safely: that is a
//! stop-and-report, not a weaker fallback (tech design 11, row 3).
//!
//! Once a process is ours, its program is read in both forms, without regard to case.

use std::path::Path;

/// One process of the machine, as the probe needs it (SEAM: slice 1's `ProcInfo`, the same
/// fields).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProcInfo {
    pub pid: u32,
    /// Its command line, one argument each.
    pub cmd: Vec<String>,
    /// Its environment, `NAME=value` each (empty when it cannot be read).
    pub environ: Vec<String>,
}

/// What a process of the Steam prefix is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `steam.exe`, the client.
    Steam,
    /// `steamwebhelper.exe`, Steam's UI.
    Helper,
    /// A program under the game's install folder.
    Game,
    Other,
}

/// Picks the processes of the Steam prefix out of all of this user's.
pub trait ProcessMatch: Send + Sync {
    fn of_prefix<'a>(&self, procs: &'a [ProcInfo], prefix: &Path) -> Vec<&'a ProcInfo>;
}

/// `WINEPREFIX=<prefix>` in the environment (primary, tech design 4.2 step 1).
pub struct EnvPrefix;

impl ProcessMatch for EnvPrefix {
    fn of_prefix<'a>(&self, procs: &'a [ProcInfo], prefix: &Path) -> Vec<&'a ProcInfo> {
        let want = trimmed(&prefix.to_string_lossy());
        procs
            .iter()
            .filter(|p| {
                p.environ.iter().any(|e| {
                    e.strip_prefix("WINEPREFIX=")
                        .is_some_and(|v| trimmed(v) == want)
                })
            })
            .collect()
    }
}

/// A path without its trailing `/`.
fn trimmed(path: &str) -> String {
    path.trim_end_matches('/').to_string()
}

/// Whether the Unix path `path` is `base` or inside it, compared by whole path components and
/// without regard to case (a longer path ending in `base`, or `base-old`, is not inside).
fn within(path: &str, base: &str) -> bool {
    let (path, base) = (path.to_lowercase(), base.to_lowercase());
    path.starts_with('/') && base.starts_with('/') && Path::new(&path).starts_with(Path::new(&base))
}

/// The program in Unix form under the prefix (when `WINEPREFIX` cannot be read).
pub struct UnixProgram;

impl ProcessMatch for UnixProgram {
    fn of_prefix<'a>(&self, procs: &'a [ProcInfo], prefix: &Path) -> Vec<&'a ProcInfo> {
        let want = prefix.to_string_lossy();
        procs
            .iter()
            .filter(|p| program_of(&p.cmd).is_some_and(|prog| within(&prog, &want)))
            .collect()
    }
}

/// `EnvPrefix` or `UnixProgram`: the default (TA conformance slice 3, M3; one rule with slice 1's
/// probe at the merge).
pub struct OurPrefix;

impl ProcessMatch for OurPrefix {
    fn of_prefix<'a>(&self, procs: &'a [ProcInfo], prefix: &Path) -> Vec<&'a ProcInfo> {
        let env = EnvPrefix.of_prefix(procs, prefix);
        let unix = UnixProgram.of_prefix(procs, prefix);
        procs
            .iter()
            .filter(|p| {
                env.iter().any(|q| std::ptr::eq(*q, *p))
                    || unix.iter().any(|q| std::ptr::eq(*q, *p))
            })
            .collect()
    }
}

/// The last part of a path in either form, lower case.
fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}

/// The drive letters of the prefix that lead inside it, each with its folder as a path under the
/// prefix (`c` is `<prefix>/drive_c`). A Windows path `X:\rest` names `<root of X>/rest`. Drives
/// that lead out of the prefix are never listed (DEF-STEAM3-02; the same rule as slice 2's
/// libraries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drives(Vec<(char, std::path::PathBuf)>);

impl Drives {
    /// These drives (letter, folder under `prefix`); `c` is added when missing, and a folder that
    /// is not under `prefix` is dropped.
    pub fn new(prefix: &Path, drives: Vec<(char, std::path::PathBuf)>) -> Drives {
        let mut list: Vec<(char, std::path::PathBuf)> = drives
            .into_iter()
            .map(|(l, root)| (l.to_ascii_lowercase(), root))
            .filter(|(l, root)| {
                l.is_ascii_alphabetic() && root.starts_with(prefix) && root != prefix
            })
            .collect();
        if !list.iter().any(|(l, _)| *l == 'c') {
            list.push(('c', prefix.join("drive_c")));
        }
        Drives(list)
    }

    /// Only `C:` as `<prefix>/drive_c`.
    pub fn c_only(prefix: &Path) -> Drives {
        Drives::new(prefix, Vec::new())
    }

    /// Every Windows form of the folder `dir` (`x:\rest\`, lower case).
    fn windows_forms(&self, dir: &Path) -> Vec<String> {
        self.0
            .iter()
            .filter_map(|(letter, root)| {
                let rest = dir.strip_prefix(root).ok()?;
                if rest.as_os_str().is_empty() {
                    return None;
                }
                Some(format!(
                    "{letter}:\\{}\\",
                    rest.to_string_lossy().replace('/', "\\").to_lowercase()
                ))
            })
            .collect()
    }
}

/// What `p` is, for the Steam prefix at `prefix` and the game installed at `install_dir` (a Mac
/// path inside the prefix), with drive `C:` only. Without a game (`None`: the probe of Steam
/// alone) nothing is the game (TA conformance slice 3, M1).
pub fn classify(p: &ProcInfo, prefix: &Path, install_dir: Option<&Path>) -> Kind {
    classify_in(p, prefix, &Drives::c_only(prefix), install_dir)
}

/// `classify` with the prefix's drive letters. Steam and its UI are told by their names first:
/// whatever the folder, they are never the game (DEF-STEAM3-01).
pub fn classify_in(
    p: &ProcInfo,
    _prefix: &Path,
    drives: &Drives,
    install_dir: Option<&Path>,
) -> Kind {
    let Some(program) = program_of(&p.cmd) else {
        return Kind::Other;
    };
    match file_name(&program).as_str() {
        "steam.exe" => return Kind::Steam,
        "steamwebhelper.exe" => return Kind::Helper,
        _ => {}
    }
    if install_dir.is_some_and(|dir| under(&program, dir, drives)) {
        return Kind::Game;
    }
    Kind::Other
}

/// Wine's loaders, by their file name exactly (TA conformance slice 3, S3).
const LOADERS: [&str; 5] = [
    "wine",
    "wine64",
    "wine-preloader",
    "wine64-preloader",
    "wineloader",
];

/// The Windows program a process runs: its first argument, or the second when the first is a
/// Wine loader.
fn program_of(cmd: &[String]) -> Option<String> {
    let first = cmd.first()?;
    if LOADERS.contains(&file_name(first).as_str()) {
        return cmd.get(1).cloned();
    }
    Some(first.clone())
}

/// Whether `program` (either form) is inside `dir`, a Mac path inside the prefix.
fn under(program: &str, dir: &Path, drives: &Drives) -> bool {
    let dir_s = trimmed(&dir.to_string_lossy());
    if dir_s.is_empty() {
        return false;
    }
    if program.starts_with('/') {
        return within(program, &dir_s) && program.len() > dir_s.len() + 1;
    }
    // the Windows form: <root of X>/<rest> is X:\<rest>
    let program = program.replace('/', "\\").to_lowercase();
    drives
        .windows_forms(dir)
        .iter()
        .any(|w| program.starts_with(w))
}
