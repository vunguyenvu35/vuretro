---
id: TEST-SEC-AUDIT-1.3-step1-r2
status: final
date: 2026-12-28
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-28-handoff-SEC-AUDIT-1.3-r2.md; docs/03-design/SEC-AUDIT-1.3/tech-design.md (section 13); docs/01-business-analysis/spec/data-files.md; docs/01-business-analysis/spec/pc-game-removal.md
links: SEC-AUDIT-1.3; SEC-AUDIT-1.2; docs/05-quality/reports/tester/2026-12-28-test-SEC-AUDIT-1.3-step1-r1.md
---
Role: tester

# Test report: SEC-AUDIT-1.3 with 1.2, step 1 (runs E1 to E3b) r2
- Covers: code `6b067fb`, head `f1e2672` (after the code only the handoff and the context note), with `main` `219bf81` in it. Tested on a clean `git archive` of `f1e2672`. Worktree clean at the start
- 2026-12-28 23:59 to 2026-12-29 00:16 (estimate 35 minutes). macOS (Darwin 27.2.0), made-up data

## 1. Verdict: PASS
D1 to D4 are fixed and D5 is accepted in the spec. No blocker or major defect is open. One new minor defect, D6.

## 2. Checks (scope from `git diff --name-only 219bf81`: `crates/library` and docs)
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| `cargo test -p vuretro-library` | run: lib 758 passed, 21 ignored; `data_files` 25 passed, 1 ignored; `kept_games` 16 passed; `macro_keys` 16 passed |
| clippy `-D warnings`, library and runner, all targets | run: clean |
| `cargo test -p vuretro-runner` | run: 73 and 5 passed, 2 ignored |
| src-tauri `cargo check`, `cargo test` | run: ok; 41 passed |
| Time budget, release, 2,000 games, load about 14 | run, p95: save 4.9 ms (20), good load 6.9 ms (30), damaged load 31.9 ms (200) |
| New tests of `data_files` and `kept_games` on the code of r1 | run: all 6 fail, the older ones pass |
| New tests in `store.rs`, `storage.rs`, `wine_installer.rs` without the code | skipped: they live in the changed files; the same behaviour was tried by my own cases |
| Breaking the new code | skipped: the Engineer made 10 breaks; not repeated |
| src-tauri clippy, npm, ui-shots | skipped: nothing changed there |
| `scripts/smoke.sh`, the app, Steam, Wine | skipped: forbidden for this run |
| Full suite | skipped: only on "test all" |

## 3. The defects of r1
| Defect | Result | Seen |
|---|---|---|
| D1 | fixed | Both files behind links to a disk that is away: unchanged after it is back and after many saves; the next start loads all and saves. A plain file that appears later is unchanged. A first start, a file deleted by hand, and a restore on a first start save as normal, with no log line |
| D2 | fixed | Restore killed at 19 points: both files always whole, settings never new while the library is old, nothing offered after two new starts, the same restore works afterwards. No marks: nothing at all is changed |
| D3 | fixed | Link moved to a subfolder without marks: nothing offered, Clean refused, the save is there |
| D4 | fixed as designed | The message says that the folder may hold saves and where it is. The name stays blocked until step 2 |
| D5 | accepted by the TA (03d) | as in r1, with a copy |

**Restore on a disk that fills up** (24 MB images, APFS, HFS+, ExFAT; 0 KB to 6 MB left): in all 18 failing cases both files are the old ones, no temporary file stays, nothing is offered after a new start. With enough room it works.

## 4. New defect
### D6, minor: a linked folder whose save failed is lost at the next start, and its game is then offered for cleaning
- **Steps:** `settings.json` cannot be written (read-only, or it appeared after the start). Link a folder with `Road Rash` and play it. Close and start again. Open Disk space.
- **Seen:** `road-rash` is offered, no mark. In the first run nothing is offered.
- **Expected:** not offered, by the title of REQ-DATA-19. No criterion covers it: for the BA and the TA.
- **Cause (read):** the file on the disk is healthy and names no folder, so no marks are due.
- **Why minor:** every save of the settings must fail for the whole run, and the person must press Clean and confirm. `main` does the same for a read-only file; for a file that appears after the start it is new, the price of the fix of D1.
- The failed save is only in the log until step 2, which makes this case less likely.

## 5. Requirements
REQ-DATA-01 to 15: PASS (06b, 06c and 03d included). REQ-DATA-19a to 19l: PASS. REQ-LO-01 exception, REQ-LO-06 with R15, N23 to N29: PASS. REQ-DATA-16, 17, 18, 20: step 2, not tested.

## 6. Other cases
- **Ordinary folders:** Clean of a left-behind folder with links to the outside, a dead link and a read-only file works, and the outside is untouched. "Remove from library" deletes the folder, marked or not.
- **Regression of r1, all green:** 4,145 damaged files, 15 older shapes, 14 kill cases of a save, 80 random kills (34 after a finished save), kill between marks, full disks, a read-only folder, 800 loads during saves, 150 random orders of events, private copies and log.

**What Disk space costs** (release, load up to 25, median of 9):
| Linked folder | The new scan | The whole report, as the app asks for it |
|---|---|---|
| 5,000 files, 101 Windows games | 71 ms | 0.7 s |
| 20,000 files, 401 Windows games | 343 ms | 13.2 s |

The new scan is a small part. The rest is older: `scan_all` in `service.rs` compares every file with all files before it (read, not profiled), and the library page uses it too. For the backlog.

**Seen, not of this item:** a restore still writes the saves in place, so one that fails can leave a save of the person cut off (by reading; the safety zip has the old one, but the error does not say so). For the backlog.

## 7. Not verified, and a mistake of mine
- **Not run:** Windows and Linux (R15 there was not even compiled), a power cut, a network folder, the real app and its pages, a real library, two app processes, files with access lists.
- **My mistake:** the first ExFAT image was not attached, and my script did not check. For about two minutes the test filled the Mac's own disk, from about 309 GB free down to 123 GB at the lowest I saw. I stopped it and removed the file; 297 GB were free afterwards. The disk was never full. The case was run again with a check of the disk's size.

## 8. Recommendation
Merge step 1. A build with step 1 only needs the sentence of the design, section 4, in its notes. D6 to the BA and the TA, best with step 2.
