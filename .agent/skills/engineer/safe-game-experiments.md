---
id: safe-game-experiments
role: engineer
status: active
date: 2026-12-11
sources: docs/08-implementation/reports/engineer/2026-12-10-handoff-win-41-ggst-window.md; 2026-12-10-handoff-kc-ultimate-masters-fullscreen.md; 2026-12-11-handoff-kc-root-display.md; docs/08-implementation/reports/engineer/2026-12-11-handoff-win-43-44-reset-game-settings.md (only on branch win-44-reset-game-settings, commit 032197d, not merged into main; the user decides on the merge, so on main it cannot be opened); docs/06-governance/process.md; AGENT.md
links: .agent/skills/README.md, crates/library/src/adapters/wine_installer.rs (spec()), crates/library/data/game_windows.json, game_desktops.json, game_fixes.json
when-to-use: You must run, diagnose or fix a Windows game (Wine) on a machine where the user may be playing or has the app open.
---
# Safe game experiments

## When to use
Before any hand run of a PC game, any edit of a game's prefix, or any fix of its window, display or settings.

## Steps
1. `ps` first. If the user's game or app is running, do not stop it and do not start a second instance of the same prefix (WIN-41 r4: "no game process was running, so no second instance").
2. Find which build the user's app runs (main or a branch): look at the app process cwd and branch. WIN-41 r4: the app was `tauri dev` from main, which lacked the fix, so the "bug" was the old launch form. Ask the user to restart from the right branch.
3. Read the game's `profile.json` and `ready` file: an installed game's profile wins over a recipe (WIN-41 r2).
4. Run the game by hand with exactly the app's launch form (`spec()` in `wine_installer.rs`: same engine copy, env, `explorer /desktop=...` or direct), wrapped in `timeout`. A different form proves nothing about the app.
5. Back up every prefix file you will touch before the run (`system.dat`, `*.reg`, ddraw files, game ini), outside the prefix (scratchpad). The game rewrites its own settings during runs (WIN-41 r3: the ini was rewritten by the game).
6. Stop only your own processes with the prefix's own `wineserver -k` (NOT TRIED: from the PM's/main session's instruction, not from a report; set the engine bundle's `DYLD_FALLBACK_LIBRARY_PATH`). Never `pkill`, never `osascript` or driving other apps.
7. Restore each backed-up file and prove it with `cmp`. Tell the user which files changed or were left changed, and where the backups are (KC r2: fresh `system.dat` left on purpose, user's file kept as `.eng-backup`).
8. Fix data-first: `game_windows.json` (own window, optional `args`, e.g. KC `-win`), `game_desktops.json` (virtual desktop, optional `reset_file`; the `reset_file` example exists only on branch `win-44-reset-game-settings`, not on main), `game_fixes.json` (INI keys under Documents only). New code only when data cannot express it.
9. Tests first, committed red, then the code. Assert other games' launch commands are unchanged. If a requirement changes, change the test on purpose and say so in the report.
10. Work in one worktree from main per task. Remove a clean, merged worktree with `git worktree remove` (never `--force`; NOT TRIED: from the PM's/main session's instruction, not from a report).
11. Scoped checks only (CD-006): fmt, clippy `-D warnings` and tests of the changed crate and its direct dependents; use the Makefile's `CXXFLAGS`. Name every check as run or skipped.
12. Never declare done, never push, never merge; hand off with `Role: engineer`.

## Evidence required
Command line used (same as `spec()`), timeout, screenshots or `+loaddll`/ddraw traces for claims about windows, `cmp` result of each restored file, list of changed user files, checks run and skipped.

## Pitfalls
- `screencapture -l` of an occluded window is white; it proves nothing (KC root-display r1).
- A game's own options (UE4 `SYSTEM.sav`, KC `system.dat`) are encrypted or obfuscated binaries: not editable by hand, do not patch (GGST r3); text ini keys may be ignored and rewritten.
- `explorer /desktop=` accepts only Wine's standard sizes (800x600 works; 1280x800 and 1512x940 failed); `cmd /c` adds a second Dock icon (KC root-display).
- Advice given without a run can be wrong: "pick WINDOW" gave a black screen (KC r2). Say "not tried" instead.
- The game may crash by itself intermittently; log it for the PM, do not fix out of scope.

## Not verified
- The app's own Play button was not used in these reports (hand runs only); title bar, centring and gamepad of GGST in Windowed mode were never seen.
- `git worktree remove` without `--force` and the `wineserver -k` recipe come from the PM's instruction and the reports; this file was not itself tested by running a game.
