Role: tester

# DEF-W12-04 — keepFocus (found at index 0) and restoreFocus (memory of another tab) edges not pinned
- Severity: trivial   Priority (PM): P4
- Commit: ui-09-w1 working tree on 9319364 (round 2 staged)   Environment: macOS, Node v23.0.0
- Found in: W1+W2 r2, mutation re-run   Owner: engineer   Status: new
## 1. Steps to reproduce
Scratch copy of `ui/src/lib`; mutate one line; run `homeShelf.test.js`. Both stay green:
- `homeShelf.js:71` `if (at >= 0) return at;` -> `> 0` (a game still present at index 0 is then looked up by the old index; wrong only when its old index was not 0).
- `homeShelf.js:96` `tab === memory?.tab && seen` -> `tab === memory?.tab || seen` (a remembered position of the fallback tab is used when the remembered tab no longer exists).
## 2. Expected result
R15/R75 (focus follows the same game) and R16/R78 (fall back to Games' first tile when the remembered tab is gone) fail a test when broken.
## 3. Actual result
Mutants survive. Not listed in DEF-W12-02 (new finding of this round).
## 4. Test to add
keepFocus: game moved to index 0 from index 3 returns 0. restoreFocus: memory `{tab:'gone', at:{games:{path,index:2}}}` returns index 0.
## 5. Notes
Tests of the happy path only.
