Role: tester

# Test report: UI-40 "All" count test (r1)

Date 2026-12-14. Branch `ui-40-all-count`, head 0b24b37, worktree `.claude/worktrees/eng-ui40-allcount`. Verdict: **PASS** (headless scope).

## Scope (CD-006)
`git diff --name-only main`: docs, agent files and one UI test (`ui/src/lib/homeSystem.test.js`, one test added at the end). No production code changed. UI scope: `npm test`, `npm run build`. No cargo (no Rust change).

## Checks
- `npm test` (ui, worktree): run: 520 tests, 520 pass, 0 fail, 0 skipped.
- `npm run build`: run: built, no errors.
- Read the diff and the new test: run (below).
- Mutation A, scratch copy (outside the branch), `systemChoices` stops filtering `enabled`: run: new test FAILS (All count 6, expected 3). Caught.
- Mutation B, scratch copy, `visibleGames` (library.js:146) stops dropping games of disabled systems: run: new test FAILS (3 vs 6). Caught.
- Mutation C, scratch copy, the All total is off by one: run: FAILS. Caught.
- Mutation D, scratch copy, `game_count > 0` relaxed to `>= 0` (rows for empty systems): run: test still PASSES. Not caught by this test (the empty `gba` row would count 0 and match its empty shelf). The older REQ-UI40-02 tests cover that rule (mutation A also failed them); not a gap in this item.
- Branch left clean (`git status` empty); mutations lived only in `/private/tmp/.../scratchpad/mut`.

## Does the test pin the rule?
Yes. Fixture: nes 2 games, psx disabled with 3, snes 1, gba 0. It asserts: All count equals `homeShelf(...,'games').length` and equals 3; no `psx` row; no psx game on the shelf; `validSystem` of psx is null; each row's count equals its own system shelf length. Both sides are computed independently (All is a sum of `game_count`; the shelf comes from the `games` array), so a drift in either direction fails.

## Not verified
- Backend `game_count` against the real `games` array: the test supplies consistent numbers by hand; if the backend sends a `game_count` that differs from the games it returns, the menu would show a wrong count. Untested (needs the Rust/Tauri side).
- A game whose `system` id is not in `overview.systems`: `visibleGames` treats an unknown system as enabled (`?.enabled !== false`), so such a game is on the All shelf but has no menu row and is not in the All sum. Not tested; a possible mismatch, only if the backend can send such games.
- Real screen, real gamepad: not run (no UI change in this branch).

## Defects
None blocker or major. No defect reports filed. The unknown-system case above is an open observation for the PM, not a confirmed defect.
