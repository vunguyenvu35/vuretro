---
id: HANDOFF-STEAM-STARTING-1-run-0-r1
status: draft
date: 2026-12-28
author-role: engineer
sources: docs/03-design/STEAM-STARTING-1/tech-design.md sections 2, 6, 8; docs/01-business-analysis/spec/steam-starting.md; backlog TEST-STEAM-UNSTEADY-1
links: STEAM-STARTING-1; DEF-034 (slice B); TEST-STEAM-UNSTEADY-1; ADR-011; ADR-013
---
Role: engineer

# Handoff: STEAM-STARTING-1 run 0, and TEST-STEAM-UNSTEADY-1, r1
- Branch `feature/STEAM-STARTING-1`, head tested `b75dbe3`; this report is the only commit on top. Environment: one Mac, Apple silicon, macOS 27.2, busy (load about 30).
- Clean handoff (PRO-34): `git status --porcelain` is empty; fmt, clippy (library, runner, src-tauri) and the library and runner tests passed on a clean `git archive` extract of that head. **The src-tauri tests were not run.**
- Estimate 40 min, actual 46 min, about 25 of them waiting for builds. No child agents. Context note updated: yes.
- The plan is the row "run 0" of design section 8; no separate plan was written.

## 1. Done
| What | Where |
|---|---|
| `origin/main` (876b1c8, slice A) merged; the BA's eight texts applied word for word in section 15 of steam-engine-patch.md, all eight lines were there | 685ee86, 8c59ab5 |
| T-3 and T-4 of TEST-STEAM-UNSTEADY-1; no expected value changed | 3419771 |
| Failing tests, then the window rule, the log lines and the read-only tests | 0575c78, then the commit after it |

**Nothing in the app calls the new code yet.** The log lines are written by `SteamAdapter::window_look`, which run 2 calls. A build of this branch behaves as before.

## 2. Steam's windows in one real start
Test prefix `e1-sikarugir`, the r3.1 engine copy, already signed in; no Dock values were written. `ps` showed no Wine, Steam or vuretro process right before. One look every 0.5 s from the start.

| Time since the start | Owner | Layer | Size (points) | On screen | Dock app |
|---|---|---|---|---|---|
| 27.4 s | explorer.exe | 0 | 0 x 0, then 500 x 500 from 27.9 s | no | no |
| 37.9 s | steamwebhelper.exe first seen, no window | | | | |
| 46.9 s | steamwebhelper.exe | 0 | 500 x 500 | **no** | no; yes from 76.5 s |
| 77.1 s | steamwebhelper.exe | 0 | 1152 x 721 | yes | yes |
| 77.1 s | steamwebhelper.exe | 0 | 630 x 397 | yes | yes |
| 137.1 s | all three of the helper gone, after the stop at about 98 s | | | | |

- No window of `steam.exe` and no update window was seen. The table holds only processes already tied to the prefix, so a window in a process's first moments could be missed.
- Stop: `-shutdown`, `steam.exe` gone after 39 s, then the prefix's `wineserver -k` and `-w`. No Wine process was left, and none had to be ended by PID.
- The list was readable. No permission request was noticed, but nobody watched the screen.

## 3. Does the rule hold?
**On screen: yes.** Layer 0, at least 480 x 300, owned by the helper of our prefix: true at 77.1 s, not before.

**Not on screen: it needs a change, for the TA to rule.** The hidden 500 x 500 window fits the size, so this line answers Yes once the helper has been a Dock app for 1 s, with or without a Steam window. In this start the Dock came at most 0.6 s before the window, so no wrong answer came. Five other Mac processes had the same hidden window, so it is not Steam's own. The Mac driver skips such windows (it looks only at its own window class), which cannot be seen from outside. Proposal: a hidden window of exactly 500 x 500 never counts. The code follows the design as written.

Also for the TA:
1. **Odd window, layer.** The rule's first line limits it to layer 0 (built so); the table "When it is wrong" also names another layer.
2. **The 30 s for an unreadable list.** Here the helper ran 39 s before the window, so the card would have gone about 9 s early. The Mac was busy.
3. **Sizes.** 1152 x 721 and 630 x 397 are 0.9 times 1280 x 801 and 700 x 441. If Steam scales its windows (inference), a sign-in window under 0.69 times its usual size would miss the limit.
4. **Cost.** A look took 4.3 ms (median), 133 ms at worst, without reading the process list. The budget is 10 ms; the worst case was on a busy Mac.

For the BA: the text applied for Q-25 says "Not answered"; the backlog row DEF-034 says it was decided on recommendation.

## 4. Commands
```sh
W=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/steam-starting
X=$(mktemp -d) && git -C "$W" archive b75dbe3 | tar -x -C "$X" && cd "$X"
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" CARGO_BUILD_JOBS=4
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/steam-starting
cargo fmt --all --check
cargo clippy --locked -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test --locked -p vuretro-library -p vuretro-runner
cargo test --locked -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::window::real_window_list_of_this_mac
export CARGO_TARGET_DIR=$CARGO_TARGET_DIR-tauri
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

## 5. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| New tests on the stub, then with the code | 15 failed, then 15 passed |
| T-3 pair, 400 runs each, with the shared name and with its own | 286 failed, then 0 failed |
| T-4 with the turn kept on purpose | fails after 30.03 s; passes without that |
| fmt, root and src-tauri | clean |
| clippy `-D warnings`: library, runner, src-tauri | clean |
| library and runner tests | 745 and 72 passed (and 16 in one more test target), 0 failed, 24 ignored |
| The two new ignored tests on this Mac | ran: the list (112 windows), and the start of section 2 |
| src-tauri tests | **not run**: the time limit came while they waited for a build slot. src-tauri does not use the new code; its clippy, tests included, compiles |
| UI tests | skipped: nothing under `ui/` changed |

## 6. Not verified
- Steam's update window and its owner; the sign-in window; the uninstall question; a minimised window or one on another Space; the stock engine; a toast.
- That vuretro itself, as a packaged app, may read the list without a request (V-M2): the test ran from the terminal.
- One start, one Mac. Nothing ran on Linux or Windows; the new code is macOS only.
