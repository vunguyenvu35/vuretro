---
id: DEF-DOC16R2-04
status: draft
date: 2026-12-15
author-role: tester
sources: docs/01-business-analysis/GLOSSARY.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r2.md
---
Role: tester

# DEF-DOC16R2-04: GLOSSARY.md still says its diagrams are Mermaid and not rendered, and lists two USAGE contradictions that are fixed
- Severity: minor   Priority (PM): to set
- Commit: HEAD 5f7ab4d plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r2 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read GLOSSARY.md section 8 line 1 ("The Mermaid diagrams were not rendered...") and "Links were written by hand and not checked with docs-linkcheck"; read open questions Q-06 and Q-07 (USAGE says state1..state4; coin on and off by default). Then `git diff docs/09-user-guide/USAGE.md` and `grep -rn --include=*.md "mermaid" docs/01-business-analysis/GLOSSARY.md`.
## 2. Expected result
After the redraw the glossary has no Mermaid; its notes describe the document as it is now. Q-06 and Q-07 are resolved by the USAGE changes in the same working tree (10 slots; insert-coin off by default), as the PM already recorded.
## 3. Actual result
Section 8 describes Mermaid diagrams that no longer exist (the four diagrams are SVG, rendered by Chrome headless in this round). Q-06 and Q-07 are still listed as open observed conflicts although USAGE.md was fixed. The links note is also out of date (this round: 110 links in the file all resolve).
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
