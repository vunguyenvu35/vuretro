---
id: DEF-DOC16R2-07
status: draft
date: 2026-12-15
author-role: tester
sources: docs/assets/diagrams/*.mjs, docs/03-design/DIAGRAM-STYLE.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r2.md
---
Role: tester

# DEF-DOC16R2-07: Diagrams deviate from D6 (grid of 5) in frames and canvas heights, and 17 alt texts differ from the SVG desc
- Severity: trivial   Priority (PM): to set
- Commit: HEAD 5f7ab4d plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r2 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Parse the SVGs: rect x,y,width,height not a multiple of 5 (label pills sized to text; seq frames at y 1089, 643, 426, 1103; canvas heights such as 743, 483, 673, 813). Compare the alt text of each embed with the `<desc>` (17 of the 35 embeds differ, in ARCHITECTURE, DATA-DICTIONARY, GLOSSARY, NETPLAY).
## 2. Expected result
D6: every coordinate and size is a multiple of 5 (text baselines excepted). DIAGRAM-STYLE section 1: alt text = the desc sentence.
## 3. Actual result
Label pills and canvas heights follow content, the sequence frames sit on odd rows. The 17 alt texts are shorter paraphrases of the desc, accurate and present. No visible effect; either the guide or the generator should be adjusted so that guide and pictures agree.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
