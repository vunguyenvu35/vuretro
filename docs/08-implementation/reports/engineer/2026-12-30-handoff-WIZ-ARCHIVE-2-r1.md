---
id: HANDOFF-WIZ-ARCHIVE-2-r1
status: draft
date: 2026-12-30
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (11g, "Step 2"); docs/01-business-analysis/spec/wiz-archive.md (REQ-WIZA-70, 71, 72)
links: docs/04-wbs/context/WIZ-ARCHIVE.md
---
Role: engineer

# Handoff — WIZ-ARCHIVE step 2, the honest copy branch, r1
- Branch: `design/WIZ-ARCHIVE-2`, from main cf272dbf, with main c63eb9e7 (step 4b) merged in. First part: 386914b7 (tests), 93533416 (code). After the TA's rulings: f8c071f9 and e5f1f501 (tests), 472004e4 and **7fff8e8b** (code, tree `f36965dc105c56f022bbebec1bf9e80dca9af920`); after it only this report and the context note. Run on: this Mac (macOS, x86_64 toolchain).
- Clean handoff (PRO-34): the worktree is clean; the scoped checks ran on a `git archive` extract of 7fff8e8b: exit 0.
- Page build: none, the page did not change. The only code file is `crates/library/src/adapters/wine_installer.rs`.
- Estimate 45 min, then 30 and 20 for the rulings; actual about 20 and 20 min, the waits for the lock included. No child agents. Context note updated: yes.

## 1. Done
| Requirement | What | Test |
|---|---|---|
| REQ-WIZA-70, 72 | `check_installed_game` in `install_game_logged`, after the name checks and before the engine is asked for: no game program in the folder, or an `.msi`, gives the message of the spec | B1, B2: `a_folder_without_a_game_program_is_refused_before_anything_is_made` (7 folders), `the_name_is_checked_before_the_folder_of_the_game`, `a_folder_with_a_game_program_at_any_depth_is_copied_and_the_original_stays` |
| REQ-WIZA-71 | after a copy with no game program: its own text; after the move of an archive: the text of `NoGameProgram` | B3: `a_copy_that_lost_the_game_program_says_so_and_adds_nothing`, `a_moved_game_that_lost_its_program_says_what_the_archive_holds` |
| the rulings of the TA | refusing uses `surely_no_game`, before and after the copy; `is_helper` and `has_game` stay as they were | `only_a_name_that_is_surely_a_helper_is_refused`, `a_game_whose_name_holds_a_helper_word_is_copied_and_added`, `a_copied_program_that_ranking_leaves_out_does_not_blame_an_installer` |
| | the check follows links to folders as the copy does; a folder that cannot be read gives the system's error when no game program is found | `a_game_program_behind_a_link_to_a_folder_is_found_and_copied`, `a_folder_with_links_in_a_circle_and_no_program_is_refused`, `a_folder_that_cannot_be_read_gives_the_error_of_the_system` |
| **added on the TA's advice**, row "`copy_tree` needs a guard" | the copy does not go into itself when the app's data lies below the chosen folder or a link in it; discs that are folders share this | `a_copy_does_not_go_into_itself` |
| installer unchanged | same text and same choice | B4: the three tests of before, unchanged, and `an_installer_that_leaves_only_a_helper_is_still_taken` |
| links | one that leads back to a folder being copied, or only to links in a circle, is left out and logged | B5: `a_copy_ends_when_links_lead_back_to_a_folder_that_is_being_copied` (5 shapes), `a_plain_link_in_a_copied_folder_is_followed_as_before` |

## 2. How to run
From an empty folder with a clean extract of the head and a stub `ui/dist/index.html`:
```
export BUILD_ROLE=tester C=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target T=$(mktemp -d)
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo} RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
tools/build-once.sh run taskpolicy -c utility env HOME=$T CARGO_BUILD_JOBS=3 C=$C CARGO_TARGET_DIR=$C/root \
  CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" bash checks.sh
```
`checks.sh`:
```
find crates src-tauri/src -name '*.rs' -exec touch {} +
P="-p vuretro-library -p vuretro-runner"
cargo fmt --all --check; cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy $P --all-targets -- -D warnings; cargo test $P --no-fail-fast
export CARGO_TARGET_DIR=$C/tauri
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --no-fail-fast
```
Only this file and the archive: `cargo test -p vuretro-library --lib -- wine_installer archive::`.

## 3. Self-check results, not a PASS confirmation
- Red first, first part: 4 of 8 new tests failed on the old code; the other 4 hold the behaviour of that day. Rulings: the tests of the links, of the copy into itself, and then all 4 of the strict rule failed before their code. A first form of the `Dispatch` test, in `rank.rs`, was red and was dropped with the TA's second ruling; `rank.rs` is as on main.
- fmt, clippy `-D warnings`, tests of library, runner and src-tauri: exit 0, 0 failed. Library 1062 (29 ignored) and `backup_safety` 8; src-tauri 98.
- Broken on purpose, each caught. First part, 4: no check before; `.msi` not refused; no check after; loops not seen. Rulings, 3: the broad rule refuses; an unread folder counts as empty; the destination not known. The clean code was built again under the same hold: 430 passed.
- Skipped: page tests and pictures (page not touched), the full suite (CD-006), controls, settings, play (not touched, not dependents), core (changed only by main's step 4b).

## 4. For the TA and the BA
- TA, by reading: the names of the ruling are still helpers elsewhere. `is_preinstalled` finds "patch" in `Dispatch.exe` and `Patchwork.exe`, so the wizard offers "An installer" first, and the person must choose "installed already". `decide` uses `is_helper`, so an archive with only such a program is still told to hold only helpers. Beside another program that is no helper, ranking puts that one first.
- TA: a program named `InstallShield....exe` passes the strict rule, but ranking never takes it; the copy then ends with the text of REQ-WIZA-71, not with the words of an installer.
- TA: two links that only point to each other were an error of the copy; now they are left out. A link to nothing is still an error.
- TA: the log line of a left-out link or folder is mine: "... is left out: copying it would never end". The spec has no text for it.
- The two lines in 11g ("has_game_program new") are the TA's words, as handed on by the coordinator.
- BA (from 11g): the sentence of REQ-WIZA-70 is untrue when a game program lies beside the chosen `.msi`. The spec's text is used as it is.

## 5. Not verified, known limits
- No real Wine, no real game, no click through the wizard: a stand-in for Wine and made-up files only. Only on this Mac; nothing on Linux or Windows.
- By reading: a game named exactly "Installer" or "Common Files", or starting with "InstallShield", still fails after the copy, because its own folder looks like an installer's engine. It failed before too; the text is now that of REQ-WIZA-71, which is untrue there. Out of scope, for the PM to log.
- `native/templates` (the Windows made once per engine) stays after a failure of REQ-WIZA-71, as after any failed install; `native/pc` is as before.
