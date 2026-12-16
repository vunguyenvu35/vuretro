---
id: HANDOFF-INSTALL-ENGINE-DEBUG-r1
status: draft
date: 2026-12-16
author-role: engineer
sources: install-dragon-ball-sparking-zero-by-igruha-1797436411.log
links: docs/08-implementation/reports/engineer/2026-12-16-handoff-install-diagnosis-r1.md
---
Role: engineer

# Handoff - install engine and debug channels r1
- Branch: eng/install-engine-debug (worktree .claude/worktrees/eng-install-engine). Head: see final message (PRO-34 line there).

## 1. Done
- Engine for installer runs: no code needed. `install_game_with` already does `engines::locate_or_fetch(profile.engine)` and the wizard has "Engine (Wine)" with Sikarugir 10.0 (fetched on first use). The earlier run used the default ("The one the app fetches" = Wine Staging 11.21). No recipe entry added (it would imply a fix without run evidence). Default for other games unchanged.
- `VURETRO_WINEDEBUG` now applies to installer runs too: silent run (default `err+all`), wizard interactive run (default `err+all`), disc-installer run `run_installer` (default stays `-all`). Game runs unchanged. Saved log cap (200 KB tail) untouched.
- Interactive run: stdout and stderr went to two separate file handles opened on the same file (overwriting each other); now one handle cloned. If the Wine log has a crash line (`virtual_setup_exception`, `Unhandled exception/page fault`, `err:seh:`, `stack overflow`) the progress says "The installer crashed (exit status: 0): <line>" instead of "closed".
- Tests (written first, commit 17917e6): `wine_debug_channels_come_from_the_variable_or_the_default`, `a_crash_line_in_the_wine_log_is_found`, `the_end_of_an_installer_window_says_when_it_crashed`. DEVELOPMENT.md documents the variable.

## 2. Steps for the stakeholder (nothing run by me)
1. Build the app from this branch (after PM merge), quit and reopen it (env is read at start).
2. Optional diagnostic run: start it from Terminal with `VURETRO_WINEDEBUG=err+all,+loaddll,+module` set.
3. Add the game again, in the wizard set Engine (Wine) = Sikarugir 10.0 (the first use downloads it), keep the rest, install.
4. On failure the log is `~/Library/Application Support/dev.vuvn.vuretro/logs/install-<id>-<time>.log`; the progress text now says "crashed" when Wine reported one.
- Passes the language page and unpacks: Wine 11.21 (new wow64) is the cause; make Sikarugir the engine for this game.
- Same `virtual_setup_exception` crash: not the Wine version; next experiments Windows version win7/win81 in the wizard, and read the +loaddll/+module output.

## 3. Self-check (not a PASS confirmation)
Run: `cargo fmt --all --check` ok; `cargo clippy -p vuretro-library -p vuretro-core -p vuretro-play -p vuretro-runner --all-targets -- -D warnings` ok; `cargo test -p vuretro-library` 499 passed, 13 ignored. Skipped: src-tauri check (API untouched), UI (untouched), tests of play/runner (library API unchanged; clippy only).
(needs CXXFLAGS from AGENT.md on this Mac.)

## 4. Spec gaps
None found. No spec for the debug variable existed.

## 5. Not done / not verified
- Nothing run against a real installer or real Wine; the Sikarugir effect is unknown. Crash detection is by text match in the Wine log only; silent run (`run_installer`) failure path unchanged (its error already includes the log tail).
- The `run_installer` disc path still uses `locate_wine` (default Wine), not a profile engine; not changed.

## Backlog candidates
- Disc-installer path (`run_installer`) ignores the profile engine.
- Option to retry an install with another engine/Windows version from the failure message.
