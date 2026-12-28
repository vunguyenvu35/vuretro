---
id: HANDOFF-SCAN-UNREADABLE-1-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/SCAN-UNREADABLE-1/tech-design.md (U1 to U6, L1 to L10); docs/01-business-analysis/spec/pc-game-removal.md (REQ-LO-03, 03a to 03i)
links: docs/04-wbs/context/SCAN-UNREADABLE-1.md
---
Role: engineer

# Handoff: SCAN-UNREADABLE-1 r1

- Branch: `fix/SCAN-UNREADABLE-1`, from `main` ac8c777. Code head `33fc615`; on top of it only documents. Environment: one Mac, macOS, other builds running.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. The checks of section 3 ran on a clean `git archive` extract of `33fc615`.
- Time (PRO-37): estimate 45 min, actual about 26 min. No child agents. Context note updated: yes.

## 1. Done
| Requirement | What holds | Where |
|---|---|---|
| 03a, 03b, 03d | While `roms/`, the linked folder or anything in them cannot be listed, or a link leads nowhere, nothing is offered and Clean refuses, also when it happens after the offer | `scan.rs` `scan_listed`; `native_installer.rs` `if_complete` |
| 03c, 03h | A missing folder, a linked folder with no ordinary file, and an empty `roms/` with no linked folder are "not known" | same |
| 03e | Closed folders of the system do not count; nor does a link back to a folder that it is in | `scan.rs` |
| 03f | The games come back with play time and favorite; `library.json` is unchanged byte for byte | no code needed; test |
| 03g | A real leftover is offered and cleaned as before | test |
| 03i | One line in `logs/data.log`, such as `library not known: ~/Games/pc, PermissionDenied (os error 13)`; again only when the reason changes | `native_installer.rs` `tell_unread`; `store.rs` `append_log` |

## 2. How to check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/scan-unreadable
export CARGO_BUILD_JOBS=4 CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/scan-unreadable
cargo fmt --all --check
cargo clippy --locked --all-targets -p vuretro-library -p vuretro-runner -p vuretro-test-core -- -D warnings
cargo test --locked --no-fail-fast -p vuretro-library -p vuretro-runner -p vuretro-test-core
# a small disk image, mounted on the linked folder and then gone (macOS)
cargo test --locked -p vuretro-library --test unread_folders -- --ignored a_drive
# time
cargo test --release --locked -p vuretro-library --test unread_folders -- --ignored --nocapture what_a_look
# src-tauri; without ui/dist set TAURI_CONFIG='{"build":{"frontendDist":"<folder with an index.html>"}}'
(cd src-tauri && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked)
```
L1 to L10 are named in `crates/library/tests/unread_folders.rs`.

## 3. Self-check results (not a PASS confirmation)
| Check, on the clean extract | Result |
|---|---|
| fmt | clean |
| clippy `-D warnings`, all targets: `library`, `runner`, `test-core` | clean |
| tests `library` | 797 (24 ignored), `data_files` 25 (1 ignored), `kept_games` 16, `macro_keys` 16, `unread_folders` 13 (2 ignored) passed |
| tests `runner` | 121 (4 ignored), `saves` 8, `stop` 5 passed |
| the disk image test, by name | passed; the image was detached and deleted |
| `src-tauri`: clippy; tests | clean; 52 passed |
| `core`, `play`, npm, smoke, full suite | skipped: no file changed there, start of games not touched, "test all" not asked for |

- **Seen failing first** (`7ad71c6`): 12 of 13 tests. The first cause was the defect itself: `road-rash`, a game of the closed linked folder, was offered, and in L3 Clean deleted a folder. L8 (healthy library) passed before, as it should. "The log cannot be written", the links in a circle of two and the time test came with the code; the first of them was seen failing with its rule broken.
- **Broken on purpose:** 23 breaks. One was missed at first (the reason is forgotten when all is well); L10 was made stricter (`33fc615`), then all 23 were caught.
- **Time,** 5,000 files, release build, median of 41, two rounds, load about 9:

| | Before | After |
|---|---|---|
| Library page | 345 and 309 ms | 325 and 307 ms |
| Disk space page | 348 and 328 ms | 355 and 370 ms (budget: twice) |

- **An older test's setup changed, no expected value:** the bed of `kept_games.rs` now makes an empty `roms/`. Without one the library is "not known" by U3.

## 4. For the TA: fit of the design, and deviations
The design still fits the code after SEC-AUDIT-1.3 step 1. `service.rs`, `ports.rs` and `wine_installer.rs` are unchanged.
1. **One walk, not two:** `scan_listed` returns the games and the listing, instead of `listed_whole` beside `scan`. Both then come from the same look.
2. **The games of `roms/` are compared too,** as those of the linked folder already were: a folder that was closed when the service listed the games, and open a moment later, would otherwise offer them.
3. **The check runs also when the service already says "unknown".** Otherwise a missing linked folder has no line in the log (03i).
4. **Links that lead only to each other** (`x` to `y` to `x`) count as leading nowhere, so "not known". U4's "a link that runs in a circle" is read as a link back to a folder that it is in.
5. **The log line has the error number,** which should tell a macOS privacy refusal (1) from plain permissions (13). It is written again after the logs are cleaned.

## 5. Not done, not verified
- **macOS privacy refusal** (a linked folder in Documents or on a removable drive), a network drive, files that iCloud has not downloaded: not tried. The real app, a real game and the user's data folder were not opened. Linux and Windows: not compiled.
- **Still open, known:** a new link that could not be saved (REQ-DATA-21): the settings on the disk then do not name the folder, so this check cannot see it.
- When the settings file itself is what is not known, this item writes no line; the settings' own line in `data.log` stays the only one, and a missing settings file has none.
- **The page does not say why nothing is offered** (LIB-UNREADABLE-MSG-1). Someone who links a folder and never had a `roms/` folder is offered nothing.
- **For others:** the spec and `data-files.md` still say "not built yet" (BA); USAGE.md, Disk space, names only the unplugged drive.
