Role: tester

# DEF-WIZA3B-04: `the_lines_a_command_prints_...` fails intermittently on head de1f677 (`sh` killed by SIGILL), never on the base

- Severity: major (a flaky test in the crate suite that appeared with this branch; same class as DEF-WIZA3B-02). Priority (PM): to be set.
- Commit: de1f677 (code equals dc3e57b). Environment: macOS (Darwin 27.2.0), debug build, clean `git archive` extract, machine load average about 10-13 from other agents (no synthetic load in the plain runs).
- Frequency: sometimes. Full library lib suite, plain runs: 2 of 20, 2 of 40, 1 of 60 (5 of 120); with `--skip a_process_started_beside` 1 of 80; with 10 busy-loop processes added 0 of 5. Base 3a16227 (same machine, same session, same method): 0 of 60 and 0 of 120. The test alone, 100 repeats: 0 failures.
- Found in: round 3, repeat runs of the library lib suite.
- Owner: Engineer. Status: closed 2026-12-29 as "not seen again on the merged code"; no cause claimed ([test 3b](2026-12-29-test-WIZ-ARCHIVE-3b-r1.md)).

## 1. Steps to reproduce
1. `git archive de1f677 | tar -x -C <empty dir>`; touch `crates/core/src/lib.rs` and `crates/library/src/lib.rs`; with the PRO-32 prefix build `cargo test --offline -p vuretro-library --lib --no-run`.
2. Run the produced test binary (cwd `crates/library`) in a loop of 40 to 60 runs.

## 2. Expected
Every run: 438 passed, 12 ignored (the handoff states the suite repeats clean).

## 3. Actual
About 4 percent of full runs: 437 passed, 1 failed:
`adapters::native_installer::tests::the_lines_a_command_prints_are_passed_on_and_a_failure_says_what_it_last_said` panics at native_installer.rs:657 with `called Result::unwrap() on an Err value: "sh failed (signal: 4 (SIGILL)): "`. It is always this one test; the lock tests (DEF-WIZA3B-02/03) did not fail once in about 200 head runs.

## 4. Failing test
The existing test above (not changed by the branch; `git diff 3a16227 de1f677` does not touch it or `run()`).

## 5. Notes on cause (unproven)
A freshly spawned `/bin/sh` dying with SIGILL is not something the code under test does; it looks like a fork/exec race with another thread in the same test process. The branch adds tests that fork or spawn (lock test with a started child, sweep threads), so one of them may disturb it, but the failure remained with the one obvious fork test skipped (1 of 80), so the culprit is not proven. A possible macOS-version quirk cannot be excluded either: the base never failed in 180 runs, head failed in 6 of about 200 (a difference unlikely by chance, not a proof of cause). Suggested: Engineer bisects which new test must run alongside it (for example `--test-threads` and test-name filters), or the PM judges it environmental with evidence.
