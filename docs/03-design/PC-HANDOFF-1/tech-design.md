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
  No process was started, stopped or signalled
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
| Desktop (`explorer /desktop=...`) | not expected: `explorer` should live as long as a program is on its desktop (hypothesis, RULE-WINE-09). The new rule covers it anyway if `explorer` ends early |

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
| Program | tied to the prefix, started since Play, not under `C:\windows\`, and in no row below | yes, until it ends |
| Updater | file name contains `update` | yes, until another program has been seen; after that it is passing |
| Passing | crash reporters and anti-cheat services by name; anything under `C:\windows\` that is not a service (`start.exe`, `cmd.exe`, `msiexec.exe`, `winedbg.exe`); a Wine process at most 5 s old that is not tied yet or still shows the loader's name | at most 5 s |
| Service | `leftover.rs` `is_service`: `winedevice`, `services`, `plugplay`, `svchost`, `rpcss`, `explorer`, `conhost`, from the system folders | no |
| Not ours | not tied, or another prefix | no; never signalled |

- Names for "passing": `crashpad`, `crashhandler`, `crashreport`, `crashsender`, `bssndrpt`, `beservice`, `beclient`, `easyanticheat`. They come from `archive::rank::HELPER_WORDS`. The whole of `is_helper` is **not** used: it also holds `patch`, `config`, `setup` and `install`, which may be the step before the game. Plain `crash` is not used either, because of games such as Crash Bandicoot.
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

**One addition for the default engine.** The rule "the first argument is a Windows path" was seen on Sikarugir only. The games' default is Wine Staging 11.21. The look also accepts a first argument whose file name is a Wine loader followed by a Windows path. Section 10 names the real check that is still owed.

**The fact from this Mac** (`winedevice.exe` can outlive its wineserver): it is a service, so it never keeps a session open, whether its server lives or not.

## 4. The launcher

New `adapters/handoff.rs`: a pure state machine over `ProcSys` and a clock. `Runner` gets `follow: Option<Handoff>`, set in `spawn_native` when all hold: macOS, `spec.stop` is there, and `WINEPREFIX` is in `spec.env`. So `NativeSpec`, `GameProcess` and `App` do not change.

| Call | New behaviour |
|---|---|
| `poll` | the process ended: keep its status, ask `Handoff`. Still open: `None`. Over: `Some(Exit)`. After Stop: `Some` as soon as the started process has ended |
| `wait` | waits for the same end as `poll`, then ends the prefix. `wait_for_exit` calls it without `poll`, so it must follow too |
| `stop` | as today: `wineserver -k`, then the started process is killed. `Handoff` is marked as stopped |
| `ran_for` | `None` while the started process runs. After it ended: from the start until it or the last program was gone. The waiting of rule 4 is never counted |

**Ending the prefix** (in `wait`, for a normal end and for Stop): `wineserver -k`, once. Then look every 100 ms, at most 2 s, until nothing is tied. What is still there gets SIGKILL through `signal_if`, with the tie, PID and start time proven again just before it; then at most 1 s more. This is needed because a handed-off game is not our child, so `child.kill()` cannot reach it. It also ends a `winedevice.exe` left without a server. It widens nothing: `-k` is meant to end all of these. The wineserver itself is never signalled, because it saves the registry.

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

- **Level 1 stands.** No command, event, stored format, port or dependency changes; the behaviour is the one in the row's criteria; no screen changes. The work is about half a day. The time limit of choice 1 goes beyond criterion (1) ("until that process ends or Stop is pressed"), so it is a separate run that needs the user's yes.
- **No ADR.** The tie is ADR-011, applied to another prefix. `ran_for` and the payload of `game-exited` stay as in ADR-010 and ADR-007. The TA adds the follow and `wine_procs/` to the SAD after the merge.
- **REQ-QEXIT-06 must change before the code** (BA, about 20 min). It describes today's fault as accepted. Proposed content:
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

**Must fail first (H1):** `a_game_started_by_a_launcher_that_ends_is_not_stopped`, in `launcher.rs`, macOS, real processes and no Wine. The stand-in `wine` starts a stand-in game and exits 0. The game is the test's own binary with `arg0` `C:\Game\game.exe`, holding a file in a temporary `.wine-<uid>/server-<dev>-<ino>` of a temporary prefix, as test T10 of DEF-034 does. The stand-in `wineserver` writes a line to a file and ends the game. It uses only `spawn_native`, so it compiles today. It checks that 2 s after the launcher ended `poll` gives `None`, the game is alive and `wineserver` was not called. When `poll` gives `Some`, as today, the test calls `wait` as `App::watch` does, and fails because the game is dead.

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
| H13 | First argument as a Windows path, and as a Wine loader followed by one | pure |
| H14 | `stop` without `WINEPREFIX` (a disc dismount), or no `stop`: today's behaviour. The existing tests of `launcher.rs` stay as they are | existing and fake |
| H15 | `App::watch` with a process that follows: one end, play time from `ran_for`, no card at 30 min, a card at 8 s | core, fake process |
| H16 | The move: all Steam tests pass with no expected value changed | existing |

**Only on a real Mac:** a launcher game on Wine Staging and one ordinary game (it ends without an added wait).

## 9. Choice for the user

**1. A program we do not know stays in the background for ever after the game. What then?** Stop works in every option.

| Option | For | Against |
|---|---|---|
| A. "Playing" stays until it ends or Stop is pressed | no more work; never wrong about a game | play time grows, and no other game can be started until Stop |
| **B. After 10 minutes in which all of them together use under 1 % of one processor core, the app ends the session and leaves the program alone (recommended)** | never stuck for ever, and never stops a game by mistake; the idle time is not counted | one more run (45 min); a small program may stay until it ends or the Mac restarts |
| C. As B, but the program is stopped | nothing stays behind | a game left paused could lose its progress |

If a game was idle and B was wrong about it, the game goes on. Only Stop and its play time are lost for the rest of that session.

A is what is built if there is no answer: runs 1 and 2 do not depend on it.

## 10. Risks and what is not verified

| # | Risk | Guard |
|---|---|---|
| R1 | On Wine Staging a process does not show the tie or a Windows path. Then nothing is found and the game is stopped, as today | H13; a read-only check before the merge (below) |
| R2 | An unknown program keeps "Playing" on | Stop; choice 1 |
| R3 | A game started more than 5 s after its launcher ended (a script that waits) is still stopped | as today; a line in the log |
| R4 | The move breaks Steam | a move only, H16, done when no other item writes there |
| R5 | A desktop start with a crash reporter left on the desktop: `explorer` may stay, so "Playing" stays | as today (hypothesis); Stop |

**Way back:** revert the commit of run 2. The move of run 1 can stay.

**Not verified**
- No launcher game and no real Wine was run. No Wine process was running when this was written.
- That Wine Staging 11.21 shows the tie and the command line like Sikarugir. **Owed before the merge:** with any Windows game open on the default engine, the Domain expert reads `ps` and `lsof` of its processes (5 min, read only). It can be part of one of the user's trial sessions.
- That a new process is in the process table before its launcher can end (from knowledge of Wine). H8 tests the logic, not Wine.
- The times of section 7.

## 11. Runs

| Run | Who | Minutes | Content | Needs |
|---|---|---|---|---|
| 0 | BA | 20 | REQ-QEXIT-06 as in section 6 | nothing |
| 1 | Engineer | 40 | H1 committed failing; the move to `wine_procs/` (H16) | run 0; DEF-034 slice A and STEAM-STARTING-1 merged |
| 2 | Engineer | 45 | `handoff.rs`, `Runner`, H2 to H15, `CHANGELOG.md`, handoff | run 1 |
| 3 | Engineer | 45 | choice 1 B: processor time of the followed programs, tests, log line | run 2; the user's yes to B |
| T | Tester | 40 | the scoped checks: library crate, its dependents, core | run 2 or 3 |

If run 2 passes 45 minutes, H10 and H11 with their code become a run of their own. The working plan counts one Engineer run for this item; it needs two, or three with B.
