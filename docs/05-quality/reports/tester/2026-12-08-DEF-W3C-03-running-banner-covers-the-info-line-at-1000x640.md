---
id: DEF-W3C-03
status: new
date: 2026-12-08
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V67, V41, V4)
links: docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3c.md
---
Role: tester

# DEF-W3C-03 — While a game runs, the "Playing" banner covers the title block's info line at 1000x640 and the toast overlaps the shelf
- Severity: minor   Priority (PM): P3 (proposed)
- Commit: branch ui-09-w3c (uncommitted)   Environment: macOS, headless Chrome, mock `#home,slow`   Frequency: always (at this window size)
- Found in: W3 step 5, measurement of V67   Owner: Engineer / Designer   Status: new
## 1. Steps to reproduce
Open Home at 1000x640 (`#home,slow`), Enter on the first game (the mock starts it), wait 1.2 s. Read `.banner`, `.stack .toast`, `[data-caption]`, `.shelf`.
## 2. Expected result
V67: the banner "does not intersect the shelf, the title block, Play or the panel; all of it inside the safe area"; toasts stay inside the safe area (V4).
## 3. Actual result
- 1000x640: banner box 50, 378.5 to 402.2, 478.8 (it wraps to three lines, 100 px high); the title block spans y 331.2 to 402.6, so the banner covers the info line "Neo Geo · Last played 2 h ago" (only its first letter shows). The toast "Started Sample Shooter" is at y 310 to 370, over the lower edge of the shelf (bottom 317.6) and the tiles.
- 1280x800: banner 530.5 to 630.8 and toast 462 to 522, no overlap (left, bottom and widths match V67).
- Evidence: `docs/03-design/UI-09/real/w3c-running-1000x640.png`.
## 4. Failing test / test to add
A `home:states` step: start a game, then assert the boxes of banner, caption, shelf, Play and panel do not intersect at 1000x640 (V41/V67).
## 5. Notes on cause
The spec's open band at 1000x640 is 96.6 px and the banner needs 100 px at three lines; the design left no room. The Designer should decide (one-line banner at Home, or let the banner replace the info line).
