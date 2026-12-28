---
id: CONTEXT-RAISE-WRONG-WINE-1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/RAISE-WRONG-WINE-1/tech-design.md; docs/01-business-analysis/spec/game-front.md
links: docs/04-wbs/backlog.md (RAISE-WRONG-WINE-1); docs/04-wbs/context/WIN-41.md
---
Context note of RAISE-WRONG-WINE-1 (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## The design against `main` with PC-HANDOFF-1 (0e8a2c1; engineer, 2026-12-29)
- It fits: `wine_procs/` has `RealProcs::new(Rule)`, `processes_of`, `server_dir`, `Tie::new(Rule::Games)` and `prefix::tied_with` as the design names them.
- `tied_with` also asks for `now`. `PrefixApps` gives `now_secs`, so "not ours" is kept for a process at least 5 s old: Steam is walked once, and the whole 100 ms of the next looks go to the game. An app that already has a Dock icon has its server's files.
- The fakes of `wine_procs/tests.rs` are for the process table, not for `ProcSys`; `apps.rs` has its own small machine.

## Where things are
- `crates/core/src/service.rs`: `Running::wine_prefix()`, filled by `launch_pc` only.
- `crates/library/src/adapters/wine_procs/apps.rs`: `PrefixApps`.
- `src-tauri/src/front.rs`: `choose` (raise), `choose_for_zoom`, `still_free`, `search`; the native readers `front_pid` and `wine_pids` are in its `appkit` module, one copy for both threads.
- `src-tauri/src/commands/launch.rs`: `windows_of` (what a start looks for), `ours_of` (the proof, macOS only), `raise_and_tell` (the log line), `STARTS` (raised in `watch`, which every kind of start goes through).

## Corrections to the design, for the TA
1. The zoom has its own `choose_for_zoom`: it never looked at who is in front, and `choose` does.
2. `still_free`: the proof can take 100 ms, so the front is looked at once more after it. The person who left in that moment is left alone; a game that took the front itself still gets its frame, as before.

## Open, not built
- `STARTS` is raised when the new game is seen to run, up to 0.6 s after its log was made anew. A search that ends in that moment writes its line in the new game's log.
- A game that ended within the 60 s, with vuretro in front, gets the line too: the design and REQ-FRONT-05 do not name this case.
- RAISE-ENDS-EARLY-1 (backlog) is as it was.
