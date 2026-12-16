Role: tester

---
id: TEST-INSTALL-DIAG-r1
status: final
date: 2026-12-16
author-role: tester
---

# Test report: install diagnosis (branch eng-install-diag, head ec4d751), round r1

Verdict: **PASS** (0 blocker, 0 major; 2 minor findings noted, no separate defect files). No real Wine install was run.

## Scope (CD-006)
`git diff --name-only main...eng-install-diag`: crates/core/src/paths.rs, crates/library/src/adapters/wine_installer.rs, the engineer hand-off. Rust code: crates core and library, direct dependents runner, play, src-tauri.

## Handoff / PRO-34
- `git status --porcelain` in the worktree: run, clean. Head ec4d751 as stated.
- Tested a clean `git archive HEAD` extract (not the worktree).

## Checks
- `cargo fmt --all --check`: run, ok.
- `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-runner -p vuretro-play --all-targets -- -D warnings`: run, ok.
- `cargo test -p vuretro-core -p vuretro-library -p vuretro-runner`: run, all pass (library 496 passed, 13 ignored as before; core 64+4; runner 72 passed, 1 ignored).
- New tests (5): the 3 progress-limit tests, the log-file test, the end-to-end failed-install test: run, pass.
- `src-tauri` build/tests: skipped, no API it uses changed (only a new method in core and private functions in library); it is not compiled here. `cargo test -p vuretro-play`: clippy only (it has no dependency on the changed code besides core's added method).
- UI: skipped, not touched. Design gate: not applicable (no screen).
- Real Wine / real installer / the game "DRAGON BALL Sparking ZERO": not run (instruction: no setup.exe).

## Review (read only)
- Tests are committed with the code (tests-first commit). Error text returned is unchanged; the e2e test asserts it contains no "install-". Only the 3 expected files changed; no secrets, no downloaded files.
- A log-write failure cannot mask the original error: `save_failure_log` returns `Option` (all failures `.ok()?`), `result` is returned as it was. The logs dir is created (`create_dir_all`). Size cap: each of the two Wine logs capped to 200 KB tail; progress lines and error are not capped (small).
- The watcher: the hard limit (6 h) is checked on every turn independently of progress, so it cannot hang forever; the stall limit uses a changing (files, bytes) value of drive_c, so an installer that writes does not get killed; one that writes nothing for 600 s does (the same limit as before, now only for silence). Unit tests cover keep-alive, stall, and hard limit. Non-installer commands keep fixed limits (`run_bounded` calls the watcher with a constant 0 and equal limits).
- The wineserver is still ended on a failed command, so the next start is clean.

## Findings (minor, not blocking)
1. Minor: `wine-installer.log` is opened twice with `File::create` (stdout and stderr), two independent offsets: writes can overwrite each other, so the log may be garbled when both streams write. Wine's debug output goes to stderr, so the common case is fine. Suggest `try_clone` of one handle. Back to backlog.
2. Minor/risk: `activity(drive_c)` walks the whole tree every 200 ms during an install of tens of GB with very many files; may use noticeable CPU/IO. Not measured (no real install). Suggest a longer interval (e.g. 2-5 s) if it shows up.
- Stall seen only in drive_c: an installer that unpacks outside drive_c for 600 s would still be ended (as before, not a regression).

## Not verified
- No real install: whether the log shows the real cause of the Igruha installer failure, the behaviour of `err+all` volume, the CPU cost of the walk, and the 6 h cap value are unverified.
- Windows/Ubuntu CI not run (CI is off); tests for these paths are `cfg(unix)` partly.
