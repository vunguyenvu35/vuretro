---
id: DEF-DOC167-10
status: draft
date: 2026-12-15
author-role: tester
sources: docs/05-quality/TEST-PLAN.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12-r2.md
---
Role: tester

# DEF-DOC167-10 — TEST-PLAN UI test counts are behind main (454 vs 498, 2 render tests vs 4)
- Severity: minor   Priority (PM): to set
- Commit: main 61526d7 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep   Frequency: always
- Found in: r2 (main moved from 983efb8, the head of r1, to 61526d7 when UI-PCART step 6 was merged at 08:50; the documents were written against 983efb8)
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
1. At HEAD run `grep -rhE '^\s*(test|it)\(' ui/src --include='*.test.js' | wc -l`: 498 (r1 method gave 454 at 983efb8). The `npm test` list in package.json now holds 39 files (34 at r1): added `pcIcons.test.js`, `pcIcons.wiring.test.js`, `tileArt.test.js`, `ArtPlate.render.test.js`, `Tile.render.test.js`.
2. TEST-PLAN lines 54, 160-165 say 454 UI tests, 574 node tests, 1,462 in all, 32 files, and "two rendered components (Shelf, SystemFilter)".
## 2. Expected result
Counts as of the head the plan names; now 498 UI, 618 node (498 + 120), 1,506 in all (888 Rust unchanged: no file under crates/ or src-tauri/ changed); four components with render tests (Shelf, SystemFilter, Tile, ArtPlate) plus the PcWizard render test; "the other 40 or so components" still holds.
## 3. Actual result
Stale as listed. Untested-module list is still right (11 modules; `pcIcons` and `tileArt` have tests). The `ls | wc -l` wording and the L5 ARCHITECTURE reference (section 12, Design detail) are now correct (DEF-07 fixed).
## 4. Failing test / test to add
Re-run the counts after the fix; no code test (document defect).
