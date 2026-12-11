---
id: handoff-kc-root-display
status: draft
date: 2026-12-11
author-role: engineer
sources: [crates/library/src/adapters/wine_installer.rs, crates/library/data/game_desktops.json, src-tauri/src/front.rs]
links: [2026-12-10-handoff-kc-ultimate-masters-fullscreen.md]
---
Role: engineer

# KC Ultimate Masters: root causes of the display complaints (investigation, no code change)

No code or data changed on branch `kc-root-display` (worktree `.claude/worktrees/eng-kc-root`): there is no root fix for "fill the screen" inside the project as it is. Not declared done.

## Evidence
1. FULL SCREEN cannot fill the display with what we ship. The game asks `SetDisplayMode 800x600x16` (+ddraw trace). Wine's mac driver answers -2 (`ChangeDisplaySettings ... returned -2`) because this Mac's display offers no 4:3 mode at all (CGDisplayCopyAllDisplayModes, duplicates included: smallest is 960x600; no 800x600), so macOS cannot scale it. cnc-ddraw (the only scaler we have) cannot be used: the exe has no `ddraw` import, it creates DirectDraw by COM (CLSID d7b70ee0-...), and cnc-ddraw's exports are only DirectDrawCreate/DirectDrawCreateEx (no DllGetClassObject, checked with `strings`), so it cannot be a COM server. Letting the game resize the desktop: `explorer /desktop=` only accepts Wine's standard sizes (1280x800 and 1512x940 fail with "Failed to set primary display settings"; 800x600 works), so a bigger black "letterbox" desktop is not available either, and it would not scale anyway.
2. WINDOW is not black in what I could see. With the user's WINDOW `system.dat` (their backup), in the app's launch form (`explorer /desktop=Game,800x600 cmd /c`) the picture renders (screen capture): top-left, no title bar, black strip below = what the user's screenshot 3 shows. Launched directly (no virtual desktop) WINDOW makes a normal macOS window 800x632, centred at (359,188) with title bar. I could NOT see its content: it opened behind other windows and `screencapture -l` returns white for an occluded window. So "WINDOW is black" is not reproduced; the black the user saw may be the live switch FULL -> WINDOW inside the game (not tried: it needs a click) or the 32 px strip. Not proven.
3. The generic "exec" Dock icons are extra Wine processes with windows: in a run that crashed, two "exec" icons appeared (the Wine debugger and the "Program Error" dialog); in the virtual desktop form there is a second Wine window besides the game (the `cmd.exe` console window, seen in the window list for non-800x600 desktops). The direct launch (no explorer) showed only the game icon. So the extra icon comes with the explorer/cmd host; I did not find a switch that hides it (not tried: activation policy of the host).
4. The game crashes by itself in every mode, intermittently: `Unhandled page fault on read access to 00002DC1 at address 7BF41239` (inside Wine's 32-bit kernel32; or `call_seh_handlers invalid frame ... Exception frame is not in stack limits`), 10-20 s after start. Seen now: direct WINDOW 2 of 5 runs, desktop FULL 2 of 2 runs. This is probably the real "black screen"/exit users get, and it is a game-versus-Wine-11.21 problem (guess: the game uses its own stack, Wine refuses the SEH frame). Out of scope; to log in the backlog.

## Options (decision for the PM / user)
| Option | What | Cost / risk |
|---|---|---|
| A (today, no change) | 800x600 virtual desktop, window centred by `center_window` (needs the Accessibility permission, which the user may not have granted: that is why it sat top-left) | not scaled; honest letterbox |
| B | Add `DllGetClassObject` to cnc-ddraw (MIT) and register it as the COM server | new vendored/built component: needs the TA (ADR); untested |
| C | dgVoodoo2 as DDraw wrapper | licence (freeware, not open source) and COM support not verified; I vendored nothing; needs a decision |
| D | Pin a Wine build whose crash does not happen | environment tool: PM |

## Checks
Run: none for code (nothing changed). Skipped: fmt/clippy/tests (no Rust/UI file touched).

## Test data left as found
Backed up to `/private/tmp/claude-501/s/470997086627/scratchpad/bk/` (system.dat, user.reg, system.reg, userdef.reg) and restored: `system.dat` is the state at the start of this session (fresh, FULL SCREEN); `user.reg`/`system.reg` restored. The user's WINDOW file is still `system.dat.eng-backup`. `ddraw.dll`/`ddraw.ini` in the game folder untouched. No wineserver of mine left running.

## Not verified
The app's own Play (I ran Wine by hand with the same arguments, Wine Staging 11.21 of the app's data dir); WINDOW content in a direct launch; live FULL -> WINDOW switch; anything past the title/Options screen; the Dock icon owner (inferred from windows and one screenshot); the Accessibility permission state of the user's app.

# Addendum r2: lock 800x600 with a title bar (option A done properly)

Stakeholder: keep a fixed 800x600 area, centred, no black strip, **with the macOS title bar** (the virtual desktop has none).

## Findings
- The game has switches: `-win` (window mode), `-16/-24/-32`, `-speedy`, `-nosound` (strings of the exe; the shipped `KC Utimate Masters - FAST.exe.lnk` uses `-speedy -full`). `-win` overrides the obfuscated `system.dat`, so nobody has to pick WINDOW in Options.
- Direct launch (no `explorer /desktop`) with `-win`, from the default FULL SCREEN `system.dat` (fresh): window list says 800x632 at (359,188) = 800x600 content + 32 px title bar, centred by macOS, 2 of 3 runs (3rd crashed before the check); only one Foreground Wine app, so one Dock icon.
- Without `-win`, direct launch in FULL state is a titled window of 1506x982 with the 800x600 picture in its corner (seen on screen), so `-win` is what makes it fixed-size.
- Second Dock icon: `explorer ... cmd /c` makes the `cmd.exe` console window a second Foreground Wine app (`lsappinfo`: 3 Wine apps with `cmd`, 2 without, one of them BackgroundOnly). The direct form has no `cmd`.
- Why the window sat top-left: `raise_wine_game` (front.rs) takes the FIRST regular app named `wine`; with `cmd /c` that may be the console, so `center_window` moved the wrong window (guess, not run); the permission file `accessibility-asked` is absent in the app data dir, so also possibly no Accessibility. With the direct form there is one app and macOS itself centres the window, so no permission is needed for centring.

## What changed (commits 4a3e01c tests first, then the code)
- `crates/library/data/game_windows.json`: KC entry with `"args": ["-win"]`.
- `crates/library/data/game_desktops.json`: text only (KC still must not be started framed; the existing install says `framed`).
- `crates/library/src/adapters/game_fixes.rs`: `OwnWindow.args` (optional), `own_window_args()`, shared `windows()`.
- `crates/library/src/adapters/wine_installer.rs` `spec()`: the own-window branch adds those args. GGST/NFS/plain games unchanged (existing test `a_game_that_wants_its_own_window_starts_directly_and_no_other_game_changes` passes).
- Test changed on purpose: `a_game_that_needs_the_virtual_desktop_gets_it_even_if_it_was_set_up_framed` became `..._its_own_window_...` (expected `[program, "-win"]`, zoom true, no ddraw override), because the requirement changed (title bar); my r2 test encoded the virtual desktop.

## Checks
Run: `cargo fmt --all --check` ok; `cargo clippy -p vuretro-library --all-targets -- -D warnings` ok; `cargo test -p vuretro-library --lib` 200 passed; `cargo test -p vuretro-core` ok. Skipped: other dependents (src-tauri, runner), UI (no change).

## Not verified
- The window CONTENT in the `-win` form: it opened behind other windows and an occluded capture is white; I raised nothing. The app's own raise brings it to the front. Evidence for rendering is indirect: the same direct form rendered the picture in a titled window earlier (screenshot), and the virtual desktop rendered WINDOW mode. The user must look.
- The app's own Play; the zoom step on an 800x632 window (code says a window that fits is left alone).
- The intermittent crash (7BF41239 / "frame not in stack limits") is NOT fixed: with `-win` 2 of 3 runs crashed within 8 s (earlier ~1 in 3). If it hits the user, the window dies with the "Program Error" dialog (and its own "exec" Dock icons). Separate defect to log; likely Wine 11.21 vs the game (guess).
- A first start with a saved WINDOW `system.dat` is the same as before (`-win` agrees with it).
- Prefix: `system.dat`, `user.reg`, `system.reg` restored from backups; no wineserver of mine left.

## How to test
Restart the app from this branch (`kc-root-display`), press Play on KC Ultimate Masters: expect one Dock icon, a titled 800x600 window centred. If the window is behind, click its Dock icon.
