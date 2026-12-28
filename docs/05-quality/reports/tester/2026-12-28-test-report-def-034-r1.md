---
id: TEST-DEF-034-r1
status: draft
date: 2026-12-28
author-role: tester
sources: docs/01-business-analysis/spec/steam-engine-patch.md section 15; docs/03-design/DEF-034/tech-design.md; docs/08-implementation/reports/engineer/2026-12-28-handoff-def-034-r1.md
links: DEF-034; docs/04-wbs/context/DEF-034.md
---
Role: tester

# Test report — DEF-034 slice A, r1
- Build tested (commit): `273cc90`, in a clean detached worktree. The mutations and extra cases ran in `git archive` extracts of it. Date: 2026-12-28. Environment: one Mac, Darwin 27.2.0.
- Estimate: 40 minutes, no child testers. The clock time was about 5 hours, because the Mac slept between commands.

## 1. Verdict: FAIL
One major defect: a quit during the Steam setup's own first start of Steam still starts Steam (AC-28, T-1). Every other automated criterion of slice A is met. No case was found in which a wrong process is ended.

| Criterion | Result | Evidence |
|---|---|---|
| AC-17 leftover ended, copy made (Open Steam, Play, Uninstall) | met | tests; X7: all seven service names, quoted and upper-case forms, counted in the log |
| AC-18 leftover that cannot be ended | met | tests, fake clock |
| AC-19 never ended: other prefix, unreadable, young, cut check, game, other program, reused PID | met | tests; X8, X12, Y1. An unreadable process does not keep an older copy: the design allows it |
| AC-20 waits of 6 s and 7 s, Stop waiting | met | tests, fake clock |
| AC-21 Steam running, or vuretro only starts: nothing ended | met | tests |
| AC-22 quit and Remove Steam end what is left, 35 s | met | tests; the 35 s is a sum of limits, not a measured quit |
| AC-23 other processes left alone | met | tests; X12 with real stand-ins |
| AC-24 two real processes | met | test; X12 |
| AC-26 second Open Steam joins the first | met | tests; X4 |
| AC-27 Play, Uninstall, failed first start, Stop waiting | met | tests; X4, X5, X6 |
| AC-28 nothing starts after a quit or Remove Steam | **not met** | met for Open Steam, Play and Uninstall in each step; not for the setup's first start (T-1) |
| REQ-STEAMPATCH-35 older copies; a quit makes and deletes none | met | tests; Y2, Y5 |
| REQ-STEAMPATCH-37 times on a real Mac | not verified | see AC-A11 |
| AC-A10, AC-A11 | not verified | the user's Mac, section 5 |

REQ-STEAMPATCH-38 and AC-25 are slice B: not judged.

What ends at quit matches what the user was told. A running Steam game ends, as today. Only processes proven to hold the server folder of Steam's Windows, and the `steam.exe` that vuretro started itself, get a signal. The Wine server does not.

**The changed expected value (`4ade5ff`) is right.** The old test called a cold Uninstall a hand-off. It starts Steam, so REQ-STEAMPATCH-39 needs the next press to see it. Without following it, `a_steam_started_by_uninstall_is_seen_before_it_is_tied` fails (mutation B7). Real hand-offs are still not followed (B8). It is the only expected value of an older test that changed.

## 2. Figures
- `cargo fmt --all --check`, and in `src-tauri`: run, clean.
- clippy `-D warnings` on core, library, play, runner and `src-tauri`: run, clean.
- core tests: run, 129 + 4 + 161 passed, 1 ignored.
- library tests: run, 719 + 16 passed, 21 ignored. play: run, 107 passed.
- runner tests: run, 72 passed, 1 ignored. TST-08 did not show.
- `src-tauri` tests: run, 34 passed.
- The 39 tests of this item, 10 more times in a row: run, all passed.
- UI tests and `npm run build`: skipped, no UI file changed. The UI code that hides `cancelled` was read.
- Docs: skipped (no check by the table). Linux and Windows: skipped, not available.
- Ignored tests: skipped, they need a real engine, prefix or Steam. Full suite: skipped, not asked.

**Mutations:** 45 run, 32 noticed by the item's tests, 13 not.
- Five of the 13 are real test gaps. The code is right, and my extra cases notice each one (one more failure than without the mutation; the names of the failing tests were not saved):
  - A6, A7: the tie, or the server check, is not repeated right before the signal.
  - A13: `engine_for` deletes older copies beside a leftover.
  - B5b: Play keeps the turn when Steam already runs.
  - C9: `-applaunch` is sent after a close.
- The other eight (A5, A8, A10, A16, B3, B6, C5, C15) are covered by a second guard or change nothing that can be seen. A8 leaves only the PID and start time check at quit, B3 is an Open Steam whose Steam has already ended: neither has a test of its own.
- Not run: removing the guard for PIDs 0 and 1 in `signal_if`, because it could signal the test's own process group. Read only: the guard is right.

**Tests the handoff had not seen failing:**

| Test | Now seen failing |
|---|---|
| the checked signal | yes, A15 (start time ignored) |
| the mapped-files leftover | yes, A17 (no region walk) |
| `a_play_that_waits_for_steam_does_not_hold_up_open_steam`, final form | not shown: B5 (Play never gives the turn back) hung the run, and the failing test was not identified. B5b passes it |

## 3. Defects
IDs are for the PM to assign. No separate defect files: this report was asked for as the only file.

### T-1, major, open: a quit during the setup's first start of Steam still starts Steam
- Requirement: AC-28, REQ-STEAMPATCH-39, -36. Frequency: always, when the quit comes during the registry writes before the first start.
- Steps (X1, X2, Y3; stand-ins): start the setup; hold the first registry write of its first start; cancel the setup and call `shutdown()`, as the core does at quit; let the write go on.
- Expected: no `steam.exe` is started.
- Actual: the other two values are written and `start steam` follows.
  - Quick write (X2): Steam starts after the quit and is then closed by it. Nothing is left.
  - Write still running after the core's 3 s (X1, Y3): `shutdown()` ends with nothing listed, then Steam, its helper and a Wine server start. In the app this is a race with the exit that follows at once. DEF-035 saw such a write take 5 s.
- Cause: `setup.rs` `first_start` calls `start`, which passes `&|| false` as `given_up`. The setup takes no turn, so `stop_starts` does not wait for it either.
- On `main` the code has the same gap (read, not run): not a regression, but AC-28 covers it. The Stop button of the setup takes the same path.
- Test to add: X2 and X1, in the form of T14, for the setup.

### T-2, minor, open: a press that arrives while Steam is being closed starts Steam again
- Requirement: REQ-STEAMPATCH-36. Steps (X3): Steam runs; call `shutdown()`; Steam ends during the wait; call `open()` before `shutdown()` returns.
- Actual: `Ok`, a second cold start, and Steam is listed after the quit. A start notes the counter when it comes, so it does not see a close that began earlier.
- Reach: small. The windows are hidden at quit, so only a request already on its way can do it. During Remove Steam the core answers `busy` (read).

### T-3, minor, open, an older test: `the_region_reader_finds_a_file_this_process_only_maps` is unsteady
- It failed in 3 of 45 mutation runs (A12, A13, C15), none of which touches the region reader. It passed in every unchanged run, 15 of them alone. Cause not known; the Mac was loaded. For the backlog.

### Trivial
- A start given up before Steam starts writes its "ended N leftover processes" line late or never (Open Steam, Uninstall; read, not run).

## 4. Beyond the suite
X = 12 cases, Y = 5 cases. 14 passed or behaved as specified; X1, X2 and X3 fail (T-1, T-2), and Y3 prints the T-1 result without an assertion.
- X4 Play, then two Open Steam and an Uninstall: one cold start, three hand-offs. X5 a panic in a start gives the turn back. X6 Stop on the first Play: the waiting Open Steam starts Steam itself.
- X8 a service's name in an argument, in a game folder or in `drivers\`: spared. X9 quit while Play asks for the sign-in: the game is not handed over. X10 unreadable server at quit: the leftover ends, the server does not. X11 reused PID at quit: nothing ended.
- X12 real stand-ins, no Wine: the young one is spared, the same one ends once older than 5 s; the other prefix's is never touched; `reg.exe` is spared at a start and ends at quit. The log said 63 ms added (debug build, three processes).
- Y1 between the look and the signal a server comes, the process becomes unreadable, or becomes another program, start time or prefix: nothing ended in all five. Y2 cut walks keep the older copy. Y4 Play with Steam running does not keep the turn. Y5 `engine_for` keeps the older copy beside a leftover.

Safety: no Wine, Steam or vuretro was started. Only my own processes were signalled. PID 10080 still runs, with the same start time (08:42:11).

## 5. Not run, and why: the user's round
Do this on a build with T-1 fixed. Not tried here: a real Steam, a real leftover, the packaged app.

1. Before opening vuretro, in Terminal: `ps -axo pid,lstart,command | grep -i '[w]inedevice'`. Note the lines. Do not end anything by hand.
2. Open vuretro, press Open Steam once, wait for the window.
3. Send the lines of `steam.log` that contain `before the start of Steam:`, `leftover processes` and `Steam's engine:`. Expected: the patched copy; at most 20 ms with no Windows program running, 1 s with leftovers (AC-A11). If PID 10080 belongs to Steam's Windows, it is gone and the log says `ended 1 leftover processes`.
4. Press Open Steam twice while Steam starts (a later cold start will do). Expected: one `Steam's engine:` line for that start.
5. With Steam open and no unsaved game, quit vuretro with Cmd+Q. Time it: at most 35 s.
6. Run the command of step 1 again. Expected: no `winedevice.exe` of Steam's Windows. One of another Windows game may stay (AC-A10).
7. Open vuretro and Steam again. Expected: `steam.log` says `the patched copy` (AC-A10).
8. Optional: quit within a few seconds of pressing Open Steam. Expected: Steam does not appear afterwards, and no message shows.

A time row that did not occur is "not measured", not a fail.

## 6. Traceability
Covered: REQ-STEAMPATCH-32 to -36, and -39 except T-1; -37 on a fake clock only. Not covered: REQ-STEAMPATCH-38 (slice B), AC-A10, AC-A11.

## 7. Residual risks and recommendations
- Fix T-1. For r2: the X1 and X2 cases, the tests of this item, and the checks of the library crate.
- T-2 is cheap to close in the same place. Add tests for the five gaps of section 2.
- What left the process behind is still not known, and whether Sikarugir behaves like upstream Wine (Q-20) is open.
