---
id: DEF-DOC167-08
status: draft
date: 2026-12-15
author-role: tester
sources: docs/03-design/SCREEN-INVENTORY.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md
---
Role: tester

# DEF-DOC167-08 — SCREEN-INVENTORY small inaccuracies: Blur setting has no UI, update toast source, OV-10 omitted from the no-spec list, home-cold caption
- Severity: minor   Priority (PM): to set
- Commit: main 983efb8 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep, Chrome headless   Frequency: always
- Found in: r1, docs/03-design/SCREEN-INVENTORY.md
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
1. PN-06 lists 'Blur Auto, On, Off' as a state; `setBlurSetting` in ui/src/lib/motion.svelte.js has no caller in ui/src, so no control exists (UI.md line 66 promises a seventh Settings tab 'Home', not built; the inventory's six-tab count is right but section 7 does not flag this stale UI.md line).
2. OV-08 source: the toast is raised through `toast()` by `lib/updateNotice.svelte.js`, started from App.svelte line 36 (Home.svelte only passes state); the 'not located' note in section 7 can be closed.
3. OV-10 has Spec 'none' but is not in the section 7 list of '10 screens with no spec' (the list has 10 without it; the table has 11 rows with none or no screen spec).
4. Section 4 row 'Home first frame (mock data)' for home-cold.png: the picture shows a loaded shelf with icons and names, not the loading frame (flat tiles, no text) that SC-01 describes.
## 2. Expected result
Statements match code and each other.
## 3. Actual result
As listed. Counts (9 + 11 + 7 + 10 = 37; 7 app.view values + 2 empty states = 9; 17 'wanted' rows) and the 15 sampled rows are correct.
## 4. Failing test / test to add
Re-run the check named in step 1 after the fix; no code test (document defect).
