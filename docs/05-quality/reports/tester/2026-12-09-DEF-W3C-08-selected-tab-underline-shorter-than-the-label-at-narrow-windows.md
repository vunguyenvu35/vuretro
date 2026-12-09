---
id: DEF-W3C-08
status: new
date: 2026-12-09
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (V10, final text of 15.1 r2)
links: docs/05-quality/reports/tester/2026-12-09-test-UI-09-W3c-r2.md
---
Role: tester

# DEF-W3C-08 — The selected-tab underline is 20 px (24u) shorter than the label below 1280 px wide
- Severity: minor   Priority (PM): P3 (proposed)
- Commit: branch ui-09-w3c (uncommitted, r2)   Environment: macOS, Chrome 158 headless, mock   Frequency: always
- Found in: W3 step 5 retest r2, V10 (final text: inset = the tab padding each side, so the underline is as wide as the label +/- 1)  Owner: Engineer   Status: new
## 1. Steps to reproduce
Open `/#home` at 1000x640 and 640x400; read the computed `::after` of `[role=tab][aria-selected=true]` (script `r2/ul.mjs`) and the label width (Range).
## 2. Expected result
V10: underline inset = tab padding (16u below 1280 css px, 28u from 1280); underline width = label width +/- 1.
## 3. Actual result
| Window | tab padding | label width | underline width | inset |
|---|---|---|---|---|
| 1280x800 | 28u | 69.4 | 69.4 | 28u (ok) |
| 1000x640 | 16u | 69.4 | 48.95 | 28u (should be 16u) |
| 640x400 | 16u | 40.8 | 28.8 | 28u (should be 16u) |
Visible in `r2/bar-1000x640.png`: the orange line under "Games" is clearly shorter than the word.
## 4. Failing test / test to add
Add to `homeBarProblems` and to the `home:open` bar judge: underline width within 1 px of the label width at all four windows.
## 5. Notes on cause
`TopBar.svelte` line 88: `.tab[aria-selected='true']::after { left: calc(28 * var(--u)); right: calc(28 * var(--u)) }` is not touched by the `max-width: 1279.98px` block that sets the 16u padding. Use the same variable for both.
