---
id: TEST-PC-HANDOFF-1-r1
status: draft
date: 2026-12-29
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-29-handoff-PC-HANDOFF-1.md, docs/03-design/PC-HANDOFF-1/tech-design.md, docs/01-business-analysis/spec/pc-quickexit.md
links: docs/04-wbs/context/PC-HANDOFF-1.md
---
Role: tester

# Test report — PC-HANDOFF-1 r1
- Tested: a clean `git archive` extract of `93aa904` (last code and tests `3c2dc96`). `origin/main` (`ac8c777`) is contained in it, so this is also the merged state. The worktree was clean at the start.
- Environment: macOS 27.2, Apple M5 Pro, x86_64 build under Rosetta; Wine Staging 11.21. Other builds ran at the same time.
- Estimate 40 min, used about 30 min. No child testers.

## 1. Verdict: no PASS yet, r2 needed
**No blocker or major defect. One minor defect (F1) and two gaps in the tests (F2, F3).** This round cannot be a PASS: run 3b changes the letting go while I test (coordinator, during this run), and the PASS must cover the head after it. This is an open round, not a FAIL.

The main rule holds in all I ran but F1: a game behind its launcher is neither stopped nor called ended. **It is now also seen with real Wine**, with small console programs as launcher and game.

## 2. Scoped checks (CD-006)
From `git diff --name-only origin/main...`: core (one test file), library, docs.

| Check | Result |
|---|---|
| `cargo fmt --all --check`, root and `src-tauri` | run, clean |
| clippy `--all-targets -D warnings`: core, library, runner | run, clean |
| clippy the same, `src-tauri` | run, clean |
| Tests, passed / failed / ignored | run: core 370 / 0 / 1, library 846 / 0 / 24, runner 191 / 0 / 5, `src-tauri` 52 / 0 / 0; the same as in the handoff |
| The item's tests again (`handoff`, `wine_procs`, `launcher`) | run 17 times: 16 green, 1 with one failure (O1) |
| `src-tauri`, `cargo check` | skipped: clippy and the tests build it |
| npm, UI, screenshots | skipped: no UI file changed |
| The other ignored tests | skipped: they are not of this item |
| Linux and Windows builds | skipped: no such machine here; the new code is macOS only |

## 3. Findings

### F1, minor: a game whose file name contains `beclient` or `beservice` is stopped 5 s after its launcher
- **Steps:** a launcher starts `C:\Game\CubeClient.exe` and ends. Done with a real stand-in process (`Bed` of `launcher/follow.rs`) and with the fake Mac (`TribeClient.exe`, `VibeService.exe` too). Always.
- **Expected:** it holds the session like any game (REQ-QEXIT-18; REQ-QEXIT-19 names anti-cheat services only).
- **Actual:** the session is over after 5.1 s with 0.15 s of play time, and the running game is killed.
- **Cause:** `PASSING` in `wine_procs/class.rs` looks for `beclient` and `beservice` (BattlEye) anywhere in the name. The design asks for that, so the design changes too.
- **Why minor:** I know of no real game with such a name, and before this item every such game was stopped. But it breaks the item's main rule, and the fix is small: take these two only at the start of the file name. Test to add: `CubeClient.exe` is a program, `BEService_x64.exe` is passing.
- Still in the code at the branch's head when I wrote this. It has no DEF number yet; the PM gives it.

### F2, minor, tests: an unreadable prefix is not guarded
The code is right: with the folder unreadable the game was kept (fake: 30 min; stand-in and real Wine: 9 s). But when I made such a look count as complete, **no test failed**, and a game would then be stopped. The handoff names this gap. My test `t_prefix_unreadable_all_through` can be taken over.

### F3, minor, tests: `waiting_alone_waits_for_the_game_too` passes when the game is killed
With the loop in `wait_for_the_followed` switched off, `wait` ends the running game after 2 s, and the test still passes: it only asks for 1.4 s and one `-k`. It should also check that `-k` had not run and the game was alive just before its end.

### Observations, no defect
- **O1, an unsteady test:** `an_ordinary_game_ends_without_a_wait` failed once in 17 runs beside the others, never in 25 alone. I did not keep the message. A possible cause, which I can produce: a new process with a Windows path that holds no server yet makes the end of an ordinary game wait, 5.0 s in my test. That follows the design (a new process gets its own 5 s) and is not counted as play time. A person could meet it when another Wine program starts just as the game ends.
- **O2:** everything under `C:\windows\` is waited for 5 s only, so a game run by `javaw.exe` or `winevdm.exe` from there would be stopped (fake Mac). This is the design's rule; worth a line under its limits.
- **O3:** a helper shown by a bare name that is not in the list (`ping`, real Wine) holds "Playing", as the spec says. Stop ended it.
- **O4:** if the Mac's process list comes back without the game at the one deciding look, the session ends at once (fake Mac). `sysinfo` keeps its old list when a read fails, so this needs a failed read at that moment. Not seen.
- **O5, at the merge:** `USE-CASES.md` still says "not built", and the changelog says stand-ins only.

## 4. Beyond the suite

### Real Wine
A copy of Wine Staging 11.21 (same checksum as the Domain expert's) and two new prefixes of my own, display driver off. The launcher is a copy of `cmd.exe`, the game a copy of `ping.exe`; started and followed by the real `ProcessLauncher`.

| Case | Seen |
|---|---|
| Launcher ends with 0; with 1; a chain of two | the game runs to its end, then the session ends; exit code not known; nothing left |
| Launcher killed while the game runs | the game goes on; over at its end, 15.0 s counted |
| Game shown as bare `game.exe`, its launchers killed | still "Playing" after 8 s; Stop ends it in 0.55 s |
| Stop with a game of a second prefix beside it | ended in 0.8 s; the other game, its services and its server run on |
| Helper left (`C:\windows\system32\ping.exe`) | over 5.1 s after the launcher, not in the time, then ended |
| A game from before Play | lives on when the new session ends by itself; Stop ends it |
| Prefix folder moved away for 9 s and put back | the game runs on, its time is right (21.9 s) |
| An ordinary game | exit code 0; `wait` took 802 to 814 ms, 794 to 800 ms without the follow |

### Stand-ins and the fake Mac
- **4,000 random sequences** (chains of 1 to 5; names bare, cut, stale or missing; late ties; cut looks; clock set back, forward and drifting; prefix unreadable up to 20 s; other prefixes; older programs): 0 ended early, 0 foreign programs signalled, 0 older programs ended.
  - In 86 the play time was over 0.7 s short; those I looked at had a last program that lived under 5 s and could not be told yet.
  - In 11 the end came later than 11.5 s; those I looked at had an unreadable prefix beside another prefix's Wine, as designed.
  - My first two versions of this test reported early ends. Both were faults of my model (a game already there before Play; an old name that never got corrected) and are fixed.
- **14 random real chains** with a neighbour prefix, older programs, Stop and a moved prefix: all right.
- **A PID used again** by another prefix's program: not followed, not signalled. **Mac programs that only show a Windows path:** Stop leaves them alone.
- **`native.log`:** the same size after each of 40 Plays; the app's lines stay beside the game's.
- **Processor time** against `ps`: native 2.86 and 2.97 s against 2.86 and 2.98; translated 2.94 against 2.94. `hw.tbfrequency` is right under Rosetta here.
- **An ordinary end, stand-in:** 33 to 34 ms with the follow, 7 to 8 ms without; about 15 ms more at the start.

### Code broken on purpose (13, judged by the Engineer's tests only)
- **Caught, 8:** signal without the start-time check; nothing is older than Play; an older program does not stop the ending; Stop not marked; log not appended; short name not cut to 15; the launcher's code given; nothing killed after `-k`.
- **Not caught, 5:** F2; F3; and three double checks before SIGKILL (PID and start compared, tie proven again, other prefixes left out). For those three another check still stands behind them, so I count no gap.

### Read only
- **Steam:** `matching.rs` and `tie_macos.rs` are moved; under `Rule::Steam` the conditions are the old ones. Its 195 tests in `steam/tests.rs` are all there; the five changed `assert` lines only have a new path.
- **Console games:** `spawn`, its save check and their Stop are unchanged but for `follow: None`.

## 5. Not run, and why
- **Letting go (point 3):** left for r2 on the coordinator's word, because run 3b changes it. Only the Engineer's tests of it ran.
- A real game, a real launcher, a window, Steam: not allowed in this task. Sikarugir and the desktop start: not tried.
- A Mac that really sleeps, a clock really set back: not allowed; fake clock only.
- A native arm64 build, an Intel Mac: not available.
- The app itself was not started; `App::watch` was tested with fake processes only.

## 6. Traceability
| Requirement | State |
|---|---|
| REQ-QEXIT-18, -20, -21, -22, -24 | covered, also with real Wine; F1 is against -18 |
| REQ-QEXIT-19 | covered; F1 |
| REQ-QEXIT-23 | stand-ins only: with Wine no launcher ended within 0.6 s |
| REQ-QEXIT-25 | open, r2 |

## 7. For r2
1. The checks of section 2 on a clean extract of the new head; `windows_macos.rs` was moved, so the Steam tests too.
2. Letting go as in the new design: a window at one look only; hidden, see-through and small windows; an unreadable list; the 6 s; new processes of another prefix; nothing held.
3. F1 to F3, if they are fixed.
4. Again on the new head: the random sequences and the real Wine cases, about 5 min. The tests and logs are in `/private/tmp/claude-501/s/837890841234/scratchpad/tester-pch1/r2-tests`, the engine and prefixes beside it.

**Only the user can try:** a real game with its own launcher (does "Playing" stay, does Stop work, is the play time right), and one ordinary game that should close as fast as before.
