---
id: CONTEXT-WIZ-ARCHIVE
status: draft
date: 2026-12-29
author-role: ta
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (sections 11a to 11g); branch wiz-archive-step3b (48137f1e)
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
- **Differs from 11f:** tauri ignores `prevent_exit` for a restart (`tauri-2.12.6/src/app.rs`, `ExitRequestApi`). So after an update Steam is not closed first, on main neither; the app restarts at once. For the TA.
- The page writes "Could not check: " before every update error, also before the refusal (`AboutDialog.svelte`). For the Designer.
- DEF-WIZA3B-04 was not looked at: slice 3b-B.

## Facts for 4b, 2 and 5b
- `Decision::Ask` in `archive/decide.rs` is built and tested, without the game's folder and without sizes; `job.rs` turns it into "not available in this build yet".
- The page turns `ask` into a failure and discards the job (`ui/src/lib/pcarchive.js`, `archiveReducer`).
- `install_game_logged` (`wine_installer.rs`) fetches the engine and makes `<id>/` before `install_into` runs.
- `rank_installed` fails only when no program at all is new; helpers alone pass.
- `releaseArchive` (`PcWizard.svelte`) knows a job only after the hand-over (`w.archive`).

## Open, for the PM
- The question at quitting: keep the system's dialog (recommended) or the app's own box (11g).
- Dock > Quit and logging out neither ask nor close Steam (11f): a row.
- Ruling after 3b-A (11f, 2): a restart by an update leaves Steam running and the next start takes it over. Slice 3b-D makes `on_exit` answer `Allow` first for a restart; today it starts to close Steam and the app ends under it.
