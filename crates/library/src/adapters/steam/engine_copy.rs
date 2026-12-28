//! Steam's own copy of the Sikarugir engine (STEAM-TRAY-1, ADR-012; tech design 3): an APFS clone
//! of `native/engines/sikarugir-10.0` in `native/steam-engine/<key>/` in which only `winemac.so`
//! is the patched build. Made only while no process of the Steam prefix runs; any failure means
//! the stock engine. Never a full copy, never under `engine-copies/` (the DXMT cleanup's folder).
//!
//! Files are read through `guard` (the hashes); the patched bytes are written to a new file, so
//! the stock engine's blocks are never written.

use super::super::engines;
use super::{command, guard, remove as removal};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Instant;
use vuretro_core::paths::Paths;

/// The folder of Steam's engine copies, in `native/`.
pub const DIR: &str = "steam-engine";
/// The support override: `stock` runs Steam on the stock engine (read once by the real machine).
pub const OVERRIDE_VAR: &str = "VURETRO_STEAM_ENGINE";

/// The reason given when the copy could be made but is not there.
pub const NO_COPY: &str = "no-copy";
/// The reason of the support override: the stock engine was asked for.
pub const OVERRIDE: &str = "override";
/// The start of a copy's mark file (`.winemac-<patched SHA-256>`, empty).
const MARK: &str = ".winemac-";
/// The start of a work folder's name (`.work-<pid>`), only while a copy is being made.
const WORK: &str = ".work-";
/// `CLONE_NOFOLLOW` of `<sys/clonefile.h>` (not in the pinned `libc` crate).
const CLONE_NOFOLLOW: u32 = 0x0001;

/// How the stock tree is cloned (the real one is `clonefile`; tests inject failures).
pub type CloneFn = fn(&Path, &Path) -> std::io::Result<()>;

/// The engine Steam's prefix runs on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineChoice {
    /// Its `bin/wine`.
    pub wine: PathBuf,
    /// The patched copy (else the stock engine).
    pub patched: bool,
    /// Why the stock engine: a fixed word, at most with an errno.
    pub reason: Option<String>,
    /// The copy's build, `sikarugir-10.0, winemac <12 hex>`.
    pub build: Option<String>,
    /// How long making the copy took, when this call made it.
    pub made_ms: Option<u128>,
}

impl EngineChoice {
    /// The stock engine, for `reason`.
    pub fn stock(wine: &Path, reason: &str) -> EngineChoice {
        EngineChoice {
            wine: wine.to_path_buf(),
            patched: false,
            reason: Some(reason.to_string()),
            build: None,
            made_ms: None,
        }
    }

    fn copy(wine: PathBuf, pairing: &engines::WinemacPairing, made_ms: Option<u128>) -> Self {
        EngineChoice {
            wine,
            patched: true,
            reason: None,
            build: Some(format!(
                "{}, winemac {}",
                engines::SIKARUGIR,
                short(pairing)
            )),
            made_ms,
        }
    }

    /// The one `steam.log` line of a cold start (tech design 6): no full hash, no tool output.
    pub fn log_line(&self) -> String {
        if !self.patched {
            return format!(
                "Steam's engine: the stock engine ({})",
                self.reason.as_deref().unwrap_or("unknown")
            );
        }
        let mut line = format!(
            "Steam's engine: the patched copy ({})",
            self.build.as_deref().unwrap_or_default()
        );
        if let Some(ms) = self.made_ms {
            line.push_str(&format!(" made in {ms} ms"));
        }
        line
    }
}

/// The first 12 hex of the patched build.
fn short(pairing: &engines::WinemacPairing) -> &'static str {
    pairing
        .patched_sha256
        .get(..12)
        .unwrap_or(pairing.patched_sha256)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `<data>/native/steam-engine`.
pub fn dir(paths: &Paths) -> PathBuf {
    paths.native_dir().join(DIR)
}

/// The copy's folder name: the engine id and the first 12 hex of the patched build.
pub fn key(pairing: &engines::WinemacPairing) -> String {
    format!("{}-{}", engines::SIKARUGIR, short(pairing))
}

/// Whether the override's value asks for the stock engine.
pub fn stock_forced(value: Option<&str>) -> bool {
    value == Some("stock")
}

/// `clonefile(2)` of a whole tree, links copied as links; `ENOTSUP` where the volume cannot.
pub fn clonefile(src: &Path, dst: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let c = |p: &Path| {
        std::ffi::CString::new(p.as_os_str().as_bytes())
            .map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))
    };
    let (s, d) = (c(src)?, c(dst)?);
    // SAFETY: two valid NUL-terminated paths that live through the call
    let rc = unsafe { libc::clonefile(s.as_ptr(), d.as_ptr(), CLONE_NOFOLLOW) };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// The SHA-256 of a file, read through the guard (never a link, at most its cap).
fn sha_of(paths: &Paths, file: &Path) -> Option<(String, u64)> {
    let root = command::steam_dir(&command::prefix_of(paths));
    guard::read_bytes(file, &root).map(|b| (sha256_hex(&b), b.len() as u64))
}

/// The stock engine's folder (`engines/sikarugir-10.0`, a real folder) and `bin/wine` inside it.
fn stock_root(paths: &Paths, stock_wine: &Path) -> Option<(PathBuf, PathBuf)> {
    let root = engines::engines_dir(paths).join(engines::SIKARUGIR);
    let meta = std::fs::symlink_metadata(&root).ok()?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return None;
    }
    let real_root = root.canonicalize().ok()?;
    let real_wine = stock_wine.canonicalize().ok()?;
    if !real_wine.starts_with(&real_root) {
        return None;
    }
    let rel = match stock_wine.strip_prefix(&root) {
        Ok(rel) => rel.to_path_buf(),
        Err(_) => real_wine.strip_prefix(&real_root).ok()?.to_path_buf(),
    };
    Some((root, rel))
}

fn is_real_dir(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
}

/// The reason given when something other than a real folder is at `native/steam-engine`.
const NOT_A_FOLDER: &str = "steam-engine-not-a-folder";

/// `native/steam-engine` is a real folder or is not there yet. A link (or a file) in its place
/// is never followed: no copy is made, looked up or pruned through it (DEF-STEAMTRAY-01).
fn dir_is_own(paths: &Paths) -> bool {
    match std::fs::symlink_metadata(dir(paths)) {
        Ok(m) => m.is_dir() && !m.file_type().is_symlink(),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

/// Whether `folder` holds a copy's mark (any build).
fn has_mark(folder: &Path) -> bool {
    std::fs::read_dir(folder).is_ok_and(|r| {
        r.flatten().any(|e| {
            e.file_name().to_string_lossy().starts_with(MARK)
                && e.file_type().is_ok_and(|t| t.is_file())
        })
    })
}

/// The copy of `pairing` is there: its folder, its mark and its `wine`; with `hash`, its
/// `winemac.so` is the patched build too.
fn ready(
    paths: &Paths,
    pairing: &engines::WinemacPairing,
    rel_wine: &Path,
    hash: bool,
) -> Option<PathBuf> {
    let at = dir(paths).join(key(pairing));
    let copy_root = at.join(engines::SIKARUGIR);
    let wine = copy_root.join(rel_wine);
    let marked = std::fs::symlink_metadata(at.join(format!("{MARK}{}", pairing.patched_sha256)))
        .is_ok_and(|m| m.is_file());
    if !is_real_dir(&at) || !marked || !wine.is_file() {
        return None;
    }
    if hash {
        let (sha, len) = sha_of(paths, &copy_root.join(pairing.rel_path))?;
        if sha != pairing.patched_sha256 || len != pairing.patched_bytes {
            return None;
        }
    }
    Some(wine)
}

fn errno(e: &std::io::Error) -> i32 {
    e.raw_os_error().unwrap_or(0)
}

/// Make (or reuse) the copy and say which engine to use (tech design 3.2). Only while the Steam
/// prefix is not live (DEF-034). `prune_others`: nothing of the prefix is left, so the older
/// copies go; a process may still need the files of the one it runs from.
pub fn ensure(
    paths: &Paths,
    stock_wine: &Path,
    pairing: Option<&engines::WinemacPairing>,
    bytes: &[u8],
    clone: CloneFn,
    forced_stock: bool,
    prune_others: bool,
) -> EngineChoice {
    if forced_stock {
        prune(paths, None, prune_others);
        return EngineChoice::stock(stock_wine, OVERRIDE);
    }
    let Some(p) = pairing else {
        prune(paths, None, prune_others);
        return EngineChoice::stock(stock_wine, "no-pairing");
    };
    let Some((root, rel_wine)) = stock_root(paths, stock_wine) else {
        return EngineChoice::stock(stock_wine, "stock-not-found");
    };
    if !dir_is_own(paths) {
        ::log::info!("steam-engine: not a folder of its own: left as it is");
        return EngineChoice::stock(stock_wine, NOT_A_FOLDER);
    }
    let k = key(p);
    if let Some(wine) = ready(paths, p, &rel_wine, true) {
        prune(paths, Some(&k), prune_others);
        return EngineChoice::copy(wine, p, None);
    }
    let started = Instant::now();
    let d = dir(paths);
    let at = d.join(&k);
    // a copy that failed the check is made again
    if let Ok(m) = std::fs::symlink_metadata(&at) {
        let _ = if m.is_dir() && !m.file_type().is_symlink() {
            std::fs::remove_dir_all(&at)
        } else {
            std::fs::remove_file(&at)
        };
    }
    match sha_of(paths, &root.join(p.rel_path)) {
        Some((sha, _)) if sha == p.stock_winemac_sha256 => {}
        _ => return EngineChoice::stock(stock_wine, "stock-winemac-differs"),
    }
    let work = d.join(format!("{WORK}{}", std::process::id()));
    let fail = |reason: String| {
        let _ = std::fs::remove_dir_all(&work);
        // only when empty: nothing else of the folder is touched
        let _ = std::fs::remove_dir(&d);
        EngineChoice::stock(stock_wine, &reason)
    };
    prune(paths, Some(&k), prune_others);
    if let Err(e) = std::fs::create_dir_all(&work) {
        return fail(format!("clone-failed (errno {})", errno(&e)));
    }
    let copy_root = work.join(engines::SIKARUGIR);
    if let Err(e) = clone(&root, &copy_root) {
        return fail(format!("clone-failed (errno {})", errno(&e)));
    }
    let target = copy_root.join(p.rel_path);
    let written = std::fs::remove_file(&target).and_then(|()| {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o755)
            .open(&target)?;
        f.write_all(bytes)?;
        f.sync_all()
    });
    if let Err(e) = written {
        return fail(format!("write-failed (errno {})", errno(&e)));
    }
    match sha_of(paths, &target) {
        Some((sha, len)) if sha == p.patched_sha256 && len == p.patched_bytes => {}
        _ => return fail("patched-sha-mismatch".into()),
    }
    let mark = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(work.join(format!("{MARK}{}", p.patched_sha256)));
    if let Err(e) = mark.and_then(|_| std::fs::rename(&work, &at)) {
        return fail(format!("rename-failed (errno {})", errno(&e)));
    }
    EngineChoice::copy(
        at.join(engines::SIKARUGIR).join(rel_wine),
        p,
        Some(started.elapsed().as_millis()),
    )
}

/// Which engine, read only (processes of the prefix run; tech design 3.3): the copy when it is
/// there. Never makes, replaces or prunes anything.
pub fn look(
    paths: &Paths,
    stock_wine: &Path,
    pairing: Option<&engines::WinemacPairing>,
    forced_stock: bool,
) -> EngineChoice {
    if forced_stock {
        return EngineChoice::stock(stock_wine, OVERRIDE);
    }
    let Some(p) = pairing else {
        return EngineChoice::stock(stock_wine, "no-pairing");
    };
    let Some((_, rel_wine)) = stock_root(paths, stock_wine) else {
        return EngineChoice::stock(stock_wine, "stock-not-found");
    };
    if !dir_is_own(paths) {
        return EngineChoice::stock(stock_wine, NOT_A_FOLDER);
    }
    match ready(paths, p, &rel_wine, false) {
        Some(wine) => EngineChoice::copy(wine, p, None),
        None => EngineChoice::stock(stock_wine, NO_COPY),
    }
}

/// Delete unfinished work folders and, with `copies`, the copies other than `keep`: only real folders of
/// `steam-engine/` whose name is `.work-*` or that hold a mark. Anything else is left alone.
pub fn prune(paths: &Paths, keep: Option<&str>, copies: bool) {
    if !dir_is_own(paths) {
        ::log::info!("steam-engine: not a folder of its own: nothing pruned");
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir(paths)) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if keep == Some(name.as_str()) {
            continue;
        }
        let real_dir = e.file_type().is_ok_and(|t| t.is_dir() && !t.is_symlink());
        if real_dir && (name.starts_with(WORK) || has_mark(&e.path())) {
            if copies || name.starts_with(WORK) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        } else {
            ::log::info!("steam-engine: {name} is not one of the app's copies: left as it is");
        }
    }
}

/// Remove Steam (tech design 3.4): after the shutdown, the copies and work folders are set aside
/// (`native/.steam-del-engine-*`, swept after a crash) and deleted; the folder goes when nothing
/// else is in it. A link in its place is refused and not followed.
pub fn remove(paths: &Paths, now: u64, delete_now: bool) -> Result<(), String> {
    let native = paths.native_dir();
    let d = dir(paths);
    let meta = match std::fs::symlink_metadata(&d) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(format!("{} is not a folder of its own", d.display()));
    }
    let entries = std::fs::read_dir(&d).map_err(|e| e.to_string())?;
    let mut n = 0;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let real_dir = e.file_type().is_ok_and(|t| t.is_dir() && !t.is_symlink());
        if !(real_dir && (name.starts_with(WORK) || has_mark(&e.path()))) {
            continue;
        }
        let mut aside = native.join(format!("{}engine-{now}-{n}", removal::DELETING));
        while aside.symlink_metadata().is_ok() {
            n += 1;
            aside = native.join(format!("{}engine-{now}-{n}", removal::DELETING));
        }
        n += 1;
        std::fs::rename(e.path(), &aside).map_err(|e| e.to_string())?;
        removal::delete(aside, delete_now);
    }
    let _ = std::fs::remove_dir(&d);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::time::{Duration, Instant, SystemTime};

    const REL: &str = "wswine.bundle/lib/wine/x86_64-unix/winemac.so";
    const STOCK: &[u8] = b"stock winemac.so of the fake engine";
    const PATCHED: &[u8] = b"patched winemac.so of the fake engine, a little longer";

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "vuretro-steam-engine-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sha(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn leak(s: String) -> &'static str {
        Box::leak(s.into_boxed_str())
    }

    /// A pairing for the fake engine: its stock file and a patched build.
    fn pairing_for(stock: &[u8], patched: &[u8]) -> engines::WinemacPairing {
        engines::WinemacPairing {
            engine_sha256: leak(sha(b"fake engine archive")),
            stock_winemac_sha256: leak(sha(stock)),
            patched_sha256: leak(sha(patched)),
            patched_bytes: patched.len() as u64,
            rel_path: REL,
        }
    }

    /// A small Sikarugir-shaped engine in `native/engines/sikarugir-10.0`, with a `wine.inf` of a
    /// set mtime, its libraries and a link loop (as the real frameworks have). Its `bin/wine`.
    fn fake_engine(paths: &Paths) -> PathBuf {
        let root = engines::engines_dir(paths).join(engines::SIKARUGIR);
        let b = root.join("wswine.bundle");
        for d in [
            "bin",
            "lib/external",
            "lib/wine/x86_64-unix",
            "share/wine",
            "Frameworks",
        ] {
            std::fs::create_dir_all(b.join(d)).unwrap();
        }
        std::fs::write(b.join("bin/wine"), b"#!wine").unwrap();
        std::fs::write(b.join("bin/wineserver"), b"#!wineserver").unwrap();
        std::fs::write(b.join("lib/external/libfake.dylib"), b"lib").unwrap();
        std::fs::write(b.join("lib/wine/x86_64-unix/ntdll.so"), b"ntdll").unwrap();
        std::fs::write(root.join(REL), STOCK).unwrap();
        let inf = b.join("share/wine/wine.inf");
        std::fs::write(&inf, b"[Version]").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&inf)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000))
            .unwrap();
        std::os::unix::fs::symlink("loop-b", b.join("Frameworks/loop-a")).unwrap();
        std::os::unix::fs::symlink("loop-a", b.join("Frameworks/loop-b")).unwrap();
        std::os::unix::fs::symlink(".", b.join("Frameworks/Current")).unwrap();
        b.join("bin/wine")
    }

    /// Every entry of a tree, links not followed: (path, kind, content or link target).
    fn manifest(root: &Path) -> Vec<(String, String, Vec<u8>)> {
        let mut out = Vec::new();
        for e in walkdir::WalkDir::new(root)
            .follow_links(false)
            .sort_by_file_name()
        {
            let e = e.unwrap();
            let rel = e.path().strip_prefix(root).unwrap().display().to_string();
            let t = e.file_type();
            let (kind, data) = if t.is_symlink() {
                (
                    "link",
                    std::fs::read_link(e.path())
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                        .into_bytes(),
                )
            } else if t.is_dir() {
                ("dir", Vec::new())
            } else {
                ("file", std::fs::read(e.path()).unwrap())
            };
            out.push((rel, kind.to_string(), data));
        }
        out
    }

    fn names_in(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .map(|r| {
                r.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    }

    fn no_clone(_: &Path, _: &Path) -> std::io::Result<()> {
        panic!("no clone may be made here")
    }

    fn cannot_clone(_: &Path, _: &Path) -> std::io::Result<()> {
        Err(std::io::Error::from_raw_os_error(libc::ENOTSUP))
    }

    /// A clone after which `winemac.so` cannot be replaced (a folder in its place).
    fn clone_then_block(src: &Path, dst: &Path) -> std::io::Result<()> {
        clonefile(src, dst)?;
        std::fs::remove_file(dst.join(REL))?;
        std::fs::create_dir(dst.join(REL))?;
        std::fs::write(dst.join(REL).join("x"), b"x")
    }

    fn mtime(p: &Path) -> SystemTime {
        std::fs::metadata(p).unwrap().modified().unwrap()
    }

    // U-04
    #[test]
    fn the_copy_is_a_clone_with_only_winemac_replaced() {
        let root = temp("clone");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let stock_root = engines::engines_dir(&paths).join(engines::SIKARUGIR);
        let before = manifest(&stock_root);
        let p = pairing_for(STOCK, PATCHED);
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        assert!(c.patched, "{c:?}");
        assert_eq!(c.reason, None);
        let copy_dir = dir(&paths).join(key(&p));
        let copy_root = copy_dir.join(engines::SIKARUGIR);
        assert_eq!(c.wine, copy_root.join("wswine.bundle/bin/wine"));
        assert!(c.made_ms.is_some(), "made by this call");
        // every entry equal but `winemac.so`, which holds the patched bytes
        let stock_m: Vec<_> = before.iter().filter(|e| e.0 != REL).cloned().collect();
        let copy_m = manifest(&copy_root);
        let copy_rest: Vec<_> = copy_m.iter().filter(|e| e.0 != REL).cloned().collect();
        assert_eq!(copy_rest, stock_m);
        assert_eq!(std::fs::read(copy_root.join(REL)).unwrap(), PATCHED);
        // Wine sees the same prefix timestamp: no prefix update (risk K1)
        let inf = "wswine.bundle/share/wine/wine.inf";
        assert_eq!(mtime(&copy_root.join(inf)), mtime(&stock_root.join(inf)));
        assert!(copy_dir
            .join(format!(".winemac-{}", p.patched_sha256))
            .is_file());
        // the stock engine is untouched
        assert_eq!(manifest(&stock_root), before);
        // no work folder left
        assert_eq!(names_in(&dir(&paths)), [key(&p)]);
        let _ = std::fs::remove_dir_all(root);
    }

    // U-05
    #[test]
    fn a_ready_copy_is_used_again_without_cloning() {
        let root = temp("again");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        let first = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        let second = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            no_clone,
            false,
            true,
        );
        assert!(second.patched);
        assert_eq!(second.wine, first.wine);
        assert_eq!(second.made_ms, None, "not made again");
        // a copy whose winemac.so was changed is made again
        let copy_so = dir(&paths).join(key(&p)).join(engines::SIKARUGIR).join(REL);
        std::fs::remove_file(&copy_so).unwrap();
        std::fs::write(&copy_so, b"tampered").unwrap();
        let third = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        assert!(third.patched && third.made_ms.is_some(), "{third:?}");
        assert_eq!(std::fs::read(&copy_so).unwrap(), PATCHED);
        let _ = std::fs::remove_dir_all(root);
    }

    // U-06
    #[test]
    fn a_failure_while_making_the_copy_leaves_nothing_and_falls_back() {
        let root = temp("fail");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        // the patched file cannot be written
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clone_then_block,
            false,
            true,
        );
        assert!(!c.patched);
        assert_eq!(c.wine, stock_wine);
        assert!(
            c.reason.as_deref().unwrap().starts_with("write-failed"),
            "{c:?}"
        );
        assert!(names_in(&dir(&paths)).is_empty(), "nothing left");
        // bytes that are not the pinned build
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            b"other bytes",
            clonefile,
            false,
            true,
        );
        assert!(!c.patched);
        assert_eq!(c.reason.as_deref(), Some("patched-sha-mismatch"));
        assert!(names_in(&dir(&paths)).is_empty(), "nothing left");
        let _ = std::fs::remove_dir_all(root);
    }

    // U-07
    #[test]
    fn a_stock_engine_whose_winemac_differs_gets_no_copy() {
        let root = temp("differs");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(b"another engine's winemac.so", PATCHED);
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            no_clone,
            false,
            true,
        );
        assert!(!c.patched);
        assert_eq!(c.wine, stock_wine);
        assert_eq!(c.reason.as_deref(), Some("stock-winemac-differs"));
        assert!(names_in(&dir(&paths)).is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    // U-08
    #[test]
    fn no_full_copy_when_the_volume_cannot_clone() {
        let root = temp("noclone");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            cannot_clone,
            false,
            true,
        );
        assert!(!c.patched);
        assert_eq!(c.wine, stock_wine);
        let reason = c.reason.unwrap();
        assert!(reason.starts_with("clone-failed"), "{reason}");
        assert!(reason.contains(&libc::ENOTSUP.to_string()), "{reason}");
        assert_eq!(names_in(&paths.native_dir()), ["engines"]);
        let _ = std::fs::remove_dir_all(root);
    }

    // U-09
    #[test]
    fn stale_copies_and_work_folders_are_pruned_and_nothing_else() {
        let root = temp("prune");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let native = paths.native_dir();
        let d = dir(&paths);
        std::fs::create_dir_all(d.join("sikarugir-9.0-aaaaaaaaaaaa/sikarugir-9.0/bin")).unwrap();
        std::fs::write(
            d.join("sikarugir-9.0-aaaaaaaaaaaa")
                .join(format!(".winemac-{}", "a".repeat(64))),
            b"",
        )
        .unwrap();
        std::fs::create_dir_all(d.join(".work-12345/sikarugir-10.0")).unwrap();
        std::fs::create_dir_all(d.join("foreign")).unwrap();
        std::fs::write(d.join("foreign/keep.txt"), b"not ours").unwrap();
        // a link with a mark behind it is not followed
        let outside = root.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join(format!(".winemac-{}", "b".repeat(64))), b"").unwrap();
        std::os::unix::fs::symlink(&outside, d.join("linked")).unwrap();
        // the app's other folders
        std::fs::create_dir_all(native.join("engine-copies/x")).unwrap();
        std::fs::create_dir_all(native.join("steam")).unwrap();
        std::fs::write(native.join("steam/state.json"), b"{}").unwrap();
        let engines_before = manifest(&engines::engines_dir(&paths));
        let p = pairing_for(STOCK, PATCHED);
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        assert!(c.patched);
        assert_eq!(names_in(&d), ["foreign", "linked", key(&p).as_str()]);
        assert!(d.join("foreign/keep.txt").is_file());
        assert_eq!(names_in(&outside).len(), 1, "not followed");
        assert!(native.join("engine-copies/x").is_dir());
        assert!(native.join("steam/state.json").is_file());
        assert_eq!(manifest(&engines::engines_dir(&paths)), engines_before);
        // without a pairing the copy itself goes, and only it
        let c = ensure(&paths, &stock_wine, None, PATCHED, no_clone, false, true);
        assert_eq!(c.reason.as_deref(), Some("no-pairing"));
        assert_eq!(c.wine, stock_wine);
        assert_eq!(names_in(&d), ["foreign", "linked"]);
        let _ = std::fs::remove_dir_all(root);
    }

    // STEAM-DOCK-2 U-29: a regression pin (the general prune already does it, so not red first)
    #[test]
    fn an_r2_copy_is_pruned_after_the_swap() {
        let root = temp("r2");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let d = dir(&paths);
        let r2 = d.join("sikarugir-10.0-09d3028268fe");
        std::fs::create_dir_all(r2.join("sikarugir-10.0/wswine.bundle/bin")).unwrap();
        std::fs::write(
            r2.join(".winemac-09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404"),
            b"",
        )
        .unwrap();
        std::fs::create_dir_all(d.join("foreign")).unwrap();
        let p = pairing_for(STOCK, PATCHED);
        assert!(
            ensure(
                &paths,
                &stock_wine,
                Some(&p),
                PATCHED,
                clonefile,
                false,
                true
            )
            .patched
        );
        assert_eq!(names_in(&d), ["foreign", key(&p).as_str()]);
        let _ = std::fs::remove_dir_all(root);
    }

    // DEF-034: while something of the prefix is left, the older copy stays (it may still be in use);
    // unfinished work goes, no process runs from it
    #[test]
    fn an_older_copy_stays_until_nothing_of_the_prefix_is_left() {
        let root = temp("keep-older");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let d = dir(&paths);
        let r2 = d.join("sikarugir-10.0-09d3028268fe");
        std::fs::create_dir_all(r2.join("sikarugir-10.0/wswine.bundle/bin")).unwrap();
        std::fs::write(r2.join(format!(".winemac-{}", "0".repeat(64))), b"").unwrap();
        std::fs::create_dir_all(d.join(".work-9")).unwrap();
        let p = pairing_for(STOCK, PATCHED);
        let k = key(&p);
        let mut both = vec!["sikarugir-10.0-09d3028268fe", k.as_str()];
        both.sort();
        // made, then found ready
        for _ in 0..2 {
            let c = ensure(
                &paths,
                &stock_wine,
                Some(&p),
                PATCHED,
                clonefile,
                false,
                false,
            );
            assert!(c.patched, "{c:?}");
            assert_eq!(names_in(&d), both);
        }
        // the override and a missing pairing keep it too
        ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            no_clone,
            true,
            false,
        );
        ensure(&paths, &stock_wine, None, PATCHED, no_clone, false, false);
        assert_eq!(names_in(&d), both);
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            no_clone,
            false,
            true,
        );
        assert!(c.patched);
        assert_eq!(names_in(&d), [k.as_str()]);
        let _ = std::fs::remove_dir_all(root);
    }

    // U-10 (the module's half): a look never makes, replaces or prunes anything
    #[test]
    fn a_look_changes_nothing_and_finds_a_ready_copy() {
        let root = temp("look");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        let d = dir(&paths);
        std::fs::create_dir_all(d.join(".work-9")).unwrap();
        let c = look(&paths, &stock_wine, Some(&p), false);
        assert!(!c.patched);
        assert_eq!(c.wine, stock_wine);
        assert_eq!(names_in(&d), [".work-9"], "nothing made or pruned");
        let made = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        std::fs::create_dir_all(d.join(".work-9")).unwrap();
        let before = manifest(&d);
        let c = look(&paths, &stock_wine, Some(&p), false);
        assert!(c.patched);
        assert_eq!(c.wine, made.wine);
        assert_eq!(manifest(&d), before);
        // the override and a missing pairing give the stock engine
        assert_eq!(
            look(&paths, &stock_wine, Some(&p), true).reason.as_deref(),
            Some("override")
        );
        assert_eq!(
            look(&paths, &stock_wine, None, false).reason.as_deref(),
            Some("no-pairing")
        );
        assert_eq!(manifest(&d), before);
        let _ = std::fs::remove_dir_all(root);
    }

    // U-11
    #[test]
    fn the_dxmt_cleanup_and_storage_clean_never_touch_the_steam_copy() {
        let root = temp("dxmt");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        assert!(
            ensure(
                &paths,
                &stock_wine,
                Some(&p),
                PATCHED,
                clonefile,
                false,
                true
            )
            .patched
        );
        let before = manifest(&dir(&paths));
        std::fs::create_dir_all(engines::copies_dir(&paths).join("stale-copy")).unwrap();
        super::super::super::wine_installer::prune_engine_copies(&paths);
        assert_eq!(manifest(&dir(&paths)), before);
        std::fs::create_dir_all(engines::copies_dir(&paths).join("stale-copy")).unwrap();
        super::super::super::storage::clean(&paths, "engine-copies", None).unwrap();
        assert!(!engines::copies_dir(&paths).join("stale-copy").exists());
        assert_eq!(manifest(&dir(&paths)), before);
        let _ = std::fs::remove_dir_all(root);
    }

    // U-17 (the module's half)
    #[test]
    fn removing_takes_the_copies_and_refuses_a_link() {
        let root = temp("remove");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        assert!(
            ensure(
                &paths,
                &stock_wine,
                Some(&p),
                PATCHED,
                clonefile,
                false,
                true
            )
            .patched
        );
        std::fs::create_dir_all(dir(&paths).join(".work-3")).unwrap();
        let engines_before = manifest(&engines::engines_dir(&paths));
        remove(&paths, 42, true).unwrap();
        assert!(!dir(&paths).exists());
        assert_eq!(manifest(&engines::engines_dir(&paths)), engines_before);
        assert!(
            names_in(&paths.native_dir())
                .iter()
                .all(|n| !n.starts_with(".steam-del-")),
            "{:?}",
            names_in(&paths.native_dir())
        );
        // nothing there: nothing to do
        remove(&paths, 43, true).unwrap();
        // a foreign folder inside is left, and so is the folder holding it
        std::fs::create_dir_all(dir(&paths).join("foreign")).unwrap();
        remove(&paths, 44, true).unwrap();
        assert!(dir(&paths).join("foreign").is_dir());
        std::fs::remove_dir_all(dir(&paths)).unwrap();
        // a link in its place is refused and not followed
        let outside = root.join("outside");
        std::fs::create_dir_all(outside.join("k")).unwrap();
        std::fs::write(
            outside
                .join("k")
                .join(format!(".winemac-{}", "c".repeat(64))),
            b"",
        )
        .unwrap();
        std::os::unix::fs::symlink(&outside, dir(&paths)).unwrap();
        assert!(remove(&paths, 45, true).is_err());
        assert!(outside.join("k").is_dir());
        assert!(std::fs::symlink_metadata(dir(&paths))
            .unwrap()
            .file_type()
            .is_symlink());
        let _ = std::fs::remove_dir_all(root);
    }

    // DEF-STEAMTRAY-01 (Tester r1, E1): a link in place of `steam-engine/` is refused by making
    // the copy, by the read-only look and by the prune, the same way Remove Steam refuses it
    #[test]
    fn making_the_copy_refuses_a_link_in_place_of_the_folder() {
        let root = temp("link-dir");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        let outside = root.join("outside");
        std::fs::create_dir_all(outside.join("victim")).unwrap();
        std::fs::write(
            outside
                .join("victim")
                .join(format!(".winemac-{}", "a".repeat(64))),
            b"",
        )
        .unwrap();
        std::fs::write(outside.join("victim/data.txt"), b"keep").unwrap();
        std::fs::create_dir_all(outside.join(".work-7")).unwrap();
        std::os::unix::fs::symlink(&outside, dir(&paths)).unwrap();
        let before = manifest(&outside);
        let engines_before = manifest(&engines::engines_dir(&paths));
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        assert!(!c.patched, "{c:?}");
        assert_eq!(c.wine, stock_wine);
        assert_eq!(c.reason.as_deref(), Some("steam-engine-not-a-folder"));
        assert_eq!(manifest(&outside), before, "the link's target is untouched");
        let c = look(&paths, &stock_wine, Some(&p), false);
        assert_eq!(c.reason.as_deref(), Some("steam-engine-not-a-folder"));
        // the paths that only prune do not follow it either
        let c = ensure(&paths, &stock_wine, None, PATCHED, no_clone, false, true);
        assert_eq!(c.reason.as_deref(), Some("no-pairing"));
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, no_clone, true, true);
        assert_eq!(c.reason.as_deref(), Some("override"));
        prune(&paths, None, true);
        assert_eq!(manifest(&outside), before, "the link's target is untouched");
        assert!(std::fs::symlink_metadata(dir(&paths))
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(manifest(&engines::engines_dir(&paths)), engines_before);
        // a plain file in its place is refused too and left as it is
        std::fs::remove_file(dir(&paths)).unwrap();
        std::fs::write(dir(&paths), b"not a folder").unwrap();
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        assert_eq!(c.reason.as_deref(), Some("steam-engine-not-a-folder"));
        assert_eq!(std::fs::read(dir(&paths)).unwrap(), b"not a folder");
        let _ = std::fs::remove_dir_all(root);
    }

    // U-18
    #[test]
    fn the_support_override_forces_the_stock_engine() {
        assert!(stock_forced(Some("stock")));
        assert!(!stock_forced(Some("copy")));
        assert!(!stock_forced(Some("")));
        assert!(!stock_forced(None));
        let root = temp("override");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, no_clone, true, true);
        assert!(!c.patched);
        assert_eq!(c.wine, stock_wine);
        assert_eq!(c.reason.as_deref(), Some("override"));
        assert!(names_in(&dir(&paths)).is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    // U-19 (the copy's half): no Metal renderer comes with the copy
    #[test]
    fn the_copy_holds_no_metal_renderer() {
        let root = temp("metal");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        assert!(c.patched);
        for (rel, _, _) in manifest(&dir(&paths)) {
            let low = rel.to_lowercase();
            assert!(
                !low.contains("winemetal") && !low.contains("d3dmetal"),
                "{rel}"
            );
        }
        let _ = std::fs::remove_dir_all(root);
    }

    // U-16 (the line's half)
    #[test]
    fn the_engine_line_names_the_copy_or_the_reason_and_nothing_raw() {
        let root = temp("line");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let p = pairing_for(STOCK, PATCHED);
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            clonefile,
            false,
            true,
        );
        let short = &p.patched_sha256[..12];
        let line = c.log_line();
        assert!(
            line.starts_with(&format!(
                "Steam's engine: the patched copy (sikarugir-10.0, winemac {short})"
            )),
            "{line}"
        );
        assert!(
            line.contains(" made in ") && line.ends_with(" ms"),
            "{line}"
        );
        assert!(!line.contains(p.patched_sha256), "no full hash: {line}");
        let again = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            PATCHED,
            no_clone,
            false,
            true,
        )
        .log_line();
        assert_eq!(
            again,
            format!("Steam's engine: the patched copy (sikarugir-10.0, winemac {short})")
        );
        assert_eq!(
            EngineChoice::stock(&stock_wine, "override").log_line(),
            "Steam's engine: the stock engine (override)"
        );
        assert_eq!(key(&p), format!("sikarugir-10.0-{short}"));
        let _ = std::fs::remove_dir_all(root);
    }

    // U-22
    #[test]
    fn pc_games_never_get_the_steam_copy() {
        let root = temp("pc");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        let stock_wine = fake_engine(&paths);
        let check = |paths: &Paths| {
            let d = dir(paths);
            let found = engines::locate(paths, Some(engines::SIKARUGIR)).unwrap();
            assert!(!found.starts_with(&d), "{found:?}");
            assert_eq!(found, stock_wine);
            if let Ok(default) = engines::locate(paths, None) {
                assert!(!default.starts_with(&d));
            }
            assert_eq!(
                engines::engine_for(None, Some("dxmt")).as_deref(),
                Some(engines::SIKARUGIR)
            );
            for e in engines::list(paths) {
                assert!(!Path::new(&e.path).starts_with(&d), "{e:?}");
                assert_ne!(e.id, DIR);
            }
        };
        check(&paths);
        let p = pairing_for(STOCK, PATCHED);
        assert!(
            ensure(
                &paths,
                &stock_wine,
                Some(&p),
                PATCHED,
                clonefile,
                false,
                true
            )
            .patched
        );
        check(&paths);
        let _ = std::fs::remove_dir_all(root);
    }

    // ---- real machine (tech design 9.2): `#[ignore]`, run by exact name on a Mac with the
    // engine installed; they read the installed engine and start no Wine ----

    /// The installed Sikarugir engine (read only): `VURETRO_TEST_STEAM_ENGINE`, else the app's.
    fn installed_engine() -> PathBuf {
        std::env::var_os("VURETRO_TEST_STEAM_ENGINE")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").expect("HOME"))
                    .join("Library/Application Support/dev.vuvn.vuretro/native/engines")
                    .join(engines::SIKARUGIR)
            })
    }

    fn free_bytes(p: &Path) -> u64 {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(p.as_os_str().as_bytes()).unwrap();
        let mut s: libc::statfs = unsafe { std::mem::zeroed() };
        // SAFETY: a valid path and a zeroed struct the call fills
        assert_eq!(unsafe { libc::statfs(c.as_ptr(), &mut s) }, 0);
        s.f_bavail * u64::from(s.f_bsize)
    }

    fn tool(program: &str, args: &[&std::ffi::OsStr]) -> String {
        let out = std::process::Command::new(program)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{program}: {out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// R-01: `cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture
    /// adapters::steam::engine_copy::tests::real_steam_engine_copy_on_the_installed_engine`
    #[test]
    #[ignore]
    fn real_steam_engine_copy_on_the_installed_engine() {
        let installed = installed_engine();
        let p = engines::STEAM_WINEMAC.expect("a patched build");
        let root = temp("real-r01");
        let paths = Paths::new(root.join("data").to_str().unwrap());
        // the scratch data folder's stock engine: a clone of the installed one (read only)
        let stock_root = engines::engines_dir(&paths).join(engines::SIKARUGIR);
        std::fs::create_dir_all(stock_root.parent().unwrap()).unwrap();
        clonefile(&installed, &stock_root).unwrap();
        let stock_wine = stock_root.join("wswine.bundle/bin/wine");
        let free_before = free_bytes(&root);
        let t = Instant::now();
        let c = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            engines::PATCHED_WINEMAC,
            clonefile,
            false,
            true,
        );
        let first = t.elapsed();
        let used = free_before.saturating_sub(free_bytes(&root));
        assert!(c.patched, "{c:?}");
        let t = Instant::now();
        let again = ensure(
            &paths,
            &stock_wine,
            Some(&p),
            engines::PATCHED_WINEMAC,
            no_clone,
            false,
            true,
        );
        let second = t.elapsed();
        assert!(again.patched);
        println!("first copy {first:?}, again {second:?}, about {used} bytes of disk");
        assert!(first <= Duration::from_secs(3), "{first:?}");
        assert!(second <= Duration::from_millis(15), "{second:?}");
        assert!(used <= 10 << 20, "{used}");
        let copy_root = dir(&paths).join(key(&p)).join(engines::SIKARUGIR);
        let a = manifest(&installed);
        let b = manifest(&copy_root);
        let differ: Vec<String> = a
            .iter()
            .zip(b.iter())
            .filter(|(x, y)| x != y)
            .map(|(x, _)| x.0.clone())
            .collect();
        assert_eq!(a.len(), b.len());
        assert_eq!(differ, [p.rel_path]);
        tool(
            "/usr/bin/codesign",
            &["-v".as_ref(), copy_root.join(p.rel_path).as_os_str()],
        );
        let inf = "wswine.bundle/share/wine/wine.inf";
        assert_eq!(mtime(&copy_root.join(inf)), mtime(&installed.join(inf)));
        std::fs::remove_dir_all(&root).unwrap();
    }

    fn symbols(out: &str) -> std::collections::BTreeSet<String> {
        out.lines()
            .filter_map(|l| l.split_whitespace().last().map(String::from))
            .collect()
    }

    fn embedded_file(name: &str) -> (PathBuf, PathBuf) {
        let root = temp(name);
        let f = root.join("winemac.so");
        std::fs::write(&f, engines::PATCHED_WINEMAC).unwrap();
        (root, f)
    }

    /// R-02: `cargo test -p vuretro-library --lib -- --ignored --exact --nocapture
    /// adapters::steam::engine_copy::tests::real_a5_exports_of_the_patched_and_stock_winemac`
    #[test]
    #[ignore]
    fn real_a5_exports_of_the_patched_and_stock_winemac() {
        let p = engines::STEAM_WINEMAC.expect("a patched build");
        let (root, ours) = embedded_file("real-r02");
        let stock = installed_engine().join(p.rel_path);
        let mine = symbols(&tool("/usr/bin/nm", &["-gU".as_ref(), ours.as_os_str()]));
        let theirs = symbols(&tool("/usr/bin/nm", &["-gU".as_ref(), stock.as_os_str()]));
        let only_ours: Vec<_> = mine.difference(&theirs).collect();
        let only_stock: Vec<_> = theirs.difference(&mine).collect();
        // ruled under constraint C-1 (no DXMT or D3DMetal on Steam's copy)
        assert!(only_ours.is_empty(), "{only_ours:?}");
        assert_eq!(only_stock, ["_macdrv_functions"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// R-03: `cargo test -p vuretro-library --lib -- --ignored --exact --nocapture
    /// adapters::steam::engine_copy::tests::real_a1_imports_resolve_against_the_installed_engine`
    #[test]
    #[ignore]
    fn real_a1_imports_resolve_against_the_installed_engine() {
        let (root, ours) = embedded_file("real-r03");
        let unix = installed_engine().join("wswine.bundle/lib/wine/x86_64-unix");
        let imports = tool(
            "/usr/bin/nm",
            &["-m".as_ref(), "-u".as_ref(), ours.as_os_str()],
        );
        for lib in ["ntdll.so", "win32u.so"] {
            let from = format!("(from @rpath/{lib})");
            let wanted: Vec<String> = imports
                .lines()
                .filter(|l| l.trim_end().ends_with(&from))
                .filter_map(|l| l.split_whitespace().nth(2).map(String::from))
                .collect();
            assert!(!wanted.is_empty(), "{lib}");
            let exported = symbols(&tool(
                "/usr/bin/nm",
                &["-gU".as_ref(), unix.join(lib).as_os_str()],
            ));
            let missing: Vec<_> = wanted.iter().filter(|s| !exported.contains(*s)).collect();
            println!("{lib}: {} imports", wanted.len());
            assert!(missing.is_empty(), "{lib}: {missing:?}");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}
