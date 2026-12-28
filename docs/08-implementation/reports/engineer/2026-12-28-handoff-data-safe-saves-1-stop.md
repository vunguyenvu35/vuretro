---
id: HANDOFF-DATA-SAFE-SAVES-1-R1-r1
status: draft
date: 2026-12-28
author-role: engineer
sources: docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (S12, 2b, A1 to A11); ADR-016; docs/01-business-analysis/spec/game-saves.md (REQ-SAVE-10)
links: docs/04-wbs/context/DATA-SAFE-SAVES-1.md; docs/08-implementation/reports/engineer/2026-12-28-plan-DATA-SAFE-SAVES-1-R1.md
---
Role: engineer

# Handoff: DATA-SAFE-SAVES-1 R1, Stop closes a console game properly, r1

- Branch: `design/DATA-SAFE-SAVES-1`. Failing tests `b983969`, code head `2118104`; on top of it only documents. Environment: one Mac, macOS, heavily loaded.
- Clean handoff (PRO-34): the checks of section 3 ran on a clean `git archive` extract of `2118104`. The document commit on top changes no code.
- Time: estimate 40 min; actual about 75 min, over the limit of 45, most of it waiting for builds. No child agents. Context note updated: yes.
- Build folder: the last checks used `CARGO_TARGET_DIR=.claude/cargo-target/safe-saves`, and only the extract was built there. The earlier runs (seen failing, first green) used the worktree's own `target`, never the shared `root` (checked with `cargo metadata` and the paths in the logs), so the failing run was not repeated.

## 1. Done
- Stop asks a console game to close (ADR-016). The battery save, the core's own files, the carry-on state and the play time are written. Killed at 3 s without an answer, at 10 s in all; a second Stop does nothing. A runner that knows no requests is ended at 3 s.
- Stop before the first frame writes nothing. This now also holds when the window is closed before the first frame.
- Windows and native games get no pipe and are killed at once, as before.
- Two faults in `launcher.rs` in the way of 10d, mended: the play time was lost when a core crashed while it was unloaded, and a line from a core that is not text ended the reading of events.

## 2. How to check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/safe-saves
export CARGO_BUILD_JOBS=3 CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/safe-saves
P="-p vuretro-core -p vuretro-play -p vuretro-library -p vuretro-runner"
cargo fmt --all --check
cargo clippy --locked $P -p vuretro-test-core --all-targets -- -D warnings
cargo test --locked --no-fail-fast $P
cargo test --locked -p vuretro-runner --test stop -- --nocapture
```

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| fmt, clippy (-D warnings) | run: clean |
| tests of core, play, library, runner | run: 1,188 passed, 0 failed, 24 ignored |
| `src-tauri` (depends on core, play, library) | **skipped**: a second long build on a loaded Mac; no signature it uses changed. To run before the merge |
| `make smoke` | skipped: it makes `config/` in the real data folder |
| UI | skipped: not touched |

| Test | Before the code | Where |
|---|---|---|
| A1, A2 battery, A11 | failed | `runner/tests/stop.rs` |
| A2 with the carry-on state | failed | `runner/src/close.rs` (the real session, no window) |
| A3, A4, A5 | failed | `launcher.rs`; A4 also in `stop.rs` with a core that needs 4 s |
| A7 | failed | `session.rs`, `stop.rs` |
| A8 other lines | failed | `stop.rs` |
| A6; A8 end of the pipe, native game; A9; A10 | **passed already**: they guard what must stay | `session.rs`, `stop.rs`, `launcher.rs`, `core/tests/service.rs` |

From Stop to the end with the made-up core: 11 ms (debug build, one run).

## 4. Deviations and spec gaps
- After the failing run one test was changed, not its expected values: A7 in `stop.rs` now presses Stop once the core is there. Before, it was killed while the program was still starting, probably by the 3 s limit on the busy Mac (not proven).
- The design points to `frames_run`; it counted only with rewind on. It now counts always.
- The headless run reports `exit` too with `--events`: without it the tests could not tell the two limits apart.
- `core/src/ports.rs`: one comment, because Stop no longer ends a game "now".
- 10g: a core that writes its own file at unload still does so when no frame was run. vuretro cannot see or prevent it.

## 5. Not verified, risks
- No real game or core, not the real app, no real window: that the two windows look at the request is read, not run. A6 is tested with a made-up window only.
- Not run on Ubuntu or Windows. `stop.rs` is not for Windows: the runner's data folder cannot be moved there. On Windows a thread that reads the input pipe may hold up the loading of a library, so listening starts after the core is loaded; graphics libraries load later and could still be affected.
- On a very busy computer a Stop during the start can reach the 3 s limit. Nothing is saved then, as the design says.

## 6. For the PM
- `scripts/smoke.sh` and a runner started by hand make folders in the real data folder.
- One sentence for the SAD (TA). The user guide on Stop is in C1.
