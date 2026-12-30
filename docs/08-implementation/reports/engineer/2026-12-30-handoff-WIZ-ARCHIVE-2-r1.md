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
- Branch: `design/WIZ-ARCHIVE-2`, from main cf272dbf. Tests: 386914b7. Code: **93533416**; after it only this report and the context note. Run on: this Mac (macOS, x86_64 toolchain).
- Clean handoff (PRO-34): the worktree is clean; the scoped checks ran on a `git archive` extract of 93533416: exit 0.
- Page build: none, the page did not change. The only code file is `crates/library/src/adapters/wine_installer.rs`.
- Estimate 45 min; actual about 20 min, the waits for the lock included. No child agents. Context note updated: yes.

## 1. Done
| Requirement | What | Test |
|---|---|---|
| REQ-WIZA-70, 72 | `check_installed_game` in `install_game_logged`, after the name checks and before the engine is asked for: no game program in the folder, or an `.msi`, gives the message of the spec | B1, B2: `a_folder_without_a_game_program_is_refused_before_anything_is_made` (7 folders), `the_name_is_checked_before_the_folder_of_the_game`, `a_folder_with_a_game_program_at_any_depth_is_copied_and_the_original_stays` |
| REQ-WIZA-71 | after a copy with no game program: its own text; after the move of an archive: the text of `NoGameProgram` | B3: `a_copy_that_lost_the_game_program_says_so_and_adds_nothing`, `a_moved_game_that_lost_its_program_says_what_the_archive_holds` |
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
Only this file's tests: `cargo test -p vuretro-library --lib wine_installer`.

## 3. Self-check results, not a PASS confirmation
- Red first, on the old code: 4 of the 8 new tests failed (B1/B2, both of B3, the loops of B5). The other 4 hold today's behaviour and passed.
- fmt, clippy `-D warnings`, tests of library, runner and src-tauri: exit 0, 0 failed. Library 1044 (29 ignored) and `backup_safety` 8; src-tauri 98.
- Broken on purpose, 4, each caught: no check before; `.msi` not refused; no check after; loops not seen. The clean code was built again under the same hold: 186 passed.
- Skipped: page tests and pictures (page not touched), the full suite (CD-006), core, controls, settings, play (not touched, not dependents).

## 4. For the TA and the BA
- TA: the check looks into a folder `Windows` at the top of the chosen folder; `programs_under` alone skips it, and a game that keeps its program there would be refused wrongly.
- TA: a chosen folder that cannot be read gives the system's error, not "no game program".
- TA: a game whose only program is behind a link to a folder is now refused, because the check follows no links (11g). Before, it was copied.
- TA: two links that only point to each other were an error of the copy; now they are left out. A link to nothing is still an error, as before.
- TA: the log line of a left-out link is mine: "... is left out: it leads back to a folder that is being copied". The spec has no text for it.
- BA (from 11g): the sentence of REQ-WIZA-70 is untrue when a game program lies beside the chosen `.msi`. The spec's text is used as it is.

## 5. Not verified, known limits
- No real Wine, no real game, no click through the wizard: a stand-in for Wine and made-up files only. Only on this Mac; nothing on Linux or Windows.
- Not covered by a test: the folder that cannot be read.
- By reading: a game named exactly "Installer" or "Common Files", or starting with "InstallShield", still fails after the copy, because its own folder looks like an installer's engine. It failed before too; the text is now that of REQ-WIZA-71, which is untrue there. Out of scope, for the PM to log.
- By reading: a link to a folder that holds the app's data folder makes the copy copy into itself, as before; 11g covers only folders being copied already.
- `native/templates` (the Windows made once per engine) stays after a failure of REQ-WIZA-71, as after any failed install; `native/pc` is as before.
