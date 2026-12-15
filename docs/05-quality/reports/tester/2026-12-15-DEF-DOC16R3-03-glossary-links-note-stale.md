---
id: DEF-DOC16R3-03
status: draft
date: 2026-12-15
author-role: tester
sources: docs/01-business-analysis/GLOSSARY.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r3.md
---
Role: tester

# DEF-DOC16R3-03: GLOSSARY.md section 8 still says the links were not checked
- Severity: trivial   Priority (PM): to set
- Commit: HEAD c478bd9 plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r3 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read GLOSSARY.md section 8, fourth bullet ("Links were written by hand and not checked with scripts/docs-linkcheck.mjs"). Run a link check of the file (110 links, anchors included).
## 2. Expected result
The note describes the document as it is: the Mermaid note and Q-06 and Q-07 were fixed in this round; the links note is the third item of DEF-DOC16R2-04.
## 3. Actual result
Mermaid note and Q-06 and Q-07 are fixed. The links bullet is unchanged; in this round all links in the file resolve (own checker: 0 broken). The bullet is a statement about the authors process and is not false, only out of date.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
