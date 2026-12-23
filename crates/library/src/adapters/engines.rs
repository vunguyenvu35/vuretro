//! The Wine builds that can run a game. The app fetches one (the `default`); a person can add
//! others: a folder that holds a Wine (such as the engine of another Wine wrapper) is linked into
//! `<data>/native/engines/<id>`. A game names its engine in its profile.

use super::native_installer::{run, search_path};
use super::wine_installer::{locate_wine, saved_copy};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use vuretro_core::paths::Paths;
use vuretro_core::pcprofile::{valid_engine_id, PcEngine};

/// The error of a fetch that the person stopped (`locate_or_fetch_stoppable`): never a download
/// failure (STEAM-1 tech design 3.1, revision 2026-12-22 D1).
pub const CANCELLED: &str = "stopped by the person";

/// The id of the Wine that the app fetches.
pub const DEFAULT: &str = "default";

/// The id of the engine of Porting Kit: Wine 10.0 of Sikarugir (the successor of Kegworks and
/// Wineskin, built on CrossOver's Wine). The app fetches it when a game asks for it.
pub const SIKARUGIR: &str = "sikarugir-10.0";
const SIKARUGIR_NAME: &str = "Wine 10.0 (Sikarugir, the engine of Porting Kit)";
/// The engine itself (github.com/Sikarugir-App/Engines, LGPL), pinned and checked by SHA-256.
const SIKARUGIR_URL: &str =
    "https://github.com/Sikarugir-App/Engines/releases/download/v1.0/WS12WineSikarugir10.0_3.tar.xz";
const SIKARUGIR_SHA256: &str = "c6a6d9ca1a697af5e91858c81e267e87cc90097873feabce603e2e64f42fadde";
const SIKARUGIR_BYTES: u64 = 166_273_852;

/// The patched Wine Mac driver that Steam's copy of the Sikarugir engine gets (STEAM-TRAY-1,
/// ADR-012): which engine it was built and checked against, and the build itself.
/// Used only by the macOS-only Steam adapter and by tests elsewhere (DEF-STEAMTRAY-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub struct WinemacPairing {
    /// Must equal `SIKARUGIR_SHA256`: a new pin without a rebuild fails a test.
    pub engine_sha256: &'static str,
    /// The engine's own `winemac.so` the patch was built and checked against.
    pub stock_winemac_sha256: &'static str,
    /// The patched build (`PATCHED_WINEMAC` on macOS).
    pub patched_sha256: &'static str,
    pub patched_bytes: u64,
    /// Where the file is in the engine's folder.
    pub rel_path: &'static str,
}

/// The patched build for the current Sikarugir pin; `None`: Steam runs on the stock engine.
/// The r2 build of ADR-012's spike (D1 + P-a2), trialled on this pin.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const STEAM_WINEMAC: Option<WinemacPairing> = Some(WinemacPairing {
    engine_sha256: "c6a6d9ca1a697af5e91858c81e267e87cc90097873feabce603e2e64f42fadde",
    stock_winemac_sha256: "e55ad44ff97c94921ee52810a817741f35d2b42100a0fd851f92b7f5f21981d9",
    patched_sha256: "09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404",
    patched_bytes: 535_008,
    rel_path: "wswine.bundle/lib/wine/x86_64-unix/winemac.so",
});

/// The bytes of the patched build, vendored in `vendor/wine-winemac/` with its patch, build
/// script, source record and LGPL text (macOS only; the app writes them into Steam's copy).
#[cfg(target_os = "macos")]
pub const PATCHED_WINEMAC: &[u8] = include_bytes!("../../../../vendor/wine-winemac/winemac.so");
/// The libraries it needs (SDL, FreeType, GnuTLS, MoltenVK, GStreamer…): those of the Wineskin
/// wrapper that Porting Kit builds games from (github.com/vitor251093/porting-kit-wrappers).
const FRAMEWORKS_URL: &str =
    "https://github.com/vitor251093/porting-kit-wrappers/releases/download/Wineskin-3.0.6-2/Wineskin.app.tar.7z";
const FRAMEWORKS_SHA256: &str = "fbe276bba96d5582b99c511117abb1e035a988b8c1aeefe27c32df266a07907a";
const FRAMEWORKS_BYTES: u64 = 53_110_672;
/// Where the libraries are in the wrapper, and where the engine looks for them (`env_for`).
const FRAMEWORKS_IN_WRAPPER: &str = "Wineskin-3.0.6-2.app/Contents/Frameworks";

/// Where Wine's program may be in the folder of an engine (builds of Wine are laid out in a few
/// ways).
const PROGRAMS: [&str; 8] = [
    "bin/wine",
    "bin/wine64",
    "wine/bin/wine",
    "wine/bin/wine64",
    "wswine.bundle/bin/wine",
    "wswine.bundle/bin/wine64",
    "Contents/Resources/wine/bin/wine",
    "Contents/Resources/wine/bin/wine64",
];

/// The folder that holds the engines the person added.
pub fn engines_dir(paths: &Paths) -> PathBuf {
    paths.native_dir().join("engines")
}

/// The folder of the copies the app makes of an engine (with DXMT in it): its own, apart from the
/// engines the person adds.
pub fn copies_dir(paths: &Paths) -> PathBuf {
    paths.native_dir().join("engine-copies")
}

/// Wine's program in a folder: in the usual places of it, then in the folders just under it (an
/// engine often comes inside one folder).
fn program_in(folder: &Path) -> Option<PathBuf> {
    let direct = |dir: &Path| {
        PROGRAMS
            .iter()
            .map(|rel| dir.join(rel))
            .find(|p| p.is_file())
    };
    direct(folder).or_else(|| {
        let mut children: Vec<PathBuf> = std::fs::read_dir(folder)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        children.sort();
        children.iter().find_map(|c| direct(c))
    })
}

/// Every engine: the default one first, then the ones the person added (by name).
pub fn list(paths: &Paths) -> Vec<PcEngine> {
    let mut engines = vec![PcEngine {
        id: DEFAULT.into(),
        name: "Wine (the one the app fetches)".into(),
        path: locate_wine(paths)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default(),
        builtin: true,
    }];
    engines.push(PcEngine {
        id: SIKARUGIR.into(),
        name: SIKARUGIR_NAME.into(),
        path: program_in(&engines_dir(paths).join(SIKARUGIR))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default(),
        builtin: true,
    });
    let mut added: Vec<PcEngine> = std::fs::read_dir(engines_dir(paths))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            if !valid_engine_id(&id) || id == SIKARUGIR {
                return None;
            }
            Some(PcEngine {
                name: id.clone(),
                path: program_in(&e.path())
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                id,
                builtin: false,
            })
        })
        .collect();
    added.sort_by(|a, b| a.id.cmp(&b.id));
    engines.extend(added);
    engines
}

/// The program of Wine for an engine: the default when none is named.
pub fn locate(paths: &Paths, engine: Option<&str>) -> Result<PathBuf, String> {
    match engine.filter(|e| *e != DEFAULT) {
        None => locate_wine(paths).ok_or_else(|| "Wine is not on this computer".to_string()),
        Some(id) => {
            if !valid_engine_id(id) {
                return Err(format!("\"{id}\" is not the name of an engine"));
            }
            program_in(&engines_dir(paths).join(id))
                .ok_or_else(|| format!("The engine \"{id}\" is not on this computer"))
        }
    }
}

/// The engine that runs a game: the one it names; and for a game that draws with DXMT and names
/// none, the engine of Sikarugir, because DXMT needs symbols of `winemac.drv` that only the
/// builds of CrossOver's Wine have (the Wine the app fetches stops with "your Wine has no exported
/// symbols needed by DXMT"). Nothing for the person to choose.
pub fn engine_for(engine: Option<&str>, renderer: Option<&str>) -> Option<String> {
    match (engine.filter(|e| *e != DEFAULT), renderer) {
        (Some(e), _) => Some(e.to_string()),
        (None, Some("dxmt")) => Some(SIKARUGIR.to_string()),
        (None, _) => None,
    }
}

/// The line of progress that tells which engine an install uses.
pub fn describe(engine: Option<&str>) -> String {
    match engine.filter(|e| *e != DEFAULT) {
        None => "Wine engine: the default (the Wine the app fetches)".to_string(),
        Some(SIKARUGIR) => format!("Wine engine: {SIKARUGIR_NAME}"),
        Some(id) => format!("Wine engine: {id}"),
    }
}

/// Like `locate`, and the engine that the app knows (`SIKARUGIR`) is fetched first when it is not
/// on this computer yet.
pub fn locate_or_fetch(
    paths: &Paths,
    engine: Option<&str>,
    log: &dyn Fn(&str),
) -> Result<PathBuf, String> {
    locate_or_fetch_stoppable(paths, engine, log, None)
}

/// `locate_or_fetch` that the person can stop: `cancel` is looked at after every chunk of the
/// downloads and while the archives unpack; a stop ends with `CANCELLED` and leaves no partial file
/// or work folder. With `None` it is exactly `locate_or_fetch`.
pub fn locate_or_fetch_stoppable(
    paths: &Paths,
    engine: Option<&str>,
    log: &dyn Fn(&str),
    cancel: Option<&AtomicBool>,
) -> Result<PathBuf, String> {
    if engine == Some(SIKARUGIR) && locate(paths, engine).is_err() {
        fetch_sikarugir(paths, log, cancel)?;
    }
    locate(paths, engine)
}

fn stopped(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|c| c.load(Ordering::SeqCst))
}

/// A pinned file of the engine: what it is (for the log), where, its SHA-256 and size.
#[derive(Clone, Copy)]
struct Pinned<'a> {
    what: &'a str,
    url: &'a str,
    sha256: &'a str,
    expected: u64,
}

/// Download a pinned file into `dest` (at most a little over its size) and check its SHA-256; a
/// saved copy is used when there is one.
fn download_file(
    paths: &Paths,
    file: &Pinned,
    dest: &Path,
    log: &dyn Fn(&str),
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    let Pinned {
        what,
        url,
        sha256,
        expected,
    } = *file;
    log(&format!("Downloading {what} ({} MB)", expected / 1_000_000));
    if let Some(saved) = saved_copy(paths, sha256) {
        log(&format!("Using the saved copy of {what}"));
        std::fs::copy(saved, dest).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(std::time::Duration::from_secs(20)))
        .timeout_recv_response(Some(std::time::Duration::from_secs(60)))
        .timeout_global(Some(std::time::Duration::from_secs(3600)))
        .build()
        .into();
    let mut resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let mut reader = resp.body_mut().as_reader();
    copy_checked(&mut reader, dest, sha256, expected, log, cancel)
}

/// The chunk loop of a download: written to `dest`, at most a little over `expected` bytes, its
/// SHA-256 checked, `  N%` lines to `log`; `cancel` is looked at after every chunk. A failure or a
/// stop deletes `dest`.
fn copy_checked(
    reader: &mut dyn Read,
    dest: &Path,
    sha256: &str,
    expected: u64,
    log: &dyn Fn(&str),
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    let mut file = std::fs::File::create(dest).map_err(|e| e.to_string())?;
    let (mut hash, mut got, mut shown) = (Sha256::new(), 0u64, 0u64);
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                let _ = std::fs::remove_file(dest);
                return Err(format!("download failed: {e}"));
            }
        };
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        got += n as u64;
        if stopped(cancel) {
            drop(file);
            let _ = std::fs::remove_file(dest);
            log("Stopped");
            return Err(CANCELLED.into());
        }
        if got > expected + (8 << 20) {
            let _ = std::fs::remove_file(dest);
            return Err("the download is bigger than it should be".into());
        }
        if got * 10 / expected.max(1) > shown {
            shown = got * 10 / expected.max(1);
            log(&format!("  {}%", shown * 10));
        }
    }
    drop(file);
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if digest != sha256 {
        let _ = std::fs::remove_file(dest);
        return Err(format!(
            "the file that was downloaded is not the one expected (SHA-256 {digest})"
        ));
    }
    log("Checked: it is the file expected");
    Ok(())
}

/// `run` that the person can stop: with a `cancel` flag the program is polled and killed when the
/// flag is set (the error is then `CANCELLED`); with `None` it is `run`.
fn run_stoppable(
    cmd: &mut Command,
    log: &dyn Fn(&str),
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    if cancel.is_none() {
        return run(cmd, log);
    }
    let program = cmd.get_program().to_string_lossy().into_owned();
    let mut child = cmd
        .env("PATH", search_path())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start {program}: {e}"))?;
    loop {
        if stopped(cancel) {
            // only the app's own child (the archive tool), by its handle
            let _ = child.kill();
            let _ = child.wait();
            log("Stopped");
            return Err(CANCELLED.into());
        }
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => return Err(format!("{program} ended with {status}")),
            None => std::thread::sleep(std::time::Duration::from_millis(100)),
        }
    }
}

/// Fetch the engine of Porting Kit and its libraries into `<data>/native/engines/sikarugir-10.0`:
/// built in a folder of its own, which takes the place of the final one only when it is whole.
fn fetch_sikarugir(
    paths: &Paths,
    log: &dyn Fn(&str),
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err("The engine of Porting Kit is only for macOS".into());
    }
    let dir = engines_dir(paths);
    let work = dir.join(".sikarugir-work");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let result = build_sikarugir(paths, &work, &dir.join(SIKARUGIR), log, cancel);
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn build_sikarugir(
    paths: &Paths,
    work: &Path,
    target: &Path,
    log: &dyn Fn(&str),
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    let (engine_file, wrapper_file) = (work.join("engine.tar.xz"), work.join("wrapper.tar.7z"));
    download_file(
        paths,
        &Pinned {
            what: "the engine of Porting Kit",
            url: SIKARUGIR_URL,
            sha256: SIKARUGIR_SHA256,
            expected: SIKARUGIR_BYTES,
        },
        &engine_file,
        log,
        cancel,
    )?;
    let unpacked = work.join("engine");
    std::fs::create_dir_all(&unpacked).map_err(|e| e.to_string())?;
    log("Unpacking the engine");
    run_stoppable(
        Command::new("tar")
            .arg("-xf")
            .arg(&engine_file)
            .arg("-C")
            .arg(&unpacked)
            .env("PATH", search_path()),
        log,
        cancel,
    )?;
    let _ = std::fs::remove_file(&engine_file);
    let bundle = unpacked.join("wswine.bundle");
    if program_in(&unpacked).is_none() {
        return Err("The engine was unpacked but its program is not where it should be".into());
    }
    download_file(
        paths,
        &Pinned {
            what: "the libraries of the engine",
            url: FRAMEWORKS_URL,
            sha256: FRAMEWORKS_SHA256,
            expected: FRAMEWORKS_BYTES,
        },
        &wrapper_file,
        log,
        cancel,
    )?;
    let wrapper = work.join("wrapper");
    std::fs::create_dir_all(&wrapper).map_err(|e| e.to_string())?;
    log("Unpacking the libraries");
    // a .7z that holds a .tar: the first step gives the tar, the second only the libraries
    run_stoppable(
        Command::new("tar")
            .arg("-xf")
            .arg(&wrapper_file)
            .arg("-C")
            .arg(&wrapper)
            .env("PATH", search_path()),
        log,
        cancel,
    )?;
    let _ = std::fs::remove_file(&wrapper_file);
    run_stoppable(
        Command::new("tar")
            .arg("-xf")
            .arg(wrapper.join("Wineskin.app.tar"))
            .arg("-C")
            .arg(&wrapper)
            .arg(FRAMEWORKS_IN_WRAPPER)
            .env("PATH", search_path()),
        log,
        cancel,
    )?;
    let libs = wrapper.join(FRAMEWORKS_IN_WRAPPER);
    if !libs.is_dir() {
        return Err("The libraries were unpacked but they are not where they should be".into());
    }
    std::fs::rename(&libs, bundle.join("lib").join("external")).map_err(|e| e.to_string())?;
    let _ = Command::new("xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(&unpacked)
        .env("PATH", search_path())
        .status();
    let _ = std::fs::remove_dir_all(target);
    std::fs::rename(&unpacked, target).map_err(|e| e.to_string())?;
    log("The engine of Porting Kit is ready");
    Ok(())
}

/// Add the Wine in `source` (a folder) as an engine named after the folder. It is linked, not
/// copied: the folder must stay where it is.
pub fn add(paths: &Paths, source: &Path) -> Result<PcEngine, String> {
    if !source.is_dir() {
        return Err("choose the folder of an engine".into());
    }
    let program = program_in(source).ok_or("There is no Wine in that folder")?;
    let id: String = source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "_.-".contains(c) {
                c
            } else {
                '-'
            }
        })
        .collect();
    let id = id.trim_start_matches('.').to_string();
    if id.is_empty() || id == DEFAULT || id == SIKARUGIR || !valid_engine_id(&id) {
        return Err("that folder cannot be given a name as an engine".into());
    }
    let dir = engines_dir(paths);
    let link = dir.join(&id);
    if link.symlink_metadata().is_ok() {
        return Err(format!("An engine named \"{id}\" is there already"));
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    link_dir(source, &link)?;
    Ok(PcEngine {
        id: id.clone(),
        name: id,
        path: program.to_string_lossy().into_owned(),
        builtin: false,
    })
}

#[cfg(unix)]
pub(super) fn link_dir(source: &Path, link: &Path) -> Result<(), String> {
    std::os::unix::fs::symlink(source, link).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
pub(super) fn link_dir(_source: &Path, _link: &Path) -> Result<(), String> {
    Err("Engines are only for the Wine of macOS and Linux".into())
}

/// Take an engine away: the link only, never the folder it points to. An engine that is a real
/// folder of the app is left for the person to delete.
pub fn remove(paths: &Paths, id: &str) -> Result<(), String> {
    if !valid_engine_id(id) || id == DEFAULT || id == SIKARUGIR {
        return Err(format!("\"{id}\" cannot be taken away"));
    }
    let link = engines_dir(paths).join(id);
    let meta = link
        .symlink_metadata()
        .map_err(|_| format!("There is no engine \"{id}\""))?;
    if !meta.file_type().is_symlink() {
        return Err(format!(
            "\"{id}\" is a folder of the app: delete {} yourself",
            link.display()
        ));
    }
    std::fs::remove_file(&link).map_err(|e| e.to_string())
}

/// The variables an engine needs to find its libraries, when it brings them (the engines of
/// wrappers do; the one the app fetches does not need them).
pub fn env_for(paths: &Paths, wine: &Path) -> Vec<(String, String)> {
    let Some(base) = wine.parent().and_then(|bin| bin.parent()) else {
        return Vec::new();
    };
    let own = paths.native_dir().join("wine");
    let external = base.join("lib").join("external");
    if wine.starts_with(&own) || !external.is_dir() {
        return Vec::new();
    }
    vec![(
        "DYLD_FALLBACK_LIBRARY_PATH".into(),
        format!(
            "{}:{}:/usr/lib",
            base.join("lib").display(),
            external.display()
        ),
    )]
}

#[cfg(test)]
mod tests {
    /// A download body that gives `chunks` chunks of 1 KiB, counts the reads and sets the stop
    /// flag when chunk `stop_after` has been given.
    struct Chunks<'a> {
        chunks: usize,
        given: usize,
        stop_after: Option<usize>,
        flag: &'a std::sync::atomic::AtomicBool,
    }

    impl std::io::Read for Chunks<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.given == self.chunks {
                return Ok(0);
            }
            self.given += 1;
            if Some(self.given) == self.stop_after {
                self.flag.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            let n = buf.len().min(1024);
            buf[..n].fill(7);
            Ok(n)
        }
    }

    fn sha_of_chunks(chunks: usize) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(vec![7u8; chunks * 1024])
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    // STEAM-1 revision 2026-12-22 D1: a stop is seen after every chunk; no partial file is left
    #[test]
    fn a_download_stops_after_the_chunk_in_which_stop_was_pressed_and_leaves_no_file() {
        let dir = std::env::temp_dir().join(format!("vuretro-dl-stop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dest = dir.join("engine.tar.xz");
        let flag = std::sync::atomic::AtomicBool::new(false);
        let mut body = Chunks {
            chunks: 100,
            given: 0,
            stop_after: Some(3),
            flag: &flag,
        };
        let r = copy_checked(
            &mut body,
            &dest,
            &sha_of_chunks(100),
            100 * 1024,
            &|_| {},
            Some(&flag),
        );
        assert_eq!(r.unwrap_err(), CANCELLED);
        assert!(
            body.given <= 4,
            "chunk {} was asked for after the stop at 3",
            body.given
        );
        assert!(!dest.exists(), "no partial file");
        // without a flag (every existing caller): the whole file, checked
        let flag = std::sync::atomic::AtomicBool::new(false);
        let mut body = Chunks {
            chunks: 20,
            given: 0,
            stop_after: None,
            flag: &flag,
        };
        assert!(copy_checked(
            &mut body,
            &dest,
            &sha_of_chunks(20),
            20 * 1024,
            &|_| {},
            None
        )
        .is_ok());
        assert_eq!(std::fs::metadata(&dest).unwrap().len(), 20 * 1024);
        // a flag that is set does not change a caller that passed none
        let set = std::sync::atomic::AtomicBool::new(true);
        let mut body = Chunks {
            chunks: 20,
            given: 0,
            stop_after: None,
            flag: &set,
        };
        assert!(copy_checked(
            &mut body,
            &dest,
            &sha_of_chunks(20),
            20 * 1024,
            &|_| {},
            None
        )
        .is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // D1: the unpacking (a `tar` child) ends within about a second of the stop
    #[test]
    fn an_unpacking_that_is_stopped_ends_at_once_with_cancelled() {
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let set = flag.clone();
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            set.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        let started = std::time::Instant::now();
        let r = run_stoppable(Command::new("sleep").arg("20"), &|_| {}, Some(&flag));
        t.join().unwrap();
        assert_eq!(r.unwrap_err(), CANCELLED);
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        // no flag: as `run`
        assert!(run_stoppable(&mut Command::new("true"), &|_| {}, None).is_ok());
    }

    #[test]
    fn the_engine_an_install_uses_is_named() {
        assert_eq!(
            describe(None),
            "Wine engine: the default (the Wine the app fetches)"
        );
        assert_eq!(
            describe(Some("default")),
            "Wine engine: the default (the Wine the app fetches)"
        );
        assert_eq!(
            describe(Some(SIKARUGIR)),
            format!("Wine engine: {SIKARUGIR_NAME}")
        );
        assert_eq!(describe(Some("my-wine")), "Wine engine: my-wine");
    }

    use super::*;

    #[test]
    fn a_game_with_dxmt_and_no_engine_gets_the_one_that_can_run_it() {
        assert_eq!(engine_for(None, Some("dxmt")).as_deref(), Some(SIKARUGIR));
        assert_eq!(
            engine_for(Some(DEFAULT), Some("dxmt")).as_deref(),
            Some(SIKARUGIR)
        );
        assert_eq!(
            engine_for(Some("mine"), Some("dxmt")).as_deref(),
            Some("mine")
        );
        assert_eq!(engine_for(None, Some("dxvk")), None);
        assert_eq!(engine_for(Some(DEFAULT), None), None);
        assert_eq!(engine_for(None, None), None);
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vuretro-engines-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn fake_engine(at: &Path, rel: &str) {
        let p = at.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "x").unwrap();
    }

    fn hex64(s: &str) -> bool {
        s.len() == 64 && s.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
    }

    // STEAM-TRAY-1 U-01: the bytes the app writes are the trialled build
    #[cfg(target_os = "macos")]
    #[test]
    fn the_embedded_winemac_is_the_pinned_build() {
        use sha2::{Digest, Sha256};
        let p = STEAM_WINEMAC.expect("a patched build for this pin");
        let sha: String = Sha256::digest(PATCHED_WINEMAC)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(sha, p.patched_sha256);
        assert_eq!(PATCHED_WINEMAC.len() as u64, p.patched_bytes);
        assert_eq!(
            p.patched_sha256,
            "09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404"
        );
        assert_eq!(p.patched_bytes, 535_008);
    }

    // STEAM-DOCK-2 U-28 (AC-16): red until the swap commit
    #[test]
    #[ignore = "STEAM-DOCK-2: remove this line in the commit that swaps the Mac driver build"]
    fn the_embedded_winemac_is_not_the_r2_build() {
        let p = STEAM_WINEMAC.expect("a patched build for this pin");
        assert!(!p.patched_sha256.starts_with("09d3028268fe"));
        let key = super::super::steam::engine_copy::key(&p);
        assert!(key.ends_with(&p.patched_sha256[..12]), "{key}");
    }

    // STEAM-TRAY-1 U-02: a new Sikarugir pin without a rebuild is caught here
    #[test]
    fn the_patched_winemac_is_paired_with_the_current_sikarugir_pin() {
        let p = STEAM_WINEMAC.expect("a patched build for this pin");
        assert_eq!(p.engine_sha256, SIKARUGIR_SHA256);
        for s in [p.engine_sha256, p.stock_winemac_sha256, p.patched_sha256] {
            assert!(hex64(s), "{s}");
        }
        assert_eq!(
            p.stock_winemac_sha256,
            "e55ad44ff97c94921ee52810a817741f35d2b42100a0fd851f92b7f5f21981d9"
        );
        assert_eq!(p.rel_path, "wswine.bundle/lib/wine/x86_64-unix/winemac.so");
    }

    #[test]
    fn the_program_of_wine_is_found_in_the_usual_layouts_and_one_folder_down() {
        let dir = temp("layout");
        fake_engine(&dir.join("a"), "bin/wine");
        fake_engine(&dir.join("b"), "wswine.bundle/bin/wine64");
        fake_engine(&dir.join("c/Engine 1.0"), "wine/bin/wine64");
        std::fs::create_dir_all(dir.join("empty")).unwrap();
        assert_eq!(program_in(&dir.join("a")), Some(dir.join("a/bin/wine")));
        assert!(program_in(&dir.join("b")).unwrap().ends_with("wine64"));
        assert!(program_in(&dir.join("c"))
            .unwrap()
            .ends_with("Engine 1.0/wine/bin/wine64"));
        assert!(program_in(&dir.join("empty")).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_engine_of_porting_kit_is_listed_before_it_is_fetched_and_cannot_be_added_or_removed() {
        let dir = temp("sikarugir");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let all = list(&paths);
        assert_eq!(all[0].id, DEFAULT);
        assert_eq!(all[1].id, SIKARUGIR);
        assert!(all[1].builtin && all[1].path.is_empty(), "not fetched yet");
        assert!(locate(&paths, Some(SIKARUGIR)).is_err());
        assert!(valid_engine_id(SIKARUGIR));
        assert!(remove(&paths, SIKARUGIR).is_err());
        // once it is there it is found, and listed once
        fake_engine(
            &engines_dir(&paths).join(SIKARUGIR),
            "wswine.bundle/bin/wine64",
        );
        let all = list(&paths);
        assert_eq!(all.iter().filter(|e| e.id == SIKARUGIR).count(), 1);
        assert!(all[1].path.ends_with("wswine.bundle/bin/wine64"));
        assert!(locate_or_fetch(&paths, Some(SIKARUGIR), &|_| panic!("fetched again")).is_ok());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Needs the network (or a saved copy through `VURETRO_CORES_OFFLINE`): the engine of Porting
    /// Kit is fetched, checked against its SHA-256, put together with its libraries, and run.
    #[test]
    #[ignore]
    fn fetches_the_real_engine_of_porting_kit() {
        let dir = temp("sikarugir-real");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let wine = locate_or_fetch(&paths, Some(SIKARUGIR), &|l| println!("{l}")).unwrap();
        assert!(wine.ends_with("wswine.bundle/bin/wine"), "{wine:?}");
        let mut cmd = Command::new(&wine);
        cmd.arg("--version");
        for (k, v) in env_for(&paths, &wine) {
            cmd.env(k, v);
        }
        let out = cmd.output().unwrap();
        assert!(String::from_utf8_lossy(&out.stdout).contains("Sikarugir"));
        assert!(!engines_dir(&paths).join(".sikarugir-work").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_engine_is_added_as_a_link_listed_found_and_taken_away() {
        let dir = temp("add");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let src = dir.join("My Engine 10.0");
        fake_engine(&src, "bin/wine64");

        assert!(add(&paths, &dir.join("nothing")).is_err());
        let e = add(&paths, &src).unwrap();
        assert_eq!(e.id, "My-Engine-10.0");
        assert!(!e.builtin && e.path.ends_with("bin/wine64"));
        assert!(add(&paths, &src).is_err(), "not twice");

        let all = list(&paths);
        assert_eq!(all[0].id, DEFAULT, "the default engine is first");
        assert!(all
            .iter()
            .any(|x| x.id == "My-Engine-10.0" && !x.path.is_empty()));
        assert!(locate(&paths, Some("My-Engine-10.0"))
            .unwrap()
            .ends_with("bin/wine64"));
        assert!(locate(&paths, Some("missing"))
            .unwrap_err()
            .contains("not on this computer"));
        assert!(locate(&paths, Some("../x")).is_err());

        // taking it away leaves the folder it pointed to
        remove(&paths, "My-Engine-10.0").unwrap();
        assert!(src.join("bin/wine64").is_file());
        assert!(remove(&paths, "My-Engine-10.0").is_err());
        assert!(remove(&paths, DEFAULT).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_engine_with_its_own_libraries_gets_the_path_to_them() {
        let dir = temp("env");
        let paths = Paths::new(dir.join("data").to_str().unwrap());
        let wine = dir.join("eng/bin/wine64");
        fake_engine(&dir.join("eng"), "bin/wine64");
        assert!(env_for(&paths, &wine).is_empty(), "no libraries of its own");
        std::fs::create_dir_all(dir.join("eng/lib/external")).unwrap();
        let env = env_for(&paths, &wine);
        assert_eq!(env[0].0, "DYLD_FALLBACK_LIBRARY_PATH");
        // built the way the code builds it, one part at a time: on Windows the separators of
        // a string typed with `/` are not the ones that `join` makes
        let external = dir.join("eng").join("lib").join("external");
        assert!(env[0].1.contains(&external.display().to_string()));
        // the Wine of the app is left alone
        let own = paths.native_dir().join("wine/x/bin/wine");
        fake_engine(&paths.native_dir().join("wine/x"), "bin/wine");
        std::fs::create_dir_all(paths.native_dir().join("wine/x/lib/external")).unwrap();
        assert!(env_for(&paths, &own).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
