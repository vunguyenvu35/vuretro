//! Setting the original Windows version of Road Rash up to run under Wine on this computer.
//!
//! What the game needs, found by running it and reading what it asked for:
//! - a Wine (taken from the computer if it has one; a macOS build of Wine from github.com/Gcenx,
//!   pinned to one version and checked against its SHA-256, when it has none);
//! - a stand-in for `AWEMAN32.DLL`, the manager of the Sound Blaster AWE32, which talks to a
//!   16-bit driver that Wine on macOS cannot run: the stand-in answers every message with an
//!   error, as a computer with no such card would;
//! - a CD-ROM drive (`D:`) that holds the game's files in a `RoadRash` folder;
//! - the entries in the registry that the installer of the disc writes;
//! - a virtual desktop of 640x480, because the game changes the screen mode to 256 colours.

use super::engines;
use super::game_fixes;
use super::gptk;
use super::install_mark;
use super::installer::offline_dirs;
use super::installer_kind::{self, Kind};
use super::native_installer::{find_tool, run, search_path, surely_unused};
use super::pc_profile;
use super::pc_recipes::{self, Recipe};
use super::pe_info;
use super::renderer_files::{self, Folder, Outcome, Record, What};
use super::renderer_log;
use crate::iso::Iso;
use crate::safe_file;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use vuretro_core::paths::Paths;
use vuretro_core::pcprofile::{InstallerInfo, PcInstalled, PcInstallerInfo, PcProfile, PcProgram};
use vuretro_core::ports::NativeSpec;

/// The Wine that is fetched when the computer has none: a build for macOS, of one version.
const WINE_URL: &str = "https://github.com/Gcenx/macOS_Wine_builds/releases/download/11.21/wine-staging-11.21-osx64.tar.xz";
const WINE_SHA256: &str = "d7bcd5abf4df27aae397a7898aef074fea4a2e0b51e0a55aa9659517bbf9d452";
const WINE_BYTES: u64 = 228_148_688;
/// cnc-ddraw (github.com/FunkyFr3sh/cnc-ddraw, MIT): a replacement for `ddraw.dll` that draws a
/// DirectDraw game in an ordinary window, with the title bar and buttons of the Mac. Fetched
/// when a game is set up, pinned to one version and checked against its SHA-256.
const DDRAW_URL: &str =
    "https://github.com/FunkyFr3sh/cnc-ddraw/releases/download/v7.1.0.0/cnc-ddraw.zip";
const DDRAW_SHA256: &str = "0b13ab89a64c9918189b1dadd449ef6ed3cb3b7b19cabd96d8adbd95505bb908";
const DDRAW_MAX_BYTES: u64 = 8 << 20;
/// Where the program of that Wine is, from the folder it is unpacked in.
const WINE_PROGRAM: &str = "Wine Staging.app/Contents/Resources/wine/bin/wine";

/// A stand-in for `AWEMAN32.DLL`: a minimal PE32 DLL whose only export, ordinal 2
/// `AWEManager` (stdcall, four DWORD arguments), returns the error 0x65 for every message. A
/// program that needs the AWE32 driver then goes on as if there were no such card.
pub fn aweman32_stub() -> Vec<u8> {
    const IMAGE_BASE: u32 = 0x1000_0000;
    const SECT_RVA: u32 = 0x1000;
    const FILE_ALIGN: usize = 0x200;
    let rva = |off: usize| SECT_RVA + off as u32;

    let mut section = vec![0u8; FILE_ALIGN];
    section[0x00..0x08].copy_from_slice(&[0xB8, 1, 0, 0, 0, 0xC2, 0x0C, 0x00]); // DllMain: eax = 1
    section[0x10..0x18].copy_from_slice(&[0xB8, 0x65, 0, 0, 0, 0xC2, 0x10, 0x00]); // eax = 0x65

    let (dll_name, fn_name) = (b"AWEMAN32.dll\0", b"AWEManager\0");
    let exp = 0x20usize;
    let (funcs, names, ords) = (exp + 40, exp + 44, exp + 48);
    let name_at = ords + 4;
    let fn_name_at = name_at + dll_name.len();
    let end = fn_name_at + fn_name.len();

    let mut dir = Vec::new();
    for v in [0u32, 0] {
        dir.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0u16, 0] {
        dir.extend_from_slice(&v.to_le_bytes());
    }
    for v in [rva(name_at), 2, 1, 1, rva(funcs), rva(names), rva(ords)] {
        dir.extend_from_slice(&v.to_le_bytes());
    }
    section[exp..exp + 40].copy_from_slice(&dir);
    section[funcs..funcs + 4].copy_from_slice(&rva(0x10).to_le_bytes());
    section[names..names + 4].copy_from_slice(&rva(fn_name_at).to_le_bytes());
    section[ords..ords + 2].copy_from_slice(&0u16.to_le_bytes());
    section[name_at..name_at + dll_name.len()].copy_from_slice(dll_name);
    section[fn_name_at..fn_name_at + fn_name.len()].copy_from_slice(fn_name);

    let mut h: Vec<u8> = Vec::new();
    let mut dos = vec![0u8; 0x40];
    dos[0..2].copy_from_slice(b"MZ");
    dos[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
    h.extend_from_slice(&dos);
    h.extend_from_slice(b"PE\0\0");
    // the file header: i386, one section, 224 bytes of optional header, a DLL
    for v in [0x14Cu16, 1] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0u32, 0, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0xE0u16, 0x2102] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    // the optional header
    h.extend_from_slice(&0x10Bu16.to_le_bytes());
    h.extend_from_slice(&[14, 0]);
    for v in [
        0x200u32,
        0,
        0,
        SECT_RVA,
        SECT_RVA,
        0x2000,
        IMAGE_BASE,
        0x1000,
        FILE_ALIGN as u32,
    ] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [4u16, 0, 0, 0, 4, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0u32, 0x2000, 0x200, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [2u16, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0x10_0000u32, 0x1000, 0x10_0000, 0x1000, 0, 16] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    // the data directories: the export table first
    let mut dirs = vec![0u8; 16 * 8];
    dirs[0..4].copy_from_slice(&rva(exp).to_le_bytes());
    dirs[4..8].copy_from_slice(&((end - exp) as u32).to_le_bytes());
    h.extend_from_slice(&dirs);
    // the section header
    h.extend_from_slice(b".text\0\0\0");
    for v in [0x200u32, SECT_RVA, 0x200, FILE_ALIGN as u32, 0, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0u16, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    h.extend_from_slice(&0x6000_0020u32.to_le_bytes());
    h.resize(FILE_ALIGN, 0);
    h.extend_from_slice(&section);
    h
}

/// Whether a program that no installer kind claims is a game that is there already (no
/// installer): its name does not say setup, and its folder holds data beside it. A name that only
/// looks like it (`Dispatch.exe`, "patch") needs a library or a folder of data there too.
fn is_preinstalled(file: &Path) -> bool {
    use crate::archive::rank::{how_helper, is_never_program_folder, Helper};
    let name = file
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = crate::archive::rank::stem_of(&name);
    const INSTALLERS: [&str; 6] = ["setup", "install", "unins", "update", "patch", "redist"];
    let in_doubt = INSTALLERS.iter().any(|w| stem.contains(w));
    if in_doubt && how_helper(&name, "") != Helper::LooksLike {
        return false;
    }
    let beside: Vec<PathBuf> = file
        .parent()
        .and_then(|d| std::fs::read_dir(d).ok())
        .map(|d| d.flatten().map(|e| e.path()).filter(|p| p != file))
        .into_iter()
        .flatten()
        .collect();
    let of_a_game = |p: &PathBuf| {
        if p.is_dir() {
            return p
                .file_name()
                .is_some_and(|n| !is_never_program_folder(&n.to_string_lossy()));
        }
        p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dll"))
    };
    beside.len() >= 2 && (!in_doubt || beside.iter().any(of_a_game))
}

/// A program that does nothing and ends with success: a minimal PE32 executable whose entry
/// point is `xor eax,eax; ret 4`.
pub fn succeed_exe() -> Vec<u8> {
    const FILE_ALIGN: usize = 0x200;
    const SECT_RVA: u32 = 0x1000;
    let mut h: Vec<u8> = Vec::new();
    let mut dos = vec![0u8; 0x40];
    dos[0..2].copy_from_slice(b"MZ");
    dos[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
    h.extend_from_slice(&dos);
    h.extend_from_slice(b"PE\0\0");
    // the file header: i386, one section, 224 bytes of optional header, an executable
    for v in [0x14Cu16, 1] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0u32, 0, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0xE0u16, 0x0102] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    // the optional header: the entry point is at the start of the section
    h.extend_from_slice(&0x10Bu16.to_le_bytes());
    h.extend_from_slice(&[14, 0]);
    for v in [
        0x200u32,
        0,
        0,
        SECT_RVA,
        SECT_RVA,
        0x2000,
        0x0040_0000,
        0x1000,
        FILE_ALIGN as u32,
    ] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [4u16, 0, 0, 0, 4, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0u32, 0x2000, 0x200, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    // the subsystem: a window program, so that no console opens
    for v in [2u16, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0x10_0000u32, 0x1000, 0x10_0000, 0x1000, 0, 16] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    h.extend_from_slice(&[0u8; 16 * 8]);
    h.extend_from_slice(b".text\0\0\0");
    for v in [0x200u32, SECT_RVA, 0x200, FILE_ALIGN as u32, 0, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    for v in [0u16, 0] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    h.extend_from_slice(&0x6000_0020u32.to_le_bytes());
    h.resize(FILE_ALIGN, 0);
    let mut code = vec![0u8; FILE_ALIGN];
    code[..5].copy_from_slice(&[0x31, 0xC0, 0xC2, 0x04, 0x00]);
    h.extend_from_slice(&code);
    h
}

/// While an installer runs, `regsvr32` of the game's Windows does nothing and succeeds: an
/// installer that registers a library with a command Wine does not understand (`regsvr32
/// /sFILE.DLL`) would stop on a message box that no one is there to close. The real programs are
/// put back when this is dropped (and at the next install, if the app ended in between).
struct QuietRegsvr {
    swapped: Vec<(PathBuf, PathBuf)>,
}

impl QuietRegsvr {
    fn new(drive_c: &Path) -> Self {
        let mut swapped = Vec::new();
        for dir in ["system32", "syswow64"] {
            let real = drive_c.join("windows").join(dir).join("regsvr32.exe");
            let kept = real.with_file_name("regsvr32.exe.vuretro");
            if kept.is_file() {
                // an earlier install ended before it could put it back
                let _ = std::fs::rename(&kept, &real);
            }
            if real.is_file() && std::fs::rename(&real, &kept).is_ok() {
                if std::fs::write(&real, succeed_exe()).is_ok() {
                    swapped.push((real, kept));
                } else {
                    let _ = std::fs::rename(&kept, &real);
                }
            }
        }
        QuietRegsvr { swapped }
    }
}

impl Drop for QuietRegsvr {
    fn drop(&mut self) {
        for (real, kept) in &self.swapped {
            let _ = std::fs::remove_file(real);
            let _ = std::fs::rename(kept, real);
        }
    }
}

/// Copy a folder with everything in it. Links are followed; one that leads back to a folder that
/// is being copied already, to one of `keep_out`, or only to itself, is left out and told: the
/// copy would never end, or take a whole disk with it.
fn copy_tree(from: &Path, to: &Path, count: &mut usize, log: &dyn Fn(&str)) -> Result<(), String> {
    // made first: only a folder that is there has a real path
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    copy_below(from, to, &mut keep_out(from, to), count, log)
}

/// The path of a folder without links in it, to know the folder again. Of one that is not there
/// yet: that of the nearest folder above it that is, with the rest.
fn real_path(folder: &Path) -> PathBuf {
    if let Ok(real) = std::fs::canonicalize(folder) {
        return real;
    }
    match (folder.parent(), folder.file_name()) {
        (Some(above), Some(name)) if !above.as_os_str().is_empty() => real_path(above).join(name),
        _ => folder.to_path_buf(),
    }
}

/// A folder as the system knows it: two paths can be one folder without a link (macOS shows the
/// folders of the data volume at `/` and at `/System/Volumes/Data`).
struct RealFolder {
    path: PathBuf,
    /// Its volume and its number there, where the system tells (Unix) and it is there.
    id: Option<(u64, u64)>,
}

impl RealFolder {
    fn of(folder: &Path) -> RealFolder {
        RealFolder::at(real_path(folder))
    }

    /// `path`: without links.
    fn at(path: PathBuf) -> RealFolder {
        let id = folder_id(&path);
        RealFolder { path, id }
    }

    fn same(&self, other: &RealFolder) -> bool {
        self.path == other.path || (self.id.is_some() && self.id == other.id)
    }
}

#[cfg(unix)]
fn folder_id(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(path).ok()?;
    // some file systems have no numbers
    (m.ino() != 0).then(|| (m.dev(), m.ino()))
}

#[cfg(not(unix))]
fn folder_id(_: &Path) -> Option<(u64, u64)> {
    None
}

/// A folder and all that hold it, up to `/`.
fn around(folder: &Path) -> Vec<RealFolder> {
    /// Where macOS shows its data volume as a whole.
    const DATA_VOLUME: &str = "/System/Volumes/Data";
    let real = real_path(folder);
    let mut all: Vec<RealFolder> = real
        .ancestors()
        .map(|a| RealFolder::at(a.to_path_buf()))
        .collect();
    // on that volume, the folders above it at its other place hold this one too
    let there = |f: &RealFolder| {
        f.path
            .strip_prefix("/")
            .is_ok_and(|rel| f.id.is_some() && folder_id(&Path::new(DATA_VOLUME).join(rel)) == f.id)
    };
    if cfg!(target_os = "macos") && !real.starts_with(DATA_VOLUME) && all.iter().any(there) {
        all.extend(
            Path::new(DATA_VOLUME)
                .ancestors()
                .map(|a| RealFolder::at(a.to_path_buf())),
        );
    }
    all
}

/// The real folders that a copy of `from` to `to` never enters: `to`, and all that hold `to` or
/// `from`, up to `/`. A link to one of them would bring in the person's own files, or the copy
/// itself. `from` is not among them.
fn keep_out(from: &Path, to: &Path) -> Vec<RealFolder> {
    let own = RealFolder::of(from);
    let mut out: Vec<RealFolder> = Vec::new();
    for folder in around(to).into_iter().chain(around(from)) {
        if !folder.same(&own) && !out.iter().any(|o| o.same(&folder)) {
            out.push(folder);
        }
    }
    out
}

/// Whether `folder` is `inside` or a folder above it.
fn holds(folder: &Path, inside: &Path) -> bool {
    let folder = RealFolder::of(folder);
    around(inside).iter().any(|f| f.same(&folder))
}

/// `above`: the real folders of `keep_out`, then those that are being copied, from the first one
/// down to the one that holds `from`.
fn copy_below(
    from: &Path,
    to: &Path,
    above: &mut Vec<RealFolder>,
    count: &mut usize,
    log: &dyn Fn(&str),
) -> Result<(), String> {
    let left_out = |path: &Path| {
        log(&format!(
            "  {} is left out: it leads to a folder around the game, or to the copy itself",
            path.display()
        ))
    };
    let real = RealFolder::of(from);
    if above.iter().any(|f| f.same(&real)) {
        left_out(from);
        return Ok(());
    }
    above.push(real);
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let target = to.join(e.file_name());
        if e.path().is_dir() {
            copy_below(&e.path(), &target, above, count, log)?;
        } else if links_in_a_circle(&e.path()) {
            left_out(&e.path());
        } else {
            std::fs::copy(e.path(), &target).map_err(|e| format!("{}: {e}", target.display()))?;
            *count += 1;
            if (*count).is_multiple_of(50) {
                log(&format!("  {count} files"));
            }
        }
    }
    above.pop();
    Ok(())
}

/// Whether a path is a link that only leads to links, and so to nothing (two that point to each
/// other). Systems give up after 32 or 40 links.
fn links_in_a_circle(path: &Path) -> bool {
    let mut at = path.to_path_buf();
    for _ in 0..40 {
        let Ok(to) = std::fs::read_link(&at) else {
            return false;
        };
        at = at.with_file_name("").join(to);
    }
    true
}

/// Copy the files of a disc (an image, or a folder it was unpacked to) into `dest`: the folder
/// `root` of it, or the whole disc when that is empty.
pub(super) fn copy_root(
    disc: &Path,
    root: &str,
    dest: &Path,
    log: &dyn Fn(&str),
) -> Result<usize, String> {
    let mut count = 0;
    if disc.is_dir() {
        let from = if root.is_empty() {
            disc.to_path_buf()
        } else {
            super::pc_recipes::find_ci(disc, root)
                .ok_or(format!("there is no {root} on the disc"))?
        };
        copy_tree(&from, dest, &mut count, log)?;
        return Ok(count);
    }
    let iso = Iso::open(disc)?;
    for file in iso.files_under(root)? {
        let from = if root.is_empty() {
            file.clone()
        } else {
            format!("{root}/{file}")
        };
        let target = dest.join(&file);
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&target, iso.read(&from)?)
            .map_err(|e| format!("{}: {e}", target.display()))?;
        count += 1;
        if count.is_multiple_of(50) {
            log(&format!("  {count} files"));
        }
    }
    Ok(count)
}

/// The channels for `WINEDEBUG`: `value` (what `VURETRO_WINEDEBUG` holds) when it is a usable
/// one, else `default`.
fn wine_debug_from(value: Option<&str>, default: &str) -> String {
    value
        .filter(|d| !d.is_empty() && !d.contains(char::is_whitespace))
        .unwrap_or(default)
        .to_string()
}

/// `WINEDEBUG` of a run: `VURETRO_WINEDEBUG` (for example `err+all,+loaddll,+module`, for one
/// diagnostic run of an installer) or `default`.
pub(super) fn wine_debug(default: &str) -> String {
    wine_debug_from(std::env::var("VURETRO_WINEDEBUG").ok().as_deref(), default)
}

/// The line of a Wine log that tells the program crashed, if there is one.
fn crash_line(log: &str) -> Option<&str> {
    log.lines().find(|l| {
        l.contains("virtual_setup_exception")
            || l.contains("Unhandled exception")
            || l.contains("Unhandled page fault")
            || l.contains("err:seh:")
            || l.contains("stack overflow")
    })
}

/// What the person is told when the window of an installer closed: it says so when Wine's log
/// shows the installer crashed (a crash can still end with exit status 0).
fn installer_window_end(status: &str, wine_log: &str) -> String {
    match crash_line(wine_log) {
        Some(line) => format!(
            "The installer crashed ({status}): {}",
            line.trim().chars().take(300).collect::<String>()
        ),
        None => format!("The installer's window closed ({status}): waiting for its work to finish"),
    }
}

/// A Wine on this computer, if there is one: asked for in `VURETRO_WINE`, the one this app
/// fetched earlier, one on the search path, or CrossOver's.
pub(super) fn locate_wine(paths: &Paths) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("VURETRO_WINE") {
        candidates.push(PathBuf::from(p));
    }
    candidates.push(paths.native_dir().join("wine").join(WINE_PROGRAM));
    candidates.extend(["wine", "wine64"].iter().filter_map(|n| find_tool(n)));
    candidates.push(PathBuf::from(
        "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
    ));
    candidates.into_iter().find(|p| p.is_file())
}

/// Fetch the pinned Wine into `<data dir>/native/wine`, checking its SHA-256.
fn fetch_wine(paths: &Paths, log: &dyn Fn(&str)) -> Result<PathBuf, String> {
    if !cfg!(target_os = "macos") {
        return Err("Install Wine with your package manager (`wine` was not found)".into());
    }
    let dir = paths.native_dir().join("wine");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let archive = dir.join("wine.tar.xz");
    log(&format!(
        "Downloading Wine ({} MB) from github.com/Gcenx",
        WINE_BYTES / 1_000_000
    ));
    if let Some(saved) = saved_copy(paths, WINE_SHA256) {
        log("Using the saved copy of Wine");
        std::fs::copy(saved, &archive).map_err(|e| e.to_string())?;
        return unpack_wine(&archive, &dir, log);
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(std::time::Duration::from_secs(20)))
        .timeout_recv_response(Some(std::time::Duration::from_secs(60)))
        .timeout_global(Some(std::time::Duration::from_secs(3600)))
        .build()
        .into();
    let mut resp = agent
        .get(WINE_URL)
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let mut reader = resp.body_mut().as_reader();
    let mut file = std::fs::File::create(&archive).map_err(|e| e.to_string())?;
    let (mut hash, mut got, mut shown) = (Sha256::new(), 0u64, 0u64);
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("download failed: {e}"))?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        got += n as u64;
        if got > WINE_BYTES + (8 << 20) {
            let _ = std::fs::remove_file(&archive);
            return Err("the download is bigger than it should be".into());
        }
        if got * 10 / WINE_BYTES > shown {
            shown = got * 10 / WINE_BYTES;
            log(&format!("  {}%", shown * 10));
        }
    }
    drop(file);
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if digest != WINE_SHA256 {
        let _ = std::fs::remove_file(&archive);
        return Err(format!(
            "the file that was downloaded is not the one expected (SHA-256 {digest})"
        ));
    }
    log("Checked: it is the file expected. Unpacking");
    unpack_wine(&archive, &dir, log)
}

/// Unpack the archive of Wine into `dir` and give the program of it.
fn unpack_wine(archive: &Path, dir: &Path, log: &dyn Fn(&str)) -> Result<PathBuf, String> {
    run(
        Command::new("tar")
            .arg("-xf")
            .arg(archive)
            .arg("-C")
            .arg(dir),
        log,
    )?;
    let _ = std::fs::remove_file(archive);
    let _ = Command::new("xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(dir.join("Wine Staging.app"))
        .env("PATH", search_path())
        .status();
    let wine = dir.join(WINE_PROGRAM);
    if wine.is_file() {
        Ok(wine)
    } else {
        Err("Wine was unpacked but its program is not where it should be".into())
    }
}

/// The folder of a program that was installed on `C:` (`C:\\Games\\X\\X.EXE`), where the program is
/// started from: games look for their data beside them. `None` for a program on the CD drive.
fn program_folder(root: &Path, program: &str) -> Option<PathBuf> {
    let rel = program.get(..2).filter(|d| d.eq_ignore_ascii_case("C:"))?;
    let rel = program[rel.len()..].trim_start_matches(['\\', '/']);
    let (folder, _) = rel.rsplit_once(['\\', '/'])?;
    pc_recipes::find_ci(&root.join("prefix").join("drive_c"), folder).filter(|d| d.is_dir())
}

/// What a game is started with, besides Wine and its program.
#[derive(Clone)]
struct Launch {
    /// The game draws in a window of its own (cnc-ddraw), not on a virtual desktop.
    framed: bool,
    /// The app makes the window as big as the screen allows once the game is open.
    zoom: bool,
    /// DXVK draws its Direct3D 10 and 11.
    dxvk: bool,
    /// DXVK draws its Direct3D 9.
    dxvk9: bool,
    /// DXMT draws its Direct3D 10 and 11 (over Metal).
    dxmt: bool,
    /// More entries for `WINEDLLOVERRIDES`.
    overrides: Vec<String>,
    /// More variables for the game's process (from its recipe).
    env: Vec<(String, String)>,
    /// What the engine needs to find its libraries (see `engines::env_for`).
    engine_env: Vec<(String, String)>,
    /// Defaults chosen from the machine and the engine (see `machine_env`); a recipe's own
    /// variables come after them and win.
    machine_env: Vec<(String, String)>,
}

impl Launch {
    /// How a game of this recipe is started, on a window with a frame or not.
    fn of(recipe: Option<&Recipe>, framed: bool) -> Launch {
        Launch {
            // a recipe that asks for something else than the frame has none, whatever was set up
            // before
            framed: framed && recipe.is_none_or(|r| r.window == "frame"),
            zoom: recipe.is_some_and(|r| r.window == "zoom"),
            dxvk: recipe.is_some_and(|r| r.renderer == "dxvk"),
            dxvk9: recipe.is_some_and(|r| r.renderer == "dxvk9"),
            dxmt: recipe.is_some_and(|r| r.renderer == "dxmt"),
            overrides: recipe.map(|r| r.overrides.clone()).unwrap_or_default(),
            env: recipe
                .map(|r| r.env.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .unwrap_or_default(),
            engine_env: Vec::new(),
            machine_env: Vec::new(),
        }
    }

    /// The same, with the defaults of this machine and of the engine (`None` is the default Wine).
    fn with_machine_env(mut self, engine: Option<&str>) -> Launch {
        self.machine_env = machine_env(
            super::machine::graphics().apple_silicon,
            super::machine::translated(),
            engine,
        );
        self
    }

    /// The same, for an engine that needs variables to find its libraries.
    fn with_engine_env(mut self, env: Vec<(String, String)>) -> Launch {
        self.engine_env = env;
        self
    }
}

/// Variables that suit this machine and engine. `ROSETTA_ADVERTISE_AVX` only where the process
/// really runs translated by Rosetta on an Apple chip (it makes Rosetta report AVX); `WINEMSYNC`
/// only for the engine of Sikarugir (CrossOver's Wine, which has msync), not for the default Wine
/// or an engine that was added by hand, whose support is not known.
pub(super) fn machine_env(
    apple_silicon: bool,
    translated: bool,
    engine: Option<&str>,
) -> Vec<(String, String)> {
    let mut env = Vec::new();
    if apple_silicon && translated {
        env.push(("ROSETTA_ADVERTISE_AVX".to_string(), "1".to_string()));
    }
    if apple_silicon && engine == Some(engines::SIKARUGIR) {
        env.push(("WINEMSYNC".to_string(), "1".to_string()));
    }
    env
}

/// A game that draws with D3DMetal: it is started with the libraries of the imported Game Porting
/// Toolkit, or the reason it cannot be is the answer.
fn with_d3dmetal(
    paths: &Paths,
    recipe: Option<&Recipe>,
    mut launch: Launch,
) -> Result<Launch, String> {
    if recipe.is_some_and(|r| r.renderer == gptk::RENDERER) {
        gptk::ensure(paths, &super::machine::graphics())?;
        launch.overrides.push(gptk::OVERRIDES.into());
        gptk::merge_env(paths, &mut launch.engine_env);
    }
    Ok(launch)
}

/// How to start the game: Wine, in the game's folder. `program` is a Windows path on the CD
/// drive. With `launch.framed` the game draws in a window of its own (cnc-ddraw); without, Wine
/// puts it on a virtual desktop of `size`, which has no title bar.
fn spec(wine: &Path, root: &Path, program: &str, size: &str, launch: &Launch) -> NativeSpec {
    // a game on the list of `game_desktops.json` never uses the cnc-ddraw of its folder: it is
    // started without it, whatever it was set up with (KC Ultimate Masters: in its own window)
    let launch = &Launch {
        framed: launch.framed && !game_fixes::on_desktop(program),
        ..launch.clone()
    };
    // a game on the list of `game_windows.json` is started as it is, in a window of its own that
    // the app fits (the same as `zoom`); the person picks Windowed in the game's options
    let zoom = launch.zoom || (!launch.framed && game_fixes::own_window(program));
    let (args, mut overrides) = if launch.framed {
        (
            vec![program.to_string()],
            "mscoree,mshtml=;ddraw=n,b".to_string(),
        )
    } else if zoom {
        // a window of its own, which the app zooms (and the switches the game has for it)
        let mut args = vec![program.to_string()];
        args.extend(game_fixes::own_window_args(program));
        (args, "mscoree,mshtml=".to_string())
    } else if launch.dxmt {
        // the engine that runs DXMT (CrossOver's Wine) takes the program as it is, spaces
        // included, and `cmd /c` loses it there: the game did not start
        (
            vec![
                "explorer".to_string(),
                format!("/desktop=Game,{size}"),
                program.to_string(),
            ],
            "mscoree,mshtml=".to_string(),
        )
    } else {
        (
            // `cmd /c` takes the whole program, which may have a space in its name
            vec![
                "explorer".to_string(),
                format!("/desktop=Game,{size}"),
                "cmd".to_string(),
                "/c".to_string(),
                program.to_string(),
            ],
            "mscoree,mshtml=".to_string(),
        )
    };
    if launch.dxvk {
        overrides.push_str(";d3d11,d3d10core,dxgi=n,b");
    }
    if launch.dxvk9 {
        overrides.push_str(";d3d9=n,b");
    }
    if launch.dxmt {
        // DXMT's own DXGI too (Wine's would hand it a Vulkan/OpenGL surface)
        overrides.push_str(";d3d11,d3d10core,dxgi=n,b");
    }
    for o in &launch.overrides {
        overrides.push(';');
        overrides.push_str(o);
    }
    // `VURETRO_WINEDEBUG=+loaddll,+timestamp` (what `WINEDEBUG` takes) makes Wine tell what it does
    // into the log of the game; nothing by default
    let debug = wine_debug("-all");
    let mut env = vec![
        (
            "WINEPREFIX".to_string(),
            root.join("prefix").to_string_lossy().into_owned(),
        ),
        ("WINEDLLOVERRIDES".to_string(), overrides),
        ("WINEDEBUG".to_string(), debug),
    ];
    env.extend(launch.machine_env.iter().cloned());
    env.extend(launch.env.iter().cloned());
    env.extend(launch.engine_env.iter().cloned());
    NativeSpec {
        exe: wine.to_path_buf(),
        args: args
            .into_iter()
            .map(|a| pc_recipes::on_cd_drive(&a))
            .collect(),
        cwd: Some(program_folder(root, program).unwrap_or_else(|| root.join("game"))),
        env,
        // the server that Wine keeps for the prefix outlives the program
        stop: wine
            .parent()
            .map(|bin| bin.join("wineserver").to_string_lossy().into_owned())
            .map(|server| vec![server, "-k".into()]),
        zoom,
        centre: !launch.framed && game_fixes::centres_window(program),
    }
}

/// `spec`, and one line in the log of what the game is started with.
fn start(
    wine: &Path,
    root: &Path,
    ready: &Ready,
    launch: &Launch,
    log: &dyn Fn(&str),
) -> NativeSpec {
    let s = spec(wine, root, &ready.program, &ready.size, launch);
    log(&launch_line(&s, launch, &ready.marks));
    s
}

/// The renderer and the arguments a game is started with, for the log. It names what the marks of
/// the game prove to be there, not what was asked for.
fn launch_line(spec: &NativeSpec, launch: &Launch, marks: &[String]) -> String {
    let wanted = if launch.dxmt {
        "dxmt"
    } else if launch.dxvk {
        "dxvk"
    } else if launch.dxvk9 {
        "dxvk9"
    } else if launch.overrides.iter().any(|o| o == gptk::OVERRIDES) {
        gptk::RENDERER
    } else {
        "wined3d"
    };
    let name = renderer_name(wanted);
    let renderer = match Parts::of(wanted, marks) {
        Parts::Whole => name.to_string(),
        Parts::NoDxvk => format!("{} (DXVK could not be added)", renderer_name("wined3d")),
        Parts::Unfinished | Parts::Left => format!("{name}, not all parts changed"),
    };
    format!(
        "Starting the game with the renderer: {renderer}; Wine arguments: {}",
        spec.args.join(" ")
    )
}

/// The SHA-256 of some bytes, in hex.
fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A saved copy of a download (`<offline folder>/downloads/<sha256>`, made by `make
/// downloads-offline`), if one is there and is the file expected: this way a computer with no
/// internet, or a site that is gone, does not stop a game from being set up.
pub(super) fn saved_copy(paths: &Paths, sha256: &str) -> Option<PathBuf> {
    offline_dirs(paths)
        .into_iter()
        .map(|d| d.join("downloads").join(sha256))
        .find(|p| std::fs::read(p).is_ok_and(|b| sha256_hex(&b) == sha256))
}

/// Fetch `url` (at most `max` bytes) and check its SHA-256: the whole file, or why not. A saved
/// copy is used when there is one.
fn download_checked(paths: &Paths, url: &str, max: u64, sha256: &str) -> Result<Vec<u8>, String> {
    if let Some(bytes) = saved_copy(paths, sha256).and_then(|p| std::fs::read(p).ok()) {
        return Ok(bytes);
    }
    let mut resp = ureq::get(url)
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let mut bytes = Vec::new();
    resp.body_mut()
        .as_reader()
        .take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("download failed: {e}"))?;
    if bytes.len() as u64 > max {
        return Err("the download is bigger than it should be".into());
    }
    let digest: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if digest != sha256 {
        return Err(format!("not the file expected (SHA-256 {digest})"));
    }
    Ok(bytes)
}

/// DXVK for macOS (github.com/Gcenx/DXVK-macOS, zlib licence): Direct3D over Vulkan (MoltenVK),
/// as libraries that replace those of Wine for a game; and DXMT (github.com/3Shain/dxmt, zlib
/// licence), Direct3D 10 and 11 over Metal, which is set up the same way. Each release is pinned
/// to one version and checked against its SHA-256.
struct DxvkRelease {
    url: &'static str,
    sha256: &'static str,
    /// The folder under `<data dir>/native/wine` it is unpacked in.
    dir: &'static str,
    /// The libraries that are put in a game's Windows, from the folders `x64` and `x32` of the
    /// release: 64-bit ones in `system32`, 32-bit ones in `syswow64`.
    dlls: &'static [&'static str],
    /// The folders of the release with the 64-bit and the 32-bit libraries.
    x64: &'static str,
    x32: &'static str,
    /// A library for Wine's own folder of Unix libraries (`<engine>/lib/wine/x86_64-unix`), as a
    /// path in the release: the part of DXMT that talks to Metal cannot be in a game's Windows.
    unix_lib: Option<&'static str>,
    max_bytes: u64,
    what: &'static str,
}

/// Direct3D 10 and 11 (`d3d10core.dll`, `d3d11.dll`, and DXVK's own `dxgi.dll`: the DXGI of a stock
/// Wine does not give DXVK its adapters, and the game then stops with "a DirectX 10 or better
/// graphics card is required"). The same release as for Direct3D 9, which has all of them.
const DXVK: DxvkRelease = DxvkRelease {
    url: "https://github.com/Gcenx/DXVK-macOS/releases/download/v1.10.3-20230507/dxvk-macOS-async-v1.10.3-20230507.tar.gz",
    sha256: "f67d99d0a8eeedd7d406b283a3df9f939b5965acb00efcb33d0c6235c195a516",
    dir: "dxvk-full",
    dlls: &["d3d10core.dll", "d3d11.dll", "dxgi.dll"],
    x64: "x64",
    x32: "x32",
    unix_lib: None,
    max_bytes: 8 << 20,
    what: "Direct3D 11",
};
/// Direct3D 9 (`d3d9.dll` only: Wine's own DXGI stays).
const DXVK9: DxvkRelease = DxvkRelease {
    url: "https://github.com/Gcenx/DXVK-macOS/releases/download/v1.10.3-20230507/dxvk-macOS-async-v1.10.3-20230507.tar.gz",
    sha256: "f67d99d0a8eeedd7d406b283a3df9f939b5965acb00efcb33d0c6235c195a516",
    dir: "dxvk9",
    dlls: &["d3d9.dll"],
    x64: "x64",
    x32: "x32",
    unix_lib: None,
    max_bytes: 8 << 20,
    what: "Direct3D 9",
};
/// Direct3D 10 and 11 over Metal, v0.80 (the only build its releases have: the "builtin" one,
/// made for Wine's own folders, which a game's `system32` can hold too). Limits, from its own
/// documentation: macOS 14 or later; Apple Silicon is the supported hardware (AMD 5000/6000 and
/// Intel Macs are experimental); and the engine's `winemac.drv` has to export the symbols DXMT
/// calls, which the stock Wine builds do not do (CrossOver 24+ built from source does). With an
/// engine that does not, Wine says so in the log and the game fails to start or has no picture.
/// It does not draw Direct3D 9 or older. `winemetal.so` is only in the copy of the engine that
/// `dxmt_engine` makes, never in the engine itself.
const DXMT: DxvkRelease = DxvkRelease {
    url: "https://github.com/3Shain/dxmt/releases/download/v0.80/dxmt-v0.80-builtin.tar.gz",
    sha256: "8f260e36b5739e68f3bad613381441385c4dc7b85b78ba8de653d5a6a264529d",
    dir: "dxmt",
    dlls: &["d3d10core.dll", "d3d11.dll", "dxgi.dll", "winemetal.dll"],
    x64: "x86_64-windows",
    x32: "i386-windows",
    unix_lib: Some("x86_64-unix/winemetal.so"),
    max_bytes: 32 << 20,
    what: "Direct3D 11 over Metal",
};

/// The folder with a release of DXVK (`x32` and `x64` in it), fetched once.
fn dxvk_dir(paths: &Paths, rel: &DxvkRelease, log: &dyn Fn(&str)) -> Result<PathBuf, String> {
    let dir = paths.native_dir().join("wine").join(rel.dir);
    let there = |dir: &Path| {
        rel.dlls.iter().all(|d| dir.join(rel.x64).join(d).is_file())
            && rel.unix_lib.is_none_or(|l| dir.join(l).is_file())
    };
    if there(&dir) {
        return Ok(dir);
    }
    #[cfg(test)]
    if let Some(why) = NO_RENDERER.with(|n| n.borrow().clone()) {
        return Err(why);
    }
    log(&format!("Getting the renderer ({} for the game)", rel.what));
    let bytes = download_checked(paths, rel.url, rel.max_bytes, rel.sha256)?;
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let archive = dir.join("dxvk.tar.gz");
    std::fs::write(&archive, bytes).map_err(|e| e.to_string())?;
    run(
        Command::new("tar")
            .arg("-xzf")
            .arg(&archive)
            .arg("--strip-components=1")
            .arg("-C")
            .arg(&dir),
        &|_| {},
    )?;
    let _ = std::fs::remove_file(&archive);
    if there(&dir) {
        Ok(dir)
    } else {
        Err("The release was unpacked but its libraries are not where they should be".into())
    }
}

/// The folders of libraries in the Windows of a game (`prefix`), for the engine `wine` is in, and
/// where the libraries that vuretro knows are. A Windows of one kind only has one.
fn library_folders(paths: &Paths, wine: &Path, prefix: &Path) -> Vec<Folder> {
    let libs = |wine: &Path| {
        let real = wine.canonicalize().unwrap_or_else(|_| wine.to_path_buf());
        real.parent()
            .and_then(Path::parent)
            .map(|root| root.join("lib/wine"))
            .unwrap_or_default()
    };
    // Wine's own are never taken from DXMT's copy of an engine: that one holds DXMT's. Without the
    // engine it was made from, the folder is one that is not there, and putting back fails
    let copies = engines::copies_dir(paths);
    let (engine, copied) = if wine.starts_with(&copies) {
        let made_from = copied_engine(paths, wine).map(|w| libs(&w));
        let engine = made_from.unwrap_or_else(|| copies.join("no-engine"));
        (engine, Some(libs(wine)))
    } else {
        (libs(wine), None)
    };
    let releases = paths.native_dir().join("wine");
    let toolkit = gptk::libraries(paths);
    let windows = prefix.join("drive_c").join("windows");
    [
        ("system32", "x86_64-windows", true),
        ("syswow64", "i386-windows", false),
    ]
    .into_iter()
    .map(|(name, arch, x64)| Folder {
        name,
        target: windows.join(name),
        engine: engine.join(arch),
        known: [&DXVK, &DXVK9, &DXMT]
            .into_iter()
            .map(|rel| {
                releases
                    .join(rel.dir)
                    .join(if x64 { rel.x64 } else { rel.x32 })
            })
            .chain(x64.then(|| toolkit.clone()))
            .chain(copied.as_ref().map(|c| c.join(arch)))
            .collect(),
    })
    .filter(|f| f.target.is_dir())
    .collect()
}

/// The engine that `wine` is a copy of, when it is in one that the app made for DXMT: a Windows
/// made with that engine has its libraries, which the copy replaced by those of DXMT.
fn copied_engine(paths: &Paths, wine: &Path) -> Option<PathBuf> {
    let inside = wine.strip_prefix(engines::copies_dir(paths)).ok()?;
    let key = inside.components().next()?.as_os_str().to_owned();
    engines::list(paths)
        .iter()
        .filter_map(|e| Path::new(&e.path).canonicalize().ok())
        .find(|real| *copy_key(real) == *key)
}

/// The mark of a renderer (named by its id or its mark), its libraries, and whether they go in the
/// 64-bit folder only. `None` for Wine's own.
fn libraries_of(renderer: &str) -> Option<(&'static str, &'static [&'static str], bool)> {
    match dxvk_for(renderer) {
        Some((rel, mark)) => Some((mark, rel.dlls, false)),
        None if renderer == gptk::RENDERER => Some((gptk::MARK, &gptk::DLLS, true)),
        None => None,
    }
}

/// The libraries of the renderer with this mark, as the record names them (`system32/dxgi.dll`).
fn files_of(mark: &str) -> Vec<String> {
    let Some((_, names, x64_only)) = libraries_of(mark) else {
        return Vec::new();
    };
    ["system32", "syswow64"]
        .iter()
        .take(if x64_only { 1 } else { 2 })
        .flat_map(|folder| names.iter().map(move |name| format!("{folder}/{name}")))
        .collect()
}

/// Put Wine's own libraries back in place of those of the renderer with this mark, in the folders
/// that the renderer uses.
fn put_back_renderer(folders: &[Folder], mark: &str, record: &Record) -> Vec<Outcome> {
    let Some((_, names, x64_only)) = libraries_of(mark) else {
        return Vec::new();
    };
    folders
        .iter()
        .filter(|f| !x64_only || f.name == "system32")
        .flat_map(|f| renderer_files::put_back(f, names, record))
        .collect()
}

// What Play says about a game's graphics parts, for the page (REN-04; the words are those of its
// screen spec). They come out of the preparation as lines. The shell sends `LINE_PUTTING_BACK` as
// `pc-preparing`; the three sentences, compared whole, go with `game-exited` (ADR-017).
//
// - Of the three sentences at most one comes in a preparation: after `LINE_PUTTING_BACK` and the
//   lines of a download, before the line "Starting the game with the renderer: ...", which is the
//   last one. None comes when the parts are as they should be.
// - The first two come at every Play while they are true, `LINE_PARTS_LEFT` once for a change.
// - A line does not say which game it is about: only the caller of `prepare_with` knows.
// - "Retry Windows components" sends none of them. At an install the sentence is in the notes of
//   the result and is not sent.
/// T1: DXVK is wanted, and Wine's own libraries are there.
pub const LINE_DXVK_NOT_ADDED: &str = "DXVK could not be added. Until it is, the game uses Wine's own graphics. vuretro tries again the next time you press Play.";
/// T2: a change that is not finished.
pub const LINE_PARTS_NOT_CHANGED: &str = "Some graphics parts could not be changed. Until they are, the game may not run as it should. vuretro tries again the next time you press Play.";
/// T2b: a change that is finished, with a link or a folder left in the place of a library.
pub const LINE_PARTS_LEFT: &str =
    "Some graphics parts could not be changed. The game may not run as it should.";
/// T4: Wine's own libraries took the place of those of another renderer. The names of the
/// renderers before follow: ` (before: DXMT)`.
pub const LINE_PUTTING_BACK: &str = "Putting back Wine's own Direct3D libraries";

/// The mark in `ready` of a change of renderer that is not finished.
const CHANGING: &str = "renderer:changing";
/// The mark in `ready` of a link or a folder that was left in the place of a library. A change
/// sets it new from the disk; alone it says that the change is finished but for that part.
const PART_LEFT: &str = "renderer:part-left";

/// How much of the renderer a game is to use is in its Windows, by the marks in `ready`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Parts {
    Whole,
    /// Nothing of DXVK: Wine's own libraries are there, each of them.
    NoDxvk,
    /// The change is not finished: it goes on at the next start.
    Unfinished,
    /// It is finished, with a part that was left as it is.
    Left,
}

impl Parts {
    fn of(wanted: &str, marks: &[String]) -> Parts {
        let has = |mark: &str| marks.iter().any(|m| m == mark);
        let dxvk = ["dxvk", "dxvk9"].contains(&wanted);
        if has(CHANGING) {
            if dxvk && !has(PART_LEFT) && !marks.iter().any(|m| libraries_of(m).is_some()) {
                Parts::NoDxvk
            } else {
                Parts::Unfinished
            }
        } else if has(PART_LEFT) {
            Parts::Left
        } else {
            Parts::Whole
        }
    }
}

/// The name of a renderer (by its id, which is its mark) as the person and the logs read it.
fn renderer_name(renderer: &str) -> &'static str {
    match renderer {
        "dxmt" => "DXMT",
        "dxvk" => "DXVK",
        "dxvk9" => "DXVK (Direct3D 9)",
        gptk::RENDERER => "D3DMetal",
        _ => "Wine's own",
    }
}

/// Where the libraries of a renderer for one folder of a Windows are.
struct RendererSource {
    /// `system32` or `syswow64`.
    folder: &'static str,
    from: PathBuf,
    names: Vec<&'static str>,
}

/// Set the mark `PART_LEFT` new from the disk: whether a link or a folder has the name of one of
/// `files` (`system32/dxgi.dll`).
fn mark_part_left(folders: &[Folder], files: &[String], ready: &mut Ready) {
    ready.marks.retain(|m| m != PART_LEFT);
    let left = files.iter().filter_map(|f| f.split_once('/'));
    if left.into_iter().any(|(folder, name)| {
        let mut here = folders.iter().filter(|f| f.name == folder);
        here.any(|f| renderer_files::is_not_a_file(&f.target.join(name)))
    }) {
        ready.marks.push(PART_LEFT.into());
    }
}

/// Make the Windows of a game have the libraries of the renderer `wanted` and of no other, unless
/// it has them already (then nothing is read). `ready` is written to `done` before each step that
/// it must know of: a change that is cut or that fails keeps the mark `CHANGING`, and the next
/// call goes on from there. `fetch` gives the libraries of `wanted`; it is only asked when they
/// are to be put in. `log` is told when libraries of another renderer were replaced. Gives what was done with each library, and why the change stopped, if it did.
fn settle_renderer(
    folders: &[Folder],
    wanted: &str,
    ready: &mut Ready,
    done: &Path,
    fetch: impl FnOnce() -> Result<Vec<RendererSource>, String>,
    log: &dyn Fn(&str),
) -> (Vec<Outcome>, Option<String>) {
    let wanted = libraries_of(wanted).map(|(mark, ..)| mark);
    let mut old: Vec<&'static str> = ready
        .marks
        .iter()
        .filter_map(|m| libraries_of(m))
        .map(|(mark, ..)| mark)
        .collect();
    if old.as_slice() == wanted.as_slice() && !ready.marks.iter().any(|m| m == CHANGING) {
        return (Vec::new(), None);
    }
    let mut outcomes = Vec::new();
    let result = (|| {
        if !ready.marks.iter().any(|m| m == CHANGING) {
            ready.marks.push(CHANGING.into());
            ready.write(done)?;
        }

        // Wine's own first. A mark goes when each of its libraries is done, and the record of its
        // libraries with it, but for those that a mark that stays has too
        let record = Record::of(&ready.marks);
        let before = old.clone();
        let mut replaced = Vec::new();
        old.retain(|mark| {
            let back = put_back_renderer(folders, mark, &record);
            let done = |o: &Outcome| matches!(o.what, What::PutBack | What::Removed);
            if wanted != Some(*mark) && back.iter().any(done) {
                replaced.push(renderer_name(mark));
            }
            let failed = renderer_files::failure(&back).is_some();
            outcomes.extend(back);
            failed
        });
        if !replaced.is_empty() {
            log(&format!(
                "{LINE_PUTTING_BACK} (before: {})",
                replaced.join(", ")
            ));
        }
        let mut forget: Vec<String> = before.iter().flat_map(|m| files_of(m)).collect();
        let stay: Vec<String> = old.iter().flat_map(|m| files_of(m)).collect();
        forget.retain(|f| !stay.contains(f));
        ready.marks.retain(|m| {
            let gone = before.contains(&m.as_str()) && !old.contains(&m.as_str());
            !gone && !Record::is_about(m, &forget)
        });
        // DXMT's may come before its fetch: the game runs in DXMT's copy of the engine also when
        // the fetch fails, and Wine itself may put the libraries of that copy in the Windows
        if wanted == Some("dxmt") && !ready.marks.iter().any(|m| m == "dxmt") {
            ready.marks.push("dxmt".into());
        }
        let mut files: Vec<String> = before.iter().flat_map(|m| files_of(m)).collect();
        files.extend(wanted.iter().flat_map(|m| files_of(m)));
        mark_part_left(folders, &files, ready);
        ready.write(done)?;

        // then the wanted one: its mark and the record are on the disk before the first copy
        if let Some(mark) = wanted {
            let sources = fetch()?;
            let mut lines = vec![mark.to_string()];
            for s in &sources {
                lines.extend(renderer_files::record_lines(s.folder, &s.from, &s.names)?);
            }
            lines.retain(|l| !ready.marks.contains(l));
            ready.marks.extend(lines);
            ready.write(done)?;
            let record = Record::of(&ready.marks);
            for folder in folders {
                for s in sources.iter().filter(|s| s.folder == folder.name) {
                    outcomes.extend(renderer_files::put_in(folder, &s.from, &s.names, &record));
                }
            }
        }
        if renderer_files::failure(&outcomes).is_none() {
            ready.marks.retain(|m| m != CHANGING);
            mark_part_left(folders, &files, ready);
            ready.write(done)?;
        }
        Ok(())
    })();
    (outcomes, result.err())
}

/// Where the libraries of `renderer` are for each of `folders`: fetched when they are not on this
/// computer, or why they cannot be had.
fn renderer_source(
    paths: &Paths,
    renderer: &str,
    folders: &[Folder],
    log: &dyn Fn(&str),
) -> Result<Vec<RendererSource>, String> {
    if let Some((rel, _)) = dxvk_for(renderer) {
        let dir = dxvk_dir(paths, rel, log)?;
        return Ok([("system32", rel.x64), ("syswow64", rel.x32)]
            .map(|(folder, bits)| RendererSource {
                folder,
                from: dir.join(bits),
                names: rel.dlls.to_vec(),
            })
            .into());
    }
    if renderer == gptk::RENDERER {
        gptk::ensure(paths, &super::machine::graphics())?;
        let (from, names) = gptk::source(paths, folders)?;
        return Ok(vec![RendererSource {
            folder: "system32",
            from,
            names,
        }]);
    }
    Ok(Vec::new())
}

/// Give the Windows of a game the libraries of the renderer it is to use (`settle_renderer`). The
/// game goes on without what could not be done, and the next call tries again. `done` is the
/// game's file `ready`, which has to be there: one that is made here would make a half-made game
/// look ready. What was done is in `logs/renderer.log`. Gives the sentence for the person when not
/// all is as they chose it.
fn change_renderer(
    paths: &Paths,
    env: &WineEnv,
    wanted: &str,
    ready: &mut Ready,
    done: &Path,
    log: &dyn Fn(&str),
) -> Option<&'static str> {
    let folders = library_folders(paths, &env.wine, &env.prefix);
    let mut before: Vec<&str> = ready
        .marks
        .iter()
        .filter(|m| libraries_of(m).is_some())
        .map(|m| renderer_name(m))
        .collect();
    if before.is_empty() {
        before.push(renderer_name("wined3d"));
    }
    let before = before.join(", ");
    let (outcomes, stopped) = settle_renderer(
        &folders,
        wanted,
        ready,
        done,
        || renderer_source(paths, wanted, &folders, log),
        log,
    );
    let parts = Parts::of(wanted, &ready.marks);
    // a change that has nothing to do, as going on with one that was cut before its first library,
    // has no outcome either: it needs no line
    let changed = !outcomes.is_empty() || stopped.is_some();
    if changed {
        let end = match (&stopped, parts) {
            (Some(why), _) => format!("not finished: {why}"),
            (None, Parts::Whole | Parts::Left) => "done".into(),
            (None, _) => "not finished".into(),
        };
        let game = env.prefix.parent().and_then(Path::file_name);
        renderer_log::add(
            paths,
            &game.unwrap_or_default().to_string_lossy(),
            &format!("{before} -> {}: {end}", renderer_name(wanted)),
            &outcomes,
        );
    }
    match parts {
        Parts::Whole => None,
        Parts::NoDxvk => Some(LINE_DXVK_NOT_ADDED),
        Parts::Unfinished => Some(LINE_PARTS_NOT_CHANGED),
        Parts::Left => changed.then_some(LINE_PARTS_LEFT),
    }
}

/// The sentence of `change_renderer` as a note of an install. `LINE_PARTS_NOT_CHANGED` promises
/// another try; when D3DMetal cannot be had (`check`), that try needs the person first, so the
/// note is the reason, which says what to do.
fn install_note(
    said: Option<&'static str>,
    renderer: &str,
    check: impl FnOnce() -> Result<(), String>,
) -> Option<String> {
    let said = said?;
    if said == LINE_PARTS_NOT_CHANGED && renderer == gptk::RENDERER {
        if let Err(why) = check() {
            return Some(why);
        }
    }
    Some(said.into())
}

/// The name of the folder that holds the copy of an engine that has DXMT: from where the engine is.
fn copy_key(real: &Path) -> String {
    format!(
        "dxmt-{}",
        real.to_string_lossy()
            .bytes()
            .fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64))
    )
}

/// Take away the copies of engines that nothing uses any more: of an engine that is not on this
/// computer, made for another version of DXMT, or in the place where copies were kept before
/// (among the engines the person adds, where they showed up as one). A copy is made again, in a
/// moment, when a game needs it. Gives the names of what was taken away.
pub fn prune_engine_copies(paths: &Paths) -> Vec<String> {
    let keep: std::collections::HashSet<String> = engines::list(paths)
        .iter()
        .filter_map(|e| Path::new(&e.path).canonicalize().ok())
        .map(|real| copy_key(&real))
        .collect();
    let mut gone = Vec::new();
    let mut take = |dir: &Path| {
        if std::fs::remove_dir_all(dir).is_ok() {
            gone.push(
                dir.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    };
    for e in std::fs::read_dir(engines::copies_dir(paths))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = e.file_name().to_string_lossy().into_owned();
        let current = e.path().join(format!(".dxmt-{}", DXMT.sha256)).is_file();
        if !keep.contains(&name) || !current {
            take(&e.path());
        }
    }
    // the old place: a real folder (not a link of the person's) named like a copy
    for e in std::fs::read_dir(engines::engines_dir(paths))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = e.file_name().to_string_lossy().into_owned();
        let is_copy = name
            .strip_prefix("dxmt-")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if is_copy && e.file_type().is_ok_and(|t| t.is_dir()) {
            take(&e.path());
        }
    }
    gone
}

/// A copy of the engine of `wine` that has DXMT among its own libraries. DXMT's DLLs are of the
/// kind Wine loads from its own folders (not from a game's Windows): in the prefix they only make
/// Wine load its own `d3d11`. The copy is a clone of the files (instant, no space on APFS) and is
/// made once; the engine the app fetched is not changed, so the games that do not use DXMT go on
/// as before. Gives Wine's program in the copy.
fn dxmt_engine(paths: &Paths, wine: &Path, log: &dyn Fn(&str)) -> Result<PathBuf, String> {
    let real = wine.canonicalize().map_err(|e| e.to_string())?;
    let root = real
        .parent()
        .and_then(Path::parent)
        .ok_or("the engine has no folder of its own")?
        .to_path_buf();
    let name = root
        .file_name()
        .ok_or("the engine has no name")?
        .to_string_lossy()
        .into_owned();
    let parent = engines::copies_dir(paths).join(copy_key(&real));
    let copy = parent.join(&name);
    let program = copy.join("bin").join(real.file_name().ok_or("no program")?);
    let mark = parent.join(format!(".dxmt-{}", DXMT.sha256));
    if mark.is_file() && program.is_file() {
        return Ok(program);
    }
    let release = dxvk_dir(paths, &DXMT, log)?;
    log("Making the engine for DXMT");
    let _ = std::fs::remove_dir_all(&parent);
    std::fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
    let mut cp = Command::new("/bin/cp");
    // `-c`: a clone of the files where the disk can (APFS), a plain copy elsewhere
    cp.arg(if cfg!(target_os = "macos") {
        "-cR"
    } else {
        "-R"
    });
    run(cp.arg(&root).arg(&copy), &|_| {})?;
    let libs = copy.join("lib").join("wine");
    for (from, to) in [
        (DXMT.x32, "i386-windows"),
        (DXMT.x64, "x86_64-windows"),
        ("x86_64-unix", "x86_64-unix"),
    ] {
        let (source, target) = (release.join(from), libs.join(to));
        if !source.is_dir() || !target.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&source)
            .map_err(|e| e.to_string())?
            .flatten()
        {
            std::fs::copy(file.path(), target.join(file.file_name()))
                .map_err(|e| format!("{}: {e}", file.file_name().to_string_lossy()))?;
        }
    }
    std::fs::write(&mark, b"").map_err(|e| e.to_string())?;
    Ok(program)
}

/// The release of DXVK that a renderer needs, and the mark that says it is in the game's Windows.
fn dxvk_for(renderer: &str) -> Option<(&'static DxvkRelease, &'static str)> {
    match renderer {
        "dxvk" => Some((&DXVK, "dxvk")),
        "dxvk9" => Some((&DXVK9, "dxvk9")),
        "dxmt" => Some((&DXMT, "dxmt")),
        _ => None,
    }
}

/// The `ddraw.dll` of cnc-ddraw, fetched once into `<data dir>/native/wine/cnc-ddraw`.
fn ddraw_dll(paths: &Paths, log: &dyn Fn(&str)) -> Result<PathBuf, String> {
    let dir = paths.native_dir().join("wine").join("cnc-ddraw");
    let dll = dir.join("ddraw.dll");
    if dll.is_file() {
        return Ok(dll);
    }
    log("Getting cnc-ddraw (a window for the game)");
    let bytes = download_checked(paths, DDRAW_URL, DDRAW_MAX_BYTES, DDRAW_SHA256)?;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut file = zip.by_name("ddraw.dll").map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    file.read_to_end(&mut out).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(&dll, out).map_err(|e| e.to_string())?;
    Ok(dll)
}

/// The settings of cnc-ddraw for a game that asks for a screen of `size` (`640x480`): a window
/// one and a half times as big, with its frame.
fn ddraw_ini(size: &str) -> String {
    let (w, h) = size.split_once('x').unwrap_or(("640", "480"));
    let scaled = |n: &str| n.parse::<u32>().unwrap_or(640) * 3 / 2;
    format!(
        "[ddraw]\nwindowed=true\nborder=true\nfullscreen=false\nmaintas=true\nrenderer=gdi\n; the mouse is not kept inside the window\ndevmode=true\nwidth={}\nheight={}\nposX=-32000\nposY=-32000\n",
        scaled(w),
        scaled(h)
    )
}

/// Put cnc-ddraw in the game's folder so it opens in a window with a frame. `false` (and a line
/// in the log) when it cannot be had: the game then runs on a virtual desktop.
pub(super) fn add_window_frame(paths: &Paths, game: &Path, size: &str, log: &dyn Fn(&str)) -> bool {
    let done = ddraw_dll(paths, log)
        .and_then(|dll| std::fs::copy(dll, game.join("ddraw.dll")).map_err(|e| e.to_string()))
        .and_then(|_| {
            std::fs::write(game.join("ddraw.ini"), ddraw_ini(size)).map_err(|e| e.to_string())
        });
    if let Err(e) = &done {
        log(&format!("No window frame this time: {e}"));
    }
    done.is_ok()
}

/// `rel` (with `\` or `/`) inside `root`, matched without regard to letter case; the names as
/// they are on disk.
pub(super) fn resolve_ci(root: &Path, rel: &str) -> Option<Vec<String>> {
    let mut dir = root.to_path_buf();
    let mut names = Vec::new();
    for part in rel
        .split(['\\', '/'])
        .filter(|p| !p.is_empty() && *p != ".")
    {
        let found = std::fs::read_dir(&dir)
            .ok()?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .find(|n| n.eq_ignore_ascii_case(part))?;
        dir.push(&found);
        names.push(found);
    }
    (!names.is_empty() && dir.is_file()).then_some(names)
}

/// The program of a disc: the one its `autorun.inf` names, else the only program in its first
/// folder level. A Windows path on the CD drive.
pub(super) fn find_program(game: &Path) -> Result<String, String> {
    let windows = |names: Vec<String>| format!("D:\\{}", names.join("\\"));
    if let Some(autorun) = resolve_ci(game, "autorun.inf") {
        let text = std::fs::read(game.join(autorun.join("/")))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if !key.trim().eq_ignore_ascii_case("open") {
                continue;
            }
            let value = value.trim();
            let end = value.to_ascii_lowercase().find(".exe").map(|i| i + 4);
            if let Some(names) = end.and_then(|e| resolve_ci(game, &value[..e])) {
                return Ok(windows(names));
            }
        }
    }
    let mut programs: Vec<String> = std::fs::read_dir(game)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.to_ascii_lowercase().ends_with(".exe"))
        .collect();
    programs.sort();
    match programs.as_slice() {
        [one] => Ok(windows(vec![one.clone()])),
        [] => Err("there is no program on this disc to start".into()),
        many => Err(format!(
            "cannot tell which program to start on this disc ({})",
            many.join(", ")
        )),
    }
}

/// A file of the disc as it is there (an image, or a folder it was unpacked to): `root` is the
/// folder of the game, `rel` the path in it.
pub(super) fn fresh_file(disc: &Path, root: &str, rel: &str) -> Result<Vec<u8>, String> {
    let path = if root.is_empty() {
        rel.to_string()
    } else {
        format!("{root}/{rel}")
    };
    if disc.is_dir() {
        let at = super::pc_recipes::find_ci(disc, &path).ok_or(format!("{path} is not there"))?;
        return std::fs::read(at).map_err(|e| e.to_string());
    }
    Iso::open(disc)?.read(&path)
}

/// The patches of the program of a game, each best effort (the game works without them): its Dock
/// icon (the app's, or one drawn from its own) and, under Wine, the title of its window when the
/// recipe has one.
pub(super) fn patch_program(
    exe: &Path,
    recipe: &Recipe,
    icon: Option<&[u8]>,
    in_wine: bool,
    log: &dyn Fn(&str),
) {
    if let Err(e) = mac_icon_for(exe, icon) {
        log(&format!("The game keeps its old icon: {e}"));
    }
    let Some((from, to)) = recipe.title_bytes() else {
        return;
    };
    if !in_wine {
        return; // the title says what runs the game: nothing does on Windows
    }
    let titled = std::fs::read(exe)
        .map_err(|e| e.to_string())
        .and_then(|mut bytes| {
            crate::pe_icon::set_window_title(&mut bytes, &from, &to)?;
            std::fs::write(exe, bytes).map_err(|e| e.to_string())
        });
    if let Err(e) = titled {
        log(&format!("The window keeps its title: {e}"));
    }
}

/// Put the stand-ins of a recipe in the folder of the game's files.
pub(super) fn write_stubs(recipe: &Recipe, game: &Path) -> Result<(), String> {
    for stub in &recipe.stubs {
        let bytes = match stub.kind.as_str() {
            "aweman32" => aweman32_stub(),
            other => return Err(format!("no stand-in called {other}")),
        };
        std::fs::write(game.join(&stub.file), bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(super) fn mac_icon_for(exe: &Path, icon: Option<&[u8]>) -> Result<(), String> {
    let mut bytes = std::fs::read(exe).map_err(|e| e.to_string())?;
    match icon {
        Some(rgba) => crate::pe_icon::set_icon(&mut bytes, rgba)?,
        None => crate::pe_icon::mac_style_icon(&mut bytes)?,
    }
    // written beside it and moved over it, so that a failure leaves the program as it was
    let part = exe.with_extension("part");
    std::fs::write(&part, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&part, exe).map_err(|e| {
        let _ = std::fs::remove_file(&part);
        e.to_string()
    })
}

/// Whether a Wine is on this computer (the one this app fetched, or another).
pub fn ready(paths: &Paths) -> bool {
    // Windows runs these games by itself
    cfg!(windows) || locate_wine(paths).is_some()
}

/// Get Wine when the computer has none (nothing to do when it has one).
pub fn install_runtime(paths: &Paths, log: &dyn Fn(&str)) -> Result<(), String> {
    if cfg!(windows) {
        return Ok(()); // nothing to get
    }
    if cfg!(target_os = "macos")
        && std::env::consts::ARCH == "aarch64"
        && !Command::new("arch")
            .args(["-x86_64", "/usr/bin/true"])
            .status()
            .is_ok_and(|s| s.success())
    {
        return Err("Rosetta 2 is needed to run Wine on this Mac: run `softwareupdate --install-rosetta` in a terminal".into());
    }
    if let Some(w) = locate_wine(paths) {
        log(&format!("Using {}", w.display()));
        return Ok(());
    }
    fetch_wine(paths, log).map(|_| ())
}

/// The folder that holds everything of a game: its Windows, its files, its settings.
pub fn game_root(paths: &Paths, disc: &Path) -> PathBuf {
    paths.native_dir().join("pc").join(game_id(disc))
}

/// The program that Play starts for the game of a library entry, when it is set up. `None`
/// when it is not (or the program is not there).
pub(super) fn game_exe(paths: &Paths, entry: &Path) -> Option<PathBuf> {
    let root = game_root(paths, entry);
    let ready = Ready::read(&root.join("ready"))?;
    let program = ready.program.as_str();
    let exe = if program
        .get(..2)
        .is_some_and(|d| d.eq_ignore_ascii_case("C:"))
    {
        pc_recipes::find_ci(&root.join("prefix").join("drive_c"), &program[2..])
    } else {
        let recipe = ready
            .recipe()
            .unwrap_or_else(|| pc_recipes::by_id("generic"));
        recipe.program_in_game(&root.join("game"), program)
    };
    exe.filter(|p| p.is_file())
}

/// A folder name for a disc image: its file name without the extension, in safe letters.
pub(super) fn game_id(disc: &Path) -> String {
    let stem = disc
        .file_stem()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let id = stem
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if id.is_empty() {
        "game".into()
    } else {
        id
    }
}

/// Make the CD drive of a game: `R:` of its Wine, which is the files of the disc (or, for a recipe
/// that names the folder of the game on the disc, a folder that holds it under that name).
#[cfg(unix)]
fn setup_cd_drive(
    prefix: &Path,
    recipe: &Recipe,
    game: &Path,
    cdroot: &Path,
    id: &str,
) -> Result<(), String> {
    use std::os::unix::fs::symlink;
    let drive = prefix
        .join("dosdevices")
        .join(format!("{}:", pc_recipes::CD_DRIVE.to_ascii_lowercase()));
    let _ = std::fs::remove_file(&drive);
    let label = recipe.label.clone().unwrap_or_else(|| id.to_uppercase());
    match &recipe.drive_folder {
        Some(folder) => {
            // the game's folder shows up on the drive under the name the disc gives it
            let _ = std::fs::remove_dir_all(cdroot);
            std::fs::create_dir_all(cdroot).map_err(|e| e.to_string())?;
            symlink("../game", cdroot.join(folder)).map_err(|e| e.to_string())?;
            std::fs::write(cdroot.join(".windows-label"), &label).map_err(|e| e.to_string())?;
            symlink(cdroot, &drive).map_err(|e| e.to_string())
        }
        None => {
            std::fs::write(game.join(".windows-label"), &label).map_err(|e| e.to_string())?;
            symlink(game, &drive).map_err(|e| e.to_string())
        }
    }
}

#[cfg(not(unix))]
fn setup_cd_drive(_: &Path, _: &Recipe, _: &Path, _: &Path, _: &str) -> Result<(), String> {
    Ok(())
}

/// Whether a game comes as an archive (`.zip`, `.7z`, `.rar`) and not as a disc image.
pub(super) fn is_archive(disc: &Path) -> bool {
    crate::unpack::is_archive(disc)
}

/// The files of a game that comes as an archive: unpacked into the game's folder, once. An archive
/// that holds one folder with everything in it (the usual zip) has that folder's content as the
/// game's. Gives the folder of the game's files. Nothing is copied again after this: the game
/// runs from the files that were unpacked.
pub(super) fn unpack_into_game(
    archive: &Path,
    root: &Path,
    log: &dyn Fn(&str),
) -> Result<PathBuf, String> {
    unpack_into_game_with(
        archive,
        root,
        log,
        &crate::archive::staging::SysinfoFreeSpace,
    )
}

/// `unpack_into_game`, with the reading of the free space given (the tests use a fake one).
///
/// Before anything is written the sizes of the list are added up and the disk is asked whether
/// they fit (REQ-WIZA-30, 31); a disk that cannot be asked is said and not a reason to stop.
/// Whatever goes wrong afterwards, neither `game.unpacking` nor `game` is left behind.
pub(super) fn unpack_into_game_with(
    archive: &Path,
    root: &Path,
    log: &dyn Fn(&str),
    free: &dyn crate::archive::staging::FreeSpace,
) -> Result<PathBuf, String> {
    use crate::archive::plan;
    let game = root.join("game");
    let marker = root.join("unpacked");
    if marker.is_file() && game.is_dir() {
        return Ok(game);
    }
    let listed = crate::unpack::list(archive)?;
    let sizes: Vec<Option<u64>> = listed.iter().map(|e| e.size).collect();
    let archive_len = std::fs::metadata(archive).map(|m| m.len()).unwrap_or(0);
    let needed = plan::needed_size(&sizes, archive_len);
    if needed.assumed {
        log(&plan::assumed_text(plan::with_margin(needed.bytes)));
    }
    let room = free.free_on(root);
    match plan::space_verdict(needed.bytes, room.as_ref().map(|r| r.0)) {
        plan::SpaceVerdict::Enough => {}
        plan::SpaceVerdict::Unknown => {
            log("The free space of the disk could not be read, so it was not checked");
        }
        plan::SpaceVerdict::NotEnough { needed, free } => {
            let volume = room.map(|r| r.1).unwrap_or_default();
            return Err(plan::not_enough_text(needed, free, &volume));
        }
    }
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    log(&plan::unpack_text(needed.bytes));
    let part = root.join("game.unpacking");
    let _ = std::fs::remove_dir_all(&part);
    let _ = std::fs::remove_dir_all(&game);
    let done = unpack_and_place(archive, &part, &game)
        .and_then(|()| std::fs::write(&marker, "").map_err(|e| e.to_string()));
    // the working folder is gone whatever happened; a half-made game goes with a failure
    let _ = std::fs::remove_dir_all(&part);
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&game);
        let _ = std::fs::remove_file(&marker);
    }
    done.map(|()| game)
}

/// Unpack into `part`, and make the game's folder of it: the folder `game_root` finds (the one
/// folder that holds the game, with loose notes beside it dropped), or all of it with the loose
/// notes and scene folders removed. The removed ones are never opened.
fn unpack_and_place(archive: &Path, part: &Path, game: &Path) -> Result<(), String> {
    crate::unpack::extract(archive, part)?;
    let mut files = Vec::new();
    list_files(part, "", &mut files)?;
    let found = crate::archive::decide::game_root(&files);
    for name in &found.prune {
        let path = part.join(name);
        let is_dir = std::fs::symlink_metadata(&path)
            .map(|m| m.is_dir())
            .map_err(|e| e.to_string())?;
        if is_dir {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        }
        .map_err(|e| e.to_string())?;
    }
    let inner = if found.rel.is_empty() {
        part.to_path_buf()
    } else {
        part.join(&found.rel)
    };
    std::fs::rename(&inner, game).map_err(|e| e.to_string())
}

/// The files under `dir` as names from the top with `/` (links count as files and are not
/// followed).
fn list_files(
    dir: &Path,
    prefix: &str,
    out: &mut Vec<crate::archive::decide::File>,
) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let meta = entry.metadata().map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            list_files(&entry.path(), &rel, out)?;
        } else {
            out.push(crate::archive::decide::File {
                rel,
                size: meta.len(),
            });
        }
    }
    Ok(())
}

/// The Windows of a game and its files: Wine's environment, the files of the disc, and the CD
/// drive. Done once (`environment` marks it): a game that cannot be started yet (its program is
/// not known) keeps it for its installer.
/// The folder that holds the Windows made once for an engine, which is copied for every game. It
/// is named after the engine (its place and its date), so a new Wine gets a new one.
fn template_dir(paths: &Paths, wine: &Path) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let modified = std::fs::metadata(wine)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    wine.hash(&mut hasher);
    modified.hash(&mut hasher);
    paths
        .native_dir()
        .join("templates")
        .join(format!("{:016x}", hasher.finish()))
}

/// Copy a Windows (a prefix) as a copy-on-write clone where the disk can (APFS: instant, no space),
/// else as it is. Links are copied as links.
fn copy_prefix(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let attempt = |args: &[&str]| {
        Command::new("cp")
            .args(args)
            .arg(from)
            .arg(to)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    if (cfg!(target_os = "macos") && attempt(&["-c", "-R"])) || attempt(&["-R"]) {
        return Ok(());
    }
    let _ = std::fs::remove_dir_all(to);
    Err("could not copy the Windows of the engine".into())
}

/// The `wineserver` of an engine, for the Windows at `prefix`, with the engine's own environment
/// (`extra`, see `engines::env_for`): the server of a wrapper engine cannot even start without
/// the paths of its libraries. Every call of `wineserver` goes through here. `None` when the
/// engine has no folder.
fn wineserver_command(wine: &Path, prefix: &Path, extra: &[(String, String)]) -> Option<Command> {
    let server = wine.parent().map(|bin| bin.join("wineserver"))?;
    let mut command = Command::new(server);
    command
        .envs(extra.iter().map(|(k, v)| (k, v)))
        .env("WINEPREFIX", prefix);
    Some(command)
}

/// End the programs of a Windows and let Wine write its registry: what Wine has not saved yet
/// would be missing from a copy.
fn stop_wine(env: &WineEnv) {
    let Some(mut kill) = wineserver_command(&env.wine, &env.prefix, &env.extra) else {
        return;
    };
    let _ = kill
        .arg("-k")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let Some(mut wait) = wineserver_command(&env.wine, &env.prefix, &env.extra) else {
        return;
    };
    let Ok(mut waiting) = wait
        .arg("-w")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(30) {
        if !matches!(waiting.try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = waiting.kill();
    let _ = waiting.wait();
}

/// How long the registry of a new Windows is waited for after its server was stopped.
const REGISTRY_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// Wait for `file` to exist, at most `limit`.
fn wait_for_file(file: &Path, limit: std::time::Duration) -> bool {
    let started = std::time::Instant::now();
    loop {
        if file.is_file() {
            return true;
        }
        if started.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// `make_prefix` for a Windows that is not a game's (the Steam setup, STEAM-1): the same template
/// of the engine, copied to `prefix`.
pub(super) fn make_prefix_at(
    paths: &Paths,
    wine: &Path,
    prefix: &Path,
    extra: &[(String, String)],
    log: &dyn Fn(&str),
) -> Result<(), String> {
    let env = WineEnv {
        wine: wine.to_path_buf(),
        prefix: prefix.to_path_buf(),
        extra: extra.to_vec(),
    };
    make_prefix(paths, &env, log)
}

/// Make the Windows (the prefix) of a game. Wine's own first start of a new Windows takes half a
/// minute and opens a window ("The Wine configuration is being updated"), so it is done once for
/// an engine, into a template; each game gets a copy of that, which is quick and silent.
fn make_prefix(paths: &Paths, env: &WineEnv, log: &dyn Fn(&str)) -> Result<(), String> {
    if env.prefix.join("system.reg").is_file() {
        return Ok(());
    }
    let template = template_dir(paths, &env.wine);
    if !template.join("system.reg").is_file() {
        log("Making a Windows to copy for every game: this is done once, and takes about a minute");
        let _ = std::fs::remove_dir_all(&template);
        std::fs::create_dir_all(&template).map_err(|e| e.to_string())?;
        // the log of this step (kept in the install log when it fails) is not an older one
        let _ = std::fs::remove_file(template.with_file_name("wine-command.log"));
        let made = WineEnv {
            wine: env.wine.clone(),
            prefix: template.clone(),
            extra: env.extra.clone(),
        };
        let init = made.run(&["wineboot".into(), "--init".into()]);
        stop_wine(&made);
        if let Err(e) = init {
            let _ = std::fs::remove_dir_all(&template);
            return Err(e);
        }
        if !wait_for_file(&template.join("system.reg"), REGISTRY_WAIT) {
            let _ = std::fs::remove_dir_all(&template);
            return Err("Wine did not make a Windows".into());
        }
    }
    log("Making the Windows of the game");
    let _ = std::fs::remove_dir_all(&env.prefix);
    copy_prefix(&template, &env.prefix)
}

fn build_environment(
    paths: &Paths,
    env: &WineEnv,
    recipe: &Recipe,
    disc: &Path,
    root: &Path,
    log: &dyn Fn(&str),
) -> Result<(), String> {
    let archive = is_archive(disc);
    let (game, cdroot) = (root.join("game"), root.join("cdroot"));
    let marker = root.join("environment");
    if marker.is_file() && game.is_dir() {
        return Ok(());
    }
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    make_prefix(paths, env, log)?;
    if !archive {
        log("Copying the game's files from the disc");
        if game.exists() {
            std::fs::remove_dir_all(&game).map_err(|e| e.to_string())?;
        }
        copy_root(disc, &pc_recipes::root_on(disc, recipe)?, &game, log)?;
    }
    log("Setting up the CD drive");
    setup_cd_drive(&env.prefix, recipe, &game, &cdroot, &game_id(disc))?;
    // the CD-ROM drive, for Wine
    env.run(&pc_recipes::drive_command())?;
    std::fs::write(&marker, "").map_err(|e| e.to_string())
}

/// Whether the CD drive of a game is what `setup_cd_drive` makes: the link of `R:` points where the
/// recipe says (the folder with the game's folder in it, or the game's files themselves).
fn cd_drive_is_right(prefix: &Path, recipe: &Recipe, game: &Path, cdroot: &Path) -> bool {
    let link = prefix
        .join("dosdevices")
        .join(format!("{}:", pc_recipes::CD_DRIVE.to_ascii_lowercase()));
    let expected = if recipe.drive_folder.is_some() {
        cdroot
    } else {
        game
    };
    std::fs::read_link(link).is_ok_and(|target| target == expected)
}

/// What a set-up game remembers, in its `ready` file, a line each: the program to start (a path on
/// the CD drive), the size of the screen it asks for, whether it has a window frame (`framed` or
/// `desktop`), then marks: `recipe:<id>` and `rev-<n>` for the recipe it was set up with.
#[derive(Clone)]
struct Ready {
    program: String,
    size: String,
    mode: String,
    marks: Vec<String>,
}

impl Ready {
    fn read(file: &Path) -> Option<Ready> {
        let text = std::fs::read_to_string(file).ok()?;
        let mut lines = text.lines().map(String::from);
        Some(Ready {
            program: lines.next()?,
            size: lines.next()?,
            mode: lines.next().unwrap_or_default(),
            marks: lines.collect(),
        })
    }

    /// The file is one whole version at any moment, the old one or this one.
    fn write(&self, file: &Path) -> Result<(), String> {
        let mut text = format!("{}\n{}\n{}\n", self.program, self.size, self.mode);
        for m in &self.marks {
            text.push_str(m);
            text.push('\n');
        }
        safe_file::replace(file, |f| f.write_all(text.as_bytes())).map_err(|e| e.to_string())
    }

    fn framed(&self) -> bool {
        self.mode == "framed"
    }

    /// The recipe it was set up with. A game set up before recipes were data carries the mark
    /// `patched-3`: that is Road Rash at its revision 3.
    fn recipe(&self) -> Option<&'static Recipe> {
        self.marks
            .iter()
            .find_map(|m| m.strip_prefix("recipe:"))
            .map(pc_recipes::by_id)
            .or_else(|| {
                self.marks
                    .iter()
                    .any(|m| m == "patched-3")
                    .then(|| pc_recipes::by_id("road-rash"))
            })
    }

    fn revision(&self) -> u32 {
        self.marks
            .iter()
            .find_map(|m| m.strip_prefix("rev-").and_then(|n| n.parse().ok()))
            .or_else(|| self.marks.iter().any(|m| m == "patched-3").then_some(3))
            .unwrap_or(0)
    }

    fn set_recipe(&mut self, recipe: &Recipe) {
        self.marks
            .retain(|m| !m.starts_with("recipe:") && !m.starts_with("rev-") && m != "patched-3");
        self.marks.push(format!("recipe:{}", recipe.id));
        self.marks.push(format!("rev-{}", recipe.revision));
    }
}

/// A Wine and the environment of one game to run its programs in.
struct WineEnv {
    wine: PathBuf,
    prefix: PathBuf,
    /// What the engine needs to find its libraries (see `engines::env_for`).
    extra: Vec<(String, String)>,
}

/// How long one command of Wine may take (the first start of a new Windows takes a few minutes
/// on a slow computer): a command that takes longer is hung, and is ended.
const WINE_COMMAND_LIMIT: std::time::Duration = std::time::Duration::from_secs(600);

/// Run `command` and wait for it for at most `limit`; what it says goes to `log_file`, and the end
/// of it is in the error when it fails. Not a pipe: the program Wine starts behind the command
/// (its server) would keep a pipe open for as long as it lives, and the wait would never end.
fn run_bounded(
    command: &mut Command,
    limit: std::time::Duration,
    log_file: &Path,
) -> Result<(), String> {
    run_bounded_watching(command, limit, limit, log_file, &|| 0)
}

/// Like `run_bounded`, for a program that may work for hours (an installer that unpacks tens of
/// GB): it is ended when `watch` has shown no change for `stall`, or after `hard` whatever it
/// does. `watch` gives a number that changes while the program makes progress.
fn run_bounded_watching(
    command: &mut Command,
    stall: std::time::Duration,
    hard: std::time::Duration,
    log_file: &Path,
    watch: &dyn Fn() -> u64,
) -> Result<(), String> {
    let out = std::fs::File::create(log_file).map_err(|e| e.to_string())?;
    let mut child = command
        .stdin(std::process::Stdio::null())
        .stdout(out.try_clone().map_err(|e| e.to_string())?)
        .stderr(out)
        .spawn()
        .map_err(|e| format!("cannot start {:?}: {e}", command.get_program()))?;
    let started = std::time::Instant::now();
    let mut last_value = watch();
    let mut last_change = started;
    let mut last_look = started;
    let tail = || {
        let text = std::fs::read_to_string(log_file).unwrap_or_default();
        let lines: Vec<&str> = text.lines().rev().take(4).collect();
        lines.into_iter().rev().collect::<Vec<_>>().join("\n")
    };
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => return Err(format!("{status}: {}", tail())),
            None => {}
        }
        // looking at the progress costs a walk of the folder: not on every turn
        if last_look.elapsed() >= std::time::Duration::from_millis(200) {
            last_look = std::time::Instant::now();
            let now = watch();
            if now != last_value {
                last_value = now;
                last_change = std::time::Instant::now();
            }
        }
        if started.elapsed() > hard {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "it took more than {} seconds and was ended: {}",
                hard.as_secs(),
                tail()
            ));
        }
        if last_change.elapsed() > stall {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "it made no progress for {} seconds and was ended: {}",
                stall.as_secs(),
                tail()
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// The most an installer may run in all, however much it writes.
const INSTALLER_HARD_LIMIT: std::time::Duration = std::time::Duration::from_secs(6 * 3600);

impl WineEnv {
    fn run(&self, args: &[String]) -> Result<(), String> {
        self.run_in(args, None)
    }

    /// Run a command of Wine, from a folder when one is given.
    fn run_in(&self, args: &[String], cwd: Option<&Path>) -> Result<(), String> {
        self.run_in_with(args, cwd, false)
    }

    /// Run an installer: it may work for hours, so it is ended when nothing is written to the
    /// game's Windows for `WINE_COMMAND_LIMIT` (not after a fixed time), and Wine's errors are
    /// kept in the log.
    fn run_installer(&self, args: &[String], cwd: Option<&Path>) -> Result<(), String> {
        self.run_in_with(args, cwd, true)
    }

    fn run_in_with(
        &self,
        args: &[String],
        cwd: Option<&Path>,
        installer: bool,
    ) -> Result<(), String> {
        let log = self.prefix.with_file_name("wine-command.log");
        let mut command = Command::new(&self.wine);
        if let Some(dir) = cwd {
            command.current_dir(dir);
        }
        command
            .envs(self.extra.iter().map(|(k, v)| (k, v)))
            .args(args)
            .env("WINEPREFIX", &self.prefix)
            .env("WINEDLLOVERRIDES", "mscoree,mshtml=")
            .env(
                "WINEDEBUG",
                if installer {
                    wine_debug("err+all")
                } else {
                    "-all".into()
                },
            );
        let drive_c = self.prefix.join("drive_c");
        let result = if installer {
            run_bounded_watching(
                &mut command,
                WINE_COMMAND_LIMIT,
                INSTALLER_HARD_LIMIT,
                &log,
                &|| {
                    let (files, bytes) = activity(&drive_c);
                    files.wrapping_mul(1_000_003).wrapping_add(bytes)
                },
            )
        } else {
            run_bounded(&mut command, WINE_COMMAND_LIMIT, &log)
        };
        if result.is_err() {
            // a command that hung leaves the server of Wine hung: end it, so the next starts clean
            if let Some(mut server) = wineserver_command(&self.wine, &self.prefix, &self.extra) {
                let _ = server.arg("-k").status();
            }
        }
        result.map_err(|e| {
            format!(
                "wine {}: {e}",
                args.first().map(String::as_str).unwrap_or("")
            )
        })
    }
}

/// What a recipe puts into a game's folder and the environment: the stand-ins, the patches of
/// the program and the entries of the registry. Gives the program to start.
fn apply_recipe(
    paths: &Paths,
    env: &WineEnv,
    recipe: &Recipe,
    disc: &Path,
    game: &Path,
    icon: Option<&[u8]>,
    log: &dyn Fn(&str),
) -> Result<String, String> {
    write_stubs(recipe, game)?;
    let program = match &recipe.program {
        Some(p) => p.clone(),
        None => find_program(game)?,
    };
    if let Some(exe) = recipe.program_in_game(game, &program) {
        // the picture of the game's tile is its own icon, which the patch is about to replace
        super::pc_art::cache_icon(paths, disc, &exe, log);
        patch_program(&exe, recipe, icon, true, log);
    }
    if !recipe.registry.is_empty() {
        // the folder the game says it is installed in is empty: its files are on the CD drive
        std::fs::create_dir_all(
            env.prefix.join("drive_c").join(
                recipe
                    .install_path()
                    .trim_start_matches("C:\\")
                    .trim_end_matches('\\'),
            ),
        )
        .map_err(|e| e.to_string())?;
        for command in pc_recipes::registry_commands(recipe, &recipe.install_path()) {
            env.run(&command)?;
        }
    }
    Ok(program)
}

/// Make the game on `disc` ready to start under Wine, and say how to start it. The first time
/// this builds an environment and copies the game's files (how long that takes depends on the size of the game); later it only
/// finds them again. The app itself goes through [`prepare_with`]; this one is for the tests.
#[cfg(test)]
pub fn prepare(
    paths: &Paths,
    disc: &Path,
    icon: Option<&[u8]>,
    log: &dyn Fn(&str),
) -> Result<NativeSpec, String> {
    prepare_with(paths, disc, icon, false, log)
}

/// `prepare`, with the way gamepads are seen: `raw_gamepads` leaves them as raw HID devices
/// (Wine's own way), otherwise they come through SDL as Xbox-style pads.
pub fn prepare_with(
    paths: &Paths,
    disc: &Path,
    icon: Option<&[u8]>,
    raw_gamepads: bool,
    log: &dyn Fn(&str),
) -> Result<NativeSpec, String> {
    if cfg!(windows) {
        // no Wine: the disc is mounted and the game runs as it is
        return super::windows_pc::prepare(paths, disc, icon, log);
    }
    let root = paths.native_dir().join("pc").join(game_id(disc));
    // what the person chose for this game, if they did (a profile)
    let profile = pc_profile::read(&root);
    for gone in prune_engine_copies(paths) {
        log(&format!(
            "Took away the engine copy {gone} (nothing used it)"
        ));
    }
    let (engine_id, wine) = resolve_wine(paths, profile.as_ref(), log)?;
    let engine_env = engines::env_for(paths, &wine);
    let (game, prefix, cdroot) = (root.join("game"), root.join("prefix"), root.join("cdroot"));
    let done = root.join("ready");
    let env = WineEnv {
        wine: wine.clone(),
        prefix: prefix.clone(),
        extra: engine_env.clone(),
    };

    if let Some(mut ready) = Ready::read(&done) {
        if ready.mode.is_empty() {
            // set up before the frame existed: add it without doing the rest again
            let framed = add_window_frame(paths, &game, &ready.size, log);
            ready.mode = if framed { "framed" } else { "desktop" }.into();
            let _ = ready.write(&done);
        }
        // the recipe of the game: the one it was set up with, or the one its disc has
        let recipe = ready.recipe().or_else(|| {
            pc_recipes::for_disc(disc)
                .ok()
                .filter(|r| r.id != "generic")
        });
        // a game set up when the CD drive was `D:`, or whose `R:` is not what its recipe says,
        // gets the drive made again (see `pc_recipes::CD_DRIVE`)
        if game.is_dir()
            && !cd_drive_is_right(
                &prefix,
                recipe.unwrap_or_else(|| pc_recipes::by_id("generic")),
                &game,
                &cdroot,
            )
        {
            let done = setup_cd_drive(
                &prefix,
                recipe.unwrap_or_else(|| pc_recipes::by_id("generic")),
                &game,
                &cdroot,
                &game_id(disc),
            )
            .and_then(|_| env.run(&pc_recipes::drive_command()));
            if let Err(e) = done {
                log(&format!("Could not set up the CD drive: {e}"));
            }
        }
        // a game set up before gamepads were read through SDL gets that setting too
        if apply_gamepad(&env, raw_gamepads, &mut ready.marks, log) {
            let _ = ready.write(&done);
        }
        // the program the person chose for an installed game is the one Play starts
        if let Some(program) = profile.as_ref().and_then(|p| p.program.clone()) {
            if program != ready.program {
                ready.program = program;
                let _ = ready.write(&done);
            }
        }
        // the choices of the person go over the recipe, and into the Windows of the game
        let chosen = with_profile(recipe, profile.as_ref());
        let recipe = chosen.as_ref().or(recipe);
        if let (Some(profile), Some(recipe)) = (&profile, recipe) {
            let folder = program_folder(&root, &ready.program).unwrap_or_else(|| game.clone());
            if apply_profile(paths, &env, profile, recipe, &folder, &mut ready, log) {
                let _ = ready.write(&done);
            }
        }
        // a game set up with an older revision of its recipe gets what changed: the program is
        // taken from the disc again, as the patches are written over it
        let launch = Launch::of(recipe, ready.framed())
            .with_machine_env(engine_id.as_deref())
            .with_engine_env(engine_env);
        let launch = with_d3dmetal(paths, recipe, launch)?;
        // for every game, also one whose profile was reset; after what can refuse this Play, so
        // that a refused one changes no library
        let wanted = recipe.map_or("wined3d", |r| r.renderer.as_str());
        if let Some(said) = change_renderer(paths, &env, wanted, &mut ready, &done, log) {
            log(said);
        }
        if let Some(recipe) = recipe.filter(|r| r.revision != ready.revision()) {
            if disc.exists() {
                match refresh(paths, &env, recipe, disc, &game, icon, &mut ready, log) {
                    Ok(()) => {
                        ready.set_recipe(recipe);
                        let _ = ready.write(&done);
                    }
                    Err(e) => log(&format!("The game keeps what it had: {e}")),
                }
            }
        }
        if game_fixes::apply(
            &prefix,
            &ready.program,
            super::machine::translated(),
            &mut ready.marks,
            log,
        ) {
            let _ = ready.write(&done);
        }
        return Ok(start(&wine, &root, &ready, &launch, log));
    }

    if disc
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pcgame"))
    {
        return Err(
            "This game was not installed completely: remove it from the library and add it again"
                .into(),
        );
    }
    // a game that comes as an archive is unpacked first: its recipe is known from its files
    let recipe = if is_archive(disc) {
        pc_recipes::for_disc(&unpack_into_game(disc, &root, log)?)?
    } else {
        pc_recipes::for_disc(disc)?
    };
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let chosen = with_profile(Some(recipe), profile.as_ref());
    let recipe: &Recipe = chosen.as_ref().unwrap_or(recipe);

    build_environment(paths, &env, recipe, disc, &root, log)?;
    let program = apply_recipe(paths, &env, recipe, disc, &game, icon, log)?;
    let mut marks = Vec::new();
    apply_setup_programs(&env, recipe, &game, &mut marks, log)?;
    apply_winetricks(paths, &env, recipe, &mut marks, log)?;
    apply_gamepad(&env, raw_gamepads, &mut marks, log);

    let framed = recipe.window == "frame" && add_window_frame(paths, &game, &recipe.screen, log);
    let mut ready = Ready {
        program,
        size: recipe.screen.clone(),
        mode: if framed { "framed" } else { "desktop" }.into(),
        marks,
    };
    if recipe.id != "generic" {
        ready.set_recipe(recipe);
    }
    if let Some(profile) = &profile {
        let folder = program_folder(&root, &ready.program).unwrap_or_else(|| game.clone());
        apply_profile(paths, &env, profile, recipe, &folder, &mut ready, log);
    }
    ready.write(&done)?;
    let launch = Launch::of(
        Some(recipe).filter(|r| r.id != "generic" || profile.is_some()),
        ready.framed(),
    )
    .with_machine_env(engine_id.as_deref())
    .with_engine_env(engine_env);
    let launch = with_d3dmetal(paths, Some(recipe), launch)?;
    if let Some(said) = change_renderer(paths, &env, &recipe.renderer, &mut ready, &done, log) {
        log(said);
    }
    Ok(start(&wine, &root, &ready, &launch, log))
}

/// The recipe with the choices of the person on top, when they made any.
fn with_profile(recipe: Option<&Recipe>, profile: Option<&PcProfile>) -> Option<Recipe> {
    let profile = profile?;
    let base = recipe.unwrap_or_else(|| pc_recipes::by_id("generic"));
    Some(pc_profile::over(base, profile))
}

/// The mark of the Windows version a game was told it runs on (`windows:winxp`).
const WINDOWS_MARK: &str = "windows:";

/// Tell the Windows of a game which version it is, if it was not told yet. `true` when it
/// changed (the marks are then to be written). `None` takes the choice back (Wine's own).
fn apply_windows_version(
    env: &WineEnv,
    want: Option<&str>,
    marks: &mut Vec<String>,
    log: &dyn Fn(&str),
) -> bool {
    let current = marks.iter().find_map(|m| m.strip_prefix(WINDOWS_MARK));
    if current == want {
        return false;
    }
    let command: Vec<String> = match want {
        Some(v) => [
            "reg",
            "add",
            "HKCU\\Software\\Wine",
            "/v",
            "Version",
            "/t",
            "REG_SZ",
            "/d",
            v,
            "/f",
        ]
        .map(String::from)
        .to_vec(),
        // taking the value away fails when it was never there: that is as good as done
        None => [
            "reg",
            "delete",
            "HKCU\\Software\\Wine",
            "/v",
            "Version",
            "/f",
        ]
        .map(String::from)
        .to_vec(),
    };
    if let Err(e) = env.run(&command) {
        if want.is_some() {
            log(&format!("Could not set the version of Windows: {e}"));
            return false;
        }
    }
    marks.retain(|m| !m.starts_with(WINDOWS_MARK));
    if let Some(v) = want {
        marks.push(format!("{WINDOWS_MARK}{v}"));
    }
    true
}

/// The `ddraw.ini` of cnc-ddraw for the window of a game: what the person chose about its size
/// and scaling, and for a game that was installed (its settings are the app's to make) the size of
/// the game itself, which is what makes the window fit the picture. `None` when nothing was
/// chosen and the game was not installed (it keeps the file it has).
fn display_ini(profile: &PcProfile, installed: bool) -> Option<String> {
    if !installed
        && profile.size.is_none()
        && profile.keep_aspect.is_none()
        && profile.scaling.is_none()
    {
        return None;
    }
    // 0 x 0 is the size of the game itself, whatever the game asks for
    let (w, h) = profile
        .size
        .as_deref()
        .and_then(|s| s.split_once('x'))
        .unwrap_or(("0", "0"));
    // `gdi` is what has always opened the window of a game here; OpenGL scales the picture and is
    // only asked for by the person (Smooth), with the mouse following the scaled picture
    let smooth = profile.scaling.as_deref() == Some("smooth");
    let renderer = if smooth { "opengl" } else { "gdi" };
    let adjmouse = if smooth {
        "; the mouse follows the picture when it is scaled\nadjmouse=true\n"
    } else {
        ""
    };
    Some(format!(
        "[ddraw]\nwindowed=true\nborder=true\nfullscreen=false\nmaintas={}\nrenderer={renderer}\n{adjmouse}; the mouse is not kept inside the window\ndevmode=true\nwidth={w}\nheight={h}\nposX=-32000\nposY=-32000\n",
        profile.keep_aspect.unwrap_or(true)
    ))
}

/// Put the size of the window that the person chose into a game: the size of its virtual desktop
/// (`ready.size`) and, for a game that has a window frame (cnc-ddraw), its `ddraw.ini`. `true`
/// when `ready` changed.
fn apply_display(profile: &PcProfile, folder: &Path, ready: &mut Ready) -> bool {
    let mut changed = false;
    if let Some(size) = &profile.size {
        if ready.size != *size {
            ready.size = size.clone();
            changed = true;
        }
    }
    if ready.framed() && folder.join("ddraw.dll").is_file() {
        let installed = ready.marks.iter().any(|m| m == "installed");
        if let Some(ini) = display_ini(profile, installed) {
            let file = folder.join("ddraw.ini");
            // the file is read when the game starts: it is written only when it differs
            if std::fs::read_to_string(&file).ok().as_deref() != Some(ini.as_str()) {
                let _ = std::fs::write(&file, ini);
            }
        }
    }
    changed
}

/// Put what the person chose into the Windows of a game that is set up already: the Windows
/// version, the window frame, the libraries it needs. Each is done once (a mark says so);
/// one that fails is told and the game goes on without it. `true` when `ready` changed.
fn apply_profile(
    paths: &Paths,
    env: &WineEnv,
    profile: &PcProfile,
    recipe: &Recipe,
    folder: &Path,
    ready: &mut Ready,
    log: &dyn Fn(&str),
) -> bool {
    let mut changed = apply_windows_version(env, profile.windows.as_deref(), &mut ready.marks, log);
    if recipe.window == "frame"
        && !ready.framed()
        && add_window_frame(paths, folder, &ready.size, log)
    {
        ready.mode = "framed".into();
        changed = true;
    }
    if apply_display(profile, folder, ready) {
        changed = true;
    }
    // the marks themselves are compared, not their number: a failure that is written again
    // (a retry that failed again) keeps the number
    let before = ready.marks.clone();
    if let Err(e) = apply_winetricks(paths, env, recipe, &mut ready.marks, log) {
        log(&format!("Some libraries were not installed: {e}"));
    }
    changed || ready.marks != before
}

/// Run the programs of a recipe's `setup` that were not run yet (`marks` says which were:
/// `setup:<program>`), from the game's folder: such a program writes the settings that the game
/// reads. Each is marked when done.
fn apply_setup_programs(
    env: &WineEnv,
    recipe: &Recipe,
    game: &Path,
    marks: &mut Vec<String>,
    log: &dyn Fn(&str),
) -> Result<(), String> {
    for program in &recipe.setup {
        let mark = format!("setup:{program}");
        if marks.contains(&mark) {
            continue;
        }
        let exe = recipe
            .program_in_game(game, program)
            .ok_or_else(|| format!("{program} is not in the files of the game"))?;
        let rel = exe
            .strip_prefix(game)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('/', "\\");
        let on_drive = pc_recipes::on_cd_drive(&format!("D:\\{}{rel}", drive_prefix(recipe)));
        log(&format!("Running {program} (settings of the game)"));
        env.run_in(&[on_drive], Some(game))?;
        marks.push(mark);
    }
    Ok(())
}

/// The folder of the game on the CD drive with a backslash (`ROADRASH\\`), or nothing.
fn drive_prefix(recipe: &Recipe) -> String {
    recipe
        .drive_folder
        .as_ref()
        .map(|f| format!("{f}\\"))
        .unwrap_or_default()
}

/// The verbs of `winetricks` that a recipe lists and that were not run yet (`marks` says which
/// were: `winetricks:<verb>`).
fn pending_verbs<'a>(recipe: &'a Recipe, marks: &[String]) -> Vec<&'a str> {
    recipe
        .winetricks
        .iter()
        .map(String::as_str)
        .filter(|v| {
            !marks
                .iter()
                .any(|m| m.strip_prefix("winetricks:") == Some(v))
        })
        .collect()
}

/// `winetricks` run without questions on the Windows of a game, with this Wine.
fn winetricks_command(tool: &Path, wine: &Path, prefix: &Path, verbs: &[&str]) -> Command {
    let mut path = wine
        .parent()
        .map(|d| d.as_os_str().to_os_string())
        .unwrap_or_default();
    path.push(":");
    path.push(search_path());
    let mut command = Command::new(tool);
    command
        .arg("-q")
        .args(verbs)
        .env("WINE", wine)
        .env("WINEPREFIX", prefix)
        .env("PATH", path);
    command
}

/// A command with more variables in its environment.
fn with_env(mut command: Command, extra: &[(String, String)]) -> Command {
    command.envs(extra.iter().map(|(k, v)| (k, v)));
    command
}

/// Marks of how the Windows of a game reads gamepads (see `pc_recipes::gamepad_command`).
const GAMEPAD_SDL: &str = "gamepad-sdl";
const GAMEPAD_RAW: &str = "gamepad-raw";

/// Make the Windows of a game read gamepads the way that is wanted, if it does not already. `true`
/// when it changed (the marks are then to be written).
fn apply_gamepad(env: &WineEnv, raw: bool, marks: &mut Vec<String>, log: &dyn Fn(&str)) -> bool {
    let (want, other) = if raw {
        (GAMEPAD_RAW, GAMEPAD_SDL)
    } else {
        (GAMEPAD_SDL, GAMEPAD_RAW)
    };
    if marks.iter().any(|m| m == want) {
        return false;
    }
    // taking the value away fails when it was never there: that is as good as done
    if let Err(e) = env.run(&pc_recipes::gamepad_command(raw)) {
        if !raw {
            log(&format!("Could not set up the gamepad: {e}"));
            return false;
        }
    }
    marks.retain(|m| m != other);
    marks.push(want.into());
    true
}

/// `winetricks` (github.com/Winetricks/winetricks, LGPL): a script that installs the libraries
/// that Windows programs expect. Used from the computer when it has one, else fetched once, pinned
/// to one release and checked against its SHA-256.
const WINETRICKS_URL: &str =
    "https://raw.githubusercontent.com/Winetricks/winetricks/20240105/src/winetricks";
const WINETRICKS_SHA256: &str = "8f28985b06e9e04b5268e2aef3429b2a0f6abd4fd12c4a30472dfe66355128fa";
const WINETRICKS_MAX_BYTES: u64 = 2 << 20;
/// What every game of the PC system gets in its Windows, besides what its recipe asks for: the
/// fonts and the C++ runtime that a good many programs expect. Best effort: a game is still tried
/// when one of them cannot be installed.
const BASE_VERBS: [&str; 2] = ["corefonts", "vcrun2015"];

/// The `winetricks` of this computer, or the one fetched into the folder of Wine.
fn winetricks_tool(paths: &Paths, log: &dyn Fn(&str)) -> Result<PathBuf, String> {
    #[cfg(test)]
    if let Some(fake) = FAKE_WINETRICKS.with(|f| f.borrow().clone()) {
        return fake;
    }
    if let Some(tool) = find_tool("winetricks") {
        return Ok(tool);
    }
    let file = paths.native_dir().join("wine").join("winetricks");
    let digest = |b: &[u8]| -> String {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    if std::fs::read(&file).is_ok_and(|b| digest(&b) == WINETRICKS_SHA256) {
        return Ok(file);
    }
    log("Getting winetricks (libraries that Windows programs expect)");
    let bytes = download_checked(
        paths,
        WINETRICKS_URL,
        WINETRICKS_MAX_BYTES,
        WINETRICKS_SHA256,
    )?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    Ok(file)
}

/// Fixed lines of the base step on the log of a preparation. The page and `commands/launch.rs`
/// look for them (to know a base step was tried, and to show the "again" footnote): do not reword.
pub const LINE_BASE_STEP: &str = "Adding the Windows runtimes the game needs";
pub const LINE_BASE_AGAIN: &str = "Trying the Windows components again";
/// Said (once per pass) when base verbs are not run because their tool is missing. Fixed text:
/// no verb and no reason (those go to the log file only), and no keyword of the launch card's
/// rows, so the page shows "Getting things ready".
pub const LINE_BASE_SKIPPED: &str = "Skipping the Windows components";

/// Why a base verb is marked as failed (the code is in the mark and goes to the page).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FailCause {
    ToolDownload,
    ToolRefused,
    Verb,
    Timeout,
}

impl FailCause {
    fn code(self) -> &'static str {
        match self {
            FailCause::ToolDownload => "tool-download",
            FailCause::ToolRefused => "tool-refused",
            FailCause::Verb => "verb",
            FailCause::Timeout => "timeout",
        }
    }

    fn parse(code: &str) -> Option<FailCause> {
        [
            FailCause::ToolDownload,
            FailCause::ToolRefused,
            FailCause::Verb,
            FailCause::Timeout,
        ]
        .into_iter()
        .find(|c| c.code() == code)
    }
}

const FAILED_PREFIX: &str = "winetricks-failed:";

/// A failure mark of `ready`: `winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FailedMark {
    verb: String,
    cause: FailCause,
    /// Empty when the line is damaged: it then never triggers the automatic try.
    key: String,
}

/// Read a failure mark; tolerant: too few parts or an unknown cause is a failure with no engine
/// key, extra parts are ignored. The app version (the last part) is never read back.
fn parse_failed(mark: &str) -> Option<FailedMark> {
    let rest = mark.strip_prefix(FAILED_PREFIX)?;
    let mut parts = rest.splitn(4, ':');
    let verb = parts.next().filter(|v| !v.is_empty())?;
    let cause = parts.next().and_then(FailCause::parse);
    let key = parts.next();
    let whole = cause.is_some() && key.is_some() && parts.next().is_some();
    Some(FailedMark {
        verb: verb.to_string(),
        cause: cause.unwrap_or(FailCause::Verb),
        key: if whole {
            key.unwrap_or_default().to_string()
        } else {
            String::new()
        },
    })
}

fn failed_mark(verb: &str, cause: FailCause, key: &str) -> String {
    format!(
        "{FAILED_PREFIX}{verb}:{}:{key}:{}",
        cause.code(),
        env!("CARGO_PKG_VERSION")
    )
}

/// The first 12 hex characters of SHA-256 over the Wine binary's path and modification time:
/// what says "this is the same engine". (The engine's id is part of its path, so it is not hashed
/// separately.) Not `DefaultHasher`: its output may change with a Rust version, and a changed key
/// is a retry. Only ever compared, never shown.
fn engine_key(wine: &Path) -> String {
    let mtime = std::fs::metadata(wine)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    let digest = Sha256::digest(format!("{}\n{mtime}", wine.display()).as_bytes());
    digest.iter().take(6).map(|b| format!("{b:02x}")).collect()
}

fn has_failed_mark(marks: &[String], verb: &str) -> bool {
    marks
        .iter()
        .any(|m| parse_failed(m).is_some_and(|f| f.verb == verb))
}

/// The verbs of the base set that are to be run: not run yet and not listed by the recipe, and
/// either never tried or failed with another engine than the current one (the automatic try,
/// once per engine change). A failure of the same engine, or a damaged one, is not run again.
fn pending_base_verbs<'a>(recipe: &Recipe, marks: &[String], key: &str) -> Vec<&'a str> {
    // a game that was installed brought what it needs: the person adds more as dependencies
    if marks.iter().any(|m| m == "nobase") {
        return Vec::new();
    }
    BASE_VERBS
        .iter()
        .copied()
        .filter(|v| !recipe.winetricks.iter().any(|r| r == v))
        .filter(|v| {
            !marks
                .iter()
                .any(|m| m.strip_prefix("winetricks:") == Some(*v))
        })
        .filter(|v| {
            !marks
                .iter()
                .filter_map(|m| parse_failed(m))
                .any(|f| f.verb == *v && (f.key.is_empty() || f.key == key))
        })
        .collect()
}

/// Whether a base verb is not done (no success mark), whether it failed or was never tried.
fn base_not_done(recipe: &Recipe, marks: &[String]) -> bool {
    if marks.iter().any(|m| m == "nobase") {
        return false;
    }
    BASE_VERBS.iter().any(|v| {
        !recipe.winetricks.iter().any(|r| r == v)
            && !marks
                .iter()
                .any(|m| m.strip_prefix("winetricks:") == Some(*v))
    })
}

/// What one pass of the `winetricks` step did.
#[derive(Debug, Default)]
struct BaseOutcome {
    /// The base verbs that failed in this pass.
    failed: Vec<(String, FailCause)>,
    /// Whether the marks are not what they were (a repeated failure is also a change).
    changed: bool,
}

/// The output of the `winetricks` that runs now, in the folder of its game.
pub(super) const WINETRICKS_RUN: &str = "winetricks.run";

/// How long one verb of `winetricks` may take, the download included.
const WINETRICKS_LIMIT: std::time::Duration = std::time::Duration::from_secs(900);
/// The file of the log of a game's `winetricks` runs, and its limits.
const LOG_CAP: usize = 256 << 10;
const LOG_RUN_CAP: usize = 128 << 10;
const LOG_RUN_HEAD: usize = 16 << 10;

fn winetricks_log(env: &WineEnv) -> PathBuf {
    env.prefix.with_file_name("winetricks.out")
}

/// The folder `winetricks` keeps what it downloaded in: the app's own, so that the retry knows
/// what to clear and nothing is written outside the app's folders.
fn winetricks_cache(paths: &Paths) -> PathBuf {
    paths.native_dir().join("wine").join("winetricks-cache")
}

/// `winetricks_command` as the app runs it: the folder of the pinned tools first on the PATH of
/// the child only (then Wine's, then the computer's), and the cache in the app's folder.
fn winetricks_run_command(paths: &Paths, tool: &Path, env: &WineEnv, verbs: &[&str]) -> Command {
    let mut command = winetricks_command(tool, &env.wine, &env.prefix, verbs);
    let existing = command
        .get_envs()
        .find(|(k, _)| *k == "PATH")
        .and_then(|(_, v)| v.map(|v| v.to_os_string()))
        .unwrap_or_default();
    let mut dirs = vec![super::cabextract::tools_bin(paths)];
    dirs.extend(std::env::split_paths(&existing));
    command
        .env("PATH", std::env::join_paths(dirs).unwrap_or(existing))
        .env("W_CACHE", winetricks_cache(paths));
    with_env(command, &env.extra)
}

/// Replaces the home folder and the app's data folder in what goes to the log and the page.
struct Redact {
    data: String,
    home: String,
}

impl Redact {
    fn new(paths: &Paths) -> Redact {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(|h| h.to_string_lossy().into_owned())
            .filter(|h| h.len() > 1)
            .unwrap_or_default();
        let data = paths
            .native_dir()
            .parent()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default();
        Redact { data, home }
    }

    fn apply(&self, text: &str) -> String {
        let mut out = text.to_string();
        if self.data.len() > 1 {
            out = out.replace(&self.data, "<data>");
        }
        if !self.home.is_empty() {
            out = out.replace(&self.home, "~");
        }
        out
    }
}

/// `YYYY-MM-DDTHH:MM:SSZ` of now (UTC), without a date crate.
fn utc_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    // days since 1970-01-01 to a calendar date (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// A run's output as it is kept: all of it up to 128 KiB, else its first 16 KiB and its last
/// 112 KiB with a line between that says how much is left out.
fn cap_run(body: &str) -> String {
    if body.len() <= LOG_RUN_CAP {
        return body.to_string();
    }
    let bytes = body.as_bytes();
    let tail = LOG_RUN_CAP - LOG_RUN_HEAD;
    let left = bytes.len() - LOG_RUN_HEAD - tail;
    format!(
        "{}\n... {left} bytes left out ...\n{}",
        String::from_utf8_lossy(&bytes[..LOG_RUN_HEAD]),
        String::from_utf8_lossy(&bytes[bytes.len() - tail..])
    )
}

/// A line that opens a run in the log (a footer is `=== ended: ...`).
fn is_run_header(line: &str) -> bool {
    line.starts_with("=== ") && !line.starts_with("=== ended:")
}

/// Append one run (header, output, footer) to the log of a game. The file never passes 256 KiB:
/// whole old runs are dropped from the top first, so the newest is always there. Output lines that
/// look like a header are indented, so a run is always found whole.
fn append_run_log(file: &Path, header: &str, body: &str, footer: &str) {
    let mut run = format!("=== {header} ===\n");
    for line in cap_run(body).lines() {
        if line.starts_with("=== ") {
            run.push(' ');
        }
        run.push_str(line);
        run.push('\n');
    }
    run.push_str(&format!("=== ended: {footer} ===\n"));
    let mut old = std::fs::read_to_string(file).unwrap_or_default();
    while old.len() + run.len() > LOG_CAP {
        // the start of the second run, or nothing left
        let mut offset = 0;
        let mut starts = Vec::new();
        for line in old.split_inclusive('\n') {
            if is_run_header(line) {
                starts.push(offset);
            }
            offset += line.len();
        }
        match starts.get(1) {
            Some(&second) => old = old[second..].to_string(),
            None => {
                old.clear();
            }
        }
    }
    old.push_str(&run);
    if std::fs::write(file, old).is_ok() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600));
        }
    }
}

/// End the server of Wine of this prefix and no other (never by name).
fn stop_prefix_server(env: &WineEnv) {
    if let Some(mut server) = wineserver_command(&env.wine, &env.prefix, &env.extra) {
        let _ = server
            .arg("-k")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// How a run of `winetricks` ended.
#[derive(Debug)]
enum RunEnd {
    Ok,
    /// It ran and said no (what it ended with, and the last lines it printed).
    Failed(String),
    /// It ran over its limit and was ended.
    Timeout,
}

/// Run `winetricks` for `verbs`, bounded and logged: its output goes to a file (not a pipe: the
/// server of Wine it starts would keep a pipe open), new lines go to `log` as they come, and at
/// the end the whole output is appended to the game's `winetricks.out`. On the limit the child is
/// ended and so is the server of this prefix (no process group: the children of the script end by
/// themselves).
fn run_winetricks(
    paths: &Paths,
    env: &WineEnv,
    tool: &Path,
    verbs: &[&str],
    limit: std::time::Duration,
    key: &str,
    log: &dyn Fn(&str),
) -> RunEnd {
    let redact = Redact::new(paths);
    let header = format!(
        "{} {} engine {key} app {}",
        utc_now(),
        verbs.join(","),
        env!("CARGO_PKG_VERSION")
    );
    let file = winetricks_log(env);
    let tmp = env.prefix.with_file_name(WINETRICKS_RUN);
    let _ = std::fs::create_dir_all(winetricks_cache(paths));
    // an old one may still be held by what an earlier run started
    let _ = std::fs::remove_file(&tmp);
    let spawned = std::fs::File::create(&tmp)
        .map_err(|e| e.to_string())
        .and_then(|out| {
            // the script and all it starts have this file open, and hold its lock until the last of
            // them ends, also without the app: Clean asks for it. A disk without locks: no matter
            let _ = out.try_lock();
            let err = out.try_clone().map_err(|e| e.to_string())?;
            winetricks_run_command(paths, tool, env, verbs)
                .stdin(Stdio::null())
                .stdout(out)
                .stderr(err)
                .spawn()
                .map_err(|e| format!("cannot start {}: {e}", tool.display()))
        });
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            let e = redact.apply(&e);
            append_run_log(&file, &header, &e, "failed (not started)");
            let _ = std::fs::remove_file(&tmp);
            return RunEnd::Failed(e);
        }
    };
    let mut sent = 0usize;
    // pass on the lines that are complete (all of them at the end)
    let mut forward = |last: bool| {
        let Ok(bytes) = std::fs::read(&tmp) else {
            return;
        };
        let new = &bytes[sent.min(bytes.len())..];
        let end = if last {
            new.len()
        } else {
            new.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1)
        };
        for line in String::from_utf8_lossy(&new[..end]).lines() {
            let line = redact.apply(line.trim_end());
            if !line.is_empty() {
                log(&line);
            }
        }
        sent += end;
    };
    let started = std::time::Instant::now();
    let (end, footer) = loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break (RunEnd::Ok, "ok".to_string()),
            Ok(Some(status)) => {
                break (
                    RunEnd::Failed(status.to_string()),
                    match status.code() {
                        Some(c) => format!("failed (exit {c})"),
                        None => "failed (ended by a signal)".into(),
                    },
                )
            }
            Err(e) => break (RunEnd::Failed(e.to_string()), "failed (lost)".into()),
            Ok(None) if started.elapsed() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                stop_prefix_server(env);
                break (RunEnd::Timeout, "timeout".into());
            }
            Ok(None) => {
                forward(false);
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
    };
    forward(true);
    let body = redact.apply(&String::from_utf8_lossy(
        &std::fs::read(&tmp).unwrap_or_default(),
    ));
    append_run_log(&file, &header, &body, &footer);
    let _ = std::fs::remove_file(&tmp);
    match end {
        RunEnd::Failed(status) => {
            let tail: Vec<&str> = body.lines().rev().take(6).collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            RunEnd::Failed(format!("{status}: {}", tail.join(" / ")))
        }
        other => other,
    }
}

/// The tool step of the base verbs: does the computer have the cabextract that `winetricks` asks
/// for (see `cabextract.rs`).
#[cfg(not(test))]
fn cabextract_step(paths: &Paths) -> Result<(), super::cabextract::ToolFailure> {
    super::cabextract::ensure(paths)
}

/// In tests the step never reaches the network: without a fake it is "unsupported".
#[cfg(test)]
fn cabextract_step(_paths: &Paths) -> Result<(), super::cabextract::ToolFailure> {
    FAKE_CABEXTRACT
        .with(|f| f.borrow().clone())
        .unwrap_or(Err(super::cabextract::ToolFailure::Unsupported))
}

/// Run the verbs of `winetricks` that were not run yet: those of the recipe (an error when they
/// fail) and the base set (recorded: a mark per verb, success or failure, so a failure is not run
/// again at every start). Each is marked when done.
fn apply_winetricks(
    paths: &Paths,
    env: &WineEnv,
    recipe: &Recipe,
    marks: &mut Vec<String>,
    log: &dyn Fn(&str),
) -> Result<BaseOutcome, String> {
    apply_winetricks_within(WINETRICKS_LIMIT, paths, env, recipe, marks, log)
}

fn apply_winetricks_within(
    limit: std::time::Duration,
    paths: &Paths,
    env: &WineEnv,
    recipe: &Recipe,
    marks: &mut Vec<String>,
    log: &dyn Fn(&str),
) -> Result<BaseOutcome, String> {
    let key = engine_key(&env.wine);
    let before = marks.clone();
    let verbs = pending_verbs(recipe, marks);
    let base = pending_base_verbs(recipe, marks, &key);
    let mut outcome = BaseOutcome::default();
    if verbs.is_empty() && base.is_empty() {
        return Ok(outcome);
    }
    let tool = match winetricks_tool(paths, log) {
        Ok(t) => t,
        Err(e) if verbs.is_empty() => {
            log(&format!("winetricks could not be fetched, going on without it: {e}"));
            return Ok(outcome);
        }
        Err(e) => {
            return Err(format!(
                "{} needs {} from winetricks, which could not be fetched ({e}); or install it (brew install winetricks)",
                recipe.name,
                verbs.join(", ")
            ))
        }
    };
    // the tool that `winetricks` unpacks with, once for all the verbs of this pass
    let cabextract = cabextract_step(paths);
    if !verbs.is_empty() {
        // a recipe verb is run anyway (it fails by itself with an error); the reason is in the log
        if let Err(
            super::cabextract::ToolFailure::Download(e)
            | super::cabextract::ToolFailure::Refused(e),
        ) = &cabextract
        {
            append_run_log(
                &winetricks_log(env),
                &format!(
                    "{} {} engine {key} app {}",
                    utc_now(),
                    verbs.join(","),
                    env!("CARGO_PKG_VERSION")
                ),
                &Redact::new(paths).apply(&format!("the helper tool (cabextract) is missing: {e}")),
                "note (the verbs are run anyway)",
            );
        }
        log(&format!("Installing {} (winetricks)", verbs.join(", ")));
        match run_winetricks(paths, env, &tool, &verbs, limit, &key, log) {
            RunEnd::Ok => marks.extend(verbs.iter().map(|v| format!("winetricks:{v}"))),
            RunEnd::Failed(e) => return Err(format!("winetricks failed ({e})")),
            RunEnd::Timeout => {
                return Err(format!(
                    "winetricks took more than {} seconds and was ended",
                    limit.as_secs()
                ))
            }
        }
    }
    if !base.is_empty() {
        if base.iter().any(|v| has_failed_mark(marks, v)) {
            log(LINE_BASE_AGAIN);
        }
        log(LINE_BASE_STEP);
    }
    let mut skipped_said = false;
    for verb in base {
        marks.retain(|m| parse_failed(m).is_none_or(|f| f.verb != verb));
        let refused = match &cabextract {
            Err(super::cabextract::ToolFailure::Download(e)) => Some((
                FailCause::ToolDownload,
                e.as_str(),
                "the helper tool could not be downloaded",
            )),
            Err(super::cabextract::ToolFailure::Refused(e)) => Some((
                FailCause::ToolRefused,
                e.as_str(),
                "the helper tool failed its safety check",
            )),
            _ => None,
        };
        if let Some((cause, detail, words)) = refused {
            if !skipped_said {
                skipped_said = true;
                log(LINE_BASE_SKIPPED);
            }
            let redact = Redact::new(paths);
            append_run_log(
                &winetricks_log(env),
                &format!(
                    "{} {verb} engine {key} app {}",
                    utc_now(),
                    env!("CARGO_PKG_VERSION")
                ),
                &redact.apply(&format!("{words}: {detail}")),
                &format!("not run ({})", cause.code()),
            );
            marks.push(failed_mark(verb, cause, &key));
            outcome.failed.push((verb.to_string(), cause));
            continue;
        }
        log(&format!("Installing {verb} (winetricks)"));
        let cause = match run_winetricks(paths, env, &tool, &[verb], limit, &key, log) {
            RunEnd::Ok => {
                marks.push(format!("winetricks:{verb}"));
                continue;
            }
            RunEnd::Failed(e) => {
                log(&format!(
                    "{verb} was not installed, going on without it: {e}"
                ));
                FailCause::Verb
            }
            RunEnd::Timeout => {
                log(&format!(
                    "{verb} took more than {} seconds and was ended, going on without it",
                    limit.as_secs()
                ));
                FailCause::Timeout
            }
        };
        marks.push(failed_mark(verb, cause, &key));
        outcome.failed.push((verb.to_string(), cause));
    }
    outcome.changed = *marks != before;
    Ok(outcome)
}

/// `engines::locate_or_fetch`; no test fetches an engine.
fn locate_or_fetch_engine(
    paths: &Paths,
    engine: Option<&str>,
    log: &dyn Fn(&str),
) -> Result<PathBuf, String> {
    #[cfg(test)]
    if let Some(why) = NO_RENDERER.with(|n| n.borrow().clone()) {
        return engines::locate(paths, engine).map_err(|e| {
            if engine == Some(engines::SIKARUGIR) {
                why
            } else {
                e
            }
        });
    }
    engines::locate_or_fetch(paths, engine, log)
}

/// What the person reads when DXMT cannot be had (T3 of the screen spec of REN-04), before the
/// reason.
const NO_DXMT: &str = "DXMT could not be set up, and this game does not start without it: ";

/// The Wine of a game, as `prepare_with` finds it: the engine the person chose or the one the
/// renderer needs, fetched when it is not here. Gives the engine's id too.
fn resolve_wine(
    paths: &Paths,
    profile: Option<&PcProfile>,
    log: &dyn Fn(&str),
) -> Result<(Option<String>, PathBuf), String> {
    let renderer = profile.and_then(|p| p.renderer.as_deref());
    let engine_id = engines::engine_for(profile.and_then(|p| p.engine.as_deref()), renderer);
    let no_dxmt = |e: String| format!("{NO_DXMT}{e}");
    // the engine of Sikarugir is there for DXMT
    let for_dxmt = renderer == Some("dxmt") && engine_id.as_deref() == Some(engines::SIKARUGIR);
    let mut wine = locate_or_fetch_engine(paths, engine_id.as_deref(), log).map_err(|e| {
        if for_dxmt {
            no_dxmt(e)
        } else {
            e
        }
    })?;
    if renderer == Some("dxmt") {
        wine = dxmt_engine(paths, &wine, log).map_err(no_dxmt)?;
    }
    Ok((engine_id, wine))
}

/// Try the base verbs of a game that failed again (BASE-RETRY): stop this game's own Wine server,
/// clear the downloaded files of those verbs only, remove their failure marks and run them now.
/// What the game keeps (its files, its saves, the verbs that worked) is not touched. `Ok(false)`
/// when nothing had failed.
pub fn retry_base(paths: &Paths, disc: &Path, log: &dyn Fn(&str)) -> Result<bool, String> {
    if cfg!(windows) {
        return Ok(false);
    }
    let root = paths.native_dir().join("pc").join(game_id(disc));
    let done = root.join("ready");
    let mut ready = Ready::read(&done).ok_or("this game was not set up yet: press Play first")?;
    // only verbs of the base set: nothing else is ever turned into a path
    let failed: Vec<&'static str> = BASE_VERBS
        .iter()
        .copied()
        .filter(|v| has_failed_mark(&ready.marks, v))
        .collect();
    if failed.is_empty() {
        return Ok(false);
    }
    log(LINE_BASE_AGAIN);
    let profile = pc_profile::read(&root);
    let (_, wine) = resolve_wine(paths, profile.as_ref(), log)?;
    let env = WineEnv {
        wine: wine.clone(),
        prefix: root.join("prefix"),
        extra: engines::env_for(paths, &wine),
    };
    stop_prefix_server(&env);
    for verb in &failed {
        let _ = std::fs::remove_dir_all(winetricks_cache(paths).join(verb));
    }
    ready
        .marks
        .retain(|m| parse_failed(m).is_none_or(|f| !failed.contains(&f.verb.as_str())));
    let recipe = ready.recipe().or_else(|| {
        pc_recipes::for_disc(disc)
            .ok()
            .filter(|r| r.id != "generic")
    });
    let chosen = with_profile(recipe, profile.as_ref());
    let recipe = chosen
        .as_ref()
        .or(recipe)
        .unwrap_or_else(|| pc_recipes::by_id("generic"));
    apply_winetricks(paths, &env, recipe, &mut ready.marks, log)?;
    ready.write(&done)?;
    Ok(true)
}

/// The base verbs of a game that failed and why, from what the game remembers.
pub fn base_status(paths: &Paths, disc: &Path) -> vuretro_core::pcprofile::PcBaseStatus {
    use vuretro_core::pcprofile::{BaseFailure, PcBaseStatus};
    let root = paths.native_dir().join("pc").join(game_id(disc));
    let Some(ready) = Ready::read(&root.join("ready")) else {
        return PcBaseStatus::default();
    };
    let mut failed: Vec<BaseFailure> = Vec::new();
    for f in ready.marks.iter().filter_map(|m| parse_failed(m)) {
        if !failed.iter().any(|b| b.verb == f.verb) {
            failed.push(BaseFailure {
                verb: f.verb,
                cause: f.cause.code().into(),
            });
        }
    }
    PcBaseStatus {
        log: !failed.is_empty() && root.join("winetricks.out").is_file(),
        failed,
    }
}

/// The names under which the installer of a disc is looked for, in this order.
const INSTALLER_NAMES: [&str; 6] = [
    "SETUP.EXE",
    "INSTALL.EXE",
    "SETUP/SETUP.EXE",
    "INSTALL/INSTALL.EXE",
    "SETUP/INSTALL.EXE",
    "INSTALL/SETUP.EXE",
];

/// The path that a line of `autorun.inf` opens (`open = "Tools\Setup.exe" /s`), without its
/// arguments, when it looks like an installer.
fn autorun_installer(line: &str) -> Option<&str> {
    let (key, value) = line.split_once('=')?;
    // cut before the search, so that the place of ".exe" is a place in what is returned
    let value = value.trim().trim_start_matches('"');
    let lower = value.to_ascii_lowercase();
    if !key.trim().eq_ignore_ascii_case("open")
        || !(lower.contains("setup") || lower.contains("install"))
    {
        return None;
    }
    let end = lower.find(".exe")? + ".exe".len();
    Some(&value[..end])
}

/// The installer of a disc (a path on the CD drive): the one the recipe names, else the one that
/// `autorun.inf` names if it looks like an installer, else a program with a usual name.
fn find_installer(game: &Path, recipe: &Recipe) -> Option<String> {
    let on_drive = |names: Vec<String>| format!("D:\\{}", names.join("\\"));
    let in_game = |rel: &str| match &recipe.drive_folder {
        // the files are under the folder of the recipe on the drive
        Some(folder) => resolve_ci(game, rel).map(|n| {
            let mut v = vec![folder.clone()];
            v.extend(n);
            v
        }),
        None => resolve_ci(game, rel),
    };
    if let Some(rel) = &recipe.installer {
        let rel = rel.trim_start_matches("D:").trim_start_matches(['\\', '/']);
        return in_game(rel).map(on_drive);
    }
    if let Some(autorun) = resolve_ci(game, "autorun.inf") {
        let text = std::fs::read(game.join(autorun.join("/")))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        for path in text.lines().filter_map(autorun_installer) {
            if let Some(found) = in_game(path) {
                return Some(on_drive(found));
            }
        }
    }
    INSTALLER_NAMES
        .iter()
        .find_map(|name| in_game(name))
        .map(on_drive)
}

/// The programs under a folder with their sizes (to see which ones an installer added). Links to
/// folders are not followed: a `C:` drive can hold links to the person's own folders.
fn programs_under(dir: &Path) -> std::collections::BTreeMap<PathBuf, u64> {
    let mut found = std::collections::BTreeMap::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            let path = e.path();
            let Ok(kind) = e.file_type() else {
                continue;
            };
            if kind.is_dir() {
                // Windows' own folder holds the programs of Windows
                if !(d == dir && e.file_name().eq_ignore_ascii_case("windows")) {
                    todo.push(path);
                }
            } else if path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("exe"))
            {
                found.insert(path, e.metadata().map(|m| m.len()).unwrap_or(0));
            }
        }
    }
    found
}

/// Which program an installer left for the game: of the programs that were not there before,
/// those that are not helpers (uninstallers, installers, redistributables, settings) are
/// kept; the one whose name is like the game's, else the biggest.
fn choose_installed(
    before: &std::collections::BTreeMap<PathBuf, u64>,
    after: &std::collections::BTreeMap<PathBuf, u64>,
    game: &str,
) -> Result<PathBuf, String> {
    rank_installed(before, after, game)?
        .into_iter()
        .next()
        .ok_or_else(|| "no program was found".to_string())
}

/// Whether a program is in a folder where installers keep their own engine (`Common Files`, the
/// icons of Windows Installer): never the game, even as a last resort.
fn in_installer_engine(path: &Path) -> bool {
    path.components().any(|c| {
        let c = c.as_os_str().to_string_lossy().to_ascii_lowercase();
        c == "common files" || c == "installer" || c.starts_with("installshield")
    })
}

/// Whether a program that an installer left is a helper and not the game: an uninstaller, a
/// setup, a redistributable, or the engine of the installer itself (which it puts in `Common
/// Files`, where games do not live).
fn is_helper(path: &Path) -> bool {
    crate::archive::rank::is_helper(&path.to_string_lossy())
}

/// REQ-WIZA-70: a folder that is said to be an installed game holds no program of a game.
const NO_PROGRAM_IN_FOLDER: &str = "No game program (.exe) was found in this folder, so there is nothing to add. Choose the folder that holds the game's own .exe, or the game's installer.";
/// REQ-WIZA-71: the same, found only after the copy.
const NO_PROGRAM_AFTER_COPY: &str =
    "The folder was copied, but no game program was found in it. Nothing was added.";

/// Whether a program can be ruled out as the game by its path below the folder: a folder with
/// nothing else is refused (`archive::rank`, the one place of the rule).
fn surely_no_game(rel: &Path) -> bool {
    crate::archive::rank::surely_no_game(&rel.to_string_lossy())
}

/// Whether a folder holds, at any depth, a program that can be the game. Only the names below
/// `folder` count, not where it is. It sees what `copy_tree` takes: links to folders are
/// followed, but for those that a copy to `to` leaves out. When none is found and a folder could not be read, the
/// error is the answer: the program may be there.
fn has_game_program(folder: &Path, to: &Path) -> Result<bool, String> {
    struct Look<'a> {
        top: &'a Path,
        above: Vec<RealFolder>,
        failed: Option<String>,
    }
    impl Look<'_> {
        fn failed(&mut self, path: &Path, e: std::io::Error) -> bool {
            self.failed
                .get_or_insert_with(|| format!("cannot open {}: {e}", path.display()));
            false
        }
        fn at(&mut self, dir: &Path) -> bool {
            let real = RealFolder::of(dir);
            if self.above.iter().any(|f| f.same(&real)) {
                return false;
            }
            let entries = match std::fs::read_dir(dir) {
                Ok(entries) => entries,
                Err(e) => return self.failed(dir, e),
            };
            self.above.push(real);
            let found = entries.flatten().any(|e| {
                let path = e.path();
                match std::fs::metadata(&path) {
                    Ok(m) if m.is_dir() => self.at(&path),
                    Ok(_) => {
                        path.extension()
                            .is_some_and(|x| x.eq_ignore_ascii_case("exe"))
                            && path
                                .strip_prefix(self.top)
                                .is_ok_and(|rel| !surely_no_game(rel))
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                        self.failed(&path, e)
                    }
                    // a link to nothing holds no program
                    Err(_) => false,
                }
            });
            self.above.pop();
            found
        }
    }
    let mut look = Look {
        top: folder,
        above: keep_out(folder, to),
        failed: None,
    };
    let found = look.at(folder);
    match look.failed {
        Some(e) if !found => Err(e),
        _ => Ok(found),
    }
}

/// The chosen folder holds the app's data: the whole of it would be copied into itself.
const HOLDS_OWN_FILES: &str = "This folder also holds vuretro’s own files, so it cannot be added as a game. Put the game in a folder of its own, then choose its program there.";

/// REQ-WIZA-70 and 72: what the person calls an installed game must hold a game program, and a
/// Windows Installer package is never one.
fn check_installed_game(paths: &Paths, file: &Path) -> Result<(), String> {
    let folder = file.parent().ok_or("the file has no folder")?;
    let msi = file
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("msi"));
    if msi {
        return Err(NO_PROGRAM_IN_FOLDER.into());
    }
    // before the folder is looked through: it may be the whole home folder
    let games = paths.native_dir().join("pc");
    if [paths.data_dir(), games.as_path()]
        .iter()
        .any(|own| holds(folder, own))
    {
        return Err(HOLDS_OWN_FILES.into());
    }
    if !has_game_program(folder, &games)? {
        return Err(NO_PROGRAM_IN_FOLDER.into());
    }
    Ok(())
}

/// Every program the installer left, the likeliest game first: those whose names are like the
/// game's, then the other programs that are not helpers, then the helpers; the biggest first in
/// each group.
fn rank_installed(
    before: &std::collections::BTreeMap<PathBuf, u64>,
    after: &std::collections::BTreeMap<PathBuf, u64>,
    game: &str,
) -> Result<Vec<PathBuf>, String> {
    use crate::archive::rank::{rank_programs, Program};
    let new: Vec<Program> = after
        .iter()
        .filter(|(p, _)| !before.contains_key(*p) && !in_installer_engine(p))
        .map(|(p, n)| Program {
            rel: p.to_string_lossy().into_owned(),
            size: *n,
        })
        .collect();
    if new.is_empty() {
        return Err("the installer did not leave any program: was it finished?".into());
    }
    // one rule for what an installer left and what an archive held (`archive::rank`)
    Ok(rank_programs(&new, game)
        .into_iter()
        .map(|r| PathBuf::from(r.rel))
        .collect())
}

/// The Windows path (`C:\...`) of a file in the `C:` drive of a game.
fn windows_path(drive_c: &Path, file: &Path) -> Result<String, String> {
    let rel = file.strip_prefix(drive_c).map_err(|e| e.to_string())?;
    Ok(format!(
        "C:\\{}",
        rel.components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\\")
    ))
}

/// Run the installer of the disc of a game under Wine (the user follows it in its window), and
/// make the program that it leaves the one that Play starts. Gives the name of that program.
pub fn run_installer(
    paths: &Paths,
    disc: &Path,
    icon: Option<&[u8]>,
    log: &dyn Fn(&str),
) -> Result<String, String> {
    if cfg!(windows) {
        return Err("On Windows run the installer from the mounted disc yourself".into());
    }
    let wine = locate_wine(paths).ok_or("Wine is not on this computer")?;
    let root = paths.native_dir().join("pc").join(game_id(disc));
    let recipe = if is_archive(disc) {
        pc_recipes::for_disc(&unpack_into_game(disc, &root, log)?)?
    } else {
        pc_recipes::for_disc(disc)?
    };
    let (game, prefix) = (root.join("game"), root.join("prefix"));
    let env = WineEnv {
        wine: wine.clone(),
        prefix: prefix.clone(),
        extra: engines::env_for(paths, &wine),
    };
    build_environment(paths, &env, recipe, disc, &root, log)?;
    let installer = find_installer(&game, recipe).ok_or("this disc has no installer to run")?;
    let drive_c = prefix.join("drive_c");
    let before = programs_under(&drive_c);

    log("Running the installer of the disc: follow it in the window that opens");
    let status = Command::new(&wine)
        .args([
            "explorer".to_string(),
            "/desktop=Installer,800x600".to_string(),
            pc_recipes::on_cd_drive(&installer),
        ])
        .current_dir(&game)
        .env("WINEPREFIX", &prefix)
        .env("WINEDLLOVERRIDES", "mscoree,mshtml=")
        .env("WINEDEBUG", wine_debug("-all"))
        .status()
        .map_err(|e| format!("cannot start Wine: {e}"))?;
    log(&format!("The installer ended ({status})"));
    // an installer may start the program that does the work and end: wait for all of it
    wait_for_wine(&env, &before, log);

    let installed = choose_installed(&before, &programs_under(&drive_c), &game_id(disc))?;
    let program = windows_path(&drive_c, &installed)?;
    log(&format!("The game is {program}"));
    if let Some(folder) = installed.parent() {
        // the window frame is the library that sits beside the program
        add_window_frame(paths, folder, "800x600", log);
    }
    super::pc_art::cache_icon(paths, disc, &installed, log);
    patch_program(&installed, recipe, icon, true, log);
    let mut ready = Ready {
        program,
        size: "800x600".into(),
        mode: "framed".into(),
        marks: vec!["installed".into()],
    };
    if recipe.id != "generic" {
        ready.set_recipe(recipe);
    }
    ready.write(&root.join("ready"))?;
    Ok(installed
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default())
}

/// The program of Wine (with its arguments) for a tool to look into the Windows of a game:
/// `registry` (the registry editor), `config` (Wine's configuration), `console` (a command prompt
/// in a window of its own) and `tasks` (the task manager).
fn tool_args(tool: &str) -> Option<&'static [&'static str]> {
    Some(match tool {
        "registry" => &["regedit"],
        "config" => &["winecfg"],
        "console" => &["start", "cmd"],
        "tasks" => &["taskmgr"],
        _ => return None,
    })
}

/// Open a tool of Wine in the Windows of a game that was set up already, to look into it or to
/// change it (see [`tool_args`]). It opens in a window of its own and is left running: this does
/// not wait for it.
pub fn run_tool(paths: &Paths, disc: &Path, tool: &str) -> Result<(), String> {
    let args = tool_args(tool).ok_or_else(|| format!("\"{tool}\" is not a tool of Wine"))?;
    if cfg!(windows) {
        return Err("On Windows use the tools of Windows itself".into());
    }
    let root = paths.native_dir().join("pc").join(game_id(disc));
    let profile = pc_profile::read(&root);
    let wine = engines::locate(paths, profile.as_ref().and_then(|p| p.engine.as_deref()))?;
    let prefix = root.join("prefix");
    if !prefix.join("system.reg").is_file() {
        return Err("This game has no Windows of its own yet: press Play once".into());
    }
    let mut child = Command::new(&wine)
        .envs(engines::env_for(paths, &wine))
        .args(args)
        .current_dir(&prefix)
        .env("WINEPREFIX", &prefix)
        .env("WINEDLLOVERRIDES", "mscoree,mshtml=")
        .env("WINEDEBUG", "-all")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start Wine: {e}"))?;
    // the process is reaped when the tool is closed
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// A folder that shows what is in the Windows of a game, when it is there: `c-drive` (its `C:`),
/// `game` (the files of the game) or `data` (the folder that holds everything of it).
pub fn tool_folder(paths: &Paths, disc: &Path, which: &str) -> Option<PathBuf> {
    let root = paths.native_dir().join("pc").join(game_id(disc));
    let folder = match which {
        "c-drive" => root.join("prefix").join("drive_c"),
        // `drive:r` is the drive `R:` of its Wine, when it leads to a folder
        d if d.strip_prefix("drive:").is_some_and(is_drive_letter) => {
            let letter = d["drive:".len()..].to_ascii_lowercase();
            root.join("prefix")
                .join("dosdevices")
                .join(format!("{letter}:"))
        }
        // a game from an installer has no `game` folder: its files are where it was installed
        "game" => {
            let own = root.join("game");
            if own.is_dir() {
                own
            } else {
                let ready = Ready::read(&root.join("ready"))?;
                program_folder(&root, &ready.program)?
            }
        }
        "data" => root,
        _ => return None,
    };
    folder.is_dir().then_some(folder)
}

fn is_drive_letter(s: &str) -> bool {
    s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic()
}

/// The drives of the Windows of a game besides `C:` that lead to a folder (its CD drive, an
/// installer disc...), as lower-case letters in order.
pub fn pc_drives(paths: &Paths, disc: &Path) -> Vec<String> {
    let dir = paths
        .native_dir()
        .join("pc")
        .join(game_id(disc))
        .join("prefix")
        .join("dosdevices");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut letters: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            let letter = name.strip_suffix(':')?;
            (is_drive_letter(letter) && letter != "c" && e.path().is_dir())
                .then(|| letter.to_string())
        })
        .collect();
    letters.sort();
    letters
}

/// The programs of the Windows that Wine brings itself, which are not the game.
const WINE_FOLDERS: [&str; 4] = [
    "internet explorer",
    "windows nt",
    "windows media player",
    "common files",
];

/// The programs that can be started for a game: those in its Windows (`C:`) and, for a game that
/// runs from files of a disc, those in its files (`D:`). The likeliest first: not helpers, the
/// biggest first.
pub fn list_programs(paths: &Paths, disc: &Path) -> Vec<PcProgram> {
    let root = game_root(paths, disc);
    let drive_c = root.join("prefix").join("drive_c");
    let mut found: Vec<PcProgram> = programs_under(&drive_c)
        .into_iter()
        .filter(|(p, _)| !is_wine_own(p, &drive_c))
        .filter_map(|(p, size)| {
            Some(PcProgram {
                path: windows_path(&drive_c, &p).ok()?,
                size,
                helper: is_helper(&p),
            })
        })
        .collect();
    let game = root.join("game");
    let folder = Ready::read(&root.join("ready"))
        .and_then(|r| r.recipe())
        .and_then(|r| r.drive_folder.clone());
    for (p, size) in programs_under(&game) {
        if let Some(path) = cd_path(&game, folder.as_deref(), &p) {
            found.push(PcProgram {
                path,
                size,
                helper: is_helper(&p),
            });
        }
    }
    found.sort_by(|a, b| {
        a.helper
            .cmp(&b.helper)
            .then(b.size.cmp(&a.size))
            .then(a.path.cmp(&b.path))
    });
    found
}

/// Whether a program under `drive_c` is one of those that Wine brings itself (Internet Explorer,
/// WordPad...), in the folders of Program Files.
fn is_wine_own(path: &Path, drive_c: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(drive_c) else {
        return false;
    };
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    // `Program Files\Internet Explorer\iexplore.exe`, `Program Files (x86)\Windows NT\...`
    parts.len() >= 2
        && parts[0].starts_with("program files")
        && WINE_FOLDERS.contains(&parts[1].as_str())
}

/// The path on the CD drive of a file of a game that runs from files of a disc.
fn cd_path(game: &Path, drive_folder: Option<&str>, file: &Path) -> Option<String> {
    let rel = file.strip_prefix(game).ok()?;
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let mut all: Vec<&str> = Vec::new();
    if let Some(folder) = drive_folder {
        all.push(folder);
    }
    all.extend(parts.iter().map(String::as_str));
    Some(format!("D:\\{}", all.join("\\")))
}

/// The Windows path of a file of a game that the person picked: a file in its Windows (`C:`) or,
/// for a game that runs from files of a disc, in those files (`D:`).
pub fn program_from_file(paths: &Paths, disc: &Path, file: &Path) -> Result<String, String> {
    let root = game_root(paths, disc);
    let file = file
        .canonicalize()
        .map_err(|e| format!("cannot open {}: {e}", file.display()))?;
    let drive_c = root.join("prefix").join("drive_c");
    if let Ok(drive_c) = drive_c.canonicalize() {
        if file.starts_with(&drive_c) {
            return windows_path(&drive_c, &file);
        }
    }
    let game = root.join("game");
    if let Ok(game) = game.canonicalize() {
        let folder = Ready::read(&root.join("ready"))
            .and_then(|r| r.recipe())
            .and_then(|r| r.drive_folder.clone());
        if let Some(path) = cd_path(&game, folder.as_deref(), &file) {
            return Ok(path);
        }
    }
    Err("Choose a program that is inside the game's folders".into())
}

/// The name of a game as a file name and a folder: letters, digits, spaces and a few marks.
pub fn entry_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " -_.!()&'".contains(c) {
                c
            } else {
                ' '
            }
        })
        .collect();
    // a word of only dots is not a name (and `..` must not be one)
    let words: Vec<&str> = cleaned
        .split_whitespace()
        .filter(|w| !w.chars().all(|c| c == '.'))
        .collect();
    words
        .join(" ")
        .trim_matches('.')
        .chars()
        .take(80)
        .collect::<String>()
        .trim()
        .to_string()
}

/// A name for a game from the name of its installer: `Game_Setup.exe` → `Game Setup`.
fn name_of_installer(file: &Path) -> String {
    let stem = file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    // `setup.exe` says nothing about the game: the folder it is in (the name of the disc) does
    let generic = ["setup", "install", "installer", "autorun", "launcher"];
    let named = if generic.contains(&stem.to_ascii_lowercase().as_str()) {
        file.parent()
            .and_then(|d| d.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !entry_name(&n.replace(['_', '.'], " ")).is_empty())
            .unwrap_or(stem)
    } else {
        stem
    };
    entry_name(&named.replace(['_', '.'], " "))
}

/// A name for a game that no game of the library has: `name`, or `name 2`, `name 3`... A game has
/// a name when its file is in `entry_dir` or its folder is in the data of the app.
pub fn unique_name(paths: &Paths, entry_dir: &Path, name: &str) -> String {
    let taken = |n: &str| {
        let entry = entry_dir.join(format!("{n}.pcgame"));
        entry.exists() || game_root(paths, &entry).exists()
    };
    if !taken(name) {
        return name.to_string();
    }
    (2..)
        .map(|i| format!("{name} {i}"))
        .find(|n| !taken(n))
        .unwrap_or_else(|| name.to_string())
}

/// Whether a file is a disc image that holds the installer of a game.
fn is_iso(file: &Path) -> bool {
    file.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("iso"))
}

/// The installer inside a disc image (a path in it, names separated by `/`): the one `autorun.inf`
/// names if it looks like an installer, else a program with a usual name.
fn installer_in_iso(iso: &Iso) -> Option<String> {
    if let Ok(autorun) = iso.read("autorun.inf") {
        let text = String::from_utf8_lossy(&autorun).into_owned();
        for path in text.lines().filter_map(autorun_installer) {
            let path = path.replace('\\', "/");
            let path = path.trim_start_matches('/');
            if iso.find(path).is_ok_and(|e| !e.folder) {
                return Some(path.to_string());
            }
        }
    }
    INSTALLER_NAMES
        .iter()
        .find(|name| iso.find(name).is_ok_and(|e| !e.folder))
        .map(|name| name.to_string())
}

/// Look at an installer file without running it.
pub fn inspect_installer(file: &Path) -> Result<PcInstallerInfo, String> {
    let meta =
        std::fs::metadata(file).map_err(|e| format!("cannot open {}: {e}", file.display()))?;
    if !meta.is_file() {
        return Err(format!("{} is not a file", file.display()));
    }
    if is_iso(file) {
        // the installer is looked for inside the image; only its start is read to know its kind
        let iso = Iso::open(file)?;
        let inner = installer_in_iso(&iso).ok_or("there is no installer in this disc image")?;
        let head = iso.read_head(&inner, 16 << 20)?;
        let kind = installer_kind::detect_bytes(&head, &inner);
        return Ok(PcInstallerInfo {
            file: file.to_string_lossy().into_owned(),
            name: name_of_installer(file),
            kind: kind.id().into(),
            silent: kind.silent_args().is_some(),
            size: meta.len(),
            // a disc image holds an installer
            preinstalled: false,
        });
    }
    let kind = installer_kind::detect(file)?;
    Ok(PcInstallerInfo {
        file: file.to_string_lossy().into_owned(),
        name: name_of_installer(file),
        kind: kind.id().into(),
        silent: kind.silent_args().is_some(),
        size: meta.len(),
        preinstalled: kind == Kind::Unknown && is_preinstalled(file),
    })
}

/// Make the Windows of a game unable to see the files of the person: no `Z:` (Wine's way to the
/// whole computer), and the folders of the user (Desktop, Documents...), which Wine links to the
/// folders of the person, made real and empty. It is not a sandbox: a program can still do what
/// the person can do through Wine's own ways in. It only removes the doors that are open by
/// default.
pub(super) fn sandbox_prefix(prefix: &Path) -> Result<(), String> {
    let z = prefix.join("dosdevices").join("z:");
    if z.symlink_metadata().is_ok() {
        std::fs::remove_file(&z).map_err(|e| e.to_string())?;
    }
    let Ok(users) = std::fs::read_dir(prefix.join("drive_c").join("users")) else {
        return Ok(());
    };
    for user in users.flatten() {
        let Ok(items) = std::fs::read_dir(user.path()) else {
            continue;
        };
        for item in items.flatten() {
            let path = item.path();
            if item.file_type().is_ok_and(|t| t.is_symlink()) {
                std::fs::remove_file(&path).map_err(|e| e.to_string())?;
                std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

/// End the installer that runs for the game named `name`: the processes of its Windows are
/// ended, and the install then fails and takes back what it made.
pub fn cancel_install(paths: &Paths, name: &str) {
    let id = game_id(Path::new(&format!("{}.pcgame", entry_name(name))));
    let root = paths.native_dir().join("pc").join(id);
    let Some(wine) = install_mark::wine_of(&root) else {
        return;
    };
    let extra = engines::env_for(paths, &wine);
    if let Some(mut server) = wineserver_command(&wine, &root.join("prefix"), &extra) {
        let _ = server.arg("-k").status();
    }
}

/// Delete what a Windows game keeps: its Windows, its files and its marks (the folder named after
/// its entry in the library), however it came (installed, a disc image, an archive). A game that
/// has no folder is not an error.
pub fn remove_installed(paths: &Paths, entry: &Path) -> Result<(), String> {
    let root = paths.native_dir().join("pc").join(game_id(entry));
    match std::fs::remove_dir_all(&root) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("cannot delete {}: {e}", root.display())),
    }
}

/// Install a Windows game from its installer (`file`) into a Windows of its own, set it up as
/// `profile` says (and as the program says where the profile leaves it to the app), and put the
/// file that stands for it in `entry_dir`. A failure takes back everything that was made.
pub fn install_game(
    paths: &Paths,
    file: &Path,
    profile: &PcProfile,
    entry_dir: &Path,
    log: &dyn Fn(&str),
) -> Result<PcInstalled, String> {
    install_game_with(paths, Start::File(file), profile, entry_dir, log)
}

/// Where an install starts from: a file the person chose, or a game folder out of an unpacked
/// archive that is moved in.
enum Start<'a> {
    File(&'a Path),
    Archived {
        root: &'a Path,
        program: &'a Path,
        /// What the profile remembers as the installer: the archive.
        shown: &'a Path,
        vols: &'a dyn crate::archive::staging::Volumes,
    },
}

fn install_game_with(
    paths: &Paths,
    start: Start,
    profile: &PcProfile,
    entry_dir: &Path,
    log: &dyn Fn(&str),
) -> Result<PcInstalled, String> {
    // what the person was told is kept for the log of a failure
    let lines = std::cell::RefCell::new(Vec::<String>::new());
    let tee = |m: &str| {
        lines.borrow_mut().push(m.to_string());
        log(m);
    };
    install_game_logged(paths, start, profile, entry_dir, &tee, &lines)
}

/// Why an install does not start when its folder is there already (REQ-LO-16).
fn folder_taken(paths: &Paths, root: &Path, name: &str, id: &str) -> String {
    let unfinished = matches!(
        install_mark::state(root),
        install_mark::State::Unfinished(_)
    );
    // Disk space is named only when it lists the folder
    if unfinished && !super::storage::is_kept(root) && surely_unused(paths, id) {
        return format!(
            "An earlier install of \"{name}\" did not finish. Choose another name, or clean it in Settings > Data > Disk space if it is listed there."
        );
    }
    format!(
        "The folder of an earlier game named \"{name}\" is still there and may hold its saves: native/pc/{id} in the data folder. Choose another name"
    )
}

/// Make the folder of a game that is installed now, with the mark that is held until the install
/// ends. Without the mark there is no install (REQ-LO-19): only the empty folder is taken back.
fn begin_install(
    paths: &Paths,
    root: &Path,
    name: &str,
    id: &str,
    wine: &Path,
) -> Result<install_mark::Held, String> {
    use std::io::ErrorKind;
    let refuse = |e: std::io::Error| {
        let reason = match e.kind() {
            ErrorKind::StorageFull => "the disk is full".to_string(),
            ErrorKind::PermissionDenied => "access was refused".to_string(),
            _ => e.to_string(),
        };
        format!("The install did not start: Vuretro cannot write to its data folder ({reason}).")
    };
    if let Some(pc) = root.parent() {
        std::fs::create_dir_all(pc).map_err(refuse)?;
    }
    match std::fs::create_dir(root) {
        Ok(()) => {}
        // made since the first look, while an engine was fetched
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            return Err(folder_taken(paths, root, name, id))
        }
        Err(e) => return Err(refuse(e)),
    }
    install_mark::hold(root, wine).map_err(|e| {
        let _ = std::fs::remove_dir(root);
        refuse(e)
    })
}

fn install_game_logged(
    paths: &Paths,
    start: Start,
    profile: &PcProfile,
    entry_dir: &Path,
    log: &dyn Fn(&str),
    lines: &std::cell::RefCell<Vec<String>>,
) -> Result<PcInstalled, String> {
    if cfg!(windows) {
        return Err("On Windows run the installer yourself".into());
    }
    profile.validate()?;
    let info = match &start {
        Start::File(file) => inspect_installer(file)?,
        Start::Archived { program, shown, .. } => PcInstallerInfo {
            file: shown.to_string_lossy().into_owned(),
            name: profile.name.clone(),
            kind: Kind::Unknown.id().into(),
            silent: false,
            size: std::fs::metadata(program).map(|m| m.len()).unwrap_or(0),
            preinstalled: true,
        },
    };
    let name = entry_name(if profile.name.trim().is_empty() {
        &info.name
    } else {
        &profile.name
    });
    if name.is_empty() {
        return Err("The game needs a name".into());
    }
    let entry = entry_dir.join(format!("{name}.pcgame"));
    let id = game_id(&entry);
    let root = paths.native_dir().join("pc").join(&id);
    if entry.exists() {
        return Err(format!(
            "A game named \"{name}\" is there already: choose another name"
        ));
    }
    if root.exists() {
        return Err(folder_taken(paths, &root, &name, &id));
    }
    // the person's word, else the guess of the app (a disc image holds an installer)
    let copied = match &start {
        Start::File(file) => !is_iso(file) && profile.preinstalled.unwrap_or(info.preinstalled),
        Start::Archived { .. } => false,
    };
    if let (true, Start::File(file)) = (copied, &start) {
        // before an engine is fetched and before anything is made
        check_installed_game(paths, file)?;
    }
    // said first, so that the person and the log of a failure know which engine was asked for
    log(&engines::describe(profile.engine.as_deref()));
    let wine = engines::locate_or_fetch(paths, profile.engine.as_deref(), log)?;
    let mark = begin_install(paths, &root, &name, &id, &wine)?;
    // a disc image is unpacked beside the game's folder for the installer to read; the image
    // stays what the profile remembers
    let staging = root.with_file_name(format!(".iso-{id}"));
    let result = (|| {
        let (source, shown): (PlaceSource, &Path) = match &start {
            Start::File(file) => {
                let installer = if is_iso(file) {
                    let iso = Iso::open(file)?;
                    let inner =
                        installer_in_iso(&iso).ok_or("there is no installer in this disc image")?;
                    log("Unpacking the disc image");
                    let _ = std::fs::remove_dir_all(&staging);
                    copy_root(file, "", &staging, log)?;
                    super::pc_recipes::find_ci(&staging, &inner)
                        .ok_or("the installer is not in the unpacked disc")?
                } else {
                    file.to_path_buf()
                };
                let source = if copied {
                    PlaceSource::Folder {
                        root: installer
                            .parent()
                            .ok_or("the installer has no folder")?
                            .to_path_buf(),
                        program: installer,
                        mode: Place::Copy,
                    }
                } else {
                    PlaceSource::Installer { file: installer }
                };
                (source, *file)
            }
            Start::Archived {
                root,
                program,
                shown,
                vols,
            } => (
                PlaceSource::Folder {
                    root: root.to_path_buf(),
                    program: program.to_path_buf(),
                    mode: Place::Move(*vols),
                },
                *shown,
            ),
        };
        install_into(
            paths, &source, shown, &info, &name, &entry, &id, &root, &wine, profile, log,
        )
    })();
    let _ = std::fs::remove_dir_all(&staging);
    if let Err(e) = &result {
        // what the installer and Wine said is kept before the folder that holds it goes
        let kept = save_failure_log(paths, &id, &name, &root, &lines.borrow(), e);
        // nothing is left of a game that did not install; what cannot be deleted keeps its mark, and
        // can be cleaned in Disk space
        let _ = mark.remove_folder();
        let _ = std::fs::remove_file(&entry);
        // the error is returned as it is (other code knows its words): the log is told apart
        if let Some(kept) = kept {
            log(&format!("The log of this failure is in {}", kept.display()));
        }
    } else {
        mark.finish();
    }
    result
}

/// The end of a log file, at most this many bytes.
const LOG_TAIL_BYTES: usize = 200_000;

fn tail_of(file: &Path) -> String {
    let bytes = std::fs::read(file).unwrap_or_default();
    let from = bytes.len().saturating_sub(LOG_TAIL_BYTES);
    String::from_utf8_lossy(&bytes[from..]).into_owned()
}

/// Write the log of an install that failed to `logs/install-<id>-<time>.log`: the error, what
/// the person was told, and what Wine and the installer said. `None` when it cannot be written.
fn save_failure_log(
    paths: &Paths,
    id: &str,
    name: &str,
    root: &Path,
    lines: &[String],
    error: &str,
) -> Option<PathBuf> {
    let dir = paths.logs_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let file = dir.join(format!("install-{id}-{secs}.log"));
    // the step that makes the Windows to copy (once per engine) logs beside the templates
    let template_log = paths
        .native_dir()
        .join("templates")
        .join("wine-command.log");
    let text = format!(
        "Install of \"{name}\" failed\n\nError: {error}\n\n== Progress ==\n{}\n\n== wine-command.log ==\n{}\n\n== templates/wine-command.log (the Windows made for the engine) ==\n{}\n\n== wine-installer.log ==\n{}\n",
        lines.join("\n"),
        tail_of(&root.join("wine-command.log")),
        tail_of(&template_log),
        tail_of(&root.join("wine-installer.log")),
    );
    std::fs::write(&file, text).ok()?;
    Some(file)
}

/// How a folder of files is put into the Windows of a game.
pub(crate) enum Place<'a> {
    /// The person's own folder stays: it is copied.
    Copy,
    /// An unpacked archive: its folder is renamed into place (never copied).
    Move(&'a dyn crate::archive::staging::Volumes),
}

/// Where the files of a new game come from.
pub(crate) enum PlaceSource<'a> {
    /// An installer (or the installer of a disc) that is run.
    Installer { file: PathBuf },
    /// A game that is installed already: its folder, and the program that plays.
    Folder {
        root: PathBuf,
        program: PathBuf,
        mode: Place<'a>,
    },
}

/// The marks a new game starts with (REQ-WIZA-58): `nobase` only for a game that an installer
/// installed, because the installer brought its own libraries; a game that came installed gets
/// the base runtimes.
fn base_marks(source: &PlaceSource) -> Vec<String> {
    match source {
        PlaceSource::Installer { .. } => vec!["installed".into(), "nobase".into()],
        PlaceSource::Folder { .. } => vec!["installed".into()],
    }
}

#[cfg(test)]
thread_local! {
    /// What the tests give as the tool step of cabextract (`None`: the real one).
    static FAKE_CABEXTRACT: std::cell::RefCell<Option<Result<(), super::cabextract::ToolFailure>>> =
        const { std::cell::RefCell::new(None) };
    /// What the tests give as the `winetricks` of this computer (`Err`: it cannot be had).
    static FAKE_WINETRICKS: std::cell::RefCell<Option<Result<PathBuf, String>>> =
        const { std::cell::RefCell::new(None) };
    /// Why a renderer that is not on the disk cannot be had: no test fetches one, but for the one
    /// that says so (`None`).
    static NO_RENDERER: std::cell::RefCell<Option<String>> =
        std::cell::RefCell::new(Some("no network".into()));
}

/// Is there a game of this name in the library (its entry, or the folder it keeps)?
pub(super) fn name_taken(paths: &Paths, entry_dir: &Path, name: &str) -> bool {
    let entry = entry_dir.join(format!("{}.pcgame", entry_name(name)));
    entry.exists() || game_root(paths, &entry).exists()
}

/// Where the game of this name would keep its folder.
pub(super) fn game_folder(paths: &Paths, entry_dir: &Path, name: &str) -> PathBuf {
    game_root(
        paths,
        &entry_dir.join(format!("{}.pcgame", entry_name(name))),
    )
}

/// Whether a staged file has the signature of an installer (what `inspect_installer` would call
/// a kind); the file is read, never run.
pub(super) fn looks_like_installer(file: &Path) -> bool {
    installer_kind::detect(file).is_ok_and(|k| k != Kind::Unknown)
}

/// WIZ-ARCHIVE: install what the unpacked archive of `job` holds (the outcome the person was
/// shown; `pick` is its `rel`): the installer or the disc image through `install_game`, a game
/// that came installed by moving its folder in. The staging is removed when this ends, whatever
/// the result.
pub(crate) fn install_from_job(
    paths: &Paths,
    job: &crate::archive::job::Job,
    pick: &str,
    profile: &PcProfile,
    entry_dir: &Path,
    vols: &dyn crate::archive::staging::Volumes,
    log: &dyn Fn(&str),
) -> Result<PcInstalled, vuretro_core::pcprofile::PcInstallError> {
    let result = install_job_files(paths, job, pick, profile, entry_dir, vols, log);
    job.discard();
    result
}

fn install_job_files(
    paths: &Paths,
    job: &crate::archive::job::Job,
    pick: &str,
    profile: &PcProfile,
    entry_dir: &Path,
    vols: &dyn crate::archive::staging::Volumes,
    log: &dyn Fn(&str),
) -> Result<PcInstalled, vuretro_core::pcprofile::PcInstallError> {
    use crate::archive::job::Found;
    let mut profile = profile.clone();
    if profile.name.trim().is_empty() {
        profile.name = job.name.clone();
    }
    // `pick` is compared with what was found, never used as a path
    let not_found = || "this is not what was found in the archive: choose the file again";
    let content = job.content();
    match &job.found {
        Found::Installer { rel } | Found::Disc { rel } => {
            if pick != rel {
                return Err(not_found().into());
            }
            Ok(install_game(
                paths,
                &content.join(rel),
                &profile,
                entry_dir,
                log,
            )?)
        }
        Found::Game {
            root_rel,
            program_rel,
            prune,
        } => {
            if pick != program_rel {
                return Err(not_found().into());
            }
            crate::archive::job::prune_ignored(&content, prune).map_err(|e| e.to_string())?;
            let root = if root_rel.is_empty() {
                content.clone()
            } else {
                content.join(root_rel)
            };
            let program = content.join(program_rel);
            Ok(install_game_with(
                paths,
                Start::Archived {
                    root: &root,
                    program: &program,
                    shown: &job.archive,
                    vols,
                },
                &profile,
                entry_dir,
                log,
            )?)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn install_into(
    paths: &Paths,
    source: &PlaceSource,
    shown: &Path,
    info: &PcInstallerInfo,
    name: &str,
    entry: &Path,
    id: &str,
    root: &Path,
    wine: &Path,
    profile: &PcProfile,
    log: &dyn Fn(&str),
) -> Result<PcInstalled, String> {
    let prefix = root.join("prefix");
    let drive_c = prefix.join("drive_c");
    let env = WineEnv {
        wine: wine.to_path_buf(),
        prefix: prefix.clone(),
        extra: engines::env_for(paths, wine),
    };
    make_prefix(paths, &env, log)?;
    if !profile.host_access {
        sandbox_prefix(&prefix)?;
    }
    // the version of Windows is told before the installer runs: an old installer looks at it
    let mut marks: Vec<String> = base_marks(source);
    apply_windows_version(&env, profile.windows.as_deref(), &mut marks, log);
    let _quiet_regsvr = QuietRegsvr::new(&drive_c);
    // the folder of the installer is a drive of its own: the installer finds its files beside it
    // (a folder that is moved in has none: its files are about to leave where they are)
    let source_dir: Option<&Path> = match source {
        PlaceSource::Installer { file } => {
            Some(file.parent().ok_or("the installer has no folder")?)
        }
        PlaceSource::Folder {
            root,
            mode: Place::Copy,
            ..
        } => Some(root.as_path()),
        PlaceSource::Folder {
            mode: Place::Move(_),
            ..
        } => None,
    };
    let dosdevices = prefix.join("dosdevices");
    if let Some(dir) = source_dir {
        std::fs::create_dir_all(&dosdevices).map_err(|e| e.to_string())?;
        engines::link_dir(dir, &dosdevices.join("i:"))?;
    }
    let file: &Path = match source {
        PlaceSource::Installer { file } => file,
        PlaceSource::Folder { program, .. } => program,
    };
    let on_i = format!(
        "I:\\{}",
        file.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    );
    let kind = match info.kind.as_str() {
        "setupfactory" => Kind::SetupFactory,
        "installshield" => Kind::InstallShield,
        "inno" => Kind::Inno,
        "nsis" => Kind::Nsis,
        "msi" => Kind::Msi,
        _ => Kind::Unknown,
    };

    let before = programs_under(&drive_c);
    let mut after = before.clone();
    let preinstalled = matches!(source, PlaceSource::Folder { .. });
    // the program of an unpacked archive that was already decided: it plays first
    let mut decided: Option<PathBuf> = None;
    // a game that is there already (no installer): its folder is put into the game's Windows
    if let PlaceSource::Folder {
        root: from,
        program,
        mode,
    } = source
    {
        let folder: String = name
            .chars()
            .map(|c| if "/\\:*?\"<>|".contains(c) { '-' } else { c })
            .collect();
        let dest = drive_c.join("Program Files (x86)").join(folder.trim());
        match mode {
            Place::Copy => {
                log("This game needs no installer: copying its folder");
                let mut count = 0;
                copy_tree(from, &dest, &mut count, log)?;
            }
            Place::Move(vols) => {
                log("Moving the game's files into place");
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                // a rename and nothing else: another disk is an error, never a silent copy
                crate::archive::staging::move_dir(*vols, from, &dest).map_err(|e| e.to_string())?;
                if let Ok(rel) = program.strip_prefix(from) {
                    decided = Some(dest.join(rel));
                }
            }
        }
        after = programs_under(&drive_c);
        // no installer was run: what is missing is said of the folder, or of the archive
        // (what `rank_installed` never takes counts as missing, or its words would be of an installer)
        let mut new = after
            .keys()
            .filter(|p| !before.contains_key(*p))
            .filter_map(|p| p.strip_prefix(&drive_c).ok());
        if new
            .clone()
            .all(|p| surely_no_game(p) || in_installer_engine(p))
        {
            return Err(match mode {
                Place::Copy => NO_PROGRAM_AFTER_COPY.into(),
                Place::Move(_) => vuretro_core::pcprofile::ArchiveIssue::NoGameProgram {
                    only_helpers: new.next().is_some(),
                }
                .to_string(),
            });
        }
    } else if let Some(flags) = kind.silent_args() {
        let source = source_dir.ok_or("the installer has no folder")?;
        log(&format!(
            "Running the installer without questions ({})",
            kind.id()
        ));
        let mut args: Vec<String> = if kind == Kind::Msi {
            vec!["msiexec".into(), "/i".into(), on_i.clone()]
        } else {
            vec![on_i.clone()]
        };
        args.extend(flags.iter().map(|f| f.to_string()));
        match env.run_installer(&args, Some(source)) {
            Ok(()) => {
                log("The installer's first program ended: its work may go on in the background")
            }
            Err(e) => log(&format!("The installer did not end well: {e}")),
        }
        wait_for_wine(&env, &before, log);
        after = programs_under(&drive_c);
    }
    if !preinstalled && !has_game(&before, &after) {
        let source = source_dir.ok_or("the installer has no folder")?;
        // it left nothing (or cannot be run without questions): the person follows it
        log("Running the installer: follow it in the window that opens");
        let args: Vec<String> = if kind == Kind::Msi {
            vec!["msiexec".into(), "/i".into(), on_i.clone()]
        } else {
            vec![
                "explorer".into(),
                "/desktop=Installer,800x600".into(),
                on_i.clone(),
            ]
        };
        let mut command = Command::new(wine);
        command
            .envs(env.extra.iter().map(|(k, v)| (k, v)))
            .args(&args)
            .current_dir(source)
            .env("WINEPREFIX", &prefix)
            .env("WINEDLLOVERRIDES", "mscoree,mshtml=")
            .env("WINEDEBUG", wine_debug("err+all"));
        // one file for both streams (two handles would write over each other)
        match std::fs::File::create(root.join("wine-installer.log")) {
            Ok(f) => {
                if let Ok(g) = f.try_clone() {
                    command.stderr(g);
                }
                command.stdout(f);
            }
            Err(_) => {
                command.stdout(Stdio::null()).stderr(Stdio::null());
            }
        }
        let status = command
            .status()
            .map_err(|e| format!("cannot start Wine: {e}"))?;
        log(&installer_window_end(
            &status.to_string(),
            &tail_of(&root.join("wine-installer.log")),
        ));
        wait_for_wine(&env, &before, log);
        after = programs_under(&drive_c);
    }

    let mut ranked = rank_installed(&before, &after, name)?;
    if let Some(i) = decided.and_then(|d| ranked.iter().position(|p| *p == d)) {
        let first = ranked.remove(i);
        ranked.insert(0, first);
    }
    let installed = ranked[0].clone();
    let program = windows_path(&drive_c, &installed)?;
    let programs = ranked
        .iter()
        .filter_map(|p| windows_path(&drive_c, p).ok())
        .collect::<Vec<_>>();
    log(&format!("The game is {program}"));

    // what the program says about itself: how to run it, and whether it checks for its disc
    let mut notes = Vec::new();
    let mut protection = Vec::new();
    let mut chosen = profile.clone();
    match pe_info::read(&installed) {
        Ok((pe, bytes)) => {
            let gfx = super::machine::graphics();
            let suggested = pe_info::suggest(&pe);
            // a Direct3D 12 game on an Apple chip: the toolkit is looked for where people keep it
            if suggested.renderer == Some(gptk::RENDERER) && gfx.apple_silicon {
                match gptk::auto_import(paths) {
                    Some(Ok(done)) => notes.push(done),
                    Some(Err(e)) => notes.push(format!(
                        "The Game Porting Toolkit was found but could not be imported: {e}"
                    )),
                    None => {}
                }
            }
            let (suggestion, fit_note) = pe_info::fit_to(suggested, &gfx, gptk::imported(paths));
            notes.extend(fit_note);
            if chosen.window.is_none() {
                if let Some(w) = suggestion.window {
                    chosen.window = Some(w.into());
                    if chosen.size.is_none() {
                        chosen.size = suggestion.size.map(String::from);
                    }
                    notes.push(format!("The window is \"{w}\", from what the game uses."));
                }
            }
            if chosen.renderer.is_none() {
                chosen.renderer = suggestion.renderer.map(String::from);
            }
            protection = pe_info::protection(&bytes, &pe);
        }
        Err(e) => notes.push(format!("The program could not be read: {e}")),
    }
    chosen.name = name.to_string();
    chosen.program = Some(program.clone());
    chosen.installer = Some(InstallerInfo {
        file: shown.to_string_lossy().into_owned(),
        kind: kind.id().into(),
    });

    // set the game up like any other: its Windows version, the libraries it needs, the frame
    let effective = pc_profile::over(pc_recipes::by_id("generic"), &chosen);
    let folder = installed.parent().unwrap_or(&drive_c).to_path_buf();
    let mut ready = Ready {
        program: program.clone(),
        size: effective.screen.clone(),
        mode: "desktop".into(),
        marks,
    };
    apply_profile(paths, &env, &chosen, &effective, &folder, &mut ready, log);
    // REQ-WIZA-58: a game that came installed is added even when a runtime could not be, and says so
    let runtimes_failed = base_not_done(&effective, &ready.marks);
    let done = root.join("ready");
    ready.write(&done)?;
    pc_profile::write(root, &chosen)?;
    // the person reads the result, not the lines of the way there
    let said = change_renderer(paths, &env, &effective.renderer, &mut ready, &done, log);
    notes.extend(install_note(said, &effective.renderer, || {
        gptk::check(paths, &super::machine::graphics())
    }));
    std::fs::create_dir_all(entry.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
    // the library shows this as the size of the game: the file itself is a few bytes
    let size = activity(root).1;
    std::fs::write(entry, format!("{{\"id\":\"{id}\",\"size\":{size}}}\n"))
        .map_err(|e| e.to_string())?;
    Ok(PcInstalled {
        entry: entry.to_string_lossy().into_owned(),
        program,
        programs,
        profile: chosen,
        protection,
        notes,
        runtimes_failed,
    })
}

/// How long an installer is waited for after it ended, while programs of it still run. An
/// installer may hand its work to others (`msiexec`) and end at once, so "it ended" is not "it
/// is done": what says it is done is the game being there and nothing being written any more.
#[derive(Clone, Copy)]
struct Settle {
    /// Quiet (no file written) for this long, with a program of the game there: done.
    quiet_with_game: std::time::Duration,
    /// Quiet for this long and no program of the game yet: the installer left nothing.
    quiet_without_game: std::time::Duration,
    /// The most that is waited, whatever happens.
    limit: std::time::Duration,
    /// How often the person is told that the installer is still at work.
    report_every: std::time::Duration,
}

const SETTLE: Settle = Settle {
    quiet_with_game: std::time::Duration::from_secs(15),
    quiet_without_game: std::time::Duration::from_secs(240),
    limit: std::time::Duration::from_secs(6 * 3600),
    report_every: std::time::Duration::from_secs(10),
};

/// How much is in the Windows of a game: the number of its files and their size together. It
/// changes while something installs.
fn activity(dir: &Path) -> (u64, u64) {
    let (mut files, mut bytes) = (0u64, 0u64);
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            let Ok(kind) = e.file_type() else {
                continue;
            };
            if kind.is_dir() {
                todo.push(e.path());
            } else if kind.is_file() {
                files += 1;
                bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    (files, bytes)
}

/// Whether the installer left a program that can be the game (one that is not a helper), among
/// the programs of `now` that are not in `before`.
fn has_game(
    before: &std::collections::BTreeMap<PathBuf, u64>,
    now: &std::collections::BTreeMap<PathBuf, u64>,
) -> bool {
    now.keys().any(|p| !before.contains_key(p) && !is_helper(p))
}

/// Wait for the programs of the Windows of a game to end after its installer ended. What still
/// runs once the game is there and nothing is written any more is what the installer leaves
/// behind (the servers of its engine, Wine's own services, which wait for ever and keep
/// `wineserver` alive): it is ended.
fn wait_for_wine(
    env: &WineEnv,
    before: &std::collections::BTreeMap<PathBuf, u64>,
    log: &dyn Fn(&str),
) {
    wait_for_wine_for(env, before, SETTLE, log);
}

fn wait_for_wine_for(
    env: &WineEnv,
    before: &std::collections::BTreeMap<PathBuf, u64>,
    settle: Settle,
    log: &dyn Fn(&str),
) {
    let Some(mut server) = wineserver_command(&env.wine, &env.prefix, &env.extra) else {
        return;
    };
    let Ok(mut waiting) = server
        .arg("-w")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    let drive_c = env.prefix.join("drive_c");
    let started = std::time::Instant::now();
    let mut seen = activity(&drive_c);
    let mut changed = started;
    let mut game = false;
    let mut last_look = started;
    let start_activity = seen;
    let mut last_report = started;
    loop {
        match waiting.try_wait() {
            // it ended (or cannot be asked): there is nothing more to wait for
            Ok(None) => {}
            _ => return,
        }
        if last_look.elapsed() >= std::time::Duration::from_millis(500) {
            last_look = std::time::Instant::now();
            let now = activity(&drive_c);
            if now != seen {
                seen = now;
                changed = std::time::Instant::now();
                game = has_game(before, &programs_under(&drive_c));
            }
        }
        if last_report.elapsed() >= settle.report_every {
            last_report = std::time::Instant::now();
            log(&format!(
                "Still installing… {} files, {} MB written since the installer's window closed",
                seen.0.saturating_sub(start_activity.0),
                seen.1.saturating_sub(start_activity.1) / 1_000_000
            ));
        }
        let quiet = if game {
            settle.quiet_with_game
        } else {
            settle.quiet_without_game
        };
        if changed.elapsed() >= quiet || started.elapsed() >= settle.limit {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    log("What is left running is the installer's servers: ending them");
    let _ = waiting.kill();
    let _ = waiting.wait();
    stop_prefix_server(env);
}

/// Bring a game set up with an older revision of its recipe up to date: the stand-ins, the program
/// from the disc with the patches, and the registry.
#[allow(clippy::too_many_arguments)]
fn refresh(
    paths: &Paths,
    env: &WineEnv,
    recipe: &Recipe,
    disc: &Path,
    game: &Path,
    icon: Option<&[u8]>,
    ready: &mut Ready,
    log: &dyn Fn(&str),
) -> Result<(), String> {
    // the program is taken from the disc again (a game that came as an archive has no disc to take
    // it from, and keeps the one it was unpacked with)
    let exe = recipe
        .program_in_game(game, &ready.program)
        .filter(|_| !is_archive(disc));
    if let Some(exe) = exe {
        let rel = exe
            .strip_prefix(game)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let bytes = fresh_file(disc, &pc_recipes::root_on(disc, recipe)?, &rel)?;
        std::fs::write(&exe, bytes).map_err(|e| e.to_string())?;
    }
    apply_recipe(paths, env, recipe, disc, game, icon, log)?;
    apply_setup_programs(env, recipe, game, &mut ready.marks, log)?;
    apply_winetricks(paths, env, recipe, &mut ready.marks, log).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stand_in_dll_is_the_one_that_was_shown_to_work() {
        // the bytes of the file that made the game start under Wine: its MD5
        let dll = aweman32_stub();
        assert_eq!(
            format!("{:x}", md5::compute(&dll)),
            "303f3a630b1c5c05004b24a78e5807ed"
        );
        assert_eq!(&dll[..2], b"MZ");
        assert_eq!(&dll[0x40..0x44], b"PE\0\0");
        assert!(dll.windows(10).any(|w| w == b"AWEManager"));
        // the code of the one export: mov eax, 0x65 ; ret 0x10
        assert_eq!(
            &dll[0x200 + 0x10..0x200 + 0x18],
            &[0xB8, 0x65, 0, 0, 0, 0xC2, 0x10, 0]
        );
        assert_eq!(dll.len(), 0x400);
    }

    fn launch(framed: bool, dxvk: bool) -> Launch {
        Launch {
            framed,
            zoom: false,
            dxvk,
            dxvk9: false,
            dxmt: false,
            overrides: Vec::new(),
            env: Vec::new(),
            engine_env: Vec::new(),
            machine_env: Vec::new(),
        }
    }

    #[test]
    fn the_machine_and_the_engine_choose_default_variables() {
        let has = |e: &[(String, String)], k: &str| e.iter().any(|(n, v)| n == k && v == "1");
        let sik = Some(engines::SIKARUGIR);
        let e = machine_env(true, true, sik);
        assert!(has(&e, "ROSETTA_ADVERTISE_AVX") && has(&e, "WINEMSYNC"));
        let e = machine_env(true, false, sik);
        assert!(!has(&e, "ROSETTA_ADVERTISE_AVX") && has(&e, "WINEMSYNC"));
        let e = machine_env(true, true, None);
        assert!(has(&e, "ROSETTA_ADVERTISE_AVX") && !has(&e, "WINEMSYNC"));
        assert!(machine_env(false, false, sik).is_empty());
        assert!(machine_env(false, true, Some("mine")).is_empty());
        // a recipe's own variable comes after the default, so it wins
        let l = Launch {
            machine_env: vec![("WINEMSYNC".into(), "1".into())],
            env: vec![("WINEMSYNC".into(), "0".into())],
            ..launch(false, false)
        };
        let s = spec(
            Path::new("/w/wine"),
            Path::new("/r"),
            "D:\\A.EXE",
            "800x600",
            &l,
        );
        let last = s.env.iter().rev().find(|(k, _)| k == "WINEMSYNC").unwrap();
        assert_eq!(last.1, "0");
    }

    #[test]
    fn the_game_starts_wine_in_its_own_folder_framed_or_on_a_virtual_desktop() {
        let root = Path::new("/data/pc/road-rash");
        let wine = Path::new("/opt/wine/bin/wine");
        let desktop = spec(wine, root, "D:\\GAME.EXE", "800x600", &launch(false, false));
        assert_eq!(desktop.exe, wine);
        assert_eq!(
            desktop.args,
            [
                "explorer",
                "/desktop=Game,800x600",
                "cmd",
                "/c",
                "R:\\GAME.EXE"
            ]
        );
        assert_eq!(desktop.cwd.as_deref(), Some(root.join("game").as_path()));
        assert!(desktop
            .env
            .iter()
            .any(|(k, v)| k == "WINEPREFIX" && Path::new(v) == root.join("prefix").as_path()));
        let framed = spec(wine, root, "D:\\GAME.EXE", "800x600", &launch(true, false));
        assert_eq!(framed.args, ["R:\\GAME.EXE"]);
        assert!(framed
            .env
            .iter()
            .any(|(k, v)| k == "WINEDLLOVERRIDES" && v.contains("ddraw=n,b")));
        // the command that ends what Wine left: its server, from the folder of Wine
        let stop = framed.stop.as_deref().unwrap();
        assert_eq!(
            Path::new(&stop[0]),
            wine.parent().unwrap().join("wineserver")
        );
        assert_eq!(stop[1], "-k");
    }

    #[test]
    fn a_game_that_wants_its_own_window_starts_directly_and_no_other_game_changes() {
        let root = Path::new("/data/pc/guilty-gear-strive");
        let wine = Path::new("/opt/wine/bin/wine");
        let ggst = "C:\\Program Files (x86)\\GUILTY.GEAR.STRIVE\\RED\\Binaries\\Win64\\GGST-Win64-Shipping.exe";
        let dxmt = Launch {
            dxmt: true,
            ..launch(false, false)
        };
        // GGST: no `explorer /desktop`, the program as it is, and the app fits the window
        let s = spec(wine, root, ggst, "1280x800", &dxmt);
        assert_eq!(s.args, [ggst]);
        assert!(s.zoom);
        assert!(s
            .env
            .iter()
            .any(|(k, v)| k == "WINEDLLOVERRIDES" && v.contains("d3d11,d3d10core,dxgi=n,b")));
        // NFS (also DXMT) and a default game keep the virtual desktop
        let nfs = spec(wine, root, "C:\\NFS\\NFS13.exe", "1280x800", &dxmt);
        assert_eq!(nfs.args[..2], ["explorer", "/desktop=Game,1280x800"]);
        assert!(!nfs.zoom);
        let plain = spec(wine, root, "D:\\GAME.EXE", "800x600", &launch(false, true));
        assert_eq!(plain.args[0], "explorer");
        assert!(!plain.zoom);
    }

    // W3 (WIN-41, REQ-WIN-09)
    #[test]
    fn only_guilty_gear_strive_is_started_with_its_window_to_be_centred() {
        let root = Path::new("/data/pc/g");
        let wine = Path::new("/opt/wine/bin/wine");
        let dxmt = Launch {
            dxmt: true,
            ..launch(false, false)
        };
        let zoomed = Launch {
            zoom: true,
            ..launch(false, false)
        };
        let start = |program: &str, launch: &Launch| {
            let s = spec(wine, root, program, "1280x800", launch);
            (s.args, s.zoom, s.centre)
        };
        let own = |args: &[&str], centre: bool| {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            (args, true, centre)
        };
        let ggst = "C:\\RED\\GGST-Win64-Shipping.exe";
        assert_eq!(start(ggst, &dxmt), own(&[ggst], true));
        assert_eq!(start(ggst, &zoomed), own(&[ggst], true));
        // set up framed, it is not started through the list
        assert!(!start(ggst, &launch(true, false)).2);
        // the others of the list, and a game with a `zoom` recipe
        let kc = "C:\\KC\\KC Utimate Masters.exe";
        assert_eq!(start(kc, &launch(false, false)), own(&[kc, "-win"], false));
        let zero = "C:\\SZ\\SparkingZERO.exe";
        assert_eq!(start(zero, &dxmt), own(&[zero, "-dx11"], false));
        assert_eq!(start("C:\\A.EXE", &zoomed), own(&["C:\\A.EXE"], false));
        let (nfs, zoom, centre) = start("C:\\NFS\\NFS13.exe", &dxmt);
        assert_eq!(nfs[..2], ["explorer", "/desktop=Game,1280x800"]);
        assert!(!zoom && !centre);
    }

    #[test]
    fn a_game_that_needs_its_own_window_gets_it_even_if_it_was_set_up_framed() {
        let root = Path::new("/data/pc/kc-utimate-masters");
        let wine = Path::new("/opt/wine/bin/wine");
        let kc = "C:\\Program Files (x86)\\KC Utimate Masters\\KC Utimate Masters.exe";
        // set up framed (cnc-ddraw), but the game loads Wine's own ddraw by its full path: it is
        // started directly (a window with a title bar, no virtual desktop and no `cmd` console
        // that would be a second Dock icon), asked for its window mode, with no cnc-ddraw override
        let s = spec(wine, root, kc, "800x600", &launch(true, false));
        assert_eq!(s.args, [kc, "-win"]);
        assert!(s.zoom);
        assert!(!s
            .env
            .iter()
            .any(|(k, v)| k == "WINEDLLOVERRIDES" && v.contains("ddraw")));
        // another framed game is not changed
        let other = spec(wine, root, "R:\\GAME.EXE", "800x600", &launch(true, false));
        assert_eq!(other.args, ["R:\\GAME.EXE"]);
        assert!(other
            .env
            .iter()
            .any(|(k, v)| k == "WINEDLLOVERRIDES" && v.contains("ddraw=n,b")));
    }

    #[test]
    fn the_launch_line_tells_the_renderer_and_the_arguments() {
        let wine = Path::new("/opt/wine/bin/wine");
        let root = Path::new("/data/pc/sparking");
        let stub = "C:\\Program Files (x86)\\DRAGON BALL Sparking ZERO\\SparkingZERO.exe";
        let l = Launch {
            dxmt: true,
            ..launch(true, false)
        };
        let s = spec(wine, root, stub, "800x600", &l);
        let line = launch_line(&s, &l, &[]);
        assert!(line.contains("DXMT"), "{line}");
        assert!(line.contains("SparkingZERO.exe -dx11"), "{line}");
        let plain = launch_line(
            &spec(wine, root, "D:\\GAME.EXE", "800x600", &launch(false, false)),
            &launch(false, false),
            &[],
        );
        assert!(plain.contains("Wine's own"), "{plain}");
        let dxvk = launch(false, true);
        assert!(
            launch_line(&spec(wine, root, "D:\\A.EXE", "800x600", &dxvk), &dxvk, &[])
                .contains("DXVK")
        );
    }

    #[test]
    fn sparking_zero_is_started_with_dx11_in_a_window_of_its_own_even_if_set_up_framed() {
        let wine = Path::new("/opt/wine/bin/wine");
        let root = Path::new("/data/pc/sparking");
        let dir = "C:\\Program Files (x86)\\DRAGON BALL Sparking ZERO\\";
        let stub = format!("{dir}SparkingZERO.exe");
        let shipping =
            format!("{dir}SparkingZERO\\Binaries\\Win64\\SparkingZERO-Win64-Shipping.exe");
        for program in [stub, shipping] {
            let l = Launch {
                dxmt: true,
                ..launch(true, false)
            };
            let s = spec(wine, root, &program, "800x600", &l);
            assert_eq!(s.args, [program.as_str(), "-dx11"]);
            assert!(s.zoom);
            // cnc-ddraw of the game folder is not used, DXMT's libraries are
            let overrides = s.env.iter().find(|(k, _)| k == "WINEDLLOVERRIDES").unwrap();
            assert!(
                !overrides.1.contains("ddraw") && overrides.1.contains("d3d11,d3d10core,dxgi=n,b")
            );
        }
    }

    #[test]
    fn the_window_of_a_game_is_one_and_a_half_times_its_screen() {
        let ini = ddraw_ini("640x480");
        assert!(ini.contains("width=960") && ini.contains("height=720"));
        assert!(ini.contains("border=true") && ini.contains("windowed=true"));
        assert!(
            ini.contains("devmode=true"),
            "the mouse can leave the window"
        );
    }

    #[test]
    fn a_game_gets_a_folder_name_from_its_disc_image() {
        assert_eq!(
            game_id(Path::new("/x/Road Rash (1996).iso")),
            "road-rash-1996"
        );
        assert_eq!(game_id(Path::new("/x/().iso")), "game");
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vuretro-wine-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A stand-in for Wine: a script that writes the arguments it is given, one command a line,
    /// to the file named in `FAKE_LOG`, and ends as `exit_code` says.
    #[cfg(unix)]
    fn fake_wine(dir: &Path, exit_code: i32) -> (WineEnv, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let wine = dir.join("wine");
        std::fs::write(
            &wine,
            format!("#!/bin/sh\necho \"$@\" >> \"$FAKE_LOG\"\nexit {exit_code}\n"),
        )
        .unwrap();
        std::fs::set_permissions(&wine, std::fs::Permissions::from_mode(0o755)).unwrap();
        let log = dir.join("calls.log");
        let env = WineEnv {
            wine,
            prefix: dir.join("prefix"),
            extra: vec![("FAKE_LOG".into(), log.to_string_lossy().into_owned())],
        };
        (env, log)
    }

    #[cfg(unix)]
    #[test]
    fn the_version_of_windows_is_set_once_changed_and_taken_back() {
        let dir = temp("winver");
        let (env, calls) = fake_wine(&dir, 0);
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());
        let calls_of = || std::fs::read_to_string(&calls).unwrap_or_default();
        let mut marks: Vec<String> = vec!["rev-1".into()];

        assert!(apply_windows_version(&env, Some("winxp"), &mut marks, &log));
        assert_eq!(
            calls_of().trim(),
            r"reg add HKCU\Software\Wine /v Version /t REG_SZ /d winxp /f"
        );
        assert!(
            marks.contains(&"windows:winxp".to_string()) && marks.contains(&"rev-1".to_string())
        );

        // the same again: nothing is run
        assert!(!apply_windows_version(
            &env,
            Some("winxp"),
            &mut marks,
            &log
        ));
        assert_eq!(calls_of().lines().count(), 1);

        // another version replaces the mark
        assert!(apply_windows_version(&env, Some("win98"), &mut marks, &log));
        assert!(marks.contains(&"windows:win98".to_string()));
        assert!(!marks.contains(&"windows:winxp".to_string()));

        // no choice: Wine's own is back, the mark goes
        assert!(apply_windows_version(&env, None, &mut marks, &log));
        assert!(calls_of().lines().last().unwrap().starts_with("reg delete"));
        assert_eq!(marks, vec!["rev-1".to_string()]);
        assert!(!apply_windows_version(&env, None, &mut marks, &log));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_version_of_windows_that_could_not_be_set_is_told_and_not_marked() {
        let dir = temp("winver-fail");
        let (env, _) = fake_wine(&dir, 1);
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());
        let mut marks: Vec<String> = Vec::new();
        assert!(!apply_windows_version(
            &env,
            Some("winxp"),
            &mut marks,
            &log
        ));
        assert!(marks.is_empty(), "so it is tried again next time");
        assert!(said
            .borrow()
            .iter()
            .any(|l| l.contains("version of Windows")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_profile_goes_over_the_recipe_of_the_game_or_the_generic_one() {
        let profile = PcProfile {
            window: Some("zoom".into()),
            ..PcProfile::default()
        };
        assert!(
            with_profile(None, None).is_none(),
            "no profile, nothing to put on"
        );
        // a game that no recipe knows gets the generic one with the choices on it
        let generic = with_profile(None, Some(&profile)).unwrap();
        assert_eq!(
            (generic.id.as_str(), generic.window.as_str()),
            ("generic", "zoom")
        );
        let launch = Launch::of(Some(&generic), false);
        assert!(
            launch.zoom,
            "so that the choice reaches how the game is started"
        );
        let rr = with_profile(Some(pc_recipes::by_id("road-rash")), Some(&profile)).unwrap();
        assert_eq!(rr.id, "road-rash");
        assert_eq!(rr.window, "zoom");
    }

    #[test]
    fn the_name_of_a_game_is_made_safe_as_a_file_and_a_folder() {
        assert_eq!(
            entry_name("  Yu-Gi-Oh!  Power of Chaos "),
            "Yu-Gi-Oh! Power of Chaos"
        );
        assert_eq!(entry_name("../../etc/passwd"), "etc passwd");
        assert_eq!(entry_name("a/b\\c:d"), "a b c d");
        assert_eq!(entry_name("..."), "");
        assert_eq!(entry_name(&"x".repeat(200)).len(), 80);
        assert_eq!(
            name_of_installer(Path::new("/x/Need_for_Speed_Setup.exe")),
            "Need for Speed Setup"
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_windows_of_a_game_loses_the_doors_to_the_files_of_the_person() {
        let dir = temp("sandbox");
        let prefix = dir.join("prefix");
        let outside = dir.join("home/Documents");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("secret.txt"), "x").unwrap();
        std::fs::create_dir_all(prefix.join("dosdevices")).unwrap();
        std::fs::create_dir_all(prefix.join("drive_c/users/me")).unwrap();
        std::os::unix::fs::symlink("/", prefix.join("dosdevices/z:")).unwrap();
        std::os::unix::fs::symlink(prefix.join("drive_c"), prefix.join("dosdevices/c:")).unwrap();
        std::os::unix::fs::symlink(&outside, prefix.join("drive_c/users/me/Documents")).unwrap();
        std::fs::create_dir_all(prefix.join("drive_c/users/me/AppData")).unwrap();

        sandbox_prefix(&prefix).unwrap();
        assert!(
            prefix.join("dosdevices/z:").symlink_metadata().is_err(),
            "no Z:"
        );
        assert!(
            prefix.join("dosdevices/c:").symlink_metadata().is_ok(),
            "C: stays"
        );
        let docs = prefix.join("drive_c/users/me/Documents");
        assert!(docs.is_dir() && !docs.symlink_metadata().unwrap().file_type().is_symlink());
        assert_eq!(
            std::fs::read_dir(&docs).unwrap().count(),
            0,
            "empty, not the person's"
        );
        assert!(
            outside.join("secret.txt").is_file(),
            "what it pointed to is untouched"
        );
        assert!(prefix.join("drive_c/users/me/AppData").is_dir());
        // a prefix with nothing in it is fine
        sandbox_prefix(&dir.join("none")).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_an_installer_left_is_ranked_the_game_first_and_the_helpers_last() {
        let map = |items: &[(&str, u64)]| {
            items
                .iter()
                .map(|(p, n)| (PathBuf::from(p), *n))
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        let before = map(&[("/c/old.exe", 5)]);
        let after = map(&[
            ("/c/old.exe", 5),
            ("/c/G/uninstall.exe", 900),
            ("/c/G/Launcher.exe", 50),
            ("/c/G/mygame.exe", 10),
            ("/c/G/config.exe", 20),
        ]);
        let ranked = rank_installed(&before, &after, "My Game").unwrap();
        let names: Vec<_> = ranked
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            ["mygame.exe", "Launcher.exe", "uninstall.exe", "config.exe"]
        );
        assert_eq!(
            choose_installed(&before, &after, "My Game").unwrap(),
            ranked[0]
        );
        assert!(rank_installed(&after, &after, "x").is_err(), "nothing new");
    }

    /// A stand-in for Wine that does what a Windows would for these commands: makes the
    /// environment (with the links Wine makes) and, when it is given the installer, a program.
    #[cfg(unix)]
    fn installing_wine(paths: &Paths, installer_exit: i32) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        // as an engine of the app, so that a profile can name it
        let wine = paths.native_dir().join("engines/fake/bin/wine");
        std::fs::create_dir_all(wine.parent().unwrap()).unwrap();
        std::fs::write(
            &wine,
            format!(
                r#"#!/bin/sh
echo "$@" >> "$WINEPREFIX/../calls.log"
case "$1" in
  wineboot)
    mkdir -p "$WINEPREFIX/drive_c/users/tester" "$WINEPREFIX/dosdevices"
    ln -s /tmp "$WINEPREFIX/drive_c/users/tester/Desktop"
    ln -s / "$WINEPREFIX/dosdevices/z:"
    ln -s ../drive_c "$WINEPREFIX/dosdevices/c:"
    touch "$WINEPREFIX/system.reg" ;;
  'I:\setup.exe')
    mkdir -p "$WINEPREFIX/drive_c/Program Files/My Game"
    printf 'MZ' > "$WINEPREFIX/drive_c/Program Files/My Game/mygame.exe"
    printf 'MZ' > "$WINEPREFIX/drive_c/Program Files/My Game/uninstall.exe"
    exit {installer_exit} ;;
esac
exit 0
"#
            ),
        )
        .unwrap();
        std::fs::set_permissions(&wine, std::fs::Permissions::from_mode(0o755)).unwrap();
        wine
    }

    #[test]
    fn copies_of_engines_that_nothing_uses_are_taken_away() {
        let dir = temp("prune-copies");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let engines = engines::engines_dir(&paths);
        // an engine of the person's, whose copy is to stay
        let wine = engines.join("mine").join("bin").join("wine");
        std::fs::create_dir_all(wine.parent().unwrap()).unwrap();
        std::fs::write(&wine, b"x").unwrap();
        let mark = format!(".dxmt-{}", DXMT.sha256);
        let copies = engines::copies_dir(&paths);
        let used = copies.join(copy_key(&wine.canonicalize().unwrap()));
        let orphan = copies.join("dxmt-1");
        let stale = copies.join("dxmt-2");
        for d in [&used, &orphan] {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join(&mark), b"").unwrap();
        }
        std::fs::create_dir_all(&stale).unwrap();
        std::fs::write(stale.join(".dxmt-oldversion"), b"").unwrap();
        // the old place, and an engine of the person's that only looks like a copy
        std::fs::create_dir_all(engines.join("dxmt-123")).unwrap();
        std::fs::create_dir_all(engines.join("dxmt-mine")).unwrap();

        let mut gone = prune_engine_copies(&paths);
        gone.sort();
        assert_eq!(gone, ["dxmt-1", "dxmt-123", "dxmt-2"]);
        assert!(used.is_dir());
        assert!(engines.join("mine").is_dir());
        assert!(engines.join("dxmt-mine").is_dir());
        assert!(prune_engine_copies(&paths).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_game_is_installed_from_its_installer_into_a_windows_of_its_own() {
        let dir = temp("install");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let src = dir.join("download");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            src.join("setup.exe"),
            "MZ... This installation was built with Inno Setup.",
        )
        .unwrap();
        let entries = dir.join("roms/pc");
        let profile = PcProfile {
            name: "My Game".into(),
            windows: Some("winxp".into()),
            window: Some("desktop".into()),
            engine: Some("fake".into()),
            ..PcProfile::default()
        };
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());

        let done = install_game(&paths, &src.join("setup.exe"), &profile, &entries, &log).unwrap();

        // the library has an entry, and the game has a Windows of its own
        assert!(entries.join("My Game.pcgame").is_file());
        assert_eq!(done.program, r"C:\Program Files\My Game\mygame.exe");
        assert_eq!(
            done.programs[0], done.program,
            "the game first, the uninstaller last"
        );
        let root = game_root(&paths, &entries.join("My Game.pcgame"));
        assert!(root.join("prefix/system.reg").is_file());
        // the installer was run without questions, from the drive of its folder
        let calls = std::fs::read_to_string(root.join("calls.log")).unwrap();
        assert!(
            calls.contains(r"I:\setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART"),
            "{calls}"
        );
        assert!(
            calls.contains(r"/v Version /t REG_SZ /d winxp"),
            "the Windows version was set"
        );
        let at = |needle: &str| calls.find(needle).unwrap();
        assert!(
            at("/v Version") < at(r"I:\setup.exe"),
            "the version is told before the installer runs: {calls}"
        );
        assert_eq!(
            calls.matches("/v Version").count(),
            1,
            "and not told again afterwards: {calls}"
        );
        // the doors to the files of the person are shut, and the drive of the installer is there
        assert!(root
            .join("prefix/dosdevices/z:")
            .symlink_metadata()
            .is_err());
        assert!(root.join("prefix/dosdevices/i:").symlink_metadata().is_ok());
        // what was kept: the choices, with the program and the installer
        let kept = pc_profile::read(&root).unwrap();
        assert_eq!(kept.windows.as_deref(), Some("winxp"));
        assert_eq!(kept.program.as_deref(), Some(done.program.as_str()));
        assert_eq!(kept.installer.as_ref().unwrap().kind, "inno");
        let ready = Ready::read(&root.join("ready")).unwrap();
        assert_eq!(ready.program, done.program);
        assert!(ready.marks.contains(&"installed".to_string()));
        assert!(ready.marks.contains(&"windows:winxp".to_string()));
        assert!(!root.join("installing").exists(), "no longer installing");
        // a program that is not a program is told, not guessed
        assert!(done.notes.iter().any(|n| n.contains("could not be read")));

        // the same name again is refused, and the first game is left as it is
        let again = install_game(&paths, &src.join("setup.exe"), &profile, &entries, &log);
        assert!(again.unwrap_err().contains("is there already"));
        assert!(root.join("ready").is_file());

        // taking the game away takes its Windows with it
        remove_installed(&paths, &entries.join("My Game.pcgame")).unwrap();
        assert!(!root.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// N29 (SEC-AUDIT-1.3, D4): the folder of a game that is no longer in the library may hold its
    /// saves: it is not touched, and the message says where it is.
    #[cfg(unix)]
    #[test]
    fn a_folder_without_an_entry_refuses_its_name_and_says_where_it_is() {
        let dir = temp("name-taken");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let root = paths.native_dir().join("pc/road-rash");
        std::fs::create_dir_all(root.join("prefix")).unwrap();
        std::fs::write(root.join("prefix/save"), "mine").unwrap();
        let setup = dir.join("setup.exe");
        std::fs::write(&setup, b"MZ").unwrap();
        let profile = PcProfile {
            name: "Road Rash".into(),
            ..Default::default()
        };
        let entries = dir.join("roms/pc");
        let refused = install_game(&paths, &setup, &profile, &entries, &|_| {});
        assert_eq!(
            refused.unwrap_err(),
            "The folder of an earlier game named \"Road Rash\" is still there and may hold its \
             saves: native/pc/road-rash in the data folder. Choose another name"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("prefix/save")).unwrap(),
            "mine"
        );
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // ---------- WIZ-ARCHIVE-CRASH: the mark of an install at work ----------

    /// A stand-in for Wine, with its Wine server, that only notes its calls beside itself.
    #[cfg(unix)]
    fn noting_wine(paths: &Paths) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let bin = paths.native_dir().join("engines/fake/bin");
        std::fs::create_dir_all(&bin).unwrap();
        for name in ["wine", "wineserver"] {
            let program = bin.join(name);
            std::fs::write(
                &program,
                "#!/bin/sh\necho \"$(basename \"$0\") $* in $WINEPREFIX\" >> \"$0.calls\"\n",
            )
            .unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        bin.join("wine")
    }

    /// A data folder with `noting_wine`, an installer, and a profile for "Road Rash".
    #[cfg(unix)]
    fn mark_world(name: &str) -> (PathBuf, Paths, PathBuf, PcProfile) {
        let dir = temp(name);
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        noting_wine(&paths);
        let setup = dir.join("download/setup.exe");
        std::fs::create_dir_all(setup.parent().unwrap()).unwrap();
        std::fs::write(&setup, b"MZ").unwrap();
        let profile = PcProfile {
            name: "Road Rash".into(),
            engine: Some("fake".into()),
            ..Default::default()
        };
        (dir, paths, setup, profile)
    }

    /// C6, C9 (REQ-LO-10, REQ-LO-16 a): the install holds its mark; when it panics, it is unfinished
    /// at once, and its name is refused with the words for that.
    #[cfg(unix)]
    #[test]
    fn an_install_that_panics_is_unfinished_and_its_name_is_refused() {
        let (dir, paths, setup, profile) = mark_world("panics");
        let root = paths.native_dir().join("pc/road-rash");
        let entries = dir.join("roms/pc");
        let at_work = std::cell::Cell::new(false);
        let log = |_: &str| {
            if root.is_dir() {
                at_work.set(matches!(
                    install_mark::state(&root),
                    install_mark::State::AtWork
                ));
                panic!("on purpose, in a test");
            }
        };
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            install_game(&paths, &setup, &profile, &entries, &log)
        }));
        assert!(ended.is_err(), "it did panic");
        assert!(at_work.get(), "held while it was at work");
        assert!(matches!(
            install_mark::state(&root),
            install_mark::State::Unfinished(_)
        ));

        std::fs::write(root.join("half"), "installed").unwrap();
        // the library is known to be whole, so Disk space lists the folder
        std::fs::write(paths.settings_file(), "{}").unwrap();
        std::fs::create_dir_all(paths.roms_dir().join("nes")).unwrap();
        std::fs::write(paths.roms_dir().join("nes/a.nes"), "x").unwrap();
        let before = crate::archive::fixtures::listing(&root);
        let e = install_game(&paths, &setup, &profile, &entries, &|_| {}).unwrap_err();
        assert_eq!(
            e,
            "An earlier install of \"Road Rash\" did not finish. Choose another name, or clean it \
             in Settings > Data > Disk space if it is listed there."
        );
        assert_eq!(crate::archive::fixtures::listing(&root), before);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// C13 (REQ-LO-16 b): at work, or kept: Disk space does not list it, so it is not named.
    #[cfg(unix)]
    #[test]
    fn a_name_whose_folder_is_at_work_or_kept_is_refused_without_naming_disk_space() {
        let (dir, paths, setup, profile) = mark_world("taken");
        let root = paths.native_dir().join("pc/road-rash");
        std::fs::create_dir_all(&root).unwrap();
        // the library is known to be whole: that is not the reason
        std::fs::write(paths.settings_file(), "{}").unwrap();
        std::fs::create_dir_all(paths.roms_dir().join("nes")).unwrap();
        std::fs::write(paths.roms_dir().join("nes/a.nes"), "x").unwrap();
        let refused = || {
            let before = crate::archive::fixtures::listing(&root);
            let e = install_game(&paths, &setup, &profile, &dir.join("roms/pc"), &|_| {});
            assert_eq!(
                e.unwrap_err(),
                "The folder of an earlier game named \"Road Rash\" is still there and may hold its \
                 saves: native/pc/road-rash in the data folder. Choose another name"
            );
            assert_eq!(crate::archive::fixtures::listing(&root), before);
        };
        let held = install_mark::hold(&root, Path::new("/x/wine")).unwrap();
        refused();
        drop(held);
        std::fs::write(root.join("kept"), "").unwrap();
        refused();
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// C10 (REQ-LO-18): the mark is held, and Cancel still reads which Wine to stop.
    #[cfg(unix)]
    #[test]
    fn cancel_finds_the_wine_of_an_install_that_holds_its_mark() {
        let (dir, paths, _, _) = mark_world("cancel-held");
        let root = paths.native_dir().join("pc/road-rash");
        std::fs::create_dir_all(root.join("prefix")).unwrap();
        let bin = paths.native_dir().join("engines/fake/bin");
        let _held = install_mark::hold(&root, &bin.join("wine")).unwrap();
        cancel_install(&paths, "Road Rash");
        assert_eq!(
            std::fs::read_to_string(bin.join("wineserver.calls")).unwrap(),
            format!("wineserver -k in {}\n", root.join("prefix").display())
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// REQ-LO-10 c, REQ-LO-19: the disk had no lock for a moment, so nobody holds the mark. While the
    /// app copies the files no program of Wine runs either: only the mark can tell.
    #[cfg(unix)]
    #[test]
    fn an_install_that_got_no_lock_is_never_offered_even_when_locks_work_again() {
        let (dir, paths, _, _) = mark_world("no-lock");
        let root = paths.native_dir().join("pc/road-rash");
        std::fs::create_dir_all(root.join("game")).unwrap();
        std::fs::write(root.join("game/half.bin"), vec![1u8; 50_000]).unwrap();
        let bin = paths.native_dir().join("engines/fake/bin");
        let once = std::cell::Cell::new(true);
        let ask = |file: &std::fs::File| {
            if once.replace(false) {
                let none = std::io::ErrorKind::Unsupported.into();
                return Err(std::fs::TryLockError::Error(none));
            }
            file.try_lock()
        };
        let held = install_mark::hold_with(&root, &bin.join("wine"), &ask).unwrap();
        assert!(!once.get(), "it was refused");
        let before = crate::archive::fixtures::listing(&root);
        let never_offered = || {
            let report = super::super::storage::report(&paths, Some(&[]));
            let row = report.items.iter().find(|i| i.label == "road-rash");
            assert_eq!(row.unwrap().group, "games");
            assert_eq!(row.unwrap().clean, None);
            assert!(
                super::super::storage::clean(&paths, "unfinished:road-rash", Some(&[])).is_err()
            );
            assert_eq!(crate::archive::fixtures::listing(&root), before);
        };
        never_offered();
        cancel_install(&paths, "Road Rash");
        assert_eq!(
            std::fs::read_to_string(bin.join("wineserver.calls")).unwrap(),
            format!("wineserver -k in {}\n", root.join("prefix").display())
        );
        // the price: also after a crash
        drop(held);
        never_offered();
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// DEF-037, and the first gap of test round 1: what a failed install could not take back is offered
    /// in Disk space as an install that did not finish.
    #[cfg(unix)]
    #[test]
    fn a_failed_install_that_cannot_be_taken_back_stays_unfinished() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, paths, setup, profile) = mark_world("not-taken-back");
        // never the real script: it would be fetched
        noisy_winetricks(&dir, &[]);
        let wine = paths.native_dir().join("engines/fake/bin/wine");
        std::fs::write(
            &wine,
            "#!/bin/sh\ncase \"$*\" in\n\
             *wineboot*) mkdir -p \"$WINEPREFIX/drive_c/windows\"; echo x > \"$WINEPREFIX/system.reg\";;\n\
             *setup.exe*) mkdir \"$WINEPREFIX/stuck\"; echo x > \"$WINEPREFIX/stuck/file\"; \
             chmod 555 \"$WINEPREFIX/stuck\"; exit 1;;\nesac\n",
        )
        .unwrap();
        let profile = PcProfile {
            name: "Own Tale".into(),
            ..profile
        };
        let entries = dir.join("roms/pc");
        let e = install_game(&paths, &setup, &profile, &entries, &|_| {}).unwrap_err();
        let root = paths.native_dir().join("pc/own-tale");
        let stuck = root.join("prefix/stuck");
        let there = stuck.join("file").is_file();
        let state = install_mark::state(&root);
        if there {
            std::fs::set_permissions(&stuck, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        assert!(there, "it could not be deleted: {e}");
        assert!(
            matches!(state, install_mark::State::Unfinished(_)),
            "{state:?}"
        );
        // the error of the install, not of the deletion
        let log = std::fs::read_dir(paths.logs_dir())
            .unwrap()
            .flatten()
            .map(|f| std::fs::read_to_string(f.path()).unwrap())
            .find(|text| text.contains("Install of \"Own Tale\" failed"))
            .unwrap();
        assert!(log.contains(&format!("Error: {e}\n")), "{e}: {log}");
        drop(state);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The folder came after the first look, while an engine was fetched: it is another's.
    #[test]
    fn a_folder_that_was_made_meanwhile_is_not_taken_over() {
        let dir = temp("made-meanwhile");
        let root = dir.join("pc/road-rash");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("save"), "mine").unwrap();
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let wine = Path::new("/x/wine");
        let e = begin_install(&paths, &root, "Road Rash", "road-rash", wine).unwrap_err();
        assert!(e.contains("is still there and may hold its saves"), "{e}");
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// C12 (REQ-LO-19): no mark, no install. The access list lets a folder be made in `native/pc`,
    /// but no file directly in that folder.
    #[cfg(target_os = "macos")]
    #[test]
    fn an_install_that_cannot_write_its_mark_does_not_start() {
        let (dir, paths, setup, profile) = mark_world("no-mark");
        let pc = paths.native_dir().join("pc");
        std::fs::create_dir_all(&pc).unwrap();
        let done = std::process::Command::new("/bin/chmod")
            .args([
                "+a",
                "everyone deny add_file,directory_inherit,only_inherit,limit_inherit",
            ])
            .arg(&pc)
            .status()
            .unwrap();
        assert!(done.success());
        std::fs::create_dir(pc.join("probe")).unwrap();
        assert!(std::fs::write(pc.join("probe/file"), "").is_err());
        std::fs::remove_dir(pc.join("probe")).unwrap();

        let entries = dir.join("roms/pc");
        let e = install_game(&paths, &setup, &profile, &entries, &|_| {}).unwrap_err();
        assert!(
            !paths
                .native_dir()
                .join("engines/fake/bin/wine.calls")
                .exists(),
            "Wine is not called"
        );
        assert_eq!(
            e,
            "The install did not start: Vuretro cannot write to its data folder (access was refused)."
        );
        assert_eq!(std::fs::read_dir(&pc).unwrap().count(), 0, "no folder left");
        assert!(!entries.join("Road Rash.pcgame").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// DEF-012: a game that came as an archive or a disc image has no "installed" mark, and its
    /// folder (Windows, unpacked files, marks) must go as well; nothing else may.
    #[test]
    fn removing_a_game_deletes_its_whole_folder_whatever_way_it_came_and_nothing_else() {
        let dir = temp("remove-any");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let pc = paths.native_dir().join("pc");
        for id in ["megaman-x8", "roadrash", "other"] {
            std::fs::create_dir_all(pc.join(id).join("prefix")).unwrap();
            std::fs::create_dir_all(pc.join(id).join("game")).unwrap();
            std::fs::write(pc.join(id).join("unpacked"), "").unwrap();
            std::fs::write(pc.join(id).join("ready"), "D:\\A.exe\n800x600\ndesktop\n").unwrap();
        }
        // an archive
        remove_installed(&paths, Path::new("/lib/pc/MegaMan X8.zip")).unwrap();
        assert!(!pc.join("megaman-x8").exists());
        // a disc image, and a folder that holds nothing of the prefix yet
        std::fs::remove_dir_all(pc.join("roadrash/prefix")).unwrap();
        remove_installed(&paths, Path::new("/lib/pc/RoadRash.iso")).unwrap();
        assert!(!pc.join("roadrash").exists());
        // the others stay, and a game that has no folder is not an error
        assert!(pc.join("other/ready").is_file());
        remove_installed(&paths, Path::new("/lib/pc/Never Played.zip")).unwrap();
        assert!(pc.join("other/ready").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// STO-18 (found by the Tester of DEF-012): whatever a game is called, the folder that is made
    /// or deleted for it is a direct child of `native/pc`.
    #[test]
    fn a_hostile_game_name_never_gives_a_path_outside_native_pc() {
        let dir = temp("hostile");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let pc = paths.native_dir().join("pc");
        std::fs::create_dir_all(pc.join("keepme")).unwrap();
        std::fs::create_dir_all(paths.native_dir().join("outside")).unwrap();
        std::fs::write(paths.native_dir().join("outside/keep"), "mine").unwrap();
        std::fs::write(dir.join("data/keep"), "mine").unwrap();
        let long = "x".repeat(200);
        let names = [
            "..",
            ".",
            "a/b",
            "",
            "/etc/passwd",
            "/",
            "../../x.zip",
            "../outside",
            "C:\\Windows\\x.iso",
            "....//",
            "\0",
            "é ü",
            long.as_str(),
        ];
        for name in names {
            let id = game_id(Path::new(name));
            assert!(
                !id.is_empty()
                    && id
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{name:?} -> {id:?}"
            );
            assert_eq!(pc.join(&id).parent(), Some(pc.as_path()), "{name:?}");
            // as the name of the entry the app makes (`<name>.pcgame`)
            let entry = entry_name(name);
            assert!(
                !entry.contains('/') && !entry.contains('\\') && !entry.starts_with('.'),
                "{name:?} -> {entry:?}"
            );
            let file = format!("{entry}.pcgame");
            assert_eq!(Path::new(&file).components().count(), 1, "{file:?}");
            // deleting for it touches nothing outside native/pc, nor another game
            remove_installed(&paths, Path::new(name)).unwrap();
            remove_installed(&paths, Path::new(&file)).unwrap();
            assert!(pc.join("keepme").is_dir(), "{name:?}");
            assert!(
                paths.native_dir().join("outside/keep").is_file(),
                "{name:?}"
            );
            assert!(dir.join("data/keep").is_file(), "{name:?}");
            assert!(pc.is_dir(), "{name:?}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_windows_is_made_once_for_an_engine_and_copied_for_every_game() {
        let dir = temp("template");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let src = dir.join("dl");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("setup.exe"), "MZ Inno Setup").unwrap();
        let entries = dir.join("roms/pc");
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());
        for name in ["First", "Second"] {
            let profile = PcProfile {
                name: name.into(),
                window: Some("desktop".into()),
                engine: Some("fake".into()),
                ..PcProfile::default()
            };
            install_game(&paths, &src.join("setup.exe"), &profile, &entries, &log).unwrap();
        }
        // Wine made a Windows once (it opens a window and takes half a minute) ...
        let made = std::fs::read_to_string(paths.native_dir().join("templates/calls.log")).unwrap();
        assert_eq!(made.matches("wineboot").count(), 1, "{made}");
        // ... and each game has a Windows of its own, a copy, that Wine was not asked to make
        for name in ["First", "Second"] {
            let root = game_root(&paths, &entries.join(format!("{name}.pcgame")));
            assert!(root.join("prefix/system.reg").is_file(), "{name}");
            let calls = std::fs::read_to_string(root.join("calls.log")).unwrap();
            assert!(!calls.contains("wineboot"), "{name}: {calls}");
            // the links are links: C: is the drive of this game, not of the template
            let c = std::fs::read_link(root.join("prefix/dosdevices/c:")).unwrap();
            assert_eq!(c, Path::new("../drive_c"));
            // the doors to the files of the person are shut in the copy too
            assert!(root
                .join("prefix/dosdevices/z:")
                .symlink_metadata()
                .is_err());
        }
        // the size of the game is kept in its entry for the library
        let entry = std::fs::read_to_string(entries.join("Second.pcgame")).unwrap();
        let kept: serde_json::Value = serde_json::from_str(&entry).unwrap();
        assert!(kept["size"].as_u64().unwrap() > 0, "{entry}");
        assert!(said.borrow().iter().filter(|l| l.contains("once")).count() == 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_install_that_leaves_no_program_takes_back_everything_it_made() {
        let dir = temp("install-fail");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        // a stand-in that makes the environment but whose installer leaves nothing
        let wine = installing_wine(&paths, 0);
        let script = std::fs::read_to_string(&wine)
            .unwrap()
            .replace(
                "mkdir -p \"$WINEPREFIX/drive_c/Program Files/My Game\"",
                "true",
            )
            .replace("printf 'MZ' >", "true #");
        std::fs::write(&wine, script).unwrap();
        let src = dir.join("dl");
        std::fs::create_dir_all(&src).unwrap();
        // an installer of an unknown kind is run in a window: the same stand-in ends it at once
        std::fs::write(src.join("setup.exe"), "MZ unknown installer").unwrap();
        let entries = dir.join("roms/pc");
        let profile = PcProfile {
            name: "Empty".into(),
            engine: Some("fake".into()),
            ..PcProfile::default()
        };
        let err =
            install_game(&paths, &src.join("setup.exe"), &profile, &entries, &|_| {}).unwrap_err();
        assert!(err.contains("did not leave any program"), "{err}");
        let root = game_root(&paths, &entries.join("Empty.pcgame"));
        assert!(!root.exists(), "the folder of the game is gone");
        assert!(!entries.join("Empty.pcgame").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_install_says_first_which_engine_it_uses_even_when_the_engine_is_missing() {
        let dir = temp("engine-line");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let src = dir.join("dl");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("setup.exe"), "MZ unknown installer").unwrap();
        let profile = PcProfile {
            name: "G".into(),
            engine: Some("not-here".into()),
            ..PcProfile::default()
        };
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());
        let err = install_game(
            &paths,
            &src.join("setup.exe"),
            &profile,
            &dir.join("roms/pc"),
            &log,
        )
        .unwrap_err();
        assert!(err.contains("not-here"), "{err}");
        assert_eq!(said.borrow()[0], "Wine engine: not-here");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_programs_of_a_game_are_listed_with_the_likeliest_first_and_picked_files_are_mapped() {
        let dir = temp("programs");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let disc = Path::new("/roms/pc/My Game.pcgame");
        let root = game_root(&paths, disc);
        let put = |rel: &str, bytes: usize| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, vec![b'M'; bytes]).unwrap();
        };
        put("prefix/drive_c/Program Files/My Game/game.exe", 500);
        put("prefix/drive_c/Program Files/My Game/editor.exe", 900);
        put("prefix/drive_c/Program Files/My Game/unins000.exe", 2000);
        put(
            "prefix/drive_c/Program Files/Internet Explorer/iexplore.exe",
            5000,
        );
        put(
            "prefix/drive_c/Program Files (x86)/Windows NT/Accessories/wordpad.exe",
            5000,
        );
        put("prefix/drive_c/windows/notepad.exe", 5000);
        // files of a disc, for a game that runs from them
        put("game/Bin/Play.exe", 100);

        let all = list_programs(&paths, disc);
        let names: Vec<&str> = all.iter().map(|p| p.path.as_str()).collect();
        // the programs of Wine are not there; the helper is last; the biggest first among the rest
        assert_eq!(
            names,
            [
                r"C:\Program Files\My Game\editor.exe",
                r"C:\Program Files\My Game\game.exe",
                r"D:\Bin\Play.exe",
                r"C:\Program Files\My Game\unins000.exe",
            ]
        );
        assert!(all.last().unwrap().helper && !all[0].helper);

        // a file the person picked, as the path Windows has for it
        let picked = root.join("prefix/drive_c/Program Files/My Game/game.exe");
        assert_eq!(
            program_from_file(&paths, disc, &picked).unwrap(),
            r"C:\Program Files\My Game\game.exe"
        );
        let on_disc = root.join("game/Bin/Play.exe");
        assert_eq!(
            program_from_file(&paths, disc, &on_disc).unwrap(),
            r"D:\Bin\Play.exe"
        );
        // a file of the person's own is not a program of the game
        let outside = dir.join("outside.exe");
        std::fs::write(&outside, "MZ").unwrap();
        assert!(program_from_file(&paths, disc, &outside)
            .unwrap_err()
            .contains("inside the game"));
        assert!(program_from_file(&paths, disc, &dir.join("nothing.exe")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_size_and_the_scaling_that_the_person_chose_make_the_ini_of_the_window() {
        let none = PcProfile::default();
        assert!(
            display_ini(&none, false).is_none(),
            "nothing chosen: the game keeps its file"
        );
        // a game that was installed gets a window that fits its picture
        let own = display_ini(&none, true).unwrap();
        assert!(
            own.contains("width=0\nheight=0") && own.contains("renderer=gdi"),
            "{own}"
        );
        assert!(
            !own.contains("adjmouse"),
            "what is not scaled needs no help for the mouse: {own}"
        );

        let big = PcProfile {
            size: Some("1280x960".into()),
            scaling: Some("smooth".into()),
            ..PcProfile::default()
        };
        let ini = display_ini(&big, false).unwrap();
        assert!(ini.contains("width=1280\nheight=960"), "{ini}");
        assert!(ini.contains("renderer=opengl") && ini.contains("maintas=true"));
        assert!(
            ini.contains("adjmouse=true"),
            "the mouse follows the picture"
        );

        // the proportions may be let go, and the scaling made plain
        let stretched = PcProfile {
            keep_aspect: Some(false),
            scaling: Some("basic".into()),
            ..PcProfile::default()
        };
        let ini = display_ini(&stretched, false).unwrap();
        assert!(ini.contains("maintas=false") && ini.contains("renderer=gdi"));
        assert!(!ini.contains("adjmouse"));
        assert!(
            ini.contains("width=0\nheight=0"),
            "the size of the game when none was chosen: {ini}"
        );
    }

    #[test]
    fn the_size_that_was_chosen_reaches_the_desktop_and_the_ini_of_a_game_with_a_frame() {
        let dir = temp("display");
        std::fs::write(dir.join("ddraw.dll"), "MZ").unwrap();
        std::fs::write(dir.join("ddraw.ini"), "[ddraw]\nwidth=1200\nheight=900\n").unwrap();
        let mut ready = Ready {
            program: "C:\\g.exe".into(),
            size: "800x600".into(),
            mode: "framed".into(),
            marks: vec![],
        };
        let profile = PcProfile {
            size: Some("1024x768".into()),
            ..PcProfile::default()
        };
        assert!(apply_display(&profile, &dir, &mut ready), "ready changed");
        assert_eq!(ready.size, "1024x768");
        let ini = std::fs::read_to_string(dir.join("ddraw.ini")).unwrap();
        assert!(ini.contains("width=1024\nheight=768"), "{ini}");
        // again: nothing changes
        assert!(!apply_display(&profile, &dir, &mut ready));

        // a game without a frame has no ini written, but its desktop has the size
        let bare = temp("display-bare");
        let mut desktop = Ready {
            program: "C:\\g.exe".into(),
            size: "800x600".into(),
            mode: "desktop".into(),
            marks: vec![],
        };
        assert!(apply_display(&profile, &bare, &mut desktop));
        assert_eq!(desktop.size, "1024x768");
        assert!(!bare.join("ddraw.ini").exists());
        // no choice about the size: the size of the desktop is left as it is, and a game that was
        // installed gets the window that fits its picture
        let mut same = ready.clone();
        same.marks.push("installed".into());
        assert!(!apply_display(&PcProfile::default(), &dir, &mut same));
        assert_eq!(same.size, "1024x768");
        let ini = std::fs::read_to_string(dir.join("ddraw.ini")).unwrap();
        assert!(ini.contains("width=0\nheight=0"), "{ini}");
        std::fs::remove_dir_all(dir).unwrap();
        std::fs::remove_dir_all(bare).unwrap();
    }

    #[test]
    fn a_name_that_is_taken_is_followed_by_a_number() {
        let dir = temp("unique");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let entries = dir.join("roms/pc");
        assert_eq!(unique_name(&paths, &entries, "Game"), "Game");
        // a game in the library
        std::fs::create_dir_all(&entries).unwrap();
        std::fs::write(entries.join("Game.pcgame"), "{}").unwrap();
        assert_eq!(unique_name(&paths, &entries, "Game"), "Game 2");
        // one that left its Windows behind, though its file is gone
        std::fs::create_dir_all(game_root(&paths, &entries.join("Game 2.pcgame"))).unwrap();
        assert_eq!(unique_name(&paths, &entries, "Game"), "Game 3");
        assert_eq!(unique_name(&paths, &entries, "Other"), "Other");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Needs a real Wine (`VURETRO_WINE`) and a real installer (`VURETRO_TEST_INSTALLER`): installs
    /// the game into a folder of its own in the temp folder, and says how long each step took.
    /// `cargo test -p vuretro-library installs_a_real_game -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn installs_a_real_game_from_its_installer() {
        let file = PathBuf::from(std::env::var("VURETRO_TEST_INSTALLER").unwrap());
        let dir = temp("real-install");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let entries = dir.join("roms/pc");
        let profile = PcProfile {
            name: "Real Game".into(),
            ..PcProfile::default()
        };
        let t = std::time::Instant::now();
        let done = install_game(&paths, &file, &profile, &entries, &|l| {
            println!("[{:>4}s] {l}", t.elapsed().as_secs())
        })
        .unwrap();
        println!("took {:?}", t.elapsed());
        println!("{done:#?}");
        let root = game_root(&paths, &entries.join("Real Game.pcgame"));
        let program = root
            .join("prefix/drive_c")
            .join(done.program.trim_start_matches("C:\\").replace('\\', "/"));
        assert!(
            program.is_file(),
            "the program is there: {}",
            program.display()
        );
        assert!(entries.join("Real Game.pcgame").is_file());
        assert!(t.elapsed().as_secs() < 400, "it did not hang");
        println!("kept in {}", dir.display());
    }

    #[test]
    fn a_setup_exe_takes_the_name_of_its_folder() {
        assert_eq!(
            name_of_installer(Path::new("/Volumes/YUGI_POC_YUGI/setup.exe")),
            "YUGI POC YUGI"
        );
        assert_eq!(name_of_installer(Path::new("/dl/Install.EXE")), "dl");
        assert_eq!(
            name_of_installer(Path::new("/dl/Real_Game_1.2.exe")),
            "Real Game 1 2"
        );
        // nothing to go on: the file's own name is kept
        assert_eq!(name_of_installer(Path::new("setup.exe")), "setup");
    }

    /// A stand-in for Wine whose server never finishes waiting, as one with the servers of an
    /// installer still running; it writes what it is asked to into the file in the script.
    #[cfg(unix)]
    fn waiting_server(dir: &Path) -> (WineEnv, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("wine"), "#!/bin/sh\nexit 0\n").unwrap();
        let log_file = dir.join("calls.log");
        std::fs::write(
            bin.join("wineserver"),
            format!(
                "#!/bin/sh\necho \"$@\" >> \"{}\"\nif [ \"$1\" = \"-w\" ]; then sleep 30; fi\n",
                log_file.display()
            ),
        )
        .unwrap();
        for f in ["wine", "wineserver"] {
            std::fs::set_permissions(bin.join(f), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let prefix = dir.join("prefix");
        std::fs::create_dir_all(prefix.join("drive_c")).unwrap();
        (
            WineEnv {
                wine: bin.join("wine"),
                prefix,
                extra: Vec::new(),
            },
            log_file,
        )
    }

    #[cfg(unix)]
    fn ms(n: u64) -> std::time::Duration {
        std::time::Duration::from_millis(n)
    }

    #[cfg(unix)]
    #[test]
    fn once_the_game_is_there_and_nothing_is_written_the_servers_that_are_left_are_ended() {
        let dir = temp("settle-game");
        let (env, calls) = waiting_server(&dir);
        let drive_c = env.prefix.join("drive_c");
        let before = programs_under(&drive_c);
        // the installer, in the background: its helper first, then the game
        let writer = {
            let drive_c = drive_c.clone();
            std::thread::spawn(move || {
                std::fs::create_dir_all(drive_c.join("Common Files/InstallShield")).unwrap();
                std::fs::write(drive_c.join("Common Files/InstallShield/IDriver.exe"), "MZ")
                    .unwrap();
                std::thread::sleep(ms(700));
                std::fs::create_dir_all(drive_c.join("Games/G")).unwrap();
                std::fs::write(drive_c.join("Games/G/game.exe"), "MZ").unwrap();
            })
        };
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());
        let settle = Settle {
            quiet_with_game: ms(800),
            quiet_without_game: std::time::Duration::from_secs(60),
            limit: std::time::Duration::from_secs(60),
            report_every: ms(300),
        };
        let t = std::time::Instant::now();
        wait_for_wine_for(&env, &before, settle, &log);
        writer.join().unwrap();
        assert!(
            t.elapsed().as_secs() < 10,
            "it did not wait for the 60 seconds of the helpers"
        );
        assert!(
            t.elapsed() >= ms(1400),
            "it waited for the game, then for the quiet: {:?}",
            t.elapsed()
        );
        let calls = std::fs::read_to_string(&calls).unwrap();
        assert!(calls.contains("-w") && calls.contains("-k"), "{calls}");
        assert!(said.borrow().iter().any(|l| l.contains("servers")));
        assert!(
            said.borrow().iter().any(|l| l.contains("Still installing")),
            "the person is told that it goes on: {:?}",
            said.borrow()
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn without_the_game_it_is_the_long_wait_that_counts_not_the_short_one() {
        let dir = temp("settle-nogame");
        let (env, _) = waiting_server(&dir);
        let drive_c = env.prefix.join("drive_c");
        // a helper only: this is an installer that has not done its work yet
        std::fs::create_dir_all(drive_c.join("Common Files")).unwrap();
        std::fs::write(drive_c.join("Common Files/IDriver.exe"), "MZ").unwrap();
        let before = std::collections::BTreeMap::new();
        let settle = Settle {
            quiet_with_game: ms(200),
            quiet_without_game: ms(1500),
            limit: std::time::Duration::from_secs(60),
            report_every: std::time::Duration::from_secs(60),
        };
        let t = std::time::Instant::now();
        wait_for_wine_for(&env, &before, settle, &|_| {});
        assert!(
            t.elapsed() >= ms(1400),
            "the short quiet did not end it: {:?}",
            t.elapsed()
        );
        assert!(t.elapsed().as_secs() < 10);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_engine_of_an_installer_is_a_helper_and_a_game_is_not() {
        for helper in [
            "/c/Program Files (x86)/Common Files/InstallShield/Driver/8/Intel 32/IDriver.exe",
            "/c/Games/G/unins000.exe",
            "/c/Games/G/Setup.exe",
            "/c/Games/G/vcredist_x86.exe",
            "/c/users/me/AppData/Roaming/Microsoft/Installer/{3571656A}/NewShortcut1.exe",
        ] {
            assert!(is_helper(Path::new(helper)), "{helper}");
        }
        for game in [
            "/c/Program Files/KONAMI/Yugi/yugi_pc.exe",
            "/c/Games/Doom/doom95.exe",
        ] {
            assert!(!is_helper(Path::new(game)), "{game}");
        }
        let before = std::collections::BTreeMap::new();
        let helper_only: std::collections::BTreeMap<PathBuf, u64> =
            [(PathBuf::from("/c/Common Files/IDriver.exe"), 9)].into();
        assert!(
            !has_game(&before, &helper_only),
            "only the engine of the installer: not done"
        );
        let with_game: std::collections::BTreeMap<PathBuf, u64> = [
            (PathBuf::from("/c/Common Files/IDriver.exe"), 9),
            (PathBuf::from("/c/G/game.exe"), 3),
        ]
        .into();
        assert!(has_game(&before, &with_game));
        // the game is the one chosen though the helper is the bigger
        assert_eq!(
            choose_installed(&before, &with_game, "Whatever").unwrap(),
            PathBuf::from("/c/G/game.exe")
        );
    }

    #[test]
    fn the_size_of_what_is_in_a_windows_changes_when_something_is_written() {
        let dir = temp("activity");
        assert_eq!(activity(&dir), (0, 0));
        std::fs::create_dir_all(dir.join("a/b")).unwrap();
        std::fs::write(dir.join("a/b/x"), "12345").unwrap();
        assert_eq!(activity(&dir), (1, 5));
        std::fs::write(dir.join("y"), "1").unwrap();
        assert_eq!(activity(&dir), (2, 6));
        assert_eq!(activity(&dir.join("nothing")), (0, 0));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_tools_of_wine_are_a_known_set_and_the_folders_are_those_that_exist() {
        assert_eq!(tool_args("registry"), Some(&["regedit"][..]));
        assert_eq!(tool_args("config"), Some(&["winecfg"][..]));
        assert_eq!(tool_args("console"), Some(&["start", "cmd"][..]));
        assert_eq!(tool_args("tasks"), Some(&["taskmgr"][..]));
        assert!(tool_args("rm -rf").is_none());

        let dir = temp("tools");
        let paths = Paths::new(dir.to_str().unwrap());
        let disc = Path::new("/x/My Game.iso");
        assert!(
            tool_folder(&paths, disc, "c-drive").is_none(),
            "nothing before the game is set up"
        );
        let root = paths.native_dir().join("pc/my-game");
        std::fs::create_dir_all(root.join("prefix/drive_c")).unwrap();
        std::fs::create_dir_all(root.join("game")).unwrap();
        assert_eq!(
            tool_folder(&paths, disc, "c-drive"),
            Some(root.join("prefix/drive_c"))
        );
        assert_eq!(tool_folder(&paths, disc, "game"), Some(root.join("game")));
        // no `game` folder (a game from an installer): the folder of its program
        std::fs::remove_dir(root.join("game")).unwrap();
        assert!(tool_folder(&paths, disc, "game").is_none());
        std::fs::create_dir_all(root.join("prefix/drive_c/Games/X")).unwrap();
        Ready {
            program: "C:\\Games\\X\\X.EXE".into(),
            size: "800x600".into(),
            mode: "desktop".into(),
            marks: vec![],
        }
        .write(&root.join("ready"))
        .unwrap();
        assert_eq!(
            tool_folder(&paths, disc, "game"),
            Some(root.join("prefix/drive_c/Games/X"))
        );
        assert_eq!(tool_folder(&paths, disc, "data"), Some(root.clone()));
        assert!(tool_folder(&paths, disc, "../etc").is_none());
        // other drives: only those that lead to a folder, never C: twice, never a bad letter.
        // Only where Wine is (a name with a colon cannot be made on Windows).
        if cfg!(unix) {
            let dev = root.join("prefix/dosdevices");
            std::fs::create_dir_all(dev.join("r:")).unwrap();
            std::fs::create_dir_all(dev.join("c:")).unwrap();
            std::fs::write(dev.join("d:"), "").unwrap();
            assert_eq!(pc_drives(&paths, disc), vec!["r".to_string()]);
            assert_eq!(tool_folder(&paths, disc, "drive:R"), Some(dev.join("r:")));
            assert!(tool_folder(&paths, disc, "drive:zz").is_none());
            assert!(tool_folder(&paths, disc, "drive:q").is_none());
        }
        // an unknown tool is refused whatever else; a game with no Windows of its own is not
        // given one just to look into it
        assert!(run_tool(&paths, disc, "rm -rf")
            .unwrap_err()
            .contains("not a tool"));
        if !cfg!(windows) {
            let err = run_tool(&paths, Path::new("/x/Other.iso"), "registry").unwrap_err();
            assert!(err.contains("Wine") || err.contains("Play"), "{err}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_files_of_a_game_are_copied_from_its_folder_or_from_the_whole_disc() {
        let disc = temp("disc");
        std::fs::create_dir_all(disc.join("RoadRash/DATA")).unwrap();
        std::fs::write(disc.join("RoadRash/ROADRASH.EXE"), "exe").unwrap();
        std::fs::write(disc.join("RoadRash/DATA/X.BIN"), "x").unwrap();
        std::fs::create_dir_all(disc.join("SETUP")).unwrap();
        std::fs::write(disc.join("SETUP/OTHER.DLL"), "no").unwrap();
        let dest = temp("dest");
        assert_eq!(
            copy_root(&disc, "ROADRASH", &dest.join("g"), &|_| {}).unwrap(),
            2
        );
        assert!(dest.join("g/DATA/X.BIN").is_file());
        assert!(!dest.join("g/SETUP").exists(), "only the game's own folder");
        // the whole disc
        let dest2 = temp("dest2");
        assert_eq!(copy_root(&disc, "", &dest2.join("g"), &|_| {}).unwrap(), 3);
        assert!(dest2.join("g/SETUP/OTHER.DLL").is_file());
        // a folder that is not there
        assert!(copy_root(&disc, "NOPE", &dest2.join("h"), &|_| {}).is_err());
        for d in [disc, dest, dest2] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    #[test]
    fn a_file_that_is_not_a_disc_image_is_refused() {
        let dir = temp("notiso");
        let file = dir.join("x.iso");
        std::fs::write(&file, vec![0u8; 40 * 2048]).unwrap();
        assert!(copy_root(&file, "", &dir.join("g"), &|_| {}).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Needs a real Wine (`VURETRO_WINE`) and the game's disc image (`VURETRO_ROADRASH_ISO`):
    /// `cargo test -p vuretro-library prepares_the_real_game -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn prepares_the_real_game() {
        let iso = PathBuf::from(std::env::var("VURETRO_ROADRASH_ISO").unwrap());
        let dir = temp("real");
        let paths = Paths::new(dir.to_str().unwrap());
        assert!(ready(&paths));
        let spec = prepare(&paths, &iso, None, &|l| println!("{l}")).unwrap();
        println!("{spec:?}");
        assert!(spec.cwd.unwrap().join("ROADRASH.EXE").is_file());
        // the second time it is only found again
        let t = std::time::Instant::now();
        prepare(&paths, &iso, None, &|_| {}).unwrap();
        assert!(t.elapsed().as_secs() < 2);
        println!("kept in {}", dir.display());
    }

    #[test]
    fn the_program_of_a_disc_is_the_one_autorun_names_or_the_only_one() {
        let d = temp("prog");
        std::fs::create_dir_all(d.join("Bin")).unwrap();
        std::fs::write(d.join("Bin/Play.EXE"), "x").unwrap();
        std::fs::write(d.join("SETUP.EXE"), "x").unwrap();
        std::fs::write(d.join("OTHER.EXE"), "x").unwrap();
        // two programs and no autorun: not guessed
        let err = find_program(&d).unwrap_err();
        assert!(
            err.contains("OTHER.EXE") && err.contains("SETUP.EXE"),
            "{err}"
        );
        // autorun names one, in any letter case and with arguments
        std::fs::write(
            d.join("AUTORUN.INF"),
            "[autorun]\r\nOpen=bin\\play.exe /go\r\n",
        )
        .unwrap();
        assert_eq!(find_program(&d).unwrap(), "D:\\Bin\\Play.EXE");
        std::fs::remove_file(d.join("AUTORUN.INF")).unwrap();
        std::fs::remove_file(d.join("OTHER.EXE")).unwrap();
        assert_eq!(find_program(&d).unwrap(), "D:\\SETUP.EXE");
        std::fs::remove_dir_all(&d).unwrap();
        let empty = temp("noprog");
        assert!(find_program(&empty).is_err());
        std::fs::remove_dir_all(empty).unwrap();
    }

    #[test]
    fn a_whole_disc_folder_is_copied_for_any_game() {
        let disc = temp("whole");
        std::fs::create_dir_all(disc.join("DATA")).unwrap();
        std::fs::write(disc.join("GAME.EXE"), "x").unwrap();
        std::fs::write(disc.join("DATA/A.DAT"), "x").unwrap();
        let dest = temp("whole-dest");
        assert_eq!(copy_root(&disc, "", &dest.join("g"), &|_| {}).unwrap(), 2);
        assert!(dest.join("g/DATA/A.DAT").is_file());
        for d in [disc, dest] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    /// Needs the network and a Wine (`VURETRO_WINE`): a game set up before the window frame
    /// existed gets cnc-ddraw (checked against its SHA-256) without being set up again.
    #[test]
    #[ignore]
    fn a_game_set_up_earlier_gets_the_window_frame() {
        let dir = temp("upgrade");
        let paths = Paths::new(dir.to_str().unwrap());
        let root = paths.native_dir().join("pc").join("g");
        std::fs::create_dir_all(root.join("game")).unwrap();
        std::fs::write(root.join("ready"), "D:\\X.EXE\n640x480\n").unwrap();
        let spec = prepare(&paths, Path::new("/x/g.iso"), None, &|l| println!("{l}")).unwrap();
        assert_eq!(spec.args, ["D:\\X.EXE"]);
        assert!(root.join("game/ddraw.dll").metadata().unwrap().len() > 100_000);
        assert!(std::fs::read_to_string(root.join("game/ddraw.ini"))
            .unwrap()
            .contains("width=960"));
        assert!(std::fs::read_to_string(root.join("ready"))
            .unwrap()
            .ends_with("framed\n"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A game set up before the app icon was used gets it (`VURETRO_ICON_RGBA`: 256x256 RGBA
    /// bytes; `VURETRO_DATA` and `VURETRO_ROADRASH_ISO` as for the other ignored tests).
    #[test]
    #[ignore]
    fn the_app_icon_reaches_the_program_of_a_game_set_up_earlier() {
        let icon = std::fs::read(std::env::var("VURETRO_ICON_RGBA").unwrap()).unwrap();
        let paths = Paths::new(std::env::var("VURETRO_DATA").unwrap());
        let iso = PathBuf::from(std::env::var("VURETRO_ROADRASH_ISO").unwrap());
        prepare(&paths, &iso, Some(&icon), &|l| println!("{l}")).unwrap();
        let ready = std::fs::read_to_string(paths.native_dir().join("pc/roadrash/ready")).unwrap();
        assert!(ready.ends_with("rev-3\n"), "{ready}");
    }

    #[test]
    fn the_icon_of_a_games_program_is_replaced_in_the_copy_and_a_bad_one_is_left_alone() {
        let game = temp("any-icon");
        std::fs::create_dir_all(game.join("Bin")).unwrap();
        std::fs::write(game.join("Bin/Play.EXE"), crate::pe_icon::tests::program()).unwrap();
        let lines = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| lines.borrow_mut().push(l.to_string());
        let generic = Recipe::generic();
        let before = std::fs::read(game.join("Bin/Play.EXE")).unwrap();
        // the path on the CD drive is matched without regard to letter case
        let exe = generic.program_in_game(&game, "D:\\bin\\play.exe").unwrap();
        patch_program(&exe, &generic, None, true, &log);
        let after = std::fs::read(game.join("Bin/Play.EXE")).unwrap();
        assert!(
            after.len() > before.len(),
            "a section with the icon was added"
        );
        assert!(lines.borrow().is_empty());
        assert!(!game.join("Bin/Play.part").exists(), "no leftover");
        // a file that is not a program is left as it was, and the log says so
        std::fs::write(game.join("Bad.EXE"), b"not a program").unwrap();
        patch_program(&game.join("Bad.EXE"), &generic, None, true, &log);
        assert_eq!(
            std::fs::read(game.join("Bad.EXE")).unwrap(),
            b"not a program"
        );
        assert_eq!(lines.borrow().len(), 1);
        std::fs::remove_dir_all(game).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_icon_is_kept_before_the_recipe_patch_and_still_given_after_it() {
        let dir = temp("icon-before-patch");
        let paths = Paths::new(dir.join("data"));
        let (env, _calls) = fake_wine(&dir, 0);
        let game = dir.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(
            game.join("Play.EXE"),
            crate::pe_icon::fixtures::usable_program(),
        )
        .unwrap();
        let mut recipe = Recipe::generic();
        recipe.program = Some("D:\\Play.EXE".into());
        let disc = dir.join("roms/Some Game.pcgame");
        let log = |_: &str| {};
        apply_recipe(&paths, &env, &recipe, &disc, &game, None, &log).unwrap();
        // the program now carries the app's icon...
        let patched = std::fs::read(game.join("Play.EXE")).unwrap();
        assert!(crate::pe_icon::is_app_patched(&patched));
        // ...and the icon of the game was kept first, under the name of its entry
        let kept = std::fs::read(paths.icon_file(&disc)).unwrap();
        assert!(!kept.is_empty(), "the original icon, kept before the patch");
        assert_eq!(
            crate::adapters::pc_art::cached_icon(&paths, &disc),
            Some(kept.clone())
        );
        // asking again for the icon of the patched program gives the same bytes
        let exe = game.join("Play.EXE");
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(&exe)
            .unwrap()
            .set_modified(later)
            .unwrap();
        let source = crate::adapters::pc_art::ExeSource::Host {
            id: "g".into(),
            exe: exe.clone(),
        };
        std::fs::create_dir_all(paths.icon_file(Path::new("native:g")).parent().unwrap()).unwrap();
        std::fs::copy(
            paths.icon_file(&disc),
            paths.icon_file(Path::new("native:g")),
        )
        .unwrap();
        std::fs::File::options()
            .write(true)
            .open(paths.icon_file(Path::new("native:g")))
            .unwrap()
            .set_modified(later - std::time::Duration::from_secs(30))
            .unwrap();
        assert_eq!(
            crate::adapters::pc_art::icon_for(&paths, &source),
            Some(kept)
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_patched_program_with_nothing_kept_gives_no_icon_and_the_original_is_not_guessed() {
        let dir = temp("icon-after-patch");
        let paths = Paths::new(dir.join("data"));
        let exe = dir.join("Play.EXE");
        std::fs::write(&exe, crate::pe_icon::tests::program()).unwrap();
        patch_program(&exe, &Recipe::generic(), None, true, &|_| {});
        let source = crate::adapters::pc_art::ExeSource::Host {
            id: "g".into(),
            exe,
        };
        assert_eq!(crate::adapters::pc_art::icon_for(&paths, &source), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_program_of_a_set_up_game_is_found_from_its_entry() {
        let dir = temp("game-exe");
        let paths = Paths::new(dir.join("data"));
        let entry = dir.join("roms/Win Game.pcgame");
        let root = game_root(&paths, &entry);
        let bin = root.join("prefix/drive_c/Games/Win");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("Win.exe"), b"x").unwrap();
        assert_eq!(game_exe(&paths, &entry), None, "not set up yet");
        std::fs::write(
            root.join("ready"),
            "C:\\games\\win\\WIN.EXE\n800x600\nframed\n",
        )
        .unwrap();
        assert_eq!(game_exe(&paths, &entry), Some(bin.join("Win.exe")));
        std::fs::write(root.join("ready"), "C:\\gone.exe\n800x600\nframed\n").unwrap();
        assert_eq!(game_exe(&paths, &entry), None, "the program is not there");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_ready_file_is_read_and_written_and_an_old_one_is_road_rash_at_revision_3() {
        let dir = temp("ready");
        let file = dir.join("ready");
        // as written before recipes were data: the program, the screen, the mode, one mark
        std::fs::write(
            &file,
            "D:\\RoadRash\\ROADRASH.EXE\n640x480\nframed\npatched-3\n",
        )
        .unwrap();
        let r = Ready::read(&file).unwrap();
        assert!(r.framed());
        assert_eq!(r.recipe().unwrap().id, "road-rash");
        assert_eq!(r.revision(), 3);
        // set up again with the recipe now: its own marks replace the old one
        let mut r = r;
        r.set_recipe(pc_recipes::by_id("road-rash"));
        assert_eq!(r.marks, ["recipe:road-rash", "rev-3"]);
        r.write(&file).unwrap();
        let again = Ready::read(&file).unwrap();
        assert_eq!(again.revision(), 3);
        assert_eq!(again.program, "D:\\RoadRash\\ROADRASH.EXE");
        // a game that no recipe knows has no recipe and revision 0
        std::fs::write(&file, "D:\\GAME.EXE\n800x600\ndesktop\n").unwrap();
        let g = Ready::read(&file).unwrap();
        assert!(g.recipe().is_none());
        assert_eq!(g.revision(), 0);
        // a file with fewer than two lines is no state at all
        std::fs::write(&file, "D:\\GAME.EXE\n").unwrap();
        assert!(Ready::read(&file).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Prepares (or finds again) the game in a data folder (`VURETRO_DATA`) from its disc image,
    /// and says how to start it: for trying a game that was set up earlier.
    #[test]
    #[ignore]
    fn prepares_the_game_in_a_data_folder() {
        let paths = Paths::new(std::env::var("VURETRO_DATA").unwrap());
        let iso = PathBuf::from(std::env::var("VURETRO_ROADRASH_ISO").unwrap());
        let spec = prepare(&paths, &iso, None, &|l| println!("{l}")).unwrap();
        println!("SPEC {spec:?}");
    }

    #[test]
    fn a_path_on_the_cd_drive_is_changed_to_the_drive_that_is_really_used() {
        assert_eq!(
            pc_recipes::on_cd_drive("D:\\RoadRash\\X.EXE"),
            "R:\\RoadRash\\X.EXE"
        );
        assert_eq!(pc_recipes::on_cd_drive("d:\\x.exe"), "R:\\x.exe");
        assert_eq!(pc_recipes::on_cd_drive("C:\\x.exe"), "C:\\x.exe");
        assert_eq!(pc_recipes::on_cd_drive("explorer"), "explorer");
        assert_eq!(
            pc_recipes::on_cd_drive("/desktop=Game,800x600"),
            "/desktop=Game,800x600"
        );
        assert_eq!(pc_recipes::drive_command()[4], "r:");
    }

    #[test]
    fn dxvk_is_a_override_of_the_direct3d_libraries_only_when_the_game_asks_for_it() {
        let wine = Path::new("/opt/wine/bin/wine");
        let root = Path::new("/data/pc/g");
        let overrides = |s: &NativeSpec| {
            s.env
                .iter()
                .find(|(k, _)| k == "WINEDLLOVERRIDES")
                .unwrap()
                .1
                .clone()
        };
        let plain = spec(wine, root, "R:\\G.EXE", "800x600", &launch(true, false));
        assert!(!overrides(&plain).contains("d3d11"));
        let dxvk = spec(wine, root, "R:\\G.EXE", "800x600", &launch(true, true));
        assert_eq!(
            overrides(&dxvk),
            "mscoree,mshtml=;ddraw=n,b;d3d11,d3d10core,dxgi=n,b"
        );
        let on_desktop = spec(wine, root, "R:\\G.EXE", "800x600", &launch(false, true));
        assert_eq!(
            overrides(&on_desktop),
            "mscoree,mshtml=;d3d11,d3d10core,dxgi=n,b"
        );
    }

    #[test]
    fn a_dxmt_game_on_a_virtual_desktop_is_given_to_explorer_without_cmd() {
        let mut l = launch(false, false);
        l.dxmt = true;
        let s = spec(
            Path::new("/e/bin/wine"),
            Path::new("/data/pc/g"),
            "C:\\Program Files (x86)\\G\\G.EXE",
            "1280x800",
            &l,
        );
        assert_eq!(
            s.args,
            [
                "explorer",
                "/desktop=Game,1280x800",
                "C:\\Program Files (x86)\\G\\G.EXE"
            ]
        );
    }

    #[test]
    fn dxmt_overrides_dxgi_too() {
        let (wine, root) = (Path::new("/w/wine"), Path::new("/g"));
        let mut l = launch(false, false);
        l.dxmt = true;
        let s = spec(wine, root, "R:\\G.EXE", "800x600", &l);
        let o = s.env.iter().find(|(k, _)| k == "WINEDLLOVERRIDES").unwrap();
        assert_eq!(o.1, "mscoree,mshtml=;d3d11,d3d10core,dxgi=n,b");
        let (rel, mark) = dxvk_for("dxmt").unwrap();
        assert_eq!(mark, "dxmt");
        assert!(rel.dlls.contains(&"winemetal.dll") && rel.dlls.contains(&"dxgi.dll"));
        assert_eq!(rel.sha256.len(), 64);
    }

    #[test]
    fn dxvk_for_direct3d_9_is_an_override_of_d3d9_alone() {
        let (wine, root) = (Path::new("/w/wine"), Path::new("/g"));
        let mut l = launch(false, false);
        l.dxvk9 = true;
        let s = spec(wine, root, "R:\\G.EXE", "800x600", &l);
        let o = s.env.iter().find(|(k, _)| k == "WINEDLLOVERRIDES").unwrap();
        assert_eq!(o.1, "mscoree,mshtml=;d3d9=n,b");
        assert_eq!(dxvk_for("dxvk9").unwrap().0.dlls, ["d3d9.dll"]);
        assert_eq!(dxvk_for("dxvk9").unwrap().1, "dxvk9");
        assert_eq!(dxvk_for("dxvk9").unwrap().0.dlls, ["d3d9.dll"]);
        assert!(dxvk_for("wined3d").is_none());
    }

    /// A made-up engine, releases and a game's Windows for the changes of renderer (REN-04). Every
    /// file holds a text that says whose it is.
    struct Renderers {
        dir: PathBuf,
        paths: Paths,
        env: WineEnv,
        ready: Ready,
    }

    impl Renderers {
        const KINDS: [(&'static str, &'static str); 2] =
            [("x86_64-windows", "system32"), ("i386-windows", "syswow64")];

        fn new(name: &str) -> Renderers {
            let dir = temp(name);
            let paths = Paths::new(dir.join("data"));
            let game = Renderers {
                env: WineEnv {
                    wine: dir.join("engine/bin/wine"),
                    prefix: dir.join("prefix"),
                    extra: Vec::new(),
                },
                ready: Ready {
                    program: "C:\\g.exe".into(),
                    size: "800x600".into(),
                    mode: "desktop".into(),
                    marks: Vec::new(),
                },
                paths,
                dir,
            };
            let wine = ["d3d9.dll", "d3d10core.dll", "d3d11.dll", "dxgi.dll"];
            for (arch, folder) in Self::KINDS {
                game.fill(&game.dir.join("engine/lib/wine").join(arch), &wine, "wine");
                game.fill(&game.windows(folder), &wine, "wine");
            }
            std::fs::create_dir_all(game.dir.join("engine/lib/wine/x86_64-unix")).unwrap();
            for (rel, text) in [(&DXVK, "dxvk"), (&DXVK9, "dxvk9"), (&DXMT, "dxmt")] {
                let release = game.paths.native_dir().join("wine").join(rel.dir);
                game.fill(&release.join(rel.x64), rel.dlls, text);
                game.fill(&release.join(rel.x32), rel.dlls, text);
                if let Some(lib) = rel.unix_lib {
                    std::fs::create_dir_all(release.join(lib).parent().unwrap()).unwrap();
                    std::fs::write(release.join(lib), "so").unwrap();
                }
            }
            game
        }

        fn fill(&self, dir: &Path, names: &[&str], text: &str) {
            std::fs::create_dir_all(dir).unwrap();
            let kind = dir.file_name().unwrap().to_string_lossy();
            let bits = if ["x64", "x86_64-windows", "system32"].contains(&&*kind) {
                64
            } else {
                32
            };
            for name in names {
                std::fs::write(dir.join(name), format!("{text}{bits}")).unwrap();
            }
        }

        fn windows(&self, folder: &str) -> PathBuf {
            self.env.prefix.join("drive_c/windows").join(folder)
        }

        /// Start the game with this renderer, as far as its libraries are concerned.
        fn play(&mut self, renderer: &str) {
            let done = self.done();
            change_renderer(
                &self.paths,
                &self.env,
                renderer,
                &mut self.ready,
                &done,
                &|_| {},
            );
        }

        /// The change of renderer alone, with these releases. It has to work.
        fn change(&mut self, renderer: &str) -> Vec<Outcome> {
            let (outcomes, error) = self.settle(renderer, Ok);
            assert_eq!(error, None, "{renderer}");
            assert_eq!(renderer_files::failure(&outcomes), None, "{renderer}");
            outcomes
        }

        /// `fetch` is given what a fetch that works would give.
        fn settle(
            &mut self,
            renderer: &str,
            fetch: impl FnOnce(Vec<RendererSource>) -> Result<Vec<RendererSource>, String>,
        ) -> (Vec<Outcome>, Option<String>) {
            let folders = library_folders(&self.paths, &self.env.wine, &self.env.prefix);
            let sources = match dxvk_for(renderer) {
                Some((rel, _)) => {
                    let release = self.paths.native_dir().join("wine").join(rel.dir);
                    [("system32", rel.x64), ("syswow64", rel.x32)]
                        .map(|(folder, bits)| RendererSource {
                            folder,
                            from: release.join(bits),
                            names: rel.dlls.to_vec(),
                        })
                        .into()
                }
                None => vec![RendererSource {
                    folder: "system32",
                    from: gptk::libraries(&self.paths),
                    names: vec!["d3d11.dll", "dxgi.dll"],
                }],
            };
            let done = self.done();
            settle_renderer(
                &folders,
                renderer,
                &mut self.ready,
                &done,
                || fetch(sources),
                &|_| {},
            )
        }

        fn done(&self) -> PathBuf {
            self.dir.join("ready")
        }

        /// The lines of the file `ready` about renderers; the same as in memory.
        fn marks(&self) -> Vec<String> {
            let ready = Ready::read(&self.done()).unwrap();
            assert_eq!(ready.marks, self.ready.marks);
            let mut marks = ready.marks;
            marks.retain(|m| !m.starts_with("lib:"));
            marks
        }

        /// Nothing more to do: no library, no mark and no fetch.
        fn is_settled(&mut self, renderer: &str) {
            let ready = std::fs::read(self.done()).unwrap();
            let times = |game: &Renderers| -> Vec<_> {
                ["system32", "syswow64"]
                    .iter()
                    .filter_map(|f| std::fs::read_dir(game.windows(f)).ok())
                    .flatten()
                    .map(|e| e.unwrap())
                    .map(|e| (e.path(), e.metadata().unwrap().modified().unwrap()))
                    .collect()
            };
            let before = times(self);
            let done = self.settle(renderer, |_| panic!("fetched"));
            assert_eq!(done, (Vec::new(), None));
            assert_eq!(times(self), before);
            assert_eq!(std::fs::read(self.done()).unwrap(), ready);
        }

        /// Make the engine one of the app's, with a copy that has DXMT's libraries. Gives Wine's
        /// program in the engine and in the copy.
        fn with_a_copy_for_dxmt(&self) -> (PathBuf, PathBuf) {
            let engine = engines::engines_dir(&self.paths).join("mine");
            std::fs::create_dir_all(engine.parent().unwrap()).unwrap();
            std::fs::rename(self.dir.join("engine"), &engine).unwrap();
            std::fs::create_dir_all(engine.join("bin")).unwrap();
            std::fs::write(engine.join("bin/wine"), "").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = std::fs::Permissions::from_mode(0o755);
                std::fs::set_permissions(engine.join("bin/wine"), mode).unwrap();
            }
            let real = engine.join("bin/wine").canonicalize().unwrap();
            let copy = engines::copies_dir(&self.paths)
                .join(copy_key(&real))
                .join("mine");
            for (arch, _) in Renderers::KINDS {
                self.fill(&copy.join("lib/wine").join(arch), DXMT.dlls, "dxmt");
            }
            std::fs::create_dir_all(copy.join("lib/wine/x86_64-unix")).unwrap();
            (real, copy.join("bin/wine"))
        }

        /// The names that are in either folder and that Wine does not have.
        fn extra(&self) -> Vec<String> {
            let mut names: Vec<String> = ["system32", "syswow64"]
                .iter()
                .flat_map(|f| std::fs::read_dir(self.windows(f)).unwrap())
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .filter(|n| !["d3d9.dll", "d3d10core.dll", "d3d11.dll", "dxgi.dll"].contains(&&**n))
                .collect();
            names.sort();
            names
        }

        /// What the library `name` holds in `system32` and in `syswow64`.
        fn text(&self, name: &str) -> [Option<String>; 2] {
            ["system32", "syswow64"]
                .map(|f| std::fs::read_to_string(self.windows(f).join(name)).ok())
        }

        fn put_back(&self, mark: &str) {
            let folders = library_folders(&self.paths, &self.env.wine, &self.env.prefix);
            let done = put_back_renderer(&folders, mark, &Record::default());
            assert_eq!(renderer_files::failure(&done), None);
        }

        fn is(&self, name: &str, text: &str) {
            let both = [64, 32].map(|b| Some(format!("{text}{b}")));
            assert_eq!(self.text(name), both, "{name}");
        }
    }

    impl Drop for Renderers {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// REN-04, R1
    #[test]
    fn going_back_to_dxvk_after_dxmt_puts_dxvk_in_again() {
        let mut game = Renderers::new("ren-r1");
        for renderer in ["dxvk", "dxmt", "dxvk"] {
            game.change(renderer);
        }
        game.is("d3d11.dll", "dxvk");
        game.is("dxgi.dll", "dxvk");
        assert_eq!(game.text("winemetal.dll"), [None, None]);
    }

    /// REN-04, R2
    #[test]
    fn wines_own_renderer_after_dxmt_has_wines_own_libraries() {
        let mut game = Renderers::new("ren-r2");
        for renderer in ["dxmt", "wined3d"] {
            game.change(renderer);
        }
        for name in ["d3d10core.dll", "d3d11.dll", "dxgi.dll"] {
            game.is(name, "wine");
        }
        assert_eq!(game.text("winemetal.dll"), [None, None]);
    }

    /// REN-04, R4: a mix of today is cured, with no record and the marks of two renderers.
    #[test]
    fn a_game_with_the_marks_of_two_renderers_is_cured() {
        let mut game = Renderers::new("ren-r4");
        let (x64, x32) = (game.windows("system32"), game.windows("syswow64"));
        for dir in [&x64, &x32] {
            game.fill(dir, DXVK.dlls, "dxvk");
            game.fill(dir, DXMT.dlls, "dxmt");
        }
        game.ready.marks = ["windows:winxp", "dxvk", "dxmt"].map(String::from).into();
        game.change("dxvk");
        game.is("d3d11.dll", "dxvk");
        assert_eq!(game.extra(), [""; 0]);
        assert_eq!(game.marks(), ["windows:winxp", "dxvk"]);
        game.is_settled("dxvk");
    }

    /// REN-04, R5
    #[test]
    fn the_same_renderer_again_writes_nothing() {
        for renderer in ["dxvk", "dxvk9", "dxmt"] {
            let mut game = Renderers::new("ren-r5");
            game.change(renderer);
            assert_eq!(game.marks(), [renderer]);
            game.is_settled(renderer);
        }
        // a game that never had one: the file `ready` is not even made
        let mut game = Renderers::new("ren-r5");
        let done = game.settle("wined3d", |_| panic!("fetched"));
        assert_eq!(done, (Vec::new(), None));
        assert!(!game.done().exists());
    }

    /// REN-04, R6
    #[test]
    fn a_renderer_that_cannot_be_had_leaves_wines_own_and_is_tried_again() {
        let mut game = Renderers::new("ren-r6");
        game.change("dxmt");
        for _ in 0..2 {
            let (outcomes, error) = game.settle("dxvk", |_| Err("no network".into()));
            assert_eq!(error.as_deref(), Some("no network"));
            assert_eq!(renderer_files::failure(&outcomes), None);
            game.is("d3d11.dll", "wine");
            assert_eq!(game.extra(), [""; 0]);
            assert_eq!(game.marks(), ["renderer:changing"]);
        }
        game.change("dxvk");
        game.is("d3d11.dll", "dxvk");
        assert_eq!(game.marks(), ["dxvk"]);
    }

    /// REN-04, R7: a crash before and after the mark of the wanted one was written.
    #[test]
    fn a_change_that_was_cut_is_done_to_the_end() {
        for marks in [
            &["dxmt", "renderer:changing"][..],
            &["renderer:changing"],
            &["renderer:changing", "dxvk"],
            &["dxmt", "renderer:changing", "dxvk"],
        ] {
            let mut game = Renderers::new("ren-r7");
            // some libraries of each, as a crash leaves them
            if marks.contains(&"dxmt") {
                game.fill(&game.windows("syswow64"), DXMT.dlls, "dxmt");
            }
            if marks.contains(&"dxvk") {
                game.fill(&game.windows("system32"), &["d3d11.dll"], "dxvk");
            }
            game.ready.marks = marks.iter().map(|m| m.to_string()).collect();
            game.change("dxvk");
            for name in DXVK.dlls {
                game.is(name, "dxvk");
            }
            assert_eq!(game.extra(), [""; 0], "{marks:?}");
            assert_eq!(game.marks(), ["dxvk"], "{marks:?}");
            game.is_settled("dxvk");
        }
    }

    /// REN-04, R8, and P8 with its first cause
    #[test]
    fn without_the_engines_libraries_nothing_changes_and_the_next_start_finishes_it() {
        let mut game = Renderers::new("ren-r8");
        game.change("dxmt");
        let (libs, away) = (game.dir.join("engine/lib/wine"), game.dir.join("away"));
        std::fs::rename(&libs, &away).unwrap();
        let (outcomes, error) = game.settle("wined3d", |_| panic!("fetched"));
        assert_eq!(error, None);
        assert_eq!(outcomes.len(), 8);
        assert!(renderer_files::failure(&outcomes)
            .unwrap()
            .contains("the engine has no folder of libraries"));
        for name in DXMT.dlls {
            game.is(name, "dxmt");
        }
        assert_eq!(game.marks(), ["dxmt", "renderer:changing"]);
        std::fs::rename(&away, &libs).unwrap();
        // the record is still there: the release is not needed
        std::fs::remove_dir_all(game.paths.native_dir().join("wine")).unwrap();
        game.change("wined3d");
        for name in DXVK.dlls {
            game.is(name, "wine");
        }
        assert_eq!(game.extra(), [""; 0]);
        assert_eq!(game.ready.marks, [""; 0]);
    }

    /// REN-04, P8 with its second cause, and the wanted renderer is tried all the same
    #[cfg(unix)]
    #[test]
    fn a_change_without_a_copy_beside_is_finished_at_the_next_start() {
        use std::os::unix::fs::PermissionsExt;
        for (wanted, text) in [("wined3d", "wine"), ("dxvk", "dxvk")] {
            let mut game = Renderers::new("ren-p8");
            game.change("dxmt");
            let system32 = game.windows("system32");
            game.fill(&system32, &["d3d11.dll"], "mine");
            let mode = |m| {
                std::fs::set_permissions(&system32, std::fs::Permissions::from_mode(m)).unwrap()
            };
            mode(0o555);
            let (outcomes, error) = game.settle(wanted, Ok);
            mode(0o755);
            assert_eq!(error, None);
            assert!(renderer_files::failure(&outcomes).is_some());
            assert_eq!(
                game.text("d3d11.dll"),
                [Some("mine64".into()), Some(format!("{text}32"))]
            );
            let marks = game.marks();
            assert!(marks.contains(&"dxmt".to_string()), "{marks:?}");
            assert!(marks.contains(&"renderer:changing".to_string()));
            game.change(wanted);
            game.is("d3d11.dll", text);
            assert_eq!(game.extra(), ["d3d11.dll.vuretro-kept"]);
            game.is_settled(wanted);
            assert!(!game.marks().contains(&"dxmt".to_string()));
        }
    }

    /// REN-04, R9: only `ready` says that the game had DXMT; no profile is asked for.
    #[test]
    fn a_game_whose_choice_was_reset_gets_wines_own_back() {
        let mut game = Renderers::new("ren-r9");
        for folder in ["system32", "syswow64"] {
            game.fill(&game.windows(folder), DXMT.dlls, "dxmt");
        }
        game.ready.marks = vec!["dxmt".into()];
        let wanted = pc_recipes::by_id("generic").renderer.clone();
        game.change(&wanted);
        game.is("dxgi.dll", "wine");
        assert_eq!(game.extra(), [""; 0]);
        assert_eq!(game.ready.marks, [""; 0]);
    }

    /// REN-04, R12: the record that a change writes proves the libraries alone.
    #[test]
    fn with_the_release_gone_the_record_of_the_game_proves_its_libraries() {
        let mut game = Renderers::new("ren-r12");
        game.change("dxmt");
        std::fs::remove_dir_all(game.paths.native_dir().join("wine")).unwrap();
        game.ready = Ready::read(&game.done()).unwrap();
        let outcomes = game.change("wined3d");
        assert!(outcomes.iter().all(|o| o.kept.is_none()), "{outcomes:?}");
        game.is("d3d11.dll", "wine");
        assert_eq!(game.extra(), [""; 0]);
        assert_eq!(game.ready.marks, [""; 0], "no line of the record is left");
    }

    /// REN-04: nothing is copied that the file `ready` does not say on the disk.
    #[test]
    fn without_the_record_on_the_disk_nothing_is_copied() {
        let mut game = Renderers::new("ren-record");
        std::fs::create_dir(game.done()).unwrap();
        let (outcomes, error) = game.settle("dxvk", Ok);
        assert_eq!(outcomes, []);
        assert!(error.is_some());
        game.is("d3d11.dll", "wine");
    }

    /// REN-04: nor is one put back. `ready` would still say DXMT, and going back to DXMT would look
    /// like nothing to do.
    #[test]
    fn without_the_mark_of_a_change_on_the_disk_nothing_is_put_back() {
        let mut game = Renderers::new("ren-mark");
        game.change("dxmt");
        std::fs::remove_file(game.done()).unwrap();
        std::fs::create_dir(game.done()).unwrap();
        let (outcomes, error) = game.settle("wined3d", Ok);
        assert_eq!(outcomes, []);
        assert!(error.is_some());
        for name in DXMT.dlls {
            game.is(name, "dxmt");
        }
    }

    /// REN-04: the record is on the disk before the first library is copied.
    #[test]
    fn the_record_is_written_before_the_libraries() {
        let mut game = Renderers::new("ren-order");
        // the copy fails: what is in `ready` then was written before it
        let system32 = game.windows("system32");
        std::fs::remove_dir_all(&system32).unwrap();
        std::fs::write(&system32, "").unwrap();
        let folders = vec![Folder {
            name: "system32",
            target: system32,
            engine: game.dir.join("engine/lib/wine/x86_64-windows"),
            known: Vec::new(),
        }];
        let release = game.paths.native_dir().join("wine").join(DXVK.dir);
        let done = game.done();
        let (outcomes, _) = settle_renderer(
            &folders,
            "dxvk",
            &mut game.ready,
            &done,
            || {
                Ok(vec![RendererSource {
                    folder: "system32",
                    from: release.join(DXVK.x64),
                    names: DXVK.dlls.to_vec(),
                }])
            },
            &|_| {},
        );
        assert!(renderer_files::failure(&outcomes).is_some());
        assert_eq!(game.marks(), ["renderer:changing", "dxvk"]);
        let line = format!("lib:system32/dxgi.dll={}", sha256_hex(b"dxvk64"));
        assert!(game.ready.marks.contains(&line), "{:?}", game.ready.marks);
    }

    /// REN-04, P5
    #[test]
    fn a_renderer_that_was_never_had_takes_nothing_away() {
        let mut game = Renderers::new("ren-p5");
        game.fill(&game.windows("system32"), &["nvapi64.dll"], "mine");
        let (outcomes, error) = game.settle(gptk::RENDERER, |_| Err("no toolkit".into()));
        assert_eq!((outcomes, error), (Vec::new(), Some("no toolkit".into())));
        assert_eq!(game.marks(), ["renderer:changing"]);
        game.change("wined3d");
        assert_eq!(game.text("nvapi64.dll"), [Some("mine64".into()), None]);
        assert_eq!(game.extra(), ["nvapi64.dll"]);
        assert_eq!(game.ready.marks, [""; 0]);
    }

    /// REN-04, P7: what is left on purpose is done.
    #[cfg(unix)]
    #[test]
    fn a_link_or_a_folder_does_not_keep_a_change_unfinished() {
        let mut game = Renderers::new("ren-p7");
        let outside = game.dir.join("outside.dll");
        std::fs::write(&outside, "outside").unwrap();
        let (link, folder) = (
            game.windows("system32").join("d3d11.dll"),
            game.windows("system32").join("dxgi.dll"),
        );
        std::fs::remove_file(&link).unwrap();
        std::fs::remove_file(&folder).unwrap();
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        std::fs::create_dir(&folder).unwrap();
        for renderer in ["dxvk", "dxmt", "wined3d"] {
            game.change(renderer);
            assert_eq!(std::fs::read_link(&link).unwrap(), outside);
            assert_eq!(std::fs::read(&outside).unwrap(), b"outside");
            assert!(folder.is_dir());
            game.is_settled(renderer);
        }
    }

    /// REN-04, R16: whoever reads `ready` while it is written, or after a crash, finds one whole
    /// version of it.
    #[test]
    fn the_file_ready_is_always_one_whole_version() {
        let dir = temp("ready-whole");
        let file = dir.join("ready");
        let version = |n: usize| Ready {
            program: "C:\\g.exe".into(),
            size: "800x600".into(),
            mode: "desktop".into(),
            marks: vec![format!("mark-{n}"); 200],
        };
        version(1).write(&file).unwrap();
        let stop = std::sync::atomic::AtomicBool::new(false);
        let order = std::sync::atomic::Ordering::SeqCst;
        std::thread::scope(|s| {
            s.spawn(|| {
                for n in 0..3000 {
                    version(n % 2).write(&file).unwrap();
                }
                stop.store(true, order);
            });
            while !stop.load(order) {
                let read = Ready::read(&file).map(|r| r.marks).unwrap_or_default();
                let whole = read == version(0).marks || read == version(1).marks;
                // the writer is let end before the test does
                if !whole {
                    while !stop.load(order) {
                        std::thread::yield_now();
                    }
                    panic!("half a file: {} marks", read.len());
                }
            }
        });
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// REN-04, R16: it cannot be written, and that is said.
    #[cfg(unix)]
    #[test]
    fn a_ready_that_cannot_be_written_is_an_error_and_the_old_one_is_whole() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp("ready-fails");
        let file = dir.join("ready");
        std::fs::write(&file, "C:\\g.exe\n800x600\ndesktop\ndxmt\n").unwrap();
        let before = std::fs::read(&file).unwrap();
        let mut ready = Ready::read(&file).unwrap();
        ready.marks = vec!["dxvk".into()];
        let mode = |m| std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(m)).unwrap();
        mode(0o555);
        let written = ready.write(&file);
        mode(0o755);
        assert!(written.is_err());
        assert_eq!(std::fs::read(&file).unwrap(), before);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "nothing else");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// REN-04, P6: a change of renderer touches the two folders and `ready`, and nothing else.
    #[test]
    fn a_change_of_renderer_leaves_every_other_file_as_it_is() {
        fn files(dir: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let e = e.unwrap();
                let path = e.path();
                if e.file_type().unwrap().is_dir() {
                    files(&path, out);
                } else {
                    out.insert(path.clone(), std::fs::read(&path).unwrap());
                }
            }
        }
        let mut game = Renderers::new("ren-p6");
        for file in [
            "game/d3d11.dll",
            "game/save/slot1.sav",
            "prefix/system.reg",
            "prefix/drive_c/d3d11.dll",
            "prefix/drive_c/windows/dxgi.dll",
            "prefix/drive_c/users/me/Saved Games/one.sav",
            "prefix/drive_c/Program Files/G/dxgi.dll",
        ] {
            let file = game.dir.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, format!("own {}", file.display())).unwrap();
        }
        let others = |game: &Renderers| {
            let mut all = Default::default();
            files(&game.dir, &mut all);
            all.retain(|path, _| {
                *path != game.done()
                    && !path.starts_with(game.windows("system32"))
                    && !path.starts_with(game.windows("syswow64"))
            });
            all
        };
        let before = others(&game);
        assert!(before.len() > 20);
        for renderer in ["dxvk", "dxmt", "dxvk9", "wined3d"] {
            game.change(renderer);
            assert_eq!(others(&game), before, "{renderer}");
        }
    }

    /// A game on a disc (a folder) with an engine of its own, for the whole way of Play: nothing
    /// of it is real, and no release of a renderer is on the disk.
    #[cfg(unix)]
    struct DiscGame {
        dir: PathBuf,
        paths: Paths,
        disc: PathBuf,
        root: PathBuf,
        engine: PathBuf,
    }

    #[cfg(unix)]
    impl DiscGame {
        fn new(name: &str) -> DiscGame {
            let dir = temp(name);
            let paths = Paths::new(dir.join("data"));
            let wine = installing_wine(&paths, 0);
            fake_winetricks(&dir, None);
            // the new Windows has the libraries of the engine
            let script = std::fs::read_to_string(&wine).unwrap().replace(
                "    touch \"$WINEPREFIX/system.reg\"",
                "    W=\"$WINEPREFIX/drive_c/windows\"; L=\"$(dirname \"$0\")/../lib/wine\"\n    \
                 mkdir -p \"$W\" && cp -R \"$L/x86_64-windows\" \"$W/system32\" && \
                 cp -R \"$L/i386-windows\" \"$W/syswow64\"\n    touch \"$WINEPREFIX/system.reg\"",
            );
            assert!(script.contains("syswow64"));
            std::fs::write(&wine, script).unwrap();
            let engine = wine.parent().unwrap().parent().unwrap().to_path_buf();
            for (arch, bits) in [("x86_64-windows", 64), ("i386-windows", 32)] {
                let libs = engine.join("lib/wine").join(arch);
                std::fs::create_dir_all(&libs).unwrap();
                for name in ["d3d9.dll", "d3d10core.dll", "d3d11.dll", "dxgi.dll"] {
                    std::fs::write(libs.join(name), format!("wine{bits}")).unwrap();
                }
            }
            let unix = engine.join("lib/wine/x86_64-unix");
            std::fs::create_dir_all(&unix).unwrap();
            std::fs::write(unix.join("winemetal.so"), "the engine's own").unwrap();
            let disc = dir.join("roms/Disc Game");
            std::fs::create_dir_all(&disc).unwrap();
            std::fs::write(disc.join("GAME.EXE"), "MZ").unwrap();
            let root = paths.native_dir().join("pc").join(game_id(&disc));
            DiscGame {
                dir,
                paths,
                disc,
                root,
                engine,
            }
        }

        fn choose(&self, renderer: Option<&str>) {
            std::fs::create_dir_all(&self.root).unwrap();
            let mut profile = fake_profile("Disc Game");
            profile.renderer = renderer.map(String::from);
            pc_profile::write(&self.root, &profile).unwrap();
        }

        /// Put a release on the disk, as a fetch leaves it.
        fn release(&self, rel: &DxvkRelease, text: &str) {
            let dir = self.paths.native_dir().join("wine").join(rel.dir);
            for (folder, bits) in [(rel.x64, 64), (rel.x32, 32)] {
                std::fs::create_dir_all(dir.join(folder)).unwrap();
                for name in rel.dlls {
                    std::fs::write(dir.join(folder).join(name), format!("{text}{bits}")).unwrap();
                }
            }
            if let Some(lib) = rel.unix_lib {
                std::fs::create_dir_all(dir.join(lib).parent().unwrap()).unwrap();
                std::fs::write(dir.join(lib), "the release's").unwrap();
            }
        }

        fn play(&self) -> Result<NativeSpec, String> {
            prepare(&self.paths, &self.disc, None, &|_| {})
        }

        /// Play, and the lines that the page gets.
        fn lines(&self) -> Vec<String> {
            let lines = std::cell::RefCell::new(Vec::new());
            let log = |l: &str| lines.borrow_mut().push(l.to_string());
            prepare(&self.paths, &self.disc, None, &log).unwrap();
            lines.into_inner()
        }

        /// Play, and which of the three sentences was said and the renderer that the start line
        /// names. The start line is the last one.
        fn says(&self) -> (Option<&'static str>, String) {
            let lines = self.lines();
            let said: Vec<&'static str> = [T1, T2, T2B]
                .into_iter()
                .filter(|t| lines.iter().any(|l| l == t))
                .collect();
            let count = lines.iter().filter(|l| said.contains(&l.as_str())).count();
            assert!(count <= 1, "{lines:?}");
            let start = lines.last().unwrap();
            let name = start
                .strip_prefix("Starting the game with the renderer: ")
                .and_then(|l| l.split_once("; Wine arguments: "))
                .expect(start)
                .0;
            (said.first().copied(), name.to_string())
        }

        /// The lines of `renderer.log`, without their time.
        fn log(&self) -> Vec<String> {
            std::fs::read_to_string(self.paths.logs_dir().join("renderer.log"))
                .unwrap_or_default()
                .lines()
                .map(|l| l.split_once(" GMT ").unwrap().1.to_string())
                .collect()
        }

        /// The renderer marks in `ready` on the disk.
        fn marks(&self) -> Vec<String> {
            let mut marks = Ready::read(&self.root.join("ready")).expect("ready").marks;
            marks.retain(|m| m == "renderer:changing" || libraries_of(m).is_some());
            marks
        }

        /// The libraries of the two folders: `system32/dxgi.dll` and its text.
        fn libraries(&self) -> std::collections::BTreeMap<String, String> {
            let mut all = std::collections::BTreeMap::new();
            for folder in ["system32", "syswow64"] {
                let dir = self.root.join("prefix/drive_c/windows").join(folder);
                for e in std::fs::read_dir(dir).unwrap() {
                    let e = e.unwrap();
                    let name = e.file_name().into_string().unwrap();
                    let text = std::fs::read_to_string(e.path()).unwrap();
                    all.insert(format!("{folder}/{name}"), text);
                }
            }
            all
        }

        fn is(&self, file: &str, text: &str) {
            assert_eq!(self.libraries().get(file).map(String::as_str), Some(text));
        }
    }

    #[cfg(unix)]
    impl Drop for DiscGame {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    // the exact words of the screen spec
    const T1: &str = "DXVK could not be added. Until it is, the game uses Wine's own graphics. vuretro tries again the next time you press Play.";
    const T2: &str = "Some graphics parts could not be changed. Until they are, the game may not run as it should. vuretro tries again the next time you press Play.";
    const T2B: &str =
        "Some graphics parts could not be changed. The game may not run as it should.";

    /// REN-04, R22 and R23: DXVK that cannot be had is said at every Play until it is there.
    #[cfg(unix)]
    #[test]
    fn dxvk_that_cannot_be_had_is_said_and_the_start_line_does_not_name_it() {
        for (renderer, rel, name) in [
            ("dxvk", &DXVK, "DXVK"),
            ("dxvk9", &DXVK9, "DXVK (Direct3D 9)"),
        ] {
            let game = DiscGame::new("ren-r22");
            game.choose(Some(renderer));
            for _ in 0..2 {
                let real = "Wine's own (DXVK could not be added)".to_string();
                assert_eq!(game.says(), (Some(T1), real));
            }
            game.release(rel, "dxvk");
            for _ in 0..2 {
                assert_eq!(game.says(), (None, name.to_string()));
            }
        }
    }

    /// REN-04, R22: DXMT runs from its engine copy, its libraries for the game's Windows are gone.
    #[cfg(unix)]
    #[test]
    fn dxmt_whose_parts_are_not_there_is_not_named_as_if_they_were() {
        let game = DiscGame::new("ren-r22m");
        game.release(&DXMT, "dxmt");
        game.choose(Some("dxmt"));
        assert_eq!(game.says(), (None, "DXMT".into()));
        game.choose(None);
        assert_eq!(game.says(), (None, "Wine's own".into()));
        std::fs::remove_dir_all(game.paths.native_dir().join("wine/dxmt")).unwrap();
        game.choose(Some("dxmt"));
        for _ in 0..2 {
            assert_eq!(
                game.says(),
                (Some(T2), "DXMT, not all parts changed".into())
            );
        }
    }

    /// REN-04, R31: DXMT's libraries could not be had while its engine copy was there. No other
    /// renderer finds them in the game's Windows afterwards.
    #[cfg(unix)]
    #[test]
    fn after_a_dxmt_that_could_not_be_finished_no_library_of_it_is_left() {
        let t1 = "Wine's own (DXVK could not be added)";
        for (next, said, name) in [
            (None, None, "Wine's own"),
            (Some("dxvk"), Some(T1), t1),
            (Some("dxvk9"), None, "DXVK (Direct3D 9)"),
            (Some("d3dmetal"), None, "D3DMetal"),
        ] {
            let game = DiscGame::new("ren-r31");
            game.release(&DXVK, "dxvk");
            game.release(&DXVK9, "dxvk9");
            game.release(&DXMT, "dxmt");
            for renderer in ["dxmt", "dxvk"] {
                game.choose(Some(renderer));
                game.play().unwrap();
            }
            let releases = game.paths.native_dir().join("wine");
            std::fs::remove_dir_all(releases.join(DXMT.dir)).unwrap();
            game.choose(Some("dxmt"));
            let real = "DXMT, not all parts changed".to_string();
            assert_eq!(game.says(), (Some(T2), real));
            if next == Some("dxvk") {
                std::fs::remove_dir_all(releases.join(DXVK.dir)).unwrap();
            }
            if next == Some("d3dmetal") {
                let lib = gptk::dir(&game.paths).join("lib");
                let toolkit = lib.join("wine/x86_64-windows");
                for dir in [&toolkit, &lib.join("external/D3DMetal.framework")] {
                    std::fs::create_dir_all(dir).unwrap();
                }
                for file in ["d3d11.dll", "d3d12.dll", "dxgi.dll"] {
                    std::fs::write(toolkit.join(file), "apple64").unwrap();
                }
                std::fs::write(lib.join("external/libd3dshared.dylib"), "").unwrap();
                if gptk::check(&game.paths, &super::super::machine::graphics()).is_err() {
                    assert!(gptk::imported(&game.paths));
                    continue; // not a computer for D3DMetal
                }
            }
            game.choose(next);
            for _ in 0..2 {
                assert_eq!(game.says(), (said, name.to_string()));
                let libraries = game.libraries();
                let left = |t: &String| t.starts_with("dxmt");
                assert!(!libraries.values().any(left), "{next:?}: {libraries:?}");
            }
        }
    }

    /// REN-04, R32: while DXMT's libraries are fetched, every one that is there is Wine's own, and
    /// `ready` says that DXMT's may come: Wine itself may put those of the engine copy in.
    #[test]
    fn dxmt_is_in_ready_before_its_libraries_are_there() {
        for before in ["wined3d", "dxvk", "d3dmetal", "dxmt"] {
            let mut game = Renderers::new("ren-r32");
            game.fill(
                &gptk::libraries(&game.paths),
                &["d3d11.dll", "dxgi.dll"],
                "apple",
            );
            let (engine, copy) = game.with_a_copy_for_dxmt();
            game.env.wine = if before == "dxmt" { &copy } else { &engine }.clone();
            game.change(before);
            if before == "dxmt" {
                game.ready.marks.push("renderer:changing".into());
            }
            game.env.wine = copy;
            let (done, windows) = (
                game.done(),
                ["system32", "syswow64"].map(|f| game.windows(f)),
            );
            let (_, error) = game.settle("dxmt", |_| {
                let marks = Ready::read(&done).unwrap().marks;
                assert_eq!(marks, ["renderer:changing", "dxmt"], "{before}");
                for dir in &windows {
                    for name in DXMT.dlls {
                        let there = std::fs::read_to_string(dir.join(name)).ok();
                        let own = there.as_ref().is_some_and(|t| t.starts_with("wine"));
                        assert!(own || *name == "winemetal.dll" && there.is_none(), "{name}");
                    }
                }
                Err("no network".into())
            });
            assert_eq!(error.as_deref(), Some("no network"));
            for folder in ["system32", "syswow64"] {
                game.fill(&game.windows(folder), DXMT.dlls, "dxmt");
            }
            game.env.wine = engine;
            game.change("wined3d");
            for name in ["d3d10core.dll", "d3d11.dll", "dxgi.dll"] {
                game.is(name, "wine");
            }
            assert_eq!(game.extra(), [""; 0], "{before}");
            assert_eq!(game.ready.marks, [""; 0]);
        }
    }

    /// REN-04, R33: with a link in the place of a library, it is not all Wine's own.
    #[cfg(unix)]
    #[test]
    fn with_a_link_in_the_place_of_a_library_it_is_not_called_wines_own() {
        let game = DiscGame::new("ren-r33");
        game.release(&DXMT, "dxmt");
        game.choose(None);
        game.play().unwrap();
        let outside = game.dir.join("outside.dll");
        std::fs::write(&outside, "outside").unwrap();
        let link = game.root.join("prefix/drive_c/windows/system32/d3d11.dll");
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        game.choose(Some("dxmt"));
        assert_eq!(
            game.says(),
            (Some(T2B), "DXMT, not all parts changed".into())
        );
        game.choose(Some("dxvk"));
        for _ in 0..2 {
            assert_eq!(
                game.says(),
                (Some(T2), "DXVK, not all parts changed".into())
            );
        }
        assert_eq!(std::fs::read_link(&link).unwrap(), outside);
        std::fs::remove_file(&link).unwrap();
        for _ in 0..2 {
            let real = "Wine's own (DXVK could not be added)".to_string();
            assert_eq!(game.says(), (Some(T1), real));
        }
    }

    /// REN-04: a part that is left is looked for on the disk, under the names of the renderer before
    /// and of the wanted one, also when it came while the libraries were fetched.
    #[cfg(unix)]
    #[test]
    fn a_part_that_is_left_is_looked_for_on_the_disk() {
        let mut game = Renderers::new("ren-left");
        let left = |game: &Renderers| game.marks().contains(&"renderer:part-left".to_string());
        let link = game.windows("system32").join("d3d11.dll");
        game.settle("dxvk", |sources| {
            std::fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink("nowhere", &link).unwrap();
            Ok(sources)
        });
        assert!(left(&game), "it came during the change");
        game.change("wined3d");
        assert!(left(&game), "a name of the renderer before");
        std::fs::remove_file(&link).unwrap();
        game.change("dxvk");
        assert!(!left(&game), "the link is gone");
        let winemetal = game.windows("syswow64").join("winemetal.dll");
        std::fs::create_dir(&winemetal).unwrap();
        game.change("dxvk9");
        assert!(!left(&game), "not a name of either");
        game.change("dxmt");
        assert!(left(&game), "a name of the wanted one");
    }

    /// REN-04: what Wine itself put in from DXMT's copy of the engine is known by that copy, also
    /// when the release is gone: it is not kept beside for nothing.
    #[test]
    fn the_libraries_of_dxmts_engine_copy_are_known() {
        let mut game = Renderers::new("ren-known");
        let (_, copy) = game.with_a_copy_for_dxmt();
        game.env.wine = copy;
        std::fs::remove_dir_all(game.paths.native_dir().join("wine")).unwrap();
        for folder in ["system32", "syswow64"] {
            game.fill(&game.windows(folder), DXMT.dlls, "dxmt");
        }
        game.ready.marks = vec!["dxmt".into(), "renderer:changing".into()];
        let (outcomes, _) = game.settle("dxmt", |_| Err("no network".into()));
        assert_eq!(renderer_files::failure(&outcomes), None);
        game.is("d3d11.dll", "wine");
        assert_eq!(game.extra(), [""; 0]);
    }

    /// REN-04, R34: the copy is never taken for the engine it was made from.
    #[test]
    fn without_the_engine_that_dxmts_copy_was_made_from_nothing_is_put_back() {
        let mut game = Renderers::new("ren-r34");
        let (engine, copy) = game.with_a_copy_for_dxmt();
        game.env.wine = engine;
        game.change("dxvk");
        let engines = engines::engines_dir(&game.paths);
        std::fs::rename(engines.join("mine"), game.dir.join("away")).unwrap();
        game.env.wine = copy;
        let (outcomes, error) = game.settle("dxmt", |_| Err("no network".into()));
        assert_eq!(error.as_deref(), Some("no network"));
        assert!(renderer_files::failure(&outcomes)
            .unwrap()
            .contains("the engine has no folder of libraries"));
        for name in DXVK.dlls {
            game.is(name, "dxvk");
        }
        assert_eq!(game.extra(), [""; 0]);
        assert!(game.marks().contains(&"dxvk".to_string()));
        assert!(game.marks().contains(&"renderer:changing".to_string()));
    }

    /// REN-04, R26 (04c): the new renderer is put in without the engine's folder, and the old one
    /// is put back when the folder is there again.
    #[cfg(unix)]
    #[test]
    fn without_the_engines_libraries_the_new_renderer_is_in_and_the_rest_follows() {
        let game = DiscGame::new("ren-r26");
        game.release(&DXVK, "dxvk");
        game.release(&DXMT, "dxmt");
        game.choose(Some("dxmt"));
        game.play().unwrap();
        let (libs, away) = (game.engine.join("lib/wine"), game.dir.join("away"));
        std::fs::rename(&libs, &away).unwrap();
        game.choose(Some("dxvk"));
        assert_eq!(
            game.says(),
            (Some(T2), "DXVK, not all parts changed".into())
        );
        game.is("system32/d3d11.dll", "dxvk64");
        game.is("system32/winemetal.dll", "dxmt64");
        let mut marks = game.marks();
        marks.sort();
        assert_eq!(marks, ["dxmt", "dxvk", "renderer:changing"]);
        std::fs::rename(&away, &libs).unwrap();
        assert_eq!(game.says(), (None, "DXVK".into()));
        assert_eq!(game.marks(), ["dxvk"]);
        assert!(!game.libraries().contains_key("system32/winemetal.dll"));
    }

    /// REN-04, R27: a link in the place of a library is said once, and remembered.
    #[cfg(unix)]
    #[test]
    fn a_part_that_was_left_is_said_once_and_the_start_line_goes_on_saying_it() {
        let game = DiscGame::new("ren-r27");
        game.release(&DXVK, "dxvk");
        game.choose(None);
        game.play().unwrap();
        let outside = game.dir.join("outside.dll");
        std::fs::write(&outside, "outside").unwrap();
        let link = game.root.join("prefix/drive_c/windows/system32/d3d11.dll");
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        game.choose(Some("dxvk"));
        let real = "DXVK, not all parts changed".to_string();
        assert_eq!(game.says(), (Some(T2B), real.clone()));
        let ready = std::fs::read(game.root.join("ready")).unwrap();
        let marks = Ready::read(&game.root.join("ready")).unwrap().marks;
        assert!(
            marks.contains(&"renderer:part-left".to_string()),
            "{marks:?}"
        );
        assert!(!marks.contains(&"renderer:changing".to_string()));
        let log = game.log();
        assert_eq!(game.says(), (None, real));
        assert_eq!(std::fs::read(game.root.join("ready")).unwrap(), ready);
        assert_eq!(game.log(), log);
        // the next change, without the link
        std::fs::remove_file(&link).unwrap();
        game.choose(None);
        assert_eq!(game.says(), (None, "Wine's own".into()));
        let marks = Ready::read(&game.root.join("ready")).unwrap().marks;
        assert!(
            !marks.iter().any(|m| m.starts_with("renderer:")),
            "{marks:?}"
        );
        game.is("system32/d3d11.dll", "wine64");
    }

    /// REN-04: a library of someone else that Wine does not have takes no part's place.
    #[cfg(unix)]
    #[test]
    fn a_library_of_someone_else_under_its_own_name_is_no_part_that_was_left() {
        let game = DiscGame::new("ren-own");
        game.release(&DXMT, "dxmt");
        game.choose(Some("dxmt"));
        game.play().unwrap();
        let own = game
            .root
            .join("prefix/drive_c/windows/system32/winemetal.dll");
        std::fs::write(&own, "mine").unwrap();
        game.choose(None);
        assert_eq!(game.says(), (None, "Wine's own".into()));
        game.is("system32/winemetal.dll", "mine");
        let left = "disc-game: system32/winemetal.dll: left as it is: not a library of vuretro";
        assert!(game.log().iter().any(|l| l == left), "{:?}", game.log());
    }

    /// REN-04, R23: every row of the table of the start line.
    #[test]
    fn the_start_line_names_what_the_marks_prove() {
        let plain = || launch(false, false);
        let with = |change: fn(&mut Launch)| {
            let mut l = plain();
            change(&mut l);
            l
        };
        let dxvk = with(|l| l.dxvk = true);
        let dxvk9 = with(|l| l.dxvk9 = true);
        let dxmt = with(|l| l.dxmt = true);
        let metal = with(|l| l.overrides.push(gptk::OVERRIDES.into()));
        let (changing, left) = ("renderer:changing", "renderer:part-left");
        let none = "Wine's own (DXVK could not be added)";
        for (l, marks, name) in [
            (&dxvk, &["dxvk"][..], "DXVK"),
            (&dxvk, &[changing], none),
            (&dxvk, &["windows:winxp", changing], none),
            (&dxvk, &["dxmt", changing], "DXVK, not all parts changed"),
            (&dxvk, &[changing, "dxvk"], "DXVK, not all parts changed"),
            (&dxvk, &["dxvk", left], "DXVK, not all parts changed"),
            (&dxvk9, &["dxvk9"], "DXVK (Direct3D 9)"),
            (&dxvk9, &[changing], none),
            (&dxmt, &["dxmt"], "DXMT"),
            (&dxmt, &[changing], "DXMT, not all parts changed"),
            (&dxmt, &["dxmt", left], "DXMT, not all parts changed"),
            (&metal, &["d3dmetal"], "D3DMetal"),
            (
                &metal,
                &["d3dmetal", changing],
                "D3DMetal, not all parts changed",
            ),
            (&plain(), &[], "Wine's own"),
            (
                &plain(),
                &["dxmt", changing],
                "Wine's own, not all parts changed",
            ),
            (&plain(), &[left], "Wine's own, not all parts changed"),
        ] {
            let marks: Vec<String> = marks.iter().map(|m| m.to_string()).collect();
            let s = spec(
                Path::new("/w/wine"),
                Path::new("/r"),
                "D:\\A.EXE",
                "800x600",
                l,
            );
            let line = launch_line(&s, l, &marks);
            let start = format!("Starting the game with the renderer: {name}; Wine arguments: ");
            assert!(line.starts_with(&start), "{marks:?}: {line}");
        }
    }

    /// REN-04, 06a: the card says it only when the libraries of another renderer are replaced.
    #[cfg(unix)]
    #[test]
    fn putting_back_is_said_only_when_another_renderer_was_there() {
        let game = DiscGame::new("ren-t4");
        game.release(&DXVK, "dxvk");
        let put_back = |renderer| -> Vec<String> {
            game.choose(renderer);
            let mut lines = game.lines();
            lines.retain(|l| l.starts_with("Putting back"));
            lines
        };
        assert_eq!(put_back(None), [""; 0]);
        assert_eq!(put_back(Some("dxvk")), [""; 0], "Wine's own was there");
        assert_eq!(put_back(Some("dxvk")), [""; 0], "nothing to do");
        let line = "Putting back Wine's own Direct3D libraries (before: DXVK)";
        assert_eq!(
            put_back(Some("dxvk9")),
            [line],
            "also when the new one cannot be had"
        );
        assert_eq!(
            put_back(Some("dxvk9")),
            [""; 0],
            "the next try has nothing to put back"
        );
        // the same renderer again after a failure is not another one
        assert_eq!(put_back(Some("dxvk")), [""; 0]);
        let file = game.root.join("ready");
        let mut ready = Ready::read(&file).unwrap();
        ready.marks.push("renderer:changing".into());
        ready.write(&file).unwrap();
        assert_eq!(put_back(Some("dxvk")), [""; 0]);
        // nothing could be put back: it is not said
        std::fs::rename(game.engine.join("lib/wine"), game.dir.join("away")).unwrap();
        assert_eq!(put_back(None), [""; 0]);
    }

    /// REN-04, 06b: a change that worked, and one that did not.
    #[cfg(unix)]
    #[test]
    fn the_log_tells_the_game_the_renderers_and_the_libraries() {
        let game = DiscGame::new("ren-06b");
        game.release(&DXMT, "dxmt");
        game.choose(None);
        game.play().unwrap();
        assert_eq!(game.log(), [""; 0], "nothing changed");
        game.choose(Some("dxmt"));
        game.play().unwrap();
        let log = game.log();
        assert_eq!(log[0], "disc-game: Wine's own -> DXMT: done");
        assert_eq!(log.len(), 9, "{log:?}");
        assert!(log.contains(&"disc-game: system32/dxgi.dll: the renderer's put in".to_string()));
        game.play().unwrap();
        assert_eq!(game.log(), log, "the same renderer again");
        game.choose(Some("dxvk"));
        game.play().unwrap();
        let log = game.log().split_off(log.len());
        assert_eq!(log[0], "disc-game: DXMT -> DXVK: not finished: no network");
        assert!(log.contains(&"disc-game: syswow64/d3d11.dll: Wine's own put back".to_string()));
        assert!(log.contains(&"disc-game: system32/winemetal.dll: removed".to_string()));
    }

    /// REN-04: a game that chose DXMT and names no engine needs the one that can run it.
    #[cfg(unix)]
    #[test]
    fn dxmt_is_named_when_the_engine_it_needs_cannot_be_had() {
        let game = DiscGame::new("ren-t3");
        std::fs::create_dir_all(&game.root).unwrap();
        let mut profile = fake_profile("Disc Game");
        profile.engine = None;
        profile.renderer = Some("dxmt".into());
        pc_profile::write(&game.root, &profile).unwrap();
        assert_eq!(
            game.play().unwrap_err(),
            "DXMT could not be set up, and this game does not start without it: no network"
        );
        // an engine that was chosen for another reason is not a matter of DXMT
        profile.engine = Some("gone".into());
        pc_profile::write(&game.root, &profile).unwrap();
        let error = game.play().unwrap_err();
        assert!(error.starts_with("The engine \"gone\""), "{error}");
    }

    /// REN-04, R25: at an install the sentence is in the notes of the result.
    #[cfg(unix)]
    #[test]
    fn an_install_without_dxvk_says_so_in_its_notes() {
        for (there, said) in [(false, 1), (true, 0)] {
            let game = DiscGame::new("ren-r25");
            if there {
                game.release(&DXVK, "dxvk");
            }
            let job = blazblue(&game.dir);
            let mut profile = fake_profile("BlazBlue Centralfiction");
            profile.renderer = Some("dxvk".into());
            let done = install_from_job(
                &game.paths,
                &job,
                "BlazBlue Centralfiction/BBCF.exe",
                &profile,
                &game.dir.join("roms/pc"),
                &Devices(vec![]),
                &|_| {},
            )
            .unwrap();
            let count = done.notes.iter().filter(|n| *n == T1).count();
            assert_eq!(count, said, "{:?}", done.notes);
            assert_eq!(done.profile.renderer.as_deref(), Some("dxvk"));
        }
    }

    /// REN-04, R30: D3DMetal that cannot be had does not come by itself at the next Play, so the
    /// note says what the person has to do.
    #[cfg(unix)]
    #[test]
    fn an_install_without_d3dmetal_says_what_it_needs_in_its_notes() {
        let game = DiscGame::new("ren-r30");
        let job = blazblue(&game.dir);
        let mut profile = fake_profile("BlazBlue Centralfiction");
        profile.renderer = Some("d3dmetal".into());
        let done = install_from_job(
            &game.paths,
            &job,
            "BlazBlue Centralfiction/BBCF.exe",
            &profile,
            &game.dir.join("roms/pc"),
            &Devices(vec![]),
            &|_| {},
        )
        .unwrap();
        let why = gptk::check(&game.paths, &super::super::machine::graphics()).unwrap_err();
        let count = |text: &str| done.notes.iter().filter(|n| *n == text).count();
        assert_eq!((count(&why), count(T2)), (1, 0), "{:?}", done.notes);
    }

    /// REN-04, R30: every other sentence stays as it is.
    #[test]
    fn only_a_toolkit_that_is_not_there_changes_the_note_of_an_install() {
        let missing = || Err("import it first".to_string());
        for (said, renderer, there, note) in [
            (Some(T2), "d3dmetal", false, Some("import it first")),
            (Some(T2), "d3dmetal", true, Some(T2)),
            (Some(T2B), "d3dmetal", false, Some(T2B)),
            (None, "d3dmetal", false, None),
            (Some(T2), "dxmt", false, Some(T2)),
            (Some(T1), "dxvk", false, Some(T1)),
        ] {
            let check = || if there { Ok(()) } else { missing() };
            assert_eq!(
                install_note(said, renderer, check).as_deref(),
                note,
                "{said:?} {renderer} {there}"
            );
        }
    }

    /// REN-04, R20 with DXVK: the game is set up and starts, and the next Play adds DXVK.
    #[cfg(unix)]
    #[test]
    fn a_first_set_up_without_dxvk_is_kept_and_the_game_starts() {
        let game = DiscGame::new("ren-r20");
        game.choose(Some("dxvk"));
        game.play().unwrap();
        assert_eq!(game.marks(), ["renderer:changing"]);
        game.is("system32/d3d11.dll", "wine64");
        game.release(&DXVK, "dxvk");
        game.play().unwrap();
        assert_eq!(game.marks(), ["dxvk"]);
        game.is("system32/d3d11.dll", "dxvk64");
        game.is("syswow64/dxgi.dll", "dxvk32");
    }

    /// REN-04, R20 with D3DMetal: Play says why, and the set-up is kept.
    #[cfg(unix)]
    #[test]
    fn a_first_set_up_without_d3dmetal_is_kept_and_no_library_is_changed() {
        let game = DiscGame::new("ren-r20m");
        game.choose(Some("d3dmetal"));
        let error = game.play().unwrap_err();
        assert!(error.starts_with("D3DMetal"), "{error}");
        assert_eq!(game.marks(), [""; 0]);
        assert!(game.libraries().values().all(|t| t.starts_with("wine")));
        // another choice plays at once, with no second set-up
        std::fs::write(game.root.join("game/kept"), "").unwrap();
        game.choose(None);
        game.play().unwrap();
        assert!(game.root.join("game/kept").is_file());
    }

    /// REN-04, R21: a Play that is refused changes no library.
    #[cfg(unix)]
    #[test]
    fn a_play_that_is_refused_changes_no_library_and_no_mark() {
        let game = DiscGame::new("ren-r21");
        game.release(&DXVK, "dxvk");
        game.choose(Some("dxvk"));
        game.play().unwrap();
        let before = (
            game.libraries(),
            std::fs::read(game.root.join("ready")).unwrap(),
        );
        assert!(before.0.values().any(|t| t == "dxvk64"));
        let same = |what: &str| {
            let ready = std::fs::read(game.root.join("ready")).unwrap();
            assert_eq!((game.libraries(), ready), before, "{what}");
        };
        game.choose(Some("d3dmetal"));
        let error = game.play().unwrap_err();
        assert!(error.starts_with("D3DMetal"), "{error}");
        same("D3DMetal");
        game.choose(Some("dxmt"));
        assert_eq!(
            game.play().unwrap_err(),
            "DXMT could not be set up, and this game does not start without it: no network"
        );
        same("DXMT");
        // and the renderer that is there still plays
        game.choose(Some("dxvk"));
        game.play().unwrap();
        same("DXVK");
    }

    /// REN-04, R1 and R9 through Play: also a game that has no profile any more.
    #[cfg(unix)]
    #[test]
    fn play_puts_back_what_the_renderer_before_replaced() {
        let game = DiscGame::new("ren-play");
        game.release(&DXVK, "dxvk");
        game.release(&DXMT, "dxmt");
        for renderer in ["dxvk", "dxmt", "dxvk"] {
            game.choose(Some(renderer));
            game.play().unwrap();
            assert_eq!(game.marks(), [renderer]);
            game.is("system32/d3d11.dll", &format!("{renderer}64"));
        }
        assert!(!game.libraries().contains_key("system32/winemetal.dll"));
        // the default engine is used with no profile: the same one, where the app keeps it
        let default = game.paths.native_dir().join("wine").join(WINE_PROGRAM);
        let home = default.parent().unwrap().parent().unwrap();
        std::fs::create_dir_all(home.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&game.engine, home).unwrap();
        std::fs::remove_file(game.root.join("profile.json")).unwrap();
        assert!(pc_profile::read(&game.root).is_none());
        game.play().unwrap();
        assert_eq!(game.marks(), [""; 0]);
        let libraries = game.libraries();
        assert_eq!(libraries.len(), 8, "{libraries:?}");
        assert!(libraries.values().all(|t| t.starts_with("wine")));
    }

    /// REN-04, R19: an install with DXMT writes nothing into the engine.
    #[cfg(unix)]
    #[test]
    fn an_install_with_dxmt_leaves_the_engine_as_it_is() {
        let game = DiscGame::new("ren-r19");
        game.release(&DXMT, "dxmt");
        let job = blazblue(&game.dir);
        let mut profile = fake_profile("BlazBlue Centralfiction");
        profile.renderer = Some("dxmt".into());
        let entries = game.dir.join("roms/pc");
        install_from_job(
            &game.paths,
            &job,
            "BlazBlue Centralfiction/BBCF.exe",
            &profile,
            &entries,
            &Devices(vec![]),
            &|_| {},
        )
        .unwrap();
        let unix = game.engine.join("lib/wine/x86_64-unix/winemetal.so");
        assert_eq!(std::fs::read_to_string(unix).unwrap(), "the engine's own");
        let root = game_root(&game.paths, &entries.join("BlazBlue Centralfiction.pcgame"));
        let dll = root.join("prefix/drive_c/windows/system32/winemetal.dll");
        assert_eq!(std::fs::read_to_string(dll).unwrap(), "dxmt64");
        let marks = Ready::read(&root.join("ready")).unwrap().marks;
        assert!(marks.contains(&"dxmt".to_string()));
        assert!(marks
            .iter()
            .any(|m| m.starts_with("lib:system32/winemetal.dll=")));
        assert!(!marks.contains(&"renderer:changing".to_string()));
    }

    /// REN-04, P3 (d), through the code that sets a game up
    #[test]
    fn a_library_of_someone_else_is_kept_when_a_game_gets_its_first_renderer() {
        for renderer in ["dxvk", "dxmt"] {
            let mut game = Renderers::new("ren-p3");
            game.fill(&game.windows("system32"), &["d3d11.dll"], "mine");
            game.play(renderer);
            game.is("d3d11.dll", renderer);
            assert_eq!(
                game.text("d3d11.dll.vuretro-kept"),
                [Some("mine64".into()), None]
            );
            assert_eq!(game.text("dxgi.dll.vuretro-kept"), [None, None]);
        }
    }

    /// REN-04: DXMT runs from a copy of the engine that has DXMT's libraries. Wine's own, of the
    /// engine the copy was made of, are still known: they are not kept beside for nothing.
    #[test]
    fn wines_own_libraries_are_known_to_the_engine_copy_of_dxmt() {
        let mut game = Renderers::new("ren-copy");
        game.env.wine = game.with_a_copy_for_dxmt().1;
        game.play("dxmt");
        game.is("d3d11.dll", "dxmt");
        for name in DXMT.dlls {
            assert_eq!(
                game.text(&format!("{name}.vuretro-kept")),
                [None, None],
                "{name}"
            );
        }
    }

    /// REN-04, P1
    #[test]
    fn direct3d_9_is_wines_own_again_after_dxvk() {
        let mut game = Renderers::new("ren-p1");
        game.play("dxvk9");
        game.is("d3d9.dll", "dxvk9");
        game.put_back("dxvk9");
        game.is("d3d9.dll", "wine");
    }

    /// REN-04, P4: D3DMetal is only ever in `system32`.
    #[test]
    fn putting_d3dmetal_back_does_not_look_at_the_32_bit_folder() {
        let game = Renderers::new("ren-p4");
        let names = ["d3d10.dll", "d3d11.dll"];
        let toolkit = gptk::dir(&game.paths).join("lib/wine/x86_64-windows");
        game.fill(&toolkit, &names, "apple");
        game.fill(&game.windows("system32"), &names, "apple");
        game.fill(&game.windows("syswow64"), &names, "mine");
        game.put_back(gptk::MARK);
        assert_eq!(game.text("d3d10.dll"), [None, Some("mine32".into())]);
        assert_eq!(
            game.text("d3d11.dll"),
            [Some("wine64".into()), Some("mine32".into())]
        );
    }

    /// REN-04, R15, with the folders a game really gets: each kind is known only where it belongs.
    #[test]
    fn a_release_is_known_only_in_the_folder_of_its_own_kind() {
        let game = Renderers::new("ren-r15");
        let release = game.paths.native_dir().join("wine").join(DXMT.dir);
        let name = "winemetal.dll";
        for (from, to) in [(DXMT.x32, "system32"), (DXMT.x64, "syswow64")] {
            std::fs::copy(release.join(from).join(name), game.windows(to).join(name)).unwrap();
        }
        game.put_back("dxmt");
        assert_eq!(
            game.text(name),
            [Some("dxmt32".into()), Some("dxmt64".into())]
        );
        for (from, to) in [(DXMT.x64, "system32"), (DXMT.x32, "syswow64")] {
            std::fs::copy(release.join(from).join(name), game.windows(to).join(name)).unwrap();
        }
        game.put_back("dxmt");
        assert_eq!(game.text(name), [None, None]);
    }

    /// REN-04, R11 and R10: a Windows of one kind, and a game's own library in its folder
    #[test]
    fn a_windows_with_no_32_bit_part_and_the_games_own_library() {
        let mut game = Renderers::new("ren-r11");
        std::fs::remove_dir_all(game.windows("syswow64")).unwrap();
        std::fs::create_dir_all(game.dir.join("game")).unwrap();
        std::fs::write(game.dir.join("game/d3d9.dll"), "mine").unwrap();
        game.play("dxvk9");
        assert_eq!(game.text("d3d9.dll"), [Some("dxvk964".into()), None]);
        game.put_back("dxvk9");
        assert_eq!(game.text("d3d9.dll"), [Some("wine64".into()), None]);
        assert!(!game.windows("syswow64").exists());
        assert_eq!(
            std::fs::read(game.dir.join("game/d3d9.dll")).unwrap(),
            b"mine"
        );
    }

    #[test]
    fn dxvk_is_copied_where_each_kind_of_windows_looks_for_its_libraries() {
        let dxvk = temp("dxvk-release");
        for arch in ["x32", "x64"] {
            std::fs::create_dir_all(dxvk.join(arch)).unwrap();
            for dll in DXVK.dlls {
                std::fs::write(dxvk.join(arch).join(dll), arch).unwrap();
            }
        }
        let prefix = temp("dxvk-prefix");
        let windows = prefix.join("drive_c/windows");
        std::fs::create_dir_all(windows.join("system32")).unwrap();
        std::fs::create_dir_all(windows.join("syswow64")).unwrap();
        let paths = Paths::new(temp("dxvk-data"));
        let put = |prefix: &Path| {
            let folders = library_folders(&paths, Path::new("/nowhere/bin/wine"), prefix);
            let mut ready = Ready {
                program: "C:\\g.exe".into(),
                size: "800x600".into(),
                mode: "desktop".into(),
                marks: Vec::new(),
            };
            let source = |folder, bits| RendererSource {
                folder,
                from: dxvk.join(bits),
                names: DXVK.dlls.to_vec(),
            };
            let (outcomes, stopped) = settle_renderer(
                &folders,
                "dxvk",
                &mut ready,
                &prefix.join("ready"),
                || Ok(vec![source("system32", "x64"), source("syswow64", "x32")]),
                &|_| {},
            );
            assert_eq!((renderer_files::failure(&outcomes), stopped), (None, None));
        };
        put(&prefix);
        assert_eq!(
            std::fs::read(windows.join("system32/d3d11.dll")).unwrap(),
            b"x64"
        );
        assert_eq!(
            std::fs::read(windows.join("syswow64/d3d10core.dll")).unwrap(),
            b"x32"
        );
        // a Windows with no syswow64 gets the 64-bit ones only
        let small = temp("dxvk-small");
        std::fs::create_dir_all(small.join("drive_c/windows/system32")).unwrap();
        put(&small);
        assert!(small.join("drive_c/windows/system32/d3d11.dll").is_file());
        for d in [dxvk, prefix, small, paths.data_dir().to_path_buf()] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    /// Needs the network: DXVK is fetched, checked against its SHA-256 and unpacked.
    #[test]
    #[ignore]
    fn fetches_the_real_dxvk() {
        NO_RENDERER.with(|n| *n.borrow_mut() = None);
        let dir = temp("dxvk-real");
        let paths = Paths::new(dir.to_str().unwrap());
        let found = dxvk_dir(&paths, &DXVK, &|l| println!("{l}")).unwrap();
        for arch in ["x32", "x64"] {
            for dll in DXVK.dlls {
                assert!(found.join(arch).join(dll).metadata().unwrap().len() > 100_000);
            }
        }
        // the second time nothing is fetched
        assert_eq!(
            dxvk_dir(&paths, &DXVK, &|_| panic!("fetched again")).unwrap(),
            found
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_overrides_of_a_recipe_are_added_to_those_of_wine() {
        let recipe = pc_recipes::parse(
            r#"[{"id":"a","name":"A","detect":["X"],"overrides":["quartz=n,b","msvcrt=n"],"renderer":"dxvk"}]"#,
        )
        .unwrap();
        let l = Launch::of(recipe.first(), true);
        let s = spec(
            Path::new("/w/bin/wine"),
            Path::new("/d"),
            "R:\\G.EXE",
            "640x480",
            &l,
        );
        let o = &s
            .env
            .iter()
            .find(|(k, _)| k == "WINEDLLOVERRIDES")
            .unwrap()
            .1;
        assert_eq!(
            o,
            "mscoree,mshtml=;ddraw=n,b;d3d11,d3d10core,dxgi=n,b;quartz=n,b;msvcrt=n"
        );
        // a game that no recipe knows has none
        let none = Launch::of(None, false);
        assert!(!none.dxvk && none.overrides.is_empty());
    }

    #[test]
    fn winetricks_runs_only_the_verbs_that_were_not_run_and_without_questions() {
        let recipe = pc_recipes::parse(
            r#"[{"id":"a","name":"A","detect":["X"],"winetricks":["vcrun2015","corefonts"]}]"#,
        )
        .unwrap();
        let marks = vec!["winetricks:corefonts".to_string(), "rev-1".to_string()];
        assert_eq!(pending_verbs(&recipe[0], &marks), ["vcrun2015"]);
        assert!(pending_verbs(
            &recipe[0],
            &["winetricks:vcrun2015".into(), "winetricks:corefonts".into()]
        )
        .is_empty());
        let c = winetricks_command(
            Path::new("/usr/local/bin/winetricks"),
            Path::new("/w/bin/wine"),
            Path::new("/data/prefix"),
            &["vcrun2015"],
        );
        let args: Vec<_> = c
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args, ["-q", "vcrun2015"]);
        let env = |k: &str| {
            c.get_envs()
                .find(|(n, _)| *n == k)
                .and_then(|(_, v)| v)
                .map(|v| v.to_string_lossy().into_owned())
        };
        assert_eq!(env("WINE").as_deref(), Some("/w/bin/wine"));
        assert_eq!(env("WINEPREFIX").as_deref(), Some("/data/prefix"));
        assert!(
            env("PATH").unwrap().starts_with("/w/bin:"),
            "Wine's own programs first"
        );
    }

    #[test]
    fn the_installer_of_a_disc_is_found_by_the_recipe_by_autorun_or_by_its_name() {
        let game = temp("installer");
        std::fs::create_dir_all(game.join("Install")).unwrap();
        std::fs::write(game.join("Install/Setup.exe"), "x").unwrap();
        std::fs::write(game.join("GAME.EXE"), "x").unwrap();
        let generic = Recipe::generic();
        // a usual name, in any letter case
        assert_eq!(
            find_installer(&game, &generic).unwrap(),
            "D:\\Install\\Setup.exe"
        );
        // autorun names an installer: it wins over the usual names
        std::fs::write(game.join("SETUP.EXE"), "x").unwrap();
        std::fs::write(
            game.join("autorun.inf"),
            "[autorun]\nopen=install\\setup.exe /a\n",
        )
        .unwrap();
        assert_eq!(
            find_installer(&game, &generic).unwrap(),
            "D:\\Install\\Setup.exe"
        );
        // autorun that names the game itself is not an installer
        std::fs::write(game.join("autorun.inf"), "[autorun]\nopen=game.exe\n").unwrap();
        assert_eq!(find_installer(&game, &generic).unwrap(), "D:\\SETUP.EXE");
        // a recipe names its own, and its folder on the drive comes first
        let recipe = pc_recipes::parse(
            r#"[{"id":"a","name":"A","detect":["X"],"drive_folder":"GAMEDIR","installer":"D:\\install\\setup.exe"}]"#,
        )
        .unwrap();
        assert_eq!(
            find_installer(&game, &recipe[0]).unwrap(),
            "D:\\GAMEDIR\\Install\\Setup.exe"
        );
        // a disc with none
        let none = temp("noinstaller");
        std::fs::write(none.join("GAME.EXE"), "x").unwrap();
        assert!(find_installer(&none, &generic).is_none());
        for d in [game, none] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    /// Lines of `autorun.inf` and the installer they name on the disc of [`AUTORUN_DISC`]. A line
    /// that names none leaves the usual name, `SETUP.EXE`.
    const AUTORUN_LINES: [(&str, &str); 18] = [
        // these worked before
        ("open=inst.exe /setup", "inst.exe"),
        ("OPEN=INSTALLER.EXE", "installer.exe"),
        ("open=installer.exe /s", "installer.exe"),
        ("open=Tools\\Setup.exe", "Tools/Setup.exe"),
        ("open=\\Tools\\Setup.exe -a", "Tools/Setup.exe"),
        ("open=Été/setup.exe é", "Été/setup.exe"),
        // spaces and tabs around the value
        ("open = installer.exe", "installer.exe"),
        ("open= installer.exe", "installer.exe"),
        ("\topen\t=\t installer.exe \t", "installer.exe"),
        ("open = installer.exe /s", "installer.exe"),
        ("open = Tools\\Setup.exe", "Tools/Setup.exe"),
        ("open =  Été\\setup.exe é", "Été/setup.exe"),
        ("open =  setupé.exe é", "setupé.exe"),
        // a path in quotes
        (
            "open=\"My Tools\\my setup.exe\" /s",
            "My Tools/my setup.exe",
        ),
        ("open = \"My Tools\\my setup.exe\"", "My Tools/my setup.exe"),
        // no program
        ("open = setup", "SETUP.EXE"),
        ("open =", "SETUP.EXE"),
        ("open = missing setup.exe", "SETUP.EXE"),
    ];

    const AUTORUN_DISC: [&str; 7] = [
        "SETUP.EXE",
        "inst.exe",
        "installer.exe",
        "setupé.exe",
        "Tools/Setup.exe",
        "Été/setup.exe",
        "My Tools/my setup.exe",
    ];

    /// The files of `autorun.inf` tried for a line: with either line end, and as the last line.
    fn autoruns(line: &str) -> [String; 3] {
        [
            format!("[autorun]\r\n{line}\r\nicon=a.ico\r\n"),
            format!("[autorun]\n{line}\nicon=a.ico\n"),
            format!("[autorun]\r\n{line}"),
        ]
    }

    #[test]
    fn the_installer_autorun_names_is_found_however_the_line_is_written() {
        let game = temp("autorun-lines");
        for file in AUTORUN_DISC {
            let file = game.join(file);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "x").unwrap();
        }
        for (line, want) in AUTORUN_LINES {
            for text in autoruns(line) {
                std::fs::write(game.join("autorun.inf"), &text).unwrap();
                assert_eq!(
                    find_installer(&game, &Recipe::generic()),
                    Some(format!("D:\\{}", want.replace('/', "\\"))),
                    "{text:?}"
                );
            }
        }
        std::fs::remove_dir_all(game).unwrap();
    }

    /// A small ISO 9660 image: [`AUTORUN_DISC`] (each file one byte) and this `autorun.inf`.
    fn autorun_image(autorun: &str) -> Vec<u8> {
        const SECTOR: usize = 2048;
        const ROOT: usize = 17;
        fn record(name: &[u8], sector: usize, size: usize, folder: bool) -> Vec<u8> {
            let mut r = vec![0u8; (33 + name.len()).next_multiple_of(2)];
            r[0] = r.len() as u8;
            r[2..6].copy_from_slice(&(sector as u32).to_le_bytes());
            r[10..14].copy_from_slice(&(size as u32).to_le_bytes());
            r[25] = if folder { 2 } else { 0 };
            r[32] = name.len() as u8;
            r[33..33 + name.len()].copy_from_slice(name);
            r
        }
        let mut disc = vec![0u8; (ROOT + 1) * SECTOR];
        disc[16 * SECTOR] = 1;
        disc[16 * SECTOR + 1..16 * SECTOR + 6].copy_from_slice(b"CD001");
        disc[16 * SECTOR + 156..16 * SECTOR + 190].copy_from_slice(&record(
            &[0],
            ROOT,
            SECTOR,
            true,
        ));
        let mut add = |data: &[u8]| {
            let at = disc.len() / SECTOR;
            disc.extend_from_slice(data);
            disc.resize((at + 1) * SECTOR, 0);
            at
        };
        let mut root = record(
            b"AUTORUN.INF;1",
            add(autorun.as_bytes()),
            autorun.len(),
            false,
        );
        for file in AUTORUN_DISC {
            let data = add(b"x");
            match file.split_once('/') {
                Some((folder, name)) => {
                    let inside = add(&record(name.as_bytes(), data, 1, false));
                    root.extend(record(folder.as_bytes(), inside, SECTOR, true));
                }
                None => root.extend(record(file.as_bytes(), data, 1, false)),
            }
        }
        disc[ROOT * SECTOR..ROOT * SECTOR + root.len()].copy_from_slice(&root);
        disc
    }

    #[test]
    fn the_installer_autorun_names_in_a_disc_image_is_found_however_the_line_is_written() {
        let dir = temp("autorun-image");
        let image = dir.join("disc.iso");
        for (line, want) in AUTORUN_LINES {
            for text in autoruns(line) {
                std::fs::write(&image, autorun_image(&text)).unwrap();
                let iso = Iso::open(&image).unwrap();
                // spelled as autorun.inf has it, so letter case is not compared
                let found = installer_in_iso(&iso).unwrap();
                assert!(found.eq_ignore_ascii_case(want), "{text:?}: {found}");
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn programs(list: &[(&str, u64)]) -> std::collections::BTreeMap<PathBuf, u64> {
        list.iter().map(|(p, n)| (PathBuf::from(p), *n)).collect()
    }

    #[test]
    fn regsvr32_does_nothing_while_an_installer_runs_and_comes_back_after() {
        let c = temp("quiet-regsvr");
        for d in ["system32", "syswow64"] {
            std::fs::create_dir_all(c.join("windows").join(d)).unwrap();
            std::fs::write(c.join("windows").join(d).join("regsvr32.exe"), "real").unwrap();
        }
        {
            let _q = QuietRegsvr::new(&c);
            let during = std::fs::read(c.join("windows/syswow64/regsvr32.exe")).unwrap();
            assert_eq!(during, succeed_exe());
            assert_eq!(&during[..2], b"MZ");
        }
        for d in ["system32", "syswow64"] {
            let back = std::fs::read(c.join("windows").join(d).join("regsvr32.exe")).unwrap();
            assert_eq!(back, b"real");
            assert!(!c
                .join("windows")
                .join(d)
                .join("regsvr32.exe.vuretro")
                .exists());
        }
        // an install that ended before it put things back is undone by the next one
        std::fs::write(c.join("windows/system32/regsvr32.exe.vuretro"), "real").unwrap();
        std::fs::write(c.join("windows/system32/regsvr32.exe"), succeed_exe()).unwrap();
        drop(QuietRegsvr::new(&c));
        assert_eq!(
            std::fs::read(c.join("windows/system32/regsvr32.exe")).unwrap(),
            b"real"
        );
        std::fs::remove_dir_all(c).unwrap();
    }

    /// A disc image made by the system (`hdiutil`), so that this runs on macOS only.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_installer_of_a_disc_image_is_found_inside_it_and_its_kind_is_read() {
        let d = temp("iso-installer");
        let disc = d.join("disc");
        std::fs::create_dir_all(disc.join("Data")).unwrap();
        std::fs::write(disc.join("Data/file.dat"), "x").unwrap();
        // a setup that says what it is made with, and an autorun that names it
        std::fs::write(disc.join("Setup.exe"), b"MZ....Nullsoft Install System....").unwrap();
        std::fs::write(disc.join("autorun.inf"), "[autorun]\r\nopen=Setup.exe\r\n").unwrap();
        let image = d.join("Some Game.iso");
        let made = Command::new("hdiutil")
            .args(["makehybrid", "-iso", "-joliet", "-o"])
            .arg(&image)
            .arg(&disc)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        let iso = Iso::open(&image).unwrap();
        assert_eq!(installer_in_iso(&iso).as_deref(), Some("Setup.exe"));
        let info = inspect_installer(&image).unwrap();
        assert_eq!(info.kind, "nsis");
        assert!(info.silent);
        assert_eq!(info.file, image.to_string_lossy());
        // a disc with no installer says so
        let empty = d.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        std::fs::write(empty.join("readme.txt"), "x").unwrap();
        let bare = d.join("Bare.iso");
        let made = Command::new("hdiutil")
            .args(["makehybrid", "-iso", "-joliet", "-o"])
            .arg(&bare)
            .arg(&empty)
            .output()
            .unwrap();
        assert!(made.status.success());
        assert!(inspect_installer(&bare)
            .unwrap_err()
            .contains("no installer"));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn the_guess_of_the_app_is_told_to_the_wizard_for_a_program_but_never_for_an_installer() {
        let d = temp("guess");
        std::fs::create_dir_all(d.join("Game/data")).unwrap();
        for f in ["Game.exe", "a.dat", "b.dat"] {
            std::fs::write(d.join("Game").join(f), b"MZ plain program").unwrap();
        }
        // a program with its data beside it: the guess is a game that is there already
        assert!(
            inspect_installer(&d.join("Game/Game.exe"))
                .unwrap()
                .preinstalled
        );
        // a program that says what it is made with is an installer, whatever is beside it
        std::fs::write(d.join("Game/Other.exe"), b"MZ Nullsoft Install System").unwrap();
        assert!(
            !inspect_installer(&d.join("Game/Other.exe"))
                .unwrap()
                .preinstalled
        );
        // the same program alone in its folder
        std::fs::create_dir_all(d.join("alone")).unwrap();
        std::fs::write(d.join("alone/Game.exe"), b"MZ plain program").unwrap();
        assert!(
            !inspect_installer(&d.join("alone/Game.exe"))
                .unwrap()
                .preinstalled
        );
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Needs a disc image of a game: `VURETRO_TEST_ISO=/path/to/game.iso`.
    #[test]
    #[ignore]
    fn the_installer_of_a_real_disc_image() {
        let image = std::env::var("VURETRO_TEST_ISO").expect("VURETRO_TEST_ISO");
        let info = inspect_installer(Path::new(&image)).unwrap();
        println!("{info:?}");
        assert!(!info.name.is_empty());
    }

    #[test]
    fn a_program_with_its_data_beside_it_is_a_game_that_is_there_already() {
        let d = temp("preinstalled");
        std::fs::create_dir_all(d.join("Game Files/resources")).unwrap();
        for f in ["FeedingFrenzy.exe", "GDF.dll", "FFArchive.saf"] {
            std::fs::write(d.join("Game Files").join(f), "x").unwrap();
        }
        assert!(is_preinstalled(&d.join("Game Files/FeedingFrenzy.exe")));
        // an installer by its name, or a program alone in its folder, is not
        std::fs::write(d.join("Game Files/setup.exe"), "x").unwrap();
        assert!(!is_preinstalled(&d.join("Game Files/setup.exe")));
        std::fs::create_dir_all(d.join("alone")).unwrap();
        std::fs::write(d.join("alone/tool.exe"), "x").unwrap();
        assert!(!is_preinstalled(&d.join("alone/tool.exe")));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn of_the_programs_an_installer_adds_the_game_is_chosen_not_its_helpers() {
        let before = programs(&[("/c/Old/old.exe", 5)]);
        let after = programs(&[
            ("/c/Old/old.exe", 5),
            ("/c/Games/Cool Game/unins000.exe", 900),
            ("/c/Games/Cool Game/COOLGAME.EXE", 300),
            ("/c/Games/Cool Game/editor.exe", 700),
            ("/c/Games/Cool Game/config.exe", 800),
        ]);
        // the one with the name of the game, though a bigger one is there
        let chosen = choose_installed(&before, &after, "cool-game-1999").unwrap();
        assert_eq!(chosen, PathBuf::from("/c/Games/Cool Game/COOLGAME.EXE"));
        // no name in common: the biggest that is not a helper
        let chosen = choose_installed(&before, &after, "zzz").unwrap();
        assert_eq!(chosen, PathBuf::from("/c/Games/Cool Game/editor.exe"));
        // only helpers were added: one of them rather than nothing
        let only = programs(&[("/c/Old/old.exe", 5), ("/c/G/unins000.exe", 9)]);
        assert!(choose_installed(&before, &only, "g").is_ok());
        // nothing was added: the installer was not finished
        assert!(choose_installed(&before, &before, "g")
            .unwrap_err()
            .contains("finished"));
    }

    #[test]
    fn the_programs_of_windows_itself_are_not_what_an_installer_added() {
        let c = temp("drive-c");
        std::fs::create_dir_all(c.join("windows/system32")).unwrap();
        std::fs::create_dir_all(c.join("Games/X")).unwrap();
        std::fs::write(c.join("windows/system32/notepad.exe"), "x").unwrap();
        std::fs::write(c.join("Games/X/x.EXE"), "x").unwrap();
        std::fs::write(c.join("Games/X/readme.txt"), "x").unwrap();
        let found = programs_under(&c);
        assert_eq!(found.len(), 1);
        let (file, _) = found.iter().next().unwrap();
        assert_eq!(windows_path(&c, file).unwrap(), "C:\\Games\\X\\x.EXE");
        std::fs::remove_dir_all(c).unwrap();
    }

    #[test]
    fn a_program_installed_on_c_is_started_from_its_own_folder() {
        let root = temp("started-from");
        std::fs::create_dir_all(root.join("prefix/drive_c/Games/X")).unwrap();
        std::fs::create_dir_all(root.join("game")).unwrap();
        let wine = Path::new("/w/bin/wine");
        let l = Launch::of(None, true);
        let installed = spec(wine, &root, "C:\\games\\x\\x.exe", "800x600", &l);
        assert_eq!(installed.cwd.unwrap(), root.join("prefix/drive_c/Games/X"));
        // one on the CD drive, or one whose folder is not there, starts in the game's files
        let on_cd = spec(wine, &root, "D:\\X.EXE", "800x600", &l);
        assert_eq!(on_cd.cwd.unwrap(), root.join("game"));
        let missing = spec(wine, &root, "C:\\Nope\\x.exe", "800x600", &l);
        assert_eq!(missing.cwd.unwrap(), root.join("game"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_command_that_hangs_is_ended_and_one_that_fails_says_why() {
        let dir = temp("bounded");
        let log = dir.join("out.log");
        let limit = std::time::Duration::from_millis(300);
        // done in time
        assert!(run_bounded(
            Command::new("/bin/sh").args(["-c", "echo hi"]),
            limit * 10,
            &log
        )
        .is_ok());
        // a failure carries what the command said last
        let err = run_bounded(
            Command::new("/bin/sh").args(["-c", "echo one; echo two >&2; exit 3"]),
            limit * 10,
            &log,
        )
        .unwrap_err();
        assert!(err.contains("two") && err.contains("3"), "{err}");
        // one that hangs is ended after the limit, even when something it started keeps going
        let started = std::time::Instant::now();
        let err = run_bounded(
            Command::new("/bin/sh").args(["-c", "sleep 30 & wait"]),
            limit,
            &log,
        )
        .unwrap_err();
        assert!(err.contains("was ended"), "{err}");
        assert!(started.elapsed().as_secs() < 5);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_cd_drive_of_a_game_is_right_only_when_it_points_where_its_recipe_says() {
        let root = temp("cd-right");
        let (game, cdroot) = (root.join("game"), root.join("cdroot"));
        std::fs::create_dir_all(&game).unwrap();
        std::fs::create_dir_all(root.join("prefix/dosdevices")).unwrap();
        let prefix = root.join("prefix");
        let road_rash = pc_recipes::by_id("road-rash");
        let generic = pc_recipes::by_id("generic");
        // no drive at all
        assert!(!cd_drive_is_right(&prefix, road_rash, &game, &cdroot));
        // the drive of a game of unknown recipe (the files themselves) is wrong for Road Rash,
        // whose files are under a folder of the drive
        setup_cd_drive(&prefix, generic, &game, &cdroot, "x").unwrap();
        assert!(cd_drive_is_right(&prefix, generic, &game, &cdroot));
        assert!(!cd_drive_is_right(&prefix, road_rash, &game, &cdroot));
        // made again for Road Rash, it is right for it and wrong for the other
        setup_cd_drive(&prefix, road_rash, &game, &cdroot, "x").unwrap();
        assert!(cd_drive_is_right(&prefix, road_rash, &game, &cdroot));
        assert!(!cd_drive_is_right(&prefix, generic, &game, &cdroot));
        assert!(
            cdroot.join("ROADRASH").exists()
                || std::fs::symlink_metadata(cdroot.join("ROADRASH")).is_ok()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    /// A zip with the given files (names and contents).
    fn make_zip(path: &Path, files: &[(&str, &str)]) {
        let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, body) in files {
            w.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            std::io::Write::write_all(&mut w, body.as_bytes()).unwrap();
        }
        w.finish().unwrap();
    }

    #[test]
    fn a_zip_with_one_folder_is_unpacked_as_the_game_and_only_once() {
        let dir = temp("zip-game");
        let zip = dir.join("Mega Man X8.zip");
        make_zip(
            &zip,
            &[
                ("megaman-x8/Megaman X8.exe", "exe"),
                ("megaman-x8/SetupReg.exe", "setup"),
                ("megaman-x8/ogg/a.ogg", "sound"),
            ],
        );
        assert!(is_archive(&zip));
        let root = dir.join("pc/mega");
        let game = unpack_into_game(&zip, &root, &|_| {}).unwrap();
        // the folder inside the zip is the game's folder: its files are at the top
        assert_eq!(game, root.join("game"));
        assert_eq!(std::fs::read(game.join("Megaman X8.exe")).unwrap(), b"exe");
        assert!(game.join("ogg/a.ogg").is_file());
        assert!(!root.join("game.unpacking").exists(), "no leftover");
        // the recipe is known from the files
        assert_eq!(pc_recipes::for_disc(&game).unwrap().id, "megaman-x8");
        // the second time nothing is unpacked: a file that was changed stays changed
        std::fs::write(game.join("Megaman X8.exe"), "changed").unwrap();
        unpack_into_game(&zip, &root, &|l| panic!("unpacked again: {l}")).unwrap();
        assert_eq!(
            std::fs::read(game.join("Megaman X8.exe")).unwrap(),
            b"changed"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_archive_with_files_at_the_top_is_unpacked_as_it_is_and_a_bad_one_is_refused() {
        let dir = temp("zip-flat");
        let zip = dir.join("flat.zip");
        make_zip(&zip, &[("GAME.EXE", "a"), ("DATA/x.bin", "b")]);
        let game = unpack_into_game(&zip, &dir.join("a"), &|_| {}).unwrap();
        assert!(game.join("GAME.EXE").is_file() && game.join("DATA/x.bin").is_file());
        // not an archive at all: refused, and nothing is left that says it was unpacked
        let bad = dir.join("bad.zip");
        std::fs::write(&bad, "not a zip").unwrap();
        assert!(unpack_into_game(&bad, &dir.join("b"), &|_| {}).is_err());
        assert!(!dir.join("b/unpacked").exists());
        // a name that would leave the folder is refused
        let evil = dir.join("evil.zip");
        make_zip(&evil, &[("../evil.txt", "x")]);
        assert!(unpack_into_game(&evil, &dir.join("c"), &|_| {}).is_err());
        assert!(!dir.join("evil.txt").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A disk that says what the test wants, and notes what it was asked and what existed then.
    struct FakeDisk {
        free: Option<u64>,
        asked: std::cell::RefCell<Vec<PathBuf>>,
        part_existed: std::cell::Cell<bool>,
        root: PathBuf,
    }

    impl FakeDisk {
        fn new(free: Option<u64>, root: &Path) -> Self {
            FakeDisk {
                free,
                asked: Default::default(),
                part_existed: Default::default(),
                root: root.to_path_buf(),
            }
        }
    }

    impl crate::archive::staging::FreeSpace for FakeDisk {
        fn free_on(&self, path: &Path) -> Option<(u64, String)> {
            self.asked.borrow_mut().push(path.to_path_buf());
            self.part_existed
                .set(self.root.join("game.unpacking").exists() || self.root.join("game").exists());
            self.free.map(|f| (f, "Fake Disk".to_string()))
        }
    }

    #[test]
    fn a_game_archive_that_does_not_fit_stops_before_anything_is_written() {
        let dir = temp("zip-space");
        let zip = dir.join("Big.zip");
        make_zip(&zip, &[("G/a.exe", "aaaa"), ("G/b.dat", "bbbbbb")]);
        let root = dir.join("pc/big");
        // 10 bytes of files, the 500 MB margin, 200 MB free
        let disk = FakeDisk::new(Some(200_000_000), &root);
        let err = unpack_into_game_with(&zip, &root, &|_| {}, &disk).unwrap_err();
        assert_eq!(
            err,
            "Not enough free space: about 0.5 GB are needed, 0.2 GB are free on Fake Disk"
        );
        // nothing was made: not the game's folder, not the folder of its files
        assert!(!root.exists(), "no folder is created before the check");
        assert!(!dir.join("pc").exists());
        // the disk was asked once, about a folder that exists (the check runs before the folder)
        let asked = disk.asked.borrow();
        assert_eq!(asked.len(), 1);
        assert!(asked[0].starts_with(&dir), "{asked:?}");
        assert!(!disk.part_existed.get());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn room_exactly_for_the_files_and_the_margin_unpacks() {
        let dir = temp("zip-fits");
        let zip = dir.join("Small.zip");
        make_zip(&zip, &[("G/a.exe", "aaaa"), ("G/b.dat", "bbbbbb")]);
        let root = dir.join("pc/small");
        let disk = FakeDisk::new(Some(500_000_010), &root);
        let game = unpack_into_game_with(&zip, &root, &|_| {}, &disk).unwrap();
        assert!(game.join("a.exe").is_file() && game.join("b.dat").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_disk_that_cannot_be_read_is_said_and_does_not_stop_the_unpack() {
        let dir = temp("zip-unknown-space");
        let zip = dir.join("Small.zip");
        make_zip(&zip, &[("G/a.exe", "a"), ("G/b.dat", "b")]);
        let root = dir.join("pc/small");
        let disk = FakeDisk::new(None, &root);
        let lines = std::cell::RefCell::new(Vec::<String>::new());
        let game = unpack_into_game_with(
            &zip,
            &root,
            &|l| lines.borrow_mut().push(l.to_string()),
            &disk,
        )
        .unwrap();
        assert!(game.join("a.exe").is_file());
        let lines = lines.borrow();
        assert!(
            lines
                .iter()
                .any(|l| l.contains("free space") && l.contains("could not be read")),
            "{lines:?}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_unpack_line_promises_no_time() {
        let dir = temp("zip-text");
        let zip = dir.join("Small.zip");
        make_zip(&zip, &[("G/a.exe", "a"), ("G/b.dat", "b")]);
        let root = dir.join("pc/small");
        let disk = FakeDisk::new(Some(u64::MAX), &root);
        let lines = std::cell::RefCell::new(Vec::<String>::new());
        unpack_into_game_with(
            &zip,
            &root,
            &|l| lines.borrow_mut().push(l.to_string()),
            &disk,
        )
        .unwrap();
        let lines = lines.borrow();
        assert!(
            lines.iter().any(|l| l == "Unpacking the game's files"),
            "{lines:?}"
        );
        assert!(!lines.iter().any(|l| l.contains("minute")), "{lines:?}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failure_while_unpacking_leaves_neither_game_unpacking_nor_game_nor_the_marker() {
        let dir = temp("zip-cleanup");
        // the first file is written, the second would leave the folder
        let zip = dir.join("evil.zip");
        make_zip(&zip, &[("G/ok.txt", "fine"), ("../evil.txt", "x")]);
        let root = dir.join("pc/evil");
        let disk = FakeDisk::new(Some(u64::MAX), &root);
        assert!(unpack_into_game_with(&zip, &root, &|_| {}, &disk).is_err());
        for left in ["game.unpacking", "game", "unpacked"] {
            assert!(!root.join(left).exists(), "{left} is left behind");
        }
        // a broken archive (the list cannot be read) leaves nothing either
        let bad = dir.join("bad.zip");
        std::fs::write(&bad, "not a zip").unwrap();
        let root = dir.join("pc/bad");
        assert!(unpack_into_game_with(&bad, &root, &|_| {}, &disk).is_err());
        for left in ["game.unpacking", "game", "unpacked"] {
            assert!(!root.join(left).exists(), "{left} is left behind");
        }
        // and a half-unpacked folder of an earlier run is cleared, not built upon
        std::fs::create_dir_all(root.join("game.unpacking")).unwrap();
        std::fs::write(root.join("game.unpacking/old.txt"), "old").unwrap();
        let ok = dir.join("ok.zip");
        make_zip(&ok, &[("a.exe", "a"), ("b.dat", "b")]);
        let game = unpack_into_game_with(&ok, &root, &|_| {}, &disk).unwrap();
        assert!(!game.join("old.txt").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_blazblue_shaped_archive_lands_as_the_game_with_the_loose_files_dropped() {
        let dir = temp("zip-blazblue");
        let zip = dir.join("BlazBlue-AnkerGames.zip");
        let bbcf = "BlazBlue Centralfiction";
        make_zip(
            &zip,
            &[
                ("AnkerGames - Free Pre-installed PC Games.url", "u"),
                ("Read Me.txt", "r"),
                ("Run Me!.bat", "b"),
                (&format!("{bbcf}/BBCF.exe"), "exe"),
                (&format!("{bbcf}/data/a.bin"), "d"),
                (&format!("{bbcf}/Digital Extras/x.jpg"), "j"),
                (&format!("{bbcf}/steam_api.dll"), "s"),
                (&format!("{bbcf}/steam_api.rne"), "s"),
                (&format!("{bbcf}/steam_emu.ini"), "s"),
            ],
        );
        let root = dir.join("pc/bb");
        let game = unpack_into_game(&zip, &root, &|_| {}).unwrap();
        assert_eq!(game, root.join("game"));
        assert_eq!(std::fs::read(game.join("BBCF.exe")).unwrap(), b"exe");
        assert!(game.join("data/a.bin").is_file());
        assert!(game.join("Digital Extras/x.jpg").is_file());
        assert!(!game.join(bbcf).exists(), "one level too deep");
        assert!(!game.join("Run Me!.bat").exists() && !game.join("Read Me.txt").exists());
        // the game is then seen as already installed, the loose files do not count as siblings
        assert!(is_preinstalled(&game.join("BBCF.exe")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn loose_notes_and_scene_folders_at_the_top_are_removed_and_the_rest_kept() {
        let dir = temp("zip-prune");
        let zip = dir.join("g.zip");
        make_zip(
            &zip,
            &[
                ("GAME.EXE", "a"),
                ("data/x.bin", "b"),
                ("Read Me.txt", "r"),
                ("site.url", "u"),
                ("Crack/c.exe", "c"),
                ("Redist/v.exe", "v"),
            ],
        );
        let game = unpack_into_game(&zip, &dir.join("a"), &|_| {}).unwrap();
        assert!(game.join("GAME.EXE").is_file() && game.join("data/x.bin").is_file());
        for gone in ["Read Me.txt", "site.url", "Crack", "Redist"] {
            assert!(
                !game.join(gone).exists(),
                "{gone} was carried into the game"
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_game_inside_a_scene_named_folder_and_two_real_folders_are_kept_whole() {
        let dir = temp("zip-roots");
        let zip = dir.join("fix.zip");
        make_zip(
            &zip,
            &[("Fix/a.exe", "a"), ("Fix/b.dat", "b"), ("n.txt", "n")],
        );
        let game = unpack_into_game(&zip, &dir.join("a"), &|_| {}).unwrap();
        assert!(game.join("a.exe").is_file() && game.join("b.dat").is_file());
        let zip = dir.join("two.zip");
        make_zip(
            &zip,
            &[("one/a.exe", "a"), ("two/b.dat", "b"), ("n.txt", "n")],
        );
        let game = unpack_into_game(&zip, &dir.join("b"), &|_| {}).unwrap();
        assert!(game.join("one/a.exe").is_file() && game.join("two/b.dat").is_file());
        assert!(!game.join("n.txt").exists());
        // nested single folders are followed
        let zip = dir.join("nested.zip");
        make_zip(
            &zip,
            &[("a/b/g.exe", "a"), ("a/b/d.dat", "b"), ("a/n.nfo", "n")],
        );
        let game = unpack_into_game(&zip, &dir.join("c"), &|_| {}).unwrap();
        assert!(game.join("g.exe").is_file() && game.join("d.dat").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failure_after_the_unpack_removes_the_game_and_leaves_no_marker() {
        let dir = temp("zip-late-failure");
        let zip = dir.join("ok.zip");
        make_zip(&zip, &[("G/a.exe", "a"), ("G/b.dat", "b")]);
        let root = dir.join("pc/late");
        // the marker cannot be written (a folder has its name): the failure comes after the game
        // was placed, so the game has to go
        std::fs::create_dir_all(root.join("unpacked")).unwrap();
        let disk = FakeDisk::new(Some(u64::MAX), &root);
        assert!(unpack_into_game_with(&zip, &root, &|_| {}, &disk).is_err());
        assert!(!root.join("game").exists(), "a half-made game is left");
        assert!(!root.join("game.unpacking").exists());
        assert!(!root.join("unpacked").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_7z_is_unpacked_like_a_zip() {
        let dir = temp("sevenz-game");
        let src = dir.join("src/game");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("GAME.EXE"), "x").unwrap();
        let archive = dir.join("game.7z");
        sevenz_rust2::compress_to_path(dir.join("src"), &archive).unwrap();
        assert!(is_archive(&archive));
        let game = unpack_into_game(&archive, &dir.join("pc"), &|_| {}).unwrap();
        assert!(
            game.join("GAME.EXE").is_file(),
            "{:?}",
            std::fs::read_dir(&game).map(|d| d.count())
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_programs_a_recipe_runs_first_are_on_the_cd_drive_where_the_game_is() {
        let mega = pc_recipes::by_id("megaman-x8");
        assert_eq!(mega.setup, ["SetupReg.exe"]);
        assert_eq!(drive_prefix(mega), "");
        assert_eq!(drive_prefix(pc_recipes::by_id("road-rash")), "ROADRASH\\");
        // the game asks for a window that the app zooms, so it has no frame even when it was set up
        // with one, and no virtual desktop either
        let l = Launch::of(Some(mega), true);
        assert!(!l.framed && l.zoom);
        assert!(Launch::of(Some(pc_recipes::by_id("road-rash")), true).framed);
        let s = spec(
            Path::new("/w/bin/wine"),
            Path::new("/d"),
            mega.program.as_deref().unwrap(),
            &mega.screen,
            &l,
        );
        assert_eq!(s.args, ["R:\\Megaman X8.exe"]);
        assert!(s.zoom, "the app is told to zoom its window");
        let other = spec(
            Path::new("/w/bin/wine"),
            Path::new("/d"),
            "R:\\G.EXE",
            "800x600",
            &Launch::of(None, true),
        );
        assert!(!other.zoom);
    }

    // --- WIZ-ARCHIVE step 4a: placing a game that came installed, base runtimes, staging ---------

    use crate::archive::job::{Found, Job};
    use crate::archive::staging::{Staging, Volumes};
    use vuretro_core::pcprofile::{ArchiveIssue, PcInstallError};

    /// Devices by folder prefix (longest wins), 1 for the rest.
    struct Devices(Vec<(PathBuf, u64)>);

    impl Volumes for Devices {
        fn device(&self, p: &Path) -> Option<u64> {
            self.0
                .iter()
                .filter(|(k, _)| p.starts_with(k))
                .max_by_key(|(k, _)| k.as_os_str().len())
                .map(|(_, d)| *d)
                .or(Some(1))
        }
    }

    /// A `winetricks` that writes what it was asked to a file beside it and fails for `fail`.
    #[cfg(unix)]
    fn fake_winetricks(dir: &Path, fail: Option<&str>) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let tool = dir.join("fake-winetricks");
        let case = match fail {
            Some(v) => format!("case \"$*\" in *{v}*) exit 1;; esac\n"),
            None => String::new(),
        };
        std::fs::write(
            &tool,
            format!(
                "#!/bin/sh\necho \"$@\" >> \"$(dirname \"$0\")/winetricks.log\"\n{case}exit 0\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        FAKE_WINETRICKS.with(|f| *f.borrow_mut() = Some(Ok(tool.clone())));
        tool
    }

    fn winetricks_calls(tool: &Path) -> String {
        std::fs::read_to_string(tool.with_file_name("winetricks.log")).unwrap_or_default()
    }

    /// An unpacked archive waiting in a staging folder under `<dir>/data/native/pc`.
    fn staged(dir: &Path, files: &[(&str, &str)], found: Found, name: &str) -> Job {
        let pc = dir.join("data/native/pc");
        std::fs::create_dir_all(&pc).unwrap();
        let staging = Staging::create(&pc, Path::new("/dl/a.zip"), "test").unwrap();
        for (rel, content) in files {
            let p = staging.content().join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, content).unwrap();
        }
        Job {
            staging,
            archive: PathBuf::from("/dl/a.zip"),
            name: name.into(),
            found,
        }
    }

    fn blazblue(dir: &Path) -> Job {
        staged(
            dir,
            &[
                ("BlazBlue Centralfiction/BBCF.exe", "MZ"),
                ("BlazBlue Centralfiction/data/a.bin", "abc"),
                ("BlazBlue Centralfiction/steam_emu.ini", "i"),
            ],
            Found::Game {
                root_rel: "BlazBlue Centralfiction".into(),
                program_rel: "BlazBlue Centralfiction/BBCF.exe".into(),
                prune: vec![],
            },
            "BlazBlue Centralfiction",
        )
    }

    fn fake_profile(name: &str) -> PcProfile {
        PcProfile {
            name: name.into(),
            window: Some("desktop".into()),
            engine: Some("fake".into()),
            ..PcProfile::default()
        }
    }

    #[test]
    fn the_base_runtimes_are_skipped_only_for_a_game_that_an_installer_installed() {
        let vols = Devices(vec![]);
        let installer = PlaceSource::Installer {
            file: PathBuf::from("/x/setup.exe"),
        };
        assert_eq!(base_marks(&installer), ["installed", "nobase"]);
        for mode in [Place::Copy, Place::Move(&vols)] {
            let folder = PlaceSource::Folder {
                root: PathBuf::from("/x"),
                program: PathBuf::from("/x/g.exe"),
                mode,
            };
            let marks = base_marks(&folder);
            assert_eq!(marks, ["installed"]);
            // and the one mark that controls it reads so
            let recipe = pc_recipes::by_id("generic");
            assert_eq!(
                pending_base_verbs(recipe, &marks, "k"),
                ["corefonts", "vcrun2015"]
            );
        }
        let recipe = pc_recipes::by_id("generic");
        assert!(pending_base_verbs(recipe, &base_marks(&installer), "k").is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn an_installed_game_from_an_archive_is_moved_in_by_rename_and_gets_its_runtimes() {
        use std::os::unix::fs::MetadataExt;
        let dir = temp("arc-game");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let tool = fake_winetricks(&dir, None);
        let job = blazblue(&dir);
        let bbcf = job.content().join("BlazBlue Centralfiction/data/a.bin");
        let inode = std::fs::metadata(&bbcf).unwrap().ino();
        let entries = dir.join("roms/pc");
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());
        let done = install_from_job(
            &paths,
            &job,
            "BlazBlue Centralfiction/BBCF.exe",
            &fake_profile("BlazBlue Centralfiction"),
            &entries,
            &Devices(vec![]),
            &log,
        )
        .unwrap();
        assert_eq!(
            done.program,
            r"C:\Program Files (x86)\BlazBlue Centralfiction\BBCF.exe"
        );
        assert!(!done.runtimes_failed);
        assert!(entries.join("BlazBlue Centralfiction.pcgame").is_file());
        let root = game_root(&paths, &entries.join("BlazBlue Centralfiction.pcgame"));
        let placed = root.join("prefix/drive_c/Program Files (x86)/BlazBlue Centralfiction");
        assert!(placed.join("BBCF.exe").is_file());
        // a rename, not a copy: the very same file (REQ-WIZA-57: no copy function on this path)
        assert_eq!(
            std::fs::metadata(placed.join("data/a.bin")).unwrap().ino(),
            inode
        );
        // the staging is gone
        assert!(!job.staging.root().exists());
        // the base runtimes were asked for (REQ-WIZA-58), and are marked
        let calls = winetricks_calls(&tool);
        assert!(
            calls.contains("corefonts") && calls.contains("vcrun2015"),
            "{calls}"
        );
        let ready = Ready::read(&root.join("ready")).unwrap();
        assert!(ready.marks.contains(&"installed".to_string()));
        assert!(
            !ready.marks.contains(&"nobase".to_string()),
            "{:?}",
            ready.marks
        );
        assert!(ready.marks.contains(&"winetricks:corefonts".to_string()));
        let said = said.borrow();
        assert!(said
            .iter()
            .any(|l| l == "Adding the Windows runtimes the game needs"));
        assert!(said
            .iter()
            .any(|l| l == "Moving the game's files into place"));
        assert_eq!(
            said.iter()
                .filter(|l| l.as_str() == "Adding the Windows runtimes the game needs")
                .count(),
            1
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_program_the_archive_decided_is_the_one_that_plays_even_if_another_is_bigger() {
        let dir = temp("arc-program");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        fake_winetricks(&dir, None);
        let job = staged(
            &dir,
            &[
                ("G/Zed.exe", "MZ"),
                ("G/other.exe", "MZ...................................."),
                ("G/a.dat", "a"),
                ("G/b.dat", "b"),
            ],
            Found::Game {
                root_rel: "G".into(),
                program_rel: "G/Zed.exe".into(),
                prune: vec![],
            },
            "Some Game",
        );
        let done = install_from_job(
            &paths,
            &job,
            "G/Zed.exe",
            &fake_profile("Some Game"),
            &dir.join("roms/pc"),
            &Devices(vec![]),
            &|_| {},
        )
        .unwrap();
        assert!(done.program.ends_with(r"\Zed.exe"), "{}", done.program);
        assert_eq!(done.programs[0], done.program);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_loose_notes_at_the_top_are_not_carried_into_the_game() {
        let dir = temp("arc-prune");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        fake_winetricks(&dir, None);
        let job = staged(
            &dir,
            &[
                ("Game.exe", "MZ"),
                ("data/a.pak", "a"),
                ("data/b.pak", "b"),
                ("Read Me.txt", "r"),
                ("x.url", "u"),
                ("Crack/c.exe", "c"),
            ],
            Found::Game {
                root_rel: String::new(),
                program_rel: "Game.exe".into(),
                prune: vec!["Read Me.txt".into(), "x.url".into(), "Crack".into()],
            },
            "Top Game",
        );
        install_from_job(
            &paths,
            &job,
            "Game.exe",
            &fake_profile("Top Game"),
            &dir.join("roms/pc"),
            &Devices(vec![]),
            &|_| {},
        )
        .unwrap();
        let root = game_root(&paths, &dir.join("roms/pc/Top Game.pcgame"));
        let placed = root.join("prefix/drive_c/Program Files (x86)/Top Game");
        assert!(placed.join("Game.exe").is_file() && placed.join("data/a.pak").is_file());
        for gone in ["Read Me.txt", "x.url", "Crack"] {
            assert!(!placed.join(gone).exists(), "{gone}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_runtime_that_fails_is_one_line_the_game_is_added_and_the_flag_says_so() {
        let dir = temp("arc-runtime-fail");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let tool = fake_winetricks(&dir, Some("vcrun2015"));
        let job = blazblue(&dir);
        let entries = dir.join("roms/pc");
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());
        let done = install_from_job(
            &paths,
            &job,
            "BlazBlue Centralfiction/BBCF.exe",
            &fake_profile("BlazBlue Centralfiction"),
            &entries,
            &Devices(vec![]),
            &log,
        )
        .unwrap();
        assert!(done.runtimes_failed);
        assert!(entries.join("BlazBlue Centralfiction.pcgame").is_file());
        let said = said.borrow();
        assert_eq!(
            said.iter()
                .filter(|l| l.starts_with("vcrun2015 was not installed"))
                .count(),
            1,
            "{said:?}"
        );
        let root = game_root(&paths, &entries.join("BlazBlue Centralfiction.pcgame"));
        let ready = Ready::read(&root.join("ready")).unwrap();
        assert!(ready.marks.contains(&"winetricks:corefonts".to_string()));
        assert!(!ready.marks.contains(&"winetricks:vcrun2015".to_string()));
        assert!(winetricks_calls(&tool).contains("vcrun2015"));
        // no half prefix: the game's files are where they should be
        assert!(root
            .join("prefix/drive_c/Program Files (x86)/BlazBlue Centralfiction/BBCF.exe")
            .is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_winetricks_that_cannot_be_had_is_one_line_and_the_game_is_still_added() {
        let dir = temp("arc-no-winetricks");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        FAKE_WINETRICKS.with(|f| *f.borrow_mut() = Some(Err("no network".into())));
        let job = blazblue(&dir);
        let said = std::cell::RefCell::new(Vec::new());
        let log = |l: &str| said.borrow_mut().push(l.to_string());
        let done = install_from_job(
            &paths,
            &job,
            "BlazBlue Centralfiction/BBCF.exe",
            &fake_profile("BlazBlue Centralfiction"),
            &dir.join("roms/pc"),
            &Devices(vec![]),
            &log,
        )
        .unwrap();
        assert!(done.runtimes_failed);
        assert!(said
            .borrow()
            .iter()
            .any(|l| l.contains("winetricks could not be fetched")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_game_that_is_picked_from_a_folder_gets_the_runtimes_too_and_its_folder_stays() {
        let dir = temp("picked-folder");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let tool = fake_winetricks(&dir, None);
        let src = dir.join("My Game Files");
        std::fs::create_dir_all(src.join("data")).unwrap();
        std::fs::write(src.join("FeedingFrenzy.exe"), "MZ").unwrap();
        std::fs::write(src.join("a.dll"), "d").unwrap();
        std::fs::write(src.join("data/x.pak"), "x").unwrap();
        let entries = dir.join("roms/pc");
        let done = install_game(
            &paths,
            &src.join("FeedingFrenzy.exe"),
            &fake_profile("Feeding Frenzy"),
            &entries,
            &|_| {},
        )
        .unwrap();
        assert!(
            src.join("FeedingFrenzy.exe").is_file(),
            "the picked folder stays"
        );
        let root = game_root(&paths, &entries.join("Feeding Frenzy.pcgame"));
        assert!(root
            .join("prefix/drive_c/Program Files (x86)/Feeding Frenzy/data/x.pak")
            .is_file());
        assert!(winetricks_calls(&tool).contains("corefonts"));
        assert!(!done.runtimes_failed);
        let ready = Ready::read(&root.join("ready")).unwrap();
        assert!(!ready.marks.contains(&"nobase".to_string()));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn another_disk_for_the_move_is_cannot_move_nothing_is_copied_and_the_staging_goes() {
        let dir = temp("arc-other-disk");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let tool = fake_winetricks(&dir, None);
        let job = blazblue(&dir);
        let entries = dir.join("roms/pc");
        // the staging is on device 1, the game's folder (the prefix) on device 2
        let vols = Devices(vec![
            (paths.native_dir().join("pc/blazblue-centralfiction"), 2),
            (job.staging.root().to_path_buf(), 1),
        ]);
        let err = install_from_job(
            &paths,
            &job,
            "BlazBlue Centralfiction/BBCF.exe",
            &fake_profile("BlazBlue Centralfiction"),
            &entries,
            &vols,
            &|_| {},
        )
        .unwrap_err();
        assert!(
            err.to_string() == ArchiveIssue::CannotMove.to_string(),
            "{err}"
        );
        // no copy was made, no game was made, the staging is gone
        let root = game_root(&paths, &entries.join("BlazBlue Centralfiction.pcgame"));
        assert!(!root.exists());
        assert!(!entries.join("BlazBlue Centralfiction.pcgame").exists());
        assert!(!job.staging.root().exists());
        assert!(winetricks_calls(&tool).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    // WIZ-ARCHIVE 4b, A2: through the adapter, as the app does it
    #[cfg(unix)]
    #[test]
    fn the_program_picked_in_the_question_of_an_archive_plays_first() {
        use vuretro_core::pcprofile::ArchiveOutcome;
        use vuretro_core::ports::NativeInstaller;
        let dir = temp("arc-question");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        fake_winetricks(&dir, None);
        let file = dir.join("Pack.zip");
        crate::archive::fixtures::zip_with(
            &file,
            &[
                ("Read Me.txt", "note"),
                ("A/alpha.exe", "MZ the bigger one"),
                ("A/x.dat", "x"),
                ("A/y.dat", "y"),
                ("B/beta.exe", "MZ"),
                ("B/x.dat", "x"),
                ("B/y.dat", "y"),
            ],
        );
        let app = super::super::native_installer::RoadRashInstaller::new(paths.clone());
        let never = std::sync::atomic::AtomicBool::new(false);
        let outcome = app
            .unpack_pc_archive(&file, "Pack", &never, &|_| {})
            .unwrap();
        let ArchiveOutcome::Ask { job, choices } = outcome else {
            panic!("{outcome:?}")
        };
        assert_eq!(choices[1].rel, "B/beta.exe");
        assert!(!choices[1].preselected);
        let staging = paths.native_dir().join("pc").join(format!(".arc-{job}"));
        assert!(staging.is_dir());
        app.resolve_pc_archive(&job, "B/beta.exe").unwrap();
        let entries = dir.join("roms/pc");
        let done = app
            .install_pc_archive(&job, "B/beta.exe", &fake_profile("Pack"), &entries, &|_| {})
            .unwrap();
        assert_eq!(done.program, r"C:\Program Files (x86)\Pack\B\beta.exe");
        // the whole game came along, without the note
        let root = game_root(&paths, &entries.join("Pack.pcgame"));
        let placed = root.join("prefix/drive_c/Program Files (x86)/Pack");
        assert!(placed.join("A/alpha.exe").is_file());
        assert!(!placed.join("Read Me.txt").exists());
        assert!(!staging.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_installer_from_an_archive_is_run_from_the_staged_file_and_the_staging_goes() {
        let dir = temp("arc-installer");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let tool = fake_winetricks(&dir, None);
        let job = staged(
            &dir,
            &[
                (
                    "setup.exe",
                    "MZ... This installation was built with Inno Setup.",
                ),
                ("data1.cab", "c"),
            ],
            Found::Installer {
                rel: "setup.exe".into(),
            },
            "My Game",
        );
        let entries = dir.join("roms/pc");
        // the profile may leave the name to the app: it is the one the job was made with
        let profile = PcProfile {
            engine: Some("fake".into()),
            window: Some("desktop".into()),
            ..PcProfile::default()
        };
        let done = install_from_job(
            &paths,
            &job,
            "setup.exe",
            &profile,
            &entries,
            &Devices(vec![]),
            &|_| {},
        )
        .unwrap();
        assert!(entries.join("My Game.pcgame").is_file());
        assert_eq!(done.program, r"C:\Program Files\My Game\mygame.exe");
        let root = game_root(&paths, &entries.join("My Game.pcgame"));
        let calls = std::fs::read_to_string(root.join("calls.log")).unwrap();
        assert!(calls.contains(r"I:\setup.exe /VERYSILENT"), "{calls}");
        assert!(
            !job.staging.root().exists(),
            "the staging is removed at the end"
        );
        // an installer brings its own runtimes
        assert!(winetricks_calls(&tool).is_empty());
        assert!(!done.runtimes_failed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_command_that_keeps_making_progress_is_not_ended_by_the_stall_limit() {
        let dir = temp("progress-ok");
        let work = dir.join("f");
        let mut cmd = Command::new("sh");
        cmd.arg("-c")
            .arg("for i in 1 2 3 4 5 6 7 8; do echo xxxx >> \"$0\"; sleep 0.3; done")
            .arg(&work);
        let watch = || std::fs::metadata(&work).map(|m| m.len()).unwrap_or(0);
        let r = run_bounded_watching(
            &mut cmd,
            std::time::Duration::from_millis(900),
            std::time::Duration::from_secs(30),
            &dir.join("out.log"),
            &watch,
        );
        assert!(r.is_ok(), "{r:?}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_command_that_makes_no_progress_is_ended_by_the_stall_limit() {
        let dir = temp("progress-stall");
        let mut cmd = Command::new("sleep");
        cmd.arg("30");
        let t = std::time::Instant::now();
        let r = run_bounded_watching(
            &mut cmd,
            std::time::Duration::from_millis(600),
            std::time::Duration::from_secs(30),
            &dir.join("out.log"),
            &|| 0,
        );
        let err = r.unwrap_err();
        assert!(err.contains("no progress"), "{err}");
        assert!(t.elapsed() < std::time::Duration::from_secs(10));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_command_that_never_ends_is_ended_by_the_hard_limit_even_with_progress() {
        let dir = temp("progress-hard");
        let counter = std::cell::Cell::new(0u64);
        let watch = || {
            counter.set(counter.get() + 1);
            counter.get()
        };
        let mut cmd = Command::new("sleep");
        cmd.arg("30");
        let r = run_bounded_watching(
            &mut cmd,
            std::time::Duration::from_secs(20),
            std::time::Duration::from_millis(600),
            &dir.join("out.log"),
            &watch,
        );
        assert!(r.unwrap_err().contains("took more than"), "hard limit");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn wine_debug_channels_come_from_the_variable_or_the_default() {
        assert_eq!(wine_debug_from(None, "err+all"), "err+all");
        assert_eq!(wine_debug_from(Some(""), "err+all"), "err+all");
        assert_eq!(wine_debug_from(Some("a b"), "-all"), "-all");
        assert_eq!(
            wine_debug_from(Some("err+all,+loaddll,+module"), "err+all"),
            "err+all,+loaddll,+module"
        );
    }

    #[test]
    fn a_crash_line_in_the_wine_log_is_found() {
        let log = "0024:fixme:x:y z\n014c:err:virtual:virtual_setup_exception stack overflow 512 bytes addr 0x0\n";
        assert!(crash_line(log).unwrap().contains("virtual_setup_exception"));
        assert!(crash_line("wine: Unhandled page fault on read access").is_some());
        assert!(crash_line("0024:err:ole:something minor\n").is_none());
        assert!(crash_line("").is_none());
    }

    #[test]
    fn the_end_of_an_installer_window_says_when_it_crashed() {
        let crashed = installer_window_end("exit status: 0", "014c:err:seh:foo stack overflow\n");
        assert!(
            crashed.contains("crashed") && crashed.contains("stack overflow"),
            "{crashed}"
        );
        let fine = installer_window_end("exit status: 0", "0024:fixme:x\n");
        assert!(
            fine.contains("closed") && !fine.contains("crashed"),
            "{fine}"
        );
    }

    /// A fake engine for the template step: `wineboot` leaves its registry pending, and only a
    /// `wineserver` that was given `NEEDS_LIB` (as the engine's env) can save it, as the server of
    /// Sikarugir needs `DYLD_FALLBACK_LIBRARY_PATH` to start.
    #[cfg(unix)]
    fn picky_engine(dir: &Path, saves_late: bool) -> (Paths, WineEnv) {
        use std::os::unix::fs::PermissionsExt;
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let bin = dir.join("engine/bin");
        std::fs::create_dir_all(&bin).unwrap();
        let wine = bin.join("wine");
        std::fs::write(
            &wine,
            "#!/bin/sh\necho 'wine: starting' >&2\ntouch \"$WINEPREFIX/.pending\"\nexit 0\n",
        )
        .unwrap();
        let late = if saves_late { "sleep 1\n" } else { "" };
        let server = bin.join("wineserver");
        std::fs::write(
            &server,
            format!(
                "#!/bin/sh\n[ -n \"$NEEDS_LIB\" ] || {{ echo 'dyld: Library not loaded' >&2; exit 1; }}\n\
                 echo \"$*\" >> \"$(dirname \"$0\")/server.log\"\n\
                 if [ \"$1\" = -w ]; then {late}for f in system user userdef; do touch \"$WINEPREFIX/$f.reg\"; done; fi\nexit 0\n"
            ),
        )
        .unwrap();
        for f in [&wine, &server] {
            std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let env = WineEnv {
            wine,
            prefix: dir.join("data/native/pc/g/prefix"),
            extra: vec![("NEEDS_LIB".into(), "1".into())],
        };
        (paths, env)
    }

    // the standalone `wineserver -k/-w` must get the engine's own environment, or an engine that
    // brings its libraries (Sikarugir) cannot start it and its registry is never saved
    #[cfg(unix)]
    #[test]
    fn the_template_step_stops_the_server_with_the_engines_environment() {
        let dir = temp("template-env");
        let (paths, env) = picky_engine(&dir, false);
        make_prefix(&paths, &env, &|_| {}).unwrap();
        assert!(env.prefix.join("system.reg").is_file());
        let calls = std::fs::read_to_string(dir.join("engine/bin/server.log")).unwrap();
        assert!(calls.contains("-k") && calls.contains("-w"), "{calls}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    // a registry that lands a moment after the server was stopped is waited for, not failed on
    #[cfg(unix)]
    #[test]
    fn a_registry_written_a_moment_late_is_waited_for() {
        let dir = temp("template-late");
        let (paths, env) = picky_engine(&dir, true);
        // the wait of `-w` is not the one that writes: write after it returned
        let server = dir.join("engine/bin/wineserver");
        let text = std::fs::read_to_string(&server).unwrap().replace(
            "if [ \"$1\" = -w ]; then sleep 1\nfor f in system user userdef; do touch \"$WINEPREFIX/$f.reg\"; done; fi",
            "if [ \"$1\" = -w ]; then ( sleep 1; for f in system user userdef; do touch \"$WINEPREFIX/$f.reg\"; done ) >/dev/null 2>&1 </dev/null & fi",
        );
        std::fs::write(&server, text).unwrap();
        make_prefix(&paths, &env, &|_| {}).unwrap();
        assert!(env.prefix.join("system.reg").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    // the real Wine output of a failed template step is in the saved install log
    #[test]
    fn the_log_of_a_failed_install_has_the_output_of_the_template_step() {
        let dir = temp("fail-log-template");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let root = dir.join("data/native/pc/abc");
        std::fs::create_dir_all(&root).unwrap();
        let templates = paths.native_dir().join("templates");
        std::fs::create_dir_all(&templates).unwrap();
        std::fs::write(
            templates.join("wine-command.log"),
            "wineserver: could not save registry branch to system.reg\n",
        )
        .unwrap();
        let kept = save_failure_log(
            &paths,
            "abc",
            "G",
            &root,
            &[],
            "Wine did not make a Windows",
        )
        .unwrap();
        let text = std::fs::read_to_string(kept).unwrap();
        assert!(text.contains("could not save registry branch"), "{text}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_log_of_a_failed_install_is_kept_before_the_game_folder_goes() {
        let dir = temp("fail-log");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let root = dir.join("data/native/pc/abc");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("wine-command.log"), "wine said: boom\n").unwrap();
        std::fs::write(root.join("wine-installer.log"), "err:unarc.dll missing\n").unwrap();
        let lines = vec!["Unpacking".to_string(), "Still installing".to_string()];
        let kept = save_failure_log(&paths, "abc", "My Game", &root, &lines, "it broke").unwrap();
        assert!(kept.starts_with(paths.logs_dir()));
        let name = kept.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            name.starts_with("install-abc-") && name.ends_with(".log"),
            "{name}"
        );
        let text = std::fs::read_to_string(&kept).unwrap();
        for needle in [
            "My Game",
            "it broke",
            "Still installing",
            "wine said: boom",
            "unarc.dll missing",
        ] {
            assert!(text.contains(needle), "{needle} missing in {text}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_install_keeps_its_log_and_tells_where_without_changing_the_error() {
        let dir = temp("arc-installer-fail-log");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let wine = installing_wine(&paths, 0);
        let script = std::fs::read_to_string(&wine)
            .unwrap()
            .replace(
                "mkdir -p \"$WINEPREFIX/drive_c/Program Files/My Game\"",
                "true",
            )
            .replace("printf 'MZ' >", "true #");
        std::fs::write(&wine, script).unwrap();
        fake_winetricks(&dir, None);
        let job = staged(
            &dir,
            &[("setup.exe", "MZ unknown installer")],
            Found::Installer {
                rel: "setup.exe".into(),
            },
            "Empty",
        );
        let entries = dir.join("roms/pc");
        let said = std::cell::RefCell::new(Vec::<String>::new());
        let err = install_from_job(
            &paths,
            &job,
            "setup.exe",
            &fake_profile("Empty"),
            &entries,
            &Devices(vec![]),
            &|m| said.borrow_mut().push(m.to_string()),
        )
        .unwrap_err()
        .to_string();
        assert!(!err.contains("install-"), "{err}");
        assert!(said
            .borrow()
            .iter()
            .any(|m| m.contains("The log of this failure is in")));
        let logs: Vec<_> = std::fs::read_dir(paths.logs_dir())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("install-"))
            .collect();
        assert_eq!(logs.len(), 1);
        let text = std::fs::read_to_string(logs[0].path()).unwrap();
        assert!(text.contains("did not leave any program"), "{text}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_installer_that_fails_takes_the_staging_and_the_game_with_it() {
        let dir = temp("arc-installer-fail");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let wine = installing_wine(&paths, 0);
        let script = std::fs::read_to_string(&wine)
            .unwrap()
            .replace(
                "mkdir -p \"$WINEPREFIX/drive_c/Program Files/My Game\"",
                "true",
            )
            .replace("printf 'MZ' >", "true #");
        std::fs::write(&wine, script).unwrap();
        fake_winetricks(&dir, None);
        let job = staged(
            &dir,
            &[("setup.exe", "MZ unknown installer")],
            Found::Installer {
                rel: "setup.exe".into(),
            },
            "Empty",
        );
        let entries = dir.join("roms/pc");
        let err = install_from_job(
            &paths,
            &job,
            "setup.exe",
            &fake_profile("Empty"),
            &entries,
            &Devices(vec![]),
            &|_| {},
        )
        .unwrap_err();
        assert!(
            err.to_string().contains("did not leave any program"),
            "{err}"
        );
        assert!(!job.staging.root().exists());
        assert!(!entries.join("Empty.pcgame").exists());
        assert!(!game_root(&paths, &entries.join("Empty.pcgame")).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The words of REQ-WIZA-70 and REQ-WIZA-71, as the spec gives them.
    const SAYS_NO_PROGRAM: &str = "No game program (.exe) was found in this folder, so there is nothing to add. Choose the folder that holds the game's own .exe, or the game's installer.";
    const SAYS_COPIED_WITHOUT_PROGRAM: &str =
        "The folder was copied, but no game program was found in it. Nothing was added.";

    /// Everything under a folder, by its path in it (links are named, not followed).
    fn listing(dir: &Path) -> Vec<String> {
        let mut all: Vec<String> = walkdir::WalkDir::new(dir)
            .into_iter()
            .flatten()
            .map(|e| {
                let rel = e.path().strip_prefix(dir).unwrap();
                rel.to_string_lossy().into_owned()
            })
            .collect();
        all.sort();
        all
    }

    fn write_files(dir: &Path, files: &[&str]) {
        for f in files {
            let file = dir.join(f);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "MZ").unwrap();
        }
    }

    /// What the wizard sends when the person says "a game that is installed already".
    fn installed_already(name: &str) -> PcProfile {
        PcProfile {
            preinstalled: Some(true),
            ..fake_profile(name)
        }
    }

    // B1 and B2 (REQ-WIZA-70, 72)
    #[cfg(unix)]
    #[test]
    fn a_folder_without_a_game_program_is_refused_before_anything_is_made() {
        let cases: [(&str, &[&str], &str); 7] = [
            ("nothing", &["readme.txt", "data.bin", "a.dll"], "data.bin"),
            ("only-unins", &["unins000.exe"], "unins000.exe"),
            ("lone-setup", &["Setup.exe", "data.bin"], "Setup.exe"),
            (
                "engine",
                &["a.txt", "Common Files/x/tool.exe", "Installer/icon.exe"],
                "a.txt",
            ),
            ("msi", &["Game.msi", "data.cab"], "Game.msi"),
            // even beside a program, a package is never what is copied (REQ-WIZA-72)
            ("msi-beside", &["Game.MSI", "Game.exe", "a.dll"], "Game.MSI"),
            ("no-ext", &["exe", "game.exe.txt"], "exe"),
        ];
        for (case, files, chosen) in cases {
            let dir = temp(&format!("copy-refused-{case}"));
            let paths = Paths::new(dir.join("data").to_str().unwrap());
            installing_wine(&paths, 0);
            let src = dir.join("dl");
            write_files(&src, files);
            let entries = dir.join("roms/pc");
            let before = listing(&dir);
            let said = std::cell::RefCell::new(Vec::<String>::new());
            let err = install_game(
                &paths,
                &src.join(chosen),
                &installed_already("G"),
                &entries,
                &|m| said.borrow_mut().push(m.to_string()),
            )
            .unwrap_err();
            assert_eq!(err, SAYS_NO_PROGRAM, "{case}");
            // no engine was asked for, Wine did not run, nothing was made
            assert!(said.borrow().is_empty(), "{case}: {:?}", said.borrow());
            assert_eq!(listing(&dir), before, "{case}");
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_name_is_checked_before_the_folder_of_the_game() {
        let dir = temp("copy-name-first");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let src = dir.join("dl");
        write_files(&src, &["readme.txt"]);
        let entries = dir.join("roms/pc");
        write_files(&entries, &["G.pcgame"]);
        let err = install_game(
            &paths,
            &src.join("readme.txt"),
            &installed_already("G"),
            &entries,
            &|_| {},
        )
        .unwrap_err();
        assert!(err.contains("is there already"), "{err}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_with_a_game_program_at_any_depth_is_copied_and_the_original_stays() {
        let cases: [(&str, &str, &[&str], &str, &str); 4] = [
            (
                "beside",
                "dl",
                &["Game.exe", "a.dll"],
                "Game.exe",
                "Game.exe",
            ),
            ("alone", "dl", &["Game.exe"], "Game.exe", "Game.exe"),
            // the folder `Windows` of a game is not Windows' own
            (
                "deep",
                "dl",
                &["Setup.exe", "Windows/x64/Game.exe"],
                "Setup.exe",
                r"Windows\x64\Game.exe",
            ),
            // the folders above the chosen one say nothing about the game
            (
                "above",
                "Installer/Common Files/dl",
                &["Game.exe"],
                "Game.exe",
                "Game.exe",
            ),
        ];
        for (case, folder, files, chosen, program) in cases {
            let dir = temp(&format!("copy-taken-{case}"));
            let paths = Paths::new(dir.join("data").to_str().unwrap());
            installing_wine(&paths, 0);
            fake_winetricks(&dir, None);
            let src = dir.join(folder);
            write_files(&src, files);
            let before = listing(&src);
            let entries = dir.join("roms/pc");
            let done = install_game(
                &paths,
                &src.join(chosen),
                &installed_already("My Game"),
                &entries,
                &|_| {},
            )
            .unwrap_or_else(|e| panic!("{case}: {e}"));
            assert_eq!(
                done.program,
                format!(r"C:\Program Files (x86)\My Game\{program}"),
                "{case}"
            );
            assert_eq!(listing(&src), before, "{case}");
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn only_a_name_that_is_surely_a_helper_is_refused() {
        for n in [
            "unins000",
            "PhysX_9.21.0713_SystemSoftware",
            "xnafx40_redist",
            "NDP472-KB4054530-x86-x64-AllOS-ENU",
            "UE4PrereqSetup_x64",
            "Setup",
            "setup_x64",
            "Game-Setup",
            "vcredist_x86",
            "UnityCrashHandler64",
            "patch_1.02",
            "Update",
            "Win64-Updater-v2",
            "Common Files/x/Game",
            "a/Installer/Game",
            "InstallShield Installation/Game",
        ] {
            assert!(surely_no_game(Path::new(&format!("{n}.exe"))), "{n}");
        }
        for n in [
            "Dispatch",
            "Dispatch-Win64-Shipping",
            "Patchwork",
            "LunarCommander",
            "Configurator",
            "Potion Patch",
            "Ndpgame",
            "7z",
            "GameSetup",
            "Game",
            "x64",
            "Setup/Game",
        ] {
            assert!(!surely_no_game(Path::new(&format!("{n}.exe"))), "{n}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_game_whose_name_holds_a_helper_word_is_copied_and_added() {
        for game in ["Dispatch", "Patchwork", "LunarCommander", "Configurator"] {
            let dir = temp(&format!("copy-named-{game}"));
            let paths = Paths::new(dir.join("data").to_str().unwrap());
            installing_wine(&paths, 0);
            fake_winetricks(&dir, None);
            let src = dir.join("dl");
            let program = format!("{game}.exe");
            write_files(&src, &[&program, "a.dll"]);
            let entries = dir.join("roms/pc");
            let done = install_game(
                &paths,
                &src.join(&program),
                &installed_already("My Game"),
                &entries,
                &|_| {},
            )
            .unwrap_or_else(|e| panic!("{game}: {e}"));
            assert_eq!(
                done.program,
                format!(r"C:\Program Files (x86)\My Game\{program}")
            );
            assert!(entries.join("My Game.pcgame").is_file(), "{game}");
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    // a program that ranking never takes gives the words of the copy, not those of an installer
    #[cfg(unix)]
    #[test]
    fn a_copied_program_that_ranking_leaves_out_does_not_blame_an_installer() {
        let dir = temp("copy-unranked");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let src = dir.join("dl");
        write_files(&src, &["InstallShieldView.exe"]);
        let err = install_game(
            &paths,
            &src.join("InstallShieldView.exe"),
            &installed_already("G"),
            &dir.join("roms/pc"),
            &|_| {},
        )
        .map(|d| d.program)
        .unwrap_err();
        assert_eq!(err, SAYS_COPIED_WITHOUT_PROGRAM);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_read_gives_the_error_of_the_system() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp("copy-unreadable");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let src = dir.join("dl");
        write_files(&src, &["readme.txt", "locked/Game.exe"]);
        let locked = src.join("locked");
        let mode = |m| std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(m));
        // may not be listed; may be listed, but what is in it may not be looked at
        for bits in [0o000, 0o400] {
            mode(bits).unwrap();
            if std::fs::metadata(locked.join("Game.exe")).is_ok() {
                // root reads everything: there is nothing to see here
                mode(0o755).unwrap();
                break;
            }
            let install = |chosen: &str| {
                let said = std::cell::RefCell::new(Vec::<String>::new());
                let err = install_game(
                    &paths,
                    &src.join(chosen),
                    &installed_already("G"),
                    &dir.join("roms/pc"),
                    &|m| said.borrow_mut().push(m.to_string()),
                )
                .map(|d| d.program)
                .unwrap_err();
                (err, said.into_inner())
            };
            let (err, said) = install("readme.txt");
            assert!(err.contains("Permission denied"), "{bits:o}: {err}");
            assert!(said.is_empty(), "{bits:o}: {said:?}");
            // with a game program beside it the check goes on: it is the copy that stops
            write_files(&src, &["Beside.exe"]);
            let (_, said) = install("Beside.exe");
            assert!(
                said.iter().any(|m| m.contains("copying its folder")),
                "{bits:o}: {said:?}"
            );
            std::fs::remove_file(src.join("Beside.exe")).unwrap();
            mode(0o755).unwrap();
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    // the check sees what the copy takes: links to folders are followed
    #[cfg(unix)]
    #[test]
    fn a_game_program_behind_a_link_to_a_folder_is_found_and_copied() {
        use std::os::unix::fs::symlink;
        let dir = temp("copy-linked-program");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        fake_winetricks(&dir, None);
        let src = dir.join("dl");
        write_files(&src, &["readme.txt"]);
        write_files(&dir.join("other"), &["x64/Game.exe"]);
        symlink("../other", src.join("bin")).unwrap();
        let done = install_game(
            &paths,
            &src.join("readme.txt"),
            &installed_already("G"),
            &dir.join("roms/pc"),
            &|_| {},
        )
        .unwrap();
        assert_eq!(done.program, r"C:\Program Files (x86)\G\bin\x64\Game.exe");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_with_links_in_a_circle_and_no_program_is_refused() {
        use std::os::unix::fs::symlink;
        let dir = temp("copy-refused-circle");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let src = dir.join("dl");
        write_files(&src, &["readme.txt", "a/a.bin", "b/b.bin"]);
        symlink("../b", src.join("a/x")).unwrap();
        symlink("../a", src.join("b/y")).unwrap();
        symlink("..", src.join("a/up")).unwrap();
        // programs by their names only: the copy leaves these out
        symlink("Two.exe", src.join("One.exe")).unwrap();
        symlink("One.exe", src.join("Two.exe")).unwrap();
        let before = listing(&dir);
        let err = install_game(
            &paths,
            &src.join("readme.txt"),
            &installed_already("G"),
            &dir.join("roms/pc"),
            &|_| {},
        )
        .map(|d| d.program)
        .unwrap_err();
        assert_eq!(err, SAYS_NO_PROGRAM);
        assert_eq!(listing(&dir), before);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // B3 (REQ-WIZA-71)
    #[cfg(unix)]
    #[test]
    fn a_copy_that_lost_the_game_program_says_so_and_adds_nothing() {
        for (case, files) in [
            ("none", &["Game.exe", "a.dll"][..]),
            ("helper", &["Game.exe", "unins000.exe"][..]),
        ] {
            let dir = temp(&format!("copy-lost-{case}"));
            let paths = Paths::new(dir.join("data").to_str().unwrap());
            installing_wine(&paths, 0);
            fake_winetricks(&dir, None);
            let src = dir.join("dl");
            write_files(&src, files);
            let entries = dir.join("roms/pc");
            let game = src.join("Game.exe");
            // the program goes between the check and the copy
            let log = |m: &str| {
                if m.contains("copying its folder") {
                    std::fs::remove_file(&game).unwrap();
                }
            };
            let err = install_game(&paths, &game, &installed_already("G"), &entries, &log)
                .map(|d| d.program)
                .unwrap_err();
            assert_eq!(err, SAYS_COPIED_WITHOUT_PROGRAM, "{case}");
            assert_eq!(listing(&paths.native_dir().join("pc")), [""], "{case}");
            assert!(!entries.join("G.pcgame").exists(), "{case}");
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    // B3, the archive: its files were moved, not copied
    #[cfg(unix)]
    #[test]
    fn a_moved_game_that_lost_its_program_says_what_the_archive_holds() {
        for (case, beside, only_helpers) in
            [("none", "a.dll", false), ("helper", "unins000.exe", true)]
        {
            let dir = temp(&format!("arc-lost-{case}"));
            let paths = Paths::new(dir.join("data").to_str().unwrap());
            installing_wine(&paths, 0);
            fake_winetricks(&dir, None);
            let job = staged(
                &dir,
                &[("G/Game.exe", "MZ"), (&format!("G/{beside}"), "MZ")],
                Found::Game {
                    root_rel: "G".into(),
                    program_rel: "G/Game.exe".into(),
                    prune: vec![],
                },
                "G",
            );
            let entries = dir.join("roms/pc");
            let game = job.content().join("G/Game.exe");
            let log = |m: &str| {
                if m.contains("Moving the game's files") {
                    std::fs::remove_file(&game).unwrap();
                }
            };
            let err = install_from_job(
                &paths,
                &job,
                "G/Game.exe",
                &fake_profile("G"),
                &entries,
                &Devices(vec![]),
                &log,
            )
            .map(|d| d.program)
            .unwrap_err()
            .to_string();
            let says = vuretro_core::pcprofile::ArchiveIssue::NoGameProgram { only_helpers };
            assert_eq!(err, says.to_string(), "{case}");
            assert!(!entries.join("G.pcgame").exists(), "{case}");
            assert!(!game_root(&paths, &entries.join("G.pcgame")).exists());
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    // B4: what an installer leaves is judged as before, also when it is a helper only
    #[cfg(unix)]
    #[test]
    fn an_installer_that_leaves_only_a_helper_is_still_taken() {
        let dir = temp("installer-helper-only");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let wine = installing_wine(&paths, 0);
        let script = std::fs::read_to_string(&wine)
            .unwrap()
            .replace("My Game/mygame.exe", "My Game/config.exe");
        std::fs::write(&wine, script).unwrap();
        let src = dir.join("dl");
        write_files(&src, &["setup.exe"]);
        // a kind that is run without questions: the stand-in answers to `I:\setup.exe`
        std::fs::write(src.join("setup.exe"), "MZ Inno Setup").unwrap();
        let entries = dir.join("roms/pc");
        let profile = PcProfile {
            preinstalled: Some(false),
            ..fake_profile("G")
        };
        let done =
            install_game(&paths, &src.join("setup.exe"), &profile, &entries, &|_| {}).unwrap();
        assert!(
            done.program.starts_with(r"C:\Program Files\My Game\"),
            "{}",
            done.program
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    // B5: links in the folder that is copied
    #[cfg(unix)]
    #[test]
    fn a_copy_ends_when_links_lead_back_to_a_folder_that_is_being_copied() {
        use std::os::unix::fs::symlink;
        // (links as (where, to), files that must be there after the copy)
        type Links<'a> = &'a [(&'a str, &'a str)];
        let cases: [(&str, Links, &[&str]); 5] = [
            ("own-parent", &[("a/up", "..")], &[]),
            // the folder above the copied one, with what is beside it (the TA's ruling, 11g)
            ("above", &[("up", "..")], &[]),
            (
                "circle",
                &[("a/x", "../b"), ("b/y", "../a")],
                &["a/x/b.bin", "b/y/a.bin"],
            ),
            ("pure-circle", &[("p", "q"), ("q", "p")], &[]),
            ("itself", &[("a/me", "me")], &[]),
        ];
        for (case, links, also) in cases {
            let dir = temp(&format!("copy-loop-{case}"));
            let src = dir.join("in/game");
            write_files(&src, &["Game.exe", "a/a.bin", "b/b.bin"]);
            write_files(&dir.join("in"), &["beside.txt"]);
            for (at, to) in links {
                symlink(to, src.join(at)).unwrap();
            }
            let dest = dir.join("out");
            let said = std::cell::RefCell::new(Vec::<String>::new());
            let mut count = 0;
            copy_tree(&src, &dest, &mut count, &|m| {
                said.borrow_mut().push(m.to_string())
            })
            .unwrap_or_else(|e| panic!("{case}: {}", e.len()));
            let mut want: Vec<&str> = vec!["Game.exe", "a/a.bin", "b/b.bin"];
            want.extend(also);
            want.sort();
            let got: Vec<String> = listing(&dest)
                .into_iter()
                .filter(|f| dest.join(f).is_file())
                .collect();
            assert_eq!(got, want, "{case}");
            assert_eq!(count, want.len(), "{case}");
            // what is left out is told
            assert!(!said.borrow().is_empty(), "{case}");
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    // the app's data below the copied folder, or below a link in it: the way there is left out
    #[cfg(unix)]
    #[test]
    fn a_copy_does_not_go_into_itself() {
        use std::os::unix::fs::symlink;
        for linked in [false, true] {
            let dir = temp(&format!("copy-into-itself-{linked}"));
            let home = dir.join("home");
            write_files(&home, &["Game.exe", "data/kept.txt"]);
            let dest = home.join("data/out");
            let src = if linked {
                write_files(&dir.join("game"), &["Game.exe"]);
                symlink(&home, dir.join("game/link")).unwrap();
                dir.join("game")
            } else {
                home.clone()
            };
            let said = std::cell::RefCell::new(Vec::<String>::new());
            let mut count = 0;
            copy_tree(&src, &dest, &mut count, &|m| {
                said.borrow_mut().push(m.to_string())
            })
            .unwrap_or_else(|e| panic!("linked {linked}: {} letters", e.len()));
            let want = ["Game.exe"];
            let got: Vec<String> = listing(&dest)
                .into_iter()
                .filter(|f| dest.join(f).is_file())
                .collect();
            assert_eq!(got, want, "linked {linked}");
            assert_eq!(count, want.len(), "linked {linked}");
            assert_eq!(said.borrow().len(), 1, "{:?}", said.borrow());
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    /// The words of the Designer for a folder that holds the app's own files.
    const SAYS_OWN_FILES: &str = "This folder also holds vuretro’s own files, so it cannot be added as a game. Put the game in a folder of its own, then choose its program there.";

    // The log stops the test when an engine is asked for: that is said before anything is made, so
    // a broken rule never gets as far as a copy (the Windows of a game can have a link to `/`).
    #[cfg(unix)]
    fn refused_before_anything(paths: &Paths, file: &Path, entries: &Path) -> String {
        install_game(paths, file, &installed_already("G"), entries, &|m| {
            panic!("{}: went on: {m}", file.display())
        })
        .map(|d| d.program)
        .unwrap_err()
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_holds_the_data_of_the_app_is_refused_before_anything_is_made() {
        use std::os::unix::fs::symlink;
        let dir = temp("own-files");
        let home = dir.join("home");
        let paths = Paths::new(home.join("lib/data").to_str().unwrap());
        write_files(&home, &["Game.exe", "a.dll", "b.dll", "lib/Game.exe"]);
        write_files(&home.join("lib/data"), &["Game.exe", "native/Game.exe"]);
        write_files(&home.join("lib/data/native/pc"), &["Game.exe"]);
        symlink(&home, dir.join("link")).unwrap();
        // the games on another disk
        let far = Paths::new(dir.join("other/data").to_str().unwrap());
        write_files(&dir.join("disk"), &["Game.exe", "pc/x/keep"]);
        std::fs::create_dir_all(far.native_dir()).unwrap();
        symlink(dir.join("disk/pc"), far.native_dir().join("pc")).unwrap();
        let before = listing(&dir);
        for (paths, folder) in [
            (&paths, "home"),
            (&paths, "home/lib"),
            (&paths, "home/lib/data"),
            (&paths, "home/lib/data/native"),
            (&paths, "home/lib/data/native/pc"),
            (&paths, "link"),
            (&far, "disk"),
        ] {
            let file = dir.join(folder).join("Game.exe");
            let err = refused_before_anything(paths, &file, &dir.join("roms"));
            assert_eq!(err, SAYS_OWN_FILES, "{folder}");
        }
        // a package is told as such first
        write_files(&home, &["Game.msi"]);
        let err = refused_before_anything(&paths, &home.join("Game.msi"), &dir.join("roms"));
        assert_eq!(err, SAYS_NO_PROGRAM);
        std::fs::remove_file(home.join("Game.msi")).unwrap();
        assert_eq!(listing(&dir), before);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // the data folder is not there yet at the first start: its place counts all the same
    #[cfg(unix)]
    #[test]
    fn a_folder_above_the_data_is_refused_also_before_the_data_is_there() {
        let dir = temp("own-files-first");
        let paths = Paths::new(dir.join("home/new/data").to_str().unwrap());
        write_files(&dir.join("home"), &["Game.exe"]);
        let err = refused_before_anything(&paths, &dir.join("home/Game.exe"), &dir.join("roms"));
        assert_eq!(err, SAYS_OWN_FILES);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_program_of_another_game_in_the_data_folder_can_still_be_chosen() {
        let dir = temp("own-files-other-game");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        fake_winetricks(&dir, None);
        let other = paths
            .native_dir()
            .join("pc/abc/prefix/drive_c/Program Files (x86)/Old");
        write_files(&other, &["Old.exe", "data/a.pak"]);
        let done = install_game(
            &paths,
            &other.join("Old.exe"),
            &installed_already("New"),
            &dir.join("roms/pc"),
            &|_| {},
        )
        .unwrap();
        assert_eq!(done.program, r"C:\Program Files (x86)\New\Old.exe");
        assert!(other.join("data/a.pak").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    // `/` is tried here only, where nothing is copied
    #[cfg(unix)]
    #[test]
    fn what_a_copy_never_enters_is_all_that_is_around_it_up_to_the_root() {
        let has = |out: &[RealFolder], path: &Path| {
            let path: PathBuf = path.components().collect();
            out.iter().any(|f| f.path == path)
        };
        let dir = temp("keep-out");
        let game = dir.join("a/game");
        write_files(&game, &["Game.exe"]);
        std::fs::create_dir_all(dir.join("home")).unwrap();
        std::os::unix::fs::symlink(dir.join("home"), dir.join("link")).unwrap();
        let real = dir.canonicalize().unwrap();
        // the place of the copy is behind a link and not there yet
        let out = keep_out(&game, &dir.join("link/data/out"));
        for around in ["home/data/out", "home/data", "home", "a", ""] {
            assert!(has(&out, &real.join(around)), "{around}");
        }
        assert!(has(&out, Path::new("/")));
        assert!(!has(&out, &real.join("a/game")));
        assert!(!has(&out, &real.join("link")));
        // the copy goes below the folder itself: still not kept out, what is between is
        let out = keep_out(&dir.join("home"), &dir.join("home/data/out"));
        assert!(!has(&out, &real.join("home")));
        assert!(has(&out, &real.join("home/data")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_folder_is_the_same_by_its_path_or_by_its_number() {
        let folder = |path: &str, id| RealFolder {
            path: path.into(),
            id,
        };
        let one = folder("/a", Some((1, 7)));
        assert!(one.same(&folder("/other/a", Some((1, 7)))));
        assert!(one.same(&folder("/a", None)));
        assert!(!one.same(&folder("/b", Some((2, 7)))), "another volume");
        assert!(!one.same(&folder("/b", Some((1, 8)))));
        // two that are not there, or have no number, are not one
        assert!(!folder("/x", None).same(&folder("/y", None)));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_copy_never_enters_the_folders_around_it_by_their_other_path() {
        let dir = temp("keep-out-spelling");
        let (game, dest) = (dir.join("in/game"), dir.join("home/data/out"));
        std::fs::create_dir_all(&game).unwrap();
        std::fs::create_dir_all(&dest).unwrap();
        let real = dir.canonicalize().unwrap();
        let other = Path::new("/System/Volumes/Data").join(real.strip_prefix("/").unwrap());
        if other.is_dir() {
            let out = keep_out(&game, &dest);
            let has = |p: PathBuf| {
                let f = RealFolder::of(&p);
                out.iter().any(|o| o.same(&f))
            };
            for around in ["in", "home", "home/data", "home/data/out"] {
                assert!(has(other.join(around)), "{around}");
            }
            assert!(has("/System/Volumes/Data".into()));
            assert!(!has(other.join("in/game")));
            // the chosen folder itself by its other path, with the copy below it
            let out = keep_out(&other.join("home"), &dest);
            let home = RealFolder::of(&dir.join("home"));
            assert!(!out.iter().any(|o| o.same(&home)));
            let data = RealFolder::of(&other.join("home/data"));
            assert!(out.iter().any(|o| o.same(&data)));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    // DEF-3: macOS shows the same folder at two paths, and neither is a link. Only compared here,
    // never copied.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_folder_that_holds_the_data_is_known_by_its_other_path() {
        let dir = temp("own-files-spelling");
        let data = dir.join("home/data");
        std::fs::create_dir_all(&data).unwrap();
        let real = dir.canonicalize().unwrap();
        let other = Path::new("/System/Volumes/Data").join(real.strip_prefix("/").unwrap());
        if other.is_dir() {
            for (folder, inside) in [
                (other.join("home"), data.clone()),
                (other.join("home/data"), data.clone()),
                (dir.join("home"), other.join("home/data")),
                (other.join("home"), data.join("not/there/yet")),
                // the volume that holds everything
                (PathBuf::from("/System/Volumes/Data"), data.clone()),
                (PathBuf::from("/System/Volumes"), data.clone()),
                (PathBuf::from("/"), other.join("home/data")),
            ] {
                assert!(holds(&folder, &inside), "{folder:?} {inside:?}");
            }
            assert!(!holds(&other.join("home/data"), &dir.join("home")));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A made-up game with links around it: to the folder it is in, to one beside it that holds
    /// the app's data, and to a plain neighbour. Gives the game and the place of the copy.
    #[cfg(unix)]
    fn game_with_links_around(dir: &Path) -> (PathBuf, PathBuf) {
        use std::os::unix::fs::symlink;
        let game = dir.join("in/game");
        write_files(&game, &["readme.txt", "sub/a.bin"]);
        write_files(&dir.join("in"), &["Beside.exe"]);
        write_files(&dir.join("home"), &["Tool.exe", "lib/data/kept.txt"]);
        write_files(&dir.join("near"), &["b.bin"]);
        symlink("..", game.join("up")).unwrap();
        symlink(dir.join("home"), game.join("sub/home")).unwrap();
        symlink(dir.join("home/lib"), game.join("sub/lib")).unwrap();
        symlink(dir.join("near"), game.join("near")).unwrap();
        (game, dir.join("home/lib/data/out"))
    }

    #[cfg(unix)]
    #[test]
    fn links_to_folders_around_the_game_or_the_data_are_left_out() {
        let dir = temp("links-around");
        let (game, dest) = game_with_links_around(&dir);
        let said = std::cell::RefCell::new(Vec::<String>::new());
        let mut count = 0;
        copy_tree(&game, &dest, &mut count, &|m| {
            said.borrow_mut().push(m.to_string())
        })
        .unwrap();
        let want = ["", "near", "near/b.bin", "readme.txt", "sub", "sub/a.bin"];
        assert_eq!(listing(&dest), want);
        assert_eq!(count, 3);
        let said = said.into_inner();
        assert_eq!(said.len(), 3, "{said:?}");
        let words = "is left out: it leads to a folder around the game, or to the copy itself";
        assert!(said.iter().all(|m| m.contains(words)), "{said:?}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_disc_folder_leaves_out_the_same_links() {
        let dir = temp("links-around-disc");
        let (disc, dest) = game_with_links_around(&dir);
        assert_eq!(copy_root(&disc, "", &dest, &|_| {}).unwrap(), 3);
        let want = ["", "near", "near/b.bin", "readme.txt", "sub", "sub/a.bin"];
        assert_eq!(listing(&dest), want);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_check_does_not_look_behind_links_to_folders_around_the_game() {
        let dir = temp("links-around-check");
        let (game, _) = game_with_links_around(&dir);
        let paths = Paths::new(dir.join("home/lib/data").to_str().unwrap());
        let before = listing(&dir);
        // the only programs are beside the game and in the folder that holds the data
        let err = refused_before_anything(&paths, &game.join("readme.txt"), &dir.join("roms"));
        assert_eq!(err, SAYS_NO_PROGRAM);
        assert_eq!(listing(&dir), before);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_plain_link_in_a_copied_folder_is_followed_as_before() {
        use std::os::unix::fs::symlink;
        let dir = temp("copy-links");
        let src = dir.join("game");
        write_files(&src, &["Game.exe", "data/a.bin"]);
        write_files(&dir.join("other"), &["deep/b.bin"]);
        symlink(dir.join("other/deep/b.bin"), src.join("file.bin")).unwrap();
        symlink(dir.join("other"), src.join("folder")).unwrap();
        // a folder of the game a second time is no loop: it is there twice
        symlink("data", src.join("data2")).unwrap();
        let dest = dir.join("out");
        let said = std::cell::RefCell::new(Vec::<String>::new());
        let mut count = 0;
        copy_tree(&src, &dest, &mut count, &|m| {
            said.borrow_mut().push(m.to_string())
        })
        .unwrap();
        for f in [
            "Game.exe",
            "data/a.bin",
            "data2/a.bin",
            "file.bin",
            "folder/deep/b.bin",
        ] {
            let kind = std::fs::symlink_metadata(dest.join(f)).unwrap();
            assert!(kind.is_file(), "{f} is a file of its own");
        }
        assert_eq!(count, 5);
        assert!(said.borrow().is_empty());
        // a link to nothing is still an error
        symlink("gone.bin", src.join("dangling")).unwrap();
        assert!(copy_tree(&src, &dir.join("out2"), &mut 0, &|_| {}).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_disc_image_goes_to_the_disc_flow_with_the_staged_file_and_the_staging_goes() {
        let dir = temp("arc-disc");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        let job = staged(
            &dir,
            &[("game.iso", "not really a disc"), ("game.nfo", "n")],
            Found::Disc {
                rel: "game.iso".into(),
            },
            "Disc Game",
        );
        let entries = dir.join("roms/pc");
        let err = install_from_job(
            &paths,
            &job,
            "game.iso",
            &fake_profile("Disc Game"),
            &entries,
            &Devices(vec![]),
            &|_| {},
        )
        .unwrap_err();
        // the disc flow read the staged file (it is not a disc, so it says so) ...
        assert!(matches!(err, PcInstallError::Text(_)), "{err:?}");
        // ... and nothing is left of the job or the game
        assert!(!job.staging.root().exists());
        assert!(!entries.join("Disc Game.pcgame").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_pick_that_is_not_the_outcome_is_refused_and_never_used_as_a_path() {
        let dir = temp("arc-pick");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        installing_wine(&paths, 0);
        fake_winetricks(&dir, None);
        let job = blazblue(&dir);
        for pick in ["../../etc/passwd", "/etc/passwd", "other.exe", ""] {
            let again = staged(
                &dir,
                &[("g/g.exe", "MZ")],
                Found::Game {
                    root_rel: "g".into(),
                    program_rel: "g/g.exe".into(),
                    prune: vec![],
                },
                "G",
            );
            let err = install_from_job(
                &paths,
                &again,
                pick,
                &fake_profile("G"),
                &dir.join("roms/pc"),
                &Devices(vec![]),
                &|_| {},
            )
            .unwrap_err();
            assert!(matches!(err, PcInstallError::Text(_)), "{pick}: {err:?}");
            assert!(!again.staging.root().exists(), "{pick}: the staging goes");
        }
        job.discard();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_game_named_like_a_helper_is_preselected_as_installed_when_its_folder_shows_it() {
        let guess = |case: &str, files: &[&str], chosen: &str| {
            let dir = temp(&format!("guess-{case}"));
            write_files(&dir, files);
            let info = inspect_installer(&dir.join(chosen)).unwrap();
            std::fs::remove_dir_all(dir).unwrap();
            info.preinstalled
        };
        for n in ["Dispatch", "Patchwork", "LunarCommander", "Configurator"] {
            let exe = format!("{n}.exe");
            assert!(guess("dll", &[&exe, "a.dll", "b.pak"], &exe), "{n}");
            assert!(guess("folder", &[&exe, "data/a.pak", "b.pak"], &exe), "{n}");
            // alone, as for any other name
            assert!(!guess("alone", &[&exe], &exe), "{n}");
        }
        // nothing says that this is more than a patch with its notes
        for files in [
            &["Dispatch.exe", "notes.txt", "b.nfo"][..],
            &["Dispatch.exe", "notes.txt", "Crack/b.dll"],
        ] {
            assert!(!guess("notes", files, "Dispatch.exe"));
        }
        // the names of today: an installer, whatever is beside it
        for n in [
            "setup.exe",
            "gamesetup.exe",
            "GameUpdate.exe",
            "autoupdate.exe",
            "GamePatch.exe",
            "gamepatch.exe",
            "autopatch.exe",
            "patch_1.02.exe",
            "unins000.exe",
            "directx_redist.exe",
        ] {
            assert!(!guess("helper", &[n, "a.dll", "data/b.pak"], n), "{n}");
        }
        assert!(guess("plain", &["Game.exe", "a.txt", "b.txt"], "Game.exe"));
    }

    #[test]
    fn each_name_added_to_the_helpers_is_a_helper_on_the_installer_path_too() {
        for n in [
            "crashpad_handler.exe",
            "UnityCrashHandler64.exe",
            "vc_redist.x64.exe",
            "BEService.exe",
        ] {
            assert!(
                is_helper(Path::new(&format!("/c/Program Files/G/{n}"))),
                "{n}"
            );
        }
        assert!(!is_helper(Path::new("/c/Program Files/G/BBCF.exe")));
    }

    // --- BASE-RETRY: a failed base verb is recorded, logged and retryable (SPEC-BASE-RETRY) -----
    // The spelling of the new mark is isolated in `failed_mark` and `without_failed`: if the
    // TA's format differs, only these two change.

    /// The key of the engine that `game_env` builds (its fake Wine file).
    const KEY: &str = "0123456789ab";

    /// The mark that says a base verb was tried and failed, as the TA's design spells it.
    fn failed_mark(verb: &str) -> String {
        format!(
            "winetricks-failed:{verb}:verb:{KEY}:{}",
            env!("CARGO_PKG_VERSION")
        )
    }

    /// What the explicit retry does to the marks of a game: the record of the failures goes.
    fn without_failed(marks: &[String]) -> Vec<String> {
        marks
            .iter()
            .filter(|m| !m.starts_with("winetricks-failed:"))
            .cloned()
            .collect()
    }

    /// Whether the marks say that this base verb failed (whatever engine key and version).
    fn failed_in(marks: &[String], verb: &str) -> bool {
        marks
            .iter()
            .any(|m| parse_failed(m).is_some_and(|f| f.verb == verb))
    }

    fn done_mark(verb: &str) -> String {
        format!("winetricks:{verb}")
    }

    /// A `winetricks` that prints 30 numbered lines per call, keeps the arguments it was given in
    /// `winetricks.log` and fails for the verbs in `fail`.
    #[cfg(unix)]
    fn noisy_winetricks(dir: &Path, fail: &[&str]) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let tool = dir.join("noisy-winetricks");
        let cases: String = fail
            .iter()
            .map(|v| format!("case \"$*\" in *{v}*) exit 1;; esac\n"))
            .collect();
        std::fs::write(
            &tool,
            format!(
                "#!/bin/sh\necho \"$@\" >> \"$(dirname \"$0\")/winetricks.log\"\n\
                 i=0; while [ $i -lt 30 ]; do echo \"out-$2-$i\"; i=$((i+1)); done\n{cases}exit 0\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        FAKE_WINETRICKS.with(|f| *f.borrow_mut() = Some(Ok(tool.clone())));
        tool
    }

    /// A game's folder with the prefix where it belongs, and the environment over it.
    #[cfg(unix)]
    fn game_env(dir: &Path) -> (Paths, WineEnv, PathBuf) {
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let root = dir.join("data/native/pc/g");
        std::fs::create_dir_all(root.join("prefix")).unwrap();
        let env = WineEnv {
            wine: dir.join("wine"),
            prefix: root.join("prefix"),
            extra: vec![],
        };
        (paths, env, root)
    }

    fn calls_of(tool: &Path, verb: &str) -> usize {
        winetricks_calls(tool)
            .lines()
            .filter(|l| l.contains(verb))
            .count()
    }

    /// Every file under `root` outside the prefix and the `ready` file, with its text.
    fn game_logs(root: &Path) -> String {
        fn walk(dir: &Path, root: &Path, out: &mut String) {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let p = e.path();
                if p == root.join("prefix") || p == root.join("ready") {
                    continue;
                }
                if p.is_dir() {
                    walk(&p, root, out);
                } else if let Ok(t) = std::fs::read_to_string(&p) {
                    out.push_str(&t);
                }
            }
        }
        let mut out = String::new();
        walk(root, root, &mut out);
        out
    }

    // REQ-BASE-01 (the rule)
    #[test]
    fn a_base_verb_that_failed_is_not_pending_and_the_other_is_judged_alone() {
        let recipe = pc_recipes::by_id("generic");
        let only_vcrun_failed = vec![done_mark("corefonts"), failed_mark("vcrun2015")];
        assert!(pending_base_verbs(recipe, &only_vcrun_failed, KEY).is_empty());
        let corefonts_failed = vec![failed_mark("corefonts")];
        assert_eq!(
            pending_base_verbs(recipe, &corefonts_failed, KEY),
            ["vcrun2015"]
        );
        let vcrun_failed = vec![failed_mark("vcrun2015")];
        assert_eq!(
            pending_base_verbs(recipe, &vcrun_failed, KEY),
            ["corefonts"]
        );
    }

    // REQ-BASE-05 (guards, green before and after)
    #[test]
    fn a_ready_file_from_before_loads_and_reads_as_nothing_failed() {
        let dir = temp("base-old-ready");
        let file = dir.join("ready");
        std::fs::write(
            &file,
            "C:\\g.exe\n800x600\ndesktop\ninstalled\nwinetricks:corefonts\nwinetricks:vcrun2015\n",
        )
        .unwrap();
        let ready = Ready::read(&file).unwrap();
        let recipe = pc_recipes::by_id("generic");
        assert!(pending_base_verbs(recipe, &ready.marks, KEY).is_empty());
        assert!(ready.marks.iter().all(|m| !m.contains("failed")));
        // one that failed before this change has no record: both verbs are pending once more
        std::fs::write(
            &file,
            "C:\\g.exe\n800x600\ndesktop\ninstalled\nwinetricks:corefonts\n",
        )
        .unwrap();
        let ready = Ready::read(&file).unwrap();
        assert_eq!(pending_base_verbs(recipe, &ready.marks, KEY), ["vcrun2015"]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-05 (guard): a game that came installed has no base step, failed marks or not
    #[test]
    fn nobase_wins_over_any_failed_mark() {
        let recipe = pc_recipes::by_id("generic");
        let marks = vec!["nobase".to_string(), failed_mark("vcrun2015")];
        assert!(pending_base_verbs(recipe, &marks, KEY).is_empty());
    }

    // REQ-BASE-01: the failure is recorded, and the next start runs no winetricks for it
    #[cfg(unix)]
    #[test]
    fn a_failed_base_verb_is_recorded_and_not_run_at_the_next_start() {
        let dir = temp("base-record");
        let (paths, env, _) = game_env(&dir);
        let tool = noisy_winetricks(&dir, &["vcrun2015"]);
        let recipe = pc_recipes::by_id("generic");
        let mut marks = vec!["installed".to_string()];
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert!(marks.contains(&done_mark("corefonts")), "{marks:?}");
        assert!(failed_in(&marks, "vcrun2015"), "{marks:?}");
        assert!(!marks.contains(&done_mark("vcrun2015")), "{marks:?}");
        assert_eq!(calls_of(&tool, "vcrun2015"), 1);
        // the next start, from the marks as they were written and read back
        let file = dir.join("ready");
        Ready {
            program: "C:\\g.exe".into(),
            size: "800x600".into(),
            mode: "desktop".into(),
            marks: marks.clone(),
        }
        .write(&file)
        .unwrap();
        let mut again = Ready::read(&file).unwrap().marks;
        apply_winetricks(&paths, &env, recipe, &mut again, &|_| {}).unwrap();
        assert_eq!(
            calls_of(&tool, "vcrun2015"),
            1,
            "{}",
            winetricks_calls(&tool)
        );
        assert_eq!(calls_of(&tool, "corefonts"), 1);
        assert_eq!(again, marks);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-01: verbs are judged separately (the first failing does not hide the second)
    #[cfg(unix)]
    #[test]
    fn the_first_base_verb_failing_does_not_stop_or_hide_the_second() {
        let dir = temp("base-separate");
        let (paths, env, _) = game_env(&dir);
        let tool = noisy_winetricks(&dir, &["corefonts"]);
        let recipe = pc_recipes::by_id("generic");
        let mut marks = Vec::new();
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert!(failed_in(&marks, "corefonts"), "{marks:?}");
        assert!(marks.contains(&done_mark("vcrun2015")), "{marks:?}");
        assert!(!marks.contains(&done_mark("corefonts")));
        assert!(!failed_in(&marks, "vcrun2015"));
        assert_eq!(calls_of(&tool, "vcrun2015"), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-01 / REQ-BASE-05 (guard): success is as today, no failure mark, no second run
    #[cfg(unix)]
    #[test]
    fn when_both_base_verbs_succeed_nothing_is_recorded_as_failed_and_nothing_reruns() {
        let dir = temp("base-success");
        let (paths, env, _) = game_env(&dir);
        let tool = noisy_winetricks(&dir, &[]);
        let recipe = pc_recipes::by_id("generic");
        let mut marks = Vec::new();
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert!(marks.contains(&done_mark("corefonts")));
        assert!(marks.contains(&done_mark("vcrun2015")));
        assert!(marks.iter().all(|m| !m.contains("failed")), "{marks:?}");
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert_eq!(winetricks_calls(&tool).lines().count(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-03: a retry clears the record and runs that verb only; a second failure is
    // recorded again
    #[cfg(unix)]
    #[test]
    fn a_retry_runs_only_the_failed_verb_and_a_second_failure_is_recorded_again() {
        let dir = temp("base-retry");
        let (paths, env, _) = game_env(&dir);
        let tool = noisy_winetricks(&dir, &["vcrun2015"]);
        let recipe = pc_recipes::by_id("generic");
        let mut marks = Vec::new();
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        // without a retry nothing runs again
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert_eq!(winetricks_calls(&tool).lines().count(), 2, "no retry yet");
        // the retry fails again
        let mut marks = without_failed(&marks);
        assert!(marks.contains(&done_mark("corefonts")));
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert_eq!(calls_of(&tool, "vcrun2015"), 2);
        assert_eq!(
            calls_of(&tool, "corefonts"),
            1,
            "a verb that succeeded is not run"
        );
        assert!(failed_in(&marks, "vcrun2015"), "{marks:?}");
        // the retry that works
        let tool = noisy_winetricks(&dir, &[]);
        let mut marks = without_failed(&marks);
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert!(marks.contains(&done_mark("vcrun2015")), "{marks:?}");
        assert_eq!(calls_of(&tool, "vcrun2015"), 3);
        assert_eq!(calls_of(&tool, "corefonts"), 1);
        assert!(marks.iter().all(|m| !m.contains("failed")), "{marks:?}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-02: the full output of every verb run is kept in the game's folder, with the
    // verb; it grows with a new run; success and failure alike
    #[cfg(unix)]
    #[test]
    fn the_winetricks_output_of_each_run_is_kept_in_the_game_folder() {
        let dir = temp("base-log");
        let (paths, env, root) = game_env(&dir);
        noisy_winetricks(&dir, &["vcrun2015"]);
        let recipe = pc_recipes::by_id("generic");
        let mut marks = Vec::new();
        // the app's own log keeps no more than the last lines, as today
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        let kept = game_logs(&root);
        for verb in ["corefonts", "vcrun2015"] {
            assert!(kept.contains(verb), "{verb} missing: {kept}");
            // the first and the last of its 30 lines: all of the output, not the last few
            assert!(kept.contains(&format!("out-{verb}-0")), "{kept}");
            assert!(kept.contains(&format!("out-{verb}-29")), "{kept}");
        }
        let size = kept.len();
        let mut marks = without_failed(&marks);
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert!(game_logs(&root).len() > size, "a new run adds to the log");
        assert!(game_logs(&root).matches("out-vcrun2015-29").count() >= 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-05: a verb that the recipe itself lists still stops the setup when it fails
    #[cfg(unix)]
    #[test]
    fn a_recipe_verb_that_fails_still_ends_the_setup_with_an_error_and_no_failed_mark() {
        let dir = temp("base-recipe-verb");
        let (paths, env, _) = game_env(&dir);
        noisy_winetricks(&dir, &["dotnet40"]);
        let mut recipe = pc_recipes::by_id("generic").clone();
        recipe.winetricks = vec!["dotnet40".into()];
        let mut marks = Vec::new();
        let err = apply_winetricks(&paths, &env, &recipe, &mut marks, &|_| {}).unwrap_err();
        assert!(!err.is_empty());
        assert!(marks.iter().all(|m| !m.contains("failed")), "{marks:?}");
        assert!(!marks.contains(&done_mark("dotnet40")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    // --- BASE-RETRY, the TA's design: engine key, record, lines, log, tool, retry ---------------

    fn a_mark_of(verb: &str, key: &str, version: &str) -> String {
        format!("winetricks-failed:{verb}:verb:{key}:{version}")
    }

    #[test]
    fn a_failure_of_the_same_engine_is_not_tried_again_whatever_the_app_version() {
        let recipe = pc_recipes::by_id("generic");
        let same = vec![a_mark_of("vcrun2015", "aaaaaaaaaaaa", "0.0.1")];
        assert_eq!(
            pending_base_verbs(recipe, &same, "aaaaaaaaaaaa"),
            ["corefonts"],
            "an app update alone is no retry"
        );
        // another engine: the automatic try, once
        assert_eq!(
            pending_base_verbs(recipe, &same, "bbbbbbbbbbbb"),
            ["corefonts", "vcrun2015"]
        );
        // a success mark still wins over an old failure
        let both = vec![
            done_mark("vcrun2015"),
            a_mark_of("vcrun2015", "aaaaaaaaaaaa", "1"),
            done_mark("corefonts"),
        ];
        assert!(pending_base_verbs(recipe, &both, "zzzzzzzzzzzz").is_empty());
    }

    #[test]
    fn a_damaged_failure_mark_is_a_failure_that_never_causes_a_retry() {
        let recipe = pc_recipes::by_id("generic");
        for damaged in [
            "winetricks-failed:vcrun2015",
            "winetricks-failed:vcrun2015:verb",
            "winetricks-failed:vcrun2015:verb:abc",
            "winetricks-failed:vcrun2015:mystery:aaaaaaaaaaaa:1.0",
        ] {
            let marks = vec![done_mark("corefonts"), damaged.to_string()];
            assert!(
                pending_base_verbs(recipe, &marks, "bbbbbbbbbbbb").is_empty(),
                "{damaged}"
            );
            assert!(parse_failed(damaged).unwrap().key.is_empty(), "{damaged}");
        }
        // an extra field is ignored; the line is read as it is
        let extra =
            parse_failed("winetricks-failed:vcrun2015:timeout:aaaaaaaaaaaa:1.0:more").unwrap();
        assert_eq!(extra.cause, FailCause::Timeout);
        assert_eq!(extra.key, "aaaaaaaaaaaa");
        // and a line that is not a failure mark is none
        assert!(parse_failed("winetricks:vcrun2015").is_none());
        assert!(parse_failed("winetricks-failed:").is_none());
    }

    #[test]
    fn the_engine_key_is_twelve_hex_and_changes_with_the_file() {
        let dir = temp("engine-key");
        let wine = dir.join("wine");
        std::fs::write(&wine, "a").unwrap();
        let first = engine_key(&wine);
        assert_eq!(first.len(), 12);
        assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(first, engine_key(&wine), "stable");
        assert_ne!(first, engine_key(&dir.join("other-wine")));
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(120);
        std::fs::File::options()
            .write(true)
            .open(&wine)
            .unwrap()
            .set_modified(later)
            .unwrap();
        assert_ne!(first, engine_key(&wine), "fetched again: another engine");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_failed_mark_is_the_tas_format_with_the_engine_of_the_run() {
        let dir = temp("base-format");
        let (paths, env, _) = game_env(&dir);
        noisy_winetricks(&dir, &["vcrun2015"]);
        let recipe = pc_recipes::by_id("generic");
        let mut marks = Vec::new();
        apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        let mark = marks.iter().find(|m| m.contains("failed")).unwrap();
        assert_eq!(
            *mark,
            format!(
                "winetricks-failed:vcrun2015:verb:{}:{}",
                engine_key(&env.wine),
                env!("CARGO_PKG_VERSION")
            )
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-03: another engine gives one automatic try, then it is recorded with the new key,
    // and there is no third try; a repeated failure is a change of the marks although the number
    // of marks stays
    #[cfg(unix)]
    #[test]
    fn an_engine_change_gives_one_try_and_a_repeated_failure_is_a_change() {
        let dir = temp("base-engine-change");
        let (paths, env, _) = game_env(&dir);
        let tool = noisy_winetricks(&dir, &["vcrun2015"]);
        let recipe = pc_recipes::by_id("generic");
        let mut marks = vec![
            done_mark("corefonts"),
            a_mark_of("vcrun2015", "oldoldoldold", "0.0.1"),
        ];
        let n = marks.len();
        let out = apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert_eq!(calls_of(&tool, "vcrun2015"), 1, "the automatic try");
        assert_eq!(marks.len(), n, "the number of marks did not change");
        assert!(out.changed, "but the marks did");
        assert_eq!(out.failed, [("vcrun2015".to_string(), FailCause::Verb)]);
        assert!(marks.iter().any(|m| m.contains(&engine_key(&env.wine))));
        assert!(!marks.iter().any(|m| m.contains("oldoldoldold")));
        let out = apply_winetricks(&paths, &env, recipe, &mut marks, &|_| {}).unwrap();
        assert_eq!(calls_of(&tool, "vcrun2015"), 1, "no third try");
        assert!(!out.changed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // IPC line: "again" only when an earlier failure is being run again; never on a first run
    #[cfg(unix)]
    #[test]
    fn the_again_line_is_said_once_for_an_older_failure_and_never_on_a_first_run() {
        let dir = temp("base-again-line");
        let (paths, env, _) = game_env(&dir);
        noisy_winetricks(&dir, &[]);
        let recipe = pc_recipes::by_id("generic");
        let record = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let r = record.clone();
        let log = move |l: &str| r.borrow_mut().push(l.to_string());
        // a first run, also of a game that failed before this change (no mark at all)
        let mut marks = vec!["installed".to_string()];
        apply_winetricks(&paths, &env, recipe, &mut marks, &log).unwrap();
        assert!(record.borrow().iter().any(|l| l == LINE_BASE_STEP));
        assert!(!record.borrow().iter().any(|l| l == LINE_BASE_AGAIN));
        // nothing pending: no base line at all (the page is told no base step ran)
        record.borrow_mut().clear();
        apply_winetricks(&paths, &env, recipe, &mut marks, &log).unwrap();
        assert!(record.borrow().is_empty(), "{:?}", record.borrow());
        // an earlier try of another engine: once
        let mut marks = vec![
            done_mark("corefonts"),
            a_mark_of("vcrun2015", "oldoldoldold", "1"),
        ];
        apply_winetricks(&paths, &env, recipe, &mut marks, &log).unwrap();
        let again = record
            .borrow()
            .iter()
            .filter(|l| *l == LINE_BASE_AGAIN)
            .count();
        assert_eq!(again, 1);
        let at = |t: &str| record.borrow().iter().position(|l| l == t).unwrap();
        assert!(at(LINE_BASE_AGAIN) < at("Installing vcrun2015 (winetricks)"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-02: the log is in the game's folder, capped, and shows no home folder
    #[cfg(unix)]
    #[test]
    fn the_log_has_header_output_and_footer_and_each_run_appends() {
        let dir = temp("base-log-shape");
        let (paths, env, root) = game_env(&dir);
        noisy_winetricks(&dir, &["vcrun2015"]);
        let recipe = pc_recipes::by_id("generic");
        apply_winetricks(&paths, &env, recipe, &mut Vec::new(), &|_| {}).unwrap();
        let text = std::fs::read_to_string(root.join("winetricks.out")).unwrap();
        assert_eq!(text.matches("=== 20").count(), 2, "{text}");
        assert!(text.contains("engine "), "{text}");
        assert!(text.contains("=== ended: ok ==="), "{text}");
        assert!(text.contains("=== ended: failed (exit 1) ==="), "{text}");
        assert!(
            !root.join("winetricks.run").exists(),
            "no temporary file is left"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(root.join("winetricks.out"))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// DEF-038: all that `winetricks` starts has its output file, and so the lock of it, until the
    /// last of them ends.
    #[cfg(unix)]
    #[test]
    fn winetricks_that_outlives_the_app_holds_its_output_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp("base-outlives");
        let (paths, env, root) = game_env(&dir);
        let tool = dir.join("starting-winetricks");
        // each wait ends by itself after half a minute
        std::fs::write(
            &tool,
            "#!/bin/sh\nd=$(dirname \"$0\")\n\
             wait_for() { i=0; while [ ! -e \"$d/$1\" ] && [ $i -lt 300 ]; do sleep 0.1; i=$((i+1)); done; }\n\
             wait_for stop &\necho started\nwait_for go\n",
        )
        .unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let run = root.join(WINETRICKS_RUN);
        // left by an earlier crash
        std::fs::write(&run, "old").unwrap();
        let seen = std::cell::RefCell::new(None);
        let log = |line: &str| {
            if line == "started" {
                let held = install_mark::may_be_held(&run);
                *seen.borrow_mut() = Some((held, std::fs::File::open(&run).unwrap()));
                std::fs::write(dir.join("go"), "").unwrap();
            }
        };
        let limit = std::time::Duration::from_secs(60);
        let end = run_winetricks(&paths, &env, &tool, &["corefonts"], limit, "k", &log);
        assert!(matches!(end, RunEnd::Ok));
        let (held, file) = seen.borrow_mut().take().expect("it said that it started");
        // the script ended, and the app has closed the file: what it started still holds it
        let outlived = file.try_lock().is_err();
        std::fs::write(dir.join("stop"), "").unwrap();
        assert!(held, "held while the script runs");
        assert!(outlived, "held by what outlives the script");
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while file.try_lock().is_err() {
            assert!(std::time::Instant::now() < until, "free after the last one");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(!run.exists(), "the app took the file away");
        assert!(!install_mark::may_be_held(&run));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_log_never_passes_its_cap_and_drops_whole_old_runs_first() {
        let dir = temp("base-log-cap");
        let file = dir.join("winetricks.out");
        let big = "x".repeat(100 << 10);
        for i in 0..6 {
            append_run_log(
                &file,
                &format!("2026-01-0{i}T00:00:00Z v engine k app a"),
                &format!("{big}run{i}\n"),
                "ok",
            );
            assert!(std::fs::metadata(&file).unwrap().len() as usize <= LOG_CAP);
        }
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("run5"), "the newest is always there");
        assert!(!text.contains("run0"), "the oldest went first");
        // whole runs: it starts with a header and every header has its footer
        assert!(text.starts_with("=== 2026"));
        assert_eq!(
            text.lines().filter(|l| is_run_header(l)).count(),
            text.matches("=== ended:").count()
        );
        // a run over its own cap keeps its start and its end
        let huge = format!("FIRST\n{}\nLAST\n", "y".repeat(400 << 10));
        let one = dir.join("one.out");
        append_run_log(&one, "2026-02-01T00:00:00Z v engine k app a", &huge, "ok");
        let text = std::fs::read_to_string(&one).unwrap();
        assert!(text.contains("FIRST") && text.contains("LAST"));
        assert!(text.contains("bytes left out"));
        assert!(text.len() < LOG_CAP);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_home_and_data_folders_are_not_in_the_log_nor_in_the_lines() {
        let dir = temp("base-redact");
        let (paths, env, root) = game_env(&dir);
        let tool = dir.join("chatty-winetricks");
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::write(
                &tool,
                format!(
                    "#!/bin/sh\necho \"cache $HOME/Library/Caches/winetricks\"\necho \"in {}/native/wine\"\nexit 0\n",
                    dir.join("data").display()
                ),
            )
            .unwrap();
            std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        FAKE_WINETRICKS.with(|f| *f.borrow_mut() = Some(Ok(tool)));
        let record = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let r = record.clone();
        let log = move |l: &str| r.borrow_mut().push(l.to_string());
        apply_winetricks(
            &paths,
            &env,
            pc_recipes::by_id("generic"),
            &mut Vec::new(),
            &log,
        )
        .unwrap();
        let text = std::fs::read_to_string(root.join("winetricks.out")).unwrap();
        let home = std::env::var("HOME").unwrap();
        assert!(!text.contains(&home), "{text}");
        assert!(text.contains("~/Library/Caches/winetricks"), "{text}");
        assert!(text.contains("in <data>/native/wine"), "{text}");
        assert!(record.borrow().iter().all(|l| !l.contains(&home)));
        assert!(record.borrow().iter().any(|l| l.contains("~/Library")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A `winetricks` that keeps what the child sees, and a `wineserver` that keeps its prefix.
    #[cfg(unix)]
    fn spying_tools(dir: &Path, sleep: Option<u32>) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let tool = dir.join("spy-winetricks");
        let nap = sleep.map(|s| format!("sleep {s}\n")).unwrap_or_default();
        std::fs::write(
            &tool,
            format!(
                "#!/bin/sh\necho \"$@\" >> \"$(dirname \"$0\")/winetricks.log\"\n\
                 echo \"$PATH\" > \"$(dirname \"$0\")/seen-path\"\n\
                 echo \"$W_CACHE\" > \"$(dirname \"$0\")/seen-cache\"\n{nap}exit 0\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let server = dir.join("wineserver");
        std::fs::write(
            &server,
            "#!/bin/sh\necho \"$WINEPREFIX $*\" >> \"$(dirname \"$0\")/server.log\"\nexit 0\n",
        )
        .unwrap();
        std::fs::set_permissions(&server, std::fs::Permissions::from_mode(0o755)).unwrap();
        FAKE_WINETRICKS.with(|f| *f.borrow_mut() = Some(Ok(tool.clone())));
        tool
    }

    // REQ-BASE-10: the pinned tools folder is first on the PATH of winetricks, then Wine's own,
    // then the computer's; the cache is the app's
    #[cfg(unix)]
    #[test]
    fn the_tools_folder_is_first_on_the_path_and_the_cache_is_the_apps() {
        let dir = temp("base-path");
        let (paths, env, _) = game_env(&dir);
        spying_tools(&dir, None);
        apply_winetricks(
            &paths,
            &env,
            pc_recipes::by_id("generic"),
            &mut Vec::new(),
            &|_| {},
        )
        .unwrap();
        let path = std::fs::read_to_string(dir.join("seen-path")).unwrap();
        let dirs: Vec<PathBuf> = std::env::split_paths(path.trim()).collect();
        assert_eq!(dirs[0], crate::adapters::cabextract::tools_bin(&paths));
        assert_eq!(dirs[1], dir, "Wine's own folder (the fake wine is in it)");
        assert!(dirs.len() > 2, "then the computer's: {path}");
        let cache = std::fs::read_to_string(dir.join("seen-cache")).unwrap();
        assert_eq!(
            Path::new(cache.trim()),
            paths.native_dir().join("wine").join("winetricks-cache")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    // a verb that runs over its limit is ended, the server of that prefix is stopped, cause timeout
    #[cfg(unix)]
    #[test]
    fn a_verb_over_its_limit_is_ended_and_recorded_as_a_timeout() {
        let dir = temp("base-timeout");
        let (paths, env, root) = game_env(&dir);
        let tool = spying_tools(&dir, Some(30));
        let started = std::time::Instant::now();
        let mut marks = Vec::new();
        let out = apply_winetricks_within(
            std::time::Duration::from_secs(1),
            &paths,
            &env,
            pc_recipes::by_id("generic"),
            &mut marks,
            &|_| {},
        )
        .unwrap();
        assert!(
            started.elapsed().as_secs() < 20,
            "it did not wait for the sleep"
        );
        assert_eq!(out.failed.len(), 2);
        assert!(marks.iter().all(|m| m.contains(":timeout:")), "{marks:?}");
        let server = std::fs::read_to_string(dir.join("server.log")).unwrap();
        assert!(
            server.contains(&format!("{} -k", root.join("prefix").display())),
            "{server}"
        );
        assert!(std::fs::read_to_string(root.join("winetricks.out"))
            .unwrap()
            .contains("ended: timeout"));
        let _ = tool;
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-08, 09: a tool that cannot be had: the verb is not run, the cause is told apart,
    // the game goes on
    #[cfg(unix)]
    #[test]
    fn a_missing_tool_skips_the_verbs_and_records_why_and_the_game_goes_on() {
        use crate::adapters::cabextract::ToolFailure;
        for (failure, code) in [
            (ToolFailure::Download("no network".into()), "tool-download"),
            (ToolFailure::Refused("not the file".into()), "tool-refused"),
        ] {
            let dir = temp(&format!("base-tool-{code}"));
            let (paths, env, root) = game_env(&dir);
            let tool = noisy_winetricks(&dir, &[]);
            FAKE_CABEXTRACT.with(|f| *f.borrow_mut() = Some(Err(failure)));
            let record = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
            let r = record.clone();
            let log = move |l: &str| r.borrow_mut().push(l.to_string());
            let mut marks = Vec::new();
            let out =
                apply_winetricks(&paths, &env, pc_recipes::by_id("generic"), &mut marks, &log)
                    .unwrap();
            FAKE_CABEXTRACT.with(|f| *f.borrow_mut() = None);
            assert_eq!(winetricks_calls(&tool), "", "no verb was run");
            assert_eq!(out.failed.len(), 2);
            for verb in BASE_VERBS {
                assert!(
                    marks
                        .iter()
                        .any(|m| m.starts_with(&format!("winetricks-failed:{verb}:{code}:"))),
                    "{marks:?}"
                );
            }
            assert!(record
                .borrow()
                .iter()
                .any(|l| l.starts_with(LINE_BASE_SKIPPED)));
            let text = std::fs::read_to_string(root.join("winetricks.out")).unwrap();
            assert!(text.contains(&format!("not run ({code})")), "{text}");
            // the second start runs nothing either
            apply_winetricks(
                &paths,
                &env,
                pc_recipes::by_id("generic"),
                &mut marks,
                &|_| {},
            )
            .unwrap();
            assert_eq!(winetricks_calls(&tool), "");
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    // while no cabextract is pinned the step is "unsupported" and the verbs run as they did
    #[cfg(unix)]
    #[test]
    fn with_no_pinned_tool_the_verbs_run_as_before() {
        let dir = temp("base-tool-unsupported");
        let (paths, env, _) = game_env(&dir);
        let tool = noisy_winetricks(&dir, &[]);
        FAKE_CABEXTRACT.with(|f| *f.borrow_mut() = None);
        let mut marks = Vec::new();
        apply_winetricks(
            &paths,
            &env,
            pc_recipes::by_id("generic"),
            &mut marks,
            &|_| {},
        )
        .unwrap();
        assert_eq!(winetricks_calls(&tool).lines().count(), 2);
        assert!(
            !dir.join("data/native/wine/tools").exists(),
            "nothing was fetched"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A game that is set up with two failed verbs, and an engine that is only fakes.
    #[cfg(unix)]
    fn failed_game(dir: &Path, marks: &[&str]) -> (Paths, PathBuf, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let bin = paths.native_dir().join("engines/teng/bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("wine"), "").unwrap();
        let server = bin.join("wineserver");
        std::fs::write(
            &server,
            "#!/bin/sh\necho \"$WINEPREFIX $*\" >> \"$(dirname \"$0\")/server.log\"\nexit 0\n",
        )
        .unwrap();
        std::fs::set_permissions(&server, std::fs::Permissions::from_mode(0o755)).unwrap();
        let root = paths.native_dir().join("pc").join("g");
        std::fs::create_dir_all(root.join("prefix")).unwrap();
        pc_profile::write(
            &root,
            &PcProfile {
                engine: Some("teng".into()),
                ..PcProfile::default()
            },
        )
        .unwrap();
        Ready {
            program: "C:\\g.exe".into(),
            size: "800x600".into(),
            mode: "desktop".into(),
            marks: marks.iter().map(|m| m.to_string()).collect(),
        }
        .write(&root.join("ready"))
        .unwrap();
        (paths, PathBuf::from("/somewhere/g.iso"), bin)
    }

    // REQ-BASE-03: the retry stops this game's server, clears the cache of the failed verb only,
    // runs that verb only, and a second failure is recorded again
    #[cfg(unix)]
    #[test]
    fn the_retry_clears_one_verb_and_stops_only_this_games_server() {
        let dir = temp("base-retry-op");
        let bad_vcrun = a_mark_of("vcrun2015", "oldoldoldold", "1");
        let (paths, disc, bin) =
            failed_game(&dir, &["installed", &done_mark("corefonts"), &bad_vcrun]);
        let cache = winetricks_cache(&paths);
        for v in ["corefonts", "vcrun2015"] {
            std::fs::create_dir_all(cache.join(v)).unwrap();
            std::fs::write(cache.join(v).join("file"), "x").unwrap();
        }
        let tool = noisy_winetricks(&dir, &["vcrun2015"]);
        let record = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let r = record.clone();
        let log = move |l: &str| r.borrow_mut().push(l.to_string());
        assert!(retry_base(&paths, &disc, &log).unwrap());
        assert_eq!(calls_of(&tool, "vcrun2015"), 1);
        assert_eq!(
            calls_of(&tool, "corefonts"),
            0,
            "a verb that worked is not run"
        );
        assert!(!cache.join("vcrun2015").exists());
        assert!(
            cache.join("corefonts/file").exists(),
            "the other verb's cache stays"
        );
        let server = std::fs::read_to_string(bin.join("server.log")).unwrap();
        let prefix = paths.native_dir().join("pc/g/prefix");
        assert_eq!(server.trim(), format!("{} -k", prefix.display()));
        assert_eq!(
            record.borrow()[0],
            LINE_BASE_AGAIN,
            "said once, at the start"
        );
        assert_eq!(
            record
                .borrow()
                .iter()
                .filter(|l| *l == LINE_BASE_AGAIN)
                .count(),
            1
        );
        // it failed again: the mark is written again (with this engine), the log grew
        let ready = Ready::read(&paths.native_dir().join("pc/g/ready")).unwrap();
        assert!(!ready.marks.contains(&bad_vcrun));
        assert!(failed_in(&ready.marks, "vcrun2015"), "{:?}", ready.marks);
        assert!(ready.marks.contains(&done_mark("corefonts")));
        let status = base_status(&paths, &disc);
        assert_eq!(status.failed.len(), 1);
        assert_eq!(
            (
                status.failed[0].verb.as_str(),
                status.failed[0].cause.as_str()
            ),
            ("vcrun2015", "verb")
        );
        assert!(status.log);
        // the retry that works
        let tool = noisy_winetricks(&dir, &[]);
        assert!(retry_base(&paths, &disc, &|_| {}).unwrap());
        // (the tool keeps one list of calls: the failed try is the first)
        assert_eq!(calls_of(&tool, "vcrun2015"), 2);
        assert!(base_status(&paths, &disc).failed.is_empty());
        // nothing failed any more: nothing is done
        assert!(!retry_base(&paths, &disc, &|_| {}).unwrap());
        assert_eq!(calls_of(&tool, "vcrun2015"), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // a mark of a verb outside the base set is never turned into a path
    #[cfg(unix)]
    #[test]
    fn a_failed_mark_of_a_name_outside_the_base_set_is_not_retried_nor_made_a_path() {
        let dir = temp("base-retry-name");
        let evil = a_mark_of("../../outside", "oldoldoldold", "1");
        let (paths, disc, _) = failed_game(&dir, &["installed", &evil]);
        let outside = paths.native_dir().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        let tool = noisy_winetricks(&dir, &[]);
        assert!(!retry_base(&paths, &disc, &|_| {}).unwrap());
        assert!(outside.exists());
        assert_eq!(winetricks_calls(&tool), "");
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-BASE-05: an old `ready` file has nothing to retry and no status
    #[cfg(unix)]
    #[test]
    fn a_game_with_no_failure_has_nothing_to_retry() {
        let dir = temp("base-retry-none");
        let (paths, disc, _) = failed_game(
            &dir,
            &[
                "installed",
                &done_mark("corefonts"),
                &done_mark("vcrun2015"),
            ],
        );
        assert!(!retry_base(&paths, &disc, &|_| {}).unwrap());
        let status = base_status(&paths, &disc);
        assert!(status.failed.is_empty() && !status.log);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // REQ-WIZA-58 with the new rule: a base verb that failed still says the runtimes failed
    #[test]
    fn runtimes_failed_means_a_base_verb_is_not_done_whether_it_failed_or_was_not_tried() {
        let recipe = pc_recipes::by_id("generic");
        assert!(base_not_done(
            recipe,
            &[failed_mark("vcrun2015"), done_mark("corefonts")]
        ));
        assert!(base_not_done(recipe, &[]));
        assert!(!base_not_done(
            recipe,
            &[done_mark("corefonts"), done_mark("vcrun2015")]
        ));
        assert!(!base_not_done(
            recipe,
            &["nobase".to_string(), failed_mark("vcrun2015")]
        ));
    }

    #[test]
    fn the_skip_line_is_fixed_text_with_no_verb_reason_or_card_keyword() {
        assert_eq!(LINE_BASE_SKIPPED, "Skipping the Windows components");
        let l = LINE_BASE_SKIPPED.to_lowercase();
        for key in [
            "corefonts",
            "fonts",
            "runtimes",
            "vcrun",
            "winetricks",
            "renderer",
            "getting the",
            "running",
            "starting",
            "helper tool",
            "cabextract",
            "download",
        ] {
            assert!(!l.contains(key), "{key}");
        }
    }

    // the command the app runs: tools folder, then Wine's bin, then the computer's, seen by the child
    #[cfg(unix)]
    #[test]
    fn winetricks_run_command_puts_tools_then_wine_then_the_search_path() {
        let dir = temp("base-run-command");
        let (paths, env, _) = game_env(&dir);
        let tool = spying_tools(&dir, None);
        let status = winetricks_run_command(&paths, &tool, &env, &["corefonts"])
            .stdin(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
        let path = std::fs::read_to_string(dir.join("seen-path")).unwrap();
        let dirs: Vec<PathBuf> = std::env::split_paths(path.trim()).collect();
        assert_eq!(dirs[0], crate::adapters::cabextract::tools_bin(&paths));
        assert_eq!(dirs[1], dir);
        let rest: Vec<PathBuf> = std::env::split_paths(&search_path()).collect();
        assert_eq!(&dirs[2..], &rest[..], "then the search path, in its order");
        std::fs::remove_dir_all(dir).unwrap();
    }

    // a recipe verb is run although the tool is missing, and the reason is readable in the log
    #[cfg(unix)]
    #[test]
    fn a_recipe_verb_runs_without_the_tool_and_the_log_says_why() {
        use crate::adapters::cabextract::ToolFailure;
        let dir = temp("base-recipe-tool");
        let (paths, env, root) = game_env(&dir);
        let tool = noisy_winetricks(&dir, &[]);
        FAKE_CABEXTRACT
            .with(|f| *f.borrow_mut() = Some(Err(ToolFailure::Download("no network".into()))));
        let mut recipe = pc_recipes::by_id("generic").clone();
        recipe.winetricks = vec!["dotnet40".into()];
        let mut marks = vec!["nobase".to_string()];
        apply_winetricks(&paths, &env, &recipe, &mut marks, &|_| {}).unwrap();
        FAKE_CABEXTRACT.with(|f| *f.borrow_mut() = None);
        assert_eq!(calls_of(&tool, "dotnet40"), 1, "run anyway");
        let text = std::fs::read_to_string(root.join("winetricks.out")).unwrap();
        assert!(
            text.contains("cabextract") && text.contains("no network"),
            "{text}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn in_tests_the_tool_step_without_a_fake_is_unsupported_and_touches_no_network() {
        FAKE_CABEXTRACT.with(|f| *f.borrow_mut() = None);
        let dir = temp("base-no-network");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        assert_eq!(
            cabextract_step(&paths),
            Err(crate::adapters::cabextract::ToolFailure::Unsupported)
        );
        assert!(!dir.join("data").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    // DEF-BASERETRY-01: `apply_profile` says "changed" by the marks, not by their number: a failure
    // that is written again over an older one keeps the number and must still be written
    #[cfg(unix)]
    #[test]
    fn a_repeated_failure_with_the_same_number_of_marks_still_makes_ready_changed() {
        let dir = temp("base-profile-changed");
        let (paths, env, _) = game_env(&dir);
        noisy_winetricks(&dir, &["vcrun2015"]);
        // no window frame to add: nothing but the marks of the base step can make "changed" true
        let mut own = pc_recipes::by_id("generic").clone();
        own.window = "desktop".into();
        let recipe = &own;
        let mut ready = Ready {
            program: "C:\\g.exe".into(),
            size: recipe.screen.clone(),
            mode: "desktop".into(),
            marks: vec![
                done_mark("corefonts"),
                a_mark_of("vcrun2015", "oldoldoldold", "0.0.1"),
            ],
        };
        let n = ready.marks.len();
        let changed = apply_profile(
            &paths,
            &env,
            &PcProfile::default(),
            recipe,
            &dir,
            &mut ready,
            &|_| {},
        );
        assert_eq!(ready.marks.len(), n, "the same number of marks");
        assert!(ready
            .marks
            .iter()
            .any(|m| m.contains(&engine_key(&env.wine))));
        assert!(changed, "the new failure mark must be written");
        // and when nothing changes, it says so
        let again = apply_profile(
            &paths,
            &env,
            &PcProfile::default(),
            recipe,
            &dir,
            &mut ready,
            &|_| {},
        );
        assert!(!again);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
