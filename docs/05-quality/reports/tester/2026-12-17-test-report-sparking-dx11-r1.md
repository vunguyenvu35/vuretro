Role: tester

# Test report: Sparking ZERO D3D11 + DXMT experiment, r1

Branch `engineer/sparking-dx11`, head b7c0a4e (code at 10eadce, tests first at 83703a6). Merge base d4271c4; main is now e9a0f1d. Level 1. Verdict: **PASS** (the change is what the hand-off says; the experiment itself is NOT verified, see the end).

## Scope (CD-006)
`git diff --name-only main...engineer/sparking-dx11`: `crates/library/data/game_desktops.json`, `crates/library/data/game_windows.json`, `crates/library/src/adapters/wine_installer.rs`, the hand-off doc. Rust + data JSON in crate `vuretro-library`; direct dependents `vuretro-runner` and `src-tauri` (core and play do not depend on library, but were run too with the merge). Only intended files changed.

## Checks
- run: `git status --porcelain` of the worktree: empty. PASS.
- run: clean `git archive` extract of b7c0a4e: fmt ok; clippy `-p vuretro-library -p vuretro-runner --all-targets -D warnings` clean; tests library 506 passed / 13 ignored, runner 72 passed / 1 ignored; both new tests ok.
- run: merge check: `git merge-tree --write-tree main HEAD` clean (tree 3bcf9e3), no conflicts. Clean `git archive` extract of the merge tree: `cargo fmt --all --check` ok; clippy `-p vuretro-library -p vuretro-runner -p vuretro-core -p vuretro-play --all-targets -D warnings` clean; tests of the same four crates all ok (library 506 passed, runner 72, core 107, play 107 seen, 0 failed).
- run: tests fail without the code (scratch copies). Commit 83703a6 (tests only): does not compile, `cannot find function launch_line`. Head with the two data files reverted to main: `sparking_zero_is_started_with_dx11...` FAILS (args lack `-dx11`). Tests were committed first (83703a6 before 10eadce). PASS.
- run: both JSON files parse (python `-I`); game_windows 4 entries (GGST, KC, 2 Sparking), game_desktops 3 (KC, 2 Sparking); new entries appended at the end, same keys and layout as existing ones; loaded by `include_str!` and validated by the existing library tests.
- read: exe names match exactly and in case: `SparkingZERO.exe`, `SparkingZERO-Win64-Shipping.exe`; lookup is by whole file name (`game_fixes`), not prefix or wildcard, so `GGST-Win64-Shipping.exe` and other games are not affected. The existing GGST and KC tests still pass.
- read: `spec()` claim true: `args` from `own_window_args` are added only in the `zoom` branch (`launch.framed` false and program on the windows list); the framed branch and the explorer-desktop branches ignore them; `game_desktops` forces `framed=false` first, so a game set up framed (cnc-ddraw) reaches the own-window branch; the test shows no `ddraw` override and DXMT overrides present.
- read: the launch line is emitted by `start()`, called at the only two return points of `prepare_with` (once per Play); no other test matches that log text; all tests green. The line reports the renderer from `Launch` flags and the args after the program.
- read: no secrets; `why` texts say EXPERIMENTAL, not run, forwarding not verified; no `pc_games.json` recipe; no claim of a fix in data or docs (the hand-off says "Not a PASS confirmation" and lists unverified items).
- skipped: src-tauri build/clippy (its API is untouched; the hand-off also skipped it); UI tests and `npm run build` (UI untouched); full suite (not asked); `cargo fmt` on the worktree directly (done on the extracts).
- skipped by rule: running Wine, the game, setup.exe, the stakeholder's install, any UI.

## Defects
None (0 blocker, 0 major, 0 minor).

Observations, not defects (the Engineer already listed them as backlog candidates): args only work in the own-window branch; cnc-ddraw is installed beside a 64-bit title. Unstated note: the same title in the `why` is duplicated for both entries (harmless).

## Not verified
- No real launch of the game at all: not known whether the stub forwards `-dx11` to the Shipping exe, whether the paks contain SM5 shaders for D3D11, or whether DXMT can draw UE5.
- Setting the renderer to DXMT in the game's settings (UI) and `fit_to` clearing the renderer were not tried.
- Only macOS; Ubuntu/Windows CI not run (CI is off; data/log-line change is platform-neutral).
