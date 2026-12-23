---
id: TEST-STEAM-1-S3-r7
status: draft
date: 2026-12-23
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam3, branch feature/STEAM-1-slice3-play, head 8da2a28 (0d9584c red tests, c70f01a fix, 8da2a28 handoff r7), tested as a clean git archive extract;
  round 6: 2026-12-23-test-steam1-slice3-r6.md; DEF-STEAM3-06; screen spec STEAM-1 2.6, VST-61, VST-61b
links: STEAM-1; DEF-STEAM3-06; DEF-UITEST-01; CD-006
---
Role: tester

# Test report: STEAM-1 slice 3, Tester round r7 (delta 402da04..8da2a28)
- Build tested (commit): 8da2a28, a clean `git archive` extract. PRO-34: the worktree was clean and HEAD = 8da2a28 as stated, at the start and at the end (0 changes).
- Date: 2026-12-23.
- Environment: macOS, Apple Silicon, one Mac, Node v23.0.0, headless Chrome. Steam is closed, and was not started.

## 1. Verdict: PASS, with one merge condition outside this round
DEF-STEAM3-06 is fixed, and VST-61 and VST-61b pass on the page. They pass in the Library details, in the Library "…" menu and Delete key, and in Home's "…" menu, both while the game waits and while it plays. All scoped checks are green.
- 0 blocker, 0 major.
- 1 new minor test-tooling defect, DEF-UITEST-01: an intermittent `npm test` hang in `launchcard.test.js`. It started before this change (out of scope; for the backlog).
- Merge condition, unchanged from r6: the three real-Steam release runs are still not run. They wait for the coordinator's go (section 5).

## 2. Figures: run / passed / failed / skipped, by group
Scope: `git diff --name-only 402da04..8da2a28` lists 10 files: `scripts/ui-shots{.lib,,.steamplay,.steamplay.test}.mjs`, `ui/src/lib/{mock,steamGames,steamPlay,steamPlay.test,store.svelte}.js` and the handoff. No `.rs` or Cargo file changed, and `package-lock.json` is identical. So the checks are the UI ones, and there is no cargo (CD-006).

- `npm test`: run 3 times.
  - Runs 1 and 3: exit 0, 739/739 passed, 0 cancelled, 5 s and 4 s (736 in r6 plus the 3 new tests).
  - Run 2: hung in `launchcard.test.js` and was ended by my 300 s timeout (exit 124); DEF-UITEST-01.
  - Extra: 6 more full runs at 8da2a28 and 6 at 402da04, each with a 60 s timeout: 12/12 ok, 0 hung.
  - Extra: the file alone, 20 times at each head: 0 hung.
- `npm run build`: run, ok.
- ui-shots: run on all 26 STEAM-1 scenarios plus home:open and home:pad (28), at 1280x800 and 720x800. 56/56 ok, no page error. The 3 new scenarios are `library:steam-open:wait`, `library:steam-open:playing` and `home:steam-open:wait`.
- Red check of the new scenarios: run. 8da2a28's scripts against 402da04's built page:
  - all 3 new scenarios FAIL, with the details row enabled, the menu row enabled, no T5c on Delete, and Home's row enabled. So they catch the defect.
  - The "0 calls" part could not count on 402da04, because its mock has no counter.
- My r6 probes, re-run on a tester-only mock build of 8da2a28 (only change: an uninstall call counter):
  - `probe-s3r6b`: 2/2 pass. Details button and "…" menu row disabled while waiting (w1) and while playing.
  - `probe-s3r6`: w1, w2 and w3 each pass: disabled, and Delete twice gives 2 × T5c (info) and 0 calls.
  - Its 4th case ("fast") now reports FAIL, but the probe's expectation was wrong. In the mock, "fast" leaves the game running, so disabled and T5c is the correct answer (the r6 defect shows this state). It is replaced by the extra cases below.
- Extra probe `probe-s3r7`: run, 6/6 pass.
  - A: Stop waiting ends the open state. Uninstall goes from disabled to enabled, and Delete twice gives 2 calls and T2.
  - B: a failed Play (`notReady`) leaves nothing open. Uninstall stays enabled, and Delete makes calls.
  - C: while one Steam game waits, another Steam game's Uninstall row is not blocked.
  - D: Home's "…" menu has Uninstall disabled while waiting and while playing (the ui-shots only have Home "wait").
  - E: a second Play press on the waiting game changes nothing: still disabled, one wait card.
- Mutation of the new unit tests (`steamPlay.test.js`, 19 tests): run, 3/3 killed.
  - M1, `isOpen` without the `steamWait` line: the DEF-STEAM3-06 test fails.
  - M2, `steamOpened` without `playingPath`: it fails.
  - M3, the store does not call `steamOpened`: the source test fails.
  - Restored: 19/19 pass.
- Look (design gate): run. I compared the new screenshots with the screen spec (2.6, VST-61, VST-61b):
  - `library-steam-open-playing.png`: "Uninstall in Steam…" is dimmed and disabled in the menu, and two T5c toasts show after two Deletes.
  - `home-steam-open-wait.png`: the Home menu row is dimmed, with "Starting…" and the wait card behind it.
  - Both match the spec's disabled row. Screenshots: `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/out/shots-s3r7/`. I did not copy them into `docs/03-design/STEAM-1/real/` (no commit this round).
- cargo fmt, clippy, tests: skipped, no Rust changed (CD-006). The r6 results at 402da04 still hold for the Rust code, which is identical.
- Privacy scan: skipped, no data, fixture or log code changed. The delta is page state and test scripts only.
- `real_probe_timing`, `real_tie_classifies_the_running_game`, in-game CPU ≤ 1 % (release): skipped. They need Steam and Spacewar running, which waits for the coordinator's go. Merge condition.
- Full suite: skipped, "test all" was not asked.

## 3. New, closed and open defects (by severity)
- Closed: DEF-STEAM3-06 (minor). Fixed in c70f01a:
  - `isOpen` counts the `steamWait` game;
  - `steamOpened` sets `playing`, `playingPath` and `playingNote` when Play succeeds;
  - `playingPath` is cleared on `game-exited`, as before.
  - Re-tested on the page and by mutants.
- New: DEF-UITEST-01 (minor, test tooling, started before this change): `npm test` sometimes never ends, with `launchcard.test.js` asleep inside the parallel run. Report: `docs/05-quality/reports/tester/2026-12-23-DEF-UITEST-01-npm-test-hangs-in-launchcard.md`. Out of scope for STEAM-1; for the backlog.
- Open from earlier rounds: none.

## 4. Beyond the suite
The extra probes A to E and mutants M1 to M3 are in section 2.

Read in the diff:
- The fix is small and in the right place: one line in `isOpen`, one helper, and a one-line change in `playSteam`.
- The test-only changes are the mock's call counter and the new scenarios.
- No other behaviour changed.

Two observations, not defects:
- The ui-shots scenario checks "at least one T5c" after two Delete presses. VST-61b says one per press. My probe checks two and passes, and the screenshot shows two.
- The ui-shots have no Home "playing" scenario. My probe D covers it.

## 5. Not run, and why
- The three real-Steam release runs (`real_probe_timing`, `real_tie_classifies_the_running_game` with Spacewar, the in-game CPU budget) and STEAM-STATE-1 on a real Steam: not run. Steam is closed, and the coordinator asked to wait for their go. Each will run by exact name with `--exact`. This remains a merge condition.
- A real Tauri app run of Play → Uninstall: not run. The page was tested with the mock; the backend's `busy` is covered by the r6 unit tests.
- Ending a running game in the mock: not possible, because the mock has no `game-exited` after Play. The code clearing `playingPath` on exit (App.svelte) was read, not run.
- Other OS: not run (Steam is macOS-only, and CI is off).

## 6. Traceability
- Covered: screen spec 2.6, VST-61 and VST-61b (Library details, Library menu, Delete key, Home menu; waiting and playing), VST-47c (second press), T2 and T5c.
- Not covered this round: the release-build budgets of tech design 9, and the real tie.

## 7. Residual risks and recommendations
- PM: merge only after the three real-Steam runs pass, as the coordinator set.
- Log DEF-UITEST-01 in the backlog. Until it is fixed, run `npm test` with a timeout, so a hang shows as one instead of blocking.
- Cleanup: every Chrome my probes and ui-shots started has exited. Two other processes are not mine and were left alone:
  - a headless Chrome with a `qx-probe-I1KjA7` profile, PID 36205, about 12 h old;
  - a hung `npm test` in `scratchpad/r6`, PID 73969, more than 40 min.
