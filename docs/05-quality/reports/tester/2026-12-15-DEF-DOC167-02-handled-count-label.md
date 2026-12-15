---
id: DEF-DOC167-02
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/INTERFACE-SPEC.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md
---
Role: tester

# DEF-DOC167-02 — INTERFACE-SPEC libretro table row labelled 'Handled, returns true (33)' lists 26 commands
- Severity: minor   Priority (PM): to set
- Commit: main 983efb8 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep, Chrome headless   Frequency: always
- Found in: r1, docs/02-architecture/INTERFACE-SPEC.md
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
Count the names in the row at line 394: 26. Add the 6 'Acknowledged' (line 395) = 32, plus conditional SET_HW_RENDER = 33 (environment_cb arms in crates/runner/src/frontend.rs: 35 arms = 33 handled + 2 refused).
## 2. Expected result
The row label states the number that the whole of rows 1 to 3 add up to.
## 3. Actual result
The total 33 is right, the row label is not: 26 in that row. Also GET_VARIABLE and SET_VARIABLE can return false (the doc says so in the cell), so 'returns true' is loose.
## 4. Failing test / test to add
Re-run the check named in step 1 after the fix; no code test (document defect).
