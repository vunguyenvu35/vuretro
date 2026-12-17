---
id: HANDOFF-MSYNC-ENV-r1
status: draft
date: 2026-12-17
author-role: engineer
sources: crates/library/src/adapters/wine_installer.rs, domain-expert diagnosis (read-only, ~75%)
links: docs/08-implementation/reports/engineer/2026-12-16-handoff-wineserver-env-r1.md
---
Role: engineer

# Handoff - one machine environment for every Wine process of a prefix (msync), r1
- Branch: engineer/wine-env-unify (worktree .claude/worktrees/wine-env-unify), from main d4271c4. Level 1. Failing tests 06ef479 (do not compile without the helpers), code commit follows it. Head and PRO-34 result: in the final message (the head is the commit that holds this report).
- Environment: macOS (Darwin 27.2), Rust as installed. No Wine, engine, game or downloaded program was run.

## 1. Diagnosis check (line numbers of main d4271c4)
Confirmed:
- `machine_env()` (wine_installer.rs:542) returns: ROSETTA_ADVERTISE_AVX=1 when Apple silicon and translated (any engine); WINEMSYNC=1 when Apple silicon and engine == Sikarugir. Default Wine and hand-added engines: no WINEMSYNC (AVX var only if translated). Non-Apple: nothing.
- It reached only the game: `Launch::with_machine_env` (522) -> `spec()` env (644). All else was `WineEnv.extra = engines::env_for` (DYLD_FALLBACK_LIBRARY_PATH only): prepare_with env (1889), retry_base (~2991), disc installer (~3210), install_into (~4013) which feeds template wineboot (1511), `WineEnv::run*` (1756), installer window (4136), `wineserver_command` users stop_wine (1447), run_in_with kill (1790), stop_prefix_server (2665), wait_for_wine (4326).
- The game's own stop command (`spec.stop`, 657) is `wineserver -k` with the NativeSpec env, i.e. with machine_env. So install-time and play-time clients of one prefix really differed.
Found beyond the diagnosis:
- The disc-installer path (~3221) ran Wine with no engine env at all (no `.envs`), and `run_tool` (~3291) and `cancel_install` (~3645) used env_for only.
- Install picks its engine with `profile.engine` (`locate_or_fetch`), Play with `engine_for(profile.engine, renderer)`: a profile with renderer dxmt and no engine would install on the default Wine and play on Sikarugir. Not changed; I do not know the profile of the Igruha game.
Not confirmed: that a leftover server is what happened at Play (needs a real run).

## 2. Done
- `wine_env_with` / `wine_env_for` (one place): WineEnv.extra = engine env + `machine_env` for the engine. Used by prepare_with, retry_base, the disc installer, install_into, run_tool and cancel_install (cancel derives the engine id from the path under the engines folder). The disc-installer Wine call now gets the env too.
- Per engine: Sikarugir on Apple silicon: WINEMSYNC=1 (+AVX when translated); default Wine / hand-added: unchanged (nothing unless translated, where ROSETTA_ADVERTISE_AVX=1 now also reaches installers, was game-only); Intel/other: nothing.
- `end_install_server` before the spec is returned (both the ready path and fresh set-up): `wineserver -k` then `-w` with the engine's env, only this prefix (WINEPREFIX), each call bounded (15 s, then ended), skipped when the prefix has no system.reg. `stop_wine` also bounded the `-k` now (30 s as before for `-w`).
- Log lines: `Wine engine <id> (<path>), variables: WINEMSYNC=1, ...` at the start of install_into and prepare_with (inside install_into/prepare_with, not in install_game_logged: no overlap expected with engine-line; if both lines are wanted, they are separate and a merge conflict is possible only if it also edits the `WineEnv {` blocks I replaced). Also "Making sure no server of Wine is left from the setup" on each Play.

## 3. Check
```
cd .claude/worktrees/wine-env-unify
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check
cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test -p vuretro-library -p vuretro-runner
```
Results (not a PASS): fmt run, clean; clippy library+runner run, clean; tests library 507 passed 0 failed (5 new), runner 72 passed. core: not changed, only compiled as a dependency. src-tauri: skipped, no public API touched. UI: not touched. New tests: every_process_of_one_prefix_carries_the_same_wine_environment_as_the_game (template wineboot, wine reg, installer run, wineserver -k/-w, stop_prefix_server, wait_for_wine, game spec: all msync=1), the_default_engine_environment_is_unchanged, a_server_left_from_the_install_is_stopped_and_waited_for_before_play, waiting_for_a_server_is_bounded, the_install_log_names_the_engine_and_its_variables. Fake scripts record a plain variable (macOS strips DYLD_*).

## 4. Spec gaps
None found; the behaviour is in the domain-expert diagnosis, there is no spec item. Expected values of existing tests unchanged.

## 5. Not verified / risks
- No real launch: whether Sikarugir with msync on at install and play ends the error is unknown. Setting msync on for the install is a behaviour change for Sikarugir installs (installers now run with WINEMSYNC=1); if an installer fails only now, that is the first suspect.
- Ending the server at Play also ends a program still running in the same prefix (a winecfg/regedit from run_tool of the same game), and saves the registry first.
- Windows/Linux not run (Wine paths are macOS/unix only; tests are #[cfg(unix)]).
- The engine mismatch above (install vs Play engine) is left as is.

## 6. Steps for the stakeholder
1. Quit the app and open the rebuilt one. Remove nothing by hand.
2. Press Play on the game. The install/native log now starts with the `Wine engine ...` line.
3. If it still fails send logs/native.log and a run with `VURETRO_WINEDEBUG=+timestamp,+msync` (start the app from a terminal with that variable set), plus the Wine engine line.

## 7. Backlog candidates for the PM
- INST-ENGINE-1: install and Play choose the engine differently (profile.engine vs engine_for with renderer); make one function.
- INST-DIAG-12: if msync still fails, also record `ls /tmp/.wine-*` style server state in the log (not done, needs real run).
- Win/Linux: confirm ROSETTA var and msync are irrelevant there.
