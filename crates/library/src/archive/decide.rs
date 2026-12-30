//! The pure decisions about what an unpacked archive holds (WIZ-ARCHIVE). Step 1b: `game_root`,
//! the folder that is the game when an archive has loose notes and a folder (RULE-WIZA-07,
//! REQ-WIZA-18). Nothing here opens, reads or runs a file: it works on names only (REQ-WIZA-55).

use crate::archive::rank;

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

/// How many different folders the archive has at its top level.
fn top_dirs(files: &[File]) -> usize {
    let mut seen: Vec<&str> = Vec::new();
    for f in files {
        if let Some((d, _)) = f.rel.split_once('/') {
            if !seen.contains(&d) {
                seen.push(d);
            }
        }
    }
    seen.len()
}

/// Scene names that mean a crack or a release group, not "update" or "patch", which a game's
/// own folder can carry.
fn is_crack_folder(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    matches!(
        n.as_str(),
        "crack" | "fix" | "codex" | "skidrow" | "plaza" | "reloaded" | "hi2u" | "onlinefix"
    )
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
    /// The size of the file, for the row (T41).
    pub size: u64,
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
    /// The person picks. `root` and `prune` are what `Game` would have had: a picked program is
    /// placed with them exactly like a game that was clear (11g).
    Ask {
        /// At most 5, the likeliest first, one preselected.
        choices: Vec<Choice>,
        root: String,
        prune: Vec<String>,
    },
    Nothing(Nothing),
}

/// How many installer candidates are probed at most (each probe reads up to 16 MB).
const MAX_PROBED: usize = 8;
/// The question never has more rows than this.
const MAX_CHOICES: usize = 5;

fn base(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

fn parent(rel: &str) -> &str {
    rel.rsplit_once('/').map(|(p, _)| p).unwrap_or("")
}

fn depth(rel: &str) -> usize {
    rel.matches('/').count()
}

fn ext(rel: &str) -> String {
    let b = base(rel);
    match b.rsplit_once('.') {
        Some((stem, e)) if !stem.is_empty() => e.to_ascii_lowercase(),
        _ => String::new(),
    }
}

fn is_marker(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("unins000.")
        || (n.starts_with("goggame-") && n.ends_with(".info"))
        || n == "goglog.ini"
        || n == "steam_emu.ini"
        || n == "steam_appid.txt"
        || n.ends_with(".rne")
}

/// The path of `rel` below `root` (`root` is empty or a folder of the archive), if it is below.
fn below<'a>(rel: &'a str, root: &str) -> Option<&'a str> {
    if root.is_empty() {
        Some(rel)
    } else {
        rel.strip_prefix(root).and_then(|r| r.strip_prefix('/'))
    }
}

/// The names beside (and including) `dir`'s direct children that are not loose notes.
fn items_in(files: &[File], dir: &str) -> usize {
    let mut seen: Vec<&str> = Vec::new();
    for f in files {
        let Some(inside) = below(&f.rel, dir) else {
            continue;
        };
        let (first, is_dir) = match inside.split_once('/') {
            Some((d, _)) => (d, true),
            None => (inside, false),
        };
        if first.is_empty() || (!is_dir && is_ignored_file(first)) || seen.contains(&first) {
            continue;
        }
        seen.push(first);
    }
    seen.len()
}

fn row(rel: &str, size: u64, what: Pick) -> Choice {
    Choice {
        rel: rel.to_string(),
        size,
        what,
        preselected: false,
    }
}

/// An installer candidate: an `.exe` whose name says setup or install, that sits at the top or one
/// folder down beside `.bin` or `.dat` payload files, or that is the only program at the top. The
/// probe has the last word; this only says which files are worth reading (REQ-WIZA-55 never
/// reads a script).
fn looks_like_installer(files: &[File], rel: &str, exes_at_top: usize) -> bool {
    let stem = rank::stem_of(rel);
    if rank::is_redistributable(&stem) {
        return false;
    }
    if stem.contains("setup") || stem.contains("install") {
        return true;
    }
    if depth(rel) <= 1 {
        let dir = parent(rel);
        let payload = files
            .iter()
            .any(|f| parent(&f.rel) == dir && matches!(ext(&f.rel).as_str(), "bin" | "dat"));
        if payload {
            return true;
        }
    }
    depth(rel) == 0 && exes_at_top == 1
}

/// Decide what an unpacked archive holds, in the order of the design (4.2): disc, installed
/// markers, installer, game, ask, nothing. `probe(rel)` says whether the file has an installer's
/// signature; it is only given `.exe` names that look like installers, never a name that is
/// never read (`.bat`, `.url`...).
pub fn decide(files: &[File], game_name: &str, probe: &dyn Fn(&str) -> bool) -> Decision {
    let is_exe = |f: &&File| ext(&f.rel) == "exe";
    let is_msi = |f: &&File| ext(&f.rel) == "msi";
    let found = game_root(files);
    // the never-folder test looks only below the game's own folder: its own name does not count
    // (TA ruling 6(c); a game in `Bonus/` or `Update/` is a game)
    // Exception (TA 11d): a root named for a crack or release group, alone at the top, flat (no
    // subfolder) and with no installed marker, is a crack and not a game.
    let root_is_crack = found.rel.rsplit('/').next().is_some_and(is_crack_folder)
        && top_dirs(files) == 1
        && !files.iter().any(|f| {
            below(&f.rel, &found.rel).is_some_and(|i| i.contains('/') || is_marker(base(i)))
        });
    let never = |rel: &str| {
        let inside = if found.rel.is_empty() || root_is_crack {
            Some(rel)
        } else {
            below(rel, &found.rel)
        };
        rank::in_never_folder(inside.unwrap_or(rel))
    };
    // programs and installers outside the scene and redistributable folders
    let outside: Vec<&File> = files
        .iter()
        .filter(|f| matches!(ext(&f.rel).as_str(), "exe" | "msi") && !never(&f.rel))
        .collect();
    let how = |f: &File| rank::how_helper(&f.rel, game_name);
    let real: Vec<&File> = outside
        .iter()
        .copied()
        .filter(|f| how(f) == rank::Helper::No)
        .collect();
    // with those whose names only look like a helper's: they may be the game
    let maybe: Vec<&File> = outside
        .iter()
        .copied()
        .filter(|f| matches!(how(f), rank::Helper::No | rank::Helper::LooksLike))
        .collect();

    // 1. a disc image, when no real program is there
    if real.is_empty() {
        let mut isos: Vec<&str> = files
            .iter()
            .filter(|f| ext(&f.rel) == "iso" && depth(&f.rel) <= 2)
            .map(|f| f.rel.as_str())
            .collect();
        isos.sort_by_key(|r| (depth(r), r.to_string()));
        if let Some(rel) = isos.first() {
            return Decision::Disc {
                rel: rel.to_string(),
            };
        }
        let has = |e: &str| files.iter().any(|f| ext(&f.rel) == e);
        let unsupported = if has("mdf") {
            Some("mdf")
        } else if has("mds") {
            Some("mds")
        } else if has("cue") && has("bin") {
            Some("bin+cue")
        } else if has("cue") {
            Some("cue")
        } else if has("chd") {
            Some("chd")
        } else {
            None
        };
        if let Some(e) = unsupported {
            return Decision::Nothing(Nothing::UnsupportedDisc(e.into()));
        }
    }

    // 2. an installed-game marker: that folder is the game and no installer is looked for
    let mut marker_dirs: Vec<&str> = files
        .iter()
        .filter(|f| is_marker(base(&f.rel)) && !never(&f.rel))
        .map(|f| parent(&f.rel))
        .collect();
    marker_dirs.sort_by_key(|d| {
        (
            d.matches('/').count() + usize::from(!d.is_empty()),
            d.to_string(),
        )
    });
    let marker_root = marker_dirs.first().copied();

    // 3. an installer
    let mut installers: Vec<&str> = Vec::new();
    if marker_root.is_none() {
        let exes_at_top = outside
            .iter()
            .filter(|f| is_exe(f) && depth(&f.rel) == 0)
            .count();
        let mut candidates: Vec<&str> = outside
            .iter()
            .filter(|f| is_exe(f) && looks_like_installer(files, &f.rel, exes_at_top))
            .map(|f| f.rel.as_str())
            .collect();
        candidates.sort_by_key(|r| (depth(r), r.to_string()));
        installers.extend(
            candidates
                .iter()
                .take(MAX_PROBED)
                .filter(|r| probe(r))
                .copied(),
        );
        installers.extend(
            outside
                .iter()
                .filter(|f| is_msi(f) && !rank::is_redistributable(&rank::stem_of(&f.rel)))
                .map(|f| f.rel.as_str()),
        );
        installers.sort_by_key(|r| (depth(r), r.to_string()));
    }

    // 4. an installed game: the folder, then the programs in it
    let root: String = marker_root.map(str::to_string).unwrap_or(found.rel.clone());
    let prune = if root.is_empty() && found.rel.is_empty() {
        found.prune.clone()
    } else {
        Vec::new()
    };
    let mut valid: Vec<rank::Program> = Vec::new();
    for f in maybe.iter().filter(|f| is_exe(f)) {
        let Some(inside) = below(&f.rel, &root) else {
            continue;
        };
        if installers.contains(&f.rel.as_str()) || rank::in_never_folder(inside) {
            continue;
        }
        // at least two other items beside it, in its own folder or in the game's folder
        let beside = |dir: &str| items_in(files, dir).saturating_sub(1);
        // a marker proves the folder was installed; without one the folder must look like a game
        if marker_root.is_some() || beside(parent(&f.rel)) >= 2 || beside(&root) >= 2 {
            valid.push(rank::Program {
                rel: f.rel.clone(),
                size: f.size,
            });
        }
    }
    let ranked = rank::rank_programs(
        &valid
            .iter()
            .map(|p| rank::Program {
                rel: below(&p.rel, &root).unwrap_or(&p.rel).to_string(),
                size: p.size,
            })
            .collect::<Vec<_>>(),
        game_name,
    );
    let full = |r: &rank::Ranked| -> String {
        if root.is_empty() {
            r.rel.clone()
        } else {
            format!("{root}/{}", r.rel)
        }
    };
    // candidates: near the top (a doubtful name does not say where that is, unless it is alone),
    // and not demoted unless nothing else is
    let sure = |r: &rank::Ranked| r.group < rank::Group::Doubtful;
    let any_sure = ranked.iter().any(sure);
    let top = rank::shallowest(
        &ranked
            .iter()
            .filter(|r| sure(r) || !any_sure)
            .map(|r| rank::Program {
                rel: r.rel.clone(),
                size: r.size,
            })
            .collect::<Vec<_>>(),
    );
    let near: Vec<&rank::Ranked> = ranked
        .iter()
        .filter(|r| rank::is_near(&r.rel, top))
        .collect();
    let pool: Vec<&rank::Ranked> = if near.is_empty() {
        ranked.iter().collect()
    } else {
        near
    };
    // a doubtful name is one of them beside a program that is not demoted (when it is not itself
    // the name of a launcher or a tool, REQ-WIZA-14) or beside an installer; with a launcher only,
    // the launcher is the game
    let has = |test: fn(rank::Group) -> bool| pool.iter().any(|r| test(r.group));
    let plain = has(|g| g <= rank::Group::Other);
    let demoted = has(|g| g == rank::Group::Demoted);
    let candidates: Vec<&rank::Ranked> = pool
        .iter()
        .copied()
        .filter(|r| match r.group {
            rank::Group::Demoted => !plain,
            rank::Group::Doubtful if plain => !rank::is_demoted(&rank::stem_of(&r.rel)),
            rank::Group::Doubtful => !demoted || !installers.is_empty(),
            _ => true,
        })
        .collect();
    let name_like = candidates
        .iter()
        .filter(|r| r.group == rank::Group::NameLike)
        .count();
    let game_choice = match (candidates.len(), name_like) {
        (0, _) => None,
        (1, _) => Some(Ok(candidates[0])),
        (_, 1) => Some(Ok(*candidates
            .iter()
            .find(|r| r.group == rank::Group::NameLike)
            .expect("one name-like"))),
        _ => Some(Err(())),
    };

    // 5. ask, when a guess would be a coin toss
    let mut rows: Vec<Choice> = Vec::new();
    let ambiguous = match (&game_choice, installers.len()) {
        (_, n) if n >= 2 => true,
        (Some(_), 1) => true,
        (Some(Err(())), _) => true,
        _ => false,
    };
    if ambiguous {
        for i in &installers {
            let size = files.iter().find(|f| f.rel == *i).map_or(0, |f| f.size);
            rows.push(row(i, size, Pick::Installer));
        }
        for r in &candidates {
            rows.push(row(&full(r), r.size, Pick::Program));
        }
        rows.truncate(MAX_CHOICES);
        if let Some(first) = rows.first_mut() {
            first.preselected = true;
        }
        return Decision::Ask {
            choices: rows,
            root,
            prune,
        };
    }
    if let Some(i) = installers.first() {
        return Decision::Installer { rel: i.to_string() };
    }
    if let Some(Ok(r)) = game_choice {
        let program = full(r);
        return Decision::Game {
            root: root.clone(),
            program,
            prune,
        };
    }

    // 6. nothing usable: helpers (or programs in scene folders) are a different thing to say
    // than "no program at all"; a lone game program that failed the test is neither
    let all_programs = files
        .iter()
        .filter(|f| matches!(ext(&f.rel).as_str(), "exe" | "msi"))
        .count();
    let helpers_only = outside.len() < all_programs || maybe.len() < outside.len();
    Decision::Nothing(if helpers_only {
        Nothing::OnlyHelpers
    } else {
        Nothing::NoProgram
    })
}

/// Names of a folder that say nothing about the game (compared whole, any case).
const UNHELPFUL: [&str; 11] = [
    "game",
    "games",
    "files",
    "setup",
    "install",
    "installer",
    "data",
    "app",
    "release",
    "bin",
    "program files",
];

/// Release groups, sites and kinds of release that end an archive's name after a `-`.
const TAGS: [&str; 14] = [
    "gog",
    "fitgirl",
    "repack",
    "elamigos",
    "portable",
    "ankergames",
    "unpackgames",
    "unpackgames.com",
    "rip",
    "codex",
    "skidrow",
    "plaza",
    "reloaded",
    "hi2u",
];

fn is_tag(seg: &str) -> bool {
    let l = seg.trim().to_ascii_lowercase();
    TAGS.contains(&l.as_str())
        || l.starts_with("www.")
        || [".com", ".net", ".org", ".to", ".io", ".cc", ".info"]
            .iter()
            .any(|t| l.contains('.') && l.ends_with(t))
}

/// `v1.2.3` at the end (after a space, dot or dash): taken off.
fn strip_version(s: &str) -> String {
    let b = s.as_bytes();
    for i in (0..b.len()).rev() {
        if (b[i] == b'v' || b[i] == b'V')
            && (i == 0 || matches!(b[i - 1], b' ' | b'.' | b'-'))
            && i + 1 < b.len()
            && b[i + 1..].iter().all(|c| c.is_ascii_digit() || *c == b'.')
            && b[i + 1].is_ascii_digit()
        {
            return s[..i].to_string();
        }
    }
    s.to_string()
}

/// `Build 12345` at the end: taken off.
fn strip_build(s: &str) -> String {
    let l = s.to_ascii_lowercase();
    if let Some(i) = l.rfind("build") {
        let rest = &l[i + 5..];
        let digits = rest.trim_start_matches([' ', '.', '-']);
        let boundary = i == 0 || matches!(l.as_bytes()[i - 1], b' ' | b'.' | b'-');
        if boundary
            && !digits.is_empty()
            && digits.len() < rest.len()
            && digits.bytes().all(|c| c.is_ascii_digit())
        {
            return s[..i].to_string();
        }
    }
    s.to_string()
}

fn clean_stem(stem: &str) -> String {
    let mut s = stem.replace('_', " ");
    // `[FitGirl Repack]`: any bracketed tag
    while let (Some(a), Some(b)) = (s.find('['), s.find(']')) {
        if a < b {
            s.replace_range(a..=b, "");
        } else {
            break;
        }
    }
    loop {
        let before = s.trim_matches([' ', '-', '.']).to_string();
        let mut t = before.clone();
        match t.rfind('-') {
            Some(i) if is_tag(&t[i + 1..]) => t.truncate(i),
            None if is_tag(&t) => t.clear(),
            _ => {}
        }
        t = strip_build(&strip_version(&t));
        if t.trim_matches([' ', '-', '.']) == before {
            s = before;
            break;
        }
        s = t;
    }
    s.replace(['.', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The proposed name of the game (RULE-WIZA-08): the game's folder when it says something, else
/// the archive's name with the release tags taken off; never empty.
pub fn propose_name(top_folder: Option<&str>, archive_stem: &str) -> String {
    if let Some(f) = top_folder {
        let f = f.trim_matches([' ', '.']);
        let lower = f.to_ascii_lowercase();
        if !f.is_empty()
            && !UNHELPFUL.contains(&lower.as_str())
            && !is_tag(&lower)
            && !is_scene_folder(f)
        {
            return f.to_string();
        }
    }
    let name = clean_stem(archive_stem);
    if name.is_empty() {
        "Game".into()
    } else {
        name
    }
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
    fn a_game_whose_own_folder_is_named_like_a_never_folder_is_a_game() {
        // DEF-WIZA4A-01, TA ruling 6(c): the root's own name is not tested; names below it are
        for r in ["Bonus", "VC", "Crash", "Update", "Redist", "Soundtrack"] {
            let play = format!("{r}/Play.exe");
            let a = format!("{r}/a.pak");
            let b = format!("{r}/b.pak");
            assert_eq!(
                decided(&[&play, &a, &b], r, &[]),
                game(r, &play),
                "root {r}"
            );
        }
        // an installed-game marker inside such a root is not discarded either
        assert_eq!(
            decided(
                &["Update/steam_appid.txt", "Update/Play.exe"],
                "Update",
                &[]
            ),
            game("Update", "Update/Play.exe")
        );
        // below the root the folder names still count, as whole components
        assert_eq!(
            decided(
                &["G/Play.exe", "G/a.pak", "G/b.pak", "G/Crash/c.exe"],
                "G",
                &[]
            ),
            game("G", "G/Play.exe")
        );
    }

    #[test]
    fn a_crack_named_root_is_a_crack_only_when_it_is_flat_alone_and_unmarked() {
        // TA 11d: `Reloaded/` with a subfolder is a game
        assert_eq!(
            decided(
                &["Reloaded/Game.exe", "Reloaded/a.dll", "Reloaded/data/x.pak"],
                "Game",
                &[]
            ),
            game("Reloaded", "Reloaded/Game.exe")
        );
        // `Crack/` with only a program and dlls stays helpers
        assert_eq!(
            decided(
                &["Crack/Game.exe", "Crack/a.dll", "Crack/b.dll"],
                "Game",
                &[]
            ),
            Decision::Nothing(Nothing::OnlyHelpers)
        );
        // `Fix/` beside a real `Game/` is unchanged
        assert_eq!(
            decided(
                &["Fix/Game.exe", "Game/Game.exe", "Game/x.dat", "Game/y.dat"],
                "Game",
                &[]
            ),
            game("Game", "Game/Game.exe")
        );
        // a marker wins over the name
        assert_eq!(
            decided(
                &["Crack/Game.exe", "Crack/steam_appid.txt", "Crack/a.dll"],
                "Game",
                &[]
            ),
            game("Crack", "Crack/Game.exe")
        );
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
        let Decision::Ask { choices: rows, .. } = d else {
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
        let Decision::Ask { choices: rows, .. } = decided(&items, "Pack", &[]) else {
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
        let Decision::Ask { choices: rows, .. } = decided(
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
        let Decision::Ask { choices: rows, .. } = decided(
            &["a/setup.exe", "b/setup.exe"],
            "G",
            &["a/setup.exe", "b/setup.exe"],
        ) else {
            panic!()
        };
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.what == Pick::Installer));
    }

    /// The programs of the question, the likeliest first.
    fn rows_of(d: Decision) -> Vec<String> {
        let Decision::Ask { choices, .. } = d else {
            panic!("not a question: {d:?}")
        };
        assert!(choices[0].preselected);
        choices.into_iter().map(|c| c.rel).collect()
    }

    /// Four real games whose names have a word of the helpers in them.
    const NAMED_LIKE_HELPERS: [&str; 4] =
        ["Dispatch", "Patchwork", "LunarCommander", "Configurator"];

    #[test]
    fn a_game_named_like_a_helper_is_the_game_when_it_is_alone() {
        for n in NAMED_LIKE_HELPERS {
            let exe = format!("G/{n}.exe");
            let items = [exe.as_str(), "G/a.dll", "G/data/b.pak", "G/unins000.exe"];
            // whatever the archive is called
            for name in [n, "Pack"] {
                assert_eq!(decided(&items[..3], name, &[]), game("G", &exe), "{n}");
                assert_eq!(decided(&items, name, &[]), game("G", &exe), "{n}, marked");
            }
        }
    }

    #[test]
    fn a_game_named_like_a_helper_beside_an_installer_is_a_question() {
        for n in NAMED_LIKE_HELPERS {
            let exe = format!("G/{n}.exe");
            let items = ["setup.exe", exe.as_str(), "G/a.dll", "G/b.pak"];
            let rows = rows_of(decided(&items, "Pack", &["setup.exe"]));
            assert_eq!(rows, ["setup.exe", exe.as_str()], "{n}");
        }
    }

    #[test]
    fn a_game_named_like_a_helper_beside_another_game_is_a_question() {
        for n in ["Dispatch", "Patchwork", "LunarCommander"] {
            let exe = format!("G/{n}.exe");
            let items = [exe.as_str(), "G/Other.exe", "G/a.dll", "G/b.pak"];
            let rows = rows_of(decided(&items, "Pack", &[]));
            assert_eq!(rows, ["G/Other.exe", exe.as_str()], "{n}");
            // the name of the archive tells them apart, as for any two programs
            assert_eq!(decided(&items, n, &[]), game("G", &exe), "{n}");
            assert_eq!(decided(&items, "Other", &[]), game("G", "G/Other.exe"));
        }
    }

    #[test]
    fn helpers_beside_a_game_or_an_installer_are_no_question() {
        let helpers = [
            "G/GameConfig.exe",
            "G/GameUpdater.exe",
            "G/gameconfig.exe",
            "G/autoupdate.exe",
            "G/UE4PrereqSetup_x64.exe",
            "G/notification_helper.exe",
            "G/UnityCrashHandler64.exe",
            "G/BsSndRpt.exe",
            "G/7z.exe",
            "G/unarc.exe",
            "G/PhysX_9.21.exe",
            "G/NDP472-KB4054530.exe",
            "G/directx_Jun2010_redist.exe",
            "G/vcredist_x86.exe",
        ];
        for h in helpers {
            let items = ["G/Game.exe", h, "G/a.dll", "G/b.pak"];
            assert_eq!(decided(&items, "Pack", &[]), game("G", "G/Game.exe"), "{h}");
            let items = ["G/setup.exe", h, "G/a.bin", "G/b.bin"];
            assert_eq!(
                decided(&items, "Pack", &["G/setup.exe"]),
                Decision::Installer {
                    rel: "G/setup.exe".into()
                },
                "{h}"
            );
        }
    }

    /// Helpers in one word, which a dictionary would not tell from `Dispatch`.
    const ONE_WORD: [&str; 10] = [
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
    ];

    // DEF-1 (REQ-WIZA-14)
    #[test]
    fn a_launcher_beside_a_name_with_a_helpers_word_is_the_game() {
        // also a name that no list knows, and the real ones: with a launcher nothing is asked
        for n in ONE_WORD
            .into_iter()
            .chain(["mygamepatch", "Dispatch", "Configurator"])
        {
            let exe = format!("G/{n}.exe");
            for (launcher, name) in [("G/GameLauncher.exe", "Pack"), ("G/FooLauncher.exe", "Foo")] {
                let items = [launcher, exe.as_str(), "G/a.dll", "G/b.pak"];
                assert_eq!(decided(&items, name, &[]), game("G", launcher), "{n}");
            }
        }
        // the archive has the name of the game: that is the game
        let items = ["G/Launcher.exe", "G/Dispatch.exe", "G/a.dll", "G/b.pak"];
        assert_eq!(
            decided(&items, "Dispatch", &[]),
            game("G", "G/Dispatch.exe")
        );
        // a doubtful name higher up does not put the launcher out of reach
        let items = ["Dispatch.exe", "a.dll", "b/c/d/Launcher.exe", "b/c/d/x.pak"];
        assert_eq!(decided(&items, "Pack", &[]), game("", "b/c/d/Launcher.exe"));
    }

    #[test]
    fn helpers_in_one_word_beside_a_game_or_an_installer_are_no_question() {
        for n in ONE_WORD {
            let exe = format!("G/{n}.exe");
            let items = ["G/Game.exe", exe.as_str(), "G/a.dll", "G/b.pak"];
            assert_eq!(decided(&items, "Pack", &[]), game("G", "G/Game.exe"), "{n}");
            let items = ["G/setup.exe", exe.as_str(), "G/a.bin", "G/b.bin"];
            let d = decided(&items, "Pack", &["G/setup.exe"]);
            assert!(matches!(d, Decision::Installer { .. }), "{n}: {d:?}");
        }
    }

    // DEF-2 (REQ-WIZA-16)
    #[test]
    fn an_archive_with_only_a_tool_or_a_patch_says_only_helpers() {
        let tools = [
            "unarc",
            "7z",
            "7za",
            "BsSndRpt",
            "notification_helper",
            "AutoUpdate",
            "GameUpdater",
            "GameSetup",
            "GameConfig",
            "InstallerTool",
            "MyGame-Patch",
            "MyGamePatch",
            "MyGame_v1.2_update",
        ];
        for n in tools.into_iter().chain(ONE_WORD) {
            let exe = format!("G/{n}.exe");
            let items = [exe.as_str(), "G/a.dll", "G/b.pak"];
            // also when the archive is called like the tool, or like the game it is for
            for name in ["Pack", n, "MyGame"] {
                assert_eq!(
                    decided(&items, name, &[]),
                    Decision::Nothing(Nothing::OnlyHelpers),
                    "{n} in {name}"
                );
            }
        }
        // in one word, told by the name of the game
        let items = ["G/mygamepatch.exe", "G/a.dll", "G/b.pak"];
        assert_eq!(
            decided(&items, "My Game", &[]),
            Decision::Nothing(Nothing::OnlyHelpers)
        );
    }

    #[test]
    fn a_game_named_like_a_helper_with_too_little_beside_it_is_not_blamed_on_helpers() {
        for n in NAMED_LIKE_HELPERS {
            let exe = format!("G/{n}.exe");
            for name in [n, "Pack"] {
                for items in [&[exe.as_str()][..], &[&exe, "G/readme.txt", "G/a.pak"]] {
                    assert_eq!(
                        decided(items, name, &[]),
                        Decision::Nothing(Nothing::NoProgram),
                        "{n} in {name}, as any other name"
                    );
                }
            }
        }
    }

    #[test]
    fn redistributables_alone_are_still_only_helpers() {
        for h in [
            "PhysX_9.21.exe",
            "NDP472-KB4054530.exe",
            "directx_Jun2010_redist.exe",
            "xnafx40.exe",
        ] {
            assert_eq!(
                decided(&[h, "a.dll", "b.dll"], "Pack", &[]),
                Decision::Nothing(Nothing::OnlyHelpers),
                "{h}"
            );
        }
    }

    #[test]
    fn a_disc_image_beside_a_name_that_only_looks_like_a_helper_is_the_disc_as_before() {
        let items = ["G/Patchwork.exe", "G/a.dll", "G/b.pak", "G/disc.iso"];
        assert_eq!(
            decided(&items, "Pack", &[]),
            Decision::Disc {
                rel: "G/disc.iso".into()
            }
        );
        // the archive has the name of the program: that is the game, as for any other name
        assert_eq!(
            decided(&items, "Patchwork", &[]),
            game("G", "G/Patchwork.exe")
        );
    }

    /// A file and its size.
    type Sized<'a> = (&'a str, u64);

    /// A tree with a size per file, decided with `setup.exe` files as installers.
    fn sized(items: &[Sized], name: &str) -> Decision {
        let files: Vec<File> = items
            .iter()
            .map(|(rel, size)| File {
                rel: rel.to_string(),
                size: *size,
            })
            .collect();
        decide(&files, name, &|rel| rel.ends_with("setup.exe"))
    }

    // A1
    #[test]
    fn the_rows_of_the_question_carry_the_size_of_their_file() {
        let d = sized(
            &[
                ("setup.exe", 700),
                ("Game/game.exe", 42),
                ("Game/a.dat", 1),
                ("Game/b.dat", 2),
            ],
            "Game",
        );
        let Decision::Ask { choices, .. } = d else {
            panic!("{d:?}")
        };
        let rows: Vec<_> = choices.iter().map(|c| (c.rel.as_str(), c.size)).collect();
        assert_eq!(rows, [("setup.exe", 700), ("Game/game.exe", 42)]);
    }

    // A1
    #[test]
    fn the_question_keeps_the_folder_and_the_names_to_remove_of_the_same_tree_without_it() {
        // (the tree with one program, what makes it a question)
        let trees: [(&[Sized], &[Sized]); 3] = [
            // the game in a folder, notes beside it
            (
                &[
                    ("Pack/Bin/one.exe", 5),
                    ("Pack/Bin/a.dll", 1),
                    ("Pack/Bin/b.dll", 1),
                    ("Pack/Data/a.pak", 9),
                    ("Read Me.txt", 1),
                ],
                &[("Pack/Bin/two.exe", 6)],
            ),
            // the game at the top, with names to remove
            (
                &[
                    ("one.exe", 5),
                    ("data/a.pak", 9),
                    ("data/b.pak", 9),
                    ("Read Me.txt", 1),
                    ("Crack/one.exe", 5),
                ],
                &[("two.exe", 6)],
            ),
            // a marker names the folder, which is not the one the tree alone gives (the top)
            (
                &[
                    ("Movies/a.bik", 1),
                    ("Read Me.txt", 1),
                    ("Deep/one.exe", 5),
                    ("Deep/steam_emu.ini", 1),
                ],
                &[("Deep/two.exe", 6)],
            ),
        ];
        for (tree, second) in trees {
            let clear = sized(tree, "Zed");
            let Decision::Game { root, prune, .. } = clear else {
                panic!("{clear:?}")
            };
            let both = sized(&[tree, second].concat(), "Zed");
            let Decision::Ask {
                choices,
                root: asked_root,
                prune: asked_prune,
            } = both
            else {
                panic!("{both:?}")
            };
            assert_eq!(choices.len(), 2, "{choices:?}");
            assert_eq!((asked_root, asked_prune), (root, prune));
        }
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
        let Decision::Ask { choices: rows, .. } = decided(&refs, "Pack", &[]) else {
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
