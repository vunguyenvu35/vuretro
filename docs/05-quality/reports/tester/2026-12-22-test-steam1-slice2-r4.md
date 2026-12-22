---
id: TEST-STEAM-1-S2-r4
status: draft
date: 2026-12-22
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam2, branch feature/STEAM-1-slice2-library, head 649aa9c (merge e5af1dd of main 072cfff with slice 1 into 3f5c775; ffdac92 red, 5176955 code; 649aa9c handoff r6), tested as a clean git archive extract;
  handoff section 10; TA conformance docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice2.md (section 3 rulings 1-5, section 7 table);
  docs/03-design/STEAM-1/screen-spec.md (2.6, section 7, VST-61b, 62f, 62g); docs/03-design/STEAM-1/tech-design.md (4.2 D5/D5b, 7.1, 9);
  docs/02-architecture/INTERFACE-SPEC.md (2.8)
links: STEAM-1; CD-029; CD-031; TEST-STEAM-1-S2-r3
---
Role: tester

# Test report — STEAM-1 slice 2, Tester round r4 (merge with slice 1, seams replaced)
- Build tested (commit): 649aa9c, clean `git archive` extract (PRO-34: worktree clean, HEAD = 649aa9c as stated; the merge's parents are 3f5c775 and 072cfff, as stated).   Date: 2026-12-22   Environment: macOS 26, Apple Silicon, one Mac. Own cargo target folders in the scratchpad (CD-031); every source file of the extract was touched before building, so no artifact of another copy is reused. `CXXFLAGS=-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1`. UI = built `ui/dist` with the mock backend in a throwaway headless Chrome.

## 1. Verdict: PASS, with one condition for the TA
0 blocker, 0 major, 0 new defect in scope.
- The merge keeps both parents' work: no loss or duplication found in the conflict resolutions.
- The seams are replaced as the TA's rulings 1-5 and section 7 table ask.
- Every scoped check is green, including:
  - `npm test` (707);
  - the 19 STEAM-1 and Home ui-shots at two sizes, with no page error;
  - VST-61b, VST-62f and VST-62g on the page (through a tester-only mock that can reject uninstall);
  - my 15 extra Rust cases;
  - the privacy scan.

The condition: the 200-manifest timing test fails in a **debug** build (21.9 ms; it passed once of two debug runs) and passes in **release**. Which build the 20 ms budget of TD 9 applies to is the TA's ruling. If the TA rules it applies to debug, this becomes a minor defect and the verdict FAIL.

## 2. Figures: run / passed / failed / skipped, by group
Scope: `git diff --name-only 072cfff...649aa9c` (core, library, src-tauri, ui, scripts, package.json, docs, pictures).
- `cargo fmt --all --check` and the src-tauri fmt check: run, clean.
- `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings`: run, clean.
- `cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner`: run, all pass.
  - core: 100 (1 ignored) + 4 + 134
  - library: 578 (14 ignored)
  - play: 107
  - runner: 72 (1 ignored)
  - The flaky `wine_installer` test from r3 passed this time.
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: run, clean.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run, 18 pass.
- Timing test `two_hundred_manifests_are_read_within_twenty_milliseconds`, ignored by default:
  - debug run 1: pass;
  - debug run 2: **fail, 21.94 ms**;
  - release: pass.
  - This matches the Engineer's 22 ms. For the TA (section 1).
- `npm test` (whole list): run, 707 pass, 0 fail.
- `npm run build`: run, ok. node_modules were copied from an earlier extract with the identical `package-lock.json`.
- ui-shots at 1280x800 and 720x800, 19 scenarios each: run, 38/38 ok. A page exception fails a scenario, so all ran with no page error.
  - Slice 2: `library:menu:steam-game|steam-updating`, `library:details:steam-game|steam-updating`, `home:steam-game|steam-updating`.
  - Slice 1: `library:menu:steam-setup|steam-open`, `steam:intro|working|engine|signin|ready|failed`, `settings:data:steam|steam-confirm`, `library:quick-exit:steam`.
  - Regression: `home:open`, `home:pad`.
  - I looked at the Library menu and Home pictures by eye: they match r1-r3 and the mockup.
  - Other sizes and rail: skipped. Neither the layout nor these components' markup changed for this merge; the Engineer's refreshed `real/` pictures differ only on Home.
- Tester page probe `probe-s2e.mjs`, on a scratch build whose mock can make `steam_uninstall_game` reject with a chosen kind and counts calls; the product code is unchanged: run, 11/11 pass (section 4).
- Tester extra Rust cases (`tester_s2.rs`: fixtures, traversal, guard case variants, links, D5b hard links) on a scratch copy of 649aa9c: run, 15/15 pass.
- Static audit (`static-audit.sh`): run, every hit judged:
  - reads outside the guard are only `read_dir` listings (`library.rs`, and slice 1's `remove.rs`) and test code;
  - the only URL is the pinned installer;
  - `wineserver -k` appears only on slice 1's shutdown, remove and cancel paths;
  - no `-login` outside an assertion of its absence.
- Privacy scan: run (section 4).
- Linux and Windows compile of the ungated `adapters::steam`: skipped. No other Rust target is installed, and installing one is the PM's. The gating was checked by reading (section 3).
- Full suite: not run (no "test all").

## 3. Merge resolution and seam replacement (verified by reading `git show --remerge-diff e5af1dd` and the code)
- **Conflicts:** `core/lib.rs`, `service.rs`, `commands/mod.rs`, `main.rs`, `App.svelte`, `package.json`, `ui-shots.mjs`, `ui-shots.test.mjs` and `mock.js` are resolved as unions of both sides.
  - The `package.json` test list holds slice 1's `appImports`, `steam`, `SteamDialog` and slice 2's `steamGames`, `gameMenu.steam`.
  - `App.svelte` imports both `onPreparing`/`onPrepared` and `steamGamesChanged`.
  - Nothing of either parent was dropped. The deletions in the merge are the seams the TA asked to remove: slice 2's `api.openSteam` / `mock.open_steam` duplicates, and slice 2's `mod.rs` stub.
- **guard.rs:** one file. It holds the D5 rule exactly as in r1-r3 (case-folded components, `..` and relative refused, four names and `ssfn*` anywhere, `config|userdata|logs` only first under the root). It also holds slice 1's `read_text` / `read_bytes` (link refused, 16 MiB cap) and `read_single_link`. That last one is the D5b reader moved out of `vdf::read_file`: the link count and size are read from the opened file, and the read is capped at max + 1. Every caller passes the resolved Steam root: `library.rs`, `vdf.rs`, and slice 1's `mod.rs` and `setup.rs`.
- **Gating:** `adapters::steam` is declared on every platform. `guard`, `library` and `vdf` are ungated. Slice 1's `client`, `command`, `log`, `probe`, `real`, `remove`, `setup`, `tests` and their items are `#[cfg(target_os = "macos")]`, and so is `pub use steam::SteamAdapter`. In the ungated files, every `std::os::unix` use sits in a `#[cfg(unix)]` block or test. Not compiled on another OS.
- **ui-shots runners:** slice 1's runner stays `ui-shots.steam.mjs`; slice 2's moved to `ui-shots.steamgames.mjs`, imported from `ui-shots.mjs`. All 16 Steam scenarios run.
- **Renamed core fakes:** `FakeSteamLib` / `SteamLibWorld` in `crates/core/tests/service.rs`, a rename only.
- **Two slice 1 source-scan tests** now skip folders (`fixtures/`) and cut each file at its own `#[cfg(test)]\nmod tests`.
  - My judgement: acceptable.
    - The scans are meant for product code. Slice 2's tests in `library.rs` and `vdf.rs` legitimately write and read their own temp files, and `fixtures/` holds data, not code.
    - Their forbidden lists and expected results are unchanged.
    - I checked that in `guard.rs`, `library.rs` and `vdf.rs` nothing top-level follows the test module, so no product code escapes the scan today.
  - Fragility, for the TA or Engineer: the cut assumes the test module is the last item of the file. Code added below a test module later would not be scanned. A recursive scan of a future `.rs` file in a subfolder would also be skipped.
- **One `SteamHost` port (ruling 1):** `SteamLibrary`, `App.steam_library`, `with_steam_library` and `SteamLibraryAdapter` are gone (grep: 0 hits). `games`, `games_stamp` and `uninstall` are on `SteamHost` with default bodies, and `uninstall` defaults to `notMac` through `no_steam()`.
- **Uninstall through slice 1's builder (TD 7.1):** `SteamArg::Uninstall(u32)` builds `steam://uninstall/<id>`; the argument is a number, not free text, so `-login` cannot be injected. `start_with` gives `notSetUp` without `steam.exe` or the engine, and `steamDidNotStart` with the log.
- **SteamIssue and for_page (ruling 2):** `UninstallKind` and `UninstallIssue` are replaced by `SteamIssue` / `IssueKind`, and the command uses slice 1's `for_page`.
- **Supervisor (ruling 3):** `steam::watch` calls `steam_games_tick` before `steam_tick` and emits `steam-games-changed`. `spawn_games_watch` and `LOOK_EVERY` are deleted. The uninstall command wakes the watch.
- **SteamStatus.games:** `App::steam_status` sets it to the listed count (core test).
- **One openSteam:** only slice 1's `steam.svelte.js` `openSteam`, used by Home and Library; one `api.openSteam`.
- **Observation for slice 3, not a slice 2 defect:**
  - Code: `steam_uninstall_game` does not check that the Steam setup is running (`steam_claimed`), while `open_steam` does. During a setup, an Uninstall on a listed game would start `steam.exe` instead of answering `busy`. Today the T5d branch of VST-62g is therefore reachable only with a mocked `busy`.
  - Spec: the screen spec (line 123) tags the Uninstall `busy` as "revision 2026-12-22, slice 3", and INTERFACE-SPEC 2.8 lists no `busy` for `steam_uninstall_game`. So this is not a slice 2 defect.
  - For the TA: put the setup claim on `steam_uninstall_game` in the contract with slice 3, in the same order as Play.
  - Also seen: Uninstall treats an `Incomplete` setup whose `steam.exe` exists as set up, while `open_steam` answers `notSetUp`. This is a rare stale-list case.

## 4. Extra checks
Page, on the scratch mock that can reject uninstall:

| Setup state | Uninstall answer | Toast shown | Matches spec |
|---|---|---|---|
| stopped | resolves | T2 info | yes |
| stopped | `notSetUp` | T13 info | VST-62f |
| stopped | `steamDidNotStart`, `other`, unknown kind | T10 error | yes |
| stopped | `notInstalled` | none | yes |
| stopped | `busy` | T5c info | VST-62g |
| working (setting up) | `busy` | T5d "Steam is being set up. Uninstall Portal 2 when the setup has finished." info | VST-62g |
| working | `notSetUp` | T13 | yes |
| working | resolves | T2 | yes |

Each press made exactly one call. VST-61b (Library, as restated): with Portal 2 open, two Delete presses give two T5c info toasts and **0** `steam_uninstall_game` calls (now counted directly). No page exception.

Rust extras: the 15 cases of r1-r3 all pass on the merged code (D5 guard, M1/M2 links, traversal, fuzz, flags, D5b hard links incl. an `AppState`-shaped login file and a hard-linked `libraryfolders.vdf`).

Privacy (found / not found only, no value printed), over the tree of 649aa9c and the diffs 3f5c775..649aa9c and 072cfff..649aa9c:
- The real G-1 `LastOwner`/`contentid` values: not found.
- 17-digit `7656119…`: only the synthetic `76561190000000000` of the D5b test.
- Non-zero `LastOwner`/`contentid`: none.
- `AccountName`/`PersonaName`/`AutoLoginUser` with a real value: none.
- Steam-ID strings in the 17 changed pictures: none.
- Not account data: the local macOS user's home path appears in lines added by main's `docs/06-governance/process.md` and slice 1's handoffs (project paths in docs, from main). For the PM if the repository should avoid them.

## 5. Not run, and why
- A real Steam:
  - the supervisor's games tick and `steam-games-changed` in the running app;
  - `steam://uninstall/<appid>` and Steam's dialog (not run at G-1);
  - T5d end to end (no backend `busy` before slice 3);
  - Play on a Steam game (M3, slice 3).
- Linux and Windows builds of the ungated `adapters::steam` (no target installed).
- The account name and display name were not searched by value (they would have to be read from Steam's login data).
- ui-shots at other sizes and rail (no layout change).
- One Mac only.

## 6. Residual risks and recommendations
- TA: the timing budget build (section 1); the source-scan cut's assumption (section 3); the uninstall `busy` during setup for slice 3 (section 3).
- PM: `wine_installer` flaky test (r3) still to log; home paths in docs (section 4).
