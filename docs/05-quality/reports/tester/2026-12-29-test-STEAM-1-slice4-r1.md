---
id: TEST-STEAM-1-SLICE4-r1
status: final
date: 2026-12-29
author-role: tester
sources: docs/03-design/STEAM-1/slice4-list.md, docs/01-business-analysis/spec/steam.md (REQ-STEAM-27, REQ-STEAM-24), docs/08-implementation/reports/engineer/2026-12-29-handoff-STEAM-1-slice4.md
links: docs/09-user-guide/PC-INSTALL.md, docs/09-user-guide/TROUBLESHOOTING.md, docs/09-user-guide/USAGE.md
---
Role: tester

# Test report: STEAM-1 slice 4, r1

- Build tested: code `082e88c`, head `0627fc3` (`git archive` extract; the worktree was clean). Base for the diff: `db69ff7`. Date: 2026-12-29. Environment: one Mac.
- Estimate 25 minutes. Child agents: none.

## 1. Verdict: FAIL

The code, the contract test and the clean-ups pass every check. One major defect is in the guide: next to "Remove Steam…", which deletes saves for good, it describes a backup that "includes saves", and nowhere says that the saves of Steam games are not in it (D1). One or two sentences cure it.

## 2. Figures

| Check | Result |
|---|---|
| `cargo fmt --all --check`, and the same in `src-tauri` | run: clean |
| clippy `--all-targets -D warnings`, core and library | run: clean |
| clippy `--all-targets -D warnings`, `src-tauri` | run: clean |
| tests of core and library | run: 1214 passed, 0 failed, 26 ignored (marked so in the code) |
| tests of `src-tauri` | run: 52 passed, 0 failed |
| page tests of Steam (modules, components, menu, mock) | run: 172 passed, 0 failed |
| `npm run build` | run: built |
| contract test with changed names | run: section 4 |
| `docs-linkcheck` | run: exits 1, no problem in `09-user-guide`; the problems elsewhere were not looked at |
| the rest of `npm test` | skipped: only `steamGames.js` and `steamPlay.js` change in the page; the Engineer reports 903 passed |
| clippy and tests of play, runner and other dependents | skipped: under `crates/` only comments change |
| screenshots | skipped: nothing on a screen changes |

### The diff

- `crates/`: every changed line is a comment (filtered by script: no other line). The new comments were read against the code and are true.
- `src-tauri/`: only `commands/steam_contract.rs`, a test file.
- `ui/src/`: only C5, C6, the new test and its JSON. `package.json`: one line, the new test added.
- No existing test file of the page is changed, and no old expected value.
- Docs outside the guide: the TA's list and the BA's spec revisions (`926e0ff`, `0e16d0f`), not in the scope of this test.
- **C5, C6:** the old modules (from `db69ff7`) and the new ones were loaded side by side. The table `T`, and the results of `playFailure` and `uninstallToast` for all 16 failure kinds, are identical.

## 3. Defects

### D1 (major, new): the guide lets a player believe that a backup keeps the saves of Steam games

- **Where:** `USAGE.md`, "Backup, restore and export" (the new paragraph on **Remove Steam…** and the **Back up…** line right after it); `PC-INSTALL.md`, "See the space Steam takes, or remove it"; `TROUBLESHOOTING.md` section 4, step 2.
- **Steps:** read as a player who wants the space back. USAGE says that Remove Steam deletes saves that are only on this Mac. The next line says: **Back up…**, tick **Game saves and save states** "to include saves (on by default)". Of what is left out it names only games, BIOS files and cores. The player makes a backup, then removes Steam.
- **Expected:** a player who follows the guide loses nothing without being told.
- **Actual:** the saves of the Steam games are gone for good. A backup takes only `settings.json`, `library.json`, `config`, `dats`, `saves` and `covers` (`crates/core/src/backup.rs`, `ALLOWED` and `includes`); Steam's saves are in `native/steam/`. TROUBLESHOOTING "Back up first: copy `<data>/saves/`" has the same gap.
- **Why major:** the loss cannot be undone, and the two texts stand together. The warning itself is present in both places that explain Remove Steam, but it does not say that the backup is no way out. The backup line is older than this branch; the paragraph on Steam beside it is new. The Engineer named the gap in the handoff (section 5, point 2).
- **To close:** say in USAGE "Backup" that a backup does not hold the saves of Steam games or other Windows games (`native/`), and say in PC-INSTALL, at **Remove Steam…**, that **Back up…** does not keep them. TROUBLESHOOTING step 2 should say the same in a few words.
- The text in the app (**Settings ▸ Data**, "Game saves and save states") has the same gap. That is out of this slice: for the backlog.

### D2 (minor, new): one message of "Steam did not open" is missing

`TROUBLESHOOTING.md`, "When you open Steam", has two texts. The app has a third, when Steam has closed since: "Steam’s window did not appear, and Steam is closed now. Open Steam to try again." (`steamOpening.js`, F4). The list (G6) asked for two, so this is a gap of the list; the title still leads the reader to the right table. One row cures it.

### D3 (minor, new): the bug report section does not name Steam's logs

`TROUBLESHOOTING.md` section 5 asks for `runner.log` or `native.log`. For Steam it should name `logs/steam.log` or `logs/steam-setup.log`. Not on the list.

### For the PM, not a defect of this slice

TROUBLESHOOTING, "OnlineFix files were found": "Use a release with a built-in Steam emulator" fits badly with REQ-STEAM-03 and REQ-STEAM-27 (no crack, no source). It is older than this branch and the list says it stays. It names no source.

## 4. Beyond the suite

**The contract test bites.** Throwaway copy; "written" means `VURETRO_WRITE_CONTRACT=1`.

| Case | Rust test | Page test |
|---|---|---|
| nothing changed | passes | passes |
| wait line "Waiting for Steam sign-in" renamed, file stale | **fails** | passes, as expected (it sees only the file) |
| the same, file written again | written | **fails**: the wait line has no card |
| failure kind `notReady` renamed, file stale | **fails** | not run |
| the same, file written again | written | **fails**: setup and Play |
| a kind removed by hand from the file only | **fails** | **fails** |
| a new kind added in Rust | does not compile (E0004) | not run |
| all put back | passes | passes |

**The guide against the app, by reading.** Compared with `steam.js`, `steamGames.js`, `steamPlay.js`, `steamOpening.js`, `gameMenu.js`, `SteamDialog.svelte`, `Storage.svelte` and the Rust code:

- All seven setup messages, the two opening messages and the five Play cards are word for word the app's. The buttons named are there: **Set up Steam…**, **Set up Steam**, **Try again**, **Open Steam**, **Uninstall in Steam…**, **Remove Steam…**.
- "Does not open the files where Steam keeps your sign-in": true. `guard.rs` refuses them by name; the sign-in is seen by asking Wine's registry whether someone is signed in.
- The logs, the run before in `steam.log.1`, "Mac only", what Remove Steam deletes, and Steam closing with vuretro agree with the code.
- The loss of saves that are only on this Mac stands at both places that explain Remove Steam.

**Read as somebody new to Steam here:** setting up, signing in, installing, playing and uninstalling can each be followed from the text. The way from USAGE to PC-INSTALL and to Troubleshooting works. Only the backup question (D1) is left open.

## 5. Not run, and why

- No app, Steam or Wine was started: not needed for this slice, and outside the limits of this test. The guide was checked by reading, not by doing its steps.
- No person new to Steam here read the guide; the reading was mine.
- Windows and Linux were not run.

## 6. Traceability

| Requirement | Result |
|---|---|
| REQ-STEAM-27: PC-INSTALL no longer lists Steam as a not-goal; other stores stay | met |
| REQ-STEAM-27: Steam section (setup, sign-in, what is never seen, play, removal, space) | there; D1 on removal |
| REQ-STEAM-27: Troubleshooting has the failures of REQ-STEAM-24 | met; D2 is one text more |
| REQ-STEAM-27: RULE-WINE-18 | the BA's record was read; the ruling itself is for the user's final review |
| REQ-STEAM-27: no source of games or cracks | met by the new text; see the note for the PM |
| Slice list G1 to G8, K1, C1 to C6 | done as listed |

## 7. Residual risks and recommendations

- Correct D1, and D2 and D3 in the same edit. It is text only, so r2 needs a reading of those lines and no build, as long as nothing else changes.
- Backlog: the words of the backup box in the app (D1, last point).
