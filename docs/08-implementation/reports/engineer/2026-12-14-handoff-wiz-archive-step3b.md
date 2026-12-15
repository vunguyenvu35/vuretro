---
id: HO-WIZ-ARCHIVE-3B-R1
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/08-implementation/reports/engineer/2026-12-14-plan-wiz-archive-step3b.md; tech-design 3.4, 11b R1, 11c 1
links: docs/03-design/WIZ-ARCHIVE/tech-design.md
---
Role: engineer

# Handoff: WIZ-ARCHIVE step 3b, round 1   Branch: wiz-archive-step3b (worktree .claude/worktrees/eng-wizarchive-3b), 2 commits on main 3a16227. Not pushed, not merged. This is not a PASS confirmation.

## 1. What was built (per scope item)
1. **Lock**: `archive/sweep.rs` `take_lock(pc_dir)` (`File::try_lock`, `<pc>/.staging.lock`), `StagingLock` held by the adapter for the process life. A lock file left by a crash does not block (tested). Another instance: `unpack_pc_archive` returns `ArchiveIssue::Busy` (existing string "Another archive is being unpacked"), no sweep.
2. **Sweep**: `sweep(pc_dir, &StagingLock) -> Swept{removed, bytes, left}`; rules 1..6 of ADR/design; one `log::info` ("Removed 17.6 GB of half-unpacked files") only if something was removed; `log::warn` per entry left. No UI. Started by `App::start_up()` (new port method `NativeInstaller::start_up`, default no-op) from `setup` in `main.rs`, on its own thread.
3. **`.ptr`**: `Staging::attach_ptr`, written in `run_unpack_with` when `moved_staging`, before extraction; removed by `remove_now` and `delete_retired`; `retire` rewrites it to the `.del-<job>` path. Sweep rule 6 as in 11b R1.
4. **Close guard**: `src-tauri/src/closeguard.rs` (pure `request/quit_chosen/keep_chosen`, S14 strings, a test that the strings are equal to the screen-spec S14 line); `main.rs` guards `WindowEvent::CloseRequested` and `RunEvent::ExitRequested` (Cmd+Q). The strings exist in the screen spec, so nothing was invented. See deviation D1.
5. **`on_staged`**: `run_unpack_with(.., on_staged)` (`run_unpack` is the wrapper, existing callers unchanged); `job::unpack` fills the job id before the first byte, so every `unpacking` event has `job: Some(id)`. UI: `ui/` not touched; `pcarchive.js` reads the job only from the outcome (grep), so compatible.
6. **Cancel reset**: `CancelSlot` drop guard in `core/service.rs`; the lock on the slot tolerates poisoning.

## 2. Deviations and decisions to confirm (TA / Designer / PM)
- **D1 close dialog**: S14 names ConfirmDialog, and 11a puts the dialog in 5b. A backend-only guard would leave the window unclosable until 5b, so 3b asks with the system dialog (tauri-plugin-dialog, already a dependency) using the exact S14 strings (Quit / Keep working). Interim; 5b replaces it with ConfirmDialog (remove `hold_for_unpack`'s dialog then). Designer/TA to accept or tell me to ship the guard without a dialog.
- **D2 pointer to a `.del-` name**: the sweep accepts a `.ptr` target named `.arc-<job>` or `.del-<job>` (design says `.arc-<job>`), because `retire` renames the folder and the app could die during the background delete. Same marker check.
- **D3 volume not mounted**: a `.ptr` whose target is missing is removed only when the target's parent exists; if the parent is missing (external volume unmounted) the pointer is kept and logged. Design (R1) says "target gone: removed". Safer; my own test `a_pointer_whose_target_is_gone...` creates the parent for that reason.
- **D4 existing tests touched (2)**: `job.rs::progress_is_reported...` asserted `job.is_none()` for unpacking events; now `Some(job id)` (the point of 11c 1, the TA ruled the change). `staging.rs::a_staging_that_had_to_move...` asserted no `.arc-*` name in pc_dir; the `.ptr` is `.arc-<job>.ptr`, so it now allows names ending `.ptr`. No expected value of any other test changed.
- **D5 lock `Unavailable`**: if the lock file cannot be opened, no sweep and staging is not blocked (design silent). `NotTaken` (start_up never called) also blocks nothing, for tests and tools.
- **D6 sweep vs unpack**: an unpack waits (`Gate`) until the start-up sweep is done, so the sweep cannot delete a staging this process just made. The old installer flow `.iso-<id>` (`install_game`) is NOT gated: an ISO install started within the first seconds, while the sweep runs, would lose its `.iso-*`. Rare; a fix is to wait on the same gate in `install_pc_game` (not done, out of scope).
- ADR-004 "C1 note" line for `.ptr` is the TA's file; not edited.

## 3. Checks (root target dir `.claude/cargo-target/root`, src-tauri `.../tauri`, offline, PRO-32 prefix)
| Check | Result |
|---|---|
| red commit 10e8093 (tests first) | 27 library + 5 closeguard + 1 core tests failed as intended, rest compiled |
| `cargo fmt --all --check` (workspace) | run, clean |
| `cargo fmt --check` (src-tauri) | run, clean |
| `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run, clean (the minifb C compiler warning is pre-existing) |
| `cargo clippy --all-targets -- -D warnings` (src-tauri) | run, clean |
| `cargo test -p vuretro-library` | run: 434 passed, 12 ignored (pre-existing ignored) |
| `cargo test -p vuretro-core -p vuretro-runner` | run: all passed (core service tests 100, incl. panic reset and start_up) |
| `cargo test` (src-tauri) | run: 10 passed (6 closeguard) |
| `cargo check` (src-tauri) | run, ok |
| `npm test`, `npm run build` | skipped: no `ui/` file changed |

Commands: `cd .claude/worktrees/eng-wizarchive-3b` then each check with the PRO-32 prefix, e.g. `CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo test --offline -p vuretro-library --lib archive::sweep`; src-tauri: `cd src-tauri` and the `.../tauri` target dir.

## 4. Not verified
- The close dialog and the Cmd+Q path on a real window (GUI not driven; `app.exit(0)` after Quit is assumed to re-enter `ExitRequested` and pass through `confirmed`; not run). Whether Cmd+Q first sends `CloseRequested` is also unknown; both paths are guarded.
- Two real app windows at once (lock tested with two handles in one process; flock/LockFileEx semantics across processes not run). Windows and Ubuntu not run; link tests are `cfg(unix)`.
- A real crash or kill followed by a restart; a real second volume (fakes and temp dirs only); the sweep on a real 17 GB staging (timing).
- Sweep log line seen in a real log (tested only as a function).
- ADR rule "silent, no UI string": no UI string is added by the sweep; the only new visible words are the S14 strings.

## 5. Out of scope, for the PM
- `.iso-*` race with the sweep (D6). No other defects found.

## Round 2 (fix-up after TA section 11e; new commits on top of 6a13e6c, history not rewritten)
Role: engineer
- **D6 fixed**: `RoadRashInstaller::install_pc_game` and `install_pc_archive` (adapter, `native_installer.rs`) wait on the same `sweep_gate` before installing, so the start-up sweep cannot remove a live `.iso-*`. Done in the adapter (one place for the command and the core path), not in `commands/pc.rs`. Tests first (commit "Tests first: an installer run waits..." was red): gate closed, the install does not start until it opens; gate open, it proceeds at once.
- **D2 and D3 tests already exist** (`sweep.rs`: `a_pointer_may_name_the_retired_folder`, `a_pointer_whose_target_is_gone_is_removed` (parent exists), `a_pointer_into_a_volume_that_is_not_mounted_is_kept_for_when_it_is`); no change needed.
- Checks: workspace fmt run (clean); clippy -D warnings core, library, runner run (clean); tests library (436 passed, 12 ignored) and core (all passed) run; runner tests skipped (not touched; clippy run); src-tauri fmt, clippy -D warnings, test, `cargo check` run (results in the report message). `ui/` untouched: npm skipped.
- Not verified: the wait on a real app start with a real sweep; `install_pc_archive` wait has no own test (same line of code as `install_pc_game`'s, covered by reading only).

## Round 3 (fix of DEF-WIZA3B-01 and -02)
- DEF-WIZA3B-01: the two `sweep_gate.wait()` lines are now committed (a151a83) with a new test `an_archive_install_waits_for_the_start_up_sweep_too` (red without the wait in `install_pc_archive`, green with it).
- DEF-WIZA3B-02, real cause: std opens the lock file close-on-exec, so a started program never keeps the lock; but between fork and exec a child of another thread's spawn holds a copy for an instant, and a just-released lock looks taken. New test `a_process_started_beside_the_lock_does_not_make_it_look_taken` was red (3/3), then `take_lock` looks again (20 x 10 ms) before answering Contended. Product fix, not a test change.
- Run: fmt --check OK; clippy -D warnings core/library/runner and src-tauri OK; tests core 63+4, runner 100, library lib 438, src-tauri 10 OK; cargo check src-tauri OK; library lib suite 20 plain runs 0 failures, 3 runs under 12 busy loops 0 failures.
- Not run: npm, other crates, other OS. Note: the shared cargo target served a stale vuretro-core build once; touching `crates/core/src/lib.rs` fixed it (not a code issue).

## Round 4 (DEF-WIZA3B-03)
- The `take_lock` retry in `sweep.rs` was missing from 5d764fd (I staged only `docs`); it is now committed in dc3e57b. `git status --porcelain` is empty after the commit.
- Clean-extract proof of dc3e57b: `git archive dc3e57b` into a fresh scratch directory, touch of `crates/core/src/lib.rs` and `crates/library/src/lib.rs`, library lib suite run 6 times: 438 passed, 0 failed each time; `a_process_started_beside_the_lock_does_not_make_it_look_taken` passes there.
- The other checks of round 3 were run on the worktree files, which equal dc3e57b for code; not re-run on the extract (only the library lib suite was).

## Round 5: DEF-WIZA3B-04 (sh killed by SIGILL), investigation, no code change

Role: engineer

Head stays de1f677 for code (this commit adds only this section). Self-check, not a PASS confirmation.

Evidence so far (macOS arm64, machine load average 9 to 13 from other agents):
- Reproduced on head: test binary built from a clean `git archive de1f677` extract, full library lib suite, 2 failures in the runs before I stopped the loop (runs 17 and 21), same message `sh failed (signal: 4 (SIGILL))` at native_installer.rs:657.
- The cargo toolchain is `stable-x86_64-apple-darwin`, so the test binary is x86_64 and runs under Rosetta on this arm64 host; the `sh` child is the x86_64 slice of /bin/sh. This is a fact about the environment, not proven to be the cause.
- Plain spawn stress, no test process: 6 x 1500 `arch -x86_64 /bin/sh -c ...` and 6 x 1500 `arch -arm64 ...` in parallel: 0 signal deaths in 18000 spawns. So spawning an x86_64 sh under load alone does not give SIGILL.
- Test pair `the_lines_a_command` + `a_process_started_beside` (the new spawner test): 0 of 1000 failed. The new fork test alone does not trigger it with this test.
- The branch diff has no signal, set_var, set_current_dir or chmod on a system path; the new spawns are `true` in that one test.

Not verified: which commit between 3a16227 and de1f677 introduces it (binaries for all commits are built, but 60+ full runs per commit did not fit; a full run takes about 7 s and the machine is saturated); the base failure rate under the same load; any other test pairing. No cause is proven and I make no claim that it is environmental.

Next step to propose: full-suite loops of at least 100 runs on 3a16227, faa9b16 and de1f677 on a quieter machine, or an arm64 toolchain run (needs the PM, no tool installs by me).

## DEF-WIZA3B-04 bisect (2026-12-15, 30-minute box, no code change)
Machine load average about 8.6 during the runs. Binaries prebuilt per commit; plain full lib runs, same time, run in parallel.
- Base 3a16227: 0 of 60 full runs. a151a83: 5 of 60: 1 the `sh` SIGILL test, 4 `when_the_first_instance_is_gone_the_next_one_takes_over` (native_installer.rs:869). The 4 are the old lock-contention race (a child between fork and exec holds a copy of the lock descriptor); the retry fix is in dc3e57b/de1f677, so they are expected to be gone at head and are not the defect.
- Only `native_installer::tests` (15 tests): base 0/150; a151a83 2/150 and 1/150 (the 1 seen was the takeover test).
- `the_lines_a_command...` plus each one new `install_pc_game`/start_up test (7 filters, 100 runs each, a151a83): 0/700. At dc3e57b with each of the two spawning lock tests: 0/400; with `archive::sweep` + `native_installer::tests`: 0/100; `archive::` + the sh test: 0/100.
- dc3e57b full runs by thread count: `--test-threads=2` 0/25, `=16` 0/60 (the `=4` loop was still running at the box end; no result).
- Outside the code: 3000 forced-x86_64 `sh -c` spawns in 6 parallel loops: 0 died by signal.
Result: the sh SIGILL is seen only in full runs of the head family (1 of 60 here; 6 of about 260 in all, base 0 of about 360), never in any filtered subset. No pairing found; not proven environmental either (the base shows 0, so the difference is not ruled out). No code changed, so nothing new was committed except this note.
Not verified: the cause; whether the x86_64-under-Rosetta toolchain matters (not tried natively on arm64: nothing may be installed); the `=4` thread loop; PRO-34 extract run (no code change, head code stays de1f677).
Commands: `S=/private/tmp/claude-501/s/470997086627/scratchpad; cd $S/head/crates/library; zsh $S/loop.sh $S/bins/dc3e57b 60`
