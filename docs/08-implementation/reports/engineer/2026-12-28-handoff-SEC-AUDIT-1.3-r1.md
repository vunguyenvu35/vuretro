---
id: HANDOFF-SEC-AUDIT-1.3-r1
status: draft
date: 2026-12-28
author-role: engineer
sources: docs/03-design/SEC-AUDIT-1.3/tech-design.md; docs/01-business-analysis/spec/data-files.md; docs/08-implementation/reports/engineer/2026-12-28-plan-SEC-AUDIT-1.3.md
links: SEC-AUDIT-1.3; SEC-AUDIT-1.2; docs/04-wbs/context/SEC-AUDIT-1.3.md
---
Role: engineer

# Handoff: SEC-AUDIT-1.3 with 1.2, step 1 (runs E1, E2, E3) r1
- Branch: `design/SEC-AUDIT-1.3`. Code head: `bddaab2` (after it only this report and the context note). `main` at `876b1c8` is merged in. Run on: macOS (Darwin 27.2.0), Apple M5 Pro, x86_64 toolchain, rustc 1.100.0
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on a clean `git archive` of `bddaab2`: all green (section 3), with a target folder of its own, `cargo-target/extract-sec-audit-13`
- Estimate and actual (PRO-37): E1 35/25, E2 40/50, E3 40/50, this run 40/about 65 without the pause; much of it was waiting for a cargo slot. No child agents. Context note updated: yes

## 1. Done
| Requirement | What | Tests |
|---|---|---|
| REQ-DATA-07, 08, 11, 13, 14 | A save writes a whole new file and swaps it in | `safe_file.rs`, `store.rs` (T11, T12, T14, T15, T17), `data_files.rs` (N2) |
| REQ-DATA-01 to 06, 10, 12 | What can be read is kept; what was not understood is copied to `damaged/` first | `data_files.rs` (T1 to T10, T13, T14, T16, T18 to T20, N1, N17, N18) |
| REQ-DATA-09 | `logs/data.log`; a line that a full disk refuses waits, 8 at most | `store.rs` (N3), `data_files.rs` |
| REQ-DATA-19 | The mark `kept`, and the second check in `native_installer.rs` | `kept_games.rs` (N10 to N16, N20, N22) |

REQ-DATA-15 (time): measured by hand, within the budget (section 3).

## 2. How to check (from the worktree)
```sh
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/sec-audit-13
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check
cargo clippy --locked -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test --locked -p vuretro-library
cargo test --locked -p vuretro-runner
cargo test --locked --manifest-path src-tauri/Cargo.toml
# the time budget, on a quiet Mac
cargo test --release --locked -p vuretro-library --test data_files -- --ignored --nocapture budget
```

## 3. Self-check results (not a PASS confirmation)
On the clean extract of `bddaab2`, macOS only:

| Check | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| clippy `-D warnings`, `vuretro-library` and `vuretro-runner`, all targets | clean |
| `cargo test --locked -p vuretro-library` | lib 746 passed, 21 ignored; `data_files` 23 passed, 1 ignored (the time budget); `kept_games` 12 passed; `macro_keys` 16 passed |
| `cargo test --locked -p vuretro-runner` | 72 passed, 1 ignored |
| `src-tauri`: `cargo check`; tests | ok; 34 passed |
| `src-tauri` clippy | not run: no file changed there; the row of the table asks for check and tests |
| npm | skipped: no page change |

Time budget, release build in the worktree at `bddaab2`, 2,000 games, load 1.6 before the build and 7.9 after the run:

| | Median | p95 | Max | Budget |
|---|---|---|---|---|
| Save | 4.0 ms | 5.3 ms | 17.3 ms | 20 ms p95 |
| Good load | 6.4 ms | 7.5 ms | 10.5 ms | 30 ms |
| Damaged load, a wrong value in every entry | 32.1 ms | 42.6 ms | 42.6 ms | 200 ms |

- **Seen failing first:** 45 of 51 new tests: 13 of 17 in E1, 21 of 22 in E2, 11 of 12 in E3. The other six guard what held already.
- **Broken on purpose:** 28 breaks of the new code (9, 9 and 10), all caught. One of E2 survived at first; its test was made stronger. Seven of E3 were made in three builds, each break with a test of its own that failed.
- **Really full disk images** (16 MB, HFS+ and ExFAT, removed again), at the end of E1, with a throwaway test: old file whole, no temporary file, the next save works.
- **Tests changed after they were seen red**, for the Tester to look at:
  - N3 (E1) loads once before the obstacle is made, because an unreadable file now writes a line of its own. Expected values unchanged.
  - The test of a clock that was set back (E2) loads a second damaged file. It was too weak before.
  - N13 (E3): **an expected value changed.** After a new start the healthy file names the link again, so `old-game`, which no game uses, may be offered. `road-rash` may not.

## 4. Additions to the design (accepted by the coordinator, for the TA to write in)
- R6: a file that can be read again is not written over before it is loaded again.
- R9: the lines that wait for the log; `games not marked, <kind>` when the marks fail at a load.
- R10: a new copy is named after the newest one, also when the clock was set back.
- R14: the marks are made at the load already, and tried again before each save until they are there.
- R9 asks to keep the result of the last save in the store. Nothing reads it before step 2, so E4 adds it.

## 5. Not done, not verified
- Windows and Linux, a power cut, a network folder, a full APFS disk, a real library. The app was not started and the real data folder was not opened.
- The lines that wait for the log were tried with a file in the place of `logs/`, not on a full disk.
- Owner, access lists and extended attributes of the old file are not carried over; the design asks only for the mode.
- Until step 2 a failed save is only in the log: a build handed over needs the sentence of the design, section 4.
- The results of E1 and E2 came first from the shared `cargo-target/root`; the results above are from folders of this item only.
