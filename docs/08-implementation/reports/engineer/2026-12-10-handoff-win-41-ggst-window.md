---
id: HANDOFF-WIN-41-r2
status: draft
date: 2026-12-10
author-role: engineer
sources: [crates/library/src/adapters/wine_installer.rs, docs/01-business-analysis/spec/pc-game-window.md]
links: []
---
Role: engineer

# WIN-41 GGST window: investigation, stopped before the fix

No code changed; no fix made (see "Why I stopped").

## Findings (run by hand, same engine copy, env and `explorer /desktop=Game,1280x800` as `spec()`)
- With the virtual desktop the game shows in a 1280x800 pt window at the top-left of the screen, right under the menu bar, with no title bar (screenshots in the scratchpad, `s2.png`, `s4.png`). The Wine explorer desktop of this engine is a borderless popup; `spec()` has no option that gives it a frame. NFS (also `desktop` + dxmt) has the same limit, it is not special-cased in code.
- The log of the run shows DXMT `Setting display mode: 1280x800@60` while explorer sees desktop messages: GGST (UE4) starts fullscreen and asks for a display-mode change, which makes the desktop be repositioned. I did not capture the centre/corner jump itself (only 8 s screenshots), so that part is an inference.
- Without the desktop (program started directly, plus `-windowed -ResX=1280 -ResY=800`) GGST ignored `-windowed` and went borderless fullscreen (menu bar hidden, `w4.png`). Its display mode is stored in `Saved/SaveGames/<id>/SYSTEM.sav` (binary), not in `GameUserSettings.ini` (empty) or the command line.

## Why I stopped
A title bar with the three buttons for GGST needs the game in its own Windowed mode (no virtual desktop) and that is chosen in the game's options (SYSTEM.sav) - not reachable with a launch argument or a text config. Options need a decision (TA/PM): (a) start GGST directly (no `explorer`) and have the user pick Windowed once in the game options, then the app centres/fits it; (b) patch SYSTEM.sav (undocumented binary, data-format risk); (c) accept the borderless desktop and only stop the jump/corner (e.g. centre the Wine window by the app). Not verified: whether in-game Windowed under this engine gets a native title bar and keeps the size.

## Recipe data I would add (not added)
`crates/library/data/pc_games.json`: id `guilty-gear-strive`, renderer `dxmt`, window `desktop`, size `1280x800`, program `...\RED\Binaries\Win64\GGST-Win64-Shipping.exe`; window mode to be set by the decision above.

## Checks
Run: none (no code changed). Not run: fmt, clippy, tests. Processes started were stopped with `wineserver -k` of the game's own prefix; nothing else was run.

## r2: option (a) implemented (level 1)
- Why not in `game_fixes.json`: `game_fixes::apply` is called for Wine games (wine_installer.rs ~1714, `ready.marks`), not only native; but a `Fix` is only `file/section/key/value` of an INI under `Documents` (game_fixes.rs `Fix`). It cannot say window mode or launch form. Recipes in `pc_games.json` match by disc files, and for an installed game the profile (`window: desktop`, set by `pe_info::fit_to` for every D3D11 game on Apple chips) wins over a recipe (`pc_profile::over`). So a new, smallest field was needed: `crates/library/data/game_windows.json` (program name -> own window), read by `game_fixes::own_window`.
- Code: `game_fixes.rs` (`OwnWindow`, `parse_windows`, `own_window`), `wine_installer.rs` `spec()` line ~539: such a program takes the existing `zoom` form (program started as it is, `NativeSpec.zoom` true so the app runs `zoom_wine_window`). No other launch form changed. Works for the existing GGST install without touching its profile.json.
- Tests (committed first): `a_game_that_wants_its_own_window_starts_directly_and_no_other_game_changes`, `the_games_that_want_their_own_window_are_listed`.
- Checks run: `cargo fmt --all --check` ok; `cargo clippy -p vuretro-library -p vuretro-core --all-targets -D warnings` ok; `cargo clippy -p vuretro-runner` ok; `cargo test -p vuretro-library` 197 passed. Skipped: src-tauri (heavy, only depends on the unchanged API), core tests (no core change).
- On screen: ran GGST by hand with exactly the new args (no explorer). Result: borderless fullscreen, no menu bar (`d1.png`), because SYSTEM.sav still says fullscreen. NOT verified: title bar and buttons, centring, gamepad in Windowed mode; I cannot click. The app's zoom (front.rs `zoom_wine_window`) only maximises; it does not centre, and I added no centring code.
- User steps: Play GGST from vuretro, open SETTINGS (top-left of the menu) > Display, set Screen Mode to Windowed (and a resolution that fits, e.g. 1280x720). The game stores it in SYSTEM.sav (`.../AppData/Local/GGST/Saved/SaveGames/4660/SYSTEM.sav`), so later runs start windowed. Then check title bar and three buttons, position, gamepad.
- Processes: stopped via the engine's own `wineserver -k` on the GGST prefix (needs `DYLD_FALLBACK_LIBRARY_PATH` of the engine bundle).
- Recipe data: `{"game":"Guilty Gear -Strive-","program":"GGST-Win64-Shipping.exe"}` in game_windows.json; the user's profile stays renderer dxmt, size 1280x800.

## r3: "windowed by default" - stopped, SYSTEM.sav cannot be edited reliably
Role: engineer
- Evidence (read-only, script `/private/tmp/claude-501/s/470997086627/scratchpad/blocks.py`): `SaveGames/4660/SYSTEM.sav` (26784 B, a multiple of 16) has no `GVAS` header and no readable property names; it is 861 distinct 16-byte blocks of 1674, and one block repeats 627 times (the zero padding). That is a block cipher in ECB mode: encrypted, no structure to parse, no screen-mode field to locate without the key. (That GGST uses AES with a key inside the exe is from memory, not checked; reading the key out of the game's exe would be reverse engineering and I did not do it.) SYSTEM2.sav (30720 B) is the same.
- Text way, tried: wrote `[/Script/Engine.GameUserSettings]` with `FullscreenMode=2`, `LastConfirmedFullscreenMode=2`, 1280x720 into `Config/WindowsNoEditor/GameUserSettings.ini`, ran the game directly (the new launch form) for 45 s: the game rewrote the file to its 2-byte original and ran at `Setting display mode: 1512x982@120` (fullscreen at the display size); no window on screen. So the ini is not honoured (evidence); `-windowed`/`-ResX` already shown ignored (r1). I restored the ini to the original 2 bytes (`0d0a`) and stopped the game with the prefix's `wineserver -k`.
- Not touched: SYSTEM.sav (mtime unchanged 20:55), no backup made, no code or recipe changed in r3. Other ideas for the TA, none tested: a keyless "swap the ciphertext block(s) that differ between a fullscreen and a windowed save" (needs one windowed save made by hand, depends on the layout of this game version, undocumented); or a Wine/DXMT-side way to keep the game's swap chain windowed.
- Not verified: title bar, centring, gamepad (the game never ran windowed). Checks: none run (no code change).

## r4: "fullscreen squeezed into a corner" - cause is the old launch form (no code change)
Role: engineer
- Evidence (read only): the running app is `target/debug/vuretro` started by `tauri dev` from the MAIN checkout (cwd `/Users/vunguyenvu/Projects/myapp/vuretro/src-tauri`, branch main), not from this branch; main has no `game_windows.json` and no `zoom_wine_window`. The GGST `profile.json` says `"window":"desktop"`, `"size":"1280x800"`, and the `ready` file says `desktop`, so the launch is `explorer /desktop=Game,1280x800`: a 1280x800 virtual desktop on a 1512x982 screen. The game's "Fullscreen" then fills only that desktop, at the top-left of the screen (candidate d). Last launch 20:22 (wine-command.log); SYSTEM.sav changed 20:55 (user's own Display change), so it is not what moved the window. No game process was running, so no screencapture of the game and no second instance.
- Candidates a/b/c: not the cause for this run (r2 code is not in the running app). My direct run (new launch form) reached 1512x982@120 borderless with the menu bar hidden.
- Code changed: none. Checks run: none.
- User step: run vuretro from this branch (stop `tauri dev`, then from `.claude/worktrees/eng-win41` run the same dev command; the app must be rebuilt) and Play GGST; no profile change needed. Then send a screenshot.
- Not verified: the app-launched run of the new form (the zoom step with a fullscreen game; zoom only acts on a window larger than the screen, so it should leave a borderless fullscreen one alone, from reading the code, not run); Accessibility permission for the app.
