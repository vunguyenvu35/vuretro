---
id: HANDOFF-DEF-030-r1
status: draft
date: 2026-12-24
author-role: engineer
sources: section 5 of the handoff of DEF-029 (branch defect/DEF-MACRO-NAME)
links: DEF-030
---
Role: engineer

# Handoff: DEF-030, `open = setup.exe` breaks the installer search, r1

- Branch: `defect/DEF-AUTORUN`, cut from `19eb7e0`. Tests `aeeff0b` (failing), fix and code head `abb2e5c`; on top of it only this report and the defect number in the changelog. Environment: one Mac, macOS arm64.
- Clean handoff (PRO-34): `git status --porcelain` is empty after this commit. The Rust checks of section 3 ran on a clean `git archive` extract of `abb2e5c`.

## 1. Done
- `crates/library/src/adapters/wine_installer.rs`: one helper, `autorun_installer`, reads a line of `autorun.inf` for both `find_installer` (a folder) and `installer_in_iso` (a disc image). It trims the value before it looks for ".exe", not after.
- A path in quotes is now read without its opening quote. Before, such a line was never matched and a usual name (`SETUP.EXE`...) was taken instead. So a disc that has both now gets the installer its `autorun.inf` names.
- Two tests go through the two real functions, over 18 lines each, with CRLF, LF and no line end. The disc image is a small ISO the test writes itself, so no tool is needed and it runs on every system.
- One line in `CHANGELOG.md`.

### What the person sees today, when it panics (by reading the code, not tried)
| Way in | Effect |
|---|---|
| PC wizard, a disc image is chosen (`inspect_pc_installer`, `src-tauri/src/commands/pc.rs:108`) | **Most likely the whole app closes.** The command is not `async`, so it runs inside the web view's callback (`extern "C"` in wry 0.57.2, no `catch_unwind`), where a panic ends the process. It happens on choosing the file, before anything is installed. |
| "Run the installer" of a disc in the library (`run_pc_installer`, `src-tauri/src/commands/launch.rs:220`) | The app stays open. The panic is caught by `spawn_blocking` and shown as a raw message ("task ... panicked ..."). `pc-prepared` is then never sent, so the "Setting the game up" card stays. |

## 2. How to check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-autorun
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo test --locked -p vuretro-library autorun
cargo fmt --all --check
cargo clippy --locked -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test --locked -p vuretro-library -p vuretro-runner
# the app is a workspace of its own and needs the folder ui/dist (npm run build, or an empty page)
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| New tests before the fix | both fail: "end byte index 14 is out of bounds", at the old lines 3129 and 3602 |
| `cargo fmt --all --check` (worktree) | clean |
| clippy: library, runner, app | clean |
| Tests: library, runner | 733 passed, 0 failed, 19 ignored |
| Tests: app (`src-tauri`), with a placeholder `ui/dist/index.html` | 29 passed, 0 failed |
| docs-linkcheck | 144 problems before and after this report, none in it |
| UI tests, `npm run build`; controls, core, play | skipped: no UI code changed; those crates do not depend on library |

The first six lines of the test table are ones that worked before: the run before the fix got past them and stopped at the seventh.

## 4. Spec gaps
None found. No expected value of an existing test was changed.

## 5. Not done, for the backlog
- `find_program` (same file, the program Play starts) reads `autorun.inf` with its own code. It cannot panic, but does not read a path in quotes.
- `autorun.inf` is read as UTF-8. One in an old Windows code page with accented letters in the path does not match its file; the usual names are tried instead.
- `pc_recipes.rs:185` (`program_in_game`): DEF-031; the helper does not cover it.
- If a panic happens in `run_pc_installer`, the card stays, whatever the cause.

## 6. Not verified
The real app (what the person sees before and after), a real disc or disc image, a real install, Ubuntu and Windows.
