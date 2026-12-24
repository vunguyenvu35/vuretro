---
id: HANDOFF-DEF-029-r1
status: draft
date: 2026-12-24
author-role: engineer
sources: the row DEF-029 of the backlog (OLD-1 of the DEF-024 test report)
links: DEF-029; DEF-024
---
Role: engineer

# Handoff: DEF-029, a macro name with accented letters stops every macro from being saved, r1

- Branch: `defect/DEF-MACRO-NAME`, cut from `a8a45fd`. Tests `3a0509c` (failing), fix and code head `8c36a8d`; on top of it only this report and the defect number in the changelog. Environment: one Mac, macOS arm64.
- Clean handoff (PRO-34): `git status --porcelain` is empty after this commit. The Rust checks of section 3 ran on a clean `git archive` extract of `8c36a8d`: no failure.

## 1. Done
- `crates/controls/src/macros.rs:167`: a macro name is cut to 60 characters (`MAX_MACRO_NAME`), the way profile names are cut, no longer to 60 bytes. Nothing else of the cleaning changed; names are still not trimmed.
- Three tests in the same file: names kept whole ("a" + 40 "é", 60 Vietnamese characters, an emoji as the 60th, ASCII of 60); names of 61 cut to 60; a `macros.json` that already holds such a name loads. The first two also check the file on disk and that the macros before and after are kept.
- One line in `CHANGELOG.md`.
- The page (`Macros.svelte:440`, `maxlength="60"`) counts UTF-16 units. A character takes one or two of them, so what the page lets through is never more than 60 characters and the app cuts nothing of it. The page is only stricter: at most 30 emoji.

## 2. How to check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-macro-name
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo test --locked -p vuretro-controls macro_name
cargo test --locked -p vuretro-controls a_macros_file_with
cargo fmt --all --check
cargo clippy --locked -p vuretro-controls -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings
cargo test --locked -p vuretro-controls -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
# the app is a workspace of its own and needs the folder ui/dist (npm run build, or an empty page)
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| New tests before the fix (`3a0509c`) | 3 fail, all at the old line 164 (`is_char_boundary`) |
| `cargo fmt --all --check` (worktree) | clean |
| clippy, 5 crates and the app | clean |
| Tests: controls, core, library, play, runner | 1178 passed, 0 failed, 20 ignored |
| Tests: app (`src-tauri`), with a placeholder `ui/dist/index.html` | 29 passed, 0 failed |
| docs-linkcheck | 144 problems, the same list on `a8a45fd` and `8c36a8d`; run before this report was added |
| UI tests, `npm run build` | skipped: no UI code changed |

## 4. Spec gaps
`macro-keys.md` and `MACROS.md` state no limit for names, so nothing there had to change. "Character" is a Unicode code point, as for profile names: a letter written as a base letter plus separate accent marks counts as several, and a name of more than 60 could lose a mark at the cut.

## 5. Same fault elsewhere (not fixed, for the backlog)
Searched by pattern: `truncate`, `[..n]`, `split_at`, `split_off`, `drain`, `replace_range` in `crates` and `src-tauri`, then read where they work on text. A slice spread over several lines could be missed.

| Place | Can it panic |
|---|---|
| `crates/library/src/adapters/wine_installer.rs:3129` (`find_installer`) and `:3602` (`installer_in_iso`) | **Yes, with plain ASCII.** The end of ".exe" is found in the untrimmed value but used on the trimmed one. An `autorun.inf` with `open= setup.exe` or `open = setup.exe` gives "end byte index 10 is out of bounds". With text after the name it cuts at the wrong place instead. The expression was tried alone in a small program; not tried through an install. |
| `crates/library/src/adapters/pc_recipes.rs:185` (`program_in_game`) | In theory: the program's path is cut at the byte length of the recipe's `drive_folder`. Only one recipe has one (`ROADRASH`), and the path would need an accented letter across byte 8. |

The other slices on text cut at a place found in the same text (or its ASCII lower case), or work on bytes: no panic found by reading.

## 6. Not verified
The real app and its page (typing such a name, saving, playing the macro); Ubuntu and Windows; the user's own `macros.json`, which was not read.
