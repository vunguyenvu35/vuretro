---
id: DEF-DOC164-01
status: draft
date: 2026-12-15
author-role: tester
sources: docs/01-business-analysis/USE-CASES.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-3-to-16-6.md
---
Role: tester

# DEF-DOC164-01 — USE-CASES.md calls the shelf-drag ids RG1..RG6 and 'RG1..'; the spec uses DRG1..DRG29
- Severity: minor   Priority (PM): to set
- Commit: HEAD 80401de plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node scripts/docs-linkcheck.mjs)   Frequency: always
- Found in: r1, docs/01-business-analysis/USE-CASES.md   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read USE-CASES.md section 1 (id prefix list: "`RG1..` (ui-09-home-shelf-drag ...)"), UC-15 row ("RG1..RG6 (shelf drag)") and section 7 ("`RG1..`"). Run `grep -oE "DRG[0-9]+" docs/01-business-analysis/spec/ui-09-home-shelf-drag.md | sort -u | wc -l` and `grep -c "\bRG[0-9]" docs/01-business-analysis/spec/ui-09-home-shelf-drag.md`.
## 2. Expected result
The ids are quoted as written in the spec ("as written in that spec", USE-CASES line 16). SRS.md uses DRG correctly.
## 3. Actual result
The spec has DRG1 to DRG29; no id starts with RG. The traceability cell "RG1..RG6" does not match any id, and the range RG1..RG6 also covers only part of the 29 rows with no reason given.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
