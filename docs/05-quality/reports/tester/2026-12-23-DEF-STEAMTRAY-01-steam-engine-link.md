---
id: DEF-STEAMTRAY-01
status: closed
date: 2026-12-23
author-role: tester
sources: crates/library/src/adapters/steam/engine_copy.rs (ensure, prune) at d576dfb (code head a662676), unchanged at 17f2b3c; tech design STEAM-TRAY-1 3.2 step 8 and 3.4; spec REQ-STEAMPATCH-16; SECURITY-PRIVACY 6 (17f2b3c)
links: STEAM-TRAY-1; TEST-STEAM-TRAY-1-r1; TEST-STEAM-TRAY-1-r2
---
Role: tester

# DEF-STEAMTRAY-01: when `native/steam-engine` is a link, making the copy follows it, deletes marked folders at the link target and writes the copy there

- Severity: minor   Priority (PM): P3
- Commit: a662676 (code), tested at d576dfb; the code is the same at 17f2b3c   Environment: macOS 27.2.1 arm64, APFS temp folder   Frequency: always (1/1)
- Found in: r1, exploratory case E1   Owner: engineer   Status: closed (r2, 3569cf4)

## 1. Steps to reproduce
1. Use a scratch data folder with a fake `native/engines/sikarugir-10.0` engine (as in the U-04 fixture).
2. Make a folder `outside/victim/` outside the data folder. Put an empty file `.winemac-<64 x 'a'>` and a file `data.txt` in it.
3. Replace `native/steam-engine` with a symbolic link to `outside/`.
4. Call `engine_copy::ensure(paths, stock_wine, Some(&pairing), PATCHED, clonefile, false)`.

The test is `tester_extra::e1_steam_engine_dir_is_a_link`. It is in the Tester's scratch copy only, not in the branch: `/private/tmp/claude-501/s/037950122213/scratchpad/explore-steamtray/crates/library/src/adapters/steam/engine_copy.rs`.

## 2. Expected result
- Nothing outside `steam-engine/` is touched (tech design 3.2 step 8).
- Deletion uses guarded paths only (REQ-STEAMPATCH-16).
- "No file outside the data folder" (SECURITY-PRIVACY 6 at 17f2b3c).
- `remove()` already refuses a link at this path ("A link in its place is refused and not followed"). `ensure` and `prune` should do the same: treat a non-folder or a link at `native/steam-engine` as "cannot make the copy", fall back to stock with a fixed reason, and leave the link and its target alone.

## 3. Actual result
```
E1 choice=EngineChoice { wine: ".../data/native/steam-engine/sikarugir-10.0-2a79242e633a/sikarugir-10.0/wswine.bundle/bin/wine", patched: true, ... made_ms: Some(7) }
E1 victim survives=false
E1 outside now=["sikarugir-10.0-2a79242e633a"]
```
- `prune` used `read_dir` through the link and deleted `outside/victim/`, together with `data.txt`.
- `ensure` then made the `.work-*` folder and the copy inside `outside/`.

## 4. Failing test / test to add
Add a test next to U-09/U-17: a link at `native/steam-engine` (pointing to a folder with a marked subfolder) gives the stock engine with a reason, and the target folder is unchanged afterwards.

## 5. Notes on cause (optional)
- `prune()` and `ensure()` never check `dir(paths)` with `symlink_metadata`. Only `remove()` does.
- Likelihood is low: something must plant a link inside the person's data folder, and only folders holding a `.winemac-*` file are deleted.

## 6. Retest (r2, head 3569cf4, code e839c47)
- Fix: `dir_is_own()` checks `native/steam-engine` with `symlink_metadata`. `ensure` and `look` return the stock engine with `steam-engine-not-a-folder`, and `prune` does nothing, when a link or a file is in its place.
- The new test `making_the_copy_refuses_a_link_in_place_of_the_folder` fails at `b0a0521` (line 804, `patched: true`) and passes at 3569cf4. The test was not edited in the fix commit.
- E1, re-run on a scratch copy of 3569cf4: stock engine with `steam-engine-not-a-folder`. `victim/data.txt` survives, and the target folder is unchanged. Extra cases E9..E13 (a dangling link, a link into `native/engines`, a link to a file, recovery after the link is removed, reuse) pass.
- Residual: a link planted between the check and its use is not caught (check-then-act). Judged in TEST-STEAM-TRAY-1-r2 section 4.
- Closed.
