Role: tester
---
id: DEF-W3A-02
status: open
date: 2026-12-08
author-role: tester
severity: minor
sources: docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3a.md
links: ui/src/lib/menuAnchor.test.js, ui/src/lib/imageKind.test.js
---
# DEF-W3A-02: seven mutants of `placeMenu` and `imageKind` survive the unit tests

- Severity: minor (test gap; the code behaves correctly in every case the tester tried). Owner: Engineer. No expected value is to be changed, only cases added.
- Method: 20 single-point mutations in a scratch copy (session scratchpad, `mut`); 13 were killed, 7 survived (grouped below):
  1. `prevAbove ? ['above','below'] : ['below','above']` replaced by `false ? ...` (the 5th argument, accepted by the TA in 9f.2, is never exercised where both sides fit; the "grows" test passes `prevAbove` only where one side cannot fit).
  2. `menu.height <= roomBelow` to `<` and `menu.height <= roomAbove` to `<` (no exact-fit case).
  3. `roomAbove > roomBelow` to `>=` (no tie case).
  4. `PORTRAIT = 0.9` to `0.8`, and `w / h < PORTRAIT` to `<=` (no ratio between 0.8 and 0.9, none at exactly 0.9).
  5. `Math.max(0, ...)` clamps of `roomBelow`/`roomAbove` (a button within 24 px of the top gives a negative `roomAbove`; behaviour is the same in the cases tried, so this one may be equivalent).
- Expected: add cases (a menu that fits both sides with `prevAbove = true` stays above; a menu that fits exactly; equal room; an image 180x220 or 0.85 ratio; w/h = 0.9 exactly).
