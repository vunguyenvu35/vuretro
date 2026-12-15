---
id: DEF-DOC16R3-04
status: draft
date: 2026-12-15
author-role: tester
sources: docs/03-design/DIAGRAM-STYLE.md, docs/assets/diagrams/*.svg
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r3.md
---
Role: tester

# DEF-DOC16R3-04: DIAGRAM-STYLE D6 as amended still names legend swatches, but they and the accent bars are off the 5-grid
- Severity: trivial   Priority (PM): to set
- Commit: HEAD c478bd9 plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r3 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read D6 (line 52): every node, boundary, arrow point, legend swatch and the canvas width and height is a multiple of 5; exempt: label pills, sequence rows derived from pill heights, text baselines. Run a scan of rect x, y, width, height and arrow points of the 35 SVGs (my script: /private/tmp/claude-501/s/470997086627/scratchpad/grid.py).
## 2. Expected result
Guide and pictures agree (the point of DEF-DOC16R2-07).
## 3. Actual result
Canvas sizes: all 35 are multiples of 5 (fixed). Alt texts: 35 of 35 equal the desc (fixed). Still off grid: legend swatches (26 x 18 at x 102, 195, ...; the legend arrow samples start at odd x), the 8 px wide accent bars on third-party nodes (er-*, charter-context, c4-containers, srs-product-perspective, seq-*), the inner outline of the Ended state (state-netplay-session), and in the sequence diagrams the frames and message rows (these are covered by the exemption). So the legend swatch and accent bar cases contradict the amended rule. No visible effect. Either add them to the exemptions or change the kit.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
