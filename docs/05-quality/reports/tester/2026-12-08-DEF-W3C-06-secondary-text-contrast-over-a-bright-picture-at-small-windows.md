---
id: DEF-W3C-06
status: new
date: 2026-12-08
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V45, V43)
links: docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3c.md
---
Role: tester

# DEF-W3C-06 — The info line (--text-2) falls below 4.5:1 over a very bright picture at 1000x640 and 640x400
- Severity: minor (spec-level; the numbers of V43 are implemented exactly)   Priority (PM): P3 (proposed)   Frequency: always for such a picture
- Commit: branch ui-09-w3c (uncommitted)   Environment: macOS, headless Chrome; the test picture is made by patching `canvas.toDataURL` in a scratch page: 8x8 px blocks of random colour with every channel in 170-255 (it passes `plausible()`; a pure white or noise picture is rejected and shows the brand scene instead)
- Found in: W3 step 5, V45 on the real page   Owner: Designer (rule), Engineer   Status: new
## 1. Steps to reproduce
Boot a page with the patch (script in the tester's scratchpad, `w3c/m4.mjs white <WxH>`), open Home, hide all text, screenshot, take the maximum luminance of each 40 x 20 px box along the text and compute WCAG contrast against the text colour.
## 2. Expected result
V45: at least 4.5:1 for `--text-2` (info line) and `--text` over a white picture, the top zone included.
## 3. Actual result
Info line: 6.5 at 1920x1080, 4.65 to 4.72 at 1280x800, 4.34 at 1000x640, 4.16 at 640x400. Every other text (title, tabs, Back, clock, icons, hints, panel labels) is 6.0 or more at all four windows. Over the brand scene (33 system colours incl. the grey fallback) the worst info line is 4.93 to 5.53 (V82 holds), and over a dark picture it is 5.0 or more.
The info row sits at 59 to 63 % of the window height at 1000x640 where the top scrim has already faded to zero (46 % solid, 0 at 62 %).
## 4. Failing test / test to add
A `home:*` contrast case with a bright plausible picture at 1000x640 (the pure judge `contrastRatio` exists in `ui-shots.lib.mjs`).
## 5. Notes on cause
Not an implementation error: scrim alpha .64, solid to 46 %, zero at 62 %, dim .32 are all as in V43. The spec's "pure white" cannot occur in the app, and its arithmetic for the info row only holds at the mockup's window. The Designer should decide whether the top scrim must reach the info row at small windows.
