---
id: DEF-W3C-04
status: new
date: 2026-12-08
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V52)
links: docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3c.md
---
Role: tester

# DEF-W3C-04 — After the keyboard, a mouse move leaves the focus ring on the current tile, and `data-input` is absent instead of "mouse"
- Severity: minor   Priority (PM): P4 (proposed)
- Commit: branch ui-09-w3c (uncommitted)   Environment: macOS, headless Chrome, real CDP mouse and key events   Frequency: always
- Found in: W3 step 5, V52   Owner: Engineer / BA (wording)   Status: new
## 1. Steps to reproduce
Open Home through a real mouse click on the sidebar "Home screen" row; press ArrowRight; move the mouse (no click).
## 2. Expected result
V52: "after a mouse move the current tile shows none and `data-input="mouse"`".
## 3. Actual result
After the mouse click that opened Home the tile has no ring (correct). After ArrowRight the ring shows (correct). After the mouse move the ring is still there, and `document.documentElement.dataset.input` is undefined (the existing `gamepadNav.js` deletes the attribute; it never writes "mouse"). The ring comes from `:focus-visible`, which a mouse move does not clear.
## 4. Failing test / test to add
A step in `home:keys`: key, then mouse move, then assert no ring on the current tile; or change V52 to the existing "attribute absent" wording and accept the ring until a click.
## 5. Notes on cause
`.tile:focus-visible` plus `[data-input=pad] .tile:focus`. Either the Designer relaxes V52 or the mouse handler blurs/hides the ring.
