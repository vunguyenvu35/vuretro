//! What a program of a game's prefix means for the session (tech design PC-HANDOFF-1, section 2):
//! whether it keeps the session open. By its name only; that it is the prefix's is proven by the tie.

use super::matching::{program_of, LOADERS};
use super::prefix::is_service;
use super::ProcInfo;

/// What a process tied to the game's prefix is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Keeps the session open until it ends.
    Program,
    /// Keeps it open until another program has been seen; after that it is passing.
    Updater,
    /// Waited for a short time only.
    Passing,
    /// Never keeps it open.
    Service,
}

/// Crash reporters and anti-cheat services, by a part of the file name that no game's name holds.
/// Plain `crash`, `crashpad` (`CrashPaddle.exe`), `patch`, `config`, `setup` and `install` are not
/// here: a game or the step before it can have such a name.
const PASSING: [&str; 6] = [
    "crashpad_handler",
    "crashhandler",
    "crashreport",
    "crashsender",
    "bssndrpt",
    "easyanticheat",
];

/// BattlEye's programs, by the start of the file name: `CubeClient.exe` is a game.
const PASSING_AT_START: [&str; 2] = ["beservice", "beclient"];

/// Wine's own programs, which can show a bare name (`cmd`, `start.exe`). A service without its folder
/// is one of them: else it would keep "Playing" on for ever.
const WINES_OWN: [&str; 17] = [
    "cmd",
    "start",
    "wineboot",
    "rundll32",
    "msiexec",
    "winedbg",
    "conhost",
    "explorer",
    "reg",
    "regedit",
    "regsvr32",
    "winecfg",
    "services",
    "winedevice",
    "plugplay",
    "svchost",
    "rpcss",
];

/// What `p` is. `young`: it was first seen at most 5 s ago, on the session's own clock. When in
/// doubt it is a program: that only keeps "Playing" on, and never stops a game.
pub fn class_of(p: &ProcInfo, young: bool) -> Class {
    let nameless = if young {
        Class::Passing
    } else {
        Class::Program
    };
    let mut p = p.clone();
    // `<path>/wine C:\...`: a process that has only just started
    if p.cmd.first().is_some_and(|first| is_loader_path(first)) {
        if young {
            return nameless;
        }
        p.cmd.remove(0);
    }
    if is_service(&p) {
        return Class::Service;
    }
    let Some(program) = name_of(&p.cmd) else {
        return nameless;
    };
    let program = program.to_lowercase().replace('/', "\\");
    let file = program.rsplit('\\').next().unwrap_or(&program);
    let bare = file.len() == program.len();
    let own = WINES_OWN.contains(&file.strip_suffix(".exe").unwrap_or(file));
    if program.starts_with(r"c:\windows\")
        || (bare && own)
        || PASSING.iter().any(|part| file.contains(part))
        || PASSING_AT_START.iter().any(|name| file.starts_with(name))
    {
        Class::Passing
    } else if file.contains("update") {
        Class::Updater
    } else {
        Class::Program
    }
}

/// Whether a first argument is Wine's loader, a Mac program.
fn is_loader_path(first: &str) -> bool {
    LOADERS.contains(&first.rsplit('/').next().unwrap_or(first))
}

/// The program a command line names, bare or with its path. Without an `.exe` it is what stands in
/// quotes, or the first word. `Start Game.exe` is one name; `cmd /c game.exe` is `cmd`.
fn name_of(cmd: &[String]) -> Option<String> {
    let line = cmd.first()?.trim();
    if let Some(quoted) = line.strip_prefix('"') {
        let name = quoted.split('"').next().unwrap_or(quoted);
        return (!name.is_empty()).then(|| name.to_string());
    }
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    let with_options = rest.trim_start().starts_with(['/', '-']);
    match program_of(cmd) {
        Some(program) if !(with_options && !word.contains('\\')) => Some(program),
        _ => (!word.is_empty()).then(|| word.to_string()),
    }
}
