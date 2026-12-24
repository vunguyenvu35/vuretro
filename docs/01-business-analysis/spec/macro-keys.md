---
id: SPEC-MACRO-KEYS
status: approved (stakeholder, 2026-12-24: "Duyệt cả hai", CD-044)
date: 2026-12-24
author-role: ba
sources: defect DEF-MACRO-KEYS (called DEF-024 in the tests), confirmed and described by the coordinator 2026-12-24; stakeholder decision 2026-12-24 to fix it now ("Sửa luôn", relayed by the coordinator); BA read of the code on branch defect/DEF-MACRO-KEYS (nothing was run) - crates/controls/src/macros.rs, crates/runner/src/main.rs, crates/core/src/service.rs, ui/src/lib/macros.js, ui/src/components/Macros.svelte, ui/src/components/MacroProfile.svelte
links: docs/09-user-guide/MACROS.md, docs/02-architecture/DATA-DICTIONARY.md (macros.json)
---
# A game's macros stay with that game, whatever dots its name has

Level 2 (it concerns stored user data). Sourcing: "decision" = the stakeholder's, relayed by the coordinator; "observation" = read in the code; "BA" = follows from the rule, for the stakeholder to see at review.

## Problem (observation)
Macros, profiles and the profile in use are stored under the game's name. The extension is cut off when the name is made, then the stored name is cut at its last dot again on every load and save, and once more when the game starts. "Dr. Mario (U).nes" ends up as "dr". Its macros then seem lost, are overwritten by those of "Dr. Robotnik", or play in another game.

## The rule
A macro belongs to **the game's file name without its last extension, the extension cut exactly once, letter case ignored**. This name is the game's *key*. The folder is not part of it. A key that is already stored is taken as it is and only lower-cased; it is never cut again.

| File | Key |
|---|---|
| Dr. Mario (U).nes | dr. mario (u) |
| Super Mario Bros. 3 (U).nes | super mario bros. 3 (u) |
| S.T.U.N. Runner (U).lnx | s.t.u.n. runner (u) |
| MSlug2.zip | mslug2 |
| plain (no dot) | plain |
| .hidden (the only dot is the first character) | .hidden (there is no extension to cut) |
| game. (ends with a dot) | game |

## Requirements
| ID | Requirement | Source |
|---|---|---|
| REQ-MACROKEY-01 | The key follows the rule and the table above, and is the same in the Macros screen, the game's details, the saved file and the running game | decision; the last two rows: BA, as the screens do today |
| REQ-MACROKEY-02 | A stored key is only lower-cased on load and save, for macros, profiles and the profile in use alike. Saving again changes nothing | decision |
| REQ-MACROKEY-03 | Adding, changing, renaming and deleting a macro or a profile, and choosing the profile in use, act on that game only | decision |
| REQ-MACROKEY-04 | A running game plays its own macros and those of its profile in use, plus the system's and the global ones as today; never those of a game with another key | decision |
| REQ-MACROKEY-05 | Entries already stored under a cut key stay in the file. They are not moved to a guessed owner, and the app does not say whose they were | decision (the user was told; see "Existing files") |
| REQ-MACROKEY-06 | Nothing changes for games whose names have no dot before the extension, nor for the other cleaning rules (empty lists dropped, at most 50 profiles, a profile in use must exist) | decision; cleaning rules: observation |
| REQ-MACROKEY-07 | (DEF-025) Letter case is ignored for accented and other non-English letters too, by the same rule in the page and in the app: "POKÉMON.gb" has the key "pokémon", and macros already saved for it are found again | decision (CD-044) |

## Acceptance criteria
Each is checked on a real macros file in a temporary folder, with the app's data read again after the save.
- [ ] AC-01 (REQ-01): every row of the table gives the key shown, in the app and in the UI helper.
- [ ] AC-02 (REQ-02, 03): Given "Dr. Mario (U).nes" with a macro, a profile and that profile in use, When it is saved and the app restarts, Then all three are still there under "dr. mario (u)".
- [ ] AC-03 (REQ-02): Given the same for "S.T.U.N. Runner (U).lnx", When it is loaded and saved four more times, Then the file is identical after each save.
- [ ] AC-04 (REQ-03): Given macros for "Dr. Mario (U).nes" and "Dr. Robotnik (U).md", When one game's macro is renamed, then deleted, Then the other game's macros are unchanged. The same holds for profiles.
- [ ] AC-05 (REQ-03): the profile of "Dr. Mario (U).nes" can be chosen, and set back to none, from the game's details without an error.
- [ ] AC-06 (REQ-04): Given a macro only for "Super Mario Bros.nes", When "Super Mario Bros. 3 (U).nes" is started, Then that macro does not play; it still plays in "Super Mario Bros.nes".
- [ ] AC-07 (REQ-04): "Dr. Mario (U).nes" plays its own macro and that of its profile in use.
- [ ] AC-08 (REQ-05): Given a file with an entry "dr", When macros are added for both "Dr." games, Then the entry "dr" is still in the file and plays in neither.
- [ ] AC-09 (REQ-06): "MSlug2.zip" finds and plays the macros an existing file holds under "mslug2".
- [ ] AC-10 (REQ-07): Given a file that holds macros and a profile under "pokémon", When "POKÉMON.gb" is started, Then its macros play, and the profile can be chosen from the game's details.

**Expected values that change on purpose.** The tests `players_and_config_rules` and `profiles_are_cleaned_when_saved` store a full file name ("MSlug2.zip", "FSwords.zip", "fswords.zip") as a key and expect it to be cut on save. Under REQ-MACROKEY-02 it becomes "mslug2.zip" / "fswords.zip". The Engineer may change these values, or store proper keys; no other expectation in them changes.

## Existing files
- A macro that plays today only through a cut key stops playing and has to be made again under its game. The user was told this.
- A cut key can also be a real game's key: macros made for "Super Mario Bros. 3" may sit under "super mario bros". They keep showing and playing in "Super Mario Bros.nes", because the file does not say who made them. The user can delete them there.
- Going back to an older version and saving macros there brings the fault back: that version cuts the keys again, and entries can be lost. Only opening it changes nothing in the file.

## Unchanged, and out of scope
- Two games with the same file name, in any folders or systems, share one entry, as today.
- A game file renamed on disk is another game to the macros, as today.

## Architecture
No change: same file, same format, same modules. Only the way a stored key is read back is corrected.

## Open questions
None for the stakeholder.
