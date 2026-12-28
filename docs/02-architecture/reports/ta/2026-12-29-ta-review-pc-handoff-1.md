---
id: TA-REVIEW-PC-HANDOFF-1
status: draft
date: 2026-12-29
author-role: ta
sources: >
  git diff f534724..957c18d of crates/library/src/adapters (runs 1b 8271b77 and 2a 957c18d); docs/03-design/PC-HANDOFF-1/tech-design.md;
  docs/08-implementation/reports/engineer/2026-12-29-plan-PC-HANDOFF-1.md
links: PC-HANDOFF-1
---
Role: ta

# Review of the plan and of runs 1b and 2a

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
