---
id: HANDOFF-APP-IMPORTS-1-r1
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/04-wbs/backlog.md (APP-IMPORTS-1)
links: ui/src/App.svelte, ui/src/lib/appImports.test.js, scripts/ui-shots.mjs, scripts/ui-shots.lib.mjs, scripts/ui-shots.test.mjs
---
Role: engineer

# Handoff — APP-IMPORTS-1 r1
- Branch: `hotfix/APP-IMPORTS-1` (from `main` dabc44c), worktree `.claude/worktrees/eng-hotfix`. Commits: `506f4aa` (red tests), `e869c51` (fix); this report is committed on top of them (final head is given in the hand-back). Environment: macOS (Darwin 27.2), Node from the main checkout's `node_modules` (symlinked, nothing installed), headless Chrome.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped tests on a clean `git archive e869c51` extract: 129/129 pass, `npm run build` ok, 4 ui-shots scenarios ok.

## 1. Done
- AC1: `ui/src/App.svelte` line 3 imports `onPreparing, onPrepared` (appended at the end of the existing store import; slice 3 has the same two names at the end of that line, plus `openSteamFromCard`, so the merge is a one-line trivial conflict at most).
- AC2: `ui/src/lib/appImports.test.js` (added to `npm test`): every name passed as handler to an `api.on*(...)` call in App.svelte's script must be imported (named, aliased, default, namespace) or declared; a self-test proves the check catches a missing import; a direct check that both names are imported from the store that exports them. Red at `506f4aa` (2 fail), green at `e869c51`.
- ui-shots: the runner now fails a real-page scenario (not mockups) on any uncaught page error (DevTools `Runtime.exceptionThrown`, which also covers unhandled promise rejections). Pure formatter `pageErrorProblems` in `scripts/ui-shots.lib.mjs`, tested in `scripts/ui-shots.test.mjs`.

## 2. Commands
```sh
cd .claude/worktrees/eng-hotfix    # node_modules: symlink to the main checkout's
node --test ui/src/lib/appImports.test.js scripts/ui-shots.test.mjs ui/src/lib/quickExit.test.js ui/src/lib/pcIcons.wiring.test.js
npm run build
node scripts/ui-shots.mjs --out /tmp/shots home:open home:pad library:menu:normal settings:data
# red proof: git checkout 506f4aa -- ui/src/App.svelte && npm run build && node scripts/ui-shots.mjs --out /tmp/shots home:open
#   -> FAIL home:open: uncaught page error: ReferenceError: onPreparing is not defined; then git checkout HEAD -- ui/src/App.svelte
```

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| Scoped node tests (4 files above) | run: 129/129 pass (worktree and archive extract) |
| `npm test` (the changed test list) | run: 666/666 pass (worktree) |
| `npm run build` | run: ok (worktree and archive extract) |
| ui-shots home:open, home:pad, library:menu:normal, settings:data, fixed build | run: all ok, no page error (worktree and archive extract) |
| ui-shots home:open, library:menu:normal, unfixed App.svelte | run: both FAIL with `ReferenceError: onPreparing is not defined` (the new check works) |
| cargo fmt/clippy/test | skipped: no Rust change |

## 4. Spec gaps
None.

## 5. Not verified
- Not run in the real Tauri app; real menu events, core download progress and Windows-game prepare events not exercised (mock backend only).
- No real gamepad: `home:pad` uses the runner's fake pad; whether it would have failed on the unfixed build was not run.
- Other ui-shots scenarios (all) were not run with the new page-error check; one that throws for another reason would now fail, which should be logged, not hidden.
- Only macOS.

## 6. Fix round
None (r1).
