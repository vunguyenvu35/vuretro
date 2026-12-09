---
id: DEF-013
status: new
date: 2026-12-07
author-role: tester
sources: test DES-17 r1
links: docs/05-quality/reports/tester/2026-12-07-test-DES-17-r1.md, docs/03-design/DES-17/real/after/tester-sidebar-expanded-hover-180px.png
---
# DEF-013 — the new fold button covers the last letter of "Vuretro" when the sidebar is at its minimum width (180 px)
- Severity: major (a regression in the very control being redesigned; the user is sensitive to exactly this spot)   Priority (PM): P2
- Commit: 31e50f6 (branch worktree-agent-ab89465dde5fddb3a)   Environment: macOS, headless Chrome 158, built `ui/dist`, mock backend   Frequency: always
- Found in: DES-17 r1, extra case (180 px, not shot by the Engineer)   Status: new   Owner: Engineer
## 1. Steps to reproduce
1. `npm run build`; open the built UI with `localStorage['vuretro.sidebar'] = '180'` (the minimum the drag handle allows, `SIDEBAR_MIN` in `ui/src/lib/layout.js`), window 1280x800.
2. Put the pointer on the sidebar.
## 2. Expected result
The button does not cover the brand (screen-spec section 6: "touch the end of the name only at an extra-wide name"; section 3: "level with the name so the tagline stays clear"). The old circle never covered text.
## 3. Actual result
Button box x 141-169, y 9-37; the name box is x 70-145, so the button (opaque `--surface` fill) hides the right part of the final "o": it reads "Vuretr". See `docs/03-design/DES-17/real/after/tester-sidebar-expanded-hover-180px.png` (4x crop). At 224 px (default) the button is clear (name box ends 191; tagline starts 1 px below the button's bottom edge, 38 vs 37).
## 4. Failing test / test to add
No UI component test infrastructure exists; add a rendered check: a `sidebar:expanded-hover` scenario at width 180 (a `--size`-independent localStorage seed) and assert `fold.left >= name.right` in the page, or keep a shot in the design folder.
## 5. Notes on cause (optional)
`.fold` is absolutely positioned at `right: 10px` with no room reserved in `.words`/`.brand`. Options for the Engineer: reserve right padding on the brand so the name ellipsizes or shrinks; raise `SIDEBAR_MIN`; or use the rail-style row at narrow widths. A design choice, so the Engineer proposes.
