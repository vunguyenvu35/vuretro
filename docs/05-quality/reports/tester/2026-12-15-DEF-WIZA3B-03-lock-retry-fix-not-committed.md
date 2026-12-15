Role: tester

# DEF-WIZA3B-03: the take_lock retry fix is not in the committed head 5d764fd

- Item: WIZ-ARCHIVE step 3b, round 2. Severity: blocker (same class as DEF-WIZA3B-01).
- Found in: clean `git archive` of 5d764fd.
- Steps: extract 5d764fd, run `cargo test --offline -p vuretro-library --lib`.
- Expected: 438 pass (the handoff says take_lock retries 20 x 10 ms, library lib 438 OK).
- Actual: `archive::sweep::tests::a_process_started_beside_the_lock_does_not_make_it_look_taken` FAILS (sweep.rs:390, "a released lock looked taken"); 437 passed, 1 failed. `grep LOCK_RETRIES` finds nothing in the extract.
- Cause: the retry loop (`LOCK_RETRIES`, `LOCK_RETRY_WAIT`) exists only as an uncommitted change to `crates/library/src/archive/sweep.rs` in the worktree eng-wizarchive-3b (`git status`: ` M`, 17 insertions, 4 deletions). The commit message of 5d764fd claims the fix.
- Fix needed: Engineer commits sweep.rs. With the worktree file copied over the head extract, the lib suite is 438/438.
