---
id: DEF-DOC16R2-05
status: draft
date: 2026-12-15
author-role: tester
sources: docs/assets/diagrams/use-cases-windows.mjs, use-cases-setup-console.mjs, c4-context.mjs
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r2.md
---
Role: tester

# DEF-DOC16R2-05: Arrowheads of include, extend and hand-over edges are covered by their label; c4-context groups ScreenScraper under the thumbnails host
- Severity: minor   Priority (PM): to set
- Commit: HEAD 5f7ab4d plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r2 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Render `use-cases-windows.svg` and `use-cases-setup-console.svg` with Chrome headless (`--screenshot`, window size = viewBox) and look at the 40 px vertical edges UC-10 to UC-11 ("extend: disc found"), UC-10 to UC-09 and UC-09 to UC-12 ("include"), UC-19 to UC-02 ("hand over"). Open `c4-context.svg` and compare its bottom-right box with SECURITY-PRIVACY.md section 5.
## 2. Expected result
DIAGRAM-STYLE D12 and D11: one arrowhead per end, readable direction; the label sits on its own line and does not hide the arrow. D21: content equals the source.
## 3. Actual result
The edges are 40 px long, the label pill is centred on them and the 16 px arrowhead lies under it, so the direction of include, extend and hand over cannot be read (the path has marker-end, the render shows a bare line or a stub). Meaning of the picture then rests on the label word alone, and "extend" and "include" point the way the UML convention does not make obvious. Separately, c4-context.svg title says "three web sources" and the box "thumbnails.libretro.com" carries the text "ScreenScraper cover art, opt-in"; ScreenScraper is another host (api.screenscraper.fr), and winetricks/raw.githubusercontent and the Road Rash clone are further hosts (SECURITY-PRIVACY lists them). Kept to the Designer: make the edge longer or place the label beside the line; name the ScreenScraper host or give it its own box.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
