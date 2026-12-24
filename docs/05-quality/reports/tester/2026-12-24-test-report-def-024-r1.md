---
id: TEST-DEF-024-r1
status: draft
date: 2026-12-24
author-role: tester
sources: docs/01-business-analysis/spec/macro-keys.md; docs/03-design/DEF-024/tech-design.md; docs/08-implementation/reports/engineer/2026-12-24-handoff-DEF-024-r1.md
links: DEF-024; DEF-025; CD-044
---
Role: tester

# Test report — DEF-024 and DEF-025 r1
- Build tested: a8a45fd. The worktree was clean at the start and at the end, on the same head. Tested on a clean `git archive` extract with its own cargo target folders.
- Date: 2026-12-24. Environment: one Mac, Darwin 27.2.0, rustc 1.100.0 (x86_64 toolchain), Node 23.0.0.

## 1. Verdict: PASS
Every requirement and acceptance criterion holds, nothing saved was lost, and there are 0 blocker or major defects in the change.

## 2. Figures
Scope: `crates/controls`, `crates/core`, `crates/library` (test only), `crates/runner`, one UI test file and docs.

| Check | Result |
|---|---|
| fmt, root and src-tauri | run: clean |
| clippy `-D warnings`: controls, core, library, play, runner, src-tauri | run: clean |
| controls tests | run: 43 passed |
| core tests | run: 129 + 4 + 161 passed, 1 ignored |
| library tests | run: 643 + 16 passed, 18 ignored |
| play tests | run: 107 passed |
| runner tests | run: 72 passed, 1 ignored |
| src-tauri tests | run: 29 passed |
| `macros.test.js` | run: 10 passed |
| UI build | run: done |
| docs-linkcheck | run: 144 problems on main eb089d5 and 144 on the branch, identical lists |
| Trial merge with main eb089d5 and b7543da | run: no conflict |
| Trial merge with eb089d5 and STEAM-TRAY-1 d30c156 | run: `CHANGELOG.md` conflicts, no other shared file. With both sides kept: fmt clean, 19 + 16 macro tests pass, `cargo check` of library, play, runner and src-tauri clean |
| Other UI tests, ui-shots scenarios | skipped: no UI product code changed |
| Full suite | skipped: not asked for (CD-006) |
| CI | skipped: switched off by the user |

## 3. Defects
**New: none.**

**Old, outside this change, for the backlog:**
- **OLD-1, major (proposed): a long macro name with accented letters makes every macro save fail.** `self.name.truncate(60)` (`crates/controls/src/macros.rs:164`; line 157 on main 034436c) cuts at 60 bytes and panics when that falls inside a letter. Reproduced on the old and the new build with "a" followed by 40 "é". The page allows 60 characters, so a Vietnamese or French name can reach it. What the packaged app does then was not tried.

**Remarks, trivial, not blocking:**
- No committed test fails when stored keys are lower-cased for English letters only. The product is right, and the page always writes lower case.
- No test covers the call in the runner's `main.rs`, as the handoff says.
- MACROS.md says "versions up to 0.1.7". This build still calls itself 0.1.7, so a local build made today has the fix under the same number.

## 4. Beyond the suite

**Keys: page against Rust.** The page's `gameKey` ran in macOS's own JavaScriptCore and in Node.
- 47 hand-made names: no difference. They cover one, two and more dots, `.hidden`, `game.`, `game..`, no extension, `Game.tar.gz`, `x.nes.zip`, Windows paths, "İ", final sigma, "ẞ", Greek, Japanese and emoji. The old build gave 15 different keys.
- 4,448,252 generated names, covering every Unicode character: 518 differ in JavaScriptCore, against 2,227,050 before.
  - Those I listed involve very new or unassigned characters, or private-use ones next to a capital sigma.
  - Effect: such a game's macros would not be found. This is old and has no practical weight.
- Composed "É" and decomposed "É" give two different keys, the same on both sides. Page and runner start from the same path, so they agree. A file whose name is re-encoded counts as a renamed file, as before.
- Lower-casing a Rust key again never changes it.

**Saved data.** The file held old cut entries, right entries, profiles and profiles in use.
- Load and save: every entry equal. Five more rounds: identical file.
- Editing two other games through the real `App`: only those two entries changed.
- Backup and restore: identical file.
- Two stored keys that become equal: the lower-case one wins and the other is dropped. For English letters this was so before. For accented letters it is new ("pokÉmon" beside "pokémon"), but no version of the app writes such a key, so only a hand-edited file can lose an entry. An empty list does not replace a filled one.
- Old build saving the new file: the fault comes back, as the user accepted.

**What plays, same file.**

| Game | New build | Old build |
|---|---|---|
| Dr. Mario (U).nes | its own | its own, plus Dr. Robotnik's profile |
| Dr. Robotnik (U).md | its own | Dr. Mario's, plus its own profile |
| Super Mario Bros. 3 (U).nes | none of Super Mario Bros.'s | Super Mario Bros.'s |
| POKÉMON.gb | its own and its profile | neither |

System and global macros still play.

**Real page.** The built page ran in headless Chrome with sample games renamed to dotted and accented file names. Its macro calls were answered by the real `App` on a temporary folder.
- A Turbo macro added to "Dr. Mario (U).sfc" was still there after 1.3 s, after its key was pressed, and after a reload.
- Adding, renaming and deleting a macro in "Dr. Robotnik (U)" left Dr. Mario's entries alone.
- A new profile was saved. "None" and back worked from the details of both "Dr. Mario (U)" and "POKÉMON", without an error.
- I looked at the screenshots of the Macros page and the game details: correct.

**Tests seen failing.**
- With the old product code, 5 controls tests and 12 of the 16 library tests fail.
- Undoing one part at a time (games, profiles, profile in use, `.hidden`, accented key, runner lookup) made at least one test fail each time. The exception is the first remark in section 3.

**Callers, by reading.**
- `crates/runner/src/main.rs:284` passes `&rom`, the uncut `--rom` path. The launcher passes the game's path unchanged.
- `set_active_macro_profile` gets `game.path` from the page.
- I found no use of macros in netplay or replay code.
- Key bindings, cheats and per-game settings use their own names and do not call the changed functions. Their three pinned tests pass with old and new code.

**Changed expectations.** `mslug2.zip` and `fswords.zip` are what the spec says under "Expected values that change on purpose". No other expectation changed in those two tests.

**Changelog and MACROS.md.** Both are true. They tell the user to make the macros again and where to delete old ones.

## 5. Not run, and why
- The packaged app: forbidden for this test.
- A real game, and the real runner window: it could disturb the Steam tests on this Mac. The runner's one-line call is checked by reading only.
- The user's own macros file: not read.
- Windows and Linux: no machine. `for_rom` with a Windows path is not tested; the key itself is.
- The fault on the old page: not repeated in the browser; shown on the old build with data and tests.

## 6. Traceability

| Criterion | Requirement | Result | Evidence |
|---|---|---|---|
| AC-01 | REQ-01, 07 | pass | key comparison, name tables on both sides |
| AC-02 | REQ-02, 03 | pass | real page and `App`, committed tests |
| AC-03 | REQ-02 | pass | committed test; own file identical after five more saves |
| AC-04 | REQ-03 | pass | real page for macros, committed test for macros and profiles |
| AC-05 | REQ-03 | pass | real page |
| AC-06 | REQ-04 | pass | own data, committed test |
| AC-07 | REQ-04 | pass | own data, committed test |
| AC-08 | REQ-05 | pass | own data, committed test |
| AC-09 | REQ-06 | pass | own data, committed test |
| AC-10 | REQ-07 | pass | real page and own data |

No requirement is uncovered.

## 7. Residual risks and recommendations
- After the local build, the user can add a macro to one game with a dot in its name, restart the app and play it. That covers what was only read here.
- Fix OLD-1 soon: it stops macros from being saved.

---
**Defect report text for OLD-1** (the PM assigns the number)

Role: tester
- Title: a long macro name with accented letters makes saving macros fail.
- Severity: major (proposed). Old: present on main 034436c. Not caused by DEF-024.
- Steps: give a macro a name of at most 60 characters whose 60th byte falls inside an accented letter, for example "a" followed by 40 "é", then save.
- Expected: the name is shortened at a whole letter and everything is saved.
- Actual: panic `assertion failed: self.is_char_boundary(new_len)` at `crates/controls/src/macros.rs:164`, and nothing is written.
- Evidence: the same `macros.json`, loaded and saved with the old and the new build, panics in both. Not tried in the packaged app.
- Direction: cut by characters, as profile names already are.
