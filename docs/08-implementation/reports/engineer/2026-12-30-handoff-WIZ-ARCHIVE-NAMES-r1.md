---
id: HANDOFF-WIZ-ARCHIVE-NAMES-r1
status: draft
date: 2026-12-30
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (11g, "Step 2"); docs/01-business-analysis/spec/wiz-archive.md (REQ-WIZA-13 to 16, 55, 70 to 72); rulings of the TA of 2026-12-30, handed on by the coordinator
links: docs/08-implementation/reports/engineer/2026-12-30-handoff-WIZ-ARCHIVE-2-r1.md; docs/04-wbs/context/WIZ-ARCHIVE.md
---
Role: engineer

# Handoff — WIZ-ARCHIVE: names like helpers, DEF-A and DEF-B of step 2, r1
- Branch: `design/WIZ-ARCHIVE-NAMES`, from `design/WIZ-ARCHIVE-2` (7638da87), main 3c44373c (step 5b) merged in. **Tested commit: e768a747, tree `1f859471919222b71ac45f8b62668668f240dd01`**; after it only this report and the context note. Run on: this Mac (macOS, x86_64 toolchain).
- Clean handoff (PRO-34): the worktree is clean; the scoped checks ran on a `git archive` extract of e768a747: exit 0.
- Page build: none made; the page is as on main.
- Estimate 40 and 35 min; actual about 32 min in all, the waits for the lock included. No child agents. Context note updated: yes.

## 1. Done
**Names** (b4392fd1 tests, 3e67eb33 code). One place, `archive/rank.rs`: `surely_no_game` moved there; `how_helper(rel, game)` says `Surely`, `Likely` (the word stands by itself: `GameConfig`, or a known tool), `LooksLike` (inside a longer word: `Patchwork`) or `No` (also when the program has the name of the game).
| Case | Now |
|---|---|
| an archive with only such a game | it is the game; "only setup helpers" is for sure helpers and redistributables |
| `Dispatch`, `Patchwork`, `LunarCommander` beside another game | a question, the other first; no question when the archive's name tells |
| the four names beside a real installer | a question, the installer first |
| `GameConfig`, `7z`, `UE4PrereqSetup`, redistributables... beside a game or an installer | no question, as before |
| the wizard's first choice for the four names | "installed already" when two things lie beside the program; for `Dispatch` and `Patchwork` one of them must be a `.dll` or a folder that is not a crack or the like. Else "An installer" |

**DEF-B and DEF-A** (6276a8ae tests, 0154058b code):
- `check_installed_game` refuses a folder that holds the data folder or `native/pc`, with the Designer's text.
- `keep_out(from, to)`: the copy, a disc that is a folder, and the check never enter the folders around the game or around the copy.
- `surely_no_game` knows `physx...`, `xnafx...`, `ndp` with a digit, and `...prereqsetup...`.
- Spec lines for the BA's review, a commit of their own: 82a39173. Two rows in design 11g, by the TA's ruling.

## 2. How to run
As in section 2 of the step 2 handoff (`checks.sh` there), from a clean extract of the head. Only these parts: `cargo test -p vuretro-library --lib -- wine_installer archive::`.

**Safety when breaking on purpose:** never let a broken rule copy from the real `/` or home. The refusal tests stop at the first log line, before any copy; `/` is tried on `keep_out` alone.

## 3. Self-check results, not a PASS confirmation
- Red first: names, 7 of 9 new tests failed on the old code (the other 2 hold today's behaviour). Rulings: 8 failed; `a_program_of_another_game_in_the_data_folder_can_still_be_chosen` holds today's behaviour. The test of `keep_out` itself came with the code.
- fmt, clippy `-D warnings`, tests of library, runner and src-tauri: exit 0, 0 failed. Library 1080 (29 ignored) and `backup_safety` 8; src-tauri 99. The names alone, on 3e67eb33: the same set, exit 0, library 1071.
- Broken on purpose, each caught. Names, 4: the broad rule drops; a doubtful name is no candidate; the game's name does not count; the first choice needs no data. Rulings, 4: own files not refused; folders around the game, and around the copy, not kept out; `prereqsetup` not known. The clean code was built again under the same hold: 447 passed.
- No test of main changed. Two tests of step 2 changed by the ruling: the case `above` of the loops (the folder above is left out whole), and `a_copy_does_not_go_into_itself` (the way to the copy is left out whole).
- Skipped: page tests and pictures (the page is as on main), the full suite (CD-006), core, controls, settings, play (not changed here, not dependents).

## 4. For the TA
- `Configurator.exe` beside another game is not asked about: "config" already puts a name behind the others (REQ-WIZA-14). Beside an installer it is asked, and so is a real `gameconfig.exe` in one word.
- `gamepatch.exe` or `autopatch.exe` in one word cannot be told from `Dispatch.exe`: beside a game whose name the archive does not tell, they now lead to a question.
- A disc image beside a name that only looks like a helper is still the disc, without a question, unless the archive has the program's name.
- Redistributables that `surely_no_game` does not know (`directx_Jun2010_redist.exe`) are still dropped from archives by `is_redistributable` (REQ-WIZA-55), so there dropping does not rest on `surely_no_game` alone.
- `has_game` stays broad: an installer that leaves only `Dispatch.exe` is still run a second time in a window. The `helper` flag in the list of programs of a game is broad too.
- The place of the data counts also before the data folder is there (`real_path` takes the nearest folder that is).

## 5. Not verified, known limits
- No real Wine, no real game or archive, no click through the wizard; made-up files only. Only on this Mac.
- By reading: a link to a folder that is not around the game or the data (another disk, `Documents`) is still followed and copied whole. A chosen folder that does not hold the app's data, such as `Downloads`, is still copied whole.
