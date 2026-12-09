---
id: DEF-W3C-07
status: new
date: 2026-12-09
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V102b, V58, V4)
links: docs/05-quality/reports/tester/2026-12-09-test-UI-09-W3c-r2.md
---
Role: tester

# DEF-W3C-07 — The right-click menu on a tile is not capped: at 1000x640 and 640x400 it rises over the top bar and does not scroll
- Severity: major   Priority (PM): P2 (proposed; same class and same window as DEF-W3C-02 of r1)
- Commit: branch ui-09-w3c (uncommitted, r2)   Environment: macOS, Google Chrome 158 headless over CDP, mock backend (`#home`)   Frequency: always
- Found in: W3 step 5 retest r2, V102b (new final text of section 15.2, written by the Designer while this retest ran; judged against that text, not as a slip of the Engineer's r2 round)  Owner: Engineer   Status: new
## 1. Steps to reproduce
1. `npm run build`, serve `ui/dist`, open `/#home` at 1000x640 (also 640x400 and 1280x800).
2. Right-click (a real `Input.dispatchMouseEvent`, button right) the current tile, "Sample Shooter" (3 save states, 10 rows).
3. Read `.menu` and `[data-bar]` boxes (script: scratchpad `r2/rc.mjs`).
## 2. Expected result
V102b: every Home menu, also the right-click menu on a tile (no anchor): inside the safe area, top >= bar bottom + 24u (-1), `overflow-y` auto when taller than the room, the V103 rules for the header and the last row. "A tile menu that already uses the window-based cap passes if it meets these numbers; otherwise it is a defect."
## 3. Actual result
| Window | menu top | bar bottom + 24u (required) | menu height | scrollHeight / clientHeight |
|---|---|---|---|---|
| 1000x640 (u 0.85) | 62.6 | 100.0 | 557.4 | 555 / 555 (no scroll) |
| 1280x800 | 216.0 | 108.0 | 557.4 | passes (fits) |
| 640x400 (u 0.5) | 50.0 | 60.0 | 330.0 | 328 / 328 (no scroll) |
So at the real minimum window the menu covers the lower 17 px of the top bar and the tabs under it, 37.4 px above the required line, and nothing scrolls. Every row is still visible and usable. Screenshots: scratchpad `r2/rc-1000x640.png`, `rc-640x400.png`.
## 4. Failing test / test to add
Add a right-click step to `home:menu-bottom` (V102b) at all four windows with the 3-slot game: top >= bar bottom + 24u, overflow auto when taller, header pinned and last row reachable. I ran the same measurement by hand: red now.
## 5. Notes on cause
`openMenu(e, items, title, opts)` stores `cap: null` (ui.svelte.js); only `openMenuAt` from the "..." button receives `homeMenuCap`. `ContextMenu.svelte` takes `ctx.cap` only for the anchored case. Pass `cap` from the tile handler (`tileMenu` in Home.svelte) too, computed from the bar bottom and the window bottom margin.
