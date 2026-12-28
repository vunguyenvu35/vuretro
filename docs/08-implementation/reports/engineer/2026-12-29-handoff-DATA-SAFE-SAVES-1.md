---
id: HANDOFF-DATA-SAFE-SAVES-1-E1-E3-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (S1 to S11, S13 to S15, sections 2a and 12, B1 to B31); docs/01-business-analysis/spec/game-saves.md (REQ-SAVE-01 to 09)
links: docs/04-wbs/context/DATA-SAFE-SAVES-1.md; docs/08-implementation/reports/engineer/2026-12-29-plan-DATA-SAFE-SAVES-1-E1.md
---
Role: engineer

# Handoff: DATA-SAFE-SAVES-1, runs E1 to E3, r1

- Branch: `design/DATA-SAFE-SAVES-1`. Code head `3080eb3`, with main `db69ff7` merged in; on top of it only documents. Environment: one Mac, macOS, other builds running.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. The checks of section 3 ran on a clean `git archive` extract of `3080eb3`: green.
- Time (PRO-37): E1 26 min (estimate 40), E2 16 (40), E2b 8 (20), E3 about 15 (40). No child agents. Context note updated: yes.
- R1 (Stop) is on main already; its tests are part of the checks and are green.

## 1. Done
| Requirement | What holds | Where |
|---|---|---|
| REQ-SAVE-01, 06 | Battery saves and states are written whole or not at all; a state is exactly the core's bytes | `library/src/safe_file.rs`, `runner/src/battery.rs`, `files.rs` |
| REQ-SAVE-02 | Looked at every 2 s, also while paused; written once it rests, every 30 s if it never does, never without a change | `battery.rs` `look`, `session.rs` `autosave_sram` |
| REQ-SAVE-03, 04 | Two earlier copies; the rules for blank, too long and late saves; a backup carries the copies | `battery.rs` `save`, `keep`; `archive.rs` |
| REQ-SAVE-05 | An unreadable save stops the start: the app looks in `spawn`, the runner again before it loads the core | `library/src/saves.rs`, `launcher.rs`, `main.rs` |
| REQ-SAVE-07 | A state that is or may be older than the save is set aside, never loaded; Dreamcast and GameCube never carry on | `session.rs` `begin`, `carry_on`, `set_state_aside`; `battery.rs`; `core.rs` `carries_on` |
| REQ-SAVE-08 | A failed save stays in the title bar until one works, and is tried again every 30 s and at the end | `session.rs`, `battery.rs` |
| REQ-SAVE-09 | 128 KiB: a write takes 4 ms median, 13.7 ms p95 (limit 16); a look 6 us p95. Release build, load about 12 | `what_a_look_costs` in `battery.rs` |

## 2. How to check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/safe-saves
export CARGO_BUILD_JOBS=4 CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/safe-saves
P="-p vuretro-core -p vuretro-play -p vuretro-library -p vuretro-runner -p vuretro-test-core"
cargo fmt --all --check
cargo clippy --locked --all-targets $P -- -D warnings
cargo test --locked --no-fail-fast $P
(cd src-tauri && cargo check --locked && cargo test --locked)   # a fresh extract needs a placeholder ui/dist/index.html
# the time budget
cargo test --release --locked -p vuretro-runner --bin vuretro-runner -- --ignored --nocapture what_a_look_costs
```
`scripts/smoke.sh` makes `config/` in the data folder of `HOME`: run it only with a temporary `HOME` (and `CARGO_HOME`, `RUSTUP_HOME` set to the real ones).

**Where the B tests are.** In `battery.rs`: B1 to B10, B15 and B25 (the write), B19 to B22, B24, B26, B28 to B31. In `session.rs`: B12, B13, B15 to B17, B23, B24, B27. In `files.rs`: B11. In `archive.rs`: B14. In `launcher.rs`: B18. In `runner/tests/saves.rs`, with the real runner and the made-up core: B5, B7, B8, B10, B22, B26, B28, B29, B31. In `close.rs`, with the whole session and real kills: B4, B15, B16.

**Switches of the made-up core** (environment): `VURETRO_TEST_TRIMMED_SAVE`, `_SAVE_AT`, `_ERASE_AT`, `_SAVE_RAM_FROM`, `_SAVE_RAM_UNTIL`, `_UNLOAD_SAVE`, `_UNLOAD_NAME`; what they do is in `crates/test-core/src/lib.rs`.

**Worth breaking on purpose (V1):** S1 `safe_file::replace` in `Battery::save`; S6 the test on `is_blank(bytes)` there; S11 the call of `set_state_aside` before the write, and `STATE_AFTER_SAVE`.

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| fmt; clippy `-D warnings`, the five crates, all targets | clean |
| tests `core` | 131 (1 ignored), 4 and 233 passed |
| tests `library` | 794 passed, 24 ignored; 25 (1 ignored), 16, 16 passed |
| tests `play` | 123 passed |
| tests `runner` | 118 passed, 4 ignored; `saves` 8; `stop` (R1) 5 passed |
| `src-tauri`: `cargo check`; tests | ok; 51 passed |
| `scripts/smoke.sh`, in the worktree, temporary `HOME` | ok |
| clippy of `src-tauri`; npm | skipped: no file changed there |

- **Seen failing first:** 26 tests in E1 (`b50d8c5`), 13 in E2 (`d1ff11a`), 10 in E2b (`18dad50`), 17 in E3 (`25d0f40`). B3, B11, B16 and a part of B21 held already when they were written; they are guards.
- **Broken on purpose:** 70 breaks in the four runs, all caught.
- **Tests of this item changed after they were seen failing:** one wrong assertion of the "erase" kill test (E1); B9, B19 and "without save memory" by the rulings of section 12 (E2b); two late-memory tests in E3, because S14 now copies the save of a core that offered nothing (the test had expected no copy). No expected value of an older test was changed.

## 4. Deviations and points for the TA
1. **The write itself sets the state aside** (`Battery::save`), not the session: only there is it known that a write follows, and a run without a window is covered too. The session does the other cases.
2. **Nothing is set aside before the first frame,** also for Dreamcast and GameCube. Section 2a says "at the start"; 10g says that a Stop before the first picture renames nothing. The state is not loaded either way.
3. **S14 copies at the end of the session, before the core is unloaded.** Earlier it is not known whether the memory only comes late (S15). If the core crashes, there is no copy; the core for Saturn has then not written either.
4. **A gap between S14 and S15:** a core with late memory, in a session that ends before the memory comes, is treated as S14, so its good `.bak2` can be pushed out.
5. **A core that leaves out the 0xFF at the end** (`genesis_plus_gx`): an ordinary save can be shorter with and without its tail. By S4 a longer `.bak2` then stays and the newer `.bak` is replaced, so `.bak2` can be older than "the last two starts". Built as written.
6. **The notice after a crash** comes at each start that finds `.stateauto.old` and no `.stateauto`, so again after a second crash. On Dreamcast and GameCube only when a state was there.
7. **`autosave_sram` returns `Saved` or `Waiting`;** a write can come a few frames after 4 s; a failure text goes when the game returns to what is in the file (E2).
8. A run without a window sets a state aside when it writes a save, but not for a core without save memory. The previews use a folder of their own.

## 5. Not done, not verified
- **No real core, game or app.** For the user or the Tester with a free test ROM: save in the game, press Stop, start again; the same with a Neo Geo Pocket, Lynx or Saturn game; once while paused; look at the title bar.
- That the core for Saturn writes `<game>.srm` at unload, and that `genesis_plus_gx` keeps its pointer at 0 bytes, is from reading, not tried. Whether any core offers its memory late is not known.
- No really full disk and no power cut: a write was stopped by a limit on the file size. Windows and Linux were not compiled; the kill tests and the runner tests are for unix only.
- A game that pauses for 2 s in the middle of saving can still leave a half-made save until its next write (limit named in the spec).
- The real data folder was not opened.
- **Left for others:** user guide, TROUBLESHOOTING and DATA-DICTIONARY (C1); a save put back by hand beside a state (E4, Q-08). PC-HANDOFF-1 builds on `launcher.rs`: the change is the first lines of `spawn` and one test.

## 6. Fix round after the Tester's r1 (2026-12-29)
Code head `4737c09`; on top of it only documents. Report: `docs/05-quality/reports/tester/2026-12-29-test-DATA-SAFE-SAVES-1-r1.md`. X1 was not touched.

| Defect | What changed | Check again |
|---|---|---|
| G1 | TROUBLESHOOTING, "The game does not start because of its save": steps to put a moved save back; the new `.srm` and `.stateauto` go to a second folder first | the guide's steps, carry on switched on |
| G2 | "Get an earlier save back": step 7 repeats step 4 and takes `.srm.bak2` from the copies of step 3 | the same |
| C1 | The temporary name takes at most 218 bytes of the file's name, cut between two letters (`safe_file::part_for_tmp`). Writing and cleaning use the same function. Names up to 218 bytes are as before; `is_tmp` (backup) did not have to change | `cargo test --locked -p vuretro-library --lib safe_file` |
| T1 | Two tests: the length of an erased save; a copy that stops halfway (error and kill) leaves both copies | `cargo test --locked -p vuretro-runner battery` |

**Walked through:** G1 and G2 with the real session and files, carry on switched on, and a copy of the made-up core whose states hold the save (scratch folder, not in the repository). G1 by the old text: the game had 20 and the file became 20 (the defect). By the new text: 3 and 3, and the new game's 20 is in the second folder. G2: the first try had save 2, the second save 1; `.srm.bak2` in `saves` had been written over by then.

**Very long names, my choice: the copies are not cut.** Their names are in the guide, and two games whose names begin alike would share one copy. In letters of one byte, with `.srm`:
| Letters in the name | What happens |
|---|---|
| to 241 | everything works |
| 242 to 245 | a `.stateauto` cannot get its other name; it stays. With a core that gives vuretro its save memory, the times of the two files still keep the game from going on from it, except when the save is at most 10 seconds newer. With a core that keeps its own save file they do not (corrected 2026-12-29 by the PM from test r2, L1) |
| from 246 | no place to carry on from (as before this item) |
| from 247 | no copies. An ordinary save is written, and the log says that it has no copy. What needs a copy first is refused, and the title bar tells it: erasing the save, a save from a core with too little room for the old one, and one from late memory over a good save. The old save stays |
| from 252 | `.srm` itself does not fit (as before) |

So no good save is lost for want of a copy, but a player with such a name cannot erase a save in the game. That is new against main, where it was erased without a copy. If that is not wanted, it is a rule of the design (TA).

**Self-check (not a PASS confirmation),** clean `git archive` extract of `4737c09`:
- fmt, clippy `-D warnings` (the five crates, all targets): clean. Tests: `core` 131 (1 ignored), 4, 233; `library` 797 (24 ignored), 25 (1 ignored), 16, 16; `play` 123; `runner` 121 (4 ignored), `saves` 8, `stop` 5; `src-tauri` check ok, 51. All passed.
- Skipped: smoke (start and arguments not changed), clippy of `src-tauri` and npm (no file changed there), full suite (not asked for).
- Seen failing first (`aa35b81`): 4 tests for long names. The two of T1 passed at once, as the code was right; they catch the Tester's two breaks. 7 breaks on purpose. The first run missed two: a cut inside a letter, for which the test was made stricter (`4737c09`), and a break that changed nothing in fact, replaced by a limit one byte shorter. Then all were caught. No expected value of an older test was changed.

**Not verified:** Linux and Windows (names there are counted in bytes and UTF-16 units; the cut is by bytes, which is the smaller of the two); disks with a shorter limit than 255; a real game.
