---
id: DEF-W3C-10
status: new
date: 2026-12-09
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V45, V45b, V47, V43b, 15.5)
links: docs/05-quality/reports/tester/2026-12-09-test-UI-09-W3c-r2.md
---
Role: tester

# DEF-W3C-10 — Text contrast just under 4.5:1 in two cases the r2 fix does not reach (1280x800 blur off over a bright picture; 1000x640 over a light system scene)
- Severity: minor   Priority (PM): P3 (proposed); the Designer decides whether V45 applies to the scene kind
- Commit: branch ui-09-w3c (uncommitted, r2)   Environment: macOS, Chrome 158 headless, mock, my own fixtures   Frequency: always
- Found in: W3 step 5 retest r2, V45 / V45b / V47  Owner: Engineer (scrim) or Designer (scope)   Status: new
## 1. Steps to reproduce
Script `r2/contrast.mjs <mode> <WxH> 8` (text hidden, page photographed, max luminance in each 40x20 box along every text, WCAG ratio against the text colour; 9 games stepped with ArrowRight; the worst per text is reported).
- Fixture "blocks": every `canvas.toDataURL` of the page returns 8x8 px blocks of a random colour, each channel 170 to 255 (all covers, thumbnails are then bright but accepted as pictures: hero kind `picture`). Blur off by `prefers-reduced-motion: reduce`.
- Fixture "noise": per-pixel noise 228 to 255 (rejected by `plausible()`, so every hero becomes the system scene, kind `logo`): this is the case "game without a usable cover", for the light systems (Super Nintendo, Game Boy Advance).
## 2. Expected result
V45 as amended: 4.5 for `--text` and `--text-2` at all four windows (the limit is "unchanged at all four windows"); V45b names the two small windows; V47: with blur off V45 holds again.
## 3. Actual result (minimum per text; ratios)
| Fixture, window | title | info line | everything else |
|---|---|---|---|
| blocks, 1000x640, blur on / off | 7.66 / 7.66 | 5.54 / 5.54 | at least 5.92 |
| blocks, 640x400, blur on / off | 7.76 / 7.76 | 5.45 / 5.45 | at least 5.92 |
| blocks, 1920x1080, blur on / off | 8.25 / 8.25 | 6.03 / 6.03 | at least 6.06 |
| blocks, 1280x800, blur on | 8.24 | 4.60 | at least 5.98 |
| **blocks, 1280x800, blur off** | 8.24 | **4.46 (Neo Geo)** | at least 6.19 |
| scene, 1280x800 and 1920x1080 and 640x400 | at least 4.59 | at least 4.55 | at least 6.4 |
| **scene, 1000x640 (blur does not apply)** | **4.33 (Super Nintendo)** | **4.48 (Game Boy Advance)** | at least 6.55 |
So V45b is met at the two small windows over the bright picture (DEF-W3C-06 is fixed: before r2 the Tester measured 4.34 and 4.18). The two failing cases are not covered by V45b: the info line at 1280x800 with blur off is 0.04 under, and over a light system scene at the minimum window the title is 0.17 and the info line 0.02 under (the scene scrim is the "unchanged" .28/.50). The default mock (`#home`, no fixture) is fine at 1000x640 and 640x400 (worst 5.54 info, 7.66 title). The Engineer's own run of `home:contrast` did not run blur off at the large windows ("not run" in the handoff) and does not use a scene.
## 4. Failing test / test to add
`home:contrast`: add blur off at 1280x800 and 1920x1080, and a scene hero (a game whose cover is implausible, system Super Nintendo or Game Boy Advance) at 1000x640. My scripts are in the scratchpad: `r2/contrast.mjs`.
## 5. Notes on cause
Same cause as DEF-W3C-06: the scrims are fractions of the height but the info line is at 62.9 % of the height at 1000x640. The compact scrim of V43b is for pictures only (the Designer's ruling left the scene scrims as they were).
