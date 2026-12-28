---
id: CONTEXT-PC-HANDOFF-1
status: draft
date: 2026-12-28
author-role: ta
sources: docs/03-design/PC-HANDOFF-1/tech-design.md
links: docs/04-wbs/backlog.md (PC-HANDOFF-1)
---
Context note of PC-HANDOFF-1 (process.md, PRO-37). At most 80 lines: shorten or drop what is no longer needed. Facts with their place, no conclusions about PASS.

## Read, and what it says (main at 9622034; ta, 2026-12-28)
Adapters are in `crates/library/src/adapters/`.
- `launcher.rs` `Runner`: `poll` looks at its own child only; `wait` always runs `cleanup` (the `stop` command, once); `stop` = `cleanup`, then `child.kill()`.
- `wine_installer.rs:575` `spec`: `stop` = `<engine bin>/wineserver -k`, `WINEPREFIX` in `env`. Three start modes (Domain expert, 2026-12-21, Q-05).
- `windows_pc.rs`: on Windows `stop` dismounts the disc, with no `WINEPREFIX`. It must not be followed.
- `crates/core/src/service.rs` `begin`: a process that ends within 0.6 s is dropped as finished or failed, with no cleanup and no watch.
- Same file, `watch`: polls every 100 ms, then calls `wait`; `quick_exit` and `finish` already prefer `GameProcess::ran_for()`.
- Same file, `finish`: the only place that writes play time.
- `src-tauri/src/main.rs` `on_run_event`: the quit hook closes Steam only; a game keeps running.
- `wine_installer.rs:1210` `game_root`: one prefix per library entry.
- `crates/library/src/archive/rank.rs` `HELPER_WORDS`: includes `patch`, `config`, `setup`, `install`; too wide for this item.
- Branch `defect/DEF-034` at f49881c: `leftover.rs` (`Server`, `server_state`, `is_service`, `tied_now`), `matching.rs` (`Tie`, `is_candidate`, `program_of`), `tie_macos.rs` (`alive`, `signal_if`). Test T10 (`tests.rs`, `of_two_real_processes_only_the_one_of_our_prefix_is_ended`) shows how to make a stand-in Windows process.

## Findings and decisions
- The defect is confirmed by reading, not by a run. A second path (launcher under 0.6 s) leaves the game running unseen; the same fix covers it.
- Follow inside `poll`: no change to `NativeSpec`, `GameProcess`, `App`, events or stored files. Level 1, no ADR.
- DEF-034's look is reused from a new `adapters/wine_procs/`; moved only when DEF-034 slice A and STEAM-STARTING-1 are merged.
- Services never hold a session, so a `winedevice.exe` without a wineserver does not either.
- REQ-QEXIT-06 must change first (BA; content in design section 6).
- Open, the user: design section 9 (an unknown program that never ends); recommended B. Runs 1 and 2 do not wait for it.
- For the PM, a possible new row: the play time of a session is lost when vuretro is quit during a Windows game.

## Commands and results
- `ps`, read only, 2026-12-28: no Wine, Steam or vuretro process.
- `node scripts/docs-linkcheck.mjs` before the documents: 142 problems; after: 142, none in the files of this item.
- No cargo or npm was run; no process was started, stopped or signalled.

## Do not read again
- ADR-007: the payload does not change. ADR-010 and ADR-011: used as they are.

## Left to do
- Before the merge: `ps` and `lsof` of a game on Wine Staging, read only (domain-expert, 5 min).
- Runs 0 to 3 and the test: design section 11.
- After the merge: SAD, `wine_procs/` and the follow (ta, 15 min).
