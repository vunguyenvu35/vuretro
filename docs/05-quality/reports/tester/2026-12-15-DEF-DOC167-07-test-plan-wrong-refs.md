---
id: DEF-DOC167-07
status: draft
date: 2026-12-15
author-role: tester
sources: docs/05-quality/TEST-PLAN.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md
---
Role: tester

# DEF-DOC167-07 — TEST-PLAN cites a non-existent module 'home/api', a wrong ARCHITECTURE section, and stale file counts
- Severity: minor   Priority (PM): to set
- Commit: main 983efb8 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep, Chrome headless   Frequency: always
- Found in: r1, docs/05-quality/TEST-PLAN.md
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
1. Section 12 row 'ui/ logic' lists 'home/api': ui/src/lib has api.js and no home/ folder. It also lists motion.svelte and updateNotice.svelte as untested although motion.test.js and updateNotice.test.js exist (they test the pure sibling); the real list of lib modules with no test file is api, heroCanvas, homeState, lazyCovers, links, mock, scope, store.svelte, ui.svelte, update.svelte, welcome (11 by my count, 13 in the plan).
2. Section 4 row L5 cites 'ARCHITECTURE section 7' for the self-tests; they are at ARCHITECTURE.md line 313, under '12. Design detail'.
3. Section 10 says 146 files, 75 DEF in docs/05-quality/reports/tester/; at test time: 148 files, 76 DEF (the directory moved while the plan was written; it should say 'about' or give the head).
## 2. Expected result
Each file reference resolves; counts either exact or marked approximate.
## 3. Actual result
As listed. All test counts (888 = 883 + 5, 574 = 454 + 120, per-crate, 34 files) and the 24 NFR / 14 gap figures are correct.
## 4. Failing test / test to add
Re-run the check named in step 1 after the fix; no code test (document defect).
