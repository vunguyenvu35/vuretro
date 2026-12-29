---
id: TEST-SEC-AUDIT-1.3-STEP2-R1
status: final
date: 2026-12-29
author-role: tester
sources: the Tester's hand-back of 2026-12-29, filed word for word by the PM
links: docs/04-wbs/backlog.md (SEC-AUDIT-1.3, SEC-AUDIT-1.2, TEST-REAL-HOME-1); docs/01-business-analysis/spec/data-files.md
---
Role: tester

# Test report: SEC-AUDIT-1.3 step 2, round 1

Model: Claude Sonnet 5.6 (`claude-sonnet-5-6`). Child agents and `test-runner`: none. Run on this Mac only, 2026-12-29, 20:53 to 21:15.

## 1. Verdict: PASS

Tree: head `3d42bfeb` (code head `361fcde5`), with main `307a46e3` merged in; page key `5fb2003dd4d5bb11`, sha256 `53fc3695...36e0`. There is no blocker or major defect, one minor defect and two observations.

**One limit the PM must see before merging.** Closing the real app was not run: by the menu, by the window, from the Dock, at logout or at an update restart. My task said not to start the real app. REQ-DATA-20a and 20c and tech-design 14.6 (V2) name real closing, so that part is **not verified**. It is covered only by unit tests, a source-reading test and my reading of the code. The PASS does not cover it. I recommend one real-app run with a made-up data folder before a build is handed over.

## 2. Criteria

| Criterion | Result | Evidence |
|---|---|---|
| REQ-DATA-16a to 16f | PASS | `data_health` tests; dataNotices tests; my p5: no copy gives `copied:false` and no path; the later copy holds the exact damaged bytes; break B4 caught |
| 17a, 17b | PASS | Backend and page tests; pictures of the unreadable and away states |
| 18a to 18f | PASS | Backend and page tests; my p3 (both files fail, the try fails, then works) and p5 (no copy, no save, reason `CannotWrite`). A full disk was not made for real |
| 20a, 20b | PASS at the store and the glue; real closing not run | My p3: the try writes both files and clears both notices. `every_way_out_tries_once_more_to_save`; N19 |
| 20c, 20d | PASS at the store; real closing not run | My p4: `data.log` made a FIFO so that the try hangs; `retry_within(2 s)` returned after 2.08 s and the data file was written. The `LastTry` tests cover "made once" |
| 20e | PASS | My p1: both saves failed, then a real backup restore through `App`, then the last try. Both files equal the restored ones. Break B1 caught. A restore that stops halfway is DEF-SEC13S2-01 |
| 21a, 21b | PASS | N30 to N37; my p6 (link changed twice and removed while unwritable, restart while still unwritable, third start: not offered, Clean refused, folder marked); p7; breaks B2 and B3 caught |
| 21c | PASS | N16, N34 |
| Note removed only after the marks are made | PASS | My p7: a game folder that cannot be marked keeps the note through a restart and a later save; once it can be marked, it is marked and the note goes. B3 caught |
| VDN-1 to VDN-20 | PASS | 73 measured scenarios `ok`, 0 failed; page tests; VDN-9 and VDN-15 measured by my probe: the card appeared 0 ms after the first tiles; on Home only the Steam card shows and L1 comes after its X; in the Library both show without overlap |
| TEST-REAL-HOME-1 | PASS | The test that read real games is now `#[ignore]` and needs `VURETRO_TEST_PC_GAMES`. I searched for HOME, `BaseDirs`, `ProjectDirs` and `system_paths`: no test that runs by itself reads a person's files. The others are `#[ignore]` or use HOME only as a string; `gptk::auto_import` returns early under `cfg!(test)`; the runner tests set a temporary HOME |

"Closing after a restore must not write old values" holds for a restore that succeeds. "A copy is kept" and the reason were told only when true in every case I tried.

### Pictures against the mockup
I compared six with `mockup/board.png`: notMarked at 1280x800; relink with notMarked and both files unreadable at 720x640; settings unreadable and relink on Home at 1000x640; both files away on Home without games at 1000x640. Layout, words, row label and button match. The longest texts fit without scrolling and cover no button.

### The two wordings for the Designer
1. **Two damage cards, settings before library.** This follows the last bullet of spec section 3 literally ("then settings before library"). No change needed.
2. **The toast "Your changes are saved now." while the other file still waits.** It does what VDN-13 asks, so it is not a defect. The sentence says more than is true, though. In the worst case the person has closed the card saying that settings changes are not kept, the library is then saved, and the toast says their changes are saved. I recommend that the Designer name the file (for example "Your library changes are saved now."). This is not needed for the merge. I read this case in the code and the spec, and did not take a picture of it.

## 3. Defects

### DEF-SEC13S2-01, minor (the PM gives the number)
**A restore that stops halfway, then the try at closing, writes the old waiting values over the library that was already restored.**

Steps (reproduced with the real `App`, `JsonStore` and `ZipBackup` on made-up files):
1. Make a backup.
2. Lock `library.json` (`chflags uchg`) and change a favorite. The save fails and waits.
3. Unlock it, lock `settings.json`, and restore the backup.
4. The restore returns "cannot write .../settings.json". The library on disk is already the restored one.
5. Unlock it and run the last try, as at closing.

Actual: `library.json` holds the waiting value from before the restore. Expected (design 14.3): an old value is never written over a restored file.

Why minor: the person is told that the restore failed; memory and the page still show that value; the backup can be restored again. By reading, main already writes memory over that file at the next library change; step 2 adds the try at closing and the try after the other file saves. REQ-DATA-20e covers only a restore whose files were loaded. Suggested for the backlog: reload, or drop what waits, also when a restore fails after writing.

### Observations (not defects)
- On Home at 1000x640, the relink card with notMarked starts at y 310 and covers the bottom of the game's line "Neo Geo · Last played 2 h ago". No criterion names that line (VDN-6 names Play, "…", the panel and the shelf frame). For the Designer.
- TEST-REAL-HOME-1 has no line in `docs/04-wbs/backlog.md` on this branch. For the PM.

## 4. Checks

| Check | Result |
|---|---|
| `git status` of the worktree, head, main | run: clean, `3d42bfeb`, `307a46e3`, at start and end |
| `git diff --stat main...HEAD` | run: 62 files; scope is library, src-tauri, ui, scripts |
| Handoff's Rust command on my own `git archive` extract, under the lock, temporary HOME | run: exit through to the end. fmt ok (both workspaces); clippy `-D warnings` clean (a C warning from the `minifb` build only); src-tauri 98 passed; library 1,085 passed, 32 ignored; runner 136 passed, 4 ignored. Same as the handoff |
| `tools/build-once.sh get` | run: REUSED, key and sha as in the handoff. It prints that `node_modules/.package-lock.json` is missing in the worktree (known) |
| Touched page tests (handoff command), in the worktree | run: 403 passed, 0 failed. Run outside the lock (about 4 s) |
| All data scenarios, under the lock: Library 1280x800 and 720x640, Home 1280x800, 1000x640, 1920x1080 | run: 73 `ok`, 0 failed. `home:data-playing` at 1280x800 only |
| First single picture | run: ok, outside the lock. No `SecurityAgent` before or after any picture run; no prompt |
| My probes p1 to p7 (extract only) | run: all behaved as above; p2 shows the defect |
| My VDN-9 and VDN-15 probe (copy of the script in the extract) | run: ok, see section 2 |
| Older shared-card scenarios (`quick-exit`, `home:empty`, `library:steam-opening:*`) | skipped: the engineer ran them; my limit. The two that the handoff says fail on main too were not rechecked |
| Whole page suite, whole workspace | skipped: scoped testing (CD-006) |
| Ignored tests | skipped: on instruction |
| `npm run build` | skipped: the stored page for this key was used |
| CI | skipped: off |

Mistakes in my own probes, all corrected: p4 left a blocked thread that held the log lock, so p5 hung and I ended my own test binary by its pid; the first p6 and p7 marked the game folder before the case began, so they were redone.

## 5. Breaks (5 of 5 caught, extract only)

| Break | Caught by |
|---|---|
| B1: a load no longer drops what waits | `the_last_try_never_writes_old_values_over_restored_files`, `nor_does_the_next_save_of_the_other_file` |
| B2: Clean ignores the note | `a_link_that_was_not_saved_does_not_offer_its_games` and one more |
| B3: the note is removed before the marks | `a_start_that_cannot_mark_leaves_the_note_for_the_next_one` |
| B4: the page claims a copy when there is none | N5, VDN-4 |
| B5: the toast shows during a restore | VDN-12 |

## 6. Not verified
- The real app: every way of closing it, the `data-notice` event reaching the page, Show in folder in Finder. By reading, all writes finish before the event is sent, so a slow event at quit could cost up to 2 s but no data.
- A really full disk, a hanging network or removed drive, a screen reader, a pad, Windows and Linux, two app processes.
- The real data folder was not read, listed or touched.

## 7. State left behind
- Worktree unchanged and clean; nothing committed.
- My extract, logs and pictures are in `/private/tmp/claude-501/s/837890841234/scratchpad/t.eir5P3`.
- Temporary folders from my ended or failed probe runs may remain under `$TMPDIR` (made-up data; one may hold a folder with mode 0555).
- No process of mine is running. One Electron process of another session (`Alphodos Vault`) was running and I left it.
- **For the PM, shared Cargo target.** My three Rust breaks were built into `.claude/cargo-target/root`. The Engineer's job in the worktree `backup-skipped` took the lock at 21:12:33, after my break run and before I rebuilt from the clean code. If that job used this target folder without touching its sources first, it may have linked `vuretro-library` built from my broken source. Its results should then be run again with the sources touched. I rebuilt the library and runner tests from the clean extract afterwards.
