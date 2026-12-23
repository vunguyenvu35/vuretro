---
id: TEST-STEAM-1-S3-r6
status: draft
date: 2026-12-23
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam3, branch feature/STEAM-1-slice3-play, head 402da04 (code 9fec8b4 = merges 1d78f89, a10f9cc, 9fec8b4 + f01b5b5 red tests + ab17ca8 code), tested as a clean git archive extract;
  handoff r6 (docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice3.md); TA conformance slice 3 (sections 3, 7, re-checks); tech design section 9; ADR-011; screen spec STEAM-1 (2.6, VST-61, VST-61b, T5c/T5d)
links: STEAM-1; STEAM-STATE-1; DEF-STEAM2-02; DEF-STEAM3-06; CD-006; CD-031
---
Role: tester

# Test report: STEAM-1 slice 3, Tester round r6 (merged with slices 1-2 and main d971e81)
- Build tested (commit): 402da04, a clean `git archive` extract.
  - PRO-34: the worktree was clean and HEAD = 402da04 as stated, checked at the start and again at the end (0 changes).
  - The worktree and repo sources are untouched. Mutants and the tester-only mock ran in separate scratch copies.
- Date: 2026-12-23.
- Environment: macOS, Apple Silicon, one Mac.
  - Own cargo target folders in the scratchpad (CD-031): `target-s3`, `target-s3-tauri`, and `target-mut5` for the mutants and extra tests.
  - `CXXFLAGS=-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1`.
  - Headless Chrome for the page.
  - Steam was not started (the coordinator's instruction).

## 1. Verdict: FAIL
1 new minor defect, DEF-STEAM3-06. Two exact screen criteria fail on the merged page, VST-61 and VST-61b. The real Steam runs are not run and wait for the coordinator's go.

DEF-STEAM3-06:
- A Steam game started by Play is never marked as open on the page. Slice 3's `playSteam` sets neither `playingPath` nor `preparingPath`, and slice 2's `isOpen` reads only those.
- So while the game starts or runs, "Uninstall in Steam…" (details panel and "…" menu) stays enabled, and Delete calls `steam_uninstall_game`.
- The backend's `busy` refusal still protects the game, so nothing is uninstalled.

Everything else checked is green:
- the merge resolutions;
- one SteamHost, with the seams removed;
- the reg query in memory, bounded, with no account ID in the log (my own stub checks included);
- seam 5;
- STEAM-STATE-1;
- the sign-in watch wiring;
- `busy` / `notSetUp` rules;
- F-2;
- the DEF-STEAM2-02 pin (mutant killed);
- the replaced tests are justified by ADR-011.

Even without the defect this round could not be a PASS, because the real Steam cases are unrun (section 5).

## 2. Figures: run / passed / failed / skipped, by group
Scope (`git diff --name-only d971e81..402da04`): core, library (Steam adapter), src-tauri (main.rs, commands), ui (App.svelte, lib, components), scripts (ui-shots), package.json, docs. Checks: the changed crates and their direct dependents (runner, src-tauri depend on library/core; play as the brief asks), the UI tests and build, and the STEAM-1 ui-shots.

- `cargo fmt --all --check`: run, ok.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check`: run, ok.
- `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings`: run, ok. The only warning is minifb's C warning from its build script, not ours.
- `cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner`: run, ok. 1093 passed, 0 failed, 20 ignored:
  - core: lib 124 (1 ignored), architecture 4, service 160;
  - library: lib 626 (18 ignored, the real-machine tests);
  - play: 107;
  - runner: 72 (1 ignored).
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: run, ok.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run, ok, 20 passed.
- `npm test`: run 3 times, because the Engineer saw one hang. Each run exited 0 in about 7 s, 736/736 passed, 0 cancelled, no hang.
- `npm run build`: run, ok.
- ui-shots: run on the STEAM-1 scenarios plus home:open and home:pad, at 1280x800 and 720x800. 25 scenarios × 2 sizes = 50/50 ok, no page error. The scenarios:
  - library:menu:steam-game, steam-updating, steam-setup, steam-open;
  - library:details:steam-game, steam-updating;
  - home:steam-game, steam-updating, steam-wait;
  - library:quick-exit:steam, steam-game;
  - library:steam-wait:w1/w2/w3;
  - library:steam-failed;
  - steam:intro, working, engine, signin, ready, failed;
  - settings:data:steam, steam-confirm;
  - home:open; home:pad.
- Page probes, my own, on a tester-only mock build of 402da04 whose only change counts calls to `steam_uninstall_game`:
  - uninstall answers on the page (T2, T13, T10, notInstalled, T5c, and T5d while setting up): run, 10/10 pass;
  - VST-61/VST-61b with a game started by Play (w1, w2, w3, and running): run, 0/3 pass for the open/starting state (DEF-STEAM3-06). After a Play that ended in the mock it is enabled, and is in fact still "Playing", see the defect.
- Mutation, DEF-STEAM2-02: run.
  - M3 (no recursion in `sources_under`): `the_scan_finds_a_forbidden_read_in_a_subfolder_and_skips_only_fixtures` FAILS, so the mutant is killed.
  - M3b (fixtures not skipped): the same test FAILS, also killed.
  - Baseline: passes.
- My reg-query stub checks: run, 6/6, by name in a scratch copy, in module `tester_r6`. Details in section 4.
- Privacy scan of the tree at 402da04 and the diff d971e81..402da04: run, 0 hits for both real G-1 values and 0 SteamID64-like values besides the synthetic `76561190000000000`. Counts only; no value was printed.
- Static audit (`static-audit.sh`): run. Every hit was read and is acceptable:
  - credential names only in tests or comments;
  - `read_dir` listings only;
  - one Valve URL, the installer;
  - `open -R` in `platform.rs`, outside Steam;
  - `wineserver -k` only in shutdown/remove/cancel paths.
- `real_probe_timing` (release): skipped, it needs Steam running; it waits for the coordinator's go.
- `real_tie_classifies_the_running_game` (release, `VURETRO_TEST_GAME_DIR` = Spacewar in the G-1 prefix): skipped, it needs Steam and Spacewar running; it waits for the go.
- In-game CPU ≤ 1 % of a core (tech design 9): skipped, same reason.
- `real_tie_with_regions_ties_the_mapping_only_webhelper` and the other ignored real tests: skipped, they need a running Steam and were not named for this round.
- Full suite: skipped, "test all" was not asked (CD-006).

## 3. New, closed and open defects (by severity)
- New: DEF-STEAM3-06 (minor): a Steam game started by Play is never marked open, so Uninstall and Delete stay live (VST-61, VST-61b). Report: `docs/05-quality/reports/tester/2026-12-23-DEF-STEAM3-06-open-steam-game-not-marked-open.md`.
- Closed: DEF-STEAM2-02 (trivial, test gap). The subfolder-scan test now fails without recursion; mutants M3 and M3b were killed.
- STEAM-STATE-1: fixed in code and unit tests:
  - `probe::classify` ties by the prefix's server directory, so a running Steam is `starting`/`signedOut`/`ready`;
  - `steam_status` keeps `ready` once a sign-in was seen.
  - Not yet seen on a real Steam (section 5).
- Out of scope, already reported: the flaky `wine_installer` test (LIB-WINE-FLAKY-1). It did not fail this round.

## 4. Beyond the suite: extra cases, and what was read
Reg query, my own stub checks. Each goes through `command::build(..., Action::RegQueryActiveUser)` with a stub `wine` and `real::run_query`, run by exact name in a scratch copy, 6/6:
- The argv ends in `/v ActiveUser` and the environment has `WINEDEBUG=-all`.
- The value on stdout plus a warning on stderr: `parse_active_user` gives `Some(true)`; the log has the warning and no ID (hex or decimal).
- Exit 3 with the value on stdout: the call errs, and neither the error text nor the log has the value.
- Printing then hanging, with a 700 ms limit: an error in under 2 s, and no value in the log.
- About 720 KB of output: the 64 KiB cap stops the reader. The query errs (sign-in unknown) in 0.33 s, with no value in the log. This is acceptable: a real `reg query` prints a few lines.
- `parse_active_user` on odd forms: `0x0` gives false; lower-case names with `0X1F` give true; `REG_SZ`, a longer name, `0xZZ`, a missing value or empty input give None.
- Design observation, not a defect: stderr goes to steam.log by design. If Wine ever printed the value on stderr it would be logged (shown with a stub). The real `reg query` prints values on stdout.
- The error text says "did not end in 0 s" for limits under 1 s. This is cosmetic, because the real limit is 5 s (`SIGN_IN_CHECK`, asserted in core).

Read in the code (not re-run beyond the suite):
- The merges, through `git show --remerge-diff`:
  - 1d78f89 resolves package.json, ui-shots.mjs, main.rs, App.svelte and api.js by keeping both sides. The Play cards now call slice 1's `openSteam`, and the mock's duplicate `open_steam` and `STEAM_LOG` were dropped.
  - a10f9cc and 9fec8b4 merged with no conflicts.
- One SteamHost:
  - The `adapters/steam_play/` folder is gone, and nothing named PendingSource, SteamPlayHost, SteamPlayAdapter, PlaySource or with_steam_play is left.
  - `ports.rs` has one `trait SteamHost`, and `main.rs` wires only `with_steam(SteamAdapter::new(...))`.
- Seam 5:
  - `RealSys` keeps one `Mutex<sysinfo::System>`.
  - `refresh_kind()` reads cmd and user `OnlyIfNotSet`, with environ, exe and cwd `Never`; this is asserted by `a_look_at_the_processes_reads_no_environment_and_each_process_once`.
  - Tie verdicts are keyed by (start time, server, verdict), so a PID reused by a new process is asked again.
  - It fails closed when the app's own user is unknown (`keep_user`).
- `busy` / `notSetUp`:
  - `remove_steam` is `busy` on `steam_game_in_slot()`, and also on the setup claim.
  - `steam_uninstall_game` is `busy` on the setup claim or `steam_game_open(key)`, checked first, then `notSetUp` on NotSetUp or Incomplete.
  - `open_steam` gives `notSetUp` on NotSetUp, Incomplete or Unavailable.
  - Tests: `remove_steam_is_busy_while_a_steam_game_waits_or_runs`, `uninstall_is_busy_for_the_game_that_is_open_and_not_for_another`, `uninstall_is_busy_while_steam_is_being_set_up_and_never_starts_steam`, `uninstall_and_open_steam_both_answer_not_set_up_on_an_incomplete_setup`, `play_is_busy_while_steam_is_being_set_up`. All pass.
- The sign-in watch: `setup_steam` opens it only on Ok(signedOut), and `steam_status` turns signedOut into ready while a sign-in is seen and forgets it when Steam is gone. This is covered by `a_setup_that_ends_signed_out_opens_the_sign_in_watch_and_only_then`, `a_seen_sign_in_sticks_until_steam_is_gone` and `the_supervisors_look_reports_ready_once_signed_in_and_it_stays_ready`.
- F-2: there is one `openSteam`, from `steam.svelte.js`, used by the dialog, the Library and Home menus, the quick-exit card and the wait card. `openSteamFromCard` and `api.openSteam` are gone.
- Replaced and deleted tests:
  - `only_the_wineprefix_of_a_process_environment_is_kept` and the environment-based probe test (`the_probe_matches_the_prefix_by_environment_or_command_line_...`) were removed.
  - In their place: `a_look_at_the_processes_reads_no_environment_and_each_process_once`, `the_probe_ties_processes_by_the_prefixs_server_and_classifies_by_program`, `without_the_prefixs_server_directory_nothing_is_the_prefixs`, and the tie tests (components, start-time verdicts, young process, region pass, another prefix spared).
  - This follows ADR-011 T1: G-1 showed Wine processes expose no environment. The new tests are stricter, not weaker.

## 5. Not run, and why
- `real_probe_timing`, `real_tie_classifies_the_running_game` (release build, Spacewar in the G-1 prefix) and the in-game CPU budget: not run. They need Steam and Spacewar running, and the coordinator said "Do NOT start Steam" and to wait for their go. Each would run by exact name with `--exact`, never a broad `--ignored` filter.
- STEAM-STATE-1 on a real Steam (the supervisor showing starting/signedOut/ready, never stopped): not run, same reason.
- A real Tauri app run of Play → Uninstall: not run. The page was tested on the mock, and the backend refusal on unit tests.
- Other OS: not run. Steam is macOS-only, and CI is off.
- Home's "…" menu for an open Steam game: read only. It uses the same `isOpen`, so DEF-STEAM3-06 applies there too; not probed.

## 6. Traceability
- Covered:
  - REQ-STEAM-08 (no credential, no account value in logs): stub checks and privacy scan;
  - ADR-011 T1 tie: unit tests;
  - seams 4, 5, 7, 8a and 9: unit tests and reading;
  - T5c/T5d/T13/T2/T10 on the page;
  - F-2;
  - DEF-STEAM2-02.
- Failed: VST-61 and VST-61b, for a game started by Play (DEF-STEAM3-06).
- Not covered this round: the release-build timing and CPU budgets (tech design 9), and the real tie on a running Steam.

## 7. Residual risks and recommendations
- Fix DEF-STEAM3-06 with a page-level test that starts a Steam game through `playSteam`, then a Tester round r7 on the delta (UI only: `npm test`, `npm run build`, STEAM-1 ui-shots, the VST-61/61b probe).
- A small check-then-claim window: `remove_steam` checks the playing slot, then claims, while `play_steam_game` checks the claim, then takes the slot. Two presses landing at the same moment on two screens could interleave. This was read, not reproduced; it would need two simultaneous user actions. Noted for the TA, not a defect.
- After the fix, and with the coordinator's go and Steam plus Spacewar running, run the three real release cases by exact name. Until then STEAM-1 slice 3 cannot be declared PASS.
