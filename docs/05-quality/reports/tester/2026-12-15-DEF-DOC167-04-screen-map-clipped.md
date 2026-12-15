---
id: DEF-DOC167-04
status: draft
date: 2026-12-15
author-role: tester
sources: docs/assets/diagrams/screen-map-library.svg, screen-map-home.svg, docs/03-design/SCREEN-INVENTORY.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md
---
Role: tester

# DEF-DOC167-04 — Screen maps 2 and 3 draw an arrow label and an arrow outside the canvas (clipped)
- Severity: minor   Priority (PM): to set
- Commit: main 983efb8 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep, Chrome headless   Frequency: always
- Found in: r1, docs/assets/diagrams/screen-map-library.svg, screen-map-home.svg, docs/03-design/SCREEN-INVENTORY.md
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
Render screen-map-library.svg in Chrome headless at its viewBox size (1080 x 695): the Details panel to Macros arrow leaves at x=1090 and returns at x=1090, y 335 and 555, beyond the right edge; its label rectangle is at x=1100.8. screen-map-home.svg (1180 wide): the label rectangle of the Game menu to Remove confirmation edge is at x=1190.8.
## 2. Expected result
DIAGRAM-STYLE D15 (margin at least 40 px) and D12 (label visible): every element inside the canvas.
## 3. Actual result
In the picture of map 3 the edge to Macros appears to start at the right border of the Details panel and enter Macros from the right edge with no visible label; map 2's edge label is invisible. The relation Details panel to Macros is hard to read. Source .mjs files need the edge routed inside the canvas.
## 4. Failing test / test to add
Re-run the check named in step 1 after the fix; no code test (document defect).
