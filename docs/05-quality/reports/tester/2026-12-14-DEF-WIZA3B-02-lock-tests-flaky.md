Role: tester

# DEF-WIZA3B-02: tests that take the staging lock twice fail now and then (under load)

| Field | Value |
|---|---|
| Item | WIZ-ARCHIVE step 3b |
| Severity | major for the merge gate (a flaky test breaks "main is green"); no product impact shown. The PM may re-rate. |
| Found | 2026-12-14, Tester |
| Owner | Engineer (test), TA if the cause is in the design |

## What happens
Two tests fail intermittently when the whole `vuretro-library` lib suite runs:
- `adapters::native_installer::tests::when_the_first_instance_is_gone_the_next_one_takes_over` (the assert `!old.exists()`, the next instance did not take the lock back after `drop(first)`).
- `archive::sweep::tests::a_second_handle_cannot_take_the_lock_while_the_first_lives` (the `take_lock` after `drop(first)`).

## Evidence
- Plain `cargo test` of the lib: 4 failures in about 12 runs, mostly on the first run after a rebuild.
- The prebuilt test binary: 0 of 62 runs without load; 3 of 30 runs with 10 `yes` CPU hogs running. Each of the 3 was one of the two tests above. Each test run alone: 0 of 150.
- Both tests passed in the runs where nothing else was busy.

## Cause (a hypothesis, NOT verified)
The lock is `flock`, tied to the open file description. Other tests of the same process start child processes (`Command::new`, in `native_installer.rs`, `storage.rs`, ...). A forked child holds a copy of the descriptor until it execs, so after `drop(first)` the lock can still be held for a moment. If so, it is a test-only race (production does not re-take the lock in the same process), but it is not proven.

## Expected
Tests that are stable. Options for the Engineer: retry the take in the test for up to a short time, or put the lock tests in a separate integration test binary. The expected values must not be loosened.
