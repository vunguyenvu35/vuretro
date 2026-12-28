---
id: TEST-SEC-AUDIT-1.3-step1-r1
status: final
date: 2026-12-28
author-role: tester
sources: docs/01-business-analysis/spec/data-files.md; docs/01-business-analysis/spec/pc-game-removal.md; docs/03-design/SEC-AUDIT-1.3/tech-design.md; docs/08-implementation/reports/engineer/2026-12-28-handoff-SEC-AUDIT-1.3-r1.md
links: SEC-AUDIT-1.3; SEC-AUDIT-1.2; docs/04-wbs/context/SEC-AUDIT-1.3.md
---
Role: tester

# Test report: SEC-AUDIT-1.3 with 1.2, step 1 (runs E1 to E3) r1
- Covers: code `bddaab2`, branch head `53edc76` (after the code only the handoff and the context note), trial merge with local `main` `62ea62f` (newer than `origin/main` `f9d8ffd`): `d3a5570`, a scratch clone, no conflict
- Date: 2026-12-28, 23:15 to 23:45 (estimate 45 minutes). macOS (Darwin 27.2.0), made-up data in temporary folders. Worktree clean at the start; head as in the handoff

## 1. Verdict: FAIL
Two major defects: in two orders of events a whole library file is lost with no copy, or a Windows game with saves is offered for cleaning. **None of the defects D1 to D3 is new:** the code of `main` does the same in all three cases, so the change makes nothing worse and closes the reported fault. Everything else tested holds.

## 2. Checks (scope from `git diff --name-only`: `crates/library` and docs)
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| `cargo test -p vuretro-library` | run: lib 755 passed, 21 ignored; `data_files` 23 passed, 1 ignored; `kept_games` 12 passed; `macro_keys` 16 passed |
| clippy `-D warnings`, library and runner, all targets | run: clean |
| `cargo test -p vuretro-runner` | run: 73 and 5 passed, 2 ignored |
| src-tauri `cargo check`, `cargo test` | run: ok; 41 passed |
| Time budget, release, 2,000 games, load 16 | run, p95: save 5.5 ms (20), good load 8.8 ms (30), damaged load 35.9 ms (200) |
| New tests on the code of `main` | run: 33 of 35 integration tests fail; `no_file_at_all_leaves_no_trace` and `with_healthy_settings_a_folder_left_behind_is_cleaned_as_before` pass, as the handoff says |
| New unit tests in `safe_file.rs` and `store.rs` without the code | skipped: they live in the changed files; checked by breaking the code instead |
| src-tauri clippy | skipped: no file changed there |
| npm, ui-shots | skipped: no page change |
| `scripts/smoke.sh`, the app, Steam, Wine | skipped: forbidden for this run |
| Full suite | skipped: only on "test all" |

**A false red on the way.** The first two library runs of the merged code failed: one because another agent had edited my clone (section 6), one because I built the old code at the same time in the same target folder and the tests were linked with it. Both were thrown away. The results above come from a run alone, after touching all sources.

**Breaking the code.** 16 breaks, 15 caught. The survivor (the read-only check in `replace` taken out) changes nothing: opening the file for writing refuses too.

**The three changed tests**
| Test | Judgement |
|---|---|
| N13 | Right, not made easier. After a new start the healthy file names the link, so `road-rash` is known and `old-game`, which no game uses, is offered as REQ-DATA-19g asks. In the same run nothing is offered, still asserted. Four breaks make it fail (marks ignored, change of link not seen, second check off, second check half off) |
| N3 | Right. Loading once first keeps the count about the save line only; expected values unchanged |
| Clock set back | Stronger: it fails when the oldest copy is not spared |

## 3. Defects
Numbers DEF-NNN are for the PM to give; no separate files, as instructed.

### D1, major: a file behind a link that is away at the start is written over with nothing, and no copy is made
- **Steps:** `library.json` is a link to a file on a disk that is not there. Start the app. Connect the disk. Mark a favorite.
- **Expected:** the file is unchanged or copied first (REQ-DATA-06a; "The file cannot be opened: the file, untouched"; links are supported by 11c).
- **Actual:** the file holds only the new favorite. No copy, and the start writes no log line. While the disk is away the save fails as it should.
- **Cause (read):** a link that leads nowhere reads as `NotFound`, so `read_and_copy` in `store.rs` sets `Clean`. The same happens with a plain file that appears after the load, for example put there by a sync tool (tried: lost, no copy).
- **Test to add:** `link_that_comes_back_between_load_and_save`; also for a file that was missing at the load and is there at the save.
- **Why major:** the whole file is lost for good. It needs a linked file, so it is rare.

### D2, major: after a restore that fails halfway, a new start offers the linked Windows games for cleaning
- **Steps:** a folder with `Road Rash` is linked. Restore a backup without that link whose later entry is damaged. The restore reports an error. Start the app again. Open Disk space.
- **Expected:** `road-rash` is marked and not offered (REQ-DATA-19e, REQ-LO-01 exception).
- **Actual:** offered, no mark. In the run of the restore nothing is offered.
- **Cause (read):** the restore puts `settings.json` in place first; on an error `restore_backup` in `service.rs` returns before the settings are loaded again, so no marks are made. A full disk or a kill during the restore should end the same way (not tried).
- **Not the gap the spec states:** that one is about marks that cannot be made. Here they could.
- **Test to add:** `a_restore_that_fails_halfway`. The fix may touch `service.rs` or the restore, which the design leaves out of step 1: for the TA.
- **Why major:** Clean deletes the saves. The person must still press Clean and confirm.

### D3, minor: marks fail and the link moves to a folder inside the old one: the old games are offered
- **Steps:** link `linked`, with `Road Rash` in it. Make the game folder read-only, so no mark can be made. Link `linked/sub`. Open Disk space.
- **Expected:** nothing is offered (REQ-DATA-19d).
- **Actual:** `road-rash` is offered. Clean ends with "Permission denied", **but the save inside is already deleted**.
- **Cause (read):** `if_complete` takes one game below the linked folder as proof that all its games are in the list; the games of `sub` are below it.
- **Why minor:** it needs a locked game folder and a link to a subfolder. On the full disks tried the empty mark could still be made.

### D4, minor: the name of a marked folder is blocked, and the app has no way to free it
- Unlink a folder with `Road Rash`, then install a game named "Road Rash": "A game named "Road Rash" is there already: choose another name". Clean refuses it, and the library has no entry to remove.
- Before this change Clean freed the name. The spec tells only of the disk room this costs. The message does not say why, or where the folder is.
- Way out: another name, or deleting the folder by hand. For the BA: accept it and write it down, or change the message.

### D5, trivial: three kinds of one bad value still cost the whole file
A number too large (`1e999`), a half character (`"\ud800"`) and nesting deeper than about 125 levels are refused by the JSON reader as a whole. A copy is kept, so nothing is lost for good. For the BA: R3 or the table "One value is damaged".

## 4. Requirements (at `bddaab2`, merged)
| Requirement | Result | Requirement | Result |
|---|---|---|---|
| REQ-DATA-01 | PASS | REQ-DATA-09 | PASS |
| REQ-DATA-02 | PASS (D5 noted) | REQ-DATA-10 | PASS |
| REQ-DATA-03 | PASS | REQ-DATA-11 | PASS |
| REQ-DATA-04 | PASS for 04a to 04e | REQ-DATA-12 | PASS |
| REQ-DATA-05 | PASS | REQ-DATA-13 | PASS |
| **REQ-DATA-06** | **FAIL (D1)** | REQ-DATA-14 | PASS |
| REQ-DATA-07 | PASS | REQ-DATA-15 | PASS |
| REQ-DATA-08 | PASS | **REQ-DATA-19** | **FAIL: 19d (D3), 19e (D2)**; 19a, b, c, f, g, h, i PASS |

REQ-LO-01, exception: FAIL through D2 and D3. REQ-DATA-16, 17, 18 and 20 belong to step 2: not tested.

## 5. Cases of my own
| Case | Result |
|---|---|
| Both files cut at every length (870 files) | always copied before the save; only the two whole files make no copy |
| Every byte changed in up to five ways (2,802 files) | 2,649 copied; in the other 153 every value was read. No panic, no hang |
| Eleven values at every place (473 files) | only the field that was hit is lost |
| 15 older sets of fields, from the history of `model.rs` | nothing lost, no copy. The repository has no real old file as a fixture, only text in tests |
| Nesting up to 2,000,000; a text of 50 MB; a million bad tags; 200,000 bad entries | no crash; at most 6.7 s in a debug build |
| `kill -9` at 10 points of a save and a copy, 14 cases | the old or the new file, whole; a whole copy after the next start |
| `kill -9` at random, twice 80 times | always one whole version. Only 22 and 10 of the runs had finished a save before the kill. Up to 23 temporary files stay for a day |
| `kill -9` between two marks, and between marks and save | nothing offered |
| Full disk images, 24 MB: HFS+, APFS, ExFAT (removed again) | old and damaged files whole, no temporary file, the next save works and copies first |
| Read-only data folder; loads during saves (800) | file unchanged; every load whole |
| 150 random orders of 8 events (link, unlink, second folder, settings lost or damaged, library damaged, backup, restore, restart) | a game of a folder that was linked is never offered |
| "Remove from library" of a marked game | deletes its folder |
| Private data | copies 0600, folder 0700; the log has file names, counts and error kinds only |

Seen, not a defect of this item: a new `settings.json` is 0644 and holds the ScreenScraper password (SEC-AUDIT-1.1). A key that occurs twice loses the first value with no copy (a limit the design states).

## 6. Not verified, and a mistake of mine
- **Not run:** Windows, Linux, a power cut, a network folder, the real app and its Disk space page, a real library, two app processes, a kill during a restore.
- **By reading only:** the causes in section 3.
- **My mistake:** at 23:16:37 I deleted `scratchpad/m`, a clone of another Tester (STEAM-STARTING-1), and wrote over `scratchpad/env.sh`, without looking first. Their finished results were written before that (23:16:03). At 23:18:07 they edited my clone in its place; anything they built from `scratchpad/m` after 23:16:37 is not of their code. A note and their edit are in the scratchpad (`m-DELETED-*`).

## 7. Recommendation
Fix D1 and D2 with a test each, D3 with them if it is small; D4 and D5 to the BA. For r2 the three tests, `data_files`, `kept_games` and the scoped checks are enough. If the PM wants the merge earlier because `main` is worse today, that is a decision for the user, not a PASS.
