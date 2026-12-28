---
id: TD-PC-HANDOFF-1
status: draft
date: 2026-12-28
author-role: ta
sources: >
  code of main at 9622034: crates/library/src/adapters/{launcher,wine_installer,windows_pc}.rs, crates/library/src/archive/rank.rs,
  crates/core/src/{service,ports,quickexit}.rs, src-tauri/src/commands/launch.rs, src-tauri/src/main.rs;
  branch defect/DEF-034 at f49881c, read only: adapters/steam/{probe,leftover,matching,tie_macos,mod,tests}.rs and the tech design TD-DEF-034 of that branch;
  docs/01-business-analysis/spec/pc-quickexit.md (REQ-QEXIT-01, -02, -06, -15; RULE-WINE-07 to -09);
  docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md (Q-04, Q-05); ADR-007, ADR-010, ADR-011.
  docs/01-business-analysis/reports/domain-expert/2026-12-28-research-wine-process-look.md (644ae78; runs on both engines, RULE-WINE-81 to -87).
  The TA started, stopped and signalled no process
revised: 2026-12-28, after the Domain expert's runs (sections 2, 3, 8, 10) and the BA's questions Q-10 and Q-11 (section 9)
links: PC-HANDOFF-1 (docs/04-wbs/backlog.md); docs/04-wbs/context/PC-HANDOFF-1.md; DEF-034; PC-QUICKEXIT-1; CD-046
---
Role: ta

# Tech design: a game started by a launcher that ends is no longer stopped (PC-HANDOFF-1)

## 1. Does the code do this? Yes

Confirmed by reading; not seen with a real launcher game.

1. `spec()` (`wine_installer.rs:575`) starts the game and sets `stop` to `wineserver -k`.
2. `App::watch` (`service.rs`) asks `Runner::poll`, which looks only at the `wine` process it started.
3. When that process ends, `watch` calls `Runner::wait`, and `wait` always runs `cleanup`: `wineserver -k` for the prefix. Every program in it ends, the game included.

| Start mode | Affected |
|---|---|
| Direct (`zoom`, `game_windows.json`, cnc-ddraw) | yes |
| Desktop (`explorer /desktop=...`) | no: `explorer` ends about 1 s after the last program on its desktop (seen on Staging, RULE-WINE-85). The new rule covers it anyway if `explorer` ends early |

**A second path, not in the backlog row.** A launcher that ends within 0.6 s is caught in `App::begin`, which answers "already finished" or an error and drops the process. No `wineserver -k` runs, so the game lives, but the app does not know: no Stop, no play time, and another game can be started. The same fix covers it, because it sits in `poll`.

Not affected: Steam games (ADR-010), Mac programs, consoles, and vuretro on Windows, where `stop` dismounts the disc.

## 2. The rule

The session is the time the app shows "Playing". It covers what Play started and every program that came from it.

1. While the process that Play started runs, nothing changes. A launcher that stays open keeps the session open, as today.
2. When it ends, the app looks at once at the processes of **this game's prefix** (section 3).
3. A **program** keeps the session open. Wine's services never do.
4. **Passing** processes are waited for, at most 5 s after the launcher or the last program ended.
5. With neither left, the session is over and `wineserver -k` runs as today. After an ordinary game this is at the first look, so nothing is added to the wait.
6. While programs run, the app only asks whether those it knows are alive, every 0.5 s. When all are gone, it takes a full look again. This follows a chain of launchers and a game that restarts itself.
7. Programs older than this session do not keep it open, and are not ended by it (section 5).
8. Stop ends everything in the prefix (section 4).

| Class | Which | Keeps the session open |
|---|---|---|
| Program | tied to the prefix, started since Play, not under `C:\windows\`, and in no row below. A bare name (`game.exe`) counts, and so does a tied process older than 5 s whose name cannot be read | yes, until it ends |
| Updater | file name contains `update` | yes, until another program has been seen; after that it is passing |
| Passing | crash reporters and anti-cheat services by name; anything under `C:\windows\` that is not a service (`start.exe`, `cmd.exe`, `msiexec.exe`, `winedbg.exe`), also by a bare name (`cmd`, `start.exe`; list below); a Wine process at most 5 s old that is not tied yet, has no readable arguments or still shows the loader's name | at most 5 s |
| Service | `leftover.rs` `is_service`: `winedevice`, `services`, `plugplay`, `svchost`, `rpcss`, `explorer`, `conhost`, from the system folders | no |
| Not ours | not tied, or another prefix | no; never signalled |

- Names for "passing": `crashpad`, `crashhandler`, `crashreport`, `crashsender`, `bssndrpt`, `beservice`, `beclient`, `easyanticheat`. They come from `archive::rank::HELPER_WORDS`. The whole of `is_helper` is **not** used: it also holds `patch`, `config`, `setup` and `install`, which may be the step before the game. Plain `crash` is not used either, because of games such as Crash Bandicoot.
- **Bare names that are Wine's own** (with or without `.exe`, any case): `cmd`, `start`, `wineboot`, `rundll32`, `msiexec`, `winedbg`, `conhost`, `explorer`, `reg`, `regedit`, `regsvr32`, `winecfg`. Every other bare name is a program: a wrong guess then only keeps "Playing" on, and never stops a game.
- An updater holds at first because it may be the step between the launcher and the game. After the game it is only a leftover.
- A look that was cut short counts as passing: the next one goes on from where it stopped (`Tie` keeps its cursor). After 5 s the session ends as today, with a line in the log.

**Why 5 s:** a new Wine process may hold no server file in its first seconds (`matching.rs` `SETTLED_SECS`), and Steam's follow uses the same time (`END_DEBOUNCE`).

**Why not `wineserver -w` with a time limit** (the Domain expert's idea): it says only that something runs. It cannot tell a game from a crash reporter, and `wait_for_wine` in our own code notes services that keep the server alive for ever.

**Time limit for an unknown program that never ends:** choice 1 in section 9.

## 3. How the app sees the processes: reuse DEF-034's look

**Reuse it.** Its tie is right for any prefix: a process belongs to a prefix when it holds that prefix's `server-<dev>-<ino>` folder open or mapped (ADR-011). A second way to list the processes would be a second set of faults. The Steam-specific parts (`prepare_engine`, `SteamAdapter`, the `steam.exe` rules) are not used.

**Where it should live:** a new folder `crates/library/src/adapters/wine_procs/`, used by both Steam and the launcher. `launcher.rs` must not depend on `adapters/steam/`.

| Moves there | From |
|---|---|
| `matching.rs`, `tie_macos.rs`, whole | `adapters/steam/` |
| `Server`, `server_state`, `is_service`, `tied_now` as free functions over a prefix | `leftover.rs` |
| `is_wineserver` | `probe.rs` |
| New trait `ProcSys`: `processes`, `server_dir`, `descriptor_paths`, `region_walk`, `alive`, `signal_if`, `now_secs`; `SteamSys: ProcSys` | `steam/mod.rs`; the bodies from `real.rs` |

- It is a move with no change of behaviour: `steam/mod.rs` re-exports the names, and no Steam test changes an expected value.
- **When:** only once DEF-034 slice A **and** STEAM-STARTING-1 are merged. Both write in `adapters/steam/`, so an earlier move would conflict. Wave 3 of the working plan already has this order. Until then no Steam file is touched.
- macOS only, as today. On other systems the launcher keeps today's behaviour.

**Which processes are looked at: changed.** `is_candidate` asks for a Windows path as first argument. That is wrong on both engines: a game started by a bare name shows `game.exe` (seen, RULE-WINE-82), would be missed, and would still be stopped. New rule: a candidate is a process of this user whose short name (`pbi_comm`) is a Wine loader (`wine`, `wine64`, `wine-preloader`, `wine64-preloader`), or whose first argument is a Windows path. Then the tie alone decides; name, parent and current folder prove nothing (RULE-WINE-83).
- `ProcInfo` gets `wine: bool`, read once per new process with the `PROC_PIDTBSDINFO` call that `alive` already makes. The name `sysinfo` gives is not used: it comes from the program file or the arguments.
- **Arguments are read again** at every look while a process is under 5 s old, and once after that. Today only an empty or loader name is read again. On Sikarugir a new process can for a moment show its *parent's* arguments (seen), and the table keeps the first answer. A game that kept the name of its `cmd.exe` launcher would be taken for "passing" and stopped.
- The tie is a **mapped** file; no Windows process held an open descriptor once it was up (seen, both). So the region walk is the normal way here, not the exception.

**Leftovers in the same folder.** A new server can start beside up to five old services, and all of them share one `server-<dev>-<ino>` (seen). So the tie does not tell old from new. The rule does not need it to: services never hold a session, and programs are told apart by their start time (rule 7).

**The fact from this Mac** (`winedevice.exe` can outlive its wineserver): it is a service, so it never keeps a session open, whether its server lives or not.

## 4. The launcher

New `adapters/handoff.rs`: a pure state machine over `ProcSys` and a clock. `Runner` gets `follow: Option<Handoff>`, set in `spawn_native` when all hold: macOS, `spec.stop` is there, and `WINEPREFIX` is in `spec.env`. So `NativeSpec`, `GameProcess` and `App` do not change.

| Call | New behaviour |
|---|---|
| `poll` | the process ended: keep its status, ask `Handoff`. Still open: `None`. Over: `Some(Exit)`. Let go (section 9): `Err`. After Stop: `Some` as soon as the started process has ended |
| `wait` | waits for the same end as `poll`, then ends the prefix. `wait_for_exit` calls it without `poll`, so it must follow too. After a session that was let go, or while an older program lives, it does **not** end the prefix |
| `stop` | as today: `wineserver -k`, then the started process is killed. `Handoff` is marked as stopped |
| `ran_for` | `None` while the started process runs. After it ended: from the start until it or the last program was gone. The waiting of rule 4 is never counted |

**On the launcher of DATA-SAFE-SAVES-1** (this item is built on its branch, or on `main` after its merge; `Runner` changed there since this was written):
- `Runner` has `requests`, `asked`, `limits`, `left` and `passed` for console games. In `spawn_native` `requests` is `None`, so `stop` kills at once and the limits of 3 s and 10 s never apply to a Windows game. That stays so: set `follow` only there, mark the stop in that branch of `stop`, and never set `asked`.
- `wait` first holds the limits of a console game that was asked to close. Leave that loop as it is; the follow comes after it and only with `follow`.
- `poll` calls `end_if_overdue` while the process runs; nothing to add there.
- The look at the save at the top of `spawn` is for console games only and is not repeated in `spawn_native`.
- The tests of Stop and of the unreadable save in `launcher.rs` stay green unchanged.

**Ending the prefix** (in `wait`, for a normal end and for Stop): `wineserver -k`, once. Then look every 100 ms, at most 2 s, until nothing is tied. What is still there gets SIGKILL through `signal_if`, with the tie, PID and start time proven again just before it; then at most 1 s more. This is needed because a handed-off game is not our child, so `child.kill()` cannot reach it. It also ends services left without a server, up to five, which `-k` cannot reach. SIGKILL and not SIGTERM: Sikarugir's controller `winedevice.exe` ignores SIGTERM (RULE-WINE-87). It widens nothing: `-k` is meant to end all of these. The wineserver itself is never signalled, because it saves the registry.

**Exit status.** `Exit.code` is `None` after a hand-off, because the launcher's status says nothing about the game. The log line then reads "not known", which `log_line` already supports. With no hand-off it is unchanged.

**Log.** One line in `native.log` per event, with no path: `the launcher ended; following N programs`, and `the session ended: <no program left | stopped | the look was cut short>`.

## 5. The cases asked for

| Case | What happens |
|---|---|
| Launcher ends, game runs | "Playing" stays, Stop works, play time counts to the game's end |
| Launcher stays open after the game | as today: the session lasts until the launcher is closed or Stop. Play time includes it. It has a window the person can close |
| Launcher ends and nothing follows | as today; the quick-exit card if under 15 s |
| Launcher ends after 2 s, the game crashes at 8 s | quick-exit card with 8 s |
| Launcher ends after 2 s, the game is played for an hour | no card, one hour of play time |
| Crash reporter left | session over at most 5 s after the game; then ended |
| Updater left after the game | the same |
| Unknown program that never ends | "Playing" until Stop, or choice 1 |
| **Two games in one prefix** | Each library entry has its own prefix (`game_root`), and one game is open at a time. It can happen when vuretro was quit during a game and Play is pressed again. The older program (start time before this session) does not keep the session open. While an older *program* lives, the end of this session runs neither `wineserver -k` nor the ending of what is left, so it is not stopped. Stop ends both |
| Another game's prefix, or Steam's | never matched: other folder, other inode |

**Quick-exit card:** still decided by time and by Stop only (REQ-QEXIT-01, -02, -17). The time is `ran_for`, which `App::quick_exit` already prefers.

**Play time:** `App::finish` already takes `ran_for`. No change in core.

**Discord or other status:** the app has none (searched in `crates`, `src-tauri`, `ui`). The Playing banner, the Play lock and the stop keys all hang on `game-exited`, which still comes once, at the real end.

**Saves:** a game is no longer killed in the middle of its run, which is the gain here. At a normal end every program that counts is gone before `-k`, so no game is cut off while it saves. An updater or crash reporter may be.

**Quitting vuretro meanwhile:** as today. The quit hook handles Steam only, so the game keeps running, the watch ends, and nothing is stopped. The next vuretro does not pick the game up again. The play time of that session is lost, today as well, because only `finish` writes it: a finding for a row of its own, not changed here.

## 6. Rulings

- **Level 1 stands, with choice 1 B too.** No command, event, stored format, port or dependency changes; the behaviour is the one in the row's criteria; no screen changes. The code is about three hours in four runs, at the upper edge of level 1. The time limit of choice 1 goes beyond criterion (1) ("until that process ends or Stop is pressed"), so it is a separate run. The coordinator reports that the user approved all recommendations of this evening in advance; it stays marked for the final review.
- **No ADR.** The tie is ADR-011, applied to another prefix. `ran_for` and the payload of `game-exited` stay as in ADR-010 and ADR-007. The TA adds the follow and `wine_procs/` to the SAD after the merge.
- **REQ-QEXIT-06 had to change before the code.** Done by the BA in revision 3 of the spec (REQ-QEXIT-06, -18 to -25). REQ-QEXIT-25 still needs the corrections of section 9. What was asked for:
  - A launcher that starts the game and then ends is not the end of the game. The session lasts until no program of the game's Windows is left, or Stop.
  - A quick exit is judged on the time from Play to the end of the last program, without the app's own waiting.
  - Given a launcher that ends after 2 s and a game that runs for 30 min, then no message, and 30 min of play time. Given the game ends at 8 s, then a quick exit of 8 s. Given nothing follows, then as today.
  - After a hand-off the log line gives the exit status as not known.
  - Remove "This item does not change how a hand-off is handled" and the matching line in the out-of-scope list; mark RULE-WINE-09 as history for the direct start.
  - Add the classes of section 2 in plain words, and the two-games case.

## 7. Performance budget

| What | Budget | Measured by |
|---|---|---|
| While the started process runs | nothing added | reading |
| First look after it ended | 100 ms normally, 500 ms at most (walk limit) | the log line, real Mac |
| While following | one `alive` call per known program every 0.5 s; under 0.1 % of one core | real Mac |
| Ordinary end of a game | no wait before `-k`; at most 3 s after it, normally under 0.6 s | fake clock; real Mac |
| End with something passing | at most 5 s before `-k` | fake clock |
| Stop | as today, plus at most 3 s | fake clock |

All of it runs on the watch thread, never on the UI's.

## 8. Tests

**Must fail first (H1):** `a_game_started_by_a_launcher_that_ends_is_not_stopped`, in `launcher.rs`, macOS, real processes and no Wine. The stand-in `wine` starts a stand-in game and exits 0. The game is the test's own binary with `arg0` `C:\Game\game.exe`, with a file in a temporary `.wine-<uid>/server-<dev>-<ino>` of a temporary prefix. It **maps** that file and closes it, as real Wine processes do. The stand-in of DEF-034's test T10 keeps it open, so it would pass even with a broken region walk. A test binary has no short name `wine`; its Windows path makes it a candidate. The stand-in `wineserver` writes a line to a file and ends the game. It uses only `spawn_native`, so it compiles today. It checks that 2 s after the launcher ended `poll` gives `None`, the game is alive and `wineserver` was not called. When `poll` gives `Some`, as today, the test calls `wait` as `App::watch` does, and fails because the game is dead.

| # | Check | How |
|---|---|---|
| H2 | The game ends: `poll` gives `Some` within 1 s, `wineserver -k` ran once, `code` is `None` | real, no Wine |
| H3 | Stop after a hand-off ends the game, also one that ignores `-k` and SIGTERM; a process of another prefix lives | real, no Wine |
| H4 | Launcher ends within 0.6 s: `App` gets a `Running`, not "already finished" | real, no Wine |
| H5 | Only services left, with or without a wineserver: over at the first look, `-k` ran | fake |
| H6 | A crash reporter, `winedbg.exe` or `cmd.exe` left: over after 5 s, not before | fake clock |
| H7 | An updater before the game holds; the same one after the game is released after 5 s | fake clock |
| H8 | A chain of launchers, and a game that restarts itself with a new process not tied yet: never over in between | fake clock |
| H9 | `ran_for`: launcher 2 s and nothing else gives 2 s though 5 s were waited; game to 8 s gives 8 s; `None` while the launcher runs. Boundary 14 999 and 15 000 ms with a wait | fake clock |
| H10 | An older program: the session ends without it and `-k` does not run; Stop ends both. An older service does not prevent `-k` | fake |
| H11 | A cut look goes on at the next; after 5 s it ends with its log line | fake |
| H12 | `CrashBandicoot.exe`, `Patchwork.exe` and `GameConfig.exe` are programs | pure |
| H13 | Candidates: short name `wine` with a bare name, with no arguments, and with a loader followed by a path; a Windows path without the short name. Never: `wineserver`, a Mac program | pure |
| H17 | The game shows `game.exe`, `Game.exe -dx11` or a name in quotes: it holds the session, and Stop ends it | fake; one real, run from a copy of the test binary named `wine` |
| H18 | A new process shows no arguments, then its parent's `cmd.exe`, then `game.exe`: never over, and it ends as a program. The table reads it again although it had an answer | fake clock; fake `ProcTable` |
| H19 | Bare `cmd`, `start.exe` and `CMD.EXE` are passing; `command.exe` and `starter.exe` are programs | pure |
| H20 | Five leftover services, with and without a new server: the session is over at the first look, `-k` runs, and all five are gone after it | fake clock |
| H14 | `stop` without `WINEPREFIX` (a disc dismount), or no `stop`: today's behaviour. The existing tests of `launcher.rs` stay as they are | existing and fake |
| H15 | `App::watch` with a process that follows: one end, play time from `ran_for`, no card at 30 min, a card at 8 s | core, fake process |
| H16 | The move: all Steam tests pass with no expected value changed | existing |

**Only on a real Mac:** a launcher game on Wine Staging and one ordinary game (it ends without an added wait).

## 9. Choice 1: a program we do not know stays for ever after the game

Taken: **B**, on recommendation, for the final review. Stop works in every option.

| Option | For | Against |
|---|---|---|
| A. "Playing" stays until it ends or Stop is pressed | no more work; never wrong about a game | play time grows, and no other game can be started until Stop. **Not** "never thinks for ever that a game runs" |
| **B. A program that never did any work is let go after 10 minutes and left alone (recommended)** | the common leftover no longer blocks; a game that was played is never let go | one run of 45 min; a leftover that was busy once still needs Stop, as in A |
| C. As B, but the program is stopped | nothing stays behind | a program we do not know is stopped |

**B costs one run, not more.** `App::watch` already has the way out it needs (below), so core does not change. If run 3 passes 45 minutes, stop and ship A: runs 1 and 2 are complete without it.

**The rule (answers to Q-10 and Q-11)**
1. It applies only after the process that Play started has ended. A game with no launcher can stay paused for ever.
2. The time is cut into minutes, from the end of the launcher. For each program that holds the session, the app takes the processor time (user and system) it used in that minute.
3. A program is **busy**, for the rest of its life, once it used 1 % of one core or more in one minute. The first minute after its own start is not counted, because starting under Rosetta is work too.
4. It is also busy when it had used more than 60 s of processor time at the first look. This covers a game that was played while its launcher was still open.
5. The session is let go after 10 minutes in a row in which every program that holds it was there, past its first minute, and never busy. A new program, or one whose time cannot be read, starts the count again.
6. So a game that was really played keeps the session however long it is paused. When it ends and only a quiet leftover stays, the count starts then.
7. **Sleep does not count.** The clock is `Instant`, which on macOS stands still while the Mac sleeps; the share is taken over the time that really passed on it.

**What letting go does**
- `poll` answers `Err`. `App::watch` already reads that as "over, but not known to have ended by itself", so there is **no quick-exit card** and no log line that says the game closed. This answers Q-10 point 4 without a new field.
- `wait` returns at once: **no `wineserver -k`, no SIGKILL**, not even for services.
- `ran_for` ends where the 10 minutes began, so they are not play time.
- `native.log` gets one line: `the session ended: N quiet programs were left alone`.

**Afterwards**
- The next Play of that game treats it as an older program: it holds nothing, and `-k` is not run while it lives. Stop ends it.
- A setup step that fails at that next Play still runs `wineserver -k` on the prefix (`wine_installer.rs`, two places), as today. For a program that never did any work, nothing is lost.
- **Removing the game is not refused**, neither then nor today while the game is open: `App::remove_one` and `remove_installed` check nothing, and the page asks only the usual question. The files go and the program runs on without them. B does not make it worse for a quiet program. For a game that is being played it is a fault of its own, for a row of its own. Proposed there: refuse for the open game; otherwise end what runs in that prefix first, then delete.

**How it is measured:** `proc_pid_rusage`, one call per held program per minute. Its times are in Mach units and need `mach_timebase_info` on Apple silicon.

**Corrections for the BA in REQ-QEXIT-25:** per program and not all together; "never busy" with points 3 and 4; the count as in point 5; then Q-10 and Q-11 can be closed. The spec's text on sleep, on ending nothing, on the card and on the play time is right as it is.

| # | Tests of run 3 (fake clock, fake processor times) |
|---|---|
| I1 | A quiet program: let go at 10 min, not at 9 min 59 s; nothing signalled, `-k` not run |
| I2 | A game busy for one minute, then paused for 3 hours: not let go |
| I3 | A game played for an hour ends, a quiet program stays: let go 10 min later; play time to the end of the game |
| I4 | Work in the first minute only: still let go. More than 60 s of processor time at the first look: never |
| I5 | A new program, or an unreadable time, starts the count again |
| I6 | The process Play started still runs: never |
| I7 | `App::watch` with a process that answers `Err` at 2 s of `ran_for`: no card, play time 2 s, one end |
| I8 | A real child that works for 2 s is measured as 2 s, within 20 % (the Mach units) |

## 10. Risks and what is not verified

| # | Risk | Guard |
|---|---|---|
| R1 | A real game maps so many files that the walk is cut at every look for 5 s. Then it is stopped, as today | the walk goes on from its cursor; H11; the real check below |
| R2 | An unknown program keeps "Playing" on | Stop; choice 1 |
| R3 | A game started more than 5 s after its launcher ended (a script that waits) is still stopped | as today; a line in the log |
| R4 | The move breaks Steam | a move only, H16, done when no other item writes there |
| R5 | A desktop start with a crash reporter left on the desktop: `explorer` stays, so "Playing" stays | as today; Stop |
| R6 | A desktop start with DXMT whose program cannot start: `explorer` stays for ever (seen) and "Playing" with it | as today; Stop; a row of its own |
| R7 | The Wine server dies during a game: on Staging the game freezes and "Playing" stays | Stop ends it by PID, although `-k` reaches nothing (H3, H20) |
| R8 | The limits of choice 1 (1 %, first minute, 60 s, 10 min) are chosen, not measured. A quiet leftover that works now and then stays until Stop | it errs on the side of the game |
| R9 | The wider candidate rule also changes Steam's look, which shares it | the tie still decides; all Steam tests |

**Way back:** revert the commits of runs 2a to 3. The move of run 1 can stay.

**Seen since the first version** (Domain expert, 644ae78, on Staging 11.21 and Sikarugir 10.0, with Wine's own programs as launcher and game): the tie, the names, that a game is visible and tied before its launcher is gone (RULE-WINE-84), and the list of services.

**Not verified**
- No real game, launcher or window. A read of `ps` and the mapped files of one real game is still useful, for the time of the walk (R1). It no longer blocks the merge.
- The times of section 7 and the limits of section 9.
- That `Instant` stands still in sleep is knowledge of Rust's library, not checked here.

## 11. Runs

| Run | Who | Minutes | Content | Needs |
|---|---|---|---|---|
| 0 | BA | done; 10 more | REQ-QEXIT-25 corrected, Q-10 and Q-11 closed (section 9) | before run 3 |
| 1 | Engineer | 40 | H1 committed failing; the move to `wine_procs/` (H16), with no change of behaviour | DEF-034 slice A and STEAM-STARTING-1 merged |
| 2a | Engineer | 40 | the look: `wine` in `ProcInfo`, candidates, arguments read again, classes (H12, H13, H18, H19; all Steam tests) | run 1 |
| 2b | Engineer | 45 | `handoff.rs`, `Runner`, the other H tests, `CHANGELOG.md` | run 2a |
| 3 | Engineer | 45 | choice 1 B (I1 to I8), handoff | run 2b; the BA's 10 min |
| T | Tester | 45 | the scoped checks: library crate, its dependents, core | run 3 |

Four Engineer runs; the working plan counts one. If time is short, run 3 is the one to leave out (option A).
