---
id: handoff-kc-ultimate-masters-fullscreen-r2
status: draft
date: 2026-12-11
author-role: engineer
sources: [crates/library/src/adapters/wine_installer.rs, crates/library/src/adapters/game_fixes.rs, crates/library/data/game_desktops.json]
links: []
---
Role: engineer

# KC Ultimate Masters fullscreen and black WINDOW mode (r2)

## Cause (evidence)
- The game loads `C:\windows\system32\ddraw.dll` by full path (`+loaddll`: `ddraw.dll ... builtin`). The cnc-ddraw of the game folder (`framed`) is never loaded, so the window frame/scaling never applied.
- The game has its own Window / Full screen choice (Options screen). Seen on screen:
  - FULL SCREEN: Wine window of the whole display (1506x982), the 800x600 picture unscaled in the top-left corner (the original "wrong fullscreen"; also what a freshly created `system.dat` gives, so it is the default).
  - WINDOW: an 800x632 window that stays black/white in every capture (6 runs, `screencapture -l` works on the oversized window, so it is not a capture artefact) and, in 3 of the runs, crashed with `Unhandled page fault ... 7BF41239` after ~16 s, or exited by itself. This is the black screen the user got after my "pick WINDOW" advice, which was wrong: Wine's builtin ddraw does not render this game's window mode.
- My earlier runs did not cause it: a game started from a fresh `system.dat` (the file moved aside) shows the picture in FULL SCREEN, and the WINDOW black came with the WINDOW choice itself. I have no byte backup of the user's `system.dat` from before my first run (I only backed it up in the r2 test below), so the "before" state is not proven; the user saw the picture in the oversized window earlier, consistent with FULL SCREEN being the saved mode then.
- Working form, seen on screen: `wine explorer /desktop=Game,800x600 cmd /c <program>` with the game in FULL SCREEN mode: window exactly 800x600 and the whole picture (Options screen) fills it.

## What changed (branch `kc-ultimate-masters-fullscreen`, 2 commits, not pushed)
- `crates/library/data/game_desktops.json` (new): the list of games that must use the virtual desktop; KC Utimate Masters.exe.
- `crates/library/src/adapters/game_fixes.rs`: `on_desktop(program)` (reads the list like `own_window`).
- `crates/library/src/adapters/wine_installer.rs` `spec()`: `framed` is ignored for a program on that list, so the existing install (ready says `framed`) and new ones start with the `explorer /desktop=Game,<size>` form and no `ddraw=n,b`. `Launch` got `#[derive(Clone)]`. No profile, `ready` or recipe field changed; other games' launch commands are unchanged (test).
- Tests first (commit 1, red as it did not compile), then code: `a_game_that_needs_the_virtual_desktop_gets_it_even_if_it_was_set_up_framed`, `the_games_that_need_the_virtual_desktop_are_listed`.

## Changes in the user's data (all in this game's prefix, backed up)
- `prefix/drive_c/Program Files (x86)/Yu-Gi-Oh! Power of Chaos Common/system.dat`: the user's file (their saved WINDOW choice and sound volume) was moved aside and the game wrote a fresh default (FULL SCREEN, 16 bits). Backup of the user's file: `.../Yu-Gi-Oh! Power of Chaos Common/system.dat.eng-backup` and `/private/tmp/claude-501/s/470997086627/scratchpad/system.dat.before-fresh-test`. The fresh one is what makes the game open in FULL SCREEN again; I left it on purpose.
- `ddraw.ini` and `syswow64/ddraw.dll`: restored earlier, `cmp` identical to my backups of that moment (not to the pre-r1 state, which I never saved). `profile.json`, `ready`, other games untouched.

## Checks
Run: `cargo fmt --all --check` ok; `cargo clippy -p vuretro-library --all-targets -- -D warnings` ok; `cargo test -p vuretro-library --lib` 199 passed; `cargo test -p vuretro-core` ok (direct dependent). Skipped: src-tauri/UI (no change there), the other dependents of library beyond core.

## Verified / not verified
- Verified on screen: the launch form the code now produces, started by hand with the same command (not through the app), shows the full-screen picture in an 800x600 window.
- NOT verified: the app's own Play button with this branch (the running `tauri dev` is on main; it must be restarted from the branch or after merge); the game past the Options/title screen (duels, 16 vs 32 bit); that the desktop window is shown in front (not tested); the page-fault crash in WINDOW mode (not investigated further; the user should avoid WINDOW in the game's Options); other users' games with a saved WINDOW state.

## How the user tests
Restart the app from the branch/main with this change, press Play on KC Ultimate Masters: it should open an 800x600 window with the full picture. In the game's Options leave SCREEN on FULL SCREEN (do not choose WINDOW). To get their old settings back: close the game, copy `system.dat.eng-backup` over `system.dat` (it holds WINDOW, which shows black).
