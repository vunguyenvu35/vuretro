//! Steam's own copy of the Sikarugir engine (STEAM-TRAY-1, ADR-012; tech design 3): an APFS clone
//! of `native/engines/sikarugir-10.0` in `native/steam-engine/<key>/` in which only `winemac.so`
//! is the patched build. Made only while no process of the Steam prefix runs; any failure means
//! the stock engine. Never a full copy, never under `engine-copies/` (the DXMT cleanup's folder).

use super::super::engines;
use std::path::{Path, PathBuf};
use vuretro_core::paths::Paths;

/// The folder of Steam's engine copies, in `native/`.
pub const DIR: &str = "steam-engine";
/// The support override: `stock` runs Steam on the stock engine (read once by the real machine).
pub const OVERRIDE_VAR: &str = "VURETRO_STEAM_ENGINE";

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

    /// The one `steam.log` line of a cold start (tech design 6).
    pub fn log_line(&self) -> String {
        String::new()
    }
}

/// `<data>/native/steam-engine`.
pub fn dir(paths: &Paths) -> PathBuf {
    paths.native_dir().join(DIR)
}

/// The copy's folder name: the engine id and the first 12 hex of the patched build.
pub fn key(pairing: &engines::WinemacPairing) -> String {
    let _ = pairing;
    String::new()
}

/// Whether the override's value asks for the stock engine.
pub fn stock_forced(value: Option<&str>) -> bool {
    let _ = value;
    false
}

/// `clonefile(2)` of a whole tree, links copied as links; `ENOTSUP` where the volume cannot.
pub fn clonefile(src: &Path, dst: &Path) -> std::io::Result<()> {
    let _ = (src, dst);
    Err(std::io::Error::from_raw_os_error(45))
}

/// Make (or reuse) the copy and say which engine to use. Only while no process of the Steam
/// prefix runs.
pub fn ensure(
    paths: &Paths,
    stock_wine: &Path,
    pairing: Option<&engines::WinemacPairing>,
    bytes: &[u8],
    clone: CloneFn,
    forced_stock: bool,
) -> EngineChoice {
    let _ = (paths, pairing, bytes, clone, forced_stock);
    EngineChoice::stock(stock_wine, "not-built")
}

/// Which engine, read only (processes of the prefix run): the copy when it is there.
pub fn look(
    paths: &Paths,
    stock_wine: &Path,
    pairing: Option<&engines::WinemacPairing>,
    forced_stock: bool,
) -> EngineChoice {
    let _ = (paths, pairing, forced_stock);
    EngineChoice::stock(stock_wine, "not-built")
}

/// Delete the copies other than `keep` and unfinished work folders; nothing else.
pub fn prune(paths: &Paths, keep: Option<&str>) {
    let _ = (paths, keep);
}

/// Remove Steam: the copies go with it (after the shutdown). A link in the copy's place is
/// refused and not followed.
pub fn remove(paths: &Paths, now: u64, delete_now: bool) -> Result<(), String> {
    let _ = (paths, now, delete_now);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::time::{Duration, SystemTime};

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
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false);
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
        let first = ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false);
        let second = ensure(&paths, &stock_wine, Some(&p), PATCHED, no_clone, false);
        assert!(second.patched);
        assert_eq!(second.wine, first.wine);
        assert_eq!(second.made_ms, None, "not made again");
        // a copy whose winemac.so was changed is made again
        let copy_so = dir(&paths).join(key(&p)).join(engines::SIKARUGIR).join(REL);
        std::fs::remove_file(&copy_so).unwrap();
        std::fs::write(&copy_so, b"tampered").unwrap();
        let third = ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false);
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
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, no_clone, false);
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
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, cannot_clone, false);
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
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false);
        assert!(c.patched);
        assert_eq!(names_in(&d), ["foreign", "linked", key(&p).as_str()]);
        assert!(d.join("foreign/keep.txt").is_file());
        assert_eq!(names_in(&outside).len(), 1, "not followed");
        assert!(native.join("engine-copies/x").is_dir());
        assert!(native.join("steam/state.json").is_file());
        assert_eq!(manifest(&engines::engines_dir(&paths)), engines_before);
        // without a pairing the copy itself goes, and only it
        let c = ensure(&paths, &stock_wine, None, PATCHED, no_clone, false);
        assert_eq!(c.reason.as_deref(), Some("no-pairing"));
        assert_eq!(c.wine, stock_wine);
        assert_eq!(names_in(&d), ["foreign", "linked"]);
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
        let made = ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false);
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
        assert!(ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false).patched);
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
        assert!(ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false).patched);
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
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, no_clone, true);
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
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false);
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
        let c = ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false);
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
        let again = ensure(&paths, &stock_wine, Some(&p), PATCHED, no_clone, false).log_line();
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
        assert!(ensure(&paths, &stock_wine, Some(&p), PATCHED, clonefile, false).patched);
        check(&paths);
        let _ = std::fs::remove_dir_all(root);
    }
}
