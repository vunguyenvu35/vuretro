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
