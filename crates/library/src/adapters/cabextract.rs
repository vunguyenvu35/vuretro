//! `cabextract` (cabextract.org.uk, GPL), the program `winetricks` starts to unpack the cabinets of
//! `corefonts` and `vcrun2015`. A Mac has none, so one executable is fetched into the app's own
//! tools folder (`native/wine/tools/bin`), pinned to one version and checked against its SHA-256
//! before it is ever run. It is never linked, never installed system-wide, and only the child
//! process of `winetricks` finds it (the folder is first on that child's PATH).
//! Design: docs/03-design/BASE-RETRY/tech-design.md section 6, ADR-006 (Proposed).

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use vuretro_core::paths::Paths;

/// One pinned executable: where it is fetched from, what it must hash to, how big it may be (the version is in the URL).
pub struct Pin {
    pub url: &'static str,
    pub sha256: &'static str,
    pub max_bytes: u64,
}

/// The pin of the universal macOS executable, built from the upstream 1.12 source and published
/// by the project as an asset of its own release (ADR-006, option A; GPL: the source and the
/// licence are in the same release). The size cap has a margin over the 220,384 bytes of the
/// file: the SHA-256 is what decides, the cap only stops a runaway download.
#[cfg(target_os = "macos")]
pub const CABEXTRACT_PIN: Option<Pin> = Some(Pin {
    url: "https://github.com/vunguyenvu35/vuretro/releases/download/tools-cabextract-1.12/cabextract-1.12-macos-universal",
    sha256: "6eae609f414527523dd9f151df9ae01e45013ee245eb4c78eee08af6fa94093c",
    max_bytes: 512 << 10,
});
/// Linux uses the system tool and Windows has no Wine step: nothing is pinned, the step answers
/// `Unsupported` and the verbs run as they do without it.
#[cfg(not(target_os = "macos"))]
pub const CABEXTRACT_PIN: Option<Pin> = None;

/// The most a cabextract may weigh whatever the pin says (tech design 6.1).
pub const MAX_BYTES: u64 = 4 << 20;

/// Why the tool step did not give a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolFailure {
    /// Nothing is pinned for this computer (or yet): go on as before.
    Unsupported,
    /// It could not be fetched (no connection, a bad answer).
    Download(String),
    /// What was fetched is not the file that is pinned (checksum or size); it was not kept.
    Refused(String),
}

/// The folder that holds the pinned tools; first on the PATH of `winetricks`.
pub fn tools_bin(paths: &Paths) -> PathBuf {
    paths.native_dir().join("wine").join("tools").join("bin")
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A way to fetch `url`, at most `max` bytes: the answer is the bytes, unchecked.
pub type Fetch<'a> = &'a dyn Fn(&str, u64) -> Result<Vec<u8>, String>;

/// The real fetch: one anonymous request, the size cap enforced while reading.
#[cfg_attr(test, allow(dead_code))] // tests use a fake fetch, never the network
pub fn http_fetch(url: &str, max: u64) -> Result<Vec<u8>, String> {
    let mut resp = ureq::get(url)
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let mut bytes = Vec::new();
    resp.body_mut()
        .as_reader()
        .take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("download failed: {e}"))?;
    Ok(bytes)
}

/// Make sure the pinned cabextract is in the tools folder. `system` says whether the computer has
/// one of its own on the search path: it is only a fallback when the fetch fails.
///
/// Stored and right: done, nothing fetched. Stored and wrong: deleted. Else fetched, size and
/// SHA-256 checked, written under a temporary name and renamed into place (a half-written file
/// is never at the final name).
pub fn ensure_with(
    paths: &Paths,
    pin: Option<&Pin>,
    fetch: Fetch,
    system: &dyn Fn() -> bool,
) -> Result<(), ToolFailure> {
    let Some(pin) = pin else {
        return Err(ToolFailure::Unsupported);
    };
    let dir = tools_bin(paths);
    let file = dir.join("cabextract");
    if file.is_file() {
        if std::fs::read(&file).is_ok_and(|b| hex(&b) == pin.sha256) {
            return Ok(());
        }
        let _ = std::fs::remove_file(&file);
    }
    let max = pin.max_bytes.min(MAX_BYTES);
    let bytes = match fetch(pin.url, max) {
        Ok(b) => b,
        Err(_) if system() => return Ok(()),
        Err(e) => return Err(ToolFailure::Download(e)),
    };
    if bytes.len() as u64 > max {
        return Err(ToolFailure::Refused(
            "the download is bigger than it should be".into(),
        ));
    }
    let digest = hex(&bytes);
    if digest != pin.sha256 {
        return Err(ToolFailure::Refused(format!(
            "not the file expected (SHA-256 {digest})"
        )));
    }
    write_executable(&dir, &file, &bytes).map_err(ToolFailure::Download)
}

fn write_executable(dir: &Path, file: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = dir.join(".cabextract.part");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())
}

/// `ensure_with` for this computer: the real pin, the real fetch, the real search path.
#[cfg_attr(test, allow(dead_code))]
pub fn ensure(paths: &Paths) -> Result<(), ToolFailure> {
    ensure_with(paths, CABEXTRACT_PIN.as_ref(), &http_fetch, &|| {
        super::native_installer::find_tool("cabextract").is_some()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn temp(name: &str) -> (PathBuf, Paths) {
        let d = std::env::temp_dir().join(format!("vuretro-cab-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let paths = Paths::new(d.join("data").to_str().unwrap());
        (d, paths)
    }

    const BODY: &[u8] = b"#!/bin/sh\necho fake cabextract\n";

    /// A pin over `BODY`: test values only, not the real tool.
    fn test_pin() -> Pin {
        let sha: &'static str = Box::leak(hex(BODY).into_boxed_str());
        Pin {
            url: "https://example.invalid/cabextract",
            sha256: sha,
            max_bytes: 1024,
        }
    }

    #[test]
    fn the_pin_is_the_published_release_on_macos_and_nothing_elsewhere() {
        #[cfg(target_os = "macos")]
        {
            let pin = CABEXTRACT_PIN.as_ref().expect("pinned on macOS");
            assert_eq!(
                pin.url,
                "https://github.com/vunguyenvu35/vuretro/releases/download/tools-cabextract-1.12/cabextract-1.12-macos-universal"
            );
            assert_eq!(
                pin.sha256,
                "6eae609f414527523dd9f151df9ae01e45013ee245eb4c78eee08af6fa94093c"
            );
            assert_eq!(pin.sha256.len(), 64);
            assert!(pin.url.starts_with("https://"));
            // the published file is 220,384 bytes: it fits the cap, with room, under the hard cap
            assert!(pin.max_bytes > 220_384 && pin.max_bytes <= MAX_BYTES);
        }
        #[cfg(not(target_os = "macos"))]
        assert!(CABEXTRACT_PIN.is_none());
    }

    #[test]
    fn with_no_pin_the_step_is_unsupported_and_fetches_nothing() {
        let (d, paths) = temp("unsupported");
        let calls = Cell::new(0);
        let fetch = |_: &str, _: u64| {
            calls.set(calls.get() + 1);
            Ok(BODY.to_vec())
        };
        assert_eq!(
            ensure_with(&paths, None, &fetch, &|| false),
            Err(ToolFailure::Unsupported)
        );
        assert_eq!(calls.get(), 0);
        assert!(!tools_bin(&paths).exists());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn an_absent_tool_is_fetched_once_and_ends_executable_in_the_tools_folder() {
        let (d, paths) = temp("absent");
        let pin = test_pin();
        let calls = Cell::new(0);
        let fetch = |url: &str, max: u64| {
            calls.set(calls.get() + 1);
            assert_eq!(url, pin.url);
            assert_eq!(max, 1024);
            Ok(BODY.to_vec())
        };
        ensure_with(&paths, Some(&pin), &fetch, &|| false).unwrap();
        assert_eq!(calls.get(), 1);
        let file = tools_bin(&paths).join("cabextract");
        assert_eq!(std::fs::read(&file).unwrap(), BODY);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&file).unwrap().permissions().mode() & 0o111,
                0o111
            );
        }
        assert!(!tools_bin(&paths).join(".cabextract.part").exists());
        // present and right: not fetched again
        ensure_with(&paths, Some(&pin), &fetch, &|| false).unwrap();
        assert_eq!(calls.get(), 1);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_wrong_checksum_is_refused_and_nothing_is_left_at_the_final_name() {
        let (d, paths) = temp("refused");
        let pin = test_pin();
        let fetch = |_: &str, _: u64| Ok(b"something else".to_vec());
        let err = ensure_with(&paths, Some(&pin), &fetch, &|| false).unwrap_err();
        assert!(matches!(err, ToolFailure::Refused(_)), "{err:?}");
        assert!(!tools_bin(&paths).join("cabextract").exists());
        // even when the computer has its own: a refused file is not a fetch failure
        let err = ensure_with(&paths, Some(&pin), &fetch, &|| true).unwrap_err();
        assert!(matches!(err, ToolFailure::Refused(_)), "{err:?}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_file_over_the_size_cap_is_refused() {
        let (d, paths) = temp("big");
        let pin = test_pin();
        let fetch = |_: &str, _: u64| Ok(vec![0u8; 2048]);
        let err = ensure_with(&paths, Some(&pin), &fetch, &|| false).unwrap_err();
        assert!(matches!(err, ToolFailure::Refused(_)), "{err:?}");
        assert!(!tools_bin(&paths).join("cabextract").exists());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_fetch_error_is_a_download_failure_unless_the_computer_has_its_own() {
        let (d, paths) = temp("offline");
        let pin = test_pin();
        let fetch = |_: &str, _: u64| Err("no network".to_string());
        assert_eq!(
            ensure_with(&paths, Some(&pin), &fetch, &|| false),
            Err(ToolFailure::Download("no network".into()))
        );
        assert!(ensure_with(&paths, Some(&pin), &fetch, &|| true).is_ok());
        assert!(!tools_bin(&paths).join("cabextract").exists());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_damaged_stored_file_is_deleted_and_fetched_again_or_refused() {
        let (d, paths) = temp("damaged");
        let pin = test_pin();
        let file = tools_bin(&paths).join("cabextract");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, b"damaged").unwrap();
        let fetch = |_: &str, _: u64| Ok(BODY.to_vec());
        ensure_with(&paths, Some(&pin), &fetch, &|| false).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), BODY);
        std::fs::write(&file, b"damaged again").unwrap();
        let bad = |_: &str, _: u64| Ok(b"nope".to_vec());
        assert!(ensure_with(&paths, Some(&pin), &bad, &|| false).is_err());
        assert!(!file.exists(), "a damaged file is never left to be run");
        std::fs::remove_dir_all(d).unwrap();
    }
}
