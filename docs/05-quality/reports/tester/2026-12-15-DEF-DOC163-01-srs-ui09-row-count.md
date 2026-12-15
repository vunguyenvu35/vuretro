---
id: DEF-DOC163-01
status: draft
date: 2026-12-15
author-role: tester
sources: docs/01-business-analysis/SRS.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-3-to-16-6.md
---
Role: tester

# DEF-DOC163-01 — SRS.md says ui-09-home has 95 table rows; the spec has 89
- Severity: minor   Priority (PM): to set
- Commit: HEAD 80401de plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node scripts/docs-linkcheck.mjs)   Frequency: always
- Found in: r1, docs/01-business-analysis/SRS.md   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read SRS.md section 6.3 (table "UI-09-R<n> and related, 95 table rows") and section 6.5 ("ui-09-home 95"). Run `grep -cE "^\| *UI-09-R" docs/01-business-analysis/spec/ui-09-home.md` and `grep -oE "UI-09-R[0-9]+[a-z]?" docs/01-business-analysis/spec/ui-09-home.md | sort -u | wc -l`.
## 2. Expected result
The count equals the rows of section 3 of the spec.
## 3. Actual result
Both commands give 89 (section 3 has 14 table headers and 89 data rows). The SRS says 95. DRG (29) and the 235 REQ total are right.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
