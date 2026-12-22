---
id: TEST-STEAM-1-S2-r3
status: draft
date: 2026-12-22
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam2, branch feature/STEAM-1-slice2-library, head 3f5c775 (on top of 6c04e83: 74515df tests and fixtures, 3f5c775 handoff r5), tested as a clean git archive extract;
  handoff section 9 (worktree docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice2.md);
  docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md (sections 2.1-2.3);
  real G-1 copies in the scratchpad (g1/copies, read only)
links: STEAM-1; CD-029; CD-031; TEST-STEAM-1-S2-r2
---
Role: tester

# Test report — STEAM-1 slice 2, Tester round r3 (Engineer handoff r5: real G-1 files)
- Build tested (commit): 3f5c775, clean `git archive` extract (PRO-34: worktree clean, HEAD = 3f5c775 as stated). Product code is unchanged since 6c04e83; 74515df changes only tests and fixtures in `crates/library/src/adapters/steam/`.   Date: 2026-12-22   Environment: macOS 26, Apple Silicon, one Mac; own cargo target folders in the scratchpad (CD-031); `CXXFLAGS=-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1`.

## 1. Verdict: PASS
0 blocker, 0 major, no new defect in scope. The four committed fixtures are byte-identical to the real G-1 copies once `LastOwner` and `contentid` are set to `"0"`. The privacy scan finds no real account value. Each of the five G-1 points has a test that fails when the parser or the rules regress, shown by 7 mutants, all killed. Every scoped check is green, except one test outside this change that failed once under load and passed in 6 later runs (section 3, for the PM's backlog).

## 2. Figures: run / passed / failed / skipped, by group
Scope from `git diff --name-only 6c04e83...3f5c775`: 6 files under `crates/library/src/adapters/steam/` (tests, fixtures, fixture README) and the handoff. Checks for a library change plus its direct dependents (`vuretro-runner`, src-tauri):
- `cargo fmt --all --check` and the src-tauri fmt check: run, clean.
- `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings`: run, clean.
- `cargo test -p vuretro-library`: run. On the first run 537 passed and 1 failed (`adapters::wine_installer::tests::once_the_game_is_there_and_nothing_is_written_the_servers_that_are_left_are_ended`). That file is not touched by this branch (`git log c0e7190..3f5c775 -- wine_installer.rs` is empty) and the test depends on timing. Re-run alone 5 times: 5/5 pass. Full library re-run on the clean extract after a forced rebuild: 538 pass, 14 ignored (already ignored before), 0 fail. All 6 new G-1 tests are included.
- `cargo test -p vuretro-runner`: run, pass.
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: run, clean.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run, pass.
- Timing test `two_hundred` (release, `--ignored`): run, pass.
- Core, play, UI and ui-shots: skipped, unchanged since r2 (no file of theirs changed).
- Tester extra Rust cases from r1/r2 (`tester_s2.rs`): skipped, because the reader code is unchanged since r2, where 15/15 passed.
- Mutation runs: run, 7 mutants, each in its own scratch copy of the extract (never the worktree), with `cargo test -p vuretro-library --lib adapters::steam`: 7/7 killed (section 4).
- Full suite: not run (no "test all").

## 3. Defects
In scope: none.
Out of scope (for the PM to log in `docs/04-wbs/backlog.md`; not fixed, not counted): the `wine_installer` test above is flaky under machine load. 1 failure in 7 runs, assertion at `wine_installer.rs:5521` (a wineserver `-w`/`-k` call or the "servers" log line missing after a timed wait). It belongs to the PC install code, not to STEAM-1.

## 4. Checks asked for
(1) Fixtures vs the real copies. Each copy was normalised by setting only the values of `LastOwner` / `contentid` to `"0"`, then compared with `cmp` (no value printed):
| Real copy | Fixture | Result |
|---|---|---|
| `appmanifest_228980.acf` | `appmanifest_228980.acf` | byte-identical; 1 key zeroed |
| `appmanifest_480.acf` | `appmanifest_480.acf` | byte-identical; 1 key zeroed |
| `libraryfolders-after.vdf` | `libraryfolders.vdf` | byte-identical; 1 key zeroed |
| `libraryfolders.vdf` (before install) | `libraryfolders_before_install.vdf` | byte-identical; 1 key zeroed |
The removed hand-written `appmanifest_620.acf` is replaced by test code built from the real Spacewar manifest (`with_field`). Expected values are unchanged (Portal 2 keeps `12800000000`).

(2) Privacy (found / not found only; no value printed). I searched the committed tree of 3f5c775, the diff 6c04e83..3f5c775 and the whole branch diff c0e7190..3f5c775 for:
- the real `LastOwner` / `contentid` values of the copies (2 distinct values): not found in all three;
- 17-digit numbers starting `7656119`: none in the diff 6c04e83..3f5c775. One hit in the tree and the branch diff: the synthetic `76561190000000000` (7656119 followed by zeros) in the r4 D5b test, which is not a real ID;
- non-zero `LastOwner` / `contentid`: none in the tree. One hit in the r3 diff: a **removed** line, the hand-written `contentid` of the old fixture (added in 7d30eab before G-1, and not one of the real values);
- `AccountName` / `PersonaName` / `AutoLoginUser` with a real value: none (the only `AccountName` is the D5b test's sentinel);
- home-folder paths (`/Users/<name>`) in the r3 diff: none.
Not checked by value: the account name and the display name themselves. I do not know them, and finding them would mean reading Steam's login files or the registry value, which the rules forbid. The DE's G-1 report already says the account name was not found in the captured logs.

(3) The five G-1 points each have a test that fails when the rule regresses:
| G-1 point (2.3) | Tests | Mutant | Killed by |
|---|---|---|---|
| 1 `apps` values are "0", the size is `SizeOnDisk` | `the_real_g1_prefix_lists_spacewar_only_with_its_manifest_size`, `the_real_libraryfolders_apps_hold_zeros_and_an_empty_apps_block_parses` | A: `size: 0` (the size taken as the "0" of `apps`) | 2 tests incl. the real-prefix one |
| 2 case-insensitive keys (`Universe`) | `the_real_g1_files_parse_and_keys_are_found_whatever_their_case`, `manifest_keys_are_read_whatever_their_case` | B: case-sensitive `Block::get` | 3 tests incl. both new ones |
| 3 unknown keys and blocks, empty `UserConfig {}` | the real-files vdf test; the redistributables test | C: an empty block is an error | 3 tests incl. the redistributables and empty-`apps` ones |
| | | D: nested blocks beyond 2 levels refused (real manifests nest `InstalledDepots { "481" { … } }`) | 14 tests incl. both real-file ones |
| 4 228980 has a manifest and stays hidden | `the_real_redistributables_manifest_is_read_but_never_a_game` (by ID and by name), `the_hidden_list_holds_the_redistributables_and_steamvr` | E1: 228980 removed from `steam_hidden.json` | the hidden-list test |
| | | E2: the "redistributable" name word removed | the redistributables test |
| 5 no `//` comment line | the real-files vdf test asserts `!contains("//")` and that the files parse | F: a `//` line put in the real Spacewar fixture | 2 tests (the assertion is live) |
Note on point 5: the parser still accepts `//` comments, which is harmless and covered by the existing fuzz/escape test. A mutant that rejected comments would leave the real-file tests green, because the real files have no comments. That is correct for this point.
Note on E1/E2: with only one of the two hiding rules removed, `read_games` still hides 228980 through the other rule. Each rule has its own failing test, so both regressions are caught.

## 5. Not run, and why
- Real data beyond G-1: one real game (Spacewar, an SDK sample) and one library folder were recorded. A second library folder, a manifest in an update state (`StateFlags` 1026 was seen but not copied) and a large real `SizeOnDisk` were not (handoff 9).
- Steam's uninstall dialog, VST-62f, VST-62g on the page, M3: as in r2 (they need slices 1 and 3).
- Windows and Linux builds; one Mac only.
- The account and display names were not searched by value (section 4.2).

## 6. Residual risks
- Mutants were run in sibling copies that share one cargo target folder. The clean extract was therefore re-run after a forced rebuild, giving the 538-pass result above.
- The flaky `wine_installer` test can make a scoped library run fail by chance. Re-run it alone before concluding.
