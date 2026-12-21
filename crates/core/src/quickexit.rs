//! A Windows game that closes by itself right after it starts (PC-QUICKEXIT-1): the rule that says
//! it was a quick exit, the likely cause found next to the game or in the app's own log, and the
//! line the app adds to that log. The rules are pure; the two readers look at one folder's names
//! and the tail of `native.log` only, and never open, run, copy or change a game file.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// A Windows game that ends by itself in less than this was a quick exit (strict: 14.999 s is,
/// 15.000 s is not). Fixed: not a setting (REQ-QEXIT-01).
pub const QUICK_EXIT: Duration = Duration::from_secs(15);

/// The files that mark an OnlineFix release, compared without regard to ASCII case
/// (REQ-QEXIT-04, RULE-WINE-11).
pub const ONLINEFIX_NAMES: &[&str] = &["OnlineFix.dll", "OnlineFix.ini"];

/// What the Steam API prints when it cannot reach the Steam client (REQ-QEXIT-05).
pub const STEAM_MARKER: &[u8] = b"[S_API FAIL]";

/// How much of the end of the log is searched for the marker.
pub const MARKER_TAIL: u64 = 2 * 1024 * 1024;

/// How many entries of the program folder are looked at, at most.
const MAX_ENTRIES: usize = 4096;
/// How many matching names are kept, at most.
const MAX_FILES: usize = 4;

/// The likely cause of a quick exit: one, the OnlineFix files first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cause {
    /// OnlineFix files next to the game: their names as on disk, sorted, at most four.
    OnlineFix(Vec<String>),
    /// The game could not reach the Steam client (the marker is in the log).
    SteamClient,
    Unknown,
}

/// A quick exit, as the watcher found it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickExit {
    /// The library key of the game (the path the page asked to launch).
    pub game: String,
    /// The run time, rounded down to whole seconds.
    pub run_secs: u64,
    pub cause: Cause,
    /// The log of that launch, with the app's line at its end.
    pub log: PathBuf,
}

/// Whether a run of `run` that the person did (`stopped`) or did not end was a quick exit.
pub fn is_quick(_run: Duration, _stopped: bool, _threshold: Duration) -> bool {
    todo!()
}

/// The names of the files in `dir` (not in its sub-folders); directories and names that are not
/// UTF-8 are left out. A folder that cannot be read has none.
pub fn list_names(_dir: &Path) -> Vec<String> {
    todo!()
}

/// Whether the last [`MARKER_TAIL`] bytes of `log` hold [`STEAM_MARKER`]. A missing log has not.
pub fn tail_has_marker(_log: &Path) -> bool {
    todo!()
}

/// The one cause for the names found next to the game and the marker of the log.
pub fn cause(_names: &[String], _marker: bool) -> Cause {
    todo!()
}

/// Look at the program folder and the log of the launch: [`list_names`], [`tail_has_marker`],
/// [`cause`].
pub fn inspect(_program_dir: &Path, _log: &Path) -> Cause {
    todo!()
}

/// The line the app adds at the end of the log after a quick exit (REQ-QEXIT-09).
pub fn log_line(_run: Duration, _code: Option<i32>, _cause: &Cause) -> String {
    todo!()
}

/// Add [`log_line`] and a line break at the end of `log` (made when it is missing; the folder is
/// not made).
pub fn append_line(_log: &Path, _line: &str) -> std::io::Result<()> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const T: Duration = QUICK_EXIT;
    /// Whose status the line names: Wine's, except on Windows where the game runs without it.
    const STATUS: &str = if cfg!(windows) {
        "exit status"
    } else {
        "wine exit status"
    };

    /// An empty temporary folder for one test.
    fn folder(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vuretro-qx-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A program folder with empty files (and folders, names ending in `/`) of these names.
    fn program_folder(tag: &str, entries: &[&str]) -> PathBuf {
        let dir = folder(tag);
        for e in entries {
            if let Some(d) = e.strip_suffix('/') {
                std::fs::create_dir_all(dir.join(d)).unwrap();
            } else {
                let p = dir.join(e);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, b"").unwrap();
            }
        }
        dir
    }

    fn found(tag: &str, entries: &[&str]) -> Cause {
        let dir = program_folder(tag, entries);
        let c = cause(&list_names(&dir), false);
        std::fs::remove_dir_all(dir).unwrap();
        c
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    // ---- tech design 10 row 1 (REQ-QEXIT-01, -02) ----

    #[test]
    fn a_run_under_fifteen_seconds_is_quick_at_millisecond_precision() {
        for ms in [0, 4_000, 14_999] {
            assert!(is_quick(Duration::from_millis(ms), false, T), "{ms} ms");
        }
        for ms in [15_000, 16_000, 3_600_000] {
            assert!(!is_quick(Duration::from_millis(ms), false, T), "{ms} ms");
        }
        assert_eq!(QUICK_EXIT, Duration::from_millis(15_000));
    }

    #[test]
    fn a_run_the_person_ended_is_never_quick() {
        for ms in [0, 3_000, 14_999, 15_000, 3_600_000] {
            assert!(!is_quick(Duration::from_millis(ms), true, T), "{ms} ms");
        }
    }

    // ---- row 2 (REQ-QEXIT-03, tech design 6): the status is recorded only ----

    #[test]
    fn the_exit_status_takes_no_part_in_the_rule_and_is_only_written_in_the_line() {
        let run = Duration::from_secs(3);
        for code in [Some(0), Some(9), None] {
            // the rule has no status to look at: the same answer for every status
            assert!(is_quick(run, false, T), "{code:?}");
            // a stop by the app is a SIGKILL (no code): excluded by the stop flag, not the status
            assert!(!is_quick(run, true, T), "{code:?}");
            let line = log_line(run, code, &Cause::Unknown);
            let status = code.map_or("not known".to_string(), |c| c.to_string());
            assert!(line.contains(&format!("({STATUS} {status})")), "{line}");
        }
    }

    // ---- row 3 (REQ-QEXIT-04): fixture folders of empty files ----

    #[test]
    fn each_onlinefix_file_alone_is_the_cause() {
        assert_eq!(
            found("dll", &["game.exe", "OnlineFix.dll"]),
            Cause::OnlineFix(names(&["OnlineFix.dll"]))
        );
        assert_eq!(
            found("ini", &["game.exe", "OnlineFix.ini"]),
            Cause::OnlineFix(names(&["OnlineFix.ini"]))
        );
    }

    #[test]
    fn the_names_are_compared_without_case_and_given_as_on_disk() {
        assert_eq!(
            found("case", &["game.exe", "onlinefix.DLL"]),
            Cause::OnlineFix(names(&["onlinefix.DLL"]))
        );
    }

    #[test]
    fn both_files_give_one_cause_with_both_names_sorted() {
        assert_eq!(
            found(
                "both",
                &["OnlineFix.ini", "game.exe", "OnlineFix.dll", "winmm.dll"]
            ),
            Cause::OnlineFix(names(&["OnlineFix.dll", "OnlineFix.ini"]))
        );
    }

    #[test]
    fn other_files_or_other_places_are_not_the_cause() {
        let cases: &[(&str, &[&str])] = &[
            ("steamapi", &["game.exe", "steam_api.dll", "winmm.dll"]),
            ("sub", &["game.exe", "sub/OnlineFix.dll"]),
            ("url", &["game.exe", "OnlineFix.url"]),
            ("x64", &["game.exe", "OnlineFix64.dll"]),
            ("proxy", &["game.exe", "winmm.dll", "dlllist.txt"]),
            ("adir", &["game.exe", "OnlineFix.dll/"]),
        ];
        for (tag, entries) in cases {
            assert_eq!(found(tag, entries), Cause::Unknown, "{entries:?}");
        }
    }

    #[test]
    fn a_folder_that_is_not_there_has_no_names_and_no_error() {
        let gone = std::env::temp_dir().join(format!("vuretro-qx-gone-{}", std::process::id()));
        assert!(list_names(&gone).is_empty());
        assert_eq!(cause(&list_names(&gone), false), Cause::Unknown);
    }

    #[test]
    fn at_most_four_matching_names_are_kept() {
        let list = names(&[
            "onlinefix.ini",
            "OnlineFix.dll",
            "ONLINEFIX.DLL",
            "onlinefix.dll",
            "OnlineFix.ini",
            "game.exe",
        ]);
        let Cause::OnlineFix(files) = cause(&list, false) else {
            panic!("the OnlineFix cause");
        };
        assert_eq!(files.len(), 4);
        let mut sorted = files.clone();
        sorted.sort();
        assert_eq!(files, sorted);
    }

    // ---- row 4 (REQ-QEXIT-05): the marker in the last 2 MiB of the log ----

    fn log_file(tag: &str, text: &[u8]) -> PathBuf {
        let dir = folder(tag);
        let log = dir.join("native.log");
        std::fs::write(&log, text).unwrap();
        log
    }

    #[test]
    fn the_steam_marker_in_the_log_is_the_steam_cause() {
        let log = log_file(
            "marker",
            b"[mvk-info] MoltenVK version 1.2.9\n[S_API FAIL] SteamAPI_Init() failed; no appID found.\n",
        );
        assert!(tail_has_marker(&log));
        let dir = program_folder("marker-dir", &["game.exe"]);
        assert_eq!(inspect(&dir, &log), Cause::SteamClient);
        std::fs::remove_dir_all(log.parent().unwrap()).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_log_of_only_moltenvk_lines_or_no_log_gives_no_cause() {
        let log = log_file(
            "mvk",
            b"[mvk-info] MoltenVK version 1.2.9\n[mvk-info] GPU\n",
        );
        assert!(!tail_has_marker(&log));
        let dir = program_folder("mvk-dir", &["game.exe"]);
        assert_eq!(inspect(&dir, &log), Cause::Unknown);
        assert!(!tail_has_marker(&dir.join("no.log")));
        std::fs::remove_dir_all(log.parent().unwrap()).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn files_and_marker_give_the_onlinefix_cause_once() {
        let log = log_file("fm", b"[S_API FAIL] SteamAPI_Init() failed\n");
        let dir = program_folder("fm-dir", &["game.exe", "OnlineFix.dll", "OnlineFix.ini"]);
        assert_eq!(
            inspect(&dir, &log),
            Cause::OnlineFix(names(&["OnlineFix.dll", "OnlineFix.ini"]))
        );
        assert_eq!(cause(&[], true), Cause::SteamClient);
        std::fs::remove_dir_all(log.parent().unwrap()).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_the_last_two_mebibytes_are_searched() {
        let filler = vec![b'x'; 3 * 1024 * 1024];
        let mut early = b"[S_API FAIL] SteamAPI_Init() failed\n".to_vec();
        early.extend_from_slice(&filler);
        let log = log_file("bound", &early);
        assert!(!tail_has_marker(&log), "the marker is 3 MiB from the end");
        // the same marker within the last 2 MiB is found
        let mut late = filler.clone();
        late.extend_from_slice(b"\n[S_API FAIL] SteamAPI_Init() failed\n");
        late.extend_from_slice(&vec![b'y'; 1024 * 1024]);
        std::fs::write(&log, &late).unwrap();
        assert!(tail_has_marker(&log));
        std::fs::remove_dir_all(log.parent().unwrap()).unwrap();
    }

    // ---- row 5 (REQ-QEXIT-09): the exact line ----

    #[test]
    fn the_line_names_the_seconds_the_status_and_the_cause() {
        let four = Duration::from_millis(4_700);
        assert_eq!(
            log_line(
                four,
                Some(9),
                &Cause::OnlineFix(names(&["OnlineFix.dll", "OnlineFix.ini"]))
            ),
            format!("[vuretro] The game closed by itself 4 s after it started ({STATUS} 9). Likely cause: an OnlineFix release (OnlineFix.dll, OnlineFix.ini next to the game), which needs the Windows Steam client running.")
        );
        assert_eq!(
            log_line(four, Some(0), &Cause::SteamClient),
            format!("[vuretro] The game closed by itself 4 s after it started ({STATUS} 0). Likely cause: the game could not reach the Steam client ([S_API FAIL] in this log).")
        );
        assert_eq!(
            log_line(four, None, &Cause::Unknown),
            format!("[vuretro] The game closed by itself 4 s after it started ({STATUS} not known). No known cause.")
        );
    }

    #[test]
    fn the_line_is_added_at_the_end_of_the_log() {
        let log = log_file("append", b"[mvk-info] one\n");
        append_line(&log, "[vuretro] last").unwrap();
        assert_eq!(
            std::fs::read_to_string(&log).unwrap(),
            "[mvk-info] one\n[vuretro] last\n"
        );
        // a missing log is made; a missing folder is an error, nothing is made
        let dir = log.parent().unwrap().to_path_buf();
        std::fs::remove_file(&log).unwrap();
        append_line(&log, "[vuretro] only").unwrap();
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "[vuretro] only\n");
        assert!(append_line(&dir.join("no/native.log"), "x").is_err());
        assert!(!dir.join("no").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The cost of the check after a quick exit (tech design 7: under 20 ms for 2 000 entries and a
    /// 2 MiB log). Measured, not asserted: run with `-- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn timing_of_the_check_on_a_large_fixture() {
        let dir = folder("timing");
        for i in 0..1998 {
            std::fs::write(dir.join(format!("file{i:04}.dat")), b"").unwrap();
        }
        std::fs::write(dir.join("OnlineFix.dll"), b"").unwrap();
        std::fs::write(dir.join("OnlineFix.ini"), b"").unwrap();
        let logs = folder("timing-log");
        let log = logs.join("native.log");
        let mut f = std::fs::File::create(&log).unwrap();
        let line =
            b"[mvk-info] MoltenVK: a line of the kind the log holds, about eighty bytes long..\n";
        while f.metadata().unwrap().len() < MARKER_TAIL {
            f.write_all(line).unwrap();
        }
        drop(f);
        let mut best = Duration::MAX;
        for _ in 0..5 {
            let at = std::time::Instant::now();
            let c = inspect(&dir, &log);
            append_line(&log, &log_line(Duration::from_secs(4), Some(9), &c)).unwrap();
            best = best.min(at.elapsed());
        }
        println!("quick-exit check (2 000 entries, 2 MiB log): best of 5 = {best:?}");
        std::fs::remove_dir_all(dir).unwrap();
        std::fs::remove_dir_all(logs).unwrap();
    }
}
