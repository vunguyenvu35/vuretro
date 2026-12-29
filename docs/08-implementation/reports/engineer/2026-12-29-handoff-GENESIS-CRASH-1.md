---
id: HANDOFF-GENESIS-CRASH-1-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/04-wbs/backlog.md (GENESIS-CRASH-1); docs/05-quality/reports/tester/2026-12-29-test-DATA-SAFE-SAVES-1-r1.md (X1); libretro.h of libretro-common, master, read 2026-12-29
links: docs/02-architecture/INTERFACE-SPEC.md
---
Role: engineer

# Handoff: GENESIS-CRASH-1 r1

- Branch: `design/GENESIS-CRASH-1`, with `main` 8640b5d2 merged in. Tested head `ee5717d0`, tree `41fc40e2`; on top of it only this report. Environment: one Mac, macOS, x86_64 toolchain.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. The checks of section 3 ran on a clean `git archive` extract of `ee5717d0`.
- Time (PRO-37): estimate 25 min, actual about 7. No child agents. No context note: the item has none.

## 1. The cause, and what changed
- **Cause, confirmed:** `libretro.h` says of `SET_DISK_CONTROL_INTERFACE`: `data` "may be NULL, in which case the existing disk callback is deregistered", and the call returns true all the same. `genesis_plus_gx` passes null at the load of every game that is not a Mega CD game. `frontend.rs` read through it.
- **Fix:** null now takes the disc control back and answers true (`crates/runner/src/frontend.rs`). "Change disc" then finds no disc control.
- The made-up core has a switch for this, `VURETRO_TEST_NO_DISCS`. `INTERFACE-SPEC.md` has the rule in five words (the TA owns that file), and the CHANGELOG has a line.

## 2. How to check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/genesis-crash-1
find crates -name '*.rs' -exec touch {} +
cargo fmt --all --check
C=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target
lockf -k $C/.one-build taskpolicy -c utility env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=$C/root \
  CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" sh -c '
  cargo clippy --locked --all-targets -p vuretro-runner -p vuretro-test-core -- -D warnings &&
  cargo test --locked --no-fail-fast -p vuretro-runner -p vuretro-test-core'
```
The real core: `vuretro-runner --headless-frames 60 --core <genesis_plus_gx_libretro.dylib> --rom <.md, .sms or .gg> --system-dir <temp> --save-dir <temp>`, with `HOME` set to a temporary folder.

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| fmt; clippy `-D warnings`: `runner`, `test-core` | clean |
| tests `runner` | 122 (4 ignored), `saves` 8, `start` 1, `stop` 5 passed |
| tests `test-core` | it has none |
| real core, no window (below) | before: exit 134 three times; after: exit 0 three times |
| `src-tauri`, other crates, npm, smoke, full suite | skipped: no file changed there; both changed crates have no dependents |

- **Seen failing first** (`2f25fce5`): both new tests, each with "null pointer dereference" at `frontend.rs:215`.
- **Real core** (criterion 4): the one in `cores/offline` (x86_64, v1.7.4 51348f6, checksum as in `SHA256SUMS`), with a made-up ROM for each of the three systems, 60 frames each. The unfixed runner was a debug build and stopped at `frontend.rs:215`.

## 4. The neighbours (criterion 2): looked at, not changed
Every command that `environment_cb` handles was compared with the header. Three more read a null that the header allows. No core is known to me to pass it; for the backlog:
| Command | The header says of null | Now |
|---|---|---|
| `GET_VARIABLE` | return true, look nothing up | reads through it |
| `GET_AUDIO_VIDEO_ENABLE` | only say whether the call is known | writes through it |
| `SET_HW_RENDER` | return false | reads through it, only when the run has a window for OpenGL |

`SET_VARIABLE`, `SET_VARIABLES`, `SET_INPUT_DESCRIPTORS` and `SET_SYSTEM_AV_INFO` are safe with null. For the others the header calls null undefined, or says nothing about it.

**Also seen, for the backlog (small):** the log shows a core's messages without their values, such as "Loading %d bytes...".

## 5. Not verified
- **The real app, a real game, sound and picture on a screen.** The made-up ROMs only loop.
- **The core that the app downloads** (a nightly build) and the arm64 core: not tried. The source of today has the same null call.
- A Mega CD game, where the core keeps its disc control. Linux and Windows: not compiled.
