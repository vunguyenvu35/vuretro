---
id: DEF-DOC167-06
status: draft
date: 2026-12-15
author-role: tester
sources: docs/assets/diagrams/test-levels.mjs, docs/05-quality/TEST-PLAN.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md
---
Role: tester

# DEF-DOC167-06 — test-levels.svg is 1770 px wide, above the 1700 px maximum of DIAGRAM-STYLE D20
- Severity: minor   Priority (PM): to set
- Commit: main 983efb8 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep, Chrome headless   Frequency: always
- Found in: r1, docs/assets/diagrams/test-levels.mjs, docs/05-quality/TEST-PLAN.md
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
Read viewBox of docs/assets/diagrams/test-levels.svg: 0 0 1770 545. DIAGRAM-STYLE D20: natural width at most 1700 px, readable on GitHub without zoom.
## 2. Expected result
width at most 1700 (the other seven new SVGs are at most 1690).
## 3. Actual result
1770 px. Everything else in the picture reads correctly (rendered and looked at, text and arrows inside the canvas, contrast fine).
## 4. Failing test / test to add
Re-run the check named in step 1 after the fix; no code test (document defect).
