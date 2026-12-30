---
id: CONTEXT-WIZ-ARCHIVE
status: draft
date: 2026-12-29
author-role: ta
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (sections 11a to 11h); branch wiz-archive-step3b (48137f1e)
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE, WIZ-ARCHIVE-5B3B)
---
Context note of WIZ-ARCHIVE (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## State (2026-12-29, main at 8640b5d2)
- Merged: steps 0, 1, 1b, 3a, 4a, 4a-fix, 5a; the archive formats are on. Left: 3b, 4b, 2, 5b.
- **3b is built, not merged:** branch `wiz-archive-step3b`, only on this Mac. Never move, push or delete it. Three FAILs; the open one is DEF-WIZA3B-04 (the `sh` of a test dies with SIGILL, 6 of about 260 runs).

## Facts for 3b
- Conflicts with main: `src-tauri/src/main.rs`, `crates/library/src/adapters/native_installer.rs`; the rest merges by itself (`git merge-tree`).
- Cmd+Q sends `terminate:` (muda), and tao answers with `RunEvent::Exit` only: `ExitRequested` never comes. The red button and `app.exit` do reach it. By reading.
- `restart()` marks "restart on exit" before `ExitRequested` and never returns (tauri `app.rs`).
- The toolchain is x86_64 on an arm64 Mac; the target `aarch64-apple-darwin` is installed too.
- Quitting leaves a console game open (DATA-SAFE-SAVES-1, choice 7).

## Decisions
- Order at quitting, conflicts, the repeat of the flaky test, slices 3b-A to 3b-C: design, section 11f.
- Steps 4b, 2 and 5b, corrected against the code, with tests and slices: design, section 11g. Only step 2 waits for WIN-41.

## 3b-A, built 2026-12-29 (Engineer), branch `design/WIZ-ARCHIVE-3B`
- `closeguard::on_exit` decides, `on_run_event` in `main.rs` carries out, `ask_to_quit` shows the system's dialog. `quit_step` is gone.
- tauri ignores `prevent_exit` for a restart (`tauri-2.12.6/src/app.rs`, `ExitRequestApi`). Since 3b-D (branch `design/WIZ-ARCHIVE-3B-D`) `on_exit` answers `Allow` first for one, and Steam is left running.
- About names the action that failed: "Could not check" or "Could not install" (`update.failed`, 3b-D).
- DEF-WIZA3B-04 was not looked at: slice 3b-B.

## Step 2, built 2026-12-30 (Engineer), branch `design/WIZ-ARCHIVE-2`
- `check_installed_game` and `has_game_program` (`wine_installer.rs`) run in `install_game_logged` before `locate_or_fetch`; the check after the copy or the move is in `install_into`.
- `surely_no_game` alone refuses (TA's ruling); `is_helper` ranks, `has_game` serves `wait_for_wine`. Since `design/WIZ-ARCHIVE-NAMES` the rule is in `archive/rank.rs`; `how_helper` serves `decide`, ranking and `is_preinstalled`.
- `programs_under` skips a top folder `Windows` and follows no links (right for a `C:` drive); `has_game_program` does neither.
- `copy_below` never enters the folders of `keep_out` (around the game and around the copy) nor one being copied; discs that are folders use it too. Never break it against the real `/` or home.
- Handoff: `docs/08-implementation/reports/engineer/2026-12-30-handoff-WIZ-ARCHIVE-2-r1.md`, then `...-WIZ-ARCHIVE-NAMES-r1.md` and `-r2.md`.
- `Doubtful` ranks below `Demoted`. macOS shows one folder at two paths (`/Users`, `/System/Volumes/Data/Users`: same volume and number, no link): compare with `RealFolder::same`.

## Facts for 2 and 5b
- The page turns `ask` into a failure and discards the job (`ui/src/lib/pcarchive.js`, `archiveReducer`).
- `install_game_logged` (`wine_installer.rs`) fetches the engine and makes `<id>/` before `install_into` runs.
- `rank_installed` fails only when no program at all is new; helpers alone pass.
- `releaseArchive` (`PcWizard.svelte`) knows a job only after the hand-over (`w.archive`).

## 4b-1, built 2026-12-30 (Engineer), branch `design/WIZ-ARCHIVE-4B`
- `Decision::Ask { choices, root, prune }`, rows with `size`; `job::unpack` returns `Waiting::Job` or `Waiting::Question`; `job::resolve` answers; both ways end in `settle`.
- `RoadRashInstaller.asking` holds the questions. `resolve_pc_archive` keeps its lock until the job is in `jobs` (order: `asking`, then `jobs`), so a discard meanwhile waits and then finds it.
- Already in `core`, because the adapter's tests need them: `ArchiveChoice.size` and `NativeInstaller::resolve_pc_archive` (`ports.rs`, with a default).
- The test of A2 with an install is in `wine_installer.rs` (tests only): the fake Wine and winetricks are private there.
- `decide` never offers a disc in the question; the answer handles one all the same.

## 4b-2, built 2026-12-30 (Engineer), same branch
- `App::resolve_pc_archive` claims `pc-install` before it calls the adapter: a `Busy` answer leaves the question open. Command `resolve_pc_archive` (`job`, `choice`), off the main thread. No page file changed: `api.js` has no wrapper yet (5b).
- `discard_pc_archive` is a synchronous command: it waits for a resolve that is reading, and it deletes the files on the main thread. Times and a proposal: handoff `2026-12-30-handoff-WIZ-ARCHIVE-4b-r1.md`.

## 5b-1a, built 2026-12-30 (Engineer), branch `design/WIZ-ARCHIVE-5B` (from 588ca11d)
- `pcarchive.js`: phases `asking` and `declined`, events `choose {choice}` and `answer`, fields `choice` and `resolving`; `askView` (legend, rows, last row, `locked`, `notice`), `infoNote` (T18, T43), `NONE_OF_THESE` (the empty string).
- `canGoNext(w, { asking })` opens the gate.
- Fixtures brought forward from 5b-2: `OUT_ASK` (three rows with sizes), `PLAN_ASSUMED` (own `space.needed`).

## 5b-1b, built 2026-12-30 (Engineer), same branch
- `ui/src/lib/archiveFlow.js` (no UI, tested with a fake backend): `take`, `answer`, `release`, and the promise of the running discards, which outlives the wizard. `heldJob` (`pcarchive.js`) says whose files wait. Every way out of the wizard ends in `releaseArchive`, also its unmount; quitting is left to the sweep at the next start (11h).
- `discard_pc_archive` is async with `blocking`: this is finding D-1 of the test of 4b. D-2 and the lock during a read have a test each; for the second, `answer_with` was split off `resolve_pc_archive` (`native_installer.rs`).
- **The library behind the wizard listens on the window** and takes Down out of every field: the list keeps its keys (`onaskkey`). The same listener gets Delete and Backspace while a button of the wizard has the focus: not touched, for the PM.
- Sizes under 1 MB are in KB (`formatBytes` of `layout.js`).
- Brought forward from 5b-2: the mock (`#archive=ask`, extra word `busy`) and the scenario `library:archive-ask` (`scripts/ui-shots.archive.mjs`): it measures VW20 to VW26 and drives keys, pad, "None of these", `busy`, an answer and B.

## 5b-2, built 2026-12-30 (Engineer), same branch, `main` c63eb9e7 merged in
- The Designer's rulings on the picture (screen-spec 8b, VW28b to d) are built: the other button under the list; a long path is cut at its start (`direction: rtl` with a `<bdi dir="ltr">` inside).
- Guides (PC-INSTALL, USAGE, TROUBLESHOOTING), changelog, `real/library-archive-ask.png`, the unit test of `askProblems`. Handoff: `2026-12-30-handoff-WIZ-ARCHIVE-5b-r1.md`.
- For the TA: ARCHITECTURE 5.3 (line 145) still says that the sweep and `resolve_pc_archive` are not in `main`.

## 5b-fix, built 2026-12-30 (Engineer), branch `design/WIZ-ARCHIVE-5B-FIX`
- Only the unmount of the wizard discards: Svelte's state reads old values during an unmount, so a release before it was repeated. `flow.cancel` holds what an unpack brings until "Stop unpacking?" is answered. Handoff of 5b, section 7.

## Open, for the PM
- The question at quitting: keep the system's dialog (recommended) or the app's own box (11g).
- Dock > Quit and logging out neither ask nor close Steam (11f): a row.
- Ruling after 3b-A (11f, 2): a restart by an update leaves Steam running and the next start takes it over. Built in 3b-D.
- 4b conforms (TA, 2026-12-30). For 5b read 11h with 11g: discard becomes async, a new unpack waits for the last discard, 5b-1 is two runs. Option A at quitting is confirmed.
