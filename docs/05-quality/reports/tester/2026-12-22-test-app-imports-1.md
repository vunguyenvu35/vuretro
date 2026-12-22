---
id: TEST-APP-IMPORTS-1-r1
status: final
date: 2026-12-22
author-role: tester
sources: docs/04-wbs/backlog.md (APP-IMPORTS-1); .claude/worktrees/eng-hotfix docs/08-implementation/reports/engineer/2026-12-22-handoff-app-imports-1.md
links: ui/src/App.svelte, ui/src/lib/appImports.test.js, scripts/ui-shots.mjs, scripts/ui-shots.lib.mjs, scripts/ui-shots.test.mjs, package.json
---
Role: tester

# Test report — APP-IMPORTS-1 r1
- Build tested (commit): `d2bf5cc` on `hotfix/APP-IMPORTS-1` (red `506f4aa`, fix `e869c51`, base `main` `dabc44c`). Date: 2026-12-22. Environment: macOS (Darwin 27.2), headless Chrome through `scripts/ui-shots.mjs`, `node_modules` symlinked from the main checkout (nothing installed).
- PRO-34: `git status` of the worktree was clean. Clean `git archive` extracts of `d2bf5cc`, `506f4aa` and `dabc44c` were made in fresh scratch folders, and each file list matched `git ls-tree` of its commit. A fourth folder, "mx", is the `506f4aa` extract with the `e869c51` runner (`scripts/ui-shots.mjs`, `scripts/ui-shots.lib.mjs`). Its `App.svelte` is main's, and its built bundle is byte-identical to main's (`index-C3Yw27cl.js`). All checks ran on these extracts; the worktree was not touched.
- Diff read in full: `dabc44c..d2bf5cc` changes `ui/src/App.svelte` (one import line), `ui/src/lib/appImports.test.js` (new), `package.json` (the new test is in `npm test`), `scripts/ui-shots.mjs` and `scripts/ui-shots.lib.mjs` (page-error check), `scripts/ui-shots.test.mjs` (new test), plus the handoff. No Rust changed.

## 1. Verdict: PASS
Both handlers are now imported. The new test fails on the old code and passes on the fix. The build is green. In the built page there is no uncaught error at start, and the fake pad drives the gamepad navigation. On main's code, the new runner check catches the error in 49 of 54 real-page scenarios, and the other 5 fail on their own checks. 0 defects.

## 2. Figures (scoped, CD-006)
Rows matched: `ui/src/**` and `package.json` (UI tests of the touched files, `npm run build`), `scripts/ui-shots*` (the runner tests and the scenarios, run in full because the runner itself changed and the brief asked for it), `docs/**` (re-read).
- Node tests `appImports.test.js`, `ui-shots.test.mjs`, `quickExit.test.js`, `pcIcons.wiring.test.js`, head `d2bf5cc`: run, 129/129 pass.
- The same 4 files, red `506f4aa`: run, 126/129. The 3 failures are expected. Two are `appImports` (`[{onPcPreparing: onPreparing}, {onPcPrepared: onPrepared}]` unbound; "onPreparing is not imported"). One is `pageErrorProblems` (not yet in the lib at red). The test files do not change between `506f4aa` and `e869c51` (`git diff --stat`: lib, runner and App.svelte only). The same tests therefore go red → green.
- `npm run build`, head: run, ok (bundle `index-Bhx8gT60.js`, 442.27 kB, no warnings). Red and main: run, ok, identical bundle `index-C3Yw27cl.js`.
- ui-shots, all 54 real-page scenarios, fixed build, new runner: run, 54/54 ok, with no page error.
- ui-shots, all 54, main's code (mx), new runner: run, 0 ok / 54 FAIL. 49 fail with `uncaught page error: ReferenceError: onPreparing is not defined (at .../index-C3Yw27cl.js:23:5364)`. 5 fail on their own checks before the page-error check is read: home:pad ("timed out waiting for A on \"...\" to open the menu"), home:system ("Cannot read properties of null (reading 'focusName')"), home:update-toast ("timed out waiting for the toast on library"), and sidebar:rail-tip-hover and sidebar:rail-short-tip ("the tooltip did not go within 100 ms of the pointer leaving the item").
- Attribution: home:pad, home:system, home:open, sidebar:rail-tip-hover and sidebar:rail-short-tip were run on main's code with main's **old** runner (red extract). Four FAIL exactly as above. home:open passes, so before this hotfix the error went unseen there. home:pad, home:system and both tooltip scenarios were already red on main, and the fix makes them pass. On the fixed build they were run a second time with home:update-toast: 5/5 ok (two passes each). home:update-toast also failed on main's code, but it is the known flaky scenario SHOTS-UPDTOAST-1, so it is not attributed to this bug. It passed twice on the fix.
- `npm test` (whole list): skipped. CD-006 scopes this to the touched tests; the only change to the list is the added `appImports.test.js`, which was read and run directly. The Engineer reports 666/666 on the worktree, which is their own run, not re-checked.
- cargo fmt/clippy/test: skipped, no Rust change.
- Mockup scenarios (`mockup:<file>`): skipped. The page-error check exempts them by design (`sc.kind === 'mockup'`), and no mockup changed.
- Design gate / `Look`: not applicable, because no screen changed. The screenshots taken (e.g. `home-pad.png`) were looked at: Home as before. After the fake pad pressed A on a tile, the toast "Started Sample Shooter" shows.

## 3. Defects
New: none. Closed: APP-IMPORTS-1 (the backlog defect), on this branch. Open: none from this item.

## 4. Beyond the suite
- **The built page at start and after line 48.** In the 54 fixed-build runs the new runner saw no `Runtime.exceptionThrown`. With the bug present, every scenario saw the ReferenceError. `home:pad` uses the runner's fake pad through `navigator.getGamepads` and needs `startGamepadNav` (App.svelte line 65, after line 48). It FAILs on main's code under both runners and passes on the fix (D-pad zones, held Right with repeat, RB/LB, A opens the "..." menu, B, A on search and on a tile). This is direct evidence that `onMount` now runs past line 48 and that the pad navigation starts.
- **Menu, covers, icons, core download, native install log events.** These could not be triggered: in the mock, `api.on*` for them is `Promise.resolve(() => {})` and never fires (`ui/src/lib/api.js:14`). Only the fact that their registration lines now run is shown, by the pad loop starting after them. Their handlers were not exercised.
- **Adversarial probe of the static check.** I copied its functions into a scratch script (not in the repo) and fed it 14 variants:
  - Caught: a bare name; a multi-line call `api.onX(\n handler\n)`.
  - Missed, and the check says it skips these: an arrow `api.onX((e) => handler(e))` or `e => handler(e)` with `handler` not imported.
  - Missed by the pattern: `api.onX(handler, opts)`, `api.onX(handler,)`, `api?.onX(handler)`, `api['onX'](handler)`, `api.onX(store.handler)`, a non-`api` listener, and an unimported call in the `onMount` body (e.g. `startGamepadNav()`).
  - False "bound": a name that appears only in a commented-out import; a name declared only inside a nested function.
  - False alarm (safe direction): `const { handler } = x` is reported as unbound.

  Judgement: the static check exactly guards the shape that broke (a bare name as the only argument), and all named handlers in App.svelte today have that shape. It is not a general undefined-name check. The stronger guard is the new runtime check in ui-shots, which fails any real-page scenario on any uncaught error at start, wherever the name is (it catches an unimported call in `onMount` too). Neither catches an unimported name inside an arrow handler of an event the mock never fires. AC2 asks for named identifiers passed to `api.on*`, so this is a limit, not a defect.
- **Runner change read.** `connect()` now routes CDP events (with `method` and no `id`) to listeners; before, they were dropped silently, so replies are unaffected. `pageErrors` is cleared before each scenario. Limit: an async error thrown late by scenario N and delivered while N+1 runs would be charged to N+1 (not seen in these runs).
- **Merge with STEAM-1 slice 3.** Its import line ends with the same two names plus `openSteamFromCard` (from the handoff; slice 3's line not re-read here). Expect a one-line conflict.

## 5. Not run, and why
- The real Tauri app: not run. The real `menu`, `covers-updated`, `icons-updated`, `core-downloading`/progress, `covers-done`, `native-install-log`, `pc-preparing`/`pc-prepared` events, and the update-notice cleanup on unmount, were not exercised (the mock never fires them).
- A real gamepad: not used, only the runner's fake pad.
- Other OSes (Windows, Linux): not run; macOS only.
- Whole `npm test` and mockup scenarios: see section 2.

## 6. Traceability (backlog AC)
- (1) The import: covered. The diff was read, and `appImports` test 3 checks it.
- (2) A test that fails before the fix and passes after: covered (126 → 129, red/green shown on the extracts). The name check covers bare-name handlers only (section 4).
- (3) Tests of the touched files and `npm run build` green: covered.
- (4) No uncaught error at start in the built page, gamepad navigation starts: covered with the mock backend and the fake pad. The real Tauri app was not verified (section 5).
- (5) Merge order with slice 3: the PM's; not a Tester item.

## 7. Residual risks and recommendations
- Main's own ui-shots were red since `8c236e1`: home:pad, home:system and the two rail-tooltip scenarios failed there with the old runner. The reasons they went unnoticed are scoped runs and a lack of whole-set runs. The PM may want a note in the backlog item.
- A broader guard against an unimported name anywhere in a `.svelte` script (e.g. a lint `no-undef` pass, or mounting App.svelte in a test with a fake `api` that fires every event) would close the arrow-handler gap. Proposal for the backlog, not part of this level 0 fix.
- Scenario N+1 may be charged with a late async error from scenario N (section 4). Low risk.
