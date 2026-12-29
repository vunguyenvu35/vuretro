---
id: TEST-BACKUP-SAVES-SKIPPED-1-R1
status: final
date: 2026-12-29
author-role: tester
sources: the Tester's hand-back of 2026-12-29, filed word for word by the PM
links: docs/04-wbs/backlog.md (BACKUP-SAVES-SKIPPED-1)
---
Role: tester

# Test report: BACKUP-SAVES-SKIPPED-1, round 1

Model: claude-sonnet-5-6 (Sonnet 5.6). Date: 2026-12-29. No child agents and no `test-runner`.

## Verdict: PASS
- Tree tested: head `101d380c` (tree `e16cde93`). Code is `4364340e` (tree `097e7118`). `main` `c8c058c1` is in the head. After the code, only the handoff and the context note changed.
- Page: `tools/build-once.sh get`, key `2211ba665fc12df3`, reused. I did not build the page.
- 0 blocker, 0 major, 1 minor, 1 trivial. This is the first round, with no FAIL.
- PASS covers this Mac only. What could not be run is under "Not verified". Defect D-1 is Linux-only and was found by reading, so the PM may want to raise its priority.
- Time: estimate 35 min (prepare 5, own cases 12, page 10, breaks 8). Actual about 12 min of clock, including the locked run.

## Criteria
| Criterion | Result | Evidence |
|---|---|---|
| REQ-BACKUP-03 (cards) | Not applicable to this item | 03a to 03f are about memory cards, which are not in a backup yet (B2 to B6). Not tested |
| 09a failure leaves the older backup | PASS | Write error after something was already left out, truncated new file, and output folder renamed away: older backup byte for byte the same, no stray file. Existing tests green |
| 09b, 09c, 09f | PASS | Existing tests in the library run |
| 09d, 09g, VBK-17b | PASS | Four incomplete backups beside a complete one gave `(not complete)`, `2`, `3`, `4`, with no earlier file changed. A chosen `y (not complete).zip`, with 2 taken by a file, 3 by a dead link and 4 by a folder, gave `5`. A long non-ASCII name and a link as the chosen name kept their targets unchanged |
| 09e safety copy | PASS | `backups/` as a link, the next 5 names taken by other files and a 6th by a dead link: a refused restore left the list identical, an accepted one added exactly one, the others unchanged. S16 green |
| 10a tell what is left out | PASS (20 s message is the written limit until B5) | 10 obstacles at once, all 10 listed, none extra: locked folder at depth, listable but not searchable folder, unreadable file, `settings.json`, `covers`, dead link, link to a folder, two FIFOs (neither opened), dead-linked `library.json`. Nothing readable: refused, older backup unchanged. See D-1 |
| 10b links, away, not told | PASS | `saves`, `covers` or the whole data folder renamed away mid-work: told as `away`, older backup kept. See observation 1 |
| 10c question lists what is missing | PASS | Damaged, empty, unknown `why`, outside path, negative count and 300,000-byte `missing.json` all gave "0 listed, 1 more" (the "list cannot be read" line). A good list gave 1 and 4. Page line checked for n = 0, 1, 3, 4, 248 and unreadable list |
| 10d restore refused | PASS | 15 cases below, all refused. Data and outside files identical (content, mode, link target); `backups/` held only my own file |
| 10d restore goes on | PASS | Untouched unreadable file, locked folder and dead link; a save now spelled `A.srm`; `config` linked to another folder. Restored, then the safety copy restored the newer state |
| 10e covers | PASS | Unreadable cover refused; S11 and S17 green |
| VBK-17, 18, 19 | PASS | `backup-made`, `backup-question` ok; `backupText.test.js` green |
| VBK-17c | PASS | `backup-times` ok |
| VBK-20 | PASS | `backup-refused` ok; Rust text tests green; texts seen in my refusals match 3c |
| VBK-21 | PASS | made, question, refused ok at 1000 x 640 and 1280 x 800 |
| VBK-21b | PASS | `backup-long` ok at 1000 x 640, by key and D-pad |
| VBK-21c | PASS | `backup-fits` places identical on the old page (`fe6e343a2aa73e72`) and the new one, at both sizes |
| VBK-22 | PASS | `home:backup-line` ok, line 1 whole in the picture |

The 15 refused restores: unreadable save; write-only save; locked folder at depth; folder that cannot be listed; FIFO, folder, dead link or link to outside at the target; linked folder deeper, alive or dead; `saves` leading nowhere; a file where a folder was; unreadable cover; unreadable library; unreadable settings.

Compatibility, run both ways with made-up files:
- The code of `main` restored a new complete and a new incomplete backup, and ignored `missing.json`.
- The new code restored a backup made by the code of `main`.

## Defects
**D-1, minor: a save whose name is not valid UTF-8 is left out without a word (Linux; by reading, not run).**
- Where: `crates/library/src/adapters/archive.rs`, `files_of` builds `rel` with `to_string_lossy()`, and `write_zip` opens `data_dir().join(rel)`.
- Steps: on Linux, put `saves/snes/` + a Latin-1 byte name (for example `Pok\xE9mon.srm`) in the data folder, then back up.
- Expected (10a): the file is in the backup, or it is named as left out.
- Actual by reading: opening the altered path gives NotFound, which returns `Added::Gone`, so nothing is said. A folder with such a name hits `continue` ("removed meanwhile") and is skipped with everything in it. The backup counts as complete and can replace an older one.
- This is a regression from `main` by reading: the old code opened the real path (`entry.path()`), so the content went into the zip under an altered name.
- Why minor: macOS (APFS) does not allow such names, so the primary platform is not affected, and I could not create one here. No restore overwrites the original file through this.

**D-2, trivial: the refusal can name a file that does not exist.**
- Steps: back up with `saves/s/n/e/deep.srm`; replace the folder `saves/s` with a file; restore.
- Result: refused, nothing changed (correct), but the message names `Game saves (saves/s/n/e/deep.srm)` and says to check that it can be opened or move it. The obstacle is the file `saves/s`.

## Observations (not defects)
1. A sub-folder moved away during a backup (`saves/snes` renamed while `saves/zelda.srm` was being opened) is not told. The backup counts as complete and replaces the older one. This follows 10b ("removed while the backup was made: not told"). It is for the BA if that was not meant for whole folders.
2. A drive removed before the new backup takes its name shows `cannot create the backup file: No such file or directory (os error 2)` plus "Your older backup is unchanged." This fits 3b, "anything else".
3. `backup-long` at 1280 x 800 reports FAIL, "only 12 px longer than its area". That is the script's own precondition; VBK-21b is set for 1000 x 640.
4. The "before" page for VBK-21c is commit `959f9ca9`, which differs from `main` in `ConfirmDialog.svelte` by one line. So the comparison is with the page before the corrections, not with `main`.

## Look (pictures opened, Chrome)
Long question, at the top and scrolled to the end; ordinary question; longest backup message; longest refusal; Home line. All at 1000 x 640. Title, buttons and focus on Cancel stay in view, and the fade shows only while there is more below.

Other ConfirmDialogs: `steam-confirm`, `confirm-clean` and `confirm-remove` give byte-identical pictures on the old and new page at 1000 x 640.

## Checks
| Check | Result |
|---|---|
| `git status` at start | run: clean |
| `cargo fmt --all --check` | run: clean |
| clippy, core, library, play, runner, all targets, `-D warnings` | run: clean |
| tests of the same four crates, clean extract, temporary HOME | run: 1752 passed, 0 failed, 37 ignored (matches the handoff) |
| `src-tauri` clippy and tests, with the built page | run: clean; 98 passed |
| tests of the settings, controls and procon crates | skipped: not changed and not dependents |
| `node --test`, the 4 touched files | run: 36 of 36 |
| `node --test`, files using ConfirmDialog, gamepadNav or the mock, and the `ui-shots` tests | run: 255 of 255 |
| whole `npm test` | skipped: scoped testing (CD-006) |
| page scenarios | run: as in the criteria table |
| `tools/build-once.sh get` | run: reused |
| CI | skipped: off |
| my own cases | run: 7 tests in a separate file, 1 halfway/vanishing test with the private hooks, 1 compatibility test in 3 steps; all passed |

All cargo work ran in one script under one hold of the lock, sources touched first. The temporary HOME applied to the cargo steps only.

## Deliberate breaks (extract only, 5 of 5 caught)
| Break | Caught by |
|---|---|
| incomplete backup takes the chosen name | 3 tests in `archive::incomplete` |
| unreadable folder swallowed | 5 tests |
| link at the target ignored by the restore | `backup_safety`, 1 test |
| drive-away re-check off | 1 library test and 1 `backup_safety` test |
| safety copy without covers | 6 of 7 `backup_safety` tests |

The clean code was rebuilt (workspace set and `src-tauri`) before the lock was given back.

## Not verified
- The real app; WebKit (the Mac app uses it, the pictures are Chrome); a real pad or stick; Tab and the wheel in a long question.
- Linux and Windows: not compiled or run.
- A real drive taken out, exFAT, network drives, a really full disk (errors were simulated).
- Running as root; two restores at the same moment; the 500 MB timing.
- A safety copy that cannot be removed after a refusal (no test does it).

## State left
- Worktree: `git status --porcelain` empty, head `101d380c`, nothing committed. `ui/dist` is there from `get` (git-ignored).
- The `node_modules/.vite` that my page tests created in the worktree is removed.
- My temporary folders (extract, old-page tree, pictures, test files) are deleted, so the pictures are not kept. None were saved to `docs/03-design/.../real/`, because I was told to change nothing.
- The context note was not extended, for the same reason.
- The shared cargo folders hold a clean build of the head.
- `pgrep SecurityAgent` found nothing before or after the browser runs. No keychain prompt was seen, and the script uses `--use-mock-keychain`.
- I did not touch the app's real data folder and did not start the app.
- The build lock is now held by another role's job (engineer, worktree `pad-confirm`), which is not mine.

For the PM: file D-1 and D-2 as `docs/05-quality/reports/tester/2026-12-29-DEF-NNN-<topic>.md` from the text above, and add D-1 to the backlog.

Worktree: `/Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/backup-skipped`
