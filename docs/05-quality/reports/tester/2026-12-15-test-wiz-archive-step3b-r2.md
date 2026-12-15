Role: tester

# Test report, WIZ-ARCHIVE step 3b, round 2 (head 5d764fd)

Verdict: **FAIL** (1 blocker: DEF-WIZA3B-03). Date 2026-12-15. Tested a clean `git archive` of 5d764fd in the scratchpad, not the worktree or main.

## Scope (CD-006)
`git diff --name-only 3a16227..5d764fd`: core (ports, service, tests/service), library (native_installer, archive/job, mod, staging, sweep), src-tauri (closeguard, main), two handoff/plan docs. No `ui/` file, so no npm (confirmed, 0 ui files). Crates: core, library, runner (dependent), src-tauri.

## Round-1 defects
- DEF-WIZA3B-01 (D6 fix uncommitted): **fixed**. Both `sweep_gate.wait()` lines (native_installer.rs 316 `install_pc_game`, 436 archive install) are in the committed head. Mutation: deleting the line-436 wait makes `an_archive_install_waits_for_the_start_up_sweep_too` FAIL; with it the test passes (and its sibling passes).
- DEF-WIZA3B-02 (flaky lock tests): **not fixed in the commit**, see DEF-WIZA3B-03 (new): the retry fix is only an uncommitted worktree change.

## DEF-02 judgement (on the uncommitted worktree sweep.rs, copied over the head extract)
- Cause (a fork child briefly holds a copy of the descriptor, so a just-released flock looks taken): plausible, consistent with the Engineer's red test, which is red on the committed head and green with the retry. I could not prove the fork/exec mechanism independently.
- Retry soundness: a truly contended lock still returns Contended after 20 x 10 ms (about 200 ms); `a_second_handle_cannot_take_the_lock_while_the_first_lives` passes. `take_lock` is called only from `start_up` (once, from main.rs:166), so the extra delay hits only the second-instance Busy path, once at start, while the staging-state mutex is held. No test assumes an instant Contended. A short sleep under a mutex at start-up is acceptable.

## Checks
| Check | Result |
|---|---|
| `cargo fmt --all -- --check` (PRO-32 prefix, --offline) | run: OK |
| clippy -D warnings core, library, runner, all targets | run: OK |
| clippy -D warnings src-tauri | run: OK |
| tests core | run: 63 + 4 passed |
| tests runner | run: 100 passed |
| tests src-tauri | run: 10 passed |
| `cargo check` src-tauri | run: OK |
| tests library lib, committed head | run: **FAIL**, 437 passed, 1 failed (the lock test above) |
| library lib, head + worktree sweep.rs | run: 438 passed |
| lib suite 20 plain runs + 5 under load | run only in part: lock tests filtered (`archive::sweep`) 20/20 OK; full lib suite 1 + 3 runs OK, all with the uncommitted fix, under system load average about 110-130 from other work (a natural load run; no synthetic loops). The full 20 plain + 5 loaded runs were not done: the machine was too loaded to finish them in reasonable time. Committed head was not repeated, it fails deterministically once |
| scratch merge of main (80401de) with the branch | run: merges cleanly, no conflicts; `cargo check` src-tauri on the result OK |
| npm | skipped: no ui/ file changed |

Environment note: the shared cargo target served a stale or mixed build when two source trees were built in turn (the compile errors on a stale vuretro-core, and two test binaries came out identical); touching `crates/core/src/lib.rs` and `crates/library/src/lib.rs` fixed it. Results above are from rebuilds after that.

## Not verified
Real window close dialog; two real app processes; the 17 GB sweep timing; Windows and Ubuntu; full 20 + 5 repeat runs; the fork/exec mechanism itself.

## Defects
- DEF-WIZA3B-03 (blocker): retry fix not committed (docs/05-quality/reports/tester/2026-12-15-DEF-WIZA3B-03-lock-retry-fix-not-committed.md).

This is the second FAIL: escalate to level 2 through the PM (process rule). Round 3 needs only the commit of sweep.rs plus a re-run of the library lib suite.
