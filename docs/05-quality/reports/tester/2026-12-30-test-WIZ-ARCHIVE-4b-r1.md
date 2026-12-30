---
id: TEST-WIZ-ARCHIVE-4B-R1
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE)
---
Role: tester

# Test report: WIZ-ARCHIVE step 4b, round 1

Model: Claude Sonnet 5.6 (`claude-sonnet-5-6`). Date: 2026-12-30. No child agents; `test-runner` not used.

## Verdict: PASS
Tree tested: worktree `wiz-archive-4b`, head `6a3d4ebe85829d07c1dd640cdcde6babc57f8936`, tree `c19674b295fdecac6387bf576b792aab7623eafa`, with main `cf272dbf` merged in (still the tip of main at the end). Tested on a clean `git archive` extract; the worktree was clean at start and end.

0 blocker, 0 major, 2 minor. This is round 1 and no FAIL. The verdict does not cover a real game, the running app, real Wine, Linux or Windows.

## Criteria
| Criterion | Result | Evidence |
|---|---|---|
| A1 rows carry size; `root` and `prune` as for a clear game | PASS | Author tests in the scoped set |
| A2 two programs, resolve the second, install plays it | PASS | Author tests; my case with the game in a subfolder under a marker: both rows installed, the picked program is recorded and the whole game folder comes along |
| A3 installer and game, each resolved | PASS | Author tests and mine; also two installers, both rows |
| A4 wrong answer | PASS | Unknown row, other job ids (`""`, `../..`, random), twice, after a discard, after a new unpack, after a failed unpack. A wrong row on the right job gives `Io` and removes the staging. A wrong job touches nothing |
| A5 open question: no install; discard and next unpack remove it | PASS | Author tests and mine |
| "None of these" (`discard_pc_archive`) | PASS | Nothing added (no `roms/`); only the empty `native/pc` folders stay. The backend returns no message; what the person is told is the page's work (5b) |
| Hostile names | PASS | Right-to-left mark, control characters with newline and tab, a 230-character name, `%2e%2e`, `..` inside a name, symlink entries to a file and to a folder outside. No link stays or is offered; each row resolves to a regular file inside `content/`; 7 look-alike answers refused; the file outside is unchanged. `../`, absolute and backslash entry names are refused at unpack (`unsafe_name`) |
| Answer while an install runs: busy, question kept (A6) | PASS | Author test |
| Answer while a backup or a restore runs | Not busy; not counted as a defect of this step | Run: during `create_backup` and `restore_backup` the answer goes through (fake installer and archive). The design says the answer claims `pc-install` like the unpack, and install and unpack do not wait for a backup or restore either (read). The answer writes none of the person's data. See observation 1 |
| Threads that answer, discard and unpack; no deadlock, nothing left | PASS | 6 threads with 40 steps each (unpack and answer behind one claim, as in `core`; discard free): finished, no `.arc-*` left. 16 runs of a discard meeting an answer: 14 answered first, 2 refused, nothing left in any run. A poisoned question lock still works |
| App closed with a question open | PASS | The files stay at quit; a second instance while the first lives gets `busy` and leaves them; the next start removes them |
| A7 wire shape | PASS | Author test |
| 4b may go to main alone | PASS, with D-1 | See below |

## Today's page, and going to main alone
`ui/src/lib/pcarchive.js` turns the outcome `ask` into the failed state with a made-up `io` issue and sets `orphan`; `PcWizard.svelte` then calls `discardPcArchive`. I ran the reducer with node: the card for `ask` is word for word the card main shows today: "A disk problem stopped the work / Nothing was added and the partial files were deleted. Check the disk, then choose the file again." The advice to check the disk is misleading, but it is not new. `archiveInstall` returns nothing, so nothing can be installed from it. A cancel that crosses the reply also discards. The one difference is D-1. So the step can go to main alone: the person reads the same thing and ends in the same state.

## Defects
### D-1 (minor): the files of an unanswered question are now deleted on the main thread
- Before: the unpack deleted the staging itself, on its blocking thread. With 4b and today's page: the unpack returns `ask`, and the page calls `discard_pc_archive`, a synchronous Tauri command, which deletes the whole unpacked game.
- Steps: add an archive with an installer and a game, or with two games that no name tells apart, and let it unpack.
- Measured: `discard_pc_archive` on a staging of 20,000 files and 400 MB took 1.13 s (test build, SSD). More files or a slow disk take longer.
- Effect: the window does not answer for that time. That Tauri runs a non-async command on the main thread is from reading; the freeze was not seen in the app.
- Expected: make the command `async` with `blocking`, as its neighbours are. It can be done in 5b.

### D-2 (minor, test gap): no test of the change sees the game's folder being lost at the answer
- Steps: in `archive::job::resolve` replace `root_rel: question.root` with `root_rel: String::new()` and run the `archive`, `native_installer` and `program_picked` tests: all pass.
- Effect if it regressed: a game in a subfolder is placed one level too deep (`...\Zed\Pack\Bin\beta.exe` instead of `...\Zed\Bin\beta.exe`).
- The code is correct today. Fix: an answer test where `root` is not empty.

## The open point of the handoff (a discard waits while an answer reads the installer)
Severity: minor, not blocking. No page calls `resolve_pc_archive` yet, so nobody can meet it today. In my runs with a 16 MB `setup.exe` the longest discard that met an answer was 711 ms (test build, deletion included). The wait is what keeps the files from being left behind: with the lock dropped before the read (break 2) a test of mine fails. The fix is the same as for D-1 and should come with 5b. I file no separate defect.

## Observations (not defects of this step)
1. Unpack, answer and install of a PC archive do not wait for a backup or restore, and the reverse (read; only the answer was run). This is older than 4b. The PM may ask the BA whether it is wanted.
2. A panic while the answer reads the installer would drop the question without removing its files (`Staging` has no `Drop`); they stay until the next start. Read only; I know of no input that panics.
3. Quitting with a question open does not ask (no unpack is running), and up to the whole unpacked game stays on disk until the next start.
4. Shared cargo target: in my second run the library, extracted from this tree, compiled against the `vuretro-core` that the Engineer had just built from `wiz-archive-2` and failed with E0407. Sources must be touched before every build, not only the first; after that the run was good. My builds are now in the shared folder too, so whoever builds next must touch sources. This is a risk of a false result for PRO-40.

## Checks
One script per hold of `tools/build-once.sh` (three holds, each after waiting for the Engineer), sources touched first, temporary HOME.

| Check | Result |
|---|---|
| `cargo fmt --all --check`; same for `src-tauri` | run: ok |
| clippy `-D warnings`: core, library, play, runner | run: ok |
| tests: core, library, play, runner | run: 1807 passed, 1 failed, 37 ignored |
| the one failure: `frontend::env_tests::other_threads_do_not_count_as_nested` | known flaky test (backlog TST-08, FLAKY-ENV-NESTED, INST-TEST-1, RUNNER-FLAKY-1), in a crate this change does not touch. Run again: whole runner crate 136 passed, 0 failed, 4 ignored; its binary tests once more 122 passed, 0 failed |
| clippy `-D warnings` and tests: `src-tauri` (placeholder page) | run: ok; 98 passed, 0 failed |
| my cases (extract only) | run: 7 in library, 1 in core, all passed; the subfolder install case passed in its corrected form (the first version had a fake Wine too thin to install and asserted nothing about it) |
| today's reducer with node | run: see above |
| npm, pages, browser | skipped: no page file changed |
| settings, controls, procon | skipped: not changed, not direct dependents |
| real app, real Wine, real archive, Linux, Windows | skipped: not possible or not allowed here |

## Breaks (extract only)
| # | Break | Result |
|---|---|---|
| 1 | A wrong answer falls back to the first row | caught (2 author tests, 2 of mine) |
| 2 | The question lock is dropped before the read | caught by my test only; no author test failed |
| 3 | The game's folder is forgotten at the answer | not caught by author tests (D-2); caught by my subfolder case |
| 4 | The question lock uses `unwrap()` | caught by my test only |

## Not verified
- The command `resolve_pc_archive` and its entry in `main.rs` are compiled, not called.
- A rar or 7z archive that ends in a question (my cases used zip).
- Names that are not UTF-8 (cannot be made on this disk).
- More than 5 candidates in a real archive (author unit test only).

## State left
Worktree unchanged and clean at `6a3d4ebe`; nothing committed. The clean code was rebuilt before each hold was given back, and the lock is released. My scratch folder and the one temporary folder left by the failing break are removed. The app's data folder was not touched, the app was not started, nothing was installed.
