---
id: TEST-STEAM-1-S2-r5
status: draft
date: 2026-12-23
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam2, branch feature/STEAM-1-slice2-library, head 38e4dd0 (on top of 649aa9c: 8348a54 red tests, 1f62722 code, 38e4dd0 handoff section 11), tested as a clean git archive extract;
  docs/03-design/STEAM-1/tech-design.md (section 9 timing ruling, 4.2 D5/D5b); TA re-check S5, S6;
  round 4: 2026-12-22-test-steam1-slice2-r4.md
links: STEAM-1; CD-031; DEF-STEAM2-02
---
Role: tester

# Test report — STEAM-1 slice 2, Tester round r5 (delta 649aa9c..38e4dd0)
- Build tested (commit): 38e4dd0, a clean `git archive` extract. PRO-34: the worktree is clean and HEAD = 38e4dd0 as stated (re-checked at the end).
- Date: 2026-12-23.
- Environment: macOS 26, Apple Silicon, one Mac. My own cargo target folders are in the scratchpad (CD-031). The clean extract's sources were touched before the build. The mutants built into a separate target folder. `CXXFLAGS=-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1`.

## 1. Verdict: PASS
0 blocker, 0 major, 1 trivial (DEF-STEAM2-02, a test gap; the behaviour is right).
- The delta touches only the agreed items: S5 in `guard.rs`, S6 in `steam/tests.rs`, the timing budget in `library.rs`, and the handoff.
- The forbidden lists and expected results of the two source scans are unchanged.
- The new S5 and S6(a) tests fail on the old code. S6(b) recursion works, shown with a planted file, but its dedicated test does not pin it (DEF-STEAM2-02).
- All scoped checks are green.
- The timing test passes by exact name in debug (60 ms budget) and release (20 ms budget).

My r4 condition is resolved by the TA's ruling: the 20 ms budget is the release build's (tech design 9).

## 2. Figures: run / passed / failed / skipped, by group
Scope: `git diff --name-only 649aa9c...38e4dd0` gives exactly four files: `crates/library/src/adapters/steam/{guard.rs,library.rs,tests.rs}` and the handoff. Checks for a library change plus its dependents: runner and src-tauri depend on `vuretro-library`; play is included as the brief asks.
- `cargo fmt --all --check` and the src-tauri fmt check: run, clean.
- `cargo clippy -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings`: run, clean.
- `cargo test -p vuretro-library -p vuretro-play -p vuretro-runner`: run, all pass.
  - library: 580 (14 ignored, as before)
  - play: 107
  - runner: 72 (1 ignored)
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: run, clean.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run, 18 pass.
- Timing test by exact name (`--ignored --exact adapters::steam::library::tests::two_hundred_manifests_are_read_within_twenty_milliseconds`), 3 runs each, all pass:
  - debug: 15.85, 15.43 and 14.13 ms (budget 60 ms);
  - release: 6.88, 6.79 and 6.93 ms (budget 20 ms).
- Red evidence and mutation runs, each in a fresh scratch copy, never the worktree: run (section 3).
- Skipped:
  - core: none of its files changed;
  - npm, UI tests and ui-shots: no UI file changed;
  - the static audit and privacy scan: the delta adds no read path outside `guard.rs`, no URL and no fixture data;
  - my extra Rust cases: unchanged reader rules; they passed in r4;
  - the full suite: nobody asked for "test all".

## 3. Diff scope and "the new tests fail on the old code"
**Diff contents**
- `guard.rs`: `read_single_link` now looks with `symlink_metadata`, then `read_after_look` opens the file. It refuses the file when the opened file is not regular, is over the cap, or has a different device and inode than the look (S5). The `nlink > 1` refusal on Unix stays. `same_file` is `true` off Unix (no portable device/inode; noted in the handoff).
- `library.rs`: only the timing test's budget changed: 20 ms in release, 60 ms in debug, and the measured value is printed.
- `tests.rs`: `code_of(name, text)` asserts that the test module is the file's last item (S6 a). `steam_sources()` walks subfolders and skips only `fixtures/` (S6 b). Both scans use it.

**Lists unchanged:** I hashed the `for read in [...]` list and the rest of `the_helpers_outside_the_steam_folder_are_the_known_ones` (its module list and expected helpers) at 649aa9c and at 38e4dd0. Both are identical.

**Red and mutation runs:**
| Run | What | Result |
|---|---|---|
| R0 | the red commit 8348a54 as committed (new tests, old code) | fails to compile: `cannot find function read_after_look` (red by compile error, not by an assertion) |
| H1 | head with the device/inode check removed, i.e. the old reader's semantics with `nlink` kept | **killed**: `a_file_swapped_in_after_the_look_is_refused` fails (a symlink to `loginusers.vdf` swapped in after the look is read) |
| M2 | `code_of` without the last-item assertion (the old helper) | **killed**: `the_scans_see_subfolders_and_only_skip_fixtures` fails |
| M4 | `steam_sources` also walks `fixtures/` | **killed**: the same test fails |
| M3 | `steam_sources` does not recurse (the old flat walk) | **survives**: all 70 Steam tests pass (DEF-STEAM2-02) |
| X1 | head plus a planted `sub/planted.rs` containing `fs::read(` | the guard scan fails with "sub/planted.rs has `fs::read(`": recursion works |
| X2 | M3 plus the same planted file | passes: a flat walk misses it, and no test notices |

Note on S5: the test simulates the race with a stale look rather than a real concurrent swap (handoff 11). The device/inode comparison is the right guard for that window.

## 4. Defects
| ID | Severity | Summary | Status |
|---|---|---|---|
| DEF-STEAM2-02 | trivial | The test named for subfolder coverage passes when the scans do not recurse; the behaviour is right (X1) | new, `2026-12-22-DEF-STEAM2-02-scan-recursion-unpinned.md` |

## 5. Not run, and why
- Off-Unix behaviour of `same_file` (always `true`): no other target is installed, and Steam games are macOS-only in this slice.
- A real concurrent swap race.
- A real Steam: as in r4 (tick and event in the running app, `steam://uninstall`, T5d end to end, Play/M3).
- One Mac only.

## 6. Residual risks
- DEF-STEAM2-02: pin the recursion with a test on a temp folder before anyone refactors `steam_sources`.
- The r4 notes still open for the TA and PM: uninstall `busy` during setup (slice 3); the flaky `wine_installer` test and the home paths in docs (PM).
