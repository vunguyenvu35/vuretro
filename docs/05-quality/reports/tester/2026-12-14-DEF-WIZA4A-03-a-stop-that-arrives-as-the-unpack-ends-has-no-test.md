---
id: DEF-WIZA4A-03
status: draft
date: 2026-12-14
author-role: tester
sources: crates/library/src/archive/job.rs (unpack, "a stop that came as the unpack ended")
links: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step4a.md
---
Role: tester

# DEF-WIZA4A-03 — the branch "a stop that came as the unpack ended is still a stop" is covered by no test
- Severity: minor (test gap, behaviour is right)   Priority (PM): P4
- Commit: wiz-archive-step4a d5e8eae   Environment: macOS   Frequency: always
- Found in: r1, mutation check M6   Owner: Engineer   Status: new

## 1. Steps to reproduce
In a scratch clone replace, in `job::unpack`, the retire-and-delete of the cancel branch (`delete_in_background(retired)` / `remove_logged`) by nothing. Run `cargo test -p vuretro-library`.

## 2. Expected result
A test fails (a stop must leave no `.arc-*` or `.del-*` folder).

## 3. Actual result
All 394 library tests pass: the mutant survives. The pre-set-flag cancel test goes through `run_unpack`'s own cleanup, not this branch.

## 4. Failing test / test to add
Tester's scratch test (passes on the real code, fails on the mutant with `[".del-..."]` left): unpack a small zip through `RoadRashInstaller::unpack_pc_archive` with a progress closure that sets the cancel flag when `files_done >= files_total` in phase `unpacking`; expect `Err(Cancelled)` and no `.arc-*`/`.del-*` in `native/pc` after the background delete. Source of the test is quoted in the test report section 4.

## 5. Notes on cause
The branch is only reachable when the flag flips after the last entry, so it needs the closure trick above.
