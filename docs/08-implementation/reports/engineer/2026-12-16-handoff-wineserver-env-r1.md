---
id: HANDOFF-WINESERVER-ENV-r1
status: draft
date: 2026-12-16
author-role: engineer
sources: native/templates/wine-command.log, otool of wswine.bundle/bin/wineserver
links: docs/08-implementation/reports/engineer/2026-12-16-handoff-install-engine-debug-r1.md
---
Role: engineer

# Handoff - wineserver without the engine's environment, r1
- Branch: fix/wineserver-env (worktree .claude/worktrees/wineserver-env). Level 1. Head and PRO-34 result: in the final message.

## 1. Hypothesis check (read-only; nothing run)
Confirmed:
- `otool -L` of Sikarugir 10.0 `wswine.bundle/bin/wineserver`: needs `@rpath/libinotify.0.dylib`; `otool -l`: the only LC_RPATH is `@loader_path/../lib`; the library is only in `lib/external/` (libinotify.0.dylib, libinotify.dylib). So it cannot load without `DYLD_FALLBACK_LIBRARY_PATH`.
- Code: `stop_wine` (called by `make_prefix`) started `wineserver -k` / `-w` with only WINEPREFIX; `make_prefix` itself passed `env.extra` only to `wineboot`.
- `native/templates/wine-command.log` ends with "wineserver: could not save registry branch to system.reg/userdef.reg/user.reg : No such file or directory", no err: lines: consistent with the real server being killed by the wineboot run's end and the registry never saved.
- `engines::env_for` returns nothing for the app's own Wine, so Wine Staging is unaffected.
Not confirmed: that the unloaded standalone `wineserver` is the only cause (needs a real run; I did not run Wine). Also the real wineserver's stderr was not available. More sites with the same gap found: `wait_for_wine_for` (`-w` and the final `-k`), `cancel_install` (`-k`, no env at all), besides those named in the task.

## 2. Done
- Tests first (commit f9ddfea; 3 failed before the fix): `the_template_step_stops_the_server_with_the_engines_environment` (fake engine whose `wineserver` fails unless an env.extra variable is set), `a_registry_written_a_moment_late_is_waited_for`, `the_log_of_a_failed_install_has_the_output_of_the_template_step`.
- Fix (crates/library/src/adapters/wine_installer.rs): one helper `wineserver_command(wine, prefix, extra)` (WINEPREFIX + env.extra) used by `stop_wine`, `stop_prefix_server`, the error-path `-k` in `run_in_with`, `wait_for_wine_for` (`-w`, and its `-k` now via `stop_prefix_server`) and `cancel_install` (uses `engines::env_for`). The launch `stop` command (line ~658) already gets the game's env through the launcher (`spec.env`), untouched.
- Safety net: `make_prefix` waits up to 10 s (`REGISTRY_WAIT`) for `system.reg` after stopping the server before deleting the template. Instant when the file is there, so Wine Staging behaviour is the same.
- Log: `save_failure_log` now adds a section "templates/wine-command.log" (200 KB tail) from `native/templates/wine-command.log`. The template step deletes the old file of that name before it runs, so an old run is not shown.
- Wine Staging template `templates/acba428877bb26b0` not touched (nothing run).

## 3. Checks (CD-006)
- `cargo fmt --all --check`: run, OK.
- `cargo clippy -p vuretro-library -p vuretro-core -p vuretro-runner -p vuretro-play --all-targets -- -D warnings`: run, OK.
- `cargo test -p vuretro-library -p vuretro-core -p vuretro-runner -p vuretro-play`: library 502 passed, core, play, runner others passed; one failure in a single combined run: `vuretro-runner frontend::env_tests::other_threads_do_not_count_as_nested` (env-variable test in code I did not touch). It passes alone and in a rerun of runner+play (72 passed). Looks flaky when run in parallel with other crates; not fixed (out of scope), see backlog candidates.
- src-tauri check, UI tests: skipped (no API or UI touched).
- Clean `git archive` test: see final message.

## 4. Steps for the stakeholder (nothing run by me)
1. Quit vuretro fully and open the rebuilt app (after the PM merges and builds).
2. In the install wizard of "DRAGON BALL Sparking ZERO by Igruha" set Engine (Wine) = Sikarugir 10.0.
3. The first run makes the Windows template for that engine: about a minute (a stuck "Making a Windows to copy for every game" line for up to a minute is normal). Later installs reuse it.
4. Logs: on a failure, `install-<id>-<time>.log` in the app's logs folder now holds: Error, Progress, wine-command.log of the game, **templates/wine-command.log** (the template step), wine-installer.log.
Outcomes:
- Passes the template and the installer window opens: the fix worked; then see whether the Igruha installer passes the language page (still unknown; it crashed on Wine Staging 11.21 with a stack overflow).
- "Wine did not make a Windows" again: the log's templates section shows the real error (it now also waited 10 s for the registry). Send that log.
- A different error later (e.g. in the installer): the install log has its Wine output as before.

## 5. Not verified
No real Wine/Sikarugir run, no real installer. Tests use fake shell engines. The fix is only proven against the cause by the diagnosis and by the fake engine. macOS strips DYLD_* through /bin/sh, so the fake engine uses a plain variable instead of DYLD_FALLBACK_LIBRARY_PATH; `env_for` itself is unchanged and covered by its own tests.

## 6. Backlog candidates for the PM
- Flaky `vuretro-runner frontend::env_tests::other_threads_do_not_count_as_nested` in a parallel multi-crate run.
- A final-message line/progress text when the template step fails could point to the log (today the error text stays "Wine did not make a Windows").
- A test or lint that no code starts `wineserver` outside `wineserver_command`.
