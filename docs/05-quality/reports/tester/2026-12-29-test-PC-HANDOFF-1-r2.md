---
id: TEST-PC-HANDOFF-1-r2
status: draft
date: 2026-12-29
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-29-handoff-PC-HANDOFF-1.md, docs/03-design/PC-HANDOFF-1/tech-design.md, docs/01-business-analysis/spec/pc-quickexit.md
links: docs/05-quality/reports/tester/2026-12-29-test-PC-HANDOFF-1-r1.md
---
Role: tester

# Test report — PC-HANDOFF-1 r2
- Tested: `3f11863` (last code and tests `8361a4d`) merged with `origin/main` `e8e4520`, without a conflict, in a throwaway copy (tree `bc8e2ff`), sources touched first. The worktree was clean.
- The branch moved to `3d067ae` meanwhile. That commit changes only the design (`crashpad_handler`, as the code has it), so the verdict covers it.
- Environment: macOS 27.2, Apple M5 Pro, x86_64 build under Rosetta; Wine Staging 11.21. Estimate 35 min, used about 25. No child testers.

## 1. Verdict: PASS
**0 blocker, 0 major, 0 open minor defects.** F1 to F3 of r1 are cured. No real game or real launcher has been tried; only the user can do that (section 5).

## 2. Scoped checks (CD-006)
| Check | Result on the merged state |
|---|---|
| `cargo fmt --all --check`, root and `src-tauri` | run, clean |
| clippy `--all-targets -D warnings`: core, library, runner, `src-tauri` | run, clean |
| Tests, passed / failed / ignored: core | run: 371 / 0 / 1 |
| library | run: 924 / 0 / 27, and its four test files 70 / 0 / 3 (`unread_folders` of SCAN-UNREADABLE-1 among them) |
| runner | run: 134 / 0 / 4 |
| `src-tauri` | run: 56 / 0 / 0 |
| `src-tauri`, `cargo check` | skipped: clippy and the tests build it |
| npm, UI, screenshots | skipped: this item changes no UI file |
| The other ignored tests | skipped: not of this item |
| Linux and Windows builds | skipped: no such machine here; the new code is macOS only |

(The runner's 191 in r1 and in the handoff includes three test files of the library. The sums are right.)

## 3. Defects of r1
| | State | Seen |
|---|---|---|
| F1, `CubeClient.exe` | closed | the stand-in holds "Playing" past 9 s. Both old rules put back: a test fails |
| F2, unreadable prefix | closed | the same break as in r1 now fails a test |
| F3, `waiting_alone_...` | closed | the same break as in r1 now fails it |
| Two unsteady tests | cured | below |

**Under load:** the item's tests and Steam's (324) ran 20 times, four at a time, with 14 busy loops beside them (load up to 24). 20 of 20 were green.

**Names:** 57 names of games and launchers, written from memory (`LeagueClient.exe`, `TslGame_BE.exe`, `CrashLands.exe`, `StarCraft.exe` and others), are all programs. 14 known helpers (`UnityCrashHandler64.exe`, `CrashReportClient.exe`, `BEService_x64.exe` and others) are all passing.

## 4. Beyond the suite

### Letting go, with real Wine and a window: seen for the first time
Wine's own `notepad`, copied as `window.exe`, behind a launcher that ends. My own prefixes; a clock 200 times as fast.

| Case | Seen |
|---|---|
| With the Mac driver | **the window (906 x 683, on screen) belongs to the PID of the Windows program itself**, not to `explorer` or the server. Still "Playing" after what counts as 30 min; Stop ends it |
| The same program with no display driver | let go after what counts as 12 min, at the first moment I could see; it and Wine's services run on; the log line is right |
| The next Play | ends by itself without touching it; Stop then ends it |

### Letting go, 1,500 random runs on the fake Mac
Random work per minute, windows (hidden, see-through, 149 high, on another layer, 200 x 150), an unreadable list, other prefixes' new programs every 45 s, and a new program of its own. The expected result came from the written rule.
- 1,128 were let go, 372 kept, **0 wrong**: none before 11 minutes, none that had to stay, nothing signalled, the quiet time never counted, and none kept without a reason.
- A first version reported 104: a helper that came and went within 20 s, between two looks, does not restart the count. It does no harm, and my expectation was too strict.

### Again from r1, on the new code
- **4,000 random sequences:** 0 ended early, 0 foreign programs signalled, 0 older programs ended. 14 random real chains: all right.
- **Real Wine:** launcher with 0, with 1, a chain, killed; bare name; Stop beside a second prefix; a game from before Play; the prefix moved away. All as in r1.
- **An ordinary game:** exit code as before; `wait` took 814 to 830 ms, 800 to 804 ms without the follow.
- `native.log` is the same size after each of 40 Plays; processor time agrees with `ps`.

### Code broken on purpose: 28, judged by the Engineer's tests only
- **26 caught:** every part of the window rule but one, the 6 s, the 60 s, the 10 minutes, the first minute, foreign and own new programs, nothing held, the way out after letting go, F1 to F3, the clock ticks.
- **2 not caught, trivial:** 5 s in the place of 6 s; and a window seen only at the moment when the programs that hold the session change (the look at the next minute sees it too, if it is still there).

### Read only
Steam: the reading of the window list only moved; its tests are in the runs above.

## 5. Not verified
- **A real game with its own launcher; an ordinary real game.** Not allowed here.
- A game in full screen, minimised at every look, or on another Space; Sikarugir; the desktop start; Steam beside a game.
- A Mac that really sleeps, a clock really set back; a native arm64 build; an Intel Mac.
- The app itself was not started. I did not watch the screen for a permission question about windows; the list was read at once.

**Only the user can try:** a game with its own launcher (does "Playing" stay, does Stop work, is the play time right), and an ordinary game that closes as fast as before.

## 6. Traceability
REQ-QEXIT-18 to -22, -24 and -25: covered, also with real Wine. REQ-QEXIT-23 (launcher under 0.6 s): stand-ins only, because no launcher under Wine ended that fast.

## 7. Limits to know, and for the PM
- **An updater after a second launcher is stopped after 5 s** (fake Mac): a launcher that Play started ends, a second one runs, starts `Updater.exe` and ends. The updater then counts as a leftover. This is the written rule, and before this item it was stopped even sooner. A cut update could still annoy; worth a row in the backlog. A game with `update` in its name would meet the same.
- A game run by a program under `C:\windows\` (`javaw.exe`, `winevdm.exe`) is stopped after 5 s (r1, O2).
- An ordinary game's end can wait up to 5 s when another Wine program starts at that moment (r1, O1).
- `USE-CASES.md` still says "in review, not built" (UC-28): to be put right at the merge.
- Removed: my scratch folder with the engine copy, the three prefixes, and their folders in `/private/tmp/.wine-501`. Kept: `.claude/cargo-target/pc-handoff-test` (build output), which can go.
