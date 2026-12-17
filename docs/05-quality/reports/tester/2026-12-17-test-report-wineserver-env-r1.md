---
id: TEST-WINESERVER-ENV-r1
status: final
date: 2026-12-17
author-role: tester
sources: handoff 2026-12-16-handoff-wineserver-env-r1.md, git diff main...fix/wineserver-env
links: docs/08-implementation/reports/engineer/2026-12-16-handoff-wineserver-env-r1.md
---
Role: tester

# Test report - wineserver with the engine's environment, r1
Verdict: **PASS** (0 defects). Level 1. Branch fix/wineserver-env, head 2d7fe0e8fcfa5346189a1e93d9a7c83b6bfd9ee3 (matches the handoff). The previous cut-off Tester run was ignored; everything below was run from scratch.

## Scope (CD-006)
`git diff --name-only main...fix/wineserver-env`: `crates/library/src/adapters/wine_installer.rs` and the handoff doc. Rust, crate `library`; direct dependents core, runner, play. src-tauri/UI not touched.

## Checks
- `git status --porcelain` of the worktree: run, clean. Tested a clean `git archive` extract of HEAD (PRO-34), CXXFLAGS note applied.
- `cargo fmt --all --check`: run, OK.
- `cargo clippy -p vuretro-library -p vuretro-core -p vuretro-runner -p vuretro-play --all-targets -- -D warnings`: run, OK.
- `cargo test` of the same four crates: run, all green (core 64+4+107, library 502 passed/13 ignored, runner/play 107 and 72 passed). The 3 new tests pass.
- New tests against the tests-only commit f9ddfea (pre-fix source, scratch extract): run, all 3 FAIL (`the_template_step_stops_the_server_with_the_engines_environment`, `a_registry_written_a_moment_late_is_waited_for`, `the_log_of_a_failed_install_has_the_output_of_the_template_step`). Tests committed before code, and fail without the fix.
- Flaky `runner frontend::env_tests::other_threads_do_not_count_as_nested`: run 5x alone-in-crate (`cargo test -p vuretro-runner`) on this head and 5x on main: 10/10 passed, 0 failures; it also passed in the combined run. Not reproduced, so flaky versus caused cannot be proved either way. By reading: the diff touches only the library crate, which runner does not depend on for that test (an env-variable test of code in runner), so the change is not a plausible cause. Verdict: pre-existing/flaky-in-principle (env-var test in parallel), not caused by this change; the Engineer's backlog candidate stands.
- src-tauri check, UI build/tests: skipped, no API or UI touched.
- Real Sikarugir/Wine run: skipped, forbidden by the task and not possible here.

## Review
- Only intended files changed (source file + handoff); no secrets (grep of the diff), no downloaded files. Wine Staging template `templates/acba428877bb26b0` not touched (nothing run); Wine Staging has empty `env_for`, and the helper adds nothing then. `make_prefix` returns at once when system.reg exists, so its behaviour is unchanged.
- Every wineserver start: grep shows `Command::new` of a wineserver only inside `wineserver_command`. Remaining `join("wineserver")` hits: the launch `stop` command (line ~658; builds an argv that gets the game's env via the launcher, per handoff, and its test asserts it) and test fakes. Not verified by running: that line-658 path really carries the env (read only).
- Env: `envs(extra)` then `.env("WINEPREFIX", prefix)`; set once per command, no duplication; WINEPREFIX of the prefix wins over any in `extra`.
- 10 s wait: `wait_for_file` is bounded (100 ms polls, `Instant` check), returns at once if present, only runs after the server was stopped and wineboot did not return an error; a real failure is still reported with the same text, 10 s later. It cannot hang. Cost: a genuine failure takes 10 s longer (acceptable).
- Stale log delete: `template.with_file_name("wine-command.log")` is `native/templates/wine-command.log`, the same file `run` writes (`prefix.with_file_name`) and `save_failure_log` reads; template is a hashed folder name, so only that one file is removed.
- Log cap: `tail_of` caps at LOG_TAIL_BYTES = 200 000 bytes; reads lossy UTF-8; missing file gives empty text.
- Error text to callers unchanged ("Wine did not make a Windows", the `run` error).
- `cancel_install` now uses `engines::env_for` (before: no env); `wait_for_wine_for` final `-k` goes through `stop_prefix_server`, which adds null stdio (no behaviour change besides silence).

## Observations (not defects)
- `templates/wine-command.log` is shared by all engines' template steps: the install log shows the most recent template step, possibly another engine's. It is only cleared when a template step runs. Low value to fix.
- `a_registry_written_a_moment_late...` fails on the old source for two reasons (no env and no wait); it still proves the wait after the env fix is in, since the registry lands 1 s after `-w`.
- No test or lint prevents a future `wineserver` start outside the helper (Engineer's candidate).

## Not verified
No real Sikarugir or Wine run, no real installer: it is **unknown whether this fixes the "Wine did not make a Windows" install**. The cause is established by the Engineer's otool/log diagnosis and by fake shell engines only (macOS strips DYLD_* through /bin/sh, so the fake uses a plain variable). The stakeholder's own run of the steps in handoff section 4 is the real proof. Flaky test cause not proven (not reproduced).
