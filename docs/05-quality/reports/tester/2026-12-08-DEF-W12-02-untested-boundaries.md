Role: tester

# DEF-W12-02 — Mutation testing: boundary values and one flag are not pinned by any test
- Severity: minor   Priority (PM): P3
- Commit: ui-09-w1 working tree on b86c996   Environment: macOS, Node v23.0.0   Frequency: always
- Found in: W1+W2 test round r1, case "mutation testing"   Owner: engineer   Status: new
## 1. Steps to reproduce
Copy `ui/src/lib` to a scratch dir, change one line (operators, numbers, true/false), run that module's test file. Surviving mutants (test still green):
- `homeShelf.js:43` `pageup: -10` -> `-11`. PageDown 10 is tested, PageUp (and LB) is not. Real gap for R78.
- `homeShelf.js:34` `<= NEW_DAYS * DAY` -> `<`. The inclusive 7-day edge (R79) is not tested.
- `homeShelf.js:71`, `:96`, `:35` (tie-break by title of the "added" list; `||` -> `&&`, `-` -> `+`), `markerFor` `last_played > 0` -> `> 1`, and the `now` default `/1000` (default clock not exercised).
- `homeFocus.js:29` topbar `tabIndex` bounds (`>=0`, `<`), `:49` `to === 'actions'`, `:62` `step && ...`, default `shelf = 0`.
- `homeInfo.js:36` slots default length; `:61` tie of equal `saved_at` (`<` vs `<=`, same slot number cannot repeat so equivalent).
- `motion.js` boundaries: default `slowMs` (41 survives), `t - openedAt < startMs` at exactly 800, `delta > hiddenMs` at exactly 400, hold at exactly 1000, window at exactly 1500.
- `gameMenu.js:80` `danger: true` -> `false` on "Remove from library…" (the danger styling is not asserted).
## 2. Expected result
Each documented threshold (R17, R78, R79, R28/R55 numbers) fails a test when it moves by one.
## 3. Actual result
Mutants caught/total: homeShelf 44/54, homeFocus 34/41, homeInfo 23/25 (1 of 2 survivors is an equivalent mutant), motion 31/36, homeNav 5/5, gameMenu 9/10, menuAnchor 4/4. Overall 150/175 (86%).
## 4. Failing test / test to add
At least: shelfMove 'pageup' and 'lb' on index 15 and 5; `added_at` exactly 7 days; `SlowFrames` frames at exactly 800, 400, 1000 ms and the default `slowMs` (a 41 ms frame counts, a 40 ms frame does not); assert `danger` of the Remove entry.
## 5. Notes on cause
Tests assert typical values, not edges.
