---
id: TD-STEAM-1-SLICE4
status: ready (closed list; nothing is added during the run)
date: 2026-12-29
author-role: ta
sources: main at f7483c2, read only (docs/09-user-guide/, crates/core/src/, crates/library/src/adapters/steam/, src-tauri/src/commands/steam*.rs, ui/src/lib/steam*.js, ui/src/components/); docs/01-business-analysis/spec/steam.md REQ-STEAM-24 and REQ-STEAM-27; docs/06-governance/reports/pm/2026-12-28-plan-option-a.md section 0a
links: docs/03-design/STEAM-1/tech-design.md, docs/03-design/STEAM-STARTING-1/screen-spec.md, docs/02-architecture/adr/ADR-013-steam-opening-and-engine-notice-in-status.md
---

Role: ta

# STEAM-1 slice 4: the closed list

The last work on the Steam feature. No new behaviour, and nothing a person sees in the app changes. The run starts after DEF-035 is merged, on a branch brought up to `main`. Line numbers are those of `f7483c2`; find the place by the quoted words when they have moved.

An item that turns out to need more than its line says is dropped and named in the handoff, not widened. If time runs short, drop from the end: C6, C5, C4 first. The guide (G) is a Must (REQ-STEAM-27) and is not dropped.

## 1. The guide (about 18 minutes)

Rules: only what the app does today; the app's own words for buttons and messages (copy them from the file named); no raw log text; no source of games or cracks (REQ-STEAM-03). Do not write that something was tried when it was not.

| # | Place | Change |
|---|---|---|
| G1 | `docs/09-user-guide/PC-INSTALL.md:63` | The not-goal names Steam, which is wrong now. Take Steam out; EA App, Uplay and Origin stay. Add that Steam has its own section below (Mac only). |
| G2 | same, `:133` | "The clients of stores (Steam, Origin, Uplay) are not presets." is still true. Add that Steam is set up from the Add games menu, not through this wizard. |
| G3 | same, a new part at the start of "## Steam" (`:256`), before the Dock part | **Set up:** Mac only; **Set up Steam…** in the Add games menu; about 5 GB free, and more for games; a few minutes, the app can be used meanwhile; a stopped setup picks up where it stopped. **Sign in:** only in Steam's own window, with the password or the QR code of the Steam mobile app. **What vuretro never sees:** the password; it does not open the files where Steam keeps its sign-in. Those files are in vuretro's Steam folder and go when Steam is removed. **Games:** installed in Steam's window, they appear in the library by themselves with "· Steam"; "Updating in Steam" means Play waits for Steam. **Play:** starts Steam if needed, says when a sign-in is needed. **Uninstall one game:** **Uninstall in Steam…**, confirmed in Steam's window. **Space and removal:** Settings ▸ Data ▸ Disk space shows Steam with its games; **Remove Steam…** deletes Steam, its games **and the saves they keep on this Mac**; Steam Cloud saves, the account and play time stay. Words: `ui/src/lib/steam.js` (`NEED_TEXT`, `removeConfirm`), `SteamDialog.svelte`, `steamGames.js`, `Storage.svelte`. |
| G4 | same, `:267` and `:269` | Delete `:267` (a past issue, "no longer happens"). In `:269` the sentence "If that menu then stays open…" stands far from the menu it means: move it directly after the sentence that names "the Steam menu-bar item". No other word changes there. |
| G5 | `docs/09-user-guide/TROUBLESHOOTING.md`, table of section 1 (`:27` on) and list of section 2 (`:36` on) | Add `native/steam/` (Steam, its games and their saves; Mac only), and the logs `logs/steam.log`, `logs/steam.log.1` (the run before) and `logs/steam-setup.log`. |
| G6 | same, section 3 | A new part "### Steam (Mac)": a table with the message as the app shows it, what it means, what to do. Setup: the seven of `failure()` (`steam.js:73-107`). Opening: "Steam did not open" with its two texts (`steamOpening.js`, F1 and F2). Play: the cards of `playFailure()` (`steamPlay.js:101-132`). A wrong password or Steam Guard is shown by Steam itself. A link to the Store/DNS issue in PC-INSTALL. |
| G7 | same, `:72` and `:73` | "which vuretro does not provide" can mislead now. Say that such a copy needs a Steam client running beside it, and that vuretro's Steam runs apart and serves only the games installed in it. The advice stays. |
| G8 | `docs/09-user-guide/USAGE.md`: section 2 after `:50`; section "Removing games" (`:89`); section 9 table; section "Backup" (`:280`) | One short paragraph or row each, with a link to PC-INSTALL "Steam": how to add Steam games; a Steam game is uninstalled in Steam; `native/steam/`; the Disk space row and **Remove Steam…**. No text twice. |

The guide needs no picture for this.

## 2. Contracts between the app and the page (about 10 minutes)

ADR-013 already has a shared-file test for the status, its stages, a refused press and `steam_sign_shown`. What is missing is a link between the two sides for the **closed lists of names**. Today each side checks its own copy, so a name changed in Rust with its Rust test leaves the page's tests green, and the page then silently shows the general text, the wrong step, or no wait card.

**One test pair, in the same way as the existing one:**

- **K1, Rust side:** one test in `src-tauri/src/commands/steam_contract.rs` writes and compares `ui/src/lib/steam.contract.json` (same `VURETRO_WRITE_CONTRACT` switch): all 16 `IssueKind`, the 7 `SetupStep`, the 9 `SteamState`, and the 3 wait lines (`LINE_STEAM_STARTING`, `LINE_STEAM_SIGN_IN`, `LINE_STEAM_LAUNCHING`). The lists are written by hand beside a `match` without `_`, so a new value does not compile until someone looks at the list.
- **K1, page side:** `ui/src/lib/steam.contract.test.js` reads the file and checks that
  - every wait line has its own state (W1, W2, W3), and there are three;
  - every step gives the row expected in a table in the test, with no name missing on either side (an unknown step falls to row 0 without a sign, so the names are compared, not only the row);
  - every state gives the expected `rowLabel`;
  - every kind is either in the test's list of kinds with a text of their own, or in its list of kinds that get the general text, for `failure` and for `playFailure`.

No product file changes for K1. If the test shows a real mismatch, stop and report it: that would be a defect, not part of this slice.

**Looked at, no test needed:** `GameView.source` and `steam` (names pinned in Rust, and the page also knows a Steam game by its key); the event names (pinned or used once on each side); `steam_space` and `remove_steam` (one number each; not pinned by a test today, low value).

## 3. Clean-up (about 7 minutes)

| # | File and line | Change | Why it is safe |
|---|---|---|---|
| C1 | `crates/core/src/steam.rs:27`, `:109`, `:399` | Three comments speak of slice 1 as the present: the limits are used by setup, shutdown and Play; `games` is the count of installed games; `derive_state` gets `None` from the status, and the sign-in is found by the watch. | comments only |
| C2 | `crates/library/src/adapters/steam/log.rs:10` | "it is also emptied when Steam starts" is wrong: at a start it is kept as `steam.log.1` (`rotate`, `:51`). | comment only |
| C3 | `crates/core/src/service/steam.rs:31`, `:261`, `:266-267`; `crates/core/src/service.rs:315`; `crates/core/src/service/steam_play.rs:71` | They say the supervisor calls `steam_tick`. It calls `steam_watched_look` and `steam_news_of`; `steam_tick` joins the two and is called only by tests. Say so, and wrap the over-long line. | comments only; the method stays |
| C4 | `crates/library/src/adapters/steam/mod.rs:11-17` | The head of the file does not name `window`, `starting`, `leftover` and `engine_copy`. One sentence for them. Leave the words on `matching` and `tie_macos`. | comment only |
| C5 | `ui/src/lib/steamGames.js:12` | `notStarted` is the same text as in `steam.js:151`. Take it from there (`notStarted: ST.notStarted`, as `steamOpening.js:6` imports it). | same text, pinned by `steam.test.js:161`; `steam.js` imports nothing, so no circle |
| C6 | `ui/src/lib/steamPlay.js:110` | The `notSetUp` text is the same as `T.notSetUp` in `steamGames.js:11`. Take it from there. | same text, pinned by the test of Play; `steamGames.js` then imports only `steam.js`, so no circle |

"STEAM-1 slice N" in the first line of a file says where it came from; those comments stay.

No dead product code that is safe to delete in this run was found by reading and searching; no tool for unused code was run.

## 4. Cut, with the reason

| Left out | Why |
|---|---|
| The doubled port methods `open`/`open_started`, `uninstall`/`uninstall_started`, `launch`/`launch_started` (`crates/core/src/ports.rs`) | The app calls only the `*_started` ones, but about 60 test calls and 8 test fakes use the old ones. Too large for the run, and it changes tests that guard the feature. Costs nothing while it stays. |
| Moving `steam_tick` out of the product code | 20 or so tests call it; C3 says what it is. |
| `adapters/steam/client.rs` and `adapters/steam/tests.rs` | DEF-035 changes them now. |
| `matching.rs`, `probe.rs`, `tie_macos.rs`, and what `mod.rs` hands out from `matching` | PC-HANDOFF-1 moves them. |
| `export` on names used only by tests (`busyToast`, `stepDetail`, `RAW_MARKERS` and others) | Tests need most of them; no gain. |
| A page test for `steam_space` and `remove_steam` | Section 2. |
| `docs/01-business-analysis/spec/domain-wine.md` with RULE-WINE-18 | REQ-STEAM-27 asks for it, but **the file does not exist**. The revised rule is written and confirmed in the Domain expert's report `2026-12-21-steam-answers-g1-plan.md:187`. See section 6. |
| STEAM-OPEN-ODDWIN-1, STEAM-OPEN-BADLOOK-1, TEST-STEAM-TELL-HANG-1, STEAM-WATCH-PANIC-1 and the other rows that plan-option-a section 0a keeps as New | The user's stopping point. |

## 5. The run

**Engineer, at most 45 minutes:** guide 18, contracts 10, clean-up 7, checks and handoff 10. Checks (decision table of process.md): `cargo fmt --all --check`; clippy and tests of `vuretro-core`, `vuretro-library` and the app crate; the page tests of the touched modules (`steam`, `steamGames`, `steamPlay`, `steamOpening`, both contract tests); `npm run build`. The time of a first build in a new worktree was not measured: start it first, in the background, and write the guide meanwhile.

**Tester, at most 30 minutes:**

1. The guide by reading only: each point of REQ-STEAM-27; every button and message quoted equals the text in the file named in G3 and G6; the sentence on saves is there wherever Remove Steam is explained; no source of games.
2. The diff: under `crates/` only comment lines change; under `src-tauri/` only the contract test; under `ui/src/` only C5, C6 and the new test with its JSON; no expected value of an old test is changed.
3. K1 bites: in a throwaway copy, change one wait line in Rust, write the contract again, and see the **page** test fail. Do the same with one `IssueKind` name.
4. The scoped checks above, run by the Tester.

No real Steam start and no screen capture: nothing in the app changes.

## 6. Outside the run

- **PM, one point to settle:** the line of REQ-STEAM-27 on `domain-wine.md`. Recommendation: the BA records that the confirmed rule in the Domain expert's report meets it, and Q-26 (one file with all the Wine rules) becomes a row of its own. Making the whole file for one rule is not worth it now. Until that is recorded, REQ-STEAM-27 is not fully met.
- **TA, about 10 minutes, after the merge and not in the Engineer's branch:** the status lines "slice 4 open" (`ARCHITECTURE.md:151`, this folder's `tech-design.md:3` and `:608`), the count of Steam commands in the SAD row of ADR-010 (8, now 9), and the wording of `blocked` in tech design 5.4.
- **Their owners, one line each, at the same time:** BA: `spec/steam.md:3`, `USE-CASES.md:86`. Designer: `UI.md:45,47,51` (`:51` still says STEAM-STARTING-1 is not built), `screen-spec.md:3,18`.

## 7. Honesty note

Everything here comes from reading and searching the code; nothing was built or run, and the minutes are estimates. That K1 would catch a changed name follows from how it is made and is to be shown by the Tester (section 5, point 3). Whether the guide is clear to a person who never used Steam here was not tried.
