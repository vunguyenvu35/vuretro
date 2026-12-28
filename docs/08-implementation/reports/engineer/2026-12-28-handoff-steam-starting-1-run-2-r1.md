---
id: HANDOFF-STEAM-STARTING-1-run-2-r1
status: draft
date: 2026-12-28
author-role: engineer
sources: docs/03-design/STEAM-STARTING-1/tech-design.md sections 2.1, 3 to 6, 8 (S5); docs/01-business-analysis/spec/steam-starting.md
links: STEAM-STARTING-1; DEF-034 (slice B); ADR-013; the handoff of run 0 (same folder)
---
Role: engineer

# Handoff: STEAM-STARTING-1, W1 and run 2 (adapter and shell), r1
- Branch `feature/STEAM-STARTING-1`, head tested `5f5d1cb`; this report is the only commit on top. The core of run 1 (8f17d59) is merged in. Environment: one Mac, Apple silicon, macOS 27.2, load 50 to 70.
- Clean handoff (PRO-34): `git status --porcelain` is empty; the checks of section 3 ran on a clean `git archive` extract of that head.
- Estimate 45 min, actual about 39 min. No child agents. Context note updated: yes. No separate plan: the row "run 2" of design section 8.

## 1. Done
| What | Where |
|---|---|
| W1: a hidden 500 x 500 window never counts | `crates/library/src/adapters/steam/window.rs` |
| The adapter tells a cold start and its engine, for Open Steam, Uninstall and Play; one look gives the window and what of Steam runs | `steam/{client,play,window,mod}.rs` |
| The page is told of a press on the pressing thread, before Steam is asked (`on_steam_news`) | `crates/core/src/service/steam.rs` |
| One `publish` (one lock over make and send), one opening thread, at least 100 ms between looks, `steam_sign_shown`, `logShown` in answers and events | `src-tauri/src/commands/steam.rs` |
| C6: the supervisor's look runs outside the lock, and is made again when any status was numbered after it. This cures the lost `ready` the TA found | `steam_news_of` |
| C8: a panic in a press ends the opening as `closed`, and the page is told | core and shell |

**W4, measured: over the budget, so the list of processes is read every 2 s while Steam runs.** A whole look took 32 ms (load 56) and 44 ms (load 70) in the median, slowest 97 ms, in a debug build without Steam. A quiet Mac or a release build was not measured. While Steam is not there the list is still read at every look: with a 2 s old list, a restart of 9 s could look like 10 s and give a false failure.

## 2. Commands
```sh
W=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/steam-starting
X=$(mktemp -d) && git -C "$W" archive 5f5d1cb | tar -x -C "$X" && cd "$X"
mkdir -p "$X/dist" && echo '<html></html>' > "$X/dist/index.html"
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" CARGO_BUILD_JOBS=4
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/steam-starting
cargo fmt --all --check
cargo clippy --locked -p vuretro-core -p vuretro-library -p vuretro-runner -p vuretro-play --all-targets -- -D warnings
cargo test --locked -p vuretro-core -p vuretro-library -p vuretro-runner -p vuretro-play
cargo test --locked -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::window::real_cost_of_a_whole_look
export CARGO_TARGET_DIR=$CARGO_TARGET_DIR-tauri TAURI_CONFIG="{\"build\":{\"frontendDist\":\"$X/dist\"}}"
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --locked --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| New tests seen failing first | W1: 1; adapter: 7, then 1 for the 2 s list; core `news.rs`: 6, then 1 for the panic; shell: 5 |
| fmt, root and src-tauri | clean |
| clippy `-D warnings`: core, library, runner, play, src-tauri | clean |
| Core tests | 129, 4 and 227 passed, 0 failed |
| Library tests | 755 and 16 passed, 0 failed |
| Play and runner tests | 107 and 72 passed, 0 failed |
| src-tauri tests | 41 passed, 0 failed (not run in run 0) |
| UI tests, `npm run build` | skipped: this run changed nothing under `ui/`; the page's branch is separate |

- One new core test (`a_look_that_became_old_is_made_again_and_not_told`) had a wrong last step and was corrected in this run. No older expected value was changed by this run.
- Four new tests passed from the start and were not seen failing: `nothing_new_sends_nothing`, `the_page_names_the_signs_as_the_contract_does`, `the_core_and_the_adapter_name_the_reasons_alike`, `a_look_older_than_an_answer_is_made_again` (written after the first red run).

## 4. For others
- **TA:** INTERFACE-SPEC 2.8 does not have the new fields and the command yet. If a tick itself panics, the thread goes on after 1 s; the opening then stays until a later look works.
- **Page's branch:** not joined, as told.

## 5. Not verified
- **The app was not started, and no Steam was started.** The way from a press to the page's card was tested only in parts: core with a fake Steam, adapter with a fake Mac, shell with stand-ins.
- That the packaged app may read the list of windows without a macOS request (V-M2); a sleeping Mac; Steam's own update.
- Nothing ran on Linux or Windows.
