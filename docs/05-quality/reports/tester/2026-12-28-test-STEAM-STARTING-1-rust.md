---
id: TEST-STEAM-STARTING-1-rust-r1
status: draft
date: 2026-12-28
author-role: tester
sources: tech-design.md of feature/STEAM-STARTING-1-ui (sections 2 to 5.2); docs/01-business-analysis/spec/steam-starting.md; steam-engine-patch.md section 15; the handoffs of run 0 and run 2
links: STEAM-STARTING-1; DEF-034 (slice B); TEST-STEAM-UNSTEADY-1; ADR-013
---
Role: tester

# Test report: STEAM-STARTING-1, the Rust side, r1
- Build tested: head `be34f55` (code `5f5d1cb`; the head adds only the handoff), a clean `git archive` extract. `git status` was clean at the start.
- Environment: one Mac, Apple silicon, 15 cores, macOS 27.2; the Rust toolchain builds x86_64, so everything ran under Rosetta.
- Estimate 45 min. Used: 13 min, a break by a usage limit, then about 20 min. No child agents.

## 1. Verdict: FAIL for `be34f55`
One major defect, T8: an opening whose looks keep panicking never ends. Everything else asked for holds, except the minor T6. The verdict covers the Rust side of this commit only, not the page and not the joined app.

**Later commit, not part of the verdict:** while this test ran, the Engineer fixed both in `ba3e698`. My 12 extra cases all pass on the branch at `3c60f45`, T8 and T6b among them. Of that head only these cases were run and the diff of `ba3e698` read. It needs its own round.

## 2. Checks (CD-006)
| Check | Result |
|---|---|
| `cargo fmt --all --check`, root and src-tauri | run: clean |
| clippy `-D warnings`, core, library, runner, play | run: clean |
| clippy `-D warnings`, src-tauri | run: clean |
| core tests (unit, architecture, service) | run: 129, 4 and 227 passed, 0 failed, 1 ignored |
| library tests | run: 755 and 16 passed, 0 failed, 24 ignored |
| play tests | run: 107 passed, 0 failed |
| src-tauri tests | run: 41 passed, 0 failed |
| Steam tests of the library, 10 more times | run: 182 passed each time |
| T-3 pair, 400 runs; T-4, 100 runs | run: 0 failed; 0 failed |
| T-4 with the turn kept on purpose | run: fails after 30.01 s with "it hangs", as wanted |
| Extra cases, section 4 | run: 10 passed, 2 failed (T8, T6b) |
| Code broken on purpose, section 5 | run: 32 changes, 30 caught |
| Cost of a look, release build | run: section 6 |
| runner tests | skipped: no file of the runner changed and it does not use the changed API; its clippy compiles it |
| UI tests, `npm run build`, screenshots | skipped: the page is not in this verdict and has its own test |
| Full suite | skipped: the user did not ask "test all" |

## 3. Defects

### T8. A look that keeps panicking leaves the opening past every limit (major, proposed)
- **Steps:** a Steam that starts well from cold; every `window_look` panics; the thread's loop as in `watch_openings` (the panic is caught, the next tick comes after 1 s); a clock 100 times as fast. Press Open Steam and wait 1100 s of that clock.
- **Expected:** the opening ends at its limit, at the latest 900 s after the press (REQ-STEAMSTART-06, design section 3), and `slow` comes at 120 s.
- **Actual:** at 1100 s `opening` is still there, the stage is still `opening`, `openEnd` is `null`. 864 and 900 ticks were made. Frequency: 2 of 2 runs.
- **Cause:** `App::steam_opening_tick` (`crates/core/src/service/steam.rs`) reaches `SteamSigns::looked` only after `window_look` has returned. All limits are in `looked`, so a panic skips them. The comment in `watch_openings` ("must not leave the card there for good") does not hold.
- **Effect:** the card and the menu text stay until vuretro is restarted. A new press joins the same opening. Steam itself still opens. One panic alone is harmless (tried: the opening ends at 300 s).
- **Likelihood:** no input that makes a look panic is known. It is weighed as major because the limit is a stated requirement and nothing in the app gets out of it.
- **Test to add:** a host whose look always panics; the opening is over at the latest at 900 s. What such a look counts as (for example a list that cannot be read) is for the TA.

### T6. A joined press that starts Steam after the window was seen: no card and no notice (minor, proposed)
- **Steps:** two presses in one opening. One is handed to a Steam that is just closing, and a look still sees its window, so the opening ends as `window`. Steam is then gone, and the other press, which was still waiting, starts it from cold without the fix.
- **Expected:** the person sees that Steam is opening (REQ-STEAMSTART-01), and the notice comes once the window is there (REQ-STEAMPATCH-38, ruling R2).
- **Actual:** `opening` is `null` for the whole cold start; the notice is held and nothing releases it: still `none` 40 s after the window came. Seen on the pure states and through `App` (T6b).
- **Cause:** `handed_over` skips an opening that is over, but still calls `started(.., held = true)`. No later end `window` or `unknown` comes to release it. As no field changed, the thread is not woken either.
- **Likelihood:** low: it needs two presses within the moment in which Steam closes.
- **Ruling needed (TA):** for example, a cold start whose opening is over begins a new opening.

## 4. What was asked, and what was seen
| Case | Result | In the branch's own tests? |
|---|---|---|
| First press fails (`SteamDidNotStart`, `Other`, `Busy`, and 3 more kinds), a joined Uninstall waits, starts cold without the fix, window at 20 s | no end, then `window`, notice due | yes for one kind; the others only here |
| Joined press goes well first, then the first fails | goes on | yes |
| Two failed or refused, all 36 pairs in both orders | `closed` with the log of the first real failure; no end when both were refused | yes, most pairs |
| Steam gone from 30 s to 45 s while a joined press starts it | no `closed`, then `window` | **partly:** no test goes on to `window` after the gap |
| Remove Steam after F2 | `openEnd` null, nothing watched | yes, on the pure states only |
| 8 real threads: presses, panics in presses and looks, quit, Remove Steam, answers, the supervisor; 22 runs | no deadlock; numbers grow and none comes twice; no event repeats the one before; stages never go back; no ended opening returns; in the two runs whose output was read, the last event was the true state | no |
| Quit and Remove Steam while a start blocks | closed without waiting for the press; nothing left; the thread sleeps | only without threads |
| The first press panics while a joined one goes well | goes on, `window`, notice due | no |
| One look panics | the opening still ends at 300 s | no |
| Every look panics | **T8** | no |
| The thread over 15 minutes | 1801 looks, then 900 in the 30 minutes after F2, then nothing | no count |

- **Locks, by reading:** the send lock is always taken before the `seq` lock, never the other way. The window look runs outside both. The status of the page does run inside the `seq` lock, as C6 asks. No adapter lock is held while the page is told.
- **Lost `ready`:** a look that became old is made again; the two tests for it fail without that.
- **Notice:** once per run; none for a hand-off, for the copy, or for a Steam found running; held as designed, except T6.
- **DEF-034 slice A:** its tests pass, 11 runs. Without the step that stops a start at quit, at least six of them fail.
- The threads ran with a copy of the shell's loop, because `watch_openings` needs a running app.

## 5. Code broken on purpose
Caught: 18 of 18 in the core, 8 of 10 in the library, 4 of 4 in src-tauri.
- Not caught: the app's own `steam.exe` counts as Steam before the list of processes has it (`know_steam`, `child.is_some()`). A small gap in the tests, not a fault.
- The other one changed nothing that can be seen (`cold` stayed false), so it proves nothing.
- Not covered by any test, by reading: `watch_openings` itself, that is, the panic guard around a tick and the supervisor's use of `steam_news_of`.

## 6. Cost of a look (release build, x86_64 under Rosetta, no Steam running)
| Load | Median | Slowest | Processor time for 40 looks |
|---|---|---|---|
| 35 | 15.0 ms | 34 ms | 0.54 s |
| 33 | 23.8 ms | 66 ms | 0.71 s |
| 32 | 13.8 ms | 27 ms | 0.50 s |

- Every one of these looks reads the list of processes. That is over the 10 ms of W4, so reading it only every 2 s while Steam runs is needed, and it is built and tested.
- At most about 3 % of one core, or about 25 to 30 s of processor time in 15 minutes (calculated). With Steam running it should be less; that was not measured. Nor was a quiet Mac.

## 7. The joined test must still cover
1. T8 and T6 again on the joined head, with the full scoped checks.
2. The real way from a press to the card: `on_steam_news`, `watch_openings`, the event, the page; also a panic in a press inside the app.
3. That the page drops an older `seq`, and an answer that comes after a newer event.
4. The second read after `setup_steam` (R7).
5. T6 on the page: a second opening right after the first one ended.

## 8. Not verified
- No app, Steam or Wine was started. Steam's update window and its owner, the sign-in window, the uninstall question, a minimised window, another Space and the stock engine were not seen.
- That the packaged app may read the list of windows without a request of macOS (V-M2); a sleeping Mac.
- Linux and Windows.

## 9. Notes on the run
- The scratch folder is shared. At 23:17 another agent replaced a settings file of mine, so my release build went into the Engineer's folder `.claude/cargo-target/steam-starting` (its `release` part, built from `be34f55`). I deleted nothing there. A later release build there should start from touched files.
- cargo takes files with an old date for unchanged when several extracts share one target folder. One of my runs was wrong because of it and was repeated; the final runs were made with fresh dates. `git archive` gives the date of the commit, so other roles can meet this too.
- The extra cases (`tester.rs`) are not on the branch; T8 and T6 have tests of the Engineer in `b58befe`.
