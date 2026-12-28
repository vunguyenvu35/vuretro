---
id: TA-REVIEW-PC-HANDOFF-1
status: draft
date: 2026-12-29
author-role: ta
sources: >
  git diff f534724..074cee1 of crates/library/src/adapters (runs 1b 8271b77, 2a 957c18d and 2b 074cee1), then to 3c2dc96 (runs 2c and 3), with the handoff report; docs/03-design/PC-HANDOFF-1/tech-design.md;
  docs/08-implementation/reports/engineer/2026-12-29-plan-PC-HANDOFF-1.md
links: PC-HANDOFF-1
---
Role: ta

# Review of the plan and of runs 1b to 3

By reading only: nothing was built or run. This is not a PASS.

## Result
- **Plan: conforms; go on.** Its order (1b, 2a, 2b, 1a, 2c, 3) is better than the design's, because the red test H1 stays off `main` longer. The design follows it now.
- **1b: conforms.** The look is moved, and Steam passes its calls on. In `steam/tests.rs` no expected value changed.
- **2a: conforms, with two changes to make in 2b** (below).
- **Steam's side: unchanged as far as reading shows.** `RealProcs::new(Rule::Steam)`: no short name is read, `wine` is false, the candidate test and the re-read condition are the old ones, and `processes_of` keeps its old read. H16 is the proof, not this reading.

## To change in run 2b
1. `wine_procs/class.rs` 35-38, `WINES_OWN`: add `services`, `winedevice`, `plugplay`, `svchost`, `rpcss` (12 to 17 names), with cases in `wine_procs/tests.rs`, `wines_own_programs_are_passing_also_by_a_bare_name`. The gap was in the design's list, not in the Engineer's work.
2. `wine_procs/prefix.rs` 52-84, `tied_now`: take the `Rule` and use `Tie::new(rule)` at line 74. The three calls in `steam/leftover.rs` (73, 184, 200) hand in `Rule::Steam`. The look after `wineserver -k` and the proof before SIGKILL hand in `Rule::Games`.

## The four deviations
| Deviation | Ruling |
|---|---|
| The short name is read again whenever the arguments are | accepted: one more small call, and a process can become Wine after its start |
| `processes_of` under the games rule always reads afresh | accepted, for the moment before a signal or a proof only. For 30 processes: 30 argument reads and 30 name reads, about a millisecond by estimate, not measured. The follow every 0.5 s asks `alive` only and must not call it |
| `<path>/wine C:\...` no longer young is judged by the program behind the loader | accepted: a service stays a service, a game a program |
| `Start Game.exe` without quotes is a game | accepted: a wrong guess keeps "Playing" on and stops no game |

## A bare `services.exe` or `winedevice.exe`
- As built it is a program and can keep "Playing" on after the game, until Stop. Not seen so far: services always showed their full path.
- Run 3 does not cover it for certain. It lets go only what was never busy (1 % of a core), and a `winedevice` without its server was measured at about 1 %.
- With change 1 it is waited for 5 s at most.

## Not verified
The cost of `processes_of`; any run on a real game; the checks the Engineer reports.

# Run 2b (074cee1)

Conforms, with both changes above made. Steam's three calls hand in `Rule::Steam`; nothing else of Steam changed. By reading only.

## To change at the start of run 2c, in `adapters/handoff.rs`
1. **Doubt holds the session.** After `PASSING`, a program in `untied` that is not in `before` and `is_program`, while the look is not `complete`, goes into `held` like an updater.
   - 237-247: hold it instead of ending; 262-269 `ends`: no end while there is one.
   - 143: `program_seen` must not skip the full look every 2 s while what is held is in doubt.
   - 212: a program in doubt that is still there is not "gone", so `quiet_since` stays.
   - `tests.rs` 463-469 expects the old end; new cases are in H11 of the design.
2. **A look every 250 ms while waiting.** 134-147: with nothing held, return `false` before `next_look`. 192: `next_look` is the earlier of `now` + 250 ms and `quiet_since + PASSING` when nothing is held, else `now + SEEK`. The first look, and the one after the last program ended, stay immediate.

**Needs the BA first:** REQ-QEXIT-19 says that a list that could not be read completely ends the session after 5 s. Change 1 contradicts it until that line is corrected.

## The six deviations
| Deviation | Ruling |
|---|---|
| "Older than Play" is a list made right before the start | accepted, better than the design: a clock set back cannot fool it. 2c makes the `Handoff` directly before the spawn, after every setup step |
| A new process gets its own 5 s | accepted: it may be the game. The wait can then pass 5 s in all |
| Names once more right before the end | accepted: one read of a few processes, once |
| A full look every 2 s while only an updater holds | accepted: the design did not say how the game is noticed. About 0.5 % of a core |
| Another prefix's Wine is known by its server's folder | accepted: the same proof as the tie |
| No `native.log` line when nothing followed | accepted: an ordinary game needs none |

## Not verified in run 2b
The cost of a look for games: the 10 ms are Steam's, measured earlier. Any real game; the checks the Engineer reports.

# Run 3 (3c2dc96)

Conforms to section 9. By reading, while the Tester tests it. The two changes asked for in 2b are made.

## Before the merge: one change, in a run 3b of about 30 minutes
**A program that showed a window is busy for life.** Without it REQ-QEXIT-25 promises more than the code does ("a game that was really played is never let go").
- `handoff/quiet.rs` 46-68 (`restart`) and 76-95 (`minute`): `busy` also when its window is on screen; an unreadable list makes the minute unjudged. The rule is in the design, section 9, point 4.
- `wine_procs/mod.rs`, near 68: one more method of `ProcSys` with a body that cannot tell; `real.rs`, near 214: the real one.
- The list exists: `steam/window_macos.rs` 100, `windows()`. Move it out of Steam's folder, unchanged; the launcher must not depend on `adapters/steam/`.
- Cost: one read of the window list per minute, only while a session is followed.
- If this is not wanted now, the limit has to be written into REQ-QEXIT-25 (BA) before the merge.

## In the same run, or later: they only keep "Playing" on too long
1. `handoff/quiet.rs` 55-57: `used >= 6 s` in place of `played > MINUTE`. Now 0.7 s of processor time in a launcher of 65 s is "busy" for life, and starting alone can use that.
2. `handoff.rs` 291-297 and 375: a new process counts only when it is tied, or untied and not `is_elsewhere`. That check now runs only when no program holds (313-320).
3. `handoff.rs` 268: `lets_go` answers `false` when `held` is empty (a leftover that ends between `alive` and the look).

## The four points
| Point | Ruling |
|---|---|
| 11 or 10 minutes | 11 after a launcher, 10 after a game: the rule holds, the I1 row was wrong and is corrected. No code change |
| Busy at 1 % of the time since Play | accepted, with the floor of 6 s |
| Any new Wine process starts the count again | only this prefix's, or an undecided one |
| `hw.tbfrequency` | accepted. Native arm64: the same 24 MHz as `mach_timebase_info`. Intel: 1 GHz, which fits a kernel that counts in nanoseconds; from knowledge, not run. If it fails, nothing is let go |

"Once busy, always busy" is built already (`Usage.busy`), also through a pause of hours.

## For the BA
REQ-QEXIT-25: 11 minutes after a launcher and 10 after a game; the window, and the 6 s with 1 %, as reasons to be busy.

## Not verified in run 3
Any real leftover, paused game or window under Wine; an Intel Mac and a native arm64 build; the Engineer's test results.
