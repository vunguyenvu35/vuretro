//! The one command builder of the Steam path (tech design 3.2): every Wine process of Steam's
//! setup and of Steam itself is made here. The program is the engine's own `bin/wine` or
//! `bin/wineserver`, by its absolute path, started directly: never a shell, `env`, `nohup`,
//! `open` or anything under `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`, whose start strips the
//! `DYLD_*` variables the engine needs (SIP, RULE-WINE-21). The arguments come from a closed
//! list: nothing can carry `-login` or free text (REQ-STEAM-08).

use std::path::{Path, PathBuf};
use std::process::Command;
use vuretro_core::paths::Paths;

/// Steam's program, as Windows sees it.
pub const STEAM_EXE: &str = r"C:\Program Files (x86)\Steam\steam.exe";
/// The installer's copy inside the prefix (there is no `z:` drive).
pub const INSTALLER_EXE: &str = r"C:\steamsetup\SteamSetup.exe";

/// What `steam.exe` is asked (the closed list).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamArg {
    /// No flag: the main window (Open Steam, the first start).
    Plain,
    /// `-silent` (Play, slice 3).
    Silent,
    /// `-shutdown`.
    Shutdown,
    /// `-applaunch <appid>` (slice 3).
    AppLaunch(u32),
    /// `steam://uninstall/<appid>` (slice 2).
    Uninstall(u32),
}

/// A process of the Steam path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `wine winecfg /v win10` (exactly as E1).
    SetWindows10,
    /// `wine C:\steamsetup\SteamSetup.exe /S`.
    Install,
    /// `wine C:\Program Files (x86)\Steam\steam.exe [arg]`.
    Steam(SteamArg),
    /// `wineserver -k` for the Steam prefix only.
    ServerKill,
    /// `wineserver -w` for the Steam prefix only.
    ServerWait,
}

/// A command, ready to start: what the tests look at, and what `command()` turns into a process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    /// The working folder (used when it exists).
    pub cwd: PathBuf,
}

/// The Steam prefix of a data folder.
pub fn prefix_of(paths: &Paths) -> PathBuf {
    paths.native_dir().join("steam").join("prefix")
}

/// The folder of Steam's client inside the prefix.
pub fn steam_dir(prefix: &Path) -> PathBuf {
    prefix
        .join("drive_c")
        .join("Program Files (x86)")
        .join("Steam")
}

/// Build the command of `action`, with the engine whose Wine is `wine` and this machine's
/// `(apple_silicon, translated)`.
pub fn build(paths: &Paths, wine: &Path, machine: (bool, bool), action: Action) -> Built {
    let _ = (paths, wine, machine, action);
    todo!()
}

impl Built {
    /// The process to start (stdin, stdout and stderr are the caller's).
    pub fn command(&self) -> Command {
        todo!()
    }
}
