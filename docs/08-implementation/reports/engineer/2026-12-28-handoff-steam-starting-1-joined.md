---
id: HANDOFF-STEAM-STARTING-1-joined-r1
status: draft
date: 2026-12-28
author-role: engineer
sources: tech-design.md sections 5 to 5.2; ADR-013; the page test r2; the test of the Rust side r1
links: STEAM-STARTING-1; DEF-034 (slice B); the handoffs of run 0, run 2 and the page (same folder, same date)
---
Role: engineer

# Handoff: STEAM-STARTING-1, app and page joined, r1
- Branch `feature/STEAM-STARTING-1`, head tested `d6793c3`; on top of it only this report. One Mac, Apple silicon, macOS 27.2, Rust as x86_64 under Rosetta.
- Clean handoff (PRO-34): `git status --porcelain` empty; the checks of section 3 ran on a clean `git archive` extract of that head, with touched sources.
- Estimate 40 min, actual about 30. No child agents. Context note updated: yes.
- Not repeated here: the app's side ([run 0](2026-12-28-handoff-steam-starting-1-run-0-r1.md), [run 2](2026-12-28-handoff-steam-starting-1-run-2-r1.md)) and the page ([ui](2026-12-28-handoff-steam-starting-1-ui.md)).

## 1. Done
| What | Where |
|---|---|
| Merged: main (f9d8ffd, then 219bf81) and the page's branch (c9774b7). Conflicts: one line in `spec/steam.md` (the page's newer line kept), one row in `adr/README.md` (both rows kept) | `cbec563`, `beb0b6e`, `deabeb4` |
| Contract: the two sides agree; nothing had to change. The real `App` and the shell's step write 14 statuses, a rejected press and the status without Steam to one JSON file. The page's module is fed with it, and the calls the page really gives to `invoke` go back into `App` | `src-tauri/src/commands/steam_contract.rs`, `ui/src/lib/steamOpening.contract.json`, `ui/src/lib/steamOpening.contract.test.js` |
| R1: on Home a failure waits behind Play's card and comes back after it | `steamOpening.js`, `hideMessage` |
| T8: a look that panics counts as an unreadable list, so every limit holds | `service/steam.rs`, `WindowLook::FAILED` |
| T6: a cold start whose opening is over begins a new opening | `SteamSigns::handed_over` |
| The Tester's gaps: the app's own `steam.exe` before it is listed; a start after the gap goes on to `window`; the page with a second opening right after the first | `d6793c3` |
| REQ-STEAMSTART-09, INTERFACE-SPEC 2.8 and its counts (116 commands), the sentence of REQ-STEAMSTART-11 in PC-INSTALL (it was missing), CHANGELOG | `3c60f45` |

## 2. How to check
```sh
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"   # only if C++ headers are missing
npm run build        # first: src-tauri and ui-shots need ui/dist
cargo fmt --all --check && cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
cargo test --locked --manifest-path src-tauri/Cargo.toml
node --test ui/src/lib/steamOpening.contract.test.js
```
The other page tests and the scenarios: section 2 of the page's handoff. In an extract that shares a build folder, `touch` the sources first.

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| Seen failing first | R1: 2 unit tests and the scenario `order`. T8: 2 tests. T6: 1 test |
| fmt; clippy `-D warnings` of the five crates | clean |
| Tests of core / library / play / runner / src-tauri | 131, 4, 232 / 765, 16 / 109 / 73, 5 / 50 passed; 0 failed; 27 ignored |
| `npm run build`; page tests of the page's handoff plus the contract | built, no warning; 493 pass, 0 fail |
| The item's 30 scenarios at 1280 x 800 and 1000 x 640 | 60 ok |
| Contract file broken on purpose (extract of `3c60f45`) | a result name and a field name: both tests fail. `id: 0` for the notice: only the page's test fails, because the app does not read that id (C5) |
| `child.is_some()` taken out of `know_steam` | the new library test fails |
| Whole `npm test`, other scenarios | skipped: scoped testing (CD-006) |

- **Not seen failing before code:** the contract tests (the sides agreed from the start; I corrected one wrong expectation of my own before the first commit), `a_start_that_ends_after_steam_was_closed_by_vuretro_opens_nothing`, the page's T6 test, and the step to `window` after the gap.
- **One expected value changed:** in "at most one card is in the place", `hideMessage` is now also true on Home with Play's card. This is R1, by VSS-21.

## 4. For others
- **TA, two rulings to confirm.** T8: a failed look also means "Steam still runs", so it never ends an opening as `closed` and never takes the notice away; if Steam really is gone and every look fails, F2 ("Steam is running…") can come although Steam is closed. T6: the limits of the new opening count from the new start, not from the press; after quit or Remove Steam no new opening begins.
- **TA:** check INTERFACE-SPEC 2.8. Its figure 1 still says 115 commands, and the ADR index still says "not built yet" for ADR-013.
- **BA:** check REQ-STEAMSTART-09. **Designer:** section 6 of the screen spec has no row for a failure on Home behind Play's card; VSS-21 only implies it.

## 5. Not verified
- **The app was not started; no Steam, no Wine.** Tauri's own delivery (events, answers, their order), `watch_openings` in the running app and the app's web view are untested. The contract test calls `App` and the shell's step, not the Tauri command itself; it only checks that the command is registered.
- From the list of page test r2: a real reload, the real first setup, the notice's 12 s when Steam comes to the front, V-M1 and V-M2, a sleeping Mac.
- Linux and Windows.

## 6. Addendum, same day: the TA's R8 and R8b, and R2 of page test r3
Code head `ad1e583`; only this addendum comes on top. Sections 1 to 5 describe `d6793c3`. The first ruling in section 4 (T8) is replaced by R8, and the TA has brought the ADR index up to date.

| What | Now | Seen failing first |
|---|---|---|
| R8, core | At the limit: the look failed, `unknown`; Steam is not there although its Wine server is, `closed`; else `noWindow`. New value `WindowThere::Failed` | 2 tests |
| R8b, shell | A telling that panics no longer ends the thread, and is tried again after at most 1 s | 1 test |
| R2, page | `initSteam` waits for its listeners, then reads the status; also when registering fails | 1 of 2 tests in `ui/src/lib/steam.start.test.js` (the other guards the failing listener and passed before, with an unhandled error) |
| REQ-STEAMSTART-06 | One line for the case `closed` at the limit; for the BA to check | |

- **Expected value changed, by R8:** `an_opening_whose_looks_always_panic_still_keeps_its_limits` wants `Unknown` at 900 s, not `NoWindow`. The contract JSON did not change.
- Clean extract of `31e3a23` (all the Rust code): fmt and clippy `-D warnings` of the five crates clean; core 131, 4, 233, library 765, 16, src-tauri 51 passed, 0 failed. Only page files, `package.json` and the Tester's report changed after it.
- Clean extract of `ad1e583`: `npm run build` without a warning; 318 page tests pass, 0 fail, the contract among them; 10 scenarios at both sizes, 20 ok.
- Skipped: play and runner tests (not changed; clippy compiled them), the other page tests and scenarios (CD-006).
- **Not verified:** the gap of R2 on a real page load in the app. If registering a listener never answers at all, the status is not read. An end that is lost in another way still leaves the card until the next status or press (page test r3 suggests reading now and then; not built).
