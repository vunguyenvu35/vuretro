---
id: HANDOFF-WIZ-ARCHIVE-NAMES-r2
status: draft
date: 2026-12-30
author-role: engineer
sources: the FAIL of round 1 (DEF-1 to DEF-3) and the direction for the fixes, handed on by the coordinator; docs/01-business-analysis/spec/wiz-archive.md (REQ-WIZA-14, 16, 70)
links: docs/08-implementation/reports/engineer/2026-12-30-handoff-WIZ-ARCHIVE-NAMES-r1.md; docs/04-wbs/context/WIZ-ARCHIVE.md
---
Role: engineer

# Handoff — WIZ-ARCHIVE: names like helpers, r2
Read with r1. Where the two differ, this one counts: the parts of r1 about `Likely` names and about `gamepatch`, `autopatch` and `gameconfig` are out of date.
- Branch: `design/WIZ-ARCHIVE-NAMES`, main 3c44373c merged in. **Tested commit: fa986088, tree `811e800ffab05a2e6d01545a8868226f09118310`**; after it only this report and the context note. Run on: this Mac (macOS, x86_64 toolchain).
- Clean handoff (PRO-34): the worktree is clean; the scoped checks ran on a `git archive` extract of fa986088: exit 0.
- Page build: none; the page is as on main.
- Estimate 40 min; actual about 16 min, the waits for the lock included. No child agents. Context note updated: yes.

## 1. Fix round
| Defect | Fix | Test |
|---|---|---|
| DEF-1 | `Doubtful` ranks below `Demoted`. In an archive it is a candidate only beside an installer or an ordinary game; with a launcher only, the launcher is the game | `a_launcher_is_before_every_name_with_a_helpers_word` (`rank`), `a_launcher_beside_a_name_with_a_helpers_word_is_the_game` (`decide`) |
| DEF-2 | a word by itself (also in camel case), a known tool, or the word with a common one or with the game's name (`autopatch`, `mygamepatch` in "My Game") is a helper as on main, and never a game in an archive | `an_archive_with_only_a_tool_or_a_patch_says_only_helpers`, `helpers_in_one_word_beside_a_game_or_an_installer_are_no_question` |
| DEF-3 | folders are compared by path and by volume and number (Unix). For a folder on the macOS data volume, `/System/Volumes/Data` and what is above it count as folders around it | `a_folder_that_holds_the_data_is_known_by_its_other_path`, `a_copy_never_enters_the_folders_around_it_by_their_other_path`, `a_folder_is_the_same_by_its_path_or_by_its_number` |
| the uncaught break | the message of a doubtful name with too little beside it is that of any other name (`NoProgram`) | `a_game_named_like_a_helper_with_too_little_beside_it_is_not_blamed_on_helpers` |

| Name, in an archive | main | now |
|---|---|---|
| `autopatch`, `gamepatch`, `hotpatch`, `vpatch`, `xpatch`, `patchw32`, `gameconfig`, `winconfig`, `d3dconfig`, `autoconfig`: with a launcher / with a game / with an installer / alone | launcher / game / installer / only helpers | the same |
| `unarc`, `7z`, `BsSndRpt`, `notification_helper`, `AutoUpdate`, `GameUpdater`, `GameSetup`, `MyGame-Patch`, `MyGame_v1.2_update`: alone | only helpers | the same |
| `Dispatch`, `Patchwork`, `LunarCommander`: alone / with a game / with an installer / with a launcher | only helpers / the other / installer / launcher | the game / a question / a question / launcher |
| `Configurator`: the same | as above | the game / the other / a question / launcher |

When the archive has the name of one of the four, that program is the game, also beside another one or a launcher.

## 2. How to run
As in r1. The macOS tests of DEF-3 only compare; nothing is copied there.

## 3. Self-check results, not a PASS confirmation
- Red first: 8 tests failed on the code of r1. The tests of `keep_out` by the other path and of the comparing function came with the code; the test of the message held already.
- fmt, clippy `-D warnings`, tests of library, runner and src-tauri: exit 0, 0 failed. Library 1088 (29 ignored) and `backup_safety` 8; src-tauri 99.
- The Tester's own matrix (`probe/names.rs`, `probe/pre.rs`) on this code: only rows of the four names differ from main, and every archive row of the four is as in round 1.
- Broken on purpose, 3, each caught: a doubtful name beside a launcher; a doubtful name blamed on helpers; folders known by path only. The clean code was built again under the same hold: 455 passed.
- Tests of r1 changed by the direction, all of this branch, none of main: the order of `a_name_that_only_looks_like_a_helper_...`; `Potion Patch` is out of two tests (a word by itself is a helper again); `gameconfig` beside an installer is no question.
- Skipped: page tests and pictures (the page is as on main), the full suite (CD-006), core, controls, settings, play.

## 4. For the TA to rule on
- The list of common words beside the helper word: v, x, w, game, auto, hot, win, d3d, dx, video, sound, input, key, my. A name in one word that no list settles (`enginepatch`, or `mygamepatch` when the archive is not called My Game) is still doubtful: alone it is added as the game, beside a game or an installer it is asked about.
- `Potion Patch` in an archive is "only setup helpers", as on main; chosen as a file in its folder it is still added (`surely_no_game`).
- `/System/Volumes/Data` is written into the code: its own number is not that of `/`, so comparing numbers alone does not find it.

## 5. Not verified
- No real Wine, no real game or archive, no click through the wizard. Only on this Mac; on Windows the path alone counts.
