---
id: TEST-REPORT-DEF-019-r1
status: draft
date: 2026-12-24
author-role: tester
sources: docs/03-design/SET-13/screen-spec.md sections 9.2 and 9.3 (as corrected in 7798bde); docs/06-governance/decisions/CD-043.md; docs/08-implementation/reports/engineer/2026-12-23-handoff-DEF-019-r1.md
links: docs/04-wbs/backlog.md (DEF-019, DEF-020, DEF-022, DEF-023, DEF-024)
---
Role: tester

# Test report: DEF-019 and DEF-022, r1
Suggested file: `docs/05-quality/reports/tester/2026-12-23-test-report-def-019-r1.md` (testing began on 2026-12-23 and ended on 2026-12-24). It replaces my partial report.

## 1. Verdict

| Item | Verdict |
|---|---|
| DEF-019: Controls, Macros and Cheats for Windows games | **PASS** |
| DEF-022: build named for `home-open.png` in the inventory | **PASS** |
| **Overall** | **PASS**: 0 blocker, 0 major, 0 new defects; no target left unrun |

- **DEF-023** can close when this branch is merged: removing the filter in `scope.js` makes 3 committed tests fail (section 4).
- **Tested:** `defect/DEF-019` at 7798bde. The code is that of a5af7a3; everything after it is under `docs/`. I used a clean `git archive` extract of a5af7a3, and the worktree was clean.
- **Environment:** macOS, Node 23, headless Chrome, sample data.
- **What PASS rests on:** the built page with a stand-in backend, plus reading of the Rust code. The real backend, the packaged app and a real Windows game were not run (section 6).

## 2. Checks

| Check | Result |
|---|---|
| Scoped tests, the handoff's 15 files | run: 217 of 217 pass |
| `npm run build` | run: ok |
| My target checks on the built page, after | run: 84 of 84 pass, no page errors |
| The same checks on the code before the fix | run: 27 of 84 fail, as they should |
| Data safety: pressing everything at random | run: 36 runs, no unshared Windows data changed (section 3.2) |
| 18 single edits against the committed tests | run: 13 caught, 5 not (section 4) |
| 7 ui-shots scenarios from the handoff | run: 7 ok |
| `app-controls.png` against my own shot | run: 0 pixels differ |
| Trial merge with main e519838 | run: clean; `npm test` 776 of 776; build ok |
| Trial merge with main 5d3bc83, the newest | run: clean; main added only docs, so tests were not repeated |
| docs-linkcheck on that merge | run: 144 problems, against 145 on main; on e519838 the merge added none and removed one |
| cargo fmt, clippy, tests | skipped: no Rust, Cargo or lock file changed |
| Other ui-shots scenarios | skipped: outside the changed pages |

"Before" is a5af7a3 with the UI code of 61f5d91 reverted. For the page checks, both builds had a few extra lines so that saved data could be seeded. The ui-shots scenarios ran on the untouched extract.

## 3. Results

### 3.1 Targets

| Targets | Result |
|---|---|
| T-CWN-1, 2; T-SCP-3, 11 | Six entries on Controls and Settings, without PC (Windows). A console game being edited comes last. "windows" gives "No match" and "0 of 6" |
| T-CWN-3, 4; T-SCP-4, 5 | Checked with PC (Windows), a Windows game and a Steam game as the stored choice. Both pages read "All games", show no note and leave the choice alone. Changes are saved for All games only |
| T-CWN-5, 22 | No save command was sent for a Windows binding or cheat file. See section 6 for real files |
| T-CWN-6, 9 | Console system and console game: note, bindings, PlayStation names and card height unchanged |
| T-CWN-7, 8 | 10 choices, each with and without gamepads. The checkbox is there once, in its place and ticked; Space and a mouse click both work; no binding changed. It is 14 Tab presses from "Applies to" |
| T-CWN-10, 11, 12, 21 | Three Windows and two Steam games: key bindings, macros, cheats and settings are all absent. 16 px above Play, no empty block |
| T-CWN-13, 23 | A console game's panel is identical before and after a Windows game is selected |
| T-CWN-14 to 18, 20 | List, opening choice and shared-name entry as specified. With only Windows games: "Every game" |
| T-CWN-19 | Kept through every kind of save (3.2) |
| T-CWN-24 to 27 | Text exact, only with "All games" or "Every game", never on Settings. Nothing cut, no sideways scroll |
| T-CWN-28 | As the corrected table (3.3) |

### 3.2 The user's saved data
The stand-in backend names files and macro keys like the Rust code. I saved bindings, cheats, macros, profiles and a profile in use for:
- PC (Windows): bindings and macros only
- a Windows game
- a Steam game
- a console and a Windows game both called "Twin"

**After the fix**
- I pressed the controls of Controls and Macros at random, 120 times per run, for 18 starting choices with two random sequences each. This covered adding, editing, deleting, resetting, swapping, profiles and confirmation boxes.
- Nothing saved for Windows changed, except the "Twin" entries when I edited the console Twin itself.

**Before the fix**
- One shorter pass (60 presses) changed or removed saved Windows data in all 7 runs that started on a Windows choice. This shows that the check can see a loss.

**By hand, all correct**
- Cheats typed but not saved, then a Windows game selected: nothing was written.
- Cheats saved, a profile chosen, and a binding changed and reset on a console game: no Windows data changed.
- Macros left right after adding a macro: the macro was saved and the Windows data kept.

**A limit for the user to know, older than this change.** A console game and a Windows game with the same file name share one macro entry, one binding file and one cheat file. Changing or resetting the console game's bindings, macros or cheats also changes what was saved for the Windows one. It has no effect in play, because Windows games never read it.

### 3.3 T-CWN-28, my own measurements
Judged against the corrected table in 7798bde. The Engineer was right that the first Controls figures were wrong.

| Page | Window, sidebar | Height before, after | Hint lines after |
|---|---|---|---|
| Controls | 1000 px, open | 117.6, 135.0 px | 2 |
| Controls | 1000 px folded; 1280 px open or folded | 117.6, 117.6 px | 1 |
| Macros | 1000 px, open | 103.8, 134.7 px | 1, "Buttons" on a third row |
| Macros | 1000 px folded; 1280 px open or folded | 62.8, 103.8 px | 1, "Buttons" on the same row |

### 3.4 Nothing hidden reaches a Windows game (code reading)
- `launch_game` in `crates/core/src/service.rs` refuses Steam keys and sends games with the `wine` runtime to `launch_pc`, which starts Wine.
- Apart from the code that edits them, only `crates/runner/src/main.rs` reads bindings, macros and cheats, and it never starts a Windows game.
- The gamepad checkbox setting does reach `prepare_pc`. Its limits for Steam games are DEF-020.

### 3.5 Pictures
`app-controls.png` viewed whole: sentence complete on one line, made-up games, nothing cut. My shots of Controls and Macros at 1000 px and of the Steam game's details panel match the spec.

### 3.6 DEF-022
All three places in `SCREEN-INVENTORY.md` (lines 151, 158 and 210) now name a8adca0 for `home-open.png`. The picture was committed in 0d1a4ac, right after that build.

## 4. Test gaps (debt, none is a product fault)
**DEF-023.** With `.filter((s) => hasGameSettings(s.id))` taken out of `scopeOptions`, three tests in `ui/src/lib/scope.test.js` fail: "T-SCP-1 / T-SCP-2 / T-SCP-11 / T-CWN-1", "T-CWN-1: the values and hints of the entries" and "T-SCP-9".

No committed test fails for these five edits. I checked the behaviour of each on the page.

| # | Edit | Suggestion |
|---|---|---|
| 1 | Settings edits the raw `app.scope`: the card says "All games" but the change is saved for Windows | close on `defect/DEF-021`, as you proposed |
| 2 | The sentence removed from Macros | the `library:windows-macros` scenario checks it, but it is not in `npm test` |
| 3 | Macros ignores its opening choice | add a render test |
| 4 | Macros uses its own list instead of `macroScopes` | the same scenario checks for Windows entries |
| 5 | The gamepad checkbox hidden | add a render test: present once for every choice |

My suspicion about macro keys with a dot is now DEF-024. It is older than this change and does not affect this verdict.

## 5. Merge note
`defect/DEF-019` already contains `defect/DEF-GAME-SETTINGS` and the resolution of its conflict with main in `package.json`. Merging DEF-019 alone brings in both without a conflict. Merging DEF-GAME-SETTINGS first means resolving that file by hand.

## 6. Not run, and what stays unproven
- **Real files.** The Rust save path was read, not run. A binding save touches only the file of the current choice. A macro save rewrites the whole `macros.json` and keeps Windows entries, except for the dotted names in DEF-024. "Byte for byte" (T-CWN-5, 22) rests on this reading and on no save command being sent.
- **Packaged app and WebKit:** not run; only Chrome was used.
- **A real Windows or Steam game, and a real gamepad:** not run. That Windows games ignore these settings is by code reading.
- **Windows and Linux:** not run.

## 7. Residual risks
- The shared data of games with the same file name (3.2).
- DEF-021 changes the same function in `scope.js`. After it is merged with this branch, rerun `scope.test.js`, `gameSettings.render.test.js` and T-CWN-3, 4.

No project file was changed. My Chrome is closed and no process of mine is running. The scripts are in `/private/tmp/claude-501/s/837890841234/scratchpad/d019/tool`.

---

# Addendum to the DEF-019 test report (r1): T-CWN-3, 4 and T-SCP-4, 5 after the merge with DEF-021
Date: 2026-12-24. For `docs/05-quality/reports/tester/2026-12-23-test-report-def-019-r1.md`.

## Verdict
**PASS for all four targets on merged main.** No defects found. The PASS of DEF-019 stands after the merge.

- **Build tested:** a clean `git archive` extract of origin/main at 034436c, which contains 4735dc9. Main moved to 15eac09 while I tested; that commit changes only docs.
- **Environment:** macOS, Node 23, headless Chrome, a stand-in backend with seeded data.

## Why the rerun was needed
Since 7798bde, DEF-021 changed `editedScope` in `ui/src/lib/scope.js`, and the load and save code of `Controls.svelte` and `Macros.svelte`. Controls now drops a save when the bindings on screen belong to an earlier choice. I therefore also checked that normal saves with a Windows choice still go through; they do.

## Targets
Each was checked with four stored choices, all still in the library: PC (Windows), a Windows game that shares its file name with a console game, another Windows game, and a Steam game.

| Target | Result |
|---|---|
| T-CWN-3 | Controls reads "All games", has no note and shows the general bindings (dead zone 35%, not the saved Windows values). The stored choice is kept |
| T-CWN-4 | Removing one key sends one `set_controls`, the general save, and nothing for Windows or the game. The key is still gone when Controls is opened again |
| T-SCP-4 | Display, Gameplay and Sound read "All games", with no "customised" tag |
| T-SCP-5 | The stored choice is unchanged after opening Settings, changing a switch there and going back to Controls. The switch sends only `set_game_settings`, the general save |

## Checks

| Check | Result |
|---|---|
| Focused check of the four targets | run: 4 of 4 choices pass |
| My full DEF-019 target checks on this build | run: 84 of 84 pass, no page errors |
| Random-press data safety, one sequence, 18 starting choices, 120 presses each | run: 18 of 18 pass |
| `scope.test.js`, `macros.test.js`, `gameSettings.render.test.js` | run: 18 of 18 pass |
| `npm run build` | run: ok |
| Full UI test suite | skipped: not asked for in this rerun |
| cargo | skipped: no Rust changed since 7798bde |
| docs-linkcheck | skipped: no docs in this check |

In the random-press run, nothing saved for Windows changed. The only exception is the entries a console game and a Windows game share because of the same file name, and only when the console game itself was edited. That is the known limit in section 3.2 of the report.

## Correction to the report already filed
Sections 2 and 3.2 give the wrong number of random-press runs. Please change "28 runs" to **36 runs** and "14 starting choices" to **18 starting choices**, with two sequences each. All 36 passed, so the conclusion does not change.

## Still not proven
As in section 6 of the report: the real backend writing real files, the packaged app and WebKit, and a real Windows or Steam game.

No project file was changed, and my Chrome is closed.
