Role: tester

# DEF-W12-03 — homeShelf throws without `overview.systems`; shelfMove with a NaN index returns NaN
- Severity: trivial   Priority (PM): P4
- Commit: ui-09-w1 working tree on b86c996   Environment: macOS, Node v23.0.0   Frequency: always
- Found in: W1+W2 test round r1, extra cases   Owner: engineer   Status: new
## 1. Steps to reproduce
`homeShelf({games:[{title:'a',path:'p',system:'nes'}]}, 'recent')` throws `Cannot read properties of undefined (reading 'find')` from `visibleGames` (library.js:146). `shelfMove(NaN, 3, 'left')` returns `NaN`.
## 2. Expected result
R21 (focus never lost): no throw from the shelf function; a bad index gives a valid one.
## 3. Actual result
As above. `homeShelf(null, ...)` and `{games: []}` are fine; a real overview always has `systems`, so this cannot happen with today's backend.
## 4. Failing test / test to add
`homeShelf({games:[...]}, 'games')` returns the list (treat missing `systems` as `[]`); `shelfMove(NaN, 3, 'left')` is a number in range.
## 5. Notes on cause
`visibleGames` is shared with the Library and is not defensive; the throw is there for the Library too.
