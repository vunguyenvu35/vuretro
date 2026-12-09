---
id: DEF-W3C-11
status: new
date: 2026-12-09
author-role: tester
sources: scripts/ui-shots.home.mjs (home:states, home:open), Engineer handoff r2 section 3
links: docs/05-quality/reports/tester/2026-12-09-test-UI-09-W3c-r2.md
---
Role: tester

# DEF-W3C-11 — The banner's width and no-wrap rules are not guarded by any scenario (two mutants survive)
- Severity: minor (test gap, no product failure found)   Priority (PM): P4 (proposed)
- Commit: branch ui-09-w3c (uncommitted, r2)   Environment: scratch copy of the tree, rebuilt, `node scripts/ui-shots.mjs --item UI-09 <scenario>`   Frequency: always
- Found in: W3 step 5 retest r2, mutation test  Owner: Engineer   Status: new
## 1. Steps to reproduce
Scratch copy, one change at a time, rebuild, run the scenario named:
| Mutant | Scenario | Result |
|---|---|---|
| windowing off in `Shelf.svelte` | `home:many` | red (152 tiles, wanted 60): good |
| bottom scrim back to zero at 52 % (V43b) | `home:contrast` | red (info 4.38 and 4.04, 4.18 and 3.93 at the small windows): good |
| `homeMenuCap` not passed to `openMenuAt` | `home:menu-bottom` | red (menu top 20.0 above the bar bottom + 24u): good |
| menu header `position: sticky` removed | `home:menu-bottom` | red (header top -63.2): good |
| panel border back to a real border | `home:open` | red (168.6 high): good |
| tab padding back to 28u below 1280 | `home:open` | red (tabs overflow, 46 px short of Search): good |
| all three of padding, `nowrap`, `flex: none` back to the r1 CSS | `home:open` | red (label on two lines, Search 44.5 wide): good |
| **`white-space: nowrap` removed from the bar only** | `home:open` | green (no overflow occurs, so nothing wraps) |
| **`flex: none` and `white-space: nowrap` removed together, padding kept** | `home:open` | green (same reason) |
| **`.banner.onhome .t, small` no-wrap removed** | `home:states` | green |
| **`.banner.onhome` max-width = `--home-slot` replaced by 760u** | `home:states` | green |
## 2. Expected result
A scenario that is the guard of V104 (banner right <= panel left - 24u, height <= 80u, no wrap) should fail when the rule that gives it is removed.
## 3. Actual result
The two banner mutants pass because `home:states` starts only "Sample Shooter", a title short enough to fit the slot without wrapping or truncation. By hand, with a 41-character title ("The Legend of the Seven Sample Realms II") the real build keeps the banner at 68 px high and inside the slot at all four windows (`r2/banner.mjs`), so the product is right; the harness would not notice a regression. The bar `nowrap` and `flex: none` alone are equivalent mutants with the four tabs and the 16u padding (they act only on overflow), which is fine, but note that they have no guard of their own.
## 4. Failing test / test to add
In `home:states` step 0, also start the long-titled game from the mock ("The Legend of the Seven Sample Realms II") at 1000x640 and 640x400 and check height <= 80u, right <= panel left - 24u, and the same box after the toast leaves.
## 5. Notes on cause
Test data only.
