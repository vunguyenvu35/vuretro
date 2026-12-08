---
id: DEF-002
status: new
date: 2026-12-08
author-role: tester
sources: docs/work/design/UI-03/screen-spec.md T3 and section 9 item 3
links: TEST-UI-03-r1
---
# DEF-002 — Rail tooltip is centred on the whole row, not on the part of it the 31 px list shows (1280x400)
- Severity: major (a measurable spec criterion, T3, fails; cosmetic, no loss of function)   Priority (PM): P2 suggested
- Commit: uncommitted work on feat/ui-03-05   Environment: macOS, headless Chrome (real scrollbars), 1280x400   Frequency: always
- Found in: r1, T3 / L4 in the short window   Owner: Engineer   Status: new

## 1. Steps to reproduce
Fold the sidebar, window 1280x400 (the list is 31 px tall, scrollHeight 369). Set the list's scrollTop to 10, 20, 40, 70 or 100. Rest the pointer at the middle of the visible part of a half-hidden row for 650 ms. Measure the tooltip's centre y against the centre of (row box intersected with the list box).

## 2. Expected result
T3 (Designer's 2026-12-08 text): tooltip centre y minus centre y of the visible part of the item = 0 (+/- 1).

## 3. Actual result
The tooltip is centred on the whole row box (`tipPlace` gets `tipBtn.getBoundingClientRect()`), so it is off by:
| scrollTop | row | tooltip centre minus visible centre (px) |
|---|---|---|
| 10 | All | -4.9 |
| 10 | Recent | +14.6 |
| 20 | All | -9.9 |
| 20 | Recent | +9.6 |
| 100 | Favorites | -13.9 |
(others: +1.6, -1.9, +2.6, +5.6). Against the whole box the offset is 0.1 in every case. Rows fully inside the list, logo, fold, tiles and Add games are level (0.1) and clamped inside 8 px.

## 4. Failing test to add
In `ui-shots.tip.mjs` for `sidebar:rail-short-tip`: also hover rows left partly hidden (do not `scrollIntoView` them first) and judge the centre against the visible part. In `railtip.test.js`: `tipPlace` with an item rect already intersected with the list rect.

## 5. Notes on cause
`placeTip()` in `Sidebar.svelte` passes the whole item rect; intersect it with `tipBtn.closest('nav')`'s rect for rows in the list (Designer section 9 item 3). The existing harness always calls `scrollIntoView` before hovering, so it never meets this case.
