Role: tester

# DEF-WIZA3B-01: the D6 fix is not in commit 9ae303e (the red test still fails at the named head)

| Field | Value |
|---|---|
| Item | WIZ-ARCHIVE step 3b, round 2 |
| Severity | major (the head the Tester was told to test fails its own new test) |
| Found | 2026-12-14, Tester, on a clean `git archive 9ae303e` in the scratchpad |
| Owner | Engineer |

## What happens
`git show 9ae303e --stat` lists only the handoff document. The code lines that make `install_pc_game` and `install_pc_archive` wait on `sweep_gate` are NOT in any commit: they are 4 uncommitted added lines in the worktree `.claude/worktrees/eng-wizarchive-3b` (`git diff HEAD`, file `crates/library/src/adapters/native_installer.rs`). The handoff round 2 says "D6 fixed".

## Steps to reproduce
1. `git archive 9ae303e | tar -x -C <empty dir>`, then with the PRO-32 prefix: `cargo test --offline -p vuretro-library --lib adapters::native_installer`.
2. Result: `an_install_waits_for_the_start_up_sweep_and_goes_on_when_it_is_over` FAILED ("it did not wait", native_installer.rs:907). Repeated 8 times: 8 failures, deterministic.

## Expected
The test is green at the head. With the 4 uncommitted lines applied to a copy, it is green (and goes red again when the wait is removed: mutation checked).

## Fix suggestion (Engineer)
Commit the 4 lines to the branch as a new commit (do not rewrite 9ae303e), and tell the Tester the new head.
