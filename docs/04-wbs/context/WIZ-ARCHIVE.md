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
- `canGoNext(w, { asking })` opens the gate. **The wizard does not pass it yet:** until Next answers, it would go to Destination without an installer. Today an `ask` shows only the file button, and its job is not discarded.
- **5b-1b, in `PcWizard.svelte`:**
  - Next in `asking`: `dispatch answer`, then `declined` discards `arc.orphan`, else `resolvePcArchive(job, choice)` (new in `api.js`) with `outcome` or `failed` and the `seq`; the hand-over becomes a function of its own. Pass `asking` to the gate in the same change.
  - `resolving`: Next, Back, the rows and the file button off, Cancel on. `isBusy` is false then, so each needs `arc.resolving` too.
  - `releaseArchive` takes `arc.outcome.job` in `asking`, before `reset`. An `orphan` stays in the state until the next pick or reset: discard it once.
  - Focus: `asking` to the chosen row; `declined` goes to the file button already. After `busy` the phase does not change, so the focus effect does not run.
  - The list draws `askView`; the backend sends at most 5 rows (`MAX_CHOICES`), the page does not cut.
  - Then the wait for the last discard, and `discard_pc_archive` async (11h).
- Fixtures brought forward from 5b-2: `OUT_ASK` (three rows with sizes), `PLAN_ASSUMED` (own `space.needed`). Left for 5b-2: the test of `io` that still names the "not available in this build yet" text.
- For the Designer: `busy` shows its title only; a file under 0.5 MB reads "0 MB" in T41 (`sizeText`).

## Open, for the PM
- The question at quitting: keep the system's dialog (recommended) or the app's own box (11g).
- Dock > Quit and logging out neither ask nor close Steam (11f): a row.
- Ruling after 3b-A (11f, 2): a restart by an update leaves Steam running and the next start takes it over. Built in 3b-D.
- 4b conforms (TA, 2026-12-30). For 5b read 11h with 11g: discard becomes async, a new unpack waits for the last discard, 5b-1 is two runs. Option A at quitting is confirmed.
