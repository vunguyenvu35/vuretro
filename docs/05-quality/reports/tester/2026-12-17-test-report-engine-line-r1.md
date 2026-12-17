Role: tester

# Test report: engine-line (which Wine engine an install uses), r1

Head tested: 6e4d310 (branch `engineer/engine-line`), clean `git archive` extract; worktree `git status --porcelain` empty. Also the merge result with current main (d4271c4): `git merge-tree --write-tree main HEAD` = clean, tree c1a6985, extracted by `git archive` into a scratch dir (no merge in any worktree).

## Scope (CD-006)
`git diff --name-only main...engineer/engine-line`: `crates/library/src/adapters/engines.rs`, `crates/library/src/adapters/wine_installer.rs`, the Engineer's handoff. Rust code in library -> fmt, clippy, tests of library and its dependents (core, runner, play). UI, src-tauri API untouched.

## Checks
- run: `git status --porcelain` of worktree: clean.
- run: merge check main + head: clean.
- run: read the diff: only the 2 intended source files + handoff; additive (a `describe` fn and one `log(...)` call before `locate_or_fetch`); no secrets (grep); the `?` on `locate_or_fetch` is unchanged, so the error text reaches the caller as before (the new test asserts the error still names `not-here`).
- run (merge result): `cargo fmt --all --check`: ok.
- run (merge result): `cargo clippy -p vuretro-library -p vuretro-core -p vuretro-runner -p vuretro-play --all-targets -- -D warnings`: ok.
- run (merge result): `cargo test` of the same four crates: all ok; library 504 passed, 13 ignored, 0 failed (includes both new tests); core 64+4+107 passed; runner and play ok.
- run (head extract): `cargo test -p vuretro-library engine`: 19 passed, 1 ignored (real fetch, network, by design); both new tests ok.
- run: tests first: f55f8f1 holds only the tests plus a stub `describe` returning ""; both new tests FAIL there (left "" vs the expected line; second test panics at the first-line assertion). 6e4d310 makes them pass. Order and red/green confirmed. (First attempt on f55f8f1 gave a false green from a stale incremental build because of file mtimes; touched the files and re-ran, then red.)
- run (by reading + tests): the line is emitted once, at one call site (`install_game_logged`, after the name check, before `locate_or_fetch`), so it is also said when the engine is missing (test 2 uses a missing engine `not-here`, and `said[0]` is the line). No test matches on the first progress line: grep of `[0]` in the installer tests found none on progress; the whole library and core suites pass.
- run: new-line text matches the handoff for None/"default" (default), Sikarugir (`Wine 10.0 (Sikarugir, the engine of Porting Kit)`), other id (`Wine engine: <id>`); asserted in test 1.
- skipped: UI tests, `npm run build` (UI not touched); src-tauri check (API not touched).
- skipped: running Wine, setup.exe, a real install (instructed not to; not possible here).

## Defects
None. Observation, not a defect (the Engineer already raised it): install uses `profile.engine` directly while launch uses `engine_for(engine, renderer)`; a DXMT profile with no engine installs on the default Wine. Out of scope; PM/TA to decide if it is backlog.

## Not verified
No real install and no real wizard: the line as the person sees it in the wizard progress and in `logs/install-*.log` "== Progress ==" was verified only by unit tests; whether the dropdown actually sends Sikarugir remains for the stakeholder's next install. Only macOS; no CI (off). The full suite was not run (not asked).

## Verdict: PASS (0 blocker, 0 major, 0 minor defects; no case left unrun except those listed as skipped with reasons)
