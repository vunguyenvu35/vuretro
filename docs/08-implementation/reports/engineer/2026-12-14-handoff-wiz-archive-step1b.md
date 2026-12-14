---
id: HANDOFF-WIZ-ARCHIVE-1B-r1
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (4.2, step 1b); docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step1.md (G-1)
links: docs/01-business-analysis/spec/wiz-archive.md
---
Role: engineer

# Handoff: WIZ-ARCHIVE step 1b r1
- Branch: wiz-archive-step1b (worktree .claude/worktrees/eng-wizarchive-1b), from main b8ba902. Commits: red tests, then code. Environment: macOS, local only.

## 1. Done
- `crates/library/src/archive/decide.rs` (new, pure, names only): `File`, `GameRoot{rel, prune}`, `is_ignored_file`, `is_scene_folder`, `game_root`.
- `unpack_and_place` (wine_installer.rs) now uses `game_root`: prunes ignored loose files and scene folders at the top (remove by name, never opened) when the top is the game; else moves the chosen folder to `game`. `list_files` walks the staging (links not followed).
- Tests: 14 pure tests; 3 archive tests (BlazBlue-shaped zip incl. `is_preinstalled(BBCF.exe)`, prune at top, scene-named game folder / two real folders / nested); G-1 test `a_failure_after_the_unpack_removes_the_game_and_leaves_no_marker` (a folder named `unpacked` makes the marker write fail after the game is placed). Existing tests unchanged.

## 2. Commands
```
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cd .claude/worktrees/eng-wizarchive-1b
cargo fmt --all --check
cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test -p vuretro-library -p vuretro-runner
cargo check --manifest-path src-tauri/Cargo.toml
```

## 3. Self-check (not a PASS confirmation)
- fmt --check: run, clean. clippy -D warnings (library, runner): run, clean. Tests library 240 passed, runner 72 passed. src-tauri check: see the final report (it was still running when this was written).
- Red commit: 17 tests failed as expected; the G-1 test passed on the red commit (the behaviour already existed; it is the missing coverage). Not done: mutation check that G-1 fails without the cleanup block (not run).

## 4. Interpretations of the design (please confirm with TA/BA)
1. `NEVER_PROGRAM_FOLDERS` does not exist yet in code (comes with `decide`). I defined the scene list here: exact names crack, fix, update, patch, codex, skidrow, plaza, reloaded, hi2u, onlinefix; plus any name containing `redist`, `Common Files`, `Installer`, `InstallShield*`. Exact match on purpose so `Update Game` or `Support` is never dropped. The later step should reuse this list.
2. The "program at that level" stop applies at every level (else `Game.exe` + `data/` would descend into `data/`). A program is any `.exe` directly in the level.
3. Non-ignored loose non-exe files (e.g. `license.pdf`) beside one folder do not stop the descent (design text only names a program).
4. Guard I added: a scene-named folder is set aside only when something real is beside it. A lone `Fix/` holding the game becomes the game; two scene folders only: top, nothing pruned (pruning would empty the game).
5. When a folder is descended into, loose files left at the upper levels are simply not moved (not pruned inside the game). Empty directories are invisible to `game_root` (files-only input).

## 5. Not verified / limits
- Not tried on the real BlazBlue archive (not touched, per the task); only a synthetic zip of its root layout. Only zip tested end to end (7z/rar share the same staging code).
- The wizard flow does not call `game_root` yet (that is a later step); only `unpack_into_game`.
- Behaviour change for existing archives with files at the top: ignored loose files (`.txt`, `.bat`, pictures...) and scene/redist folders at the top are now removed from the game folder.
