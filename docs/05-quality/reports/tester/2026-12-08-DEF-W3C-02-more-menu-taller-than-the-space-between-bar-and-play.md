---
id: DEF-W3C-02
status: new
date: 2026-12-08
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V58, V4)
links: docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3c.md
---
Role: tester

# DEF-W3C-02 — The "..." menu of a game with save states reaches above the top bar's safe space and does not scroll (1280x800), and covers the whole top bar at 1000x640
- Severity: minor   Priority (PM): P3 (proposed)
- Commit: branch ui-09-w3c (uncommitted)   Environment: macOS, headless Chrome, mock (`#home`)   Frequency: always
- Found in: W3 step 5, measurement of V58   Owner: Engineer   Status: new
## 1. Steps to reproduce
Open Home (`#home`), focus the first game (Sample Shooter: 3 save states), Down to Play, Right to "...", Enter. Measure `.menu` at 1280x800 and at 1000x640. (The game has 12 rows: Play from the start, 3 slots, Set a cover, favorites, Rename, Show in folder, Apply patch, Remove.)
## 2. Expected result
V58: bottom = Play top - 16u (met), top not above bar bottom + 24u; when taller than that space it scrolls. V4: no menu row closer to a window edge than the safe margin - 1.
## 3. Actual result
- 1280x800 (u 0.85): menu top 80.6 px, height 557.4, bar bottom 87.6, required top 108; `scrolls` false. The menu overlaps the bottom of the tab strip by 7 px. (The mockup menu at the same size has 11 rows because it has no "Set a cover…" row, and fits.)
- 1000x640: menu top 20 px (above the safe margin 32 and above the bar's top 32), so it covers Back, the tabs and the icons; it scrolls (`scrollHeight > clientHeight`) but at the wrong limit.
- 1920x1080 and 1280x480 fit or are capped as designed.
- Evidence: `docs/03-design/UI-09/real/w3c-menu-1280x800.png`, `w3c-menu-1000x640.png`.
## 4. Failing test / test to add
Extend `home:menu-bottom` (or add a case) with a menu of 12 rows at 1280x800 and 1000x640: menu top >= bar bottom + 24u. `menuPlacementProblems` only checks that the menu clears the button.
## 5. Notes on cause
`ContextMenu` caps the height by the viewport (`placeMenu` pad 20), not by the Home bar's bottom + 24u. The veil is on and the menu is usable, so the effect is visual.
