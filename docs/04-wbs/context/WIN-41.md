---
id: CONTEXT-WIN-41
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/WIN-41/tech-design.md; docs/01-business-analysis/spec/pc-game-window.md
links: docs/04-wbs/backlog.md (WIN-41)
---
Context note of WIN-41 (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## State (engineer, 2026-12-29)
- The hold was lifted by the user on 2026-12-29. Built on `design/WIN-41` from `main` at 7f6d8c2; the guide text of 52e1dc1 is back.
- Nobody has seen the game in Windowed mode. If its window then has no title bar, it has no zoom button either: vuretro never finds it, and nothing is moved.

## The design against `main` with RAISE-WRONG-WINE-1 and PLAY-LOCK-01
- It fits. `available_monitors()` of an `AppHandle` runs on the main thread by itself (tauri-runtime-wry 2.12.4, `event_loop_window_getter`), so `launch_game` may call it.
- `STARTS` counts ends as well as starts now, so the wait of 10 minutes also ends when the game itself has ended.

## Where things are
- `crates/library/data/game_windows.json` `centre`; `game_fixes.rs` `centres_window`; `NativeSpec.centre`, `Running::centre()`.
- `src-tauri/src/front.rs`: `place` (the rule), `put_in_the_middle` (the one second try), `waits` and `look_until_done` (the wait), all pure; `zoom_wine_window(ours, centre)` uses them. The last argument of `raise_wine_game` is false for this game, so only one thread moves its window.
- `src-tauri/src/commands/launch.rs`: `windows_of`, `in_points`, `displays_of`.

## Small choices inside the design, for the TA
1. The second try works out the middle again, for a window that came back with another size.
2. (Replaced by the TA's ruling, design section 8: such a window stands at the edge away from the Dock.)
3. A window whose place or size cannot be read is looked at again; for the other games it is zoomed, as before.
4. For the other games the wait does not end early: they are not changed (REQ-WIN-09).

## Round 2 (engineer, 2026-12-29; design section 8)
- Only `place` changed: the display that shows the largest part, the edge away from a side Dock, and nothing hidden before a window counts as well placed. W8 to W10.
- `front.rs` tests read the source of the two macOS functions (`body_of`: no comments, one line), for the raise that must not centre this game, the proof in the zoom and the end of the wait. A change of these lines needs a change of the tests.
