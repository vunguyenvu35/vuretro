Role: tester

# Test report - install engine and debug channels, r1
Date: 2026-12-16. Branch eng/install-engine-debug, head 707075dada133f9d095447de48e5b8e56a0e3077. Handoff: docs/08-implementation/reports/engineer/2026-12-16-handoff-install-engine-debug-r1.md.

## Verdict: PASS (0 blocker, 0 major, 0 minor defects; 2 observations)

## Scope
`git diff --name-only main...HEAD`: crates/library/src/adapters/wine_installer.rs, docs/08-implementation/DEVELOPMENT.md, the handoff. Rust change in vuretro-library only; all new functions are private (fn, not pub), the public API is unchanged, so dependents (core, runner, play, src-tauri) cannot be affected at compile level.

## Checks
- `git status --porcelain` in worktree: run: clean; HEAD = 707075d as stated.
- Test of a clean `git archive HEAD` extract (PRO-34): run, all below on the extract.
- `cargo fmt --all --check`: run: ok.
- `cargo clippy -p vuretro-library -p vuretro-core -p vuretro-play -p vuretro-runner --all-targets -- -D warnings` (CXXFLAGS set): run: ok, no warnings.
- `cargo test -p vuretro-library`: run: 499 passed, 0 failed, 13 ignored; the 3 new tests (wine_debug_channels_come_from_the_variable_or_the_default, a_crash_line_in_the_wine_log_is_found, the_end_of_an_installer_window_says_when_it_crashed) pass.
- Tests committed before code (17917e6 then code): run (git log): yes.
- Only intended files / no secrets or downloads: run (diff read): yes.
- Tests of core/play/runner, src-tauri check, UI build: skipped: public API untouched, clippy of the three crates passes; no UI files changed.
- Full suite: skipped: not requested (CD-006).
- Real Wine install, setup.exe, Sikarugir: skipped/could not run: forbidden/no real installer; not verified.

## Review of risks (read of the diff)
- Unset / empty / whitespace-containing VURETRO_WINEDEBUG falls back to the default: confirmed by test; the value is passed with `.env()`, not through a shell, so an unusual value cannot break the command line (worst case Wine ignores a bad channel).
- Default engine and defaults: silent and wizard runs keep `err+all`, disc run keeps `-all`, non-installer runs in the WineEnv helper stay `-all`; game runs (`spec`) have the same logic as before, now via the shared helper. Unchanged for other games.
- Single log handle: `File::create` truncates once, `try_clone` dups the descriptor (shared offset), so stdout and stderr no longer overwrite each other; if the clone fails stderr stays unredirected (Wine's stderr would then go to the parent), a negligible edge. If create fails both go to null as before.
- 200 KB cap: `tail_of` is unchanged and is reused (LOG_TAIL_BYTES); progress text takes at most 300 chars of one line.
- Error text to callers: the failure error path was not touched; only the progress line differs ("crashed" vs "closed"); the existing test that the failure keeps its log and error passes.
- Crash detection: it only changes a progress message, it cannot mask the real error. Harmless `fixme:` lines do not match (tested). `err:seh:` and "stack overflow" are broad but only occur in real crash reports.
- Docs: DEVELOPMENT.md statement is accurate, except the wording "read when the app starts" (the code reads the variable at every run, which is a superset: setting it at launch works).

## Observations (not defects)
1. The DEVELOPMENT.md line says the variable is read at app start; in fact it is read on each run. Harmless.
2. Crash detection scans the log tail (up to 200 KB): an old unrelated `err:seh:` line early in a long log could label a normal close as a crash; the log is recreated per run, so low risk.

## Not verified
No real Wine or installer run; the effect of Sikarugir or of the debug channels on the Dragon Ball installer is unknown; only macOS tested; crash text matching only against synthetic strings.
