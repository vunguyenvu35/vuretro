//! The app's own lines in `logs/steam-setup.log` and `logs/steam.log` (written, never read here).
//! They hold steps and plain reasons only: no account, no credential (REQ-STEAM-08).

use std::io::Write;
use std::path::Path;

/// The most `steam-setup.log` keeps (as `winetricks.out`, ADR-005): a bigger one is emptied when a
/// setup starts.
pub const SETUP_CAP: u64 = 256 << 10;
/// The most `steam.log` keeps: a bigger one is emptied. When Steam starts it is kept as
/// `steam.log.1` (`rotate`).
pub const STEAM_CAP: u64 = 1 << 20;

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Add one line, with the time, to `file`.
pub fn line(file: &Path, text: &str) {
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
    {
        let _ = writeln!(f, "[{}] {}", now(), text);
    }
}

/// Empty `file` when it is bigger than `cap`.
pub fn cap(file: &Path, cap: u64) {
    if std::fs::metadata(file).is_ok_and(|m| m.len() > cap) {
        empty(file);
    }
}

/// Empty `file` (made when it is missing).
pub fn empty(file: &Path) {
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::File::create(file);
}

/// Keep `file` as `<file>.1` (replacing an older one) and start it anew: at a Steam start, so the
/// lines of the run before stay readable (TA r9 test result ruling 3). Each is kept under `cap`.
pub fn rotate(file: &Path, cap: u64) {
    self::cap(file, cap);
    let mut previous = file.as_os_str().to_owned();
    previous.push(".1");
    // nothing to keep (or it cannot be moved): it starts anew all the same
    let _ = std::fs::rename(file, &previous);
    empty(file);
}
