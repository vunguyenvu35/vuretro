---
id: TEST-DATA-SAFE-SAVES-1-R1-r1
status: final
date: 2026-12-28
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-28-handoff-data-safe-saves-1-stop.md; docs/01-business-analysis/spec/game-saves.md (REQ-SAVE-10); docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (S12, 2b, A1 to A11); docs/02-architecture/adr/ADR-016-close-request-to-the-runner.md
links: docs/04-wbs/context/DATA-SAFE-SAVES-1.md
---
Role: tester

# Test report: DATA-SAFE-SAVES-1 run R1 (Stop closes a console game properly), r1
- Covers: branch head `dca4e52`, code `2118104`, **as merged in a scratch clone with main `876b1c8`** (`git archive` extract of that trial merge). Worktree clean at the start.
- Environment: one Mac, macOS, 15 cores, load 29 to 76 during the run. Time: estimate 40 min, actual about 80 min in two parts, over the limit of 45; the Tauri lint alone took 15 min on the busy machine. No child agents.

## 1. Verdict: PASS. All criteria 10a to 10k hold with a made-up core, 0 defects; nothing was tried with a real game

**The merge is not clean:** `CHANGELOG.md` conflicts (both sides add a first line under "Fixed"). Keeping both lines solves it. No code file conflicts, and no code file was changed on both sides.

## 2. Checks
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| clippy `-D warnings`, all targets: core, play, library, runner, test-core | run: clean |
| tests of core, play, library, runner | run: 1,239 passed, 0 failed, 24 ignored |
| `src-tauri`: clippy `-D warnings`, all targets (includes the check build) | run: clean. `ui/dist` was a one-line stub |
| `src-tauri`: tests | run: 34 passed, 0 failed (all tests of that crate; it has few) |
| Second trial merge, with main `f9d8ffd` (DEF-033 merged meanwhile): `src-tauri` fmt, clippy, all tests | run: clean; 41 passed, 0 failed. `crates/` is byte for byte what was tested above, so its tests were not repeated |
| New tests on the failing-test commit `b983969` | run: 11 fail, as the handoff says |
| Faults put in on purpose | run: section 4 |
| New and changed tests 10 times, load 37 to 76 | run: 10 of 10 rounds green (1,130 passed, 0 failed) |
| `make smoke` | skipped: it writes to the real data folder (limit of this task) |
| UI tests and build, `ui-shots` | skipped: no UI file changed |
| Full suite | skipped: not asked (CD-006) |

## 3. Criteria
"Real" = the real runner and `ProcessLauncher` with a made-up core, no window.

| # | Result | Evidence |
|---|---|---|
| 10a | PASS | A1, real; red before the code. No real core tried |
| 10b | PASS | battery and the core's own file from the same frame (A2, A11); `.stateauto` by the real session with a stand-in window |
| 10c | PASS | runner frozen with SIGSTOP, real limits, Stop pressed 50 times: ended at 3.2 s, old save untouched. "Alive at 2.9 s": it was still there at every look before 2.99 s |
| 10d | PASS | core that hangs at unload: ended at 10.2 s; battery save written, play time reported |
| 10e | PASS | A5; also in the two rows above |
| 10f | PASS | A6 with a made-up window; that both real windows ask `close::wanted()` was read, not run |
| 10g | PASS | A7; Stop at 40 moments of the start (0 to 1.6 s): 13 left the saves unchanged, 27 saved whole, none cut. Load of 8 s: ended at 3.2 s, saves unchanged. See O2 |
| 10h | PASS | A8; also with both pipes gone: the runner plays on and saves at its normal end. The app side was read: the quit code does not touch a console game |
| 10i | PASS | A9; runner killed at about the moment of Stop, 20 times: no panic, no wait for a limit |
| 10j | PASS | a native program is killed at once; the Windows, Steam and native path gets no pipe (read), and its existing tests are green |
| 10k | PASS | A10 |

## 4. Beyond the suite
**The changed A7 test is still a real check.** It now waits for the core to be loaded, then presses Stop during a load of 1 s. With the "nothing before the first frame" rule removed it fails. The first version, run here, passed (1.6 s). It can fail only when the program needs more than 3 s to start; that is the limit of 10g, and the saves are then unchanged (tried with a load of 8 s). No fault behind it. The cause of the Engineer's one failure is still not proven.

| Fault put in | Caught by |
|---|---|
| a second Stop kills | A5 |
| only the 3 s limit counts | A4, twice |
| save although no frame was run (session; headless) | A7, both |
| the end of the input closes the game | A8 |
| other reports are thrown away when the runner fails | A4 (put in alone) |

| Extra case | Seen |
|---|---|
| Stop around the normal end, 60 tries | 57 just before it, 3 just after: each time a clean end, both saves whole, play time told once |
| Core still writing its own file at 10 s | killed at 10.1 s; the file had 93,000 of 200,000 bytes, and **the old file was gone**. See O1 |
| Started by hand: input closed, `/dev/null`, input and output closed, a pipe that ends; with and without `--events` | all 8 play on; without `--events` a close line is ignored |
| Full pipe | not reachable, read: one line of 32 bytes is written once into a new, empty pipe. A runner that never reads is ended at 3 s |
| Two Stops at once | read: Stop sets one flag, and one thread alone talks to the runner |

## 5. Defects and observations
Defects: none.

- **O1, for the PM (as the spec says, 10d and "Limits").** The kill at 10 s is right by the spec, but a core that is still rewriting its own file then loses the old copy too, not only the session. Before this change Stop left that file alone. It needs a close of more than 10 s, so it is rare; no real core was timed. Time the slowest ones (disc systems) in the final session.
- **O2.** A core that writes its own file at unload does so even when no frame was run. vuretro cannot prevent it; closing the window did the same before.
- **O3.** Design 2b says a core that hangs in a write is killed at 3 s. The `exit` event goes out before the saves are written, so it is 10 s. This fits 10d; the design's table should be corrected.
- **O4, read.** If vuretro is quit within the 3 s or 10 s after Stop, nobody holds the limits: a hung game stays open.
- **O5, for testers.** Extracts of one repository that share a build folder also share cargo's cache: an older file time counts as built. Touch the sources first. My first queue had this fault; it was stopped and run again.

## 6. Not verified
- No real game, real core, real window or the real app. Still to try by hand: save in the game, Stop, start again; once with Neo Geo Pocket or Lynx; once while paused.
- Ubuntu and Windows. `stop.rs` does not run on Windows, and the input thread there is untried.
- A real slow disk, full disk or power cut. Battery saves are not yet written safely (runs E1 to E3), so a kill during a write can still cut one.

## 7. Recommendation
Merge, with both CHANGELOG lines kept. Main moved to `f9d8ffd` during this test; the merge with it was tried too (section 2) and conflicts in `CHANGELOG.md` only. If main moves again, compare the merged diff first. Put the tries of section 6 and the timing of O1 into the final session.
