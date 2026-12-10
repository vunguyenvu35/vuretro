---
id: handoff-win-43-44-reset-game-settings-r1
status: draft
date: 2026-12-11
author-role: engineer
sources: [docs/04-wbs/backlog.md, docs/08-implementation/reports/engineer/2026-12-10-handoff-kc-ultimate-masters-fullscreen.md]
links: []
---
Role: engineer

# WIN-43 guide text and WIN-44 "Reset game settings" prompt (r1)

Worktree `.claude/worktrees/eng-win44`, branch `win-44-reset-game-settings` (from main 57ef437), 5 commits, not pushed. Level 1 as asked: no plan or screen spec; the prompt reuses the existing `ConfirmDialog` (no new screen, no mockup).

## Design choice
"Move the named settings file aside as `.bak`, let the game write its default." Why: ships no copy of an undocumented binary (the known-good `kc-system.dat.pre-cnc` was not used or copied), keeps the user's old file, and a fresh `system.dat` is already proven to give FULL SCREEN (r2 handoff). Consequence: the sound volume in the file is also reset (kept in the `.bak`).
- Data: `crates/library/data/game_desktops.json` gets optional `reset_file` (path under `drive_c`, forward slashes). Validated at load: no `..`, no leading slash, no `\` or `:`.
- Backend: new `crates/library/src/adapters/game_reset.rs` (`settings_file`, `offer`, `reset`): path built from the game's folder + the program of its `ready` file + the data file; `.bak`, then `.bak2`... (an older backup is never overwritten); missing file is `Ok(None)`; unlisted game is an error. `wine_installer.rs` `reset_offer` / `reset_settings` wrap it; `NativeInstaller` got two defaulted methods (`ports.rs`); `App::pc_reset_offer` and `App::reset_game_settings` (refuses while any game is open, "Close the game first").
- Early exit: `App::watch` now returns `Ended { secs, success, stopped }`; `early()` = not stopped by the person and (error, or ended in under 20 s). `src-tauri/src/commands/launch.rs` emits `game-ended-early {path}` only when early and the game has a reset on offer. A failure inside the launch grace (about 0.6 s, as the runner reports it) is a launch error, not a watch end, so `play()` in `ui/src/lib/store.svelte.js` also offers the reset after a failed start of a Windows game.
- Commands: `pc_reset_offer(path)`, `reset_game_settings(path)` (path is the game's library file, same as other pc commands; the settings path is never taken from the UI).
- UI: `ui/src/lib/resetPrompt.js` (wording and flow), wired in `App.svelte` (event) and `store.svelte.js`. Wording: title "<game> did not start properly"; text "The settings the game saved may be the cause. Reset them and it starts with its defaults."; note "Your current settings are kept next to them as a .bak file."; buttons "Reset game settings" / "Cancel" (Cancel has focus, as in every dialog; Cancel changes nothing).
- WIN-43: `docs/09-user-guide/USAGE.md` section 10 Troubleshooting, one row (do not choose WINDOW, manual rename, the folder). `docs/09-user-guide/PC-INSTALL.md` is the build plan, not the guide, so not used. `CHANGELOG.md` line added.

## Tests (written first, commits 2-4 red)
- `game_reset::tests` (5): backup made and file gone; older `.bak` kept; missing file no-op and nothing created; unlisted game refused and untouched; case-insensitive program. `game_fixes` test for reset_file validation.
- `crates/core/tests/service.rs` (2): `Ended::early` rules (error, quick end, long play, stopped); offer and reset only for a listed Windows game, refused while a game is open, done once after.
- `ui/src/lib/resetPrompt.test.js` (6): wording and labels, no prompt without an offer, Cancel does nothing, confirm resets by path, refusal shown as error, offer check failing is silent. Added to `npm test` script.
- Commit order note: the first two commits already contained stubs plus tests; the `game_reset.rs` stub and `reset_file` field came with the first red commit.

## Checks
Run (all pass): `cargo fmt --all --check`; `cargo clippy -p vuretro-core -p vuretro-library --all-targets -- -D warnings`; in `src-tauri`: `cargo clippy --all-targets -- -D warnings`, `cargo test` (4); `cargo test -p vuretro-library -p vuretro-core` (library 205, core 60+94+4); `node --test ui/src/lib/resetPrompt.test.js ui/src/lib/removal.test.js` (11); `npm run build` (node_modules symlinked from the main checkout, untracked/ignored).
Skipped: `npm test` whole (scoped), other Rust dependents of core (`play`, `runner`: no change to their API), `scripts/ui-shots.mjs` (the mock has no KC game; `pc_reset_offer` is false there), docs link check (no links added).

## Seen / not verified
- NOT seen in the app: the prompt, the `game-ended-early` event, the real reset on the real game. Not touched: the user's real game files (tests use temp dirs).
- NOT verified: that KC's quick exit or crash really takes the 20 s path or the launch-error path in the app; that a Wine exit code reports a crash (success flag from the runner's process); that the game writes a FULL SCREEN default again (proven in r2 by hand, not through this button).
- Risk: a player who quits KC by itself within 20 s gets the prompt; Cancel is harmless. 20 s is my choice (the WINDOW crash was seen at about 16 s); no BA rule was given (WIN-44's "BA rule for the wording and seconds" is not done).
- Risk: the prompt appears on Home or anywhere the dialog is allowed; gamepad focus of the dialog not checked.
- Backlog says "restores a shipped default from the app's own copy"; I built the no-binary form instead on the PM's instruction, so WIN-44's wording needs updating by the PM.

## How the user tests
Start the app from this branch (`npm run tauri dev` in the worktree or after merge). Play KC, choose WINDOW in Options, close/crash it: expect the box with the two buttons; **Reset game settings** then Play again: FULL SCREEN, and `system.dat.bak` next to a new `system.dat` in the folder given in the guide. Cancel: nothing changes. Pressing Stop yourself never shows the box.
