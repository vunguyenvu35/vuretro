---
id: HANDOFF-STEAM-1-slice2-r4
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice2.md; docs/03-design/reports/designer/2026-12-22-review-steam1-slice2.md; docs/08-implementation/reports/engineer/2026-12-22-plan-STEAM-1-slice2.md; docs/03-design/STEAM-1/tech-design.md (5, 7); docs/03-design/STEAM-1/screen-spec.md (2.5, 2.6, 9); INTERFACE-SPEC 2.8; DE Q-21
links: STEAM-1; branch feature/STEAM-1-slice2-library; CD-029
---
Role: engineer

# Handoff — STEAM-1 slice 2 (Steam games in the library) r4
- Branch: `feature/STEAM-1-slice2-library` (from `main` c0e7190), worktree `.claude/worktrees/eng-steam2`. Commits: r1 `7d30eab` (red) and `d82f873` (code), report `ba5c515`; r2 (section 6) red/green pairs `0e51423`/`a7f6754` (guard), `1d4c1b0`/`4b568f2` (Designer review), `d06ebf4`/`352b50b` (TA review), report `358ea8e`; r3 `d14baaa`/`5d47df4` (VST-62g), report `e8b7af8`; r4 `90504dc`/`f373f25` (D5b hard links), then this report (docs only). Environment run on: macOS 26 (Apple Silicon), one Mac.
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
- What G-1 must confirm (B0): the real `libraryfolders.vdf` and `appmanifest_*.acf` format (fixtures are hand-written, `fixtures/README.md`), `StateFlags` 4 = fully installed and the update bits, the hidden IDs 228980 / 250820 and the name words (Redistributable, Dedicated Server, SDK); whether 228980 gets a manifest; that `installdir` is a single folder name.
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
