---
id: TESTPLAN-STEAM-1
status: draft
date: 2026-12-22
author-role: tester
sources: >
  spec docs/01-business-analysis/spec/steam.md (approved 2026-12-21, REQ-STEAM-01..27); tech design docs/03-design/STEAM-1/tech-design.md (approved for build);
  ADR-008, ADR-009, ADR-010 (accepted); docs/02-architecture/INTERFACE-SPEC.md 2.8; SECURITY-PRIVACY.md section 7; DATA-DICTIONARY.md 12.6;
  screen spec docs/03-design/STEAM-1/screen-spec.md (VST-1..72); docs/06-governance/process.md ("Which checks to run", PRO-34, Design gate);
  the test names (only) of the committed tests-first commit 9d6ffa5 on feature/STEAM-1-slice1-setup; docs/04-wbs/backlog.md row STEAM-1 (CD-029, CD-030).
  No uncommitted worktree code was read. Nothing was tested: no code is handed off.
links: STEAM-1; tester kit /private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/ (not in the repo)
---
Role: tester

# Test plan — STEAM-1 (Steam integration), slices 1-3

Status: **plan only, nothing tested.** No slice is handed off on 2026-12-22. This plan is written so each handoff is tested at once (the stakeholder, 2026-12-22: speed up). Each round still produces its own test report (`<date>-test-report-steam1-s<N>-r<k>.md`) and one defect report per defect.

## 0. How every round starts (PRO-34) and what is reused

1. `steam-tests/start.sh <worktree> <head from the handoff>`: refuses a dirty worktree or a head other than the stated one (a defect against the handoff, not tested), makes a clean `git archive` extract `out/x-<sha>`, writes `git diff --name-only main...<head>`, and prints the scoped checks of the decision table (`scope.mjs`).
2. Read the diff and the handoff; check the CI result, or the local check results while CI is off (the stakeholder turned CI off 2026-12-07).
3. Run the printed checks in the extract (absolute paths; on this Mac `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"`), then the slice's extra cases (sections 1-3), `static-audit.sh`, and the CDP probe of the slice.
4. Each check in the report as `run: result` or `skipped: reason`.

Kit (scratchpad, all absolute under `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/`): `start.sh`, `scope.mjs`, `static-audit.sh`, `lib/cdp.mjs` (headless Chrome harness, own profile, ended by pid), `probe-s1.mjs`, `probe-s2.mjs`, `probe-s3.mjs`, `gen-fixtures.mjs` + `fixtures/` (manifest corpus, credential sentinels), `scan-sentinels.sh`, `real-r4-leftovers.sh` and `real-cred-sentinel.sh` (real Mac, read-only, never kill). The harness, boot, menu and Settings navigation were dry-run on an older `main` build (e57ff12): VST-1, VST-6 and VST-66 pass there trivially (no Steam), everything Steam-specific reports FAIL/unrun as expected. `static-audit.sh` was dry-run on the tests-first commit 9d6ffa5 for its mechanics only (not a test of the slice).

Rules kept: I change no source and no expected value. Extra Rust cases run only in the throwaway extract (an added test file there, never committed), and are listed in the report. No real Steam, Wine or Valve download is run by me (AGENT.md: no downloaded program without being told); those rows are G-1 or R-1..R-5 with the stakeholder.

## 1. Slice 1 — Set up Steam, Open Steam, Remove Steam, space, close on quit

### 1.1 Expected touched paths and scoped checks (CD-006)
From the tests-first commit and TD section 12: `crates/core/src/{steam.rs,ports.rs,service.rs,service/steam.rs,lib.rs}`, `crates/core/tests/service.rs`, `crates/library/src/adapters/{steam/*,storage.rs,wine_installer.rs,mod.rs}`, `src-tauri/src/{main.rs,commands/steam.rs,commands/mod.rs,steam_watch.rs}`, `ui/src/{components/SteamDialog.svelte,Sidebar.svelte,Storage.svelte,lib/steam.js,lib/api.js,lib/mock.js}`, `scripts/ui-shots*.mjs`, `package.json`.

| Check | Why |
|---|---|
| `cargo fmt --all --check` | any `.rs` |
| `cargo clippy -p vuretro-core --all-targets -- -D warnings`; `cargo test -p vuretro-core` | core changed (steam.rs unit tests, `tests/service.rs` Steam cases, `tests/architecture.rs` `core_is_pure` included) |
| `cargo clippy -p vuretro-library --all-targets -- -D warnings`; `cargo test -p vuretro-library` | library changed (adapters/steam/tests.rs, storage) and it is core's dependent |
| `cargo clippy -p vuretro-play` and `-p vuretro-runner --all-targets -- -D warnings` | direct dependents of core (`ports.rs` gains `SteamHost`); tests only if they use the changed API |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`; `cargo test --manifest-path src-tauri/Cargo.toml steam` (+ the quit-hook tests in `main.rs`) | src-tauri changed |
| `node --test ui/src/lib/steam.test.js ui/src/components/SteamDialog.render.test.js` + every test that imports a touched module (grep `Sidebar|Storage|api.js|mock.js|store.svelte`) | UI row |
| `npm run build` | UI row |
| `node --test scripts/ui-shots.test.mjs` | `scripts/*.mjs` |
| ui-shots: the 10 slice-1 scenarios (`library:menu:steam-setup`, `library:menu:steam-open`, `steam:intro`, `steam:working`, `steam:engine`, `steam:signin`, `steam:ready`, `steam:failed`, `settings:data:steam`, `settings:data:steam-confirm`) at 1280x800, 720x800, 1000x640, expanded and rail | Design gate, a change a person sees |
| Not run (unless "test all"): `cargo test --workspace`, the whole `npm test`, other ui-shots scenarios | CD-006 |

### 1.2 Traceability (slice 1)
"Eng" = the Engineer's tests in 9d6ffa5 (names read, not run); "X" = my extra case; "P" = CDP probe on the real page; "R" = real Mac only.

| REQ | Test cases |
|---|---|
| 01 macOS only | Eng `a_build_without_steam_says_so_and_refuses_every_steam_action`, `rowLabel(unavailable)=null`; X: `steam_status` off macOS = `available:false` and every command `notMac` (tauri cfg test, read on non-mac `cfg`, cannot run Windows/Linux builds here: **unrun on other OS**); P: VST-7 by component test |
| 02 no Steam binary, one Valve URL | Eng `the_only_valve_url_is_the_installer_and_the_pin_is_the_one_of_adr_009`; static audit (URL count, no `*.exe`/steamclient in tree) |
| 03 no source/crack text | static audit (no URL/`://` in UI strings); P: VST-69, VST-70 |
| 04 one action, Sikarugir, Windows 10 last, verify before run | Eng `the_setup_uses_the_sikarugir_engine_and_nothing_the_person_set`, `windows_10_comes_after_every_winetricks_step`, `a_new_setup_runs_every_step_in_order`, `a_setup_from_nothing_makes_a_sandboxed_windows_10_prefix_installs_steam_and_starts_it`, `an_installer_that_fails_verification_never_runs_and_leaves_nothing_behind`; X: TC-S1-A1..A6 |
| 05 free space | Eng `too_little_space_gives_both_numbers_and_an_unknown_value_goes_on`, `too_little_space_stops_the_setup_before_anything_is_made`; X: TC-S1-A7 boundaries |
| 06 plain progress, app usable, second setup refused | Eng `progress_goes_out_at_most_four_times_a_second_and_every_new_step_passes`, `one_steam_setup_at_a_time_...`, `a_steam_setup_does_not_take_the_one_playing_slot`; P: VST-19..23, VST-32 |
| 07 retry | Eng `a_plan_resumes_from_every_subset_of_marks`, `a_half_made_setup_completes_on_the_next_run_and_a_missing_registry_makes_the_prefix_again`, `a_cancelled_setup_runs_nothing_more_and_keeps_its_marks`, `stop_setup_reaches_the_running_setup_and_a_later_setup_starts_fresh`; X: TC-S1-A8..A11 |
| 08 credentials | Eng `every_steam_command_runs_the_engines_own_wine_with_its_environment_and_never_login`, `credential_files_are_refused_by_the_only_reader`, `no_file_of_the_steam_path_is_read_anywhere_but_through_the_guard`, `nothing_of_a_credential_file_reaches_the_logs_or_the_stored_files`; X: TC-S1-C1..C6; P: VST-71; R: `real-cred-sentinel.sh` after sign-in |
| 09 Ready without credentials | slice 1: process probe only (Eng `the_probe_matches_the_prefix_by_environment_or_command_line_and_classifies_by_program`, `the_status_follows_...`); the signed-in `reg query` is slice 3; R: G-1 B0/B2 probe facts |
| 10 / 10a one shared setup, no account controls | Eng layout tests (`native/steam/{state.json,prefix}`); P: VST-71, no account UI (VST-1 scan) |
| 11 Steam for Mac untouched | Eng `remove_steam_closes_it_and_deletes_only_its_folder_without_following_links` (fixture `mac_steam` tree); X: TC-S1-R6 |
| 14 Open Steam | Eng `open_steam_starts_it_with_a_fresh_log_or_hands_the_request_to_the_running_one`, `open_steam_without_steam_on_the_disk_says_it_is_not_set_up`, `open_steam_needs_a_setup_and_then_asks_the_host`; R: window comes forward, no osascript |
| 22 Steam self-updates, no pin of the client | review only (nothing pins or blocks client files); R |
| 23 space | Eng `the_space_is_the_whole_setup_folder`; storage item; P: VST-63..65 |
| 24 setup failure messages | Eng `each_failure_of_the_setup_has_its_kind`; UI `every setup failure has its plain title and line...`, `no shown string carries a URL, a raw line...`; P: SF5 text, VST-70 |
| 25 Remove Steam | Eng `remove_steam_closes_it_...`, `remove_refuses_a_folder_that_is_not_the_steam_setup`, `the_setup_log_is_capped_and_a_leftover_removal_is_swept`; X: TC-S1-R1..R7; P: VST-63..68 |
| 26 close on quit | Eng `quitting_sends_steams_own_shutdown_before_the_prefix_server_stop_and_nothing_is_left`, `quitting_closes_steam_and_stops_a_running_setup`, tauri `quitting_closes_steam_first_only_once_and_only_when_it_runs`; X: TC-S1-Q1..Q5; R: R-4 with `real-r4-leftovers.sh` |
| 27 docs | slice 4; reading review only, no checks |

### 1.3 Adversarial and extra cases (slice 1)
Setup and installer (ADR-009):
- A1 hash mismatch: a body whose SHA-256 differs by one byte → `installerUnverified`; the runner is never called with `Install`; `drive_c/steamsetup/` absent; marks before `download` kept; SF2 text says "deleted".
- A2 size: body of exactly 8 MiB (allowed) and 8 MiB + 1 (refused, `installerUnverified` or `installerDownload` as the TD says); read `download_checked` to confirm it stops reading past the cap instead of buffering all of it.
- A3 a pin list with two values: the second value matches → runs, and `installer_sha256` records that value in lower case; upper-case hex in the pin list or body hash is compared correctly.
- A4 network error, empty body (0 bytes), and a fetch that returns the right hash but the file cannot be written (read-only `drive_c`) → plain kinds, nothing run.
- A5 engine missing: `fetch_engine` fails → `engineDownload`, no prefix made; engine percent goes out ≤ 4/s and only real values (VST-23 "no invented %").
- A6 every Steam command (setup, start, open, shutdown, server kill/wait) uses the same absolute `bin/wine`/`bin/wineserver`, never under `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`; env has `DYLD_FALLBACK_LIBRARY_PATH` with `lib` and `lib/external`, `WINEPREFIX` = the Steam prefix, `WINEDEBUG=-all` (and `VURETRO_WINEDEBUG` override), `WINEDLLOVERRIDES=mscoree,mshtml=`; also `Built::command()` (the real `Command`), not only the `Built` struct: a polluted parent env (`WINEPREFIX=/elsewhere`, `WINEDEBUG=+all`, `WINESERVER=/x`) must not reach Steam's processes.
- A7 free space boundaries: free = need − 1 (refused, both figures), = need (goes on), engine missing (+1 GB), `None` (goes on); the figure is of the data volume.
- A8 cancel at each step boundary and during a running step (fake runner blocks): what is done stays marked, nothing more runs, `cancelled` shows nothing (T9 only), and a new setup resumes; cancel during the engine download (no Wine process to kill: does Stop wait for the download? see discrepancy D1).
- A9 cancel, then Set up Steam at once (claim released, no `busy`); two setups racing from two calls → exactly one runs.
- A10 `state.json`: missing, empty, not JSON, a directory, a symlink to a file outside, `version: 2` (never rewritten, `incomplete`), unknown fields (ignored), `done` with an unknown mark; atomic write (`.tmp` then rename; a crash between leaves the old file).
- A11 interrupted before `state.json` exists (failed at `engine`): the next setup resumes and Remove Steam behaves as specified (see D3).
Credentials (REQ-STEAM-08, SECURITY-PRIVACY 7):
- C1 sentinel trees `fixtures/creds/lower` and `fixtures/creds/mixed` (`Config/LoginUsers.VDF`, `SSFN…`: APFS is case-insensitive, so the guard must refuse by name case-insensitively).
- C2 the guard must not over-match: a data folder whose path contains a `config`, `logs` or `userdata` component (e.g. `/tmp/x/config/vuretro-data`) still reads its own `state.json` and `system.reg`; a game installdir named `config` is still listed (slice 2).
- C3 after status, setup resume, open, space, remove and shutdown on the sentinel tree: `scan-sentinels.sh` finds no sentinel outside Steam's own folder (`steam.log`, `steam-setup.log`, `library.json`, `settings.json`, `state.json`).
- C4 no `-login`: the arg enum has no free-text variant (review) and the built argv of every action never contains `-login` in any case (`-LOGIN`, `+login`).
- C5 static audit: no `fs::read*`/`File::open` in the Steam adapter outside `guard.rs`; no Steam log or `config/` path named outside the guard.
- C6 symlink in the prefix: `Steam/config` as a link to a sentinel folder elsewhere → still never read.
Remove Steam (TD 2.3):
- R1 refuses (`busy`) during setup and (slice 3) while a Steam game starts or runs; T5/T5b on the page (VST-68).
- R2 path checks: `native/steam` a symlink → refused, target untouched; `state.json` missing → refused; `native/steam` a file → refused; nothing deleted in each.
- R3 a symlink inside the prefix pointing outside (to a sentinel folder) → the outside file survives byte-identical.
- R4 rename to `native/.steam-del-<time>` then delete; a crash leftover `.steam-del-*` is swept at the next remove or setup; the sweep never touches `native/pc/`, `native/steam`, a file named `.steam-del-x`, or the target of a `.steam-del-*` symlink (only the link goes).
- R5 two `.steam-del-` with the same second (two removes in one second): no clash, no error.
- R6 a fixture "Steam for Mac" folder (passed in as home) byte-identical after setup, open, remove (REQ-STEAM-11); `library.json` play time untouched.
- R7 removal order: shutdown → `wineserver -k` → `-w` (≤ 10 s) → rename; the freed bytes equal `steam_space()` before.
Quit hook (TD 4.5):
- Q1 `quit_step`: no Steam processes → exit at once (no 35 s wait, no `prevent_exit`); Steam running → prevent, hide, shutdown, exit; second `ExitRequested` let through; a third press while shutting down does not start a second shutdown.
- Q2 order with a recording runner: `steam.exe -shutdown` before `wineserver -k` (Steam prefix only), then `-w`; worst case bounded by 10 + 20 + 5 s with fake hung processes (fake clock, not wall time).
- Q3 quit during setup: the running step ends, marks kept, next setup resumes (REQ-STEAM-07).
- Q4 a Steam adopted from a crashed run (processes present, nothing started by this app) is still shut down at quit.
- Q5 the kill reaches only the Steam prefix: a fake game process of another prefix (`native/pc/x/prefix`) is untouched.
Supervisor: S1 `steam-state` only on change; S2 no Wine process spawned while idle over N ticks (recording runner: zero runs); S3 probe matches only `WINEPREFIX=<our prefix>` exactly (not a prefix that starts with it: `.../prefix2`), and both Windows `C:\...` and Unix `.../drive_c/...` program forms, case-insensitive.

### 1.4 Screen checks (slice 1) with the CDP probe
`probe-s1.mjs` measures VST-1..6, 8..17, 19..33, 63..67, 70..72 on the built page with the mock routes `#library,steam=notSetUp|stopped|working|engine40|signedOut|ready|failed-<kind>` (from the tests-first ui-shots test); 1280x800, 720x800, 400x800, 1280x500, 1280x1000, expanded and rail; screenshots to the scratchpad, compared by eye with `mockup/*.png` and the Engineer's `real/*.png`. VST-4, VST-12, VST-31 and VST-65 print the measured values for a manual judgement (colour mixes and gap lists). VST-7 is a component test (platform flag), VST-68 needs a busy mock route (T5/T5b) or a unit test, VST-18 and `setup-nospace` are deferred (not in S1). VST-33 is judged by the `aria-label` of the "…" button. The ui-shots judges `steamGroupProblems` skip VST-64 when the mock has no "Clean" button: if so, VST-64 is reported unrun unless the probe finds one.

### 1.5 Only at G-1 or on a real Steam run (slice 1)
R-1 (setup to the sign-in form, with Steam Guard or QR), the real first-start time vs `FIRST_START_LIMIT`, that the probe sees `steam.exe`/`steamwebhelper.exe` with `WINEPREFIX` in their environment (G-1 B2), that `winecfg /v win10` leaves `ProductName "Microsoft Windows 10"`, that the installer hash still matches ADR-009's pin (a changed Valve file gives SF2), Open Steam bringing the running window forward, R-4 (no process left, quit time ≤ 35 s, `real-r4-leftovers.sh`), R-5 (space freed), no account name in `steam.log` (`real-cred-sentinel.sh`, found/not found only). CD-029: slice 1 merges only after its PASS **and** G-1 items 1-2.

## 2. Slice 2 — Steam games in the library

### 2.1 Expected paths and checks
`crates/library/src/adapters/steam/manifest.rs`, `crates/library/data/steam_hidden.json`, `crates/core/src/{model.rs,steam.rs,service.rs}`, `src-tauri/src/{commands/steam.rs,steam_watch.rs}`, `ui/src/lib/{gameMenu.js,api.js,mock.js,homeInfo.js,steam.js}`, `ui/src/components/{Library.svelte,home/*}`. Checks: fmt; clippy + tests of core and library; clippy of play and runner (core dependents); `cargo test -p vuretro-library` with the manifest/steam filter for `steam_hidden.json` (data row); src-tauri clippy + payload tests (`GameView` JSON with and without `steam`); UI tests of `gameMenu`, `homeInfo`, Library and Home components that read the touched modules; `npm run build`; ui-shots `library:menu:steam-game` and the Library/Home scenarios showing a Steam game.

### 2.2 Traceability
| REQ | Cases |
|---|---|
| 12 detection, titles, partial, tools | Eng manifest tests (TD 10: N complete + first download + updating + 228980 + Dedicated Server, two libraries, duplicate, malformed, nesting); X: `fixtures/manifests/{mixed,flags,fuzz,traversal}` with `expect.json`; P: VST-55..57, VST-62b |
| 13 Remove = Steam's uninstall; entry leaves, play time stays | Eng service test (`steam_uninstall_game` → `Uninstall(appid)`, no file changed, `remove_one` never reached for a `steam:` key); X: tree hash of the Steam setup before/after; P: VST-58..62, T2 |
| 01 | VST-7 for the game menu on a non-mac flag |
| 23 | SR3 count follows `SteamStatus.games` |

### 2.3 Adversarial cases (manifest parser and library)
- Fuzz-ish corpus (`fixtures/manifests/fuzz`): unterminated quote, unbalanced braces, empty file, BOM, CRLF, escapes, `//` comments, upper-case keys (KeyValues keys are case-insensitive), 10 000-char and Unicode titles, missing/empty/duplicate `name`, binary garbage, depth 63 (parsed) and 65 (skipped), a file over 1 MiB (skipped), `SizeOnDisk` overflow and negative, app IDs `0`, `0010`, overflow, negative and text, `.acf.tmp`, an upper-case file name. Rule: no panic, the good manifest is still listed, each bad one skipped.
- `StateFlags` (`fixtures/manifests/flags`): each "updating" bit with bit 4 → listed, `playable:false`; bit 4 alone → playable; bits not in the TD list (`4|8`) → a question for the DE, not a guess.
- Hidden IDs: 228980 and the name rule (`Redistributable`, `Dedicated Server`, `SDK`); over-matching check ("SDK Hero") reported to the DE, not judged a defect by me.
- Traversal (`fixtures/manifests/traversal`): `installdir` of `..\..\..`, `../../`, absolute `C:\Windows`, `/Users`, empty, `.`, `..`; library folders `D:\Games`, `Z:\`, `C:\..\..\..`, UNC, Unix paths; `dosdevices/c:` as a link to `/` or `$HOME`. Nothing outside the prefix is read; such a game is not followed in slice 3 and "Show in folder" never opens outside the prefix.
- Key `steam:<appid>` (TD 10): `steam:`, `steam:0`, `steam:abc`, `steam:99999999999`, `steam: 1`, `STEAM:10`, `steam:+10`, `steam:010` → rejected or canonical; a ROM file literally named `steam_10.png` does not clash with the cover of `steam:10`.
- Every use case that opens `path` as a file skips `steam:` keys: remove, PC art, detect, patch, Wine tools, cover import (grep the diff for each `Path::new(&view.path)` use).
- Identity and play time: a game uninstalled then reinstalled keeps its play time, favorite, custom name; a `library.json` from before (no `steam:` keys) loads unchanged (no migration).
- `steam-games-changed`: fires once for a finished install (manifest rewrite), not on every tick; T3/T3b diff of keys.
- Performance: the ignored 200-manifest timing test run once (budget ≤ 20 ms added to `get_overview`).
- Probe VST-55..62b with `probe-s2.mjs --hash <mock route> --title <Steam game> --updating <updating game>`.

### 2.4 Only at G-1 or real
Real `appmanifest_*.acf`/`libraryfolders.vdf` format and `StateFlags` (G-1 B0), R-2 (a real installed game appears with its title), the real cost of `get_overview` with Steam games, Steam's own uninstall dialog appearing for `steam://uninstall/<appid>`.

## 3. Slice 3 — Play through Steam

### 3.1 Expected paths and checks
`crates/core/src/{steam.rs,ports.rs (GameProcess::ran_for),service.rs,service/steam.rs,quickexit.rs?}`, `crates/core/tests/service.rs`, `crates/library/src/adapters/steam/{client.rs,game.rs,probe.rs}`, `src-tauri/src/commands/{steam.rs,launch.rs}`, `ui/src/lib/{api.js,launchcard.js,quickExit.js,mock.js}`, `ui/src/components/{DownloadBanner.svelte,QuickExitCard.svelte,home/*}`. Checks: fmt; clippy + tests of core and library; clippy **and tests** of play and runner (they implement `GameProcess`, whose trait gains `ran_for`); src-tauri clippy + tests of `launch.rs` watch and Steam commands; UI tests of the wait card, launch card, quick-exit card and `api.launchGame` routing; `npm run build`; ui-shots `library:steam-wait` (W1, W2, W2b, W3), `home:steam-wait`, `library:steam-failed`, `library:quick-exit:steam-game` at 1280x800, 1000x640, 720x800 and Home 1920x1080; plus the PC-QUICKEXIT scenarios (regression of the shared card).

### 3.2 Traceability
| REQ | Cases |
|---|---|
| 15 Play once; start Steam; sign-in wait; timeouts | Eng follow-rule and service tests (TD 10: not Ready → `notReady`, signed out then in → proceeds, stop → `cancelled`); X: TC-S3-L1..L6; P: VST-34..49, 62c |
| 16 play time = the game's | Eng "10 min Steam + 30 min game = 30 min"; X: TC-S3-T1..T3 |
| 17 lock from Play to end; Steam idle is not a game | Eng lock tests; X: TC-S3-L1 |
| 18 follow the game, not the launcher | Eng "launcher ends at 1 s, game 20 min"; X: TC-S3-F1..F5 |
| 19 Stop ends only the game; no `wineserver -k` | Eng "Stop ends the game and not Steam"; X: TC-S3-K1..K4; static audit (no `ServerKill` on the game path) |
| 20 quick exit, Steam wording | Eng "quick exit at 4 s keyed `steam:<appid>`"; X: TC-S3-T2 boundary; P: VST-50..54 and the PC-QUICKEXIT VQ rerun (VST-53) |
| 24 play failures | UI mapping PF1-PF5, T12-T14; P: VST-50, 52, 70 |
| 26 a game running at quit ends with Steam | X: TC-S1-Q2 with a game process |
| 09 Ready via `reg query`, value never kept | Eng parser unit (drop value); X: TC-S3-C1 |

### 3.3 Adversarial cases (Play)
- L1 lock across every wait: during start, Ready wait (≤ 210 s), sign-in wait (≤ 600 s), game-start wait (≤ 180 s): another game's Play, a console game, Remove Steam, Set up Steam and Uninstall in Steam on this game are refused (PLAY-LOCK toast/T5); the lock lifts on each exit path (success end, Stop, each timeout, each `SteamIssue`, a panic in the adapter).
- L2 each limit with an injected clock: `notReady` at `READY_LIMIT`, `notSignedIn` at `SIGN_IN_LIMIT`, `gameDidNotStart` at `GAME_START_LIMIT`, `steamDidNotStart` when `steam.exe` is gone within `EARLY_END` (10 s) and not at 10 s + 1; lines L1→L2→L3 in that order, each once.
- L3 Stop in each wait → `cancelled`, no message, Play works again at once; whether a cancelled launch sends `game-exited` is checked against INTERFACE-SPEC (expected none, since no game started) and never more than once.
- L4 Steam already Ready → no `-silent` start, no L1 line; Steam running signed-out → L2 at once.
- L5 `play_steam_game` on: a key not installed (`notInstalled`, T12), updating (`playable:false` → refused, no launch), Steam not set up (`notSetUp`, T13), setup running (`busy`, T14).
- L6 `api.launchGame` routes only `steam:` keys to `play_steam_game`; a ROM path containing `steam:` elsewhere (`/roms/steam:10.sfc`) is not routed (prefix check, not `includes`).
- F1 a launcher that ends at 1 s while the game runs; a game that restarts itself (gap < `END_DEBOUNCE` 5 s) is one session; a gap of 5 s + ε ends it.
- F2 path matching by component: install dir `common/Game` must not match a process of `common/Game 2/` or `common/GameX/`; case-insensitive Windows and Unix forms.
- F3 traversal/empty `installdir` (slice 2 corpus): the follow rule must never treat Steam's own processes (`steam.exe`, `steamwebhelper.exe`) as the game; otherwise Stop would kill Steam (blocker if seen).
- F4 a process of another prefix running a same-named exe is not followed (prefix by `WINEPREFIX` equality).
- F5 the probe runs at most once per `FOLLOW_PROBE` (2 s) while `watch` polls every 100 ms (count probes with a fake).
- T1 `ran_for` = last seen − first seen; the 5 s debounce is not counted in play time.
- T2 quick-exit boundary through `ran_for`: 14 999 ms → quick exit (card, `game = steam:<appid>`), 15 000 ms → none (quickexit.rs: 14.999 s is quick, 15.000 s is not). Note the 2 s probe granularity (D5).
- T3 Steam alone 10 min then the game 30 min → 30 min to the game; Steam alone adds no time to any key and holds no lock.
- K1 Stop: SIGTERM to the game's PIDs, SIGKILL after 3 s, by PID only; Steam's PIDs never signalled; no `wineserver -k` (recording runner: zero `ServerKill` on the game path).
- K2 a PID reused between the probe and Stop (the re-check before the signal): a PID no longer under the install dir is not signalled.
- K3 Stop racing a natural end: `game-exited` exactly once.
- K4 the end of a Steam game never runs `wineserver -k` (PC-HANDOFF-1 must not apply to this path).
- C1 the `reg query` value (`ActiveUser`) is parsed, compared with 0 and dropped: not in `steam.log`, any payload, `state.json`; the query is bounded 5 s and a hung query is killed; never run while idle.
- Probe VST-34..54 and 62c with `probe-s3.mjs` (mock routes for W1/W2/W3, a fast start, a PF1 failure and a Steam quick exit, named by the handoff), including the card's appearance at 1000 ± 100 ms (VST-40/41, sampled every 20 ms) and reduced motion (VST-49).

### 3.4 Only at G-1 or real
`-applaunch` starting the game (G-1 item 4), `-silent` with a saved login, the real Ready and game-start times, that the game's process shows its program path and `WINEPREFIX` (G-1 B2), R-3 (5 min play ≈ 5 min, lock, Stop leaves Steam running), CPU budgets (≤ 0.1 % idle, ≤ 1 % in game), the overlay, SteamStub games, controllers.

## 4. Discrepancies found while planning (for the PM; none is a defect yet, nothing is built)
- D1 Stop setup: the screen spec says "Stop setup stops at once"; the TD checks a flag between steps and ends a running Wine step with `wineserver -k`. The engine download (219 MB, no Wine process) is not covered: Stop may wait for it. Owner: TA/Designer.
- D2 VST-3 asks the Steam row's height to equal "Install a Windows game…". On an older `main` build (e57ff12) that row measures 55.69 px high at 1280x800 (its text wraps to two lines, as the screen spec R-5 saw in the mockup), so a one-line "Set up Steam…" row (≈ 37 px) would fail VST-3 by construction. To re-measure on the handoff's base; if confirmed, the Designer restates VST-3 (same anatomy, height per line).
- D3 Remove Steam refuses a folder without `state.json`; a setup that fails before `state.json` is written would leave `native/steam/` that Remove refuses. Check when `state.json` is first written (DATA-DICTIONARY `created` = "when the setup started" suggests at the start).
- D4 Quick-exit accuracy: `ran_for` is measured with a 2 s probe, so a game that ends between about 15 and 17 s can be measured under 15 s and get the card. Accepted by design or not: TA.
- D5 The guard refuses Steam files by name: it must be case-insensitive (APFS) and must not refuse paths of the data folder or of a game whose folder is named `config`/`logs`. Test C1/C2.
- D6 Screen spec 12.3 (Steam quick-exit wording vs REQ-STEAM-20) is still open for the BA; I test VST-54 as written unless the BA changes it.
- D7 ADR-009's pin dates from 2026-12-21; if Valve has replaced `SteamSetup.exe`, the first real setup fails with SF2. Worth checking during G-1 (Domain expert), not by me.

## 5. What this plan cannot cover
- Windows and Linux builds (REQ-STEAM-01): only `cfg`-level tests and component tests with the platform flag; no build on another OS.
- Anything needing a signed-in Steam, Valve's servers or a real game: G-1 and R-1..R-5 with the stakeholder; the Tester cannot sign in.
- OS-level proof that a credential file was never opened (needs `fs_usage`/`dtruss` with root): covered instead by the guard tests, the static audit and the sentinel scans.
- Other Macs, other macOS versions, later Steam client builds (spec section 10).
