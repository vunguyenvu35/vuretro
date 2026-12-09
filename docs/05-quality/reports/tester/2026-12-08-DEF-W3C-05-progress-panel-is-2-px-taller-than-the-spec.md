---
id: DEF-W3C-05
status: new
date: 2026-12-08
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V37, section 7 table)
links: docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3c.md
---
Role: tester

# DEF-W3C-05 — The progress panel with a thumbnail is 198 u high, the spec says 196 u (+/- 1)
- Severity: minor   Priority (PM): P4 (proposed)
- Commit: branch ui-09-w3c (uncommitted)   Environment: macOS, headless Chrome   Frequency: always
- Found in: W3 step 5, V37   Owner: Engineer   Status: new
## 1. Steps to reproduce
Open Home, first game (3 save states), read `.panel` box at 1920x1080 and at 1280x800.
## 2. Expected result
V37 / table: height with a thumbnail 196u (196 px at u 1; 166.6 px at u 0.85), +/- 1; bottom = Play bottom.
## 3. Actual result
198 px at 1920x1080 (top 772), 168.6 px at 1280x800 (top 543.8, expected 545.8); width 560 / 476 and the bottom are right. The 1 px border is counted on top of 156 + 2 x 20 padding.
## 4. Failing test / test to add
Add the panel height to `homeOpenProblems`.
## 5. Notes on cause
`.panel` is `box-sizing: border-box` with padding 20u and a 1 px border, so 196u of content+padding becomes 198; the thumbnail is 156u. Fix by padding 19.5u or by letting the height rule read 198 (Designer).
