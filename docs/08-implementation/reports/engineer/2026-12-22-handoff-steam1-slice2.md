---
id: HANDOFF-STEAM-1-slice2-r7
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice2.md; docs/03-design/reports/designer/2026-12-22-review-steam1-slice2.md; docs/08-implementation/reports/engineer/2026-12-22-plan-STEAM-1-slice2.md; docs/03-design/STEAM-1/tech-design.md (5, 7); docs/03-design/STEAM-1/screen-spec.md (2.5, 2.6, 9); INTERFACE-SPEC 2.8; DE Q-21; docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md (section 2)
links: STEAM-1; branch feature/STEAM-1-slice2-library; CD-029
---
Role: engineer

# Handoff — STEAM-1 slice 2 (Steam games in the library) r7
- Branch: `feature/STEAM-1-slice2-library` (from `main` c0e7190), worktree `.claude/worktrees/eng-steam2`. Commits: r1 `7d30eab` (red) and `d82f873` (code), report `ba5c515`; r2 (section 6) red/green pairs `0e51423`/`a7f6754` (guard), `1d4c1b0`/`4b568f2` (Designer review), `d06ebf4`/`352b50b` (TA review), report `358ea8e`; r3 `d14baaa`/`5d47df4` (VST-62g), report `e8b7af8`; r4 `90504dc`/`f373f25` (D5b hard links), report `6c04e83`; r5 `74515df` (G-1 real files, tests and fixtures only), report `3f5c775`; r6 merge of `main` `072cfff` = `e5af1dd`, red `ffdac92`, code `5176955` (reconciliation with slice 1, section 10), report `649aa9c`; r7 red `8348a54`, code `1f62722` (TA re-check S5, S6, timing ruling; section 11), then this report (docs only). Environment run on: macOS 26 (Apple Silicon), one Mac.
- Clean handoff (PRO-34): the head hash and the result of the scoped checks on a clean `git archive` extract are given in the Engineer's hand-back message (this report is part of that head).
- Not to be merged before slice 1 and gate G-1 (stakeholder, 2026-12-22).

## 1. Done (by requirement)
- REQ-STEAM-12: `vuretro-core::steam_library` (key `steam:<appid>`, `StateFlags` rule, not-a-game rule, `steam_views`); `GameView.source` / `GameView.steam {app_id, playable}`; `overview()` lists Steam games under PC (Windows), counted in the sidebar, with play time, favourite, tags and custom name kept under the key; `crates/library/data/steam_hidden.json`; adapter `adapters/steam/{vdf.rs, library.rs}` (KeyValues reader with 64-level and 1 MiB caps, library folders through `dosdevices`, manifests checked against their file name, `installdir` one plain folder name, links not followed). First downloads not listed; updating games listed with `playable: false` and locked on the page with U1.
- REQ-STEAM-13: `steam_uninstall_game {key}` (core use case, port method, command); vuretro deletes nothing; `remove_one` refuses `steam:` keys; a game gone from Steam leaves the list and keeps its record.
- `steam-games-changed`: `App::steam_games_tick` (stamp = newest mtime and count of manifests) and a watcher thread in the shell; a game appearing after the first look gets `added_at` (Home "New").
- Covers: `steam:<appid>` -> `covers/steam_<appid>.png` (test); no exe icon is asked for Steam keys.
- UI: SL1 sub-line, details and Home caption; the Steam menu (VST-58..61) and details buttons; Delete key = Uninstall in Steam; T2, T3/T3b, T10; "Show in folder" opens the install folder; mock `#steamgames`; ui-shots `library:menu:steam-game`, `library:menu:steam-updating`.

## 2. Commands (worktree root)
```sh
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check && (cd src-tauri && cargo fmt --all --check)
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root cargo test -p vuretro-library two_hundred -- --ignored   # timing budget, once
(cd src-tauri && CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/tauri cargo clippy --all-targets -- -D warnings && CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/tauri cargo test)
npm test && npm run build
node scripts/ui-shots.mjs --item STEAM-1 library:menu:steam-game library:menu:steam-updating library:details:steam-game library:details:steam-updating home:steam-game home:steam-updating
```
(`node_modules` was a link to the main checkout's for the UI runs; removed before the hand-off.)

## 3. Self-check results (not a PASS confirmation)
r2 (head of the hand-back):
- fmt (root and src-tauri): clean. Clippy `-D warnings`: clean for core, library, play, runner, src-tauri.
- Tests: core 85 + 4 + 123, library 531 (14 ignored, existing) + the timing test 1 (200 manifests, under 20 ms on this Mac), play 107, runner 72, src-tauri 15: all pass. UI `npm test` 678 pass; `npm run build` ok.
- ui-shots: the six Steam scenarios ok at 1280x800 (pictures in `docs/03-design/STEAM-1/real/`), 720x800 and 1000x640; the two Home ones also at 1920x1080 (other sizes in the scratchpad only). Rail (folded sidebar) not run.
- Red first: `7d30eab` built and failed on `todo!()` / "todo" (checked). One test was added with the code: the `pcIcons` Steam-key test.

## 4. Spec gaps, contradictions (expected values not changed)
- TD 5.4 says a Steam game has `blocked: None`; the screen spec (2.5, U1) wants the blocked look. The backend keeps `blocked` as for any Windows game; the page adds U1 (`withSteamLocks` in `api.overview`) for `steam.playable == false`. No contract change.
- The screen spec's per-game "Uninstall in Steam…" disable rule (this game starting or open) is enforced on the page only (TA ruling 5: accepted for slice 2; `busy` in the backend comes with slice 3). The page now tells the open game by its key (`app.playingPath`).
- The Delete-key toast on an open Steam game (`Close {title} first, then uninstall it in Steam.`, TA review S3) is my wording: the screen spec has no line for it. **For the Designer to confirm or replace.**
- `steam_uninstall_game` errors: `notMac`, `notSetUp`, `notInstalled`, `steamDidNotStart`, `other` (a subset of the 2.8 kinds, same wire form).

## 5. Not done, limitations, not verified
- Seams waiting for slice 1 (all marked `SEAM (slice 1)` in the code):
  1. `ports::SteamLibrary` (games, games_stamp, uninstall) is a separate trait; TD 7.3 puts these on `SteamHost`. On merge: move them there (or make `SteamLibrary` a supertrait) and let `SteamAdapter` answer both; `App.steam_library` then goes.
  2. `steam_library::UninstallIssue/UninstallKind` mirror slice 1's `SteamIssue/IssueKind` wire form; replace with `SteamIssue` (and `commands::steam_library::for_page` with slice 1's `commands::steam::for_page`).
  3. `SteamLibraryAdapter::uninstall` has no uninstaller until slice 1's command builder provides `steam.exe steam://uninstall/<appid>` (start Steam if needed); today it answers `other` and the page shows T10.
  4. The `steam-games-changed` thread (`spawn_games_watch`, every 10 s on macOS) goes once slice 1's supervisor calls `App::steam_games_tick` in its tick (10 s / 60 s).
  5. `api.openSteam` / `mock.open_steam` are also added by slice 1: keep one.
  6. `adapters/steam/mod.rs` is created here too: keep slice 1's and add `pub mod library; pub mod vdf;` outside its macOS-only parts; `adapters/mod.rs` declares `pub mod steam` here without the macOS `cfg` (slice 1 adds one): the reader is meant for every platform (TD section 1).
  7. Shared files touched additively: `ports.rs` (before `Machine`), `service.rs` (fields, `mod steam_library`, overview, `remove_one`), `crates/core/tests/service.rs` (after the removal test), `package.json` (test list), `api.js`, `mock.js`, `scripts/ui-shots.*`.
- What G-1 must confirm (B0): the real `libraryfolders.vdf` and `appmanifest_*.acf` format (r5: now confirmed and the fixtures replaced, section 9), `StateFlags` 4 = fully installed and the update bits, the hidden IDs 228980 / 250820 and the name words (Redistributable, Dedicated Server, SDK); whether 228980 gets a manifest; that `installdir` is a single folder name.
- Not verified: no real Steam folder was read, Wine and Steam were never started; the uninstall hand-off is untested end to end (no command yet); Linux and Windows builds not compiled here (the reader is plain std code; its dosdevices tests are Unix-only); the `#steamgames` mock route is new.
- Out of scope, seen while working (for the PM): none.

## 6. Fix round (r2)
- TA revision 2026-12-22 (tech design 4.2 "The guard", D5), relayed by the coordinator: every library read (`libraryfolders.vdf`, `appmanifest_*.acf`, and the listing of a library's `steamapps`) now goes through `guard::is_credential(path, steam_root)` before it is opened; `vdf::read_file` refuses a link as the last component. Tests first (red commit), then code.
- SEAM (slice 1): `adapters/steam/guard.rs` on this branch is a stub with slice 1's new signature, written to the TA's exact rule (case-folded components, `..` and relative paths refused, the four names and `ssfn*` anywhere, `config|userdata|logs` only as the first component under the Steam root), with the TA's examples as tests. On merge keep slice 1's `guard.rs`.
- New tests: a game folder (`installdir`) and a library folder named `config` or `logs` are still read; library folders at `<Steam root>/config`, `/USERDATA/123` and `/Logs` are neither read nor counted.
- Re-check: `cargo test -p vuretro-library adapters::steam` (20 pass, 1 ignored), clippy as in section 2.
- Designer review (`docs/03-design/reports/designer/2026-12-22-review-steam1-slice2.md`, screen spec revision 2026-12-22): VST-62d (no File row, no `steam:<digits>` text in the details panel) and VST-62e (no "Open Cores & BIOS" for a Steam game) through `showsFileRow` / `showsCoresButton` (unit tests) and measured on the page; new ui-shots `home:steam-game`, `home:steam-updating`, `library:details:steam-game`, `library:details:steam-updating` (`scripts/ui-shots.steam.mjs`). F-4 / VST-62f (uninstall `notSetUp` -> T13) left for the slice 1 merge, as instructed.
- TA conformance review (`docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice2.md`):
  - M1: `vdf::read_file(path, steam_root)` checks the guard before anything else; `library_dirs` drops folders the guard refuses; `steam_root` is the resolved Steam folder (test with the data folder reached through a linked parent).
  - M2: each library's `steamapps` and its `common` are resolved and must stay inside the resolved prefix (and pass the guard); a link out lists no game and counts no manifest (two tests).
  - S1: `MAX_SCAN` = 2 000 manifests per scan, all folders together (test).
  - S2: the adapter no longer re-reads the manifests to check the app; the use case does it once. The adapter test's `uninstall(999) -> notInstalled` assertion was removed for that reason (directed by the TA; the use-case test keeps the rule).
  - S3: Delete on the open Steam game shows a toast (wording above, to confirm).
  - S4: the watcher takes its first look at start instead of after 10 s.
  - `isOpen` compares keys (`playingPath`), test updated to the TA's rule.
  - M3 (Play on a Steam game before slice 3): not touched; stakeholder decision.
- Merge note: the TA's reconciliation table (review section 7) replaces section 5's seam list where they differ (one port on `SteamHost`, not a supertrait; one `guard.rs` with the D5 rule).

## 7. Round r3
- Tester r1: FAIL only on DEF-STEAM2-01, resolved by the Designer restating VST-61b to the Library only; no code change.
- VST-62g (screen spec 2.6 and 7, Designer's slice 3 review): `uninstallToast(issue, {game, settingUp})` answers `busy` with T5d ("Steam is being set up. Uninstall {title} when the setup has finished.") while the Steam state is `settingUp`, otherwise T5c; never T10. Test first (`d14baaa`), then code (`5d47df4`).
- SEAM (slice 1): the store passes `settingUp: false` because this branch has no Steam status; at merge it becomes `steam.status?.state === 'settingUp'` (slice 1's `steam.svelte.js`). The backend of this branch never answers `busy` (slice 3 adds it), so T5d/T5c-for-busy are reached only after the merges.
- F-4 (`notSetUp` -> T13) is still left for the slice 1 merge, as instructed.
- Checks for r3: `npm test` 679 pass, `npm run build` ok. Rust is unchanged since `358ea8e`; the Rust results are in section 3. The PRO-34 run on the r3 head is reported in the hand-back.

## 8. Round r4 (TA ruling D5b, hard links)
- Tech design 4.2 "Hard links (D5b)": on Unix `vdf::read_file` now refuses a regular file whose `nlink > 1`, read from `File::metadata()` of the opened file, next to the size cap (the symbolic-link refusal and the `take(MAX_BYTES + 1)` cap stay). Test first (`90504dc`, red at `read_file(&linked)`), then code (`f373f25`).
- Section 10 test `a_manifest_hard_linked_to_a_login_file_is_not_read_and_leaks_nothing` (unix): `steamapps/appmanifest_7.acf` hard-linked to a sentinel `config/loginusers.vdf` gives no game; the sentinel is in no game, `GameView` JSON, uninstall issue JSON or stamp; the normal `appmanifest_620.acf` is still read.
- Not covered: Windows (no nlink check there; Steam games are macOS-only in this slice); log output is checked only through the issue payload (the adapter writes no log of manifest text).
- Commands: `CARGO_TARGET_DIR=.../cargo-target/root CXXFLAGS=... cargo test -p vuretro-library hard_linked`; clippy as in section 2.
- Checks for r4: `cargo fmt --all --check` (root, src-tauri) clean; clippy `-D warnings` clean for core, library, play, runner, src-tauri; `cargo test -p vuretro-library` 532 pass, 14 ignored. UI unchanged since r3.

## 9. Round r5 (gate G-1 real files)
- Fixtures replaced by the real G-1 B0 files (`crates/library/src/adapters/steam/fixtures/`): `libraryfolders.vdf` (after install, `apps` values "0"), `libraryfolders_before_install.vdf` (empty `apps`), `appmanifest_480.acf` (Spacewar), `appmanifest_228980.acf` (redistributables). Byte for byte, except `LastOwner` and `contentid`, set to `"0"` before they entered the repository. The hand-written `appmanifest_620.acf` is removed; test manifests (Portal 2 and others) and the extra library folders are now built from the real files in test code (`manifest`, `portal_2`, `several_libraries`). Expected values unchanged (Portal 2 keeps its size `12800000000`).
- Account-value check: the four blanked values of the scratchpad copies (kept in a scratchpad pattern file, never printed) were searched with `git diff 6c04e83 | grep -c -F -f <patterns>` and `git grep -F -f <patterns> <tree>`: 0 matches in both.
- New tests, one per G-1 difference: (1) `the_real_g1_prefix_lists_spacewar_only_with_its_manifest_size` (size from `SizeOnDisk`, never the "0" of `apps`) and `the_real_libraryfolders_apps_hold_zeros_and_an_empty_apps_block_parses`; (2) `the_real_g1_files_parse_and_keys_are_found_whatever_their_case` (`Universe`) and `manifest_keys_are_read_whatever_their_case`; (3) the same vdf test: `InstallScripts`, `SharedDepots`, `MountedConfig`, empty `UserConfig {}` parse and are skipped; (4) `the_real_redistributables_manifest_is_read_but_never_a_game` (228980, `Steamworks Shared` with a space, `StateFlags 4`, hidden by ID and by name); (5) the real files have no `//` line (asserted) and parse; `before_any_install_the_real_prefix_lists_nothing`. Doubled backslashes give one backslash (`LauncherPath`, `path`).
- No code change was needed: the new tests passed on first run against the r4 code (tests-only commit `74515df`; not a red commit). The parser keeps accepting `//` comments (harmless).
- Exe name case (`SteamWorksExample.exe` vs `SteamworksExample.exe`): nothing in slice 2 matches program names; the game folder is `common/<installdir>`, and `installdir` matched the folder on disk at G-1.
- Checks for r5: `cargo fmt --all --check` clean; clippy `-D warnings` clean for core, library, play, runner; `cargo test -p vuretro-library` 538 pass, 14 ignored. src-tauri and UI unchanged since r4/r3.
- Not verified: one real game (Spacewar, an SDK sample) and one library folder; a second library folder, an update in progress (`StateFlags` 1026 was seen at G-1 but not copied) and a real game with a large `SizeOnDisk` were not recorded.

## 10. Round r6 (merge of main with slice 1, reconciliation)
- Merge commit `e5af1dd` (`git merge --no-ff 072cfff`, no rebase). Conflicts resolved:
  - `guard.rs`: one file. My D5 body (rules 1-5), slice 1's `read_text`/`read_bytes`, and `read_single_link` (the D5b manifest reader moved from `vdf::read_file` into the guard, so slice 1's "no read outside guard.rs" test holds). My guard tests kept; slice 1's guard tests stay in `steam/tests.rs`.
  - `adapters::steam` is declared on every platform. In `steam/mod.rs`, slice 1's submodules and items carry `#[cfg(target_os = "macos")]`; `guard`, `vdf` and `library` are ungated.
  - `scripts/ui-shots.steam.mjs` is slice 1's runner; mine moved to `scripts/ui-shots.steamgames.mjs`.
  - In `crates/core/tests/service.rs` the slice 2 fakes were renamed `FakeSteamLib`/`SteamLibWorld`.
  - Slice 1's two scan tests (`no_file_of_the_steam_path_is_read_anywhere_but_through_the_guard`, `the_helpers_outside_the_steam_folder_are_the_known_ones`) now skip folders (`fixtures/`) and a file's own `#[cfg(test)] mod tests`. Their lists and expected results are unchanged.
- Seams replaced (TA conformance slice 2, section 3 rulings 1-5 and section 7):
  - `SteamLibrary`, `App.steam_library`, `with_steam_library` and `SteamLibraryAdapter` are deleted. `games`, `games_stamp` and `uninstall` are on `SteamHost` with default bodies (`Vec::new()`, `None`, `notMac`).
  - `SteamAdapter` answers them with `library::read_games`/`games_stamp`, and `uninstall` with `steam.exe steam://uninstall/<appid>` through slice 1's command builder (`start_with`, shared with Open Steam). It gives `notSetUp` without `steam.exe` or the engine, and `steamDidNotStart` with the log.
  - `UninstallKind`/`UninstallIssue` are replaced by `SteamIssue`/`IssueKind`; `for_page` is slice 1's.
  - `spawn_games_watch` and `LOOK_EVERY` are deleted. Slice 1's `steam::watch` calls `steam_games_tick` before `steam_tick` and emits `steam-games-changed`. `GAMES_CHANGED` stays in `commands/steam_library.rs`.
  - `SteamStatus.games` is the count of listed games (in `App::steam_status`).
  - UI:
    - one `openSteam`: slice 1's `steam.svelte.js`, used by Home and Library; the store copy and the duplicate `api.openSteam` are gone;
    - VST-62f: `notSetUp` gives T13 (info);
    - VST-62g: `settingUp` = `steam.running || steam.status?.state === 'settingUp'`;
    - the mock with `#steamgames` has Steam `stopped` and `games` = 2.
- New tests (red `ffdac92`):
  - core `steams_status_counts_the_games_the_library_lists`;
  - adapter (macOS, `steam/tests.rs`): `the_steam_adapter_lists_the_games_of_its_setup_and_their_stamp`, `uninstall_hands_steam_its_uninstall_link_and_changes_no_file`, `uninstall_says_when_steam_is_not_set_up_or_did_not_start`, `a_hard_linked_manifest_reaches_no_game_issue_or_log_of_the_adapter`;
  - UI: VST-62f, VST-62g wiring, one Open Steam.
- Moved tests: the `SteamLibraryAdapter` tests and the adapter part of the hard-link test moved to the adapter tests above. The `uninstall(...) -> other` test was removed with the stub it covered.
- Checks (r6 code `5176955`, before this report):
  - `cargo fmt --all --check` (root, src-tauri): clean.
  - clippy `-D warnings`: core, library, play, runner, src-tauri, clean.
  - Rust tests: core 100+4+134, library 578 (14 ignored), play 107, runner 72 (1 ignored), src-tauri 18.
  - `npm test`: 707 pass. `npm run build`: ok.
  - ui-shots (`--item STEAM-1`, at 1280x800 and 720x800), all ok with no page error. Slice 2: `library:menu:steam-game|steam-updating`, `library:details:steam-game|steam-updating`, `home:steam-game|steam-updating`. Slice 1: `library:menu:steam-setup|steam-open`, `steam:intro|working|engine|signin|ready|failed`, `settings:data:steam|steam-confirm`. Also `home:open` and `home:pad`.
  - The six slice 2 pictures in `docs/03-design/STEAM-1/real/` are refreshed from the 1280x800 run; only the two Home pictures changed.
- Timing test `two_hundred_manifests_are_read_within_twenty_milliseconds` (ignored, run on demand):
  - **fails in a debug build at about 22 ms** (3 runs: 22.2, 22.0, 22.0 ms);
  - **passes in a release build** (`cargo test --release -p vuretro-library two_hundred_manifests -- --ignored`).
  - Probable cause: since r5 the test manifests are real-shaped (about 900 bytes instead of about 200), and since r4 each read opens the file and reads its metadata once more (D5b). The expected value is unchanged. Which build the 20 ms budget (TD 9) applies to is for the TA.
- Not verified:
  - the supervisor's games tick and the `steam-games-changed` event in the running app (the watch thread has no unit test; the tick's rules are covered in core);
  - Uninstall in Steam against a real Steam (G-1 did not run `steam://uninstall`);
  - Windows and Linux builds of `adapters::steam` with the gating (built and run on macOS only).

## 11. Round r7 (TA reconciliation re-check: S5, S6, timing ruling)
- S5 (`guard.rs`): `read_single_link` now looks (`symlink_metadata`), then `read_after_look` opens the file and refuses it when the opened file's device and inode differ from the look's. A link or another file swapped in between is refused. The existing checks (regular file, size cap, `nlink == 1` on Unix) are kept. Elsewhere than Unix, `same_file` is `true`: there is no portable dev/ino. Test `a_file_swapped_in_after_the_look_is_refused` (unix) simulates the swap: the look is taken, then the manifest is replaced by a link to `config/loginusers.vdf`, or by another regular file, so the read is refused. A plain manifest is still read.
- S6 (`steam/tests.rs`): (a) `code_of(name, text)` asserts that the `#[cfg(test)] mod tests` is the file's last item (only its closing `}` at column 0 after it). (b) `steam_sources()` walks subfolders and skips only `fixtures/`. Both source scans use it; their lists and expected results are unchanged. New test `the_scans_see_subfolders_and_only_skip_fixtures` covers both, including a file with code after its test module.
- Timing ruling (tech design 9): `two_hundred_manifests_are_read_within_twenty_milliseconds` asserts at most 20 ms under `cfg!(not(debug_assertions))` and at most 60 ms in debug, and prints the value. Run by exact name: debug 14.9 ms (budget 60 ms), pass; release 6.3 ms (budget 20 ms), pass.
- Commands (worktree root, `CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"`):
  - `cargo test [--release] -p vuretro-library --lib -- --ignored --exact adapters::steam::library::tests::two_hundred_manifests_are_read_within_twenty_milliseconds --nocapture`
  - `cargo test -p vuretro-library steam`
- Checks for r7 (code `1f62722`; the PRO-34 run on the clean extract of the head is in the hand-back):
  - `cargo fmt --all --check` (root, src-tauri): clean.
  - clippy `-D warnings` for library, play, runner and src-tauri: clean.
  - Tests: library 580 (14 ignored).
  - No UI change: no npm run.
- Not verified: the swap check against a real race (simulated by a stale look). Builds other than macOS.
