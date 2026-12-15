---
id: DEF-DOC167-05
status: draft
date: 2026-12-15
author-role: tester
sources: docs/assets/diagrams/screen-map-app.mjs, docs/03-design/SCREEN-INVENTORY.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md
---
Role: tester

# DEF-DOC167-05 — screen-map-app alt text says Play from Home opens a game window; the picture shows it only from the Library
- Severity: minor   Priority (PM): to set
- Commit: main 983efb8 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep, Chrome headless   Frequency: always
- Found in: r1, docs/assets/diagrams/screen-map-app.mjs, docs/03-design/SCREEN-INVENTORY.md
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
Read the alt/desc of map 1 (SCREEN-INVENTORY line 94) and look at the rendered screen-map-app.svg: the Game window box hangs under Library only; Home has no Play arrow (map 2 has it).
## 2. Expected result
Alt text (= desc) describes what the picture shows (DIAGRAM-STYLE D18, D21).
## 3. Actual result
'Play from Home or the Library opens a game window' - only the Library edge is drawn.
## 4. Failing test / test to add
Re-run the check named in step 1 after the fix; no code test (document defect).
