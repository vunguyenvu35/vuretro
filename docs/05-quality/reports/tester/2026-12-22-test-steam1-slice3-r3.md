---
id: TEST-STEAM-1-S3-r3
status: draft
date: 2026-12-22
author-role: tester
sources: >
  handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice3.md, r3 section (head 70a899b, code 748c6c3; since r2 e8f0199: 94eba4f red, 748c6c3 fix);
  DEF-STEAM3-05 (this folder); TA conformance docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice3.md seam 4 / S7; round 2 report 2026-12-22-test-steam1-slice3-r2.md
links: STEAM-1; DEF-STEAM3-05; CD-030
---
Role: tester

# Test report — STEAM-1 slice 3 (Play through Steam) r3
- Build tested: 70a899b (code 748c6c3), from a clean `git archive 70a899b` extract (`steam-tests/out/x-70a899b`). The extra cases ran in a second copy (`out/x-70a899b-extra`), never in the worktree.
- Environment: macOS Darwin 27.2, one machine.
  - Own cargo target folders (`target-s1`, `target-s1-tauri`; PRO-35/CD-031), `CXXFLAGS` set.
  - Stub shell scripts stand in for `wine`. No Wine, no Steam, no app run.
- Intake (PRO-34): worktree `git status` empty, HEAD 70a899b. The diff since r2 is `real.rs` (`reg_query`), `tests.rs` and the handoff only.

## 1. Verdict: PASS (of 70a899b, for what can be tested without a real Wine)
- DEF-STEAM3-05 is fixed and re-tested.
- 0 blocker, 0 major, no new defect. The open defect list of slice 3 is empty.
- Conditions are unchanged from r2: merge after slices 1 and 2 and G-1 (CD-030); the rest of S7 (go through slice 1's command builder) is a merge item.

## 2. Checks (scoped, CD-006: library-only Rust change → library + its direct dependents runner and src-tauri)
| Check | Result |
|---|---|
| `cargo fmt --all --check`; `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check` | run: clean |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run: clean |
| `cargo test -p vuretro-library -p vuretro-runner` | run: 535 pass (+13 ignored), 72 pass (+1 ignored). Same as the handoff. It includes the Engineer's new `a_child_left_holding_the_output_does_not_stretch_the_sign_in_check` |
| `cargo clippy` + `cargo test` in src-tauri (depends on library by path) | run: clean; 14 pass |
| Extra cases r3 (`tx3_*`, stub scripts) | run: pass (4.1) |
| core, play, UI, ui-shots | skipped: unchanged since r2, and not dependents of library (core and play are its dependencies, not dependents) |

## 3. Defects
| ID | Severity | Status |
|---|---|---|
| DEF-STEAM3-05 sign-in query past its bound | minor | **fixed, re-tested** (4.1) |

## 4. Beyond the suite
### 4.1 DEF-STEAM3-05 variants (`tx3_sign_in_check_variants_keep_the_bound_and_leak_nothing`, bound 2 s, ceiling 2.6 s)
| Stub | Answer | Time |
|---|---|---|
| my r2 scenario: answer printed, `sleep 8 &` keeps stdout, exit 0 | none (the output is not complete before the deadline) | within bound |
| the same with a child that holds the pipe for 30 s | none | within bound |
| answer printed, then the query never exits | none, the query is killed | within bound |
| the query never prints and never exits | none | within bound |
| answer after 0.4 s, then exit | signed in (yes) | under bound |
| answer only after 3 s (past the deadline) | none | within bound |
| `ActiveUser 0x0` at once | signed out (no) | under bound |
| answer on stdout but exit 1 | none (a failed query is not trusted) | under bound |
| ten queries in a row, each leaving a child on the pipe, 200 ms bound | — | 10 x bound, no build-up (< 3.5 s total) |

- **Leak check:** the sentinel value `0x00bc614e` is never in `steam.log` on any path, the timeout and kill paths included. The timeout path writes only "Play: the sign-in check did not answer in time". The text a late reader thread reads is sent to a dropped receiver and discarded.
- **stderr:** a stub's stderr line goes to `steam.log` as designed, and stdout (`REG_DWORD`) never does (`tx3_value_on_stderr_reaches_only_the_log_never_the_answer`).
- **Timing note, not a defect:** under load, starting a shell stub took about 0.55 s on this Mac. My first run used a 1 s bound with a 0.4 s answer and got "none" at 1.0 s: the answer came at the deadline and was rightly dropped. With a 2 s bound the answer is read. The app's bound is 5 s; how long a real `wine reg query` takes to start is G-1 B0/B3.
- **Leftovers:** the stubs' background `sleep` children all ended by themselves (checked with `ps`). No process was signalled by me. A reader thread outlives its query until that child closes the pipe, as the handoff says; with real Wine that child would be a long-lived helper, so one thread per such case, not per query in a loop (my 10-query run did not slow down).

## 5. Not run, and why
- A real `wine reg query` against Steam's prefix: which processes it starts and whether any keeps its output (G-1 B0/B3).
- Everything listed as not verified in r2: G-1 B0/B2/B3/B4, R-3, slices 1 and 2 seams, pad, screen reader, other OSes.
