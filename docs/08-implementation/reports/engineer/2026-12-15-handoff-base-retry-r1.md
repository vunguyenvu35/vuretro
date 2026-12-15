---
id: HANDOFF-BASE-RETRY-r1
status: draft
date: 2026-12-15
author-role: engineer
sources: docs/01-business-analysis/spec/base-runtimes-retry.md; docs/03-design/BASE-RETRY/tech-design.md (sections 3-14); docs/03-design/BASE-RETRY/screen-spec.md; ADR-005 (Accepted), ADR-006 (Proposed); docs/08-implementation/reports/engineer/2026-12-15-plan-base-retry.md
links: BASE-RETRY, BASE-CABEXTRACT (backlog)
---
Role: engineer

# Handoff — BASE-RETRY r1
- Branch: defect/BASE-RETRY-failed-base-verb   Commit tested (all code committed): `8c236e1cb69845fdb18089aa28b1f9f4ebfd50d9`; the commit that adds this report changes docs only.   Environment run on: macOS (arm64), Rust per rust-toolchain.toml, PRO-32 prefix.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes (before and after this report's commit); scoped checks run on a clean `git archive` extract of 8c236e1 (new empty folder under the scratchpad): all green, section 3.
- ADR-005 is Accepted (since 2026-12-15); ADR-006 is **Proposed**, waiting for the stakeholder, and also waits for the choice of where the cabextract binary comes from (Q-07). Code is written to them; merge waits for approval.

## 1. Done (by requirement/task)
| REQ | What | Test (name or file) |
|---|---|---|
| 01 record, not rerun, verbs judged alone | per-verb mark `winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>`; `pending_base_verbs(recipe, marks, key)` | `a_base_verb_that_failed_is_not_pending_and_the_other_is_judged_alone`, `a_failed_base_verb_is_recorded_and_not_run_at_the_next_start`, `the_first_base_verb_failing_does_not_stop_or_hide_the_second`, `when_both_base_verbs_succeed_...`, `the_failed_mark_is_the_tas_format_...`, `runtimes_failed_means_a_base_verb_is_not_done_...` |
| 02 per-game log | `native/pc/<game>/winetricks.out`: header, full output, footer, 256 KiB cap, run cap, `~`/`<data>`, mode 0600, in the game folder (dies with the game) | `the_winetricks_output_of_each_run_is_kept_in_the_game_folder`, `the_log_has_header_output_and_footer_and_each_run_appends`, `the_log_never_passes_its_cap_...`, `the_home_and_data_folders_are_not_in_the_log_...`, `a_recipe_verb_runs_without_the_tool_and_the_log_says_why` |
| 03 retry by hand, one automatic try per engine | `retry_base` (this prefix's wineserver only, that verb's cache only, marks cleared, `ready` written); engine key; version never compared | `the_retry_clears_one_verb_and_stops_only_this_games_server`, `a_retry_runs_only_the_failed_verb_...`, `a_failure_of_the_same_engine_is_not_tried_again_whatever_the_app_version`, `the_engine_key_is_twelve_hex_...`, `an_engine_change_gives_one_try_and_a_repeated_failure_is_a_change`, `a_failed_mark_of_a_name_outside_the_base_set_is_not_retried_...`, `a_game_with_no_failure_has_nothing_to_retry`, timeout: `a_verb_over_its_limit_is_ended_...`; service `the_retry_of_the_windows_components_is_refused_while_a_game_runs_...` (PC_BUSY, no events) |
| 04 text true in every case, notice | footnotes S3/S4, notice variant of the setup card, status rows, menu item, reason mapping; lines `LINE_BASE_STEP/AGAIN/SKIPPED`; `pc-prepared {baseStep}` | `ui/src/lib/baseRetry.test.js` (12), `launchcard.test.js`, Rust `the_again_line_is_said_once_...`, `the_skip_line_is_fixed_text_...`, src-tauri `launch.rs` tests (2). The guide grep (TROUBLESHOOTING.md) is not done: BA owns that text |
| 05 old files, recipe verbs unchanged | tolerant reader; success mark unchanged | `a_ready_file_from_before_loads_and_reads_as_nothing_failed`, `nobase_wins_over_any_failed_mark`, `a_damaged_failure_mark_is_a_failure_that_never_causes_a_retry`, `a_recipe_verb_that_fails_still_ends_the_setup_with_an_error_and_no_failed_mark` |
| 06 who gets the base set unchanged | no change to the rule or to which launches run the base step | review of the diff (`pending_base_verbs`/`apply_profile` call structure) |
| 07 cabextract made available by the app | `adapters/cabextract.rs` `ensure_with` with a fake fetch; stored and right means no fetch | `cabextract::tests::an_absent_tool_is_fetched_once_...` |
| 08 real reason told | causes `tool-download`, `tool-refused`, `verb`, `timeout` recorded and mapped to words | `a_missing_tool_skips_the_verbs_and_records_why_and_the_game_goes_on`, `baseRetry.test.js` mapping and notice texts |
| 09 mandatory check | SHA-256 and size cap before use, also on the stored file; wrong file deleted, never run | `cabextract::tests` (`a_wrong_checksum_is_refused_...`, `a_file_over_the_size_cap_...`, `a_damaged_stored_file_...`, `a_fetch_error_...` incl. system fallback) |
| 10 nothing system-wide | PATH set on the child only (tools/bin, Wine's bin, search path); `W_CACHE` in the app folder | `the_tools_folder_is_first_on_the_path_and_the_cache_is_the_apps`, `winetricks_run_command_puts_tools_then_wine_then_the_search_path` |
| 11 licence record | not code. The THIRD-PARTY-NOTICES row waits for the build (PM, domain expert) | none |
Also: `retry_pc_base` / `pc_base_status` on the port, service and Tauri commands; API entries; Library and Home menus add the item after reading the status when the menu opens.

## 2. How to build, run and check (copy-pasteable commands)
```
cd <worktree or extract>
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check
cargo clippy -p vuretro-library -p vuretro-core -p vuretro-runner --all-targets --offline -- -D warnings
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --offline -- -D warnings
cargo test -p vuretro-library -p vuretro-core -p vuretro-runner --offline
cargo test --manifest-path src-tauri/Cargo.toml --offline
cargo check --manifest-path src-tauri/Cargo.toml --offline
npm ci && npm test && npm run build      # `npm run build` before the src-tauri commands: the Tauri build needs ui/dist
node --test ui/src/lib/baseRetry.test.js
```

## 3. Self-check results: tests, fmt, clippy — not a PASS confirmation
Run on the clean `git archive` extract of 8c236e1 (all as listed in section 2):
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run, clean |
| clippy `-D warnings --all-targets`: library, core, runner | run, clean |
| clippy `-D warnings --all-targets`: src-tauri manifest | run, clean |
| tests: core 64 + 4 + 106; library 488 passed, 13 ignored (already ignored before); runner 72 passed, 1 ignored | run, all pass |
| tests: src-tauri | run, 7 pass |
| `cargo check` src-tauri | run, clean |
| `npm ci` (offline cache), `npm test` | run, 633 pass, 0 fail |
| `npm run build` | run, built |
Windows and Linux builds: not run (CI is off; the new shell-script tests are `cfg(unix)`).

## 4. Spec gaps, contradictions (expected values not changed)
- No expected value of an existing test was changed. Edits to existing tests: `pending_base_verbs` calls gained the key argument; the fake noisy tool prints its verb as `$2` (it printed `-q`); `launchcard.test.js` line 72 follows the Designer's removed footnote sentence (S3).
- TA's rulings (tech-design section 14), all accepted, applied or noted:
  1. Engine key hashes the Wine path and its mtime, no engine id (section 3.1 updated by the TA).
  2. A game with no `profile.json` reaches the base step at a later launch only through recipe revision change or reinstall, as today; its failure is recorded and shown, and the manual retry works for it. REQ-BASE-03 and 05 wording (BA) and a possible "BASE-ALLGAMES" backlog item (PM) are open; no stakeholder decision needed to keep today's rule.
  3. `retry_base` runs `apply_winetricks` directly (so a no-profile game can retry), keeping the 5.2 rules.
  4. If winetricks itself cannot be fetched nothing is recorded (no notice for it); suggested follow-up for the PM: record it as `tool-download`.
  5. Recipe verbs: cabextract is ensured, its failure written to the log, the verb still run and still an `Err` on failure.
  6. The skip line is fixed text `Skipping the Windows components`, once per pass; verb and reason only in the log. The Designer's confirmation of row 7 "Getting things ready" for it is pending through the PM.
  7. `winetricks_run_command` builds the PATH over the unchanged `winetricks_command`.

## 5. Not done, known limitations, not verified (what was not run, on which OS), risks
Not covered by any test here (needs a real machine, the user or the Tester):
- Real Wine, winetricks and cabextract: no verb was run for real; BlazBlue Centralfiction twice on a Mac without cabextract (arm64) is the user's check.
- (Superseded by the r2 note: the pin is set on macOS.) The real cabextract pin: `CABEXTRACT_PIN` was `None` (no URL or hash invented), so the step reports "unsupported" and the verbs run as before. The pin, the build and release of the binary, and Q-07 wait for the stakeholder (ADR-006 Proposed). Hence the first-fetch path, offline first launch and winetricks really finding our cabextract through `command -v` are proved only with a fake.
- The 900 s per-verb limit against a slow real network; the cache place on a real Mac; winetricks's own config folder (clean-Mac footprint).
- Gatekeeper and "starts without a prompt"; the arm64 and x86_64 slices.
- UI in a real window: the card measurements and states VW-BR-10..19 and 24..26 (position, width, spacing, contrast, no-jump from setup to notice, reduced motion, overlap with Home's Play button); the 12 s timer with hover and focus pause, Esc, the menu item appearing after the status read, gamepad use. Only server-side renders and pure logic are tested; no `ui-shots` screenshots were made.
- Windows and Linux: not built or run. The Linux note (no `tool-download` cause) holds by construction (no pin there).
- Not touched: THIRD-PARTY-NOTICES row and ARCHITECTURE pinned list (after the build), TROUBLESHOOTING guide text (BA), the licence reading (PM or domain expert).
- Risk: the automatic engine-change try does not reach games without a profile (ruling 2).

## 6. Fix round: defects fixed and how to re-check them
First handoff of this item; no fix round.

## r2 note (added after 35e6019; new commit only, no history changed)
Role: engineer
- What changed since 35e6019: `CABEXTRACT_PIN` in `crates/library/src/adapters/cabextract.rs` is now the published release on macOS: URL `https://github.com/vunguyenvu35/vuretro/releases/download/tools-cabextract-1.12/cabextract-1.12-macos-universal`, SHA-256 `6eae609f414527523dd9f151df9ae01e45013ee245eb4c78eee08af6fa94093c`, size cap 512 KiB (the file is 220,384 bytes; the hash decides, the cap only stops a runaway download; the hard cap stays 4 MiB). On Linux and Windows the pin stays `None`: the step answers "unsupported", as designed.
- Tests: the one that assumed "no pin" now pins the URL, hash and size bounds (macOS) or `None` (elsewhere); a new one checks that with no pin the step is "unsupported" and fetches nothing. In library tests the tool step without a fake is "unsupported" by construction (`cabextract_step` has a test-only body), so no test can reach the network; a test proves it. The fake-fetch tests are unchanged. The real binary was not downloaded or run.
- Commit with the code: `ab2c4c00ac66588dd3fd7f8bd353a08698ed9fd8`; the commit that adds this note is docs only and is the final head. `git status --porcelain` empty after it.
- PRO-34, clean `git archive` extract of ab2c4c0 (touched scope): `cargo fmt --all --check` clean; clippy `-D warnings --all-targets` of vuretro-library clean (also without `--all-targets`); `cargo test -p vuretro-library` 490 passed, 13 ignored; `npm run build` then `cargo check` of the src-tauri manifest clean. Not rerun: core, runner, src-tauri tests and `npm test` (untouched; see the r1 results).
- Still not verified: a real fetch of the published file, that it starts, the checksum of what the server really serves (checked by the coordinator anonymously, not by me), Gatekeeper, both CPU slices, winetricks finding it, the THIRD-PARTY-NOTICES row (PM).

## r3 note (fix round for DEF-BASERETRY-01 and 02; new commits only)
Role: engineer
- Code commit: `ce951c35ae5f2b614c79028ba9244d56a38a976a` (on top of f091d22). The commit that adds this note is docs only and is the final head. `git status --porcelain` empty after it.
- DEF-01: `a_repeated_failure_with_the_same_number_of_marks_still_makes_ready_changed` (wine_installer tests) calls `apply_profile` with an older failure mark of another engine; the new failure replaces it, the mark count is equal, and `apply_profile` must say "changed". The recipe is a clone with no window frame, so nothing but the base step can make it true (my first version passed under the mutant because the frame step also said "changed"; fixed). Mutant (count compare in `apply_profile`): the test FAILS; on the real code it passes.
- DEF-02: `the_retry_is_refused_while_this_game_is_being_set_up_and_goes_through_after` (core service tests). The fake installer holds `prepare_pc_game` for a path containing "hold" until the test pushes "release". While it is held, `retry_pc_base` must answer `Err(PC_BUSY)`, say nothing and run nothing; after the set-up ends the retry goes through (the claim is given back). Mutant (the `Busy::claim` branch of `retry_pc_base` ignored): the test FAILS; on the real code 25 reruns pass. Note: two of my very first runs of this test failed on the unmutated code and I could not reproduce it afterwards in 28 runs; I suspect the shared target dir was being rebuilt by another process at the time. Not proved.
- Accessibility warning on `DownloadBanner.svelte` (non-interactive div with listeners): answered with a `svelte-ignore a11y_no_noninteractive_element_interactions` and a comment; behaviour unchanged (the listeners only pause the 12 s timer and let Esc close the card from inside; the X is the button). The build no longer warns for this file. Other warnings in Sidebar and ContextMenu are not mine and were not touched.
- Report fixes: ADR-005 is shown as Accepted; the old "pin is None" line is marked superseded by r2.
- PRO-34, clean `git archive` extract of ce951c3 (new folder): fmt clean; clippy `-D warnings --all-targets` of vuretro-library and vuretro-core clean; tests: core 64 + 4 + 107, library 491 passed (13 ignored); `npm test` 633 pass; `npm run build` built, no DownloadBanner warning; `cargo check` of src-tauri clean. Not rerun: runner and src-tauri tests (untouched).
- DEF-03 (THIRD-PARTY-NOTICES, guide) is documents, not done here.
