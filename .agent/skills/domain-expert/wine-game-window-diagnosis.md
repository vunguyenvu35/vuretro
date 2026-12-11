---
id: wine-game-window-diagnosis
role: domain-expert
status: active
date: 2026-12-11
sources: docs/08-implementation/reports/engineer/2026-12-10-handoff-win-41-ggst-window.md; docs/08-implementation/reports/engineer/2026-12-10-handoff-kc-ultimate-masters-fullscreen.md; docs/08-implementation/reports/engineer/2026-12-11-handoff-kc-root-display.md; docs/04-wbs/backlog.md (WIN-41, WIN-42, WIN-45)
links: AGENT.md, docs/06-governance/process.md, .agent/skills/README.md
when-to-use: A PC game (Wine on macOS) does not open, closes by itself, or shows the wrong window, size or picture.
---
# Wine game window diagnosis

## When to use
A game started from vuretro opens in the wrong place, has no title bar, is black or white, is squeezed in a corner, shows two Dock icons, or exits. Find the cause with evidence before proposing a fix.

## Steps
1. Which build runs? `ps` for the app: is it `tauri dev` from main or from a branch? A fix on a branch is not in a main app (WIN-41 r4: the corner window came from the old launch form, the new code was not running).
2. Read the game's data under `~/Library/Application Support/dev.vuvn.vuretro/native/pc/<game>/`: `profile.json` (renderer, `window`, `size`), the `ready` file (e.g. `desktop`, `framed`), `wine-command.log` (the exact command and time of the last launch).
3. Reproduce by hand with the same engine, env and arguments as the app; stop only your own processes with that prefix's `wineserver -k`. Never pkill.
4. Empty logs mean errors are swallowed. Re-run with `VURETRO_WINEDEBUG` set. `+loaddll` shows which DLL really loads (builtin or native, full path); `+module` shows the modules. KC: `+loaddll` showed `C:\windows\system32\ddraw.dll ... builtin`, so the game folder's cnc-ddraw never loaded.
5. Match the symptom to a verified cause:
   - Borderless window top-left, no title bar: `explorer /desktop=Game,WxH` makes a borderless popup with no frame option (WIN-41 r1). A second Dock icon comes from `cmd /c` in that form: the console becomes a second Wine app (WIN-42 root-display r2, via `lsappinfo`). Direct launch has one icon, and macOS centres a titled window itself.
   - A DirectDraw game ignores the cnc-ddraw in its folder: it creates DirectDraw through COM (CLSID), has no `ddraw` import, and cnc-ddraw exports only DirectDrawCreate/DirectDrawCreateEx, no DllGetClassObject (checked with `strings`).
   - Cannot fill the screen: the game asks SetDisplayMode 800x600x16, the mac driver returns -2 (BADMODE) because the display has no 4:3 mode (smallest 960x600). `explorer /desktop=` took only Wine's standard sizes: 800x600 worked, 1280x800 and 1512x940 failed.
   - UE4 (GGST): `-windowed`, `-ResX` and `GameUserSettings.ini` keys are ignored or overwritten; the mode is in an encrypted `SYSTEM.sav` that cannot be edited without the key (WIN-41 r1, r3). The user picks Windowed in the game's options.
   - Game's own switch: look at the exe with `strings`. KC has `-win`, `-16/-24/-32`, `-speedy`, `-nosound`; `-win` overrides the saved `system.dat` and gave a titled 800x632 window (800x600 plus 32 px bar), centred.
   - Exits after 8-20 s with `Unhandled page fault ... 7BF41239` (Wine 11.21, 32-bit kernel32) or "frame not in stack limits": this is open defect WIN-45, not a diagnosis. Say it is open; do not blame the window mode.
6. Change one thing at a time; back up any prefix file you touch (`system.dat`, `.reg`, ini) and restore it, and say so.

## Evidence required
- The exact command from `wine-command.log` and the same one you ran by hand.
- A log line (+loaddll, SetDisplayMode, page fault) or a window list, not a guess. Screenshots must show the window not occluded.
- For every claim, label it seen on screen, seen in a log, or inferred.

## Pitfalls
- An occluded window capture is white (`screencapture -l`); it proves nothing about rendering. Raise it or ask the user to look (WIN-42).
- Advice given from memory was wrong once: "pick WINDOW in the game's Options" gave a black or crashing window with the builtin ddraw (KC r2 report). Test before advising.
- Do not assume your test run changed the user's state: back up first; KC's "before" state was never saved.
- Centring by the app needs the Accessibility permission, which may be missing; `raise_wine_game` takes the first app named `wine`, possibly the `cmd` console (a guess, not run).
- A GGST "title bar and buttons" result: not seen, the game never ran windowed in tests.

## Not verified
Report as not verified, unless you did it: the app's own Play button; the picture inside a `-win` or Windowed window; gamepad; the game beyond title and Options; other Macs, displays, Wine builds; the Dock icon owner (inferred from windows); hiding the `cmd` host icon (not tried: activation policy); a keyless edit of SYSTEM.sav (not tried); pinning another Wine build for WIN-45 (not tried).
