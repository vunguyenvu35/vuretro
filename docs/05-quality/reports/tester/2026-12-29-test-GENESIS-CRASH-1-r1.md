---
id: TEST-GENESIS-CRASH-1-r1
status: final
date: 2026-12-29
author-role: tester
sources: docs/04-wbs/backlog.md (GENESIS-CRASH-1); docs/08-implementation/reports/engineer/2026-12-29-handoff-GENESIS-CRASH-1.md; libretro.h (libretro-common master, read 2026-12-29)
links: docs/05-quality/reports/tester/2026-12-29-test-DATA-SAFE-SAVES-1-r1.md (X1)
---
Role: tester

# Test report: GENESIS-CRASH-1 r1

## 1. Verdict: PASS (0 blocker, 0 major, 0 minor; 3 notes for the backlog)
- **Tested:** head `08d4522e5d87df6310feb79445e752aab392cedb`, tree `4eba0d21c77c8d14a2a8217ac9425499164f83cd`, as a clean `git archive` extract. The worktree was clean before and after.
- **Main:** at the start `origin/main` was `8640b5d2`, and it was merged in. During the test it moved to `4365ed3c` (QUICKEXIT-EMULATOR-1), which is **not** in the tested tree.
  - It changes documents and three files under `ui/`, and no Rust.
  - `git merge-tree` merges it without conflict, into tree `19e1f606`.
  - To compare after the merge: `crates` must be `17f3be22`, `src-tauri` `1f481cce`, `Cargo.lock` `6d05b6c2`.
- **Environment:** one Mac, arm64, with the x86_64 Rust toolchain. About 6 minutes; no child agents.

## 2. Verdict per criterion
| Criterion | Verdict | Evidence |
|---|---|---|
| 1. Null means no disc control, and the game starts | **Met** | Null clears the control and returns true, also twice in a row. The runner plays with the made-up core |
| 2. The other interfaces a core may pass as null are looked at in the same way | **Met as written** | See section 4 |
| 3. A test with the made-up core passing null, red before the fix | **Met** | With the old code back, both new tests fail with "null pointer dereference" at `frontend.rs:215` |
| 4. The real core starts with a made-up ROM of each system | **Met** | Repeated by me: old code exit 134 three times, fixed code exit 0 three times |

## 3. Checks
Scope from the diff: `crates/runner`, `crates/test-core`, two documents and the handoff.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | run, ok |
| clippy `-D warnings`, all targets: runner, test-core | run, ok |
| tests: runner, test-core | run: 136 passed (122 + 8 + 1 + 5), 0 failed, 4 ignored. test-core has no tests |
| other crates, src-tauri | skipped: not changed, and nothing depends on the two changed crates |
| npm, page scenarios | skipped: no `ui/` file in this diff |
| `make smoke`, full suite | skipped: scoped testing (CD-006) |

The Rust set ran once, as one script under one hold of the build lock, with the sources touched first. No test was repeated for slowness.

**My own test, in a copy only:** a control with three discs, then null, then the control again, three times over, through the steps "Change disc" uses.
- The discs went 2, 3, 1.
- After each null there was nothing to change.
- After each new control it worked again.

The existing multi-disc tests in `disc.rs` also pass.

**Broken on purpose, in a copy: 4 of 4 noticed by the committed tests**
1. The old code: both new tests fail.
2. Null returns false: the unit test fails.
3. Null leaves the old control in place: the unit test fails.
4. A valid control is ignored: the unit test fails.

**Real core:** `genesis_plus_gx` x86_64 from `cores/offline`.
- Its zip matches `SHA256SUMS`.
- I made my own ROMs (.md, .sms, .gg).
- HOME, the system folder and the save folder were all temporary.
- Each game ran 60 frames without a window, and the save-state round trip was ok.

## 4. Criterion 2: why it is met
It asks that the neighbours be *looked at*, not that each be changed. I checked the result instead of trusting it: I compared all 34 commands that `environment_cb` handles with the header. Exactly the three reported commands read or write through a null that the header allows:

| Command | What the header says of null |
|---|---|
| `GET_VARIABLE` | allowed; return true |
| `GET_AUDIO_VIDEO_ENABLE` | only say whether the call is available |
| `SET_HW_RENDER` | return false |

For the others the code is already safe, the header calls null undefined, or it says nothing.

If you meant "handled in the same way", the criterion would not be met. The row is still a draft, so that reading is yours to settle. I know of no core that passes null in these three.

## 5. Notes for the backlog (low; none blocks)
1. **The three commands above** would end the runner in the same way. Each needs a small null check, and I recommend one small item for all three.
2. **The log shows a core's messages without their values** ("Loading %d bytes..."). The code of `core_log` confirms the Engineer's remark. It is older than this item.
3. **No committed test sets a valid control again after null.** My test in the copy covered it and it works. It could be added with note 1.

## 6. Not verified
- The real app, a real game, and picture and sound on a screen. The made-up ROMs only loop, so this shows that the core loads and runs, not that games play well.
- The core that the app downloads (a nightly build), and the arm64 core.
- A Mega CD or any other real multi-disc game: discs were tested with made-up functions only.
- Linux and Windows: not compiled.

**For the user to try:** one Mega Drive, one Master System and one Game Gear game in the app, and "Change disc" in a game with several discs.

My two source extracts are deleted. Logs, runners, ROMs and the unzipped core remain in `/private/tmp/claude-501/s/837890841234/scratchpad/tester-genesis-r1`. I committed nothing, so this report is yours to file.
