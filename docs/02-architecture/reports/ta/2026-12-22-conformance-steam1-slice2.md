---
id: TA-REVIEW-STEAM-1-S2
status: draft
date: 2026-12-22
author-role: ta
sources: >
  git -C .claude/worktrees/eng-steam2 diff c0e7190..ba5c515 (branch feature/STEAM-1-slice2-library, head ba5c515),
  plus the uncommitted work in that worktree as seen on 2026-12-22 (guard.rs new, library.rs and mod.rs modified);
  docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice2.md and 2026-12-22-plan-STEAM-1-slice2.md (worktree);
  docs/03-design/STEAM-1/tech-design.md (main checkout, incl. "Revision 2026-12-22", D5 guard rule 4.2);
  docs/03-design/STEAM-1/screen-spec.md (2.5, 2.6, line 90, U1); ADR-008, ADR-010; INTERFACE-SPEC 2.8;
  DATA-DICTIONARY 12.6; SECURITY-PRIVACY 7; for the merge note, slice 1 at .claude/worktrees/eng-steam1 (head a42c53a and its uncommitted guard.rs).
  Nothing was built or run for this review; code was read only.
links: STEAM-1 (docs/04-wbs/backlog.md); CD-029; TA-REVIEW-STEAM-1-S1 (2026-12-22-conformance-steam1-slice1.md)
---
Role: ta

# Conformance review: STEAM-1 slice 2 (Steam games in the library)

This note lists deviations from the design and the contracts. It is not a PASS and not a merge decision; the Tester and the PM own those. Paths are relative to the worktree `.claude/worktrees/eng-steam2`. Line numbers are for head `ba5c515` unless "(WIP)" is written.

## 1. Summary

| Area | Verdict |
|---|---|
| Contracts (INTERFACE-SPEC 2.8, `GameView.source/steam`, `steam_uninstall_game`, `steam-games-changed`) | conform: same names and wire form; no new field, command or event |
| Stored data (DATA-DICTIONARY 12.6, `library.json` `steam:<appid>` keys) | conform: no format change, no migration |
| VDF reader bounds (64 levels, 1 MiB) | conform |
| Library folders through `dosdevices` | conform |
| `installdir` one plain component | conform |
| Links not followed | **partly**: the last component is checked; the intermediate folders `steamapps` and `common` are followed (M2) |
| Uninstall deletes nothing | conform |
| Reads through the D5 guard | **not at `ba5c515`**; in progress in the worktree (M1) |
| Play on a Steam game before slice 3 | **gap**: it reaches `launch_game` as if it were a file (M3) |

## 2. Must-fix (before merge)

**M1. Not every read goes through the guard yet (TD 4.2 "The guard", D5; SECURITY-PRIVACY 7).**
At `ba5c515`, `vdf::read_file` (`crates/library/src/adapters/steam/vdf.rs:190-206`) and `manifest_files` (`library.rs:173-183`, `fs::read_dir`) open paths without `guard::is_credential`. A `libraryfolders.vdf` entry such as `C:\Program Files (x86)\Steam\config` or `...\Steam\userdata\123` resolves inside the prefix (`windows_to_unix`, `library.rs:56-80`). That makes the reader list a folder under `Steam/config/` or `Steam/userdata/` and open the `appmanifest_*.acf` files there. The manifest name filter keeps the credential files themselves out, but it still breaks "never opens anything under `Steam/config/` or `Steam/userdata/`".

The worktree has work in progress (uncommitted) toward this:
- `adapters/steam/guard.rs`: implements rules 1-5 exactly as the TD gives them. It already passes the TD 10 examples.
- `library.rs` (WIP): two new tests. `a_game_or_library_folder_named_config_or_logs_is_still_read` and `nothing_under_the_steam_roots_config_userdata_or_logs_is_read` are red, because there is no call site yet.

To close M1:
1. `vdf::read_file` takes `steam_root` and refuses with `guard::is_credential` before `symlink_metadata`. Keep its own 1 MiB cap and link refusal. Do not route through slice 1's `guard::read_text` (16 MiB cap, no link check).
2. `library_dirs` drops every library folder that `is_credential(dir, steam_root)` refuses, so `games_stamp` does not count it either (the WIP test expects `(0, 0)`).
3. Pass `steam_root` in the **same form** as the paths it is compared with. `library_dirs` canonicalises the library paths, so the root must be `fs::canonicalize(steam_dir(prefix))` (already computed at `library.rs:88`). A non-canonical root never matches rule 4. The guard then **fails open** without any error: on macOS `/var` → `/private/var`, and any data folder reached through a link differs the same way. Add one test with the data folder reached through a symlinked parent.

**M2. Intermediate links are followed (TD 5.1, "anything that does not resolve inside the prefix is skipped"; core doc `steam_library.rs:90`, "always inside the Steam prefix").**
- `manifest_files` lists `library.join("steamapps")` (`library.rs:174`). If `steamapps` is a link to a folder outside the prefix, the manifests there are read.
- `read_games` builds `install_dir = library/steamapps/common/<installdir>` (`library.rs:203-206`) and checks only the last component for a link (`:208`). If `common` is a link, a game folder outside the prefix is listed.

Today `install_dir` feeds "Show in folder" (`src-tauri/src/commands/library.rs:72-79`). In slice 3 it becomes the folder that decides which processes are "the game" and are ended by Stop (TD 6.3), so it must stay inside the prefix. Fix: canonicalise `library/steamapps` and `.../common` (or refuse them when `symlink_metadata` says link), and require `starts_with(root)`. Add tests for "`steamapps` is a link out → no games, no stamp" and "`common` is a link out → no games". The handoff's claim "links not followed" is true only after this fix.

**M3. Play on a playable Steam game before slice 3 (INTERFACE-SPEC 2.8: "code that opens `path` as a file must skip `steam:` keys").**
The tile, the details Play, Home Play and the menu Play row are enabled for `steam.playable == true`. The page calls `api.launchGame('steam:620')` (`ui/src/lib/store.svelte.js:531`), which goes to `App::launch_game`. There `detect_system` runs on the key as if it were a file (`crates/core/src/service.rs:1638-1640`) and the person gets a raw toast "unknown system for this file". `play_steam_game` and the routing in `api.launchGame` are slice 3 (TD 7.1, 12). This is a release-order question for the PM:

| Option | What | Cost | Risk |
|---|---|---|---|
| A (recommended) | Slice 2 goes to `main` only together with or after slice 3 (2 → 3 merged back to back, no release in between) | none in code | slice 2 waits for slice 3 and G-1 items 3-4 |
| B | Slice 2 adds a guard: `launch_game` refuses `steam:` keys before `detect_system`, the same way `remove_one` does (`service.rs:1426-1429`); the page shows a line the Designer writes | small code; one new string from the Designer | an interim message that slice 3 removes |
| C | Slice 2 locks every Steam game on the page until slice 3 (`withSteamLocks` with a Designer reason) | small | the library shows games that can never be played; it reads like a defect |

Under any option, slice 3 must route `steam:` keys away from `launch_game` in the backend too, not only in `api.js`.

## 3. Rulings on the Engineer's seams and gaps

| # | Seam / gap | Ruling | Condition |
|---|---|---|---|
| 1 | Separate `ports::SteamLibrary` (`crates/core/src/ports.rs:389-412`) vs methods on `SteamHost` | **Accepted on the branch; at merge, one port.** Move `games`, `games_stamp` and `uninstall` onto `SteamHost` (TD 7.3, ADR-010), with the same default bodies (`Vec::new()`, `None`, `Err(SteamIssue::new(IssueKind::NotMac))`). Delete `SteamLibrary`, `App.steam_library` (`service.rs:303-304`) and `with_steam_library`. `service/steam_library.rs` then reads `self.steam`. Not a supertrait: two `Option` fields on `App` could disagree (Steam present, library absent), and fakes would have to implement two traits. | Slice 1's `SteamAdapter` implements the three methods with the free functions of `library.rs` (`read_games`, `games_stamp`). `SteamLibraryAdapter` goes. Slice 1's `SteamStatus.games` (hard-coded `0` at slice 1 `adapters/steam/mod.rs:231`) becomes the count of `games()` (TD 7.1). |
| 2 | `UninstallIssue`/`UninstallKind` mirror `SteamIssue` (`crates/core/src/steam_library.rs:151-182`) | **Accepted on the branch; replaced at merge** by `crate::steam::SteamIssue` / `IssueKind`. The wire form is the same (`{kind, log, logShown}`, camelCase; test at `steam_library.rs:353-360`). Using a subset of kinds is fine: the enum is closed and slice 1's is a superset. `commands::steam_library::for_page` gives way to slice 1's `commands::steam::for_page`. | `uninstallToast` (`ui/src/lib/steamGames.js:52-56`) shows T10 for any kind other than `notInstalled`/`cancelled`. Once `busy` can come back (slice 3, row 5), it needs its own text (the Designer's), not T10. |
| 3 | The temporary 10 s watcher thread (`src-tauri/src/commands/steam_library.rs:44-51`, started at `main.rs:133`) | **Accepted on the branch only; it must not reach `main`.** At merge, slice 1's supervisor loop (slice 1 `src-tauri/src/commands/steam.rs:119-131`) calls `core.steam_games_tick()` on every tick and emits `steam-games-changed` when it returns `true`. The thread and `LOOK_EVERY` are deleted. The cost of the interim thread is inside the idle budget of TD 9: when set up, one parse of `libraryfolders.vdf` and one `stat` per manifest every 10 s, no Wine process. But it runs even when Steam is stopped, where the TD wants 60 s. | `steam_games_tick` is idempotent under its mutex (`service/steam_library.rs:62-84`), so a double tick during reconciliation cannot send the event twice for one change. Still, keep one loop. |
| 4 | Updating lock done on the page (`withSteamLocks`, `ui/src/lib/api.js:20`, `steamGames.js:25-29`) while the backend sends `blocked` as for any Windows game | **Accepted, no contract change.** INTERFACE-SPEC 2.8 gives the page `steam.playable` to decide from, and TD 5.4 leaves the look to the Designer, who chose U1. `steam_views` takes `blocked` from the Windows system (`steam_library.rs:134`), the same way `game_views` does. That is right: the TD's "`blocked: None`" meant "no Steam-specific reason". I will reword TD 5.4 to say so. | Slice 3: `play_steam_game` must **refuse in the backend** a key whose game is not `playable` (recommended kind: `busy`; no new kind). The backend must not depend on the page lock. |
| 5 | "Disabled while this game is starting or open" only on the page (`Library.svelte:189, 234, 495`; `steamGames.js:45-50`) | **Accepted for slice 2.** vuretro deletes nothing, and Steam owns the uninstall dialog (D-Q04), so the page-only rule puts no data at risk. Until slice 3 no Steam game can be "open" through vuretro. | Slice 3: once `play_steam_game` holds the playing slot with the key, `steam_uninstall_game` answers `busy` in the backend for that key. `isOpen` compares by key, not by title (`steamGames.js:47`): two games with the same title would block each other. |

## 4. Checks asked for, verified by reading

| Point | Where | Result |
|---|---|---|
| VDF depth ≤ 64 | `vdf.rs:12, 72-96`: an explicit stack (no recursion), checked before push (`:87-89`); tests at the cap, at cap + 1, and 200 000 levels (`:266-283`) | conform |
| VDF size ≤ 1 MiB | `vdf.rs:14, 190-206`: `symlink_metadata` length, then `take(MAX_BYTES + 1)` against growth between the check and the read; test `:285-315` | conform |
| Malformed = skipped, not fatal | `parse` returns `Err` (no panic paths seen); `read_file` → `None`; `read_manifest` → `None` | conform |
| Library folder through `dosdevices` | `library.rs:56-80`: drive letter → `prefix/dosdevices/<l>:` canonicalised; `..` refused, NUL refused; result canonicalised; `starts_with(canonical prefix)` and `is_dir`. A missing `z:` cannot resolve; a link out is refused (test `:403-421`) | conform |
| `installdir` one component | `library.rs:114-122`: no `/ \ : NUL`, exactly one `Component::Normal` (so `.`, `..`, absolute and drive forms are refused); test `:378-402` | conform |
| Manifest app ID = file name | `library.rs:137-143, 161-170` (no leading zero, via `parse_key`) | conform |
| No link following | manifest files: yes (`vdf.rs:191-193`); game folder as last component: yes (`library.rs:207-210`); `steamapps`, `common`: **no** | M2 |
| Uninstall deletes nothing | adapter `library.rs:287-298` only calls the injected hand-over; `remove_one` refuses `steam:` keys (`service.rs:1426-1429`); test with a before/after snapshot of the prefix (`library.rs` test `uninstall_hands_the_app_to_steam_and_changes_no_file`) | conform |
| D5 guard on reads | `ba5c515`: none. WIP `guard.rs` conforms to rules 1-5, with no call site yet | M1 |
| Non-macOS | `main.rs:74-80`: the library adapter is registered on macOS only; elsewhere `steam_uninstall_game` answers `notMac` (`service/steam_library.rs:49-52`), and there are no Steam rows | conform (TD 7.1) |
| Pure core | `crates/core/src/steam_library.rs`: no I/O, so `core_is_pure` holds | conform |
| Perf budget (TD 9, ≤ 20 ms / 200 manifests) | ignored timing test `two_hundred_manifests_are_read_within_twenty_milliseconds`; the Engineer reports it passing on one Mac. Not run by me | to be run once by the Tester |

## 5. Should-fix

- **S1. No total read bound per scan.** `MAX_MANIFESTS` is 10 000 **per library folder** (`library.rs:24, 180`), and each file may be 1 MiB, so a hostile or broken prefix could make every `get_overview` read gigabytes. Add a total cap per scan (for example 2 000 manifests, or 64 MiB summed across folders). Steam libraries of more than a few hundred apps are rare (opinion). Likelihood is low, because only Windows programs in the person's own prefix can write there.
- **S2. Uninstall reads all manifests twice:** `service/steam_library.rs:53-56` and again in the adapter at `library.rs:291`. After merge, keep the check in the use case only.
- **S3. The Delete key on an open Steam game does nothing and says nothing** (`Library.svelte:189`). Screen spec line 90 says "Blocked cases answer a press with one plain toast; never a silently disabled button". This is the Designer's and the Tester's to judge, raised here only because the rule is in the spec.
- **S4. Games that appear before the first tick get no "New" date.** The first `steam_games_tick` only learns what is there (`service/steam_library.rs:67-79`) and runs 10 s after start, so a game that finishes installing in those first seconds gets no `added_at`. Acceptable for slice 2. It goes away if the first look is taken at start (slice 1's first probe, TD 4.4).

## 6. Accepted deviations (no change asked)

- The pure rules live in a new `vuretro_core::steam_library` instead of `core::steam` (TD 1). They stay a sibling module after merge. `SteamGame` (used by `SteamHost`) stays there.
- The adapter files are `vdf.rs` and `library.rs` instead of `manifest.rs` (TD 1).
- The reader declares `pub mod steam` without a macOS `cfg` (TD 1: the manifest reader is for every platform). See the merge note for the clash with slice 1.
- `steam_hidden.json` adds the Linux runtime IDs at no cost (TD 5.1 allows it).
- The sidebar count includes Steam games (`service.rs:723-728`): consistent with "listed among the Windows games".
- `steam_uninstall_game` uses a subset of the `SteamIssue` kinds (handoff 4): fine for a closed enum.

Follow-ups that are mine (TA), not the Engineer's: reword TD 5.4 (`blocked` follows the Windows system); add `crates/library/data/steam_hidden.json` to DATA-DICTIONARY's data-file list at slice 4 ("as built").

## 7. Merge-order note (reconciling with slice 1)

Order: slice 1 (after G-1 items 1-2 and its PASS) → slice 2 (after M1-M2 and the reconciliation below, and the M3 decision) → slice 3. Slice 2 has been handed over, so do not rebase it. Merge `main` (with slice 1) into `feature/STEAM-1-slice2-library` in one reconciliation commit by the Engineer, then hand off again for the Tester's scoped checks of both slices' areas.

| Shared file | Reconciliation |
|---|---|
| `crates/core/src/ports.rs` | delete `SteamLibrary`; add `games`, `games_stamp`, `uninstall(app_id) -> Result<(), SteamIssue>` to `SteamHost` with default bodies (ruling 1) |
| `crates/core/src/steam_library.rs` | delete `UninstallKind`, `UninstallIssue` and their test; keep the rest |
| `crates/core/src/service.rs`, `service/steam_library.rs` | delete the `steam_library` field and `with_steam_library`; use slice 1's `steam` field; keep `steam_seen`, `steam_games_tick`, `steam_game_dir`, the `overview` merge and the `remove_one` refusal; return `SteamIssue` |
| `crates/core/tests/service.rs` | slice 2's `FakeSteam` implements `SteamHost` (only the three methods; the rest default) |
| `crates/library/src/adapters/mod.rs` | slice 1 gates `pub mod steam` and its `pub use` on macOS (slice 1 `adapters/mod.rs:23, 41`). Declare `pub mod steam;` on every platform, and move the macOS `cfg` inside `steam/mod.rs` onto slice 1's submodules (`client`, `command`, `probe`, `real`, `remove`, `setup`, `log`, `SteamAdapter`). `guard`, `vdf` and `library` stay ungated. Drop `pub use steam::library::SteamLibraryAdapter` |
| `crates/library/src/adapters/steam/mod.rs` | keep slice 1's; add `pub mod library; pub mod vdf;`; one `guard` |
| `crates/library/src/adapters/steam/guard.rs` | **one file**, whose body implements D5 rules 1-5. Slice 2's WIP copy does; slice 1's head and WIP do not yet (old "`steam` + folder anywhere" pair rule, no `..`/relative refusal, no `localconfig.vdf`, no link refusal in `read_bytes`; see TA-REVIEW-STEAM-1-S1 finding 5). Whichever slice lands the rule first, the other takes it unchanged; the TD 10 D5 test list is the acceptance |
| `library.rs` uninstaller | replace the injected `Uninstaller` closure with slice 1's command builder and client: start Steam if needed, then `steam.exe steam://uninstall/<appid>`, `steamDidNotStart` on failure (TD 7.1) |
| `src-tauri/src/main.rs` | delete `with_steam_library(...)` (`:74-80`) and `spawn_games_watch` (`:132-134`); slice 1's `with_steam(SteamAdapter)` and `commands::steam::watch` remain; register `steam_uninstall_game` once |
| `src-tauri/src/commands/steam_library.rs` | delete `spawn_games_watch`, `LOOK_EVERY` and `for_page`; the command may move into `commands/steam.rs`; keep the `GAMES_CHANGED` constant in one place |
| `src-tauri/src/commands/steam.rs` (slice 1) | in `watch`, after `steam_tick`, call `core.steam_games_tick()` and emit `steam-games-changed` on `true` (ruling 3) |
| `ui/src/lib/api.js` | one `openSteam` (slice 1's, line 113 there); keep `overview` → `withSteamLocks`, `steamUninstallGame`, `onSteamGamesChanged` |
| `ui/src/lib/mock.js` | delete slice 2's `mock.open_steam = mock.open_steam ?? ...`. The routes do not clash (`#steamgames` vs slice 1's `/steam=([\w-]+)/`). With `#steamgames`, the mock's `SteamStatus.games` should equal `MOCK_STEAM_GAMES.length` |
| `package.json` (test list), `scripts/ui-shots.*` | union of both slices' entries |

After the reconciliation, the scoped checks the Tester derives from `git diff --name-only`: fmt; clippy and tests of `vuretro-core`, `vuretro-library` and their direct dependents (`vuretro-play`, `vuretro-runner`, `src-tauri`); the ignored 200-manifest timing test once; the touched UI tests; `npm run build`; the ui-shots of both slices. G-1 B0 must still confirm the real manifest format, `StateFlags` and the hidden IDs (handoff 5) before slice 2 is merged.

## Not verified

- Nothing was compiled, run or tested for this review. Every statement comes from reading code at `ba5c515`, the uncommitted files in `eng-steam2`, and slice 1 at `a42c53a` plus its uncommitted `guard.rs`.
- The WIP state of both worktrees may have moved since it was read. M1 and the guard row of the merge note must be re-checked against the next handoff.
- I did not check whether `detect_system` could ever accept a `steam:` key in some `rom_dir` setup. M3 assumes it returns `None`, which gives the raw error.
- The real Steam file formats are unseen (fixtures are hand-written); the timing test was not run by me.

## Reconciliation re-check (r6: head `649aa9c`, merge `e5af1dd`, code `5176955`; handoff section 10)

I read the code at `5176955` and compiled and ran nothing. Paths are relative to `.claude/worktrees/eng-steam2`. The merge was a merge of `main`, not a rebase, as section 7 asked. This is not a PASS.

### Against the section 7 table and the section 3 rulings

| Row / ruling | Seen | Verdict |
|---|---|---|
| Ruling 1: one port. `SteamLibrary`, `App.steam_library`, `with_steam_library` and `SteamLibraryAdapter` are gone; `games`, `games_stamp` and `uninstall` are on `SteamHost` with default bodies | `crates/core/src/ports.rs:483-495`. A grep of `crates/`, `src-tauri/src` and `ui/src` finds none of the old names | conform |
| Ruling 1: `SteamStatus.games` is the count of listed games | `App::steam_status` (handoff 10); test `steams_status_counts_the_games_the_library_lists` | conform |
| Ruling 2: `UninstallIssue` and `UninstallKind` replaced by `SteamIssue` and `IssueKind`; slice 1's `for_page` | grep finds none of the old names | conform |
| Ruling 3: one supervisor loop. The temporary watcher thread and `LOOK_EVERY` are gone | `src-tauri/src/commands/steam.rs:133-136`: `steam_games_tick()` emits `steam-games-changed` on `true`, then `steam_tick()`. The order differs from my row (games first); that is harmless, because the two are independent and each emits only on a change | conform |
| Ruling 4: updating games locked on the page; the backend refusal is slice 3's | unchanged; slice 3 refuses with `busy` | conform |
| Ruling 5: uninstall `busy` while the game is open | still a slice 3 merge row (`steam_game_open(key)`) | open, as planned |
| `adapters/mod.rs`: `pub mod steam` on every platform; `SteamAdapter` re-export gated | `adapters/mod.rs:23, 40-41` | conform |
| `steam/mod.rs`: slice 1's submodules gated on macOS; `guard`, `vdf` and `library` ungated | `steam/mod.rs:15-17` ungated; `:19-273` gated | conform. Not built on Windows or Linux (handoff 10, "Not verified") |
| One `guard.rs` with D5 rules 1-5 | one file, with slice 2's D5 body, slice 1's readers and `read_single_link` (`guard.rs:95-116`) | conform (S5 below) |
| Uninstaller through slice 1's builder: `steam.exe steam://uninstall/<appid>`, `notSetUp` without Steam or the engine, `steamDidNotStart` with the log | `SteamAdapter::uninstall` through `start_with` (handoff 10); tests `uninstall_hands_steam_its_uninstall_link_and_changes_no_file` and `uninstall_says_when_steam_is_not_set_up_or_did_not_start` | conform. Asking a not-running Steam directly with the URL is the same as "start it if needed, then hand over" (TD 7.1). `steam://uninstall` itself was never tried against a real Steam |
| `main.rs`: one `with_steam(SteamAdapter)`; slice 2's wiring gone | handoff 10; no `with_steam_library` left | conform |
| UI: one `openSteam` (slice 1's `steam.svelte.js`); mock `#steamgames` with `games` = 2 | handoff 10 | conform. I did not read the UI files themselves |
| `package.json` and `ui-shots` union | `scripts/ui-shots.steamgames.mjs` is separate from slice 1's `ui-shots.steam.mjs`; both run (handoff 10) | conform |
| Library reads go through the guard with the **canonical** Steam root (M1 item 3) | `library.rs:95, 114, 183-184` compare against `fs::canonicalize(steam_dir(prefix))`. `steam_root` (`:58`) falls back to the non-canonical path only when the folder does not exist, and then there is nothing to read | conform |

### The two slice 1 source-scan tests (they now skip `fixtures/` and a file's own `#[cfg(test)] mod tests`)

**Accepted, with two tightenings (S6).** The skip is honest about why. Slice 2 keeps its tests inside its files, and those tests write and read their own test files; `fixtures/` holds only data. The lists of forbidden calls and the expected results are unchanged. Both loopholes are narrow today, but the next slice could fall into them:

- **(a) Production code after a test module is cut off.** `code_of` (`steam/tests.rs:1174-1179`) cuts each file at the first `#[cfg(test)]\nmod tests`. Production code placed after the test module would be cut off unchecked. Fix: assert that the cut-off part is the file's last item, for example that the text after the module's closing brace is only whitespace. Or cut only the module's own braces.
- **(b) Subfolders are skipped entirely.** The scan skips every directory (`!entry.path().is_file()`, `:1186`), not just `fixtures/`. Slice 3's merge moves the Play code under `adapters/steam/`; if it lands in a subfolder, that subfolder would not be scanned. Fix: recurse, and skip only a folder named `fixtures`.

### Should-fix (new)

- **S5. A link can be swapped in between the check and the open in `read_single_link`.** It checks `symlink_metadata` (not a link, a file, within the size cap) and then `File::open`, which follows a link. A link swapped in between those two steps would be followed. The post-open check (`is_file`, `nlink == 1`) does not catch a link to a regular file such as `config/loginusers.vdf`. Fix, portable on Unix with no new dependency: compare `dev()` and `ino()` of the `symlink_metadata` with the opened file's `metadata()`, and refuse when they differ. Likelihood is low, because only a program the person runs in their own Steam prefix could race it. But it is the guard's own promise, "a link is never followed".
- **S6.** The scan-test tightenings (a) and (b) above.

### Timing test `two_hundred_manifests_are_read_within_twenty_milliseconds`

The ruling is in tech design 9 (2026-12-22): the budget applies to the release build. It measured about 22 ms in debug and passes in release, so it conforms. The test should assert 20 ms only under `cfg!(not(debug_assertions))`, and 60 ms (3x) in debug, printing the value either way. Run it in release by exact name.

### Not verified

- Nothing was compiled or run.
- The gated build on Windows and Linux was not checked.
- The supervisor loop was not watched in the running app.
- `steam://uninstall` was not tried against a real Steam.
- I did not read the UI files.
