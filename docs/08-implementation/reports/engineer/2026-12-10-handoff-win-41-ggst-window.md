---
id: HANDOFF-WIN-41-r1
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
