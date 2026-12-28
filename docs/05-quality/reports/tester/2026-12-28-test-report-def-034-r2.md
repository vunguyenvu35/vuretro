---
id: TEST-DEF-034-r2
status: draft
date: 2026-12-28
author-role: tester
sources: docs/01-business-analysis/spec/steam-engine-patch.md section 15; docs/08-implementation/reports/engineer/2026-12-28-handoff-def-034-r2.md; docs/05-quality/reports/tester/2026-12-28-test-report-def-034-r1.md
links: DEF-034; docs/04-wbs/context/DEF-034.md
---
Role: tester

# Test report — DEF-034 slice A, r2
- Build tested (commit): `9302efc` (code `f49881c`), in a clean detached worktree; mutations and extra cases in `git archive` extracts. Date: 2026-12-28. Environment: one Mac, Darwin 27.2.0.
- Estimate: 35 minutes, no child testers. Actual: about 20.

## 1. Verdict: PASS
**PASS for slice A of DEF-034 at `9302efc`.** T-1 and T-2 are fixed, AC-28 is met with the setup included, and no blocker or major defect is open. AC-A10, AC-A11 and the times on a real Mac can only be checked in the user's round (section 5). Slice B is not covered.

| Asked for | Result | Evidence |
|---|---|---|
| T-1, my r1 cases X1 and X2 on the whole setup | fixed | Z1: no `steam.exe` after a quit, whether the write is quick or outlives the quit |
| T-2, my r1 case X3 | fixed | Z1: the press answers `cancelled`, one start in all. New test: Open Steam, Uninstall and Play |
| AC-28 for Open Steam, Play, Uninstall | met | the T14 tests: server wait, copy, write; quit and Remove Steam |
| AC-28 for the setup | met | Z2: the same three steps, quit and Remove Steam, with and without the core's cancel: 12 of 12 |
| Remove Steam during a setup | met | Z2. In the app the core answers `busy` first (read) |
| A second setup after a cancelled one | met | Z1: it succeeds with one start of Steam |
| Deadlock between the setup's turn and the engine lock | none found | read: the setup lets go of the engine lock before it takes the turn. Z3: setup beside each other start, both orders. Z4: 40 rounds of 8 threads (starts, setup, closes, engine choice) |
| The setup's own messages | unchanged | Z7: result, progress, `setup.log` and `steam.log` in 10 situations, identical on `273cc90` and `9302efc`. A Stop in the first start gives `cancelled`, as before |
| The five new tests | each notices its gap | A8 and B5 run by me; A6, A7, A13, B5b and C9 are the Engineer's figures, the tests were read |
| B5: does a held lock fail instead of hanging? | yes for Play, no for the setup | B5: 5 tests fail, 3 of them by the 30 s limit, and the run ends. For the setup see N4 below |

The other criteria keep their r1 result: AC-17 to AC-24, AC-26 and AC-27 are met. The tests of those rows changed only by the time limit around them; no expected value changed.

**AC-22, a fact from the coordinator, not my observation:** the user's real leftover, PID 10080, ignored SIGTERM for 3 s and ended with SIGKILL. This supports ending leftovers with SIGKILL. It was not ended by vuretro.

## 2. Figures
- `cargo fmt --all --check`, and in `src-tauri`: run, clean.
- clippy `-D warnings` on library, runner and `src-tauri`: run, clean.
- library tests: run, 730 + 16 passed, 21 ignored. runner: run, 72 passed, 1 ignored (TST-08 did not show). `src-tauri`: run, 34 passed.
- The 50 tests of this item, 5 more times: run, all passed.
- core and play: skipped, no file of them changed since r1, where they passed.
- UI tests and build: skipped, no UI file changed. Linux and Windows: skipped, not available. Ignored tests: skipped, they need a real engine or Steam. Full suite: skipped, not asked.
- Mutations of the r2 code: 12 run, 8 failed a test, 1 hung the run, 3 not noticed. A first run of the 12 was thrown away: my build setting was missing.

| Mutation | Result |
|---|---|
| setup outside the turn; ignores a close; ignores Stop; tells a stopped start as a failure (N1, N2, N3, N11) | noticed |
| a running close is not seen (N6); early notes not written (N8); A8; B5 | noticed |
| the setup never gives the turn back (N4) | the run hangs |
| the setup keeps the turn while it waits for the window (N5); the count is not raised when a close ends (N7); the setup's first clearing ignores a close (N10) | not noticed; the code is right (read) |

## 3. Defects
- T-1 (major): closed. T-2 (minor): closed. The late log line (trivial): closed.
- **T-3 (minor, an older test, for the backlog): cause found.** `the_region_reader_finds_a_file_this_process_only_maps` asserts that its own process holds no file in `.wine-501/server-1000011-26fec6b`. `the_descriptor_reader_lists_a_file_this_process_holds_open` holds a file open in a folder of the same name, in the same process. Run together, 282 of 400 runs failed with "no descriptor left"; alone, 0 of 400. A server name of its own for one of the two tests ends it. It is a fault of the tests, not of the app. Until then a library run can fail on it now and then.
- **T-4 (trivial, new, test only):** `a_setup_that_is_not_stopped_still_makes_its_first_start` is not inside `in_time`, so a turn kept by the setup hangs the run (N4). Wrap it; a check for N5 fits there too.

## 4. Beyond the suite
Z1 to Z5 and Z7, all passed, are described in section 1, except Z5: with two closes at once a press is refused until the last one ends, then served.

Safety: no Wine, Steam or vuretro was started, and no process outside the test runs was signalled.

## 5. Not run, and why
Not tried: a real Steam, a real leftover ended by vuretro, the packaged app, real waiting times. The user's round is section 5 of the r1 report, with two changes:
- step 3: PID 10080 is gone, so `ended 1 leftover processes` is expected only if step 1 lists a leftover;
- step 8 also holds for the setup, but nobody has to set Steam up again for it.

## 6. Traceability
REQ-STEAMPATCH-32 to -36 and -39: covered. -37: on a fake clock only. Not covered: AC-A10, AC-A11; REQ-STEAMPATCH-38 and AC-25 (slice B).

## 7. Residual risks and recommendations
- As the handoff says, one Mac Driver value already being written can end after a quit that waited its 5 s. It starts no Steam.
- What left the process behind is still not known; Q-20 is open.
