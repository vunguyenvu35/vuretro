---
id: TR-WIZ-ARCHIVE-3B-R1
status: final
date: 2026-12-14
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-14-{handoff,plan}-wiz-archive-step3b.md; ADR-004; tech-design 3.4, 11a, 11b R1, 11c, 11e; spec REQ-WIZA-43, 44; screen-spec S14
links: DEF-WIZA3B-01, DEF-WIZA3B-02
---
Role: tester

# Test report: WIZ-ARCHIVE step 3b (lock, start-up sweep, `.ptr`, close guard, `on_staged`, cancel reset), round r1

**Verdict: FAIL on head 9ae303e.** Two major defects: DEF-WIZA3B-01 (the D6 fix is not committed; the new test fails at the head) and DEF-WIZA3B-02 (two lock tests fail intermittently). The design itself held up under every extra case and mutation I tried. Expect a PASS once both are fixed and re-tested.

## What was tested
- Branch `wiz-archive-step3b`. First 6a13e6c (as asked), then the final head 9ae303e (coordinator's second message). Each was extracted with `git archive` into the scratchpad (the Engineer's worktree was moving under me; I did not touch the branch, main or the worktree).
- Scratch merge onto main: not needed. `git diff --name-only 3a16227..main` is only `docs/04-wbs/backlog.md` and `docs/06-governance/decisions/CD-018.md`; no code differs, so the branch code equals the merged code. (The UI-LAUNCHCARD merge named in the task is not in main's log.)
- `git diff --name-only 3a16227..HEAD`: Rust only (core, library, src-tauri) plus the two engineer docs. No `ui/` file.
- Cargo: PRO-32 prefix on every command.

## Checks (head 9ae303e, clean extract)
| Check | Result |
|---|---|
| `cargo fmt --all --check` (workspace) | run: clean |
| `cargo fmt --check` (src-tauri) | run: clean |
| `cargo clippy -p core -p library -p runner --all-targets -D warnings` | run: clean (only the old minifb C warning) |
| `cargo clippy --all-targets -D warnings` (src-tauri) | run: clean |
| `cargo test -p vuretro-core` | run: 63 + 4 + 100 passed |
| `cargo test -p vuretro-runner` | run: 72 passed, 1 ignored |
| `cargo test -p vuretro-library` | run: **FAIL**, 435 passed, 1 failed: `an_install_waits_for_the_start_up_sweep_and_goes_on_when_it_is_over` ("it did not wait"); 8 of 8 runs (DEF-01) |
| `cargo test` (src-tauri) | run: 10 passed (6 closeguard) |
| `cargo check` (src-tauri) | run: ok |
| `npm test`, `npm run build` | skipped: no `ui/` file changed |
| Same checks on 6a13e6c | run: fmt, clippy, core, runner, src-tauri as above; library 434 passed, 12 ignored in the Engineer's own run; in mine one intermittent lock test failed (DEF-02) |
| The 4 uncommitted lines in the Engineer's worktree, applied to a copy of 9ae303e (not the head, supplementary) | run: library 436 passed in 3 of 4 full runs; the 4th failed on a lock test (DEF-02) |

## D6, confirmed from the code, and the fix
- Before the fix (6a13e6c): `sweep` removes any child named `.iso-<anything>` without a marker (`Kind::Iso => remove`). `install_game_with` (wine_installer.rs) makes `<pc>/.iso-<id>` for a disc image and unpacks into it for minutes. `install_pc_game` and `install_pc_archive` did not wait on `sweep_gate`. So a sweep running at start-up could delete the `.iso-*` of an install that started in the same seconds. Confirmed.
- Committed fix: none (DEF-01). Uncommitted fix (4 lines in the worktree): `self.sweep_gate.wait()` as the first statement of `install_pc_game` and of `install_pc_archive` (`native_installer.rs`).
- With the 4 lines on a copy: the Engineer's test `an_install_waits_...` passes; `an_install_with_the_gate_open_goes_on_at_once` passes. My mutation (remove the wait in `install_pc_game`): the Engineer's test FAILS and my scratch test FAILS (as expected). My scratch test (closed gate, `.iso-x` with a file present, an install attempt on a thread, 300 ms later assert the install has not returned, then open the gate and join): passes with the wait, fails without it.
- `install_pc_archive`'s wait has no test of its own (confirmed: only `install_pc_game` is called by the tests). Covered by reading only. Not mutated.
- Remark: `Gate` holds a boolean, not a counter. With two `hold()`s alive, the first drop opens the gate (my first scratch attempt hit this). Today there is exactly one holder (`start_up`), so it is harmless; a second holder would need a counter.

## Own cases (synthetic temp dirs only; the real app data and Downloads were not touched)
| Case | Result |
|---|---|
| Lock, two handles in one process | run (Engineer test + read): second gets Contended, after drop it is Held |
| Lock, two processes | run (scratch): a Python process held `flock` on a synthetic `.staging.lock`; the Rust `take_lock` returned Contended. After `kill -9` of that process (lock file left on disk) `take_lock` returned Held. Stale file does not block. |
| Second instance gets Busy and does not sweep | run (Engineer test `a_second_app_instance_...`, passes; fails when the lock is made always-Held) |
| Sweep rule 1: only direct children, symlink named `.arc-x`, file named `.arc-x` left and logged; link inside a staging unlinked, target survives | run (existing tests pass; read the code) |
| Rule 2: valid marker removed; empty `.arc-*` removed; invalid, foreign (other job), v != 1 marker left and named | run (tests + mutations) |
| Rule 3: `.del-*` and `.iso-*` removed | run (test passes) |
| Rule 6: `.ptr` to a valid staging removes the folder and then the ptr; target gone (parent exists) removes the ptr; target outside or with another name or marker of another job left; `.ptr` that is a link or names a link left; unmounted volume kept | run (tests pass; read the code) |
| Decoys `.arcade`, `arc-games`, `mygame`, `.hidden`, `.arc-` with 15, 17 hex, uppercase, non-hex; `native/pc/<game>/` | run (`names_that_are_not_the_strict_pattern_are_never_touched` and `start_up_removes_...keeps_the_games` pass; the strict name test is in `kind_of`: 16 lower-case hex only) |
| The sweep never deletes the current process's own staging | run (`an_unpack_waits_while_the_sweep_holds_the_gate`; gate opens when the sweep thread panics) |
| `.ptr` written before extraction when moved_staging, removed at job end (success, failure, cancel), rewritten by retire to `.del-<job>` | run (staging tests pass) |
| `on_staged`: every `unpacking` event carries Some(job) | run (job.rs test passes; read the diff) |
| Cancel flag reset after a panic (drop guard) | run (core test passes; mutation caught) |
| Close guard: pure decision (Allow, Ask once, Hold, keep asks again, quit allows) | run (5 tests pass) |
| Close guard strings equal to S14 | run: the test reads `screen-spec.md` and checks `title "Quit while unpacking?"`, the message, `cancel label "Keep working"`, `confirm label "Quit"` appear in the S14 line, and the constants are those four strings. I also compared by eye: equal. Note: the test pins the doc file path with `include_str!`; moving that doc breaks the build. |

## Mutations (on a copy, each reverted)
| Mutation | Caught by |
|---|---|
| lock removed (WouldBlock gives Held) | `a_second_handle_cannot_take_the_lock...`, `a_second_app_instance_does_not_sweep_and_does_not_stage`: caught |
| marker check removed in rule 2 | `an_arc_folder_that_does_not_validate_is_left_and_named`: caught |
| sweep accepts invalid markers (v and job not checked) | that test and `a_pointer_that_does_not_validate_...`: caught |
| sweep leaves the `.ptr` after removing the folder | `a_pointer_to_a_valid_staging...`, `a_pointer_may_name_the_retired_folder`: caught |
| `remove_now` does not remove the `.ptr` | two staging tests: caught |
| `.ptr` not written | `a_staging_beside_another_volume_gets_a_pointer...`: caught |
| CancelSlot drop guard removed | `a_panicking_unpack_gives_the_job_back...`: caught |
| wait removed in `install_pc_game` | the two tests above: caught (only against the uncommitted lines) |
| symlink guard removed in the sweep | NOT caught, and not a gap: the next check (`is_ptr != is_file || !is_dir`) also leaves a link; the guard is redundant defence |
| wait removed in `install_pc_archive` | not tried (no test of its own) |

## The two edits to existing tests (D4), read in the diff
- `job.rs::progress_is_reported...`: `all(job.is_none())` became `all(job == Some(staging.job()))`. Legitimate: TA 11c point 1 asks for exactly this; the new value is the stricter true one.
- `staging.rs::a_staging_that_had_to_move...`: "no `.arc-*` in pc_dir" became "every `.arc-*` name there ends in `.ptr`". Legitimate: 11b R1 puts `.arc-<job>.ptr` there. Slightly weaker as a statement (a name ending in `.ptr` is allowed), but the folder itself is still excluded.
- `crates/core/tests/service.rs`: 37 lines added, none removed. No other existing test changed.

## Deviations D1..D6 (listed for the owner; I decide nothing)
| # | What | Owner | Status |
|---|---|---|---|
| D1 | Interim system dialog (tauri-plugin-dialog) with the S14 strings until 5b ConfirmDialog | Designer / TA | TA ruled: accepted (per the coordinator). Designer to be told 5b removes it. |
| D2 | `.ptr` may point at `.del-<job>` as well as `.arc-<job>` (retire renames) | TA | Accepted by the TA. Tested. |
| D3 | `.ptr` with a missing target is removed only if the target's parent exists | TA | Accepted by the TA. Tested (mounted and unmounted). |
| D4 | Two existing tests edited | TA / Tester | Read and judged legitimate (above). |
| D5 | Lock Unavailable or NotTaken: no sweep, staging not blocked | TA | Accepted by the TA. Not run beyond reading and `without_start_up_an_unpack_still_works`. |
| D6 | `.iso-*` racing the sweep | TA / PM | Real (confirmed above). TA 11e ruled it a defect; fix is in the worktree but NOT committed (DEF-01). |

Other observations, not defects: (a) the unpack waits silently for the whole start-up sweep, so a sweep of a 17 GB leftover (minutes) delays the first unpack with no UI feedback; PM/Designer to judge, not measured. (b) `archive_job_running` covers the unpack job only, not an installer run; the close guard does not ask during a Windows installer. That matches the spec text (unpack) and I did not test beyond that.

## NOT run / not verified
- The close dialog on a real window and Cmd+Q (and whether Cmd+Q sends CloseRequested first, and whether `exit(0)` re-enters ExitRequested): NOT RUN, GUI not driven.
- Two real app windows at once; a real kill and restart on the real data folder; a real 17 GB sweep and its timing; the sweep log line in a real log: NOT RUN.
- Windows and Ubuntu: NOT RUN (link tests are `cfg(unix)`).
- A real second volume: fakes and temp dirs only.
- DEF-02's cause (fd inherited by a forked child) is a hypothesis.
- `install_pc_archive` wait: no test.
- No UI string was added besides S14; `ui/` untouched, so the Design gate has no screenshot case (no screen).
- The head was not tested with the 4 uncommitted lines committed: that is the next round.

## Round
r1, FAIL. Scratch files (all in the scratchpad, none in the repo): the extracts `src`, `srcB`, the Python lock holder.
