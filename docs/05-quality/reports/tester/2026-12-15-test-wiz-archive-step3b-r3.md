Role: tester

# Test report, WIZ-ARCHIVE step 3b, round 3 (head de1f677)

Verdict: **FAIL** (1 major: DEF-WIZA3B-04, a new intermittent failure of an existing test). Date 2026-12-15. Branch wiz-archive-step3b, tested on a fresh `git archive de1f677` extract in my own scratch directory.

Both earlier blockers are fixed and everything specific to step 3b is green. The FAIL is only the flaky `sh` test below. This is the third FAIL of the item; it is already at level 2 (second FAIL in r2), so the PM decides how to proceed.

## Start (PRO-34)
- `git status --porcelain` in the worktree eng-wizarchive-3b: empty (clean). Head is de1f677, as in the handoff. `git diff dc3e57b de1f677`: only 5 lines of the handoff report, so code equals dc3e57b.
- Scope (CD-006): `git diff --name-only 3a16227..de1f677` is core (ports, service, tests/service), library (native_installer, archive/job, mod, staging, sweep), src-tauri (closeguard, main), two engineer docs. No `ui/` file (0), so no npm.

## Checks (PRO-32 prefix, --offline, lib.rs of core and library touched before the first build)
| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | run: OK |
| clippy -D warnings core, library, runner, all targets | run: OK (only the old minifb C warning) |
| clippy -D warnings src-tauri, all targets | run: OK |
| tests core | run: 63 + 4 + 100 passed |
| tests runner | run: 72 passed, 1 ignored |
| tests library lib (first run) | run: 438 passed, 12 ignored |
| tests src-tauri | run: 10 passed |
| `cargo check` src-tauri | run: OK |
| library lib suite, 20 plain runs | run: 18 passed, **2 failed** (DEF-04) |
| library lib suite, further plain runs (40 then 60) | run: 2 of 40 and 1 of 60 failed, same test |
| library lib suite, 5 runs under load (10 busy-loop processes I started and then stopped by pid, on top of the machine's own load of 10-17) | run: 5 of 5 passed |
| library lib suite, `--skip a_process_started_beside`, 80 runs | run: 1 of 80 failed, same test |
| baseline 3a16227 (own build and target), 60 plus 120 runs | run: 0 of 180 failed |
| npm test / build | skipped: no `ui/` file changed |

Load during plain runs: load average 8 to 13 (other agents), higher (58 to 100) at the start of the session while building. The plain runs were therefore not on an idle machine; the base was run on the same machine in the same session.

Environment note: the shared cargo target again served a stale build (compile errors on a core without `start_up`, as in r2) after another tree had been built there; touching the two lib.rs files and rebuilding fixed it. I copied the final test binary into the scratchpad and ran the repeats from the copy, so they could not be mixed up.

## DEF-WIZA3B-04 (major)
Every failure in about 200 head runs was one test, `the_lines_a_command_prints_are_passed_on_and_a_failure_says_what_it_last_said` (`sh` killed by SIGILL). It is an old test the branch does not touch. Base: 0 of 180; head: 6 of about 200 (5 of 120 plain full runs, 1 of 80 with the one fork test skipped; 0 of 5 loaded; the test alone 0 of 100). Cause not proven (see the defect file). The lock tests never failed in about 200 head runs, so DEF-WIZA3B-02 and 03 are fixed. File: docs/05-quality/reports/tester/2026-12-15-DEF-WIZA3B-04-sh-sigill-flaky-test.md.

## Fix confirmations and mutations (on a copy, own target, each reverted and the copy diffed against the extract)
| Check | Result |
|---|---|
| Committed head holds `sweep_gate.wait()` in `install_pc_game` (native_installer.rs 316) and the archive install (line 436) (also 202 and 387, other paths) | run: present |
| Committed head holds the `take_lock` retry (`LOCK_RETRIES = 20`, 10 ms sleep) in sweep.rs | run: present |
| Mutation: remove the archive-install wait (line 436) | run: `an_archive_install_waits_for_the_start_up_sweep_too` FAILS (14 passed, 1 failed); restored: passes |
| Mutation: `LOCK_RETRIES = 0` | run: `a_process_started_beside_the_lock_does_not_make_it_look_taken` fails 8 of 10; also `a_second_handle_cannot_take_the_lock...` failed once in 3; restored: 0 of 10 |

## Merge with current main
Main head 0645784 (contains the UI-PCART merge 2dcebd3). Scratch clone, `git merge wiz-archive-step3b` (de1f677): merges cleanly, no conflicts (12 files). `cargo check` src-tauri on the result: OK; `cargo test` src-tauri on the result: 11 passed (one more test than on the branch alone, from main). The library lib suite on the merge result was not run (skipped: time, and the plain-run evidence above is on the branch; the merge touched no library file that the branch also changed).

## Re-read against the round-1 checklist (code and tests read, tests pass at head; nothing regressed)
- Lock: two handles, stale file not a lock (r1 two-process case on a synthetic dir; not re-run, code unchanged apart from the retry): read, tests pass.
- Sweep rules 1-6 and decoys: `kind_of` strict names (16 lower-case hex), symlink and non-dir guards, `.del-`/`.iso-` removal, `.ptr` follow rules: tests in `archive::sweep` all pass (25).
- `.ptr` written and removed (staging tests), `on_staged` called once before the first byte (staging tests), progress events carry the job (job.rs test): pass.
- Close guard strings: `TITLE "Quit while unpacking?"`, `KEEP_LABEL "Keep working"`, `QUIT_LABEL "Quit"` in closeguard.rs; the test that compares them to S14 passes (10 src-tauri tests).
- CancelSlot drop guard (service.rs): present; core test passes.
- D1-D6: unchanged; D6 now covered for both `install_pc_game` and the archive install (mutation above). Still open from r1 as remarks, not defects: `Gate` is a boolean (one holder today); the unpack waits silently for the whole sweep.

## Not verified
Real window close dialog and Cmd+Q; two real app processes (the r1 two-process lock case was not repeated); the 17 GB sweep timing; Windows and Ubuntu; the fork/exec cause of DEF-04; the library lib suite on the merge result; the synthetic-load runs were only 5.

## Result
FAIL, 1 major (DEF-WIZA3B-04), 0 blocker. If the PM judges the SIGILL flake environmental or accepts it, nothing else blocks; otherwise the Engineer has to find which new test makes it appear. Nothing was committed by me.
