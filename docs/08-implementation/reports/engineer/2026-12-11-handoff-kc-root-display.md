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
