---
id: CONTEXT-PC-HANDOFF-1
status: draft
date: 2026-12-28
author-role: ta
sources: docs/03-design/PC-HANDOFF-1/tech-design.md
links: docs/04-wbs/backlog.md (PC-HANDOFF-1)
---
Context note of PC-HANDOFF-1 (process.md, PRO-37). At most 80 lines: shorten or drop what is no longer needed. Facts with their place, no conclusions about PASS.

## Read, and what it says (main at 9622034; ta, 2026-12-28)
Adapters are in `crates/library/src/adapters/`.
- `launcher.rs` `Runner`: `poll` looks at its own child only; `wait` always runs `cleanup` (the `stop` command, once); `stop` = `cleanup`, then `child.kill()`.
- `wine_installer.rs:575` `spec`: `stop` = `<engine bin>/wineserver -k`, `WINEPREFIX` in `env`. Three start modes (Domain expert, 2026-12-21, Q-05).
- `windows_pc.rs`: on Windows `stop` dismounts the disc, with no `WINEPREFIX`. It must not be followed.
- `crates/core/src/service.rs` `begin`: a process that ends within 0.6 s is dropped as finished or failed, with no cleanup and no watch.
- Same file, `watch`: polls every 100 ms, then calls `wait`; `quick_exit` and `finish` already prefer `GameProcess::ran_for()`.
- Same file, `finish`: the only place that writes play time.
- `src-tauri/src/main.rs` `on_run_event`: the quit hook closes Steam only; a game keeps running.
- `wine_installer.rs:1210` `game_root`: one prefix per library entry.
- `crates/library/src/archive/rank.rs` `HELPER_WORDS`: includes `patch`, `config`, `setup`, `install`; too wide for this item.
- Branch `defect/DEF-034` at f49881c: `leftover.rs` (`Server`, `server_state`, `is_service`, `tied_now`), `matching.rs` (`Tie`, `is_candidate`, `program_of`), `tie_macos.rs` (`alive`, `signal_if`). Test T10 (`tests.rs`, `of_two_real_processes_only_the_one_of_our_prefix_is_ended`) shows how to make a stand-in Windows process.

## Findings and decisions
- The defect is confirmed by reading, not by a run. A second path (launcher under 0.6 s) leaves the game running unseen; the same fix covers it.
- Follow inside `poll`: no change to `NativeSpec`, `GameProcess`, `App`, events or stored files. Level 1, no ADR.
- DEF-034's look is reused from `adapters/wine_procs/` (moved in run 1b, below). Steam keeps its own rule (its test counts how often arguments are read), so only games get the wider one.
- Services never hold a session, so a `winedevice.exe` without a wineserver does not either.
- Run 0 is written (ba, 2026-12-28): `docs/01-business-analysis/spec/pc-quickexit.md` revision 3, REQ-QEXIT-06 and -18 to -25, each criterion with its H test. UC-28 follows it.
- Design section 9: option B taken on recommendation, under the user's word of 2026-12-28 (CD-046); stays in the final review (REQ-QEXIT-25).
- Q-10 and Q-11 answered (ta, design section 9): only programs that were never busy are let go, judged per program; `poll` answers `Err`, which `App::watch` already takes as an end without a card. REQ-QEXIT-25 is corrected and both are closed (ba); bare names are in REQ-QEXIT-18 and -19. Sleep is tested by H21 and I9, the log line and the unlocked Play by I10 (ta, 2026-12-29).
- Domain expert, 644ae78: a game can show a bare name (`game.exe`); the tie is a mapped file, not an open one; a new process can show its parent's arguments; up to five services stay when a server is killed. Design sections 3 and 8 follow it.
- `remove_one` (`service.rs`) and `remove_installed` (`wine_installer.rs`) refuse nothing while a game or a leftover runs: a row of its own.
- SIGTERM (DEF-034's open question): the only one in the code is Stop of a Steam game, by the game's PIDs (`steam/play.rs`). Wine's services and server call `setsid`, so a signal to a process group misses them.
- `Instant::now` in the toolchain here asks for clock 8 (`CLOCK_UPTIME_RAW`): it stands still in sleep (`otool` on `libstd`, ta). Ages from `now_secs` do not: never use them for the 5 s.
- H4 is to be tried with launcher status 0 and not 0 (REQ-QEXIT-23).
- Setup steps can run `wineserver -k` on the game's prefix: `wine_installer.rs` `stop_prefix_server`, and the command runner near line 1839 when a command fails.
- For the PM, a possible new row: the play time of a session is lost when vuretro is quit during a Windows game.

## Run 1b: the move (engineer, 2026-12-29)
- `wine_procs/`: `mod.rs` (trait `ProcSys`), `matching.rs`, `tie_macos.rs`, `real.rs` (`RealProcs`), `prefix.rs` (called `look.rs` until 2a; `Server`, `server_state`, `is_wineserver`, `is_service`, `tied_now`). `SteamSys: ProcSys`; `RealSys` holds a `RealProcs` and passes its seven calls on; `now_secs` is the trait's own in both.
- `ProcInfo.wine` is there and always false (`Table::list` in `real.rs`).
- `steam/mod.rs` imports `matching` only: outside the tests nothing in Steam uses `tie_macos`, and the import would be a warning.
- Order of runs: 2a, 2b, then 1a, 2c, 3 (plan: `docs/08-implementation/reports/engineer/2026-12-29-plan-PC-HANDOFF-1.md`).

## Run 2a: the rule for games (engineer, 2026-12-29)
- `matching::Rule` (`Steam` is the default, `Games`) is handed in once: `RealProcs::new(rule)`, `ArgvRecheck::new(rule)`, `Tie::new(rule)`. For the TA to look at: `Tie` and `ArgvRecheck` keep it, so no call in Steam changed.
- `class::class_of(p, young)`: 2b decides `young` on the session's clock (first seen at most 5 s ago).
- `pbi_comm` holds 15 characters: `wine64-preloader` shows as `wine64-preloade`; `is_loader` knows it.
- Under `Games` a short name is read again whenever the arguments are; `processes_of` always reads the arguments of its PIDs.
- For 2b (ta review, 2026-12-29, `docs/02-architecture/reports/ta/2026-12-29-ta-review-pc-handoff-1.md`): hand the rule to `prefix::tied_now`; add five bare service names to `WINES_OWN`; the steady follow asks `alive` only, never `processes_of`. The plan and 2a's four deviations are accepted.
- Unused until 2c: `#[cfg_attr(not(test), expect(dead_code, reason = "used from run 2c"))]` on the outermost item only; what it calls counts as used.

## Run 2b: when the session is over (engineer, 2026-12-29)
- `adapters/handoff.rs` `Handoff`: `new(sys, clock, prefix)` right **before** the spawn (it remembers the Wine processes there then: "older" is by PID and start time in that list, not by comparing start times, which fails when the wall clock is set back, H22). Then, only once the started process has ended: `is_over()` at every `poll`. Also `stop()`, `ran_for()`, `handed_off()` (then `code` is `None`), `ends_prefix()` (whether `wait` may run `-k`), `take_notes()` (lines for `native.log`).
- Follow: `alive` every 0.5 s. A full look when all are gone, and every 2 s while only an updater holds. `processes_of` once, right before the end: the last question for names.
- A new process without a tie or a name gets its own 5 s from when it was first seen; one that holds another prefix's server is told apart, so Steam beside a game adds no wait.
- `prefix::tied_now(sys, rule, ...)` starts afresh (2c: `Rule::Games` after `-k` and before SIGKILL); `tied_with` goes on with a kept `Tie`.
- `native.log` gets no line when nothing followed the started process, but for a look that was cut short.
- Ta review of 2b: the six deviations are accepted. Its two changes are made (own commit after 7ee6d1a): a new program still undecided after 5 s holds the session (`in_doubt`, a full look every 2 s), and a look every 250 ms while waiting.

## Runs 1a and 2c: the launcher (engineer, 2026-12-29)
- `launcher.rs`: `Runner.follow` (macOS), made in `spawn_native` right before the spawn when `stop` and `WINEPREFIX` are there. `wait` follows too, then `-k` and `Handoff::end_what_is_left` (2 s, then SIGKILL to what is proven again, 1 s).
- `native.log` is opened to add to: without that, a game that still writes goes over the app's lines. They start with `[vuretro] `.
- Tests with real processes: `launcher/follow.rs` (`Bed`; the stand-in maps its file and closes it, ignores SIGTERM and ends when `<name>.end` is there).
- `handed_off()` is taken back when a program in doubt proves to be another prefix's.
- Added to an ordinary game, debug build, three runs: 11 to 16 ms at the start, about 45 ms at the end (one look before `-k`, one after). `an_ordinary_game_ends_without_a_wait` prints them.

## Run 3: letting go of what never worked (engineer, 2026-12-29)
- `handoff/quiet.rs` `Quiet`: processor time of each held program once a minute, a full look before letting go. A new process that may be the prefix's, or a time or window list that cannot be read, starts the ten minutes again.
- First seen when the launcher ends, a program's first minute is not judged: a quiet one is let go 11 minutes after the launcher. After a game the leftover is known already: 10 minutes.
- Run 3b: also busy at the first look with 6 s that are 1 % of the time since Play, and for life once a window of its PID was seen (`ProcSys::mac_windows`; the list is read in `wine_procs/windows_macos.rs`, moved from Steam). Another prefix's new process no longer restarts the count.
- After the first test: only `crashpad_handler`, not `crashpad`, is a helper; `beclient` and `beservice` at the start of the name only. Tests with stand-ins take a lock shared by all runs on this Mac (`wine_procs/tests.rs` `stand_ins`): the app sees the programs of every test, and a new one makes the end of a game wait.
- `let_go()`: `poll` answers `Err`, `ends_prefix()` is false, so `wait` does nothing.
- Under Rosetta `mach_timebase_info` says 1/1 while `proc_pid_rusage` still counts 24 MHz ticks (measured): `tie_macos::cpu_time` asks `hw.tbfrequency`.

## Left to do
- Useful, not blocking: mapped files of one real game, read only, for the time of the walk (domain-expert, 5 min).
- The test, then the merge. Handoff: `docs/08-implementation/reports/engineer/2026-12-29-handoff-PC-HANDOFF-1.md`.
- After the merge: SAD, `wine_procs/` and the follow (ta, 15 min).
