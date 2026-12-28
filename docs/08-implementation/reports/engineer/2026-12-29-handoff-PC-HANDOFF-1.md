---
id: HANDOFF-PC-HANDOFF-1-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/PC-HANDOFF-1/tech-design.md, docs/01-business-analysis/spec/pc-quickexit.md
links: docs/08-implementation/reports/engineer/2026-12-29-plan-PC-HANDOFF-1.md, docs/04-wbs/context/PC-HANDOFF-1.md
---
Role: engineer

# Handoff — PC-HANDOFF-1 r1 (runs 1a to 3)
- Branch: `design/PC-HANDOFF-1`. Head of the code and tests: `3c2dc96`; after it only this report changed. Not pushed. Environment: macOS 27.2, Apple M5 Pro, Rust 1.100 (x86_64, under Rosetta).
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Tests on a clean `git archive` extract of `3c2dc96`: all passed, section 3.
- Run 3: estimate 25 to 35 min, not stated before the start (my omission); actual about 20 min. Child agents: none. Context note updated: yes.

## 1. Done
| Run | Commits (red, then code) | What |
|---|---|---|
| 1b | `8271b77` (a move, no red) | The look at Wine's processes is in `wine_procs/` |
| 2a | `8ebffa9`, `957c18d` | The rule for games; the classes program, updater, passing, service |
| 2b | `85626fe`, `074cee1`; `e164071`, `378ba1a` | `handoff.rs`: when a session is over; doubt keeps it open |
| 1a, 2c | `875fb7f`, **`173eed4`**, `b661302` | `launcher.rs`: Playing, Stop, play time, end |
| 3 | `de141e5`, `1ae1a89`; `95087b4`, `3c2dc96` (more tests) | Option B: a quiet leftover is let go |

**Correction:** my last message named one commit without its hash. It is `173eed4`, the red tests of run 2c.

After letting go, `poll` answers `Err`, and `wait` does nothing: no `wineserver -k`, no signal.

## 2. How to build, run and check
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/pc-handoff
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/pc-handoff
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo test --locked -p vuretro-library --lib -- handoff:: wine_procs launcher::follow   # 49 tests, 13 s
cargo test --locked -p vuretro-core --test service -- followed let_go                   # H15, I7, I10
cargo test --locked -p vuretro-library --lib -- adapters::steam                         # H16
cargo test --locked -p vuretro-library --lib -- --nocapture an_ordinary_game            # prints the times
cargo fmt --all --check
cargo clippy --locked --all-targets -p vuretro-core -p vuretro-library -p vuretro-runner -- -D warnings
```
`src-tauri` needs a page to build: `ui/dist`, or `TAURI_CONFIG='{"build":{"frontendDist":"<folder with an index.html>"}}'`.

### Where each test is
`A` = `crates/library/src/adapters/`. "Real" = real processes, stand-ins without Wine.

| Test | File | Name |
|---|---|---|
| H1 | `A/launcher/follow.rs`, real | `a_game_started_by_a_launcher_that_ends_is_not_stopped` |
| H2, H4 | same | `the_session_ends_with_the_game_and_says_nothing_about_its_exit_status` |
| H3, H17 | same | `stop_ends_a_game_that_was_handed_off_and_nothing_of_another_prefix` |
| H14 | same | `a_game_without_a_wine_prefix_is_not_followed`, and the older tests of `launcher.rs` |
| H20 | same; fake in `A/handoff/tests.rs` | `leftover_services_keep_nothing_open_and_are_gone_after_the_end`; `services_never_keep_a_session_open` |
| H5 | `A/handoff/tests.rs` (fake Mac and clock) | `services_never_keep_a_session_open` |
| H6 | same | `a_helper_left_behind_is_waited_for_five_seconds` |
| H7 | same | `an_updater_holds_until_the_game_was_seen` |
| H8 | same | `a_chain_of_launchers_and_a_game_that_restarts_itself_are_one_session` |
| H9 | same | `the_wait_is_never_in_the_time` |
| H10 | same | `an_older_program_does_not_hold_and_is_not_ended` |
| H11 | same, lines 465 to 545 | four tests on a cut look and doubt, and `while_waiting_a_look_is_taken_every_quarter_of_a_second` |
| H17 fake | same | `a_game_shown_by_its_bare_name_holds_the_session_and_stop_ends_it` |
| H18 | same, lines 313 to 360; table half in `A/wine_procs/tests.rs` | `a_new_game_that_shows_nothing_...`; `a_young_process_...` (two) |
| H21, H22 | same | `sleep_neither_ends_the_session_nor_counts_as_play`; `a_wall_clock_set_back_makes_no_game_older_than_play` |
| H12, H19 | `A/wine_procs/tests.rs` | `a_game_named_like_a_helper_is_a_program`; `wines_own_programs_are_passing_also_by_a_bare_name` |
| H13 | same | `a_game_is_looked_at_by_its_short_name_or_its_windows_path`; `the_rule_of_steam_does_not_take_the_short_name` |
| H15 | `crates/core/tests/service.rs` | `a_followed_game_is_judged_and_counted_by_its_own_time` |
| H16 | `A/steam/` | the 257 existing tests |
| I1 | `A/handoff/tests.rs` | `a_program_that_never_did_any_work_is_let_go_and_left_alone` |
| I2 | same | `a_game_that_was_played_is_never_let_go` |
| I3 | same | `after_the_game_a_quiet_program_is_let_go_ten_minutes_later` |
| I4 | same | `work_in_the_first_minute_does_not_count_but_...` |
| I5 | same | `a_new_program_or_an_unreadable_time_starts_the_count_again`; `a_game_that_only_just_started_is_not_overlooked_before_letting_go`; `while_a_program_is_undecided_a_quiet_one_is_not_let_go` |
| I6 | same | `while_the_started_process_runs_nothing_is_counted` |
| I9 | same | `sleep_is_no_part_of_the_ten_minutes` |
| I8 | `A/wine_procs/tests.rs`, real | `the_processor_time_of_a_real_process_is_read_in_seconds` |
| I7, I10 (App) | `crates/core/tests/service.rs` | `a_program_that_is_let_go_shows_no_card_and_frees_the_place` |
| I10 (Runner) | `A/launcher/follow.rs`, real, clock 200 times as fast | `after_letting_go_nothing_is_ended_and_the_log_says_so` |

### What to break on purpose
I tried each of these; the tests named fail now, and the file was put back. **Three breaks failed nothing at first** (marked *); `95087b4` and `3c2dc96` add their tests.

| Break | Fails |
|---|---|
| `handoff/quiet.rs`, `take`: never set `busy` | I2, I3, H1's fake twin |
| `quiet.rs`, `take`: `_ => true` (unreadable counts as quiet) | I5, and five more |
| `handoff.rs`, `is_over`: no `look` before `lets_go` | I5 |
| `handoff.rs`, `look`: drop `newcomer` | I5, second test * |
| `handoff.rs`, `look`: drop `undecided && !self.in_doubt` | I5, third test * |
| `quiet.rs`, `restart`: drop `used > PLAYED` | I4 * |
| `quiet.rs`, `restart`: drop the 1 % since Play | I4 |
| `handoff.rs`, `ends_prefix`: drop `!self.let_go` | I1, I10 |
| `launcher.rs`, `poll`: drop the `Err` | I10 |
| `tie_macos.rs`, `cpu_time`: take ticks for nanoseconds | I8 |
| `handoff.rs`, `tied`: ages from the wall clock (run 2b) | H21 |
| `handoff.rs`, `is_elsewhere`: always false (run 2b) | `the_wine_of_another_prefix_adds_no_wait` |

## 3. Self-check results — not a PASS confirmation
On the clean extract of `3c2dc96`:
- fmt and clippy (`-D warnings`): clean for core, library, runner and `src-tauri`.
- Tests passed / ignored: core 370 / 1, library 846 / 24, runner 191 / 5, `src-tauri` 52 / 0. None failed.
- H16: the 257 Steam tests have the same names and results as at `f534724`. Of the other names of that commit, only the 11 of `safe_file` are gone; `main` moved that file.
- The tests of this item, three more runs in the worktree at `95087b4`: 48 of 48 passed each time.
- **I7 and I10 (App half) passed already at the red commit**: `App::watch` needed no change. They guard it; they do not prove new code.
- An ordinary game (debug build, stand-in, three runs, at `b661302`): 11 to 16 ms more at the start, **about 45 ms more at the end**. Accepted by the coordinator.

## 4. Spec gaps and deviations
New in run 3; the TA has ruled on them, and points 2 and 3 are changed by run 3b (section 6):
1. **11 minutes after a launcher, 10 after a game.** Section 9 says a program's first minute is not judged and the 10 minutes need every program past it. A leftover first seen when the launcher ends is therefore let go at 11 minutes; the test table says "10 min" for I1. I followed the rule, the longer of the two. The play time ends where the 10 minutes began, so it holds that first minute.
2. **Also busy at the first look:** a program that had used 1 % or more of the time since Play (when that is over a minute). Without it a light game, played while its launcher was open and then paused, could be let go.
3. **Any new Wine process starts the count again**, also one of another prefix. With Steam busy beside it, a leftover may be let go later or never.
4. **Ticks per second come from `hw.tbfrequency`, not from `mach_timebase_info`.** Under Rosetta the latter answers 1/1 while `proc_pid_rusage` still counts at 24 MHz (measured here), so work would look 42 times too small and a played game would be let go.

Earlier ones, accepted by the TA or the coordinator:
- The short name is read again with the arguments; `processes_of` reads them afresh for games.
- A loader followed by a program is judged by that program once it is not young; `Start Game.exe` is a game.
- "Older than Play" is a list made right before the start.
- A new process has its own 5 s; names are asked for once more before the end; a full look every 2 s while only an updater or a doubt holds, every 250 ms while waiting.
- Wine of another prefix is told by its own server folder. When doubt ends that way, the launcher's exit code is given back.
- No log line when nothing followed, but for a cut look. `native.log` is opened to add to.

No expected value of an existing test was changed.

## 5. Not done, limits, not verified
- **Never tried with a real launcher, game, Wine or Steam.** What a real leftover or a paused game uses of the processor is not measured; the 1 % is the design's.
- A game that stays under 1 % of a core in every minute would be let go. It is not closed and loses nothing, but "Playing" goes off, the rest is not counted, and Stop no longer reaches it until the next Play.
- `cpu_time` was run only under Rosetta on Apple silicon: not as a native arm64 build, not on an Intel Mac.
- The end of a followed game is noticed up to 0.5 s late, so close to 15 s the quick-exit card may not show.
- A prefix folder that cannot be read during play has no test of its own.
- Skipped: npm and UI (no file changed), ignored tests, Linux and Windows builds (the new code is macOS only; not compiled there).

## 6. Run 3b (addendum, after the TA's review of run 3, `ed4c20c`)
Where this section differs from the ones above, it holds. Head of the code and tests: `b198b30`; after it only this report changed. Estimate 15 min, actual about 15 min.

| Commit | What |
|---|---|
| `0dd4a46` | The move: `windows()`, its helpers and `MacWindow` are in `wine_procs/windows_macos.rs`. A diff shows only `pub(super) fn` turned into `pub fn`. `in_dock` stays in `steam/window_macos.rs` |
| `c3afee3` | Failing tests: five tests failed |
| `73f755a` | The code: the window rule, the 6 s, another prefix's new process, `lets_go` with nothing held |
| `b198b30` | One more test, for a break that failed nothing |

- **No permission question by design:** owner, layer, size, transparency and visibility are read, never a title, an owner's name or a picture. Steam's window look reads the same list.
- While every held program is busy, the list is not read.

**Tests** (`A/handoff/tests.rs`, all with the fake Mac):

| Test | Name |
|---|---|
| I11 | `a_program_that_once_showed_a_window_is_never_let_go`; `a_window_that_nobody_can_see_keeps_nothing_open`; `a_minute_without_the_list_of_windows_is_not_judged` |
| I4 | two cases more in `work_in_the_first_minute_...`: 2 s and 6 s used in a launcher of 90 s |
| I5 | `new_processes_of_another_prefix_do_not_start_the_count_again`; `any_new_process_of_the_prefix_starts_the_count_again` |
| Nothing held | `nothing_is_let_go_when_nothing_is_held` |
| Real list, by hand | `A/wine_procs/tests.rs`, `the_windows_of_this_mac_by_process_and_size` (ignored) |

```sh
cargo test --locked -p vuretro-library --lib -- --ignored --exact --nocapture adapters::wine_procs::tests::the_windows_of_this_mac_by_process_and_size
```

**What to break on purpose** (each tried; each fails a test now):
- `quiet.rs`: the window check at the first look, and the one each minute; `on_screen`, `alpha` or the size; `shown.is_some()`; the 6 s.
- `handoff.rs`: the empty `held` in `lets_go`; `is_elsewhere` in the recount; `newcomers` among the tied (*, failed nothing before `b198b30`) and among the untied.

**Self-check on a clean extract of `b198b30`, not a PASS confirmation:**
- fmt and clippy clean: core, library, runner, `src-tauri`.
- Passed / ignored: core 370 / 1, library 852 / 25, runner 191 / 5, `src-tauri` 52 / 0. None failed.
- H16: the 257 Steam tests have the same names and results as at `f534724`.
- The real list, read once on this Mac: 97 windows in 0.2 s, 8 of them on screen, by PID and size.

**One failure seen, cause not found:** `an_ordinary_game_ends_without_a_wait` failed once ("at the first look") while other builds ran (load about 19). Seven more runs in the worktree and the clean extract passed. The test gives its child 100 ms to end, and other tests start stand-ins beside it; either could explain it. I left the test as it is.

**Limits:**
- Not tried with a real game's window. That the window belongs to the PID of the Windows program itself is taken from how Wine's Mac driver works.
- A window that is minimised, or on another Space, at every look does not count.
- `after_letting_go_nothing_is_ended_and_the_log_says_so` now reads the real list of windows, so it needs a session with a screen. Without one nothing is let go, and the test fails after 30 s.
- Whether macOS shows a permission question was not watched for on the screen; the reading gave its result without waiting for one.

## 7. Fix round after the first test (addendum; `4321e92`, F1 to F3 and the unsteady test)
Where this section differs from the ones above, it holds. Head of the code and tests: `8361a4d`; after it only this report, the changelog and the context note changed. Estimate 15 min, actual about 18 min.

| Commit | What |
|---|---|
| `9857ff0` | Merge of `origin/main` (`395cddc`), no conflict. **Its message is wrong:** REN-04 is the change of a game's renderer, not renamed games |
| `c5a5bf2` | F1's failing test; the tests for F2 and F3; the lock (below) |
| `623c6ae` | F1's fix |
| `8361a4d` | A second unsteady test |

- **F1:** `beclient` and `beservice` count only at the start of the file name. Of the others, `crashpad` had the same fault (`CrashPaddle.exe`), so it is now `crashpad_handler`, the name of that program. **For the TA:** the design (`2d25cbf`) still lists `crashpad` anywhere; I followed its own rule "when in doubt it is a game". `crashhandler`, `crashreport`, `crashsender`, `bssndrpt` and `easyanticheat` stay: I know no word of a game that holds them.
- **F2:** `a_prefix_that_cannot_be_read_does_not_end_the_session`. It fails when such a look counts as complete (tried).
- **F3:** `waiting_alone_waits_for_the_game_too` now asks, right before the game's end, that it is alive and that `-k` has not run. It fails with the loop switched off (tried).

### The unsteady test: it was the test
- **Cause, seen:** four runs of the suite at once, with a line added for the try. In 31 of 32 the started process had ended, and the session waited for another test's stand-in that had just started and held no server yet. The app sees the programs of every test, also of another run on this Mac. `the_session_ends_with_the_game_...` failed for the same reason.
- **Cure:** tests that start stand-ins hold a lock file shared by all runs on this Mac (`stand_ins` in `wine_procs/tests.rs`); the three that measure how fast a session ends hold it alone. A Steam test that starts stand-ins got one line for it. The fixed 100 ms became a wait for the real end of the process.
- **It proves the same:** still "at the first look". It fails when an ordinary game is made to wait (tried).
- **A second one:** `stop_ends_a_game_that_was_handed_off_...` failed in 5 of 20 such runs, because its launcher had not ended yet when Stop came. It now waits for the hand-off.
- Since `8361a4d`: 20 of 20 runs passed, four at a time. A run of `launcher::follow` alone now takes 21 s instead of 13. Runs of an older commit do not know the lock and can still disturb.

### Can an ordinary game really wait 5 s?
Yes, but I expect it rarely; I have no measured rate.
- **When:** a Wine program must have started so shortly before the game's end that it holds no server yet at the one look. One that already holds its server, of this or another prefix, adds no wait.
- **How long:** the app looks again every 250 ms, so the wait ends when the program shows whose it is. The full 5 s come only when it never does. A service of the game's own prefix is told by its path once it holds the server.
- **Most likely** with Steam or a second Windows game starting beside it. The Tester's ordinary game with real Wine showed no such wait (802 to 814 ms, against 794 to 800).
- **What the person sees:** the game's window is gone, and "Playing" stays on for that time. It is not counted as play time, and nothing is lost.

### Self-check on a clean extract of `8361a4d`, not a PASS confirmation
- fmt and clippy clean: core, library, runner, `src-tauri`.
- Passed / ignored: core 371 / 1, library 924 / 27, runner 191 / 5, `src-tauri` 56 / 0. None failed.
- H16: the 257 Steam tests have the same names and results as at `f534724`.

### Limits
- Programs under `C:\windows\` are waited for 5 s only, so a game run by `javaw.exe` or `winevdm.exe` from there would be stopped (Tester, O2; the design's rule).
- I ran no real Wine. A crash reporter built on Crashpad under another name than `crashpad_handler` now holds "Playing" until it ends, is let go, or Stop.
- Not changed: `USE-CASES.md` still says "not built" (Tester, O5; the BA's file).
