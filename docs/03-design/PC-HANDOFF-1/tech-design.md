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
revised: 2026-12-28, after the Domain expert's runs (sections 2, 3, 8, 10) and the BA's questions Q-10 and Q-11 (section 9); 2026-12-29, checked against main at db69ff7, STEAM-1 slice 4 at 082e88c and the launcher of DATA-SAFE-SAVES-1 at 538401a (sections 3, 8, 9, 11)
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
| Passing | crash reporters and anti-cheat services by name; anything under `C:\windows\` that is not a service (`start.exe`, `cmd.exe`, `msiexec.exe`, `winedbg.exe`), also by a bare name (`cmd`, `start.exe`; list below); a Wine process at most 5 s old that is not tied yet, has no readable arguments or still shows the loader's name | at most 5 s; a new Wine process gets its own 5 s from when it was first seen |
| Service | `leftover.rs` `is_service`: `winedevice`, `services`, `plugplay`, `svchost`, `rpcss`, `explorer`, `conhost`, from the system folders | no |
| Not ours | not tied, or another prefix | no; never signalled |

- Names for "passing": anywhere in the file name `crashpad_handler`, `crashhandler`, `crashreport`, `crashsender`, `bssndrpt`, `easyanticheat`; **only at its start** `beservice` and `beclient` (BattlEye), because a game can be called `CubeClient.exe` (Tester, F1). When in doubt it is a game: a name that a game could contain is matched at the start, in full or not at all. So it is `crashpad_handler` and not `crashpad`, because of `CrashPaddle.exe`. The price: a Crashpad reporter under another name counts as a program and keeps "Playing" on until it ends, is let go (section 9) or Stop is pressed. The names come from `archive::rank::HELPER_WORDS`. The whole of `is_helper` is **not** used: it also holds `patch`, `config`, `setup` and `install`, which may be the step before the game. Plain `crash` is not used either, because of games such as Crash Bandicoot.
- **Bare names that are Wine's own** (with or without `.exe`, any case): `cmd`, `start`, `wineboot`, `rundll32`, `msiexec`, `winedbg`, `conhost`, `explorer`, `reg`, `regedit`, `regsvr32`, `winecfg`, and the services `services`, `winedevice`, `plugplay`, `svchost`, `rpcss`. Every other bare name is a program: a wrong guess then only keeps "Playing" on, and never stops a game.
- **Why the services too** (added 2026-12-29): so far they always showed their full path, so a bare one is not seen. If one came, it would be a program and keep "Playing" on after the game. Option B is no cure: a `winedevice` without its server was measured at about 1 % of a core (Domain expert), which is where "busy" begins. As passing it is waited for 5 s at most.
- An updater holds at first because it may be the step between the launcher and the game. After the game it is only a leftover.
- **A look that was cut short** (corrected 2026-12-29): the next one goes on from where it stopped (`Tie` keeps its cursor). After 5 s, a program that is not from before Play, not another prefix's, and still not decided is *in doubt*: it holds the session like a program, with a full look every 2 s until it is decided or gone. Doubt goes to the game here as everywhere else, Stop frees it, and option B judges it like any other. With no such program the session ends after 5 s, with its line in the log. Doubt is short: one process gets 65 536 calls at most and is then "not ours". It lasts only when the prefix folder cannot be read, for example because it was moved during play.

**Why 5 s:** a new Wine process may hold no server file in its first seconds (`matching.rs` `SETTLED_SECS`), and Steam's follow uses the same time (`END_DEBOUNCE`).

**Why not `wineserver -w` with a time limit** (the Domain expert's idea): it says only that something runs. It cannot tell a game from a crash reporter, and `wait_for_wine` in our own code notes services that keep the server alive for ever.

**Time limit for an unknown program that never ends:** choice 1 in section 9.

## 3. How the app sees the processes: reuse DEF-034's look

**Reuse it.** Its tie is right for any prefix: a process belongs to a prefix when it holds that prefix's `server-<dev>-<ino>` folder open or mapped (ADR-011). A second way to list the processes would be a second set of faults. The Steam-specific parts (`prepare_engine`, `SteamAdapter`, the `steam.exe` rules) are not used.

**Where it should live:** a new folder `crates/library/src/adapters/wine_procs/`, used by both Steam and the launcher. `launcher.rs` must not depend on `adapters/steam/`.

Checked on 2026-12-29 against `main` at db69ff7 with STEAM-1 slice 4 (082e88c). **The move still holds.** STEAM-STARTING-1 added `window.rs`, `window_macos.rs` and `starting.rs`, which stay in Steam's folder and only use the look. DEF-035 and slice 4 change none of the lines below. Line numbers are those of 082e88c; paths are in `adapters/steam/`.

| To `wine_procs/` | From |
|---|---|
| `matching.rs` (517 lines), `tie_macos.rs` (296), whole, with `git mv` | the same names |
| `mod.rs`, trait `ProcSys`: `processes`, `server_dir`, `descriptor_paths`, `region_walk`, `now_secs`, `alive`, `processes_of`, `signal_if` | `mod.rs:155-285`, trait `SteamSys`, lines 157, 205, 210, 216, 227, 234, 240, 255. `SteamSys: ProcSys` keeps the other methods, `signal` (252) too |
| `real.rs`, `RealProcs`: the process table and its reads | `real.rs`: fields 24 and 26; `refresh_kind`, `keep_user`, `Table`, `read_all`, `read_some` (67-139); the seven bodies at 238, 350-381 and 410. `RealSys` keeps a `RealProcs` and passes the calls on |
| `prefix.rs` (`look.rs` in run 1b): `Server`, `is_service`, `tied_now`, `server_state(sys, prefix, procs)` | `leftover.rs` 27-33, 48-71, 72-106, 111-129. `SteamAdapter::server_state` stays as one line that calls it (used by `client.rs` 80 and 302, `window.rs` 263) |
| `is_wineserver` | `probe.rs` 76-82. The rest of `probe.rs` stays |

- **How Steam's files stay almost as they are:** `steam/mod.rs` imports the two moved modules (`use super::wine_procs::{matching, tie_macos}`), so every `super::matching::...` in `leftover.rs`, `play.rs`, `probe.rs` and `window.rs` still works. The `pub use` list at `mod.rs:60` stays. `leftover.rs`, `client.rs`, `play.rs` and `window.rs` change only their import lines and the places named above.
- **Tests:** the four fakes in `steam/tests.rs` (215 `Fake`, 1202 `Blind`, 3623 `FakeSys`, 6770 `Only`) are split into two `impl` blocks, with the same bodies; `real::refresh_kind` and `real::keep_user` (2331, 3498-3502) get their new path. No expected value changes.
- `&dyn SteamSys` is passed where `&dyn ProcSys` is asked for; the toolchain here (Rust 1.100) allows that.
- `ProcInfo` gets its new field `wine: bool` in this run too, so that no later run touches Steam's folder. The literals in the tests get `wine: false`.
- **When:** after STEAM-1 slice 4 is merged. DATA-SAFE-SAVES-1 does not matter for the move, because it does not touch these files.
- This is not work on the Steam feature, which has its stopping point (CD-046 section 9): Steam keeps its behaviour in every run of this item.
- macOS only, as today: `wine_procs`, `handoff.rs` and the field `follow` are behind `cfg(target_os = "macos")`, so the other systems get no unused code. There the launcher keeps today's behaviour.

**Which processes are looked at: changed.** `is_candidate` asks for a Windows path as first argument. That is wrong on both engines: a game started by a bare name shows `game.exe` (seen, RULE-WINE-82), would be missed, and would still be stopped. New rule: a candidate is a process of this user whose short name (`pbi_comm`) is a Wine loader (`wine`, `wine64`, `wine-preloader`, `wine64-preloader`), or whose first argument is a Windows path. The kernel keeps 15 characters of a short name, so the last one shows as `wine64-preloade`: compare the names cut to 15. Then the tie alone decides; name, parent and current folder prove nothing (RULE-WINE-83).
- **For games only.** `RealProcs` is made with one of two rules. Steam's keeps today's: `wine` is always false, and arguments are read again only when they said nothing. A test of Steam counts those reads (`steam/tests.rs:5381`), and a change there would need another try with a real Steam. The gap for a Steam game with a bare name stays, not seen, as a possible row.
- `ProcInfo.wine` is read when a process is first seen, and again whenever its arguments are (a process can become Wine after its start), with the `PROC_PIDTBSDINFO` call that `alive` already makes. The name `sysinfo` gives is not used: it comes from the program file or the arguments.
- **Arguments are read again** at every look while a process is under 5 s old, and once after that. Today only an empty or loader name is read again. On Sikarugir a new process can for a moment show its *parent's* arguments (seen), and the table keeps the first answer. A game that kept the name of its `cmd.exe` launcher would be taken for "passing" and stopped.
- **`processes_of` under the games rule** reads the arguments and short names of its PIDs afresh each time. It is for the moment before a signal or a proof only. The steady follow asks `alive` and nothing else, so no arguments are read every 0.5 s.
- **`tied_now` is given the rule** (run 2b); `leftover.rs` hands in Steam's. With Steam's rule a look for a game would miss a bare `game.exe`.
- `<path>/wine C:\...` is passing while young; after that the program behind the loader tells. `Start Game.exe` without quotes is a game's name; `start.exe /exec ...` is Wine's.
- The tie is a **mapped** file; no Windows process held an open descriptor once it was up (seen, both). So the region walk is the normal way here, not the exception.

**Age and sleep.** Two times must not come from the wall clock, which goes on while the Mac sleeps and can be set:
- How long something is waited for as "passing" counts from when it was first seen, on the session's own clock. Else a process that had just started when the Mac went to sleep would be too old on waking, and its game would be stopped.
- "Older than Play" is a list: the Wine processes (PID and start time) seen in one look right before the start. Comparing start times fails when the wall clock is set back (H22).

**When a full look is taken**
- At once when the started process or the last program has ended. So an ordinary end waits for nothing.
- While something is waited for (rule 4): every 250 ms, and at the end of the 5 s. A warm look costs about 10 ms (measured for Steam: 675 processes, release build), so every 100 ms would be near 10 % of a core and 250 ms is about 4 %.
- While only an updater or a program in doubt holds: every 2 s, to see whether the game has come.
- Right before the end the names of what is tied are read once more (`processes_of`), because the table can hold a parent's arguments.
- A new Wine process that holds another prefix's `server-...` folder is known as not ours at once, so Steam beside a game adds no wait.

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

**On the launcher of DATA-SAFE-SAVES-1** (538401a; built on `main` after its merge). Places in `launcher.rs`: `Runner` 47, `poll` 91, `stop` 118, `wait` 136, `cleanup` 178, `spawn_native` 283, its `Runner` literal 309. The test helper `process_with` (440) and `spawn` (269) get `follow: None`.
- `Runner` has `requests`, `asked`, `limits`, `left` and `passed` for console games. In `spawn_native` `requests` is `None`, so `stop` kills at once and the limits of 3 s and 10 s never apply to a Windows game. That stays so: set `follow` only there, mark the stop in that branch of `stop`, and never set `asked`.
- `wait` first holds the limits of a console game that was asked to close. Leave that loop as it is; the follow comes after it and only with `follow`.
- `poll` calls `end_if_overdue` while the process runs; nothing to add there.
- The look at the save at the top of `spawn` is for console games only and is not repeated in `spawn_native`.
- The tests of Stop and of the unreadable save in `launcher.rs` stay green unchanged.

**Ending the prefix** (in `wait`, for a normal end and for Stop): `wineserver -k`, once. Then look every 100 ms, at most 2 s, until nothing is tied. What is still there gets SIGKILL through `signal_if`, with the tie, PID and start time proven again just before it; then at most 1 s more. This is needed because a handed-off game is not our child, so `child.kill()` cannot reach it. It also ends services left without a server, up to five, which `-k` cannot reach. SIGKILL and not SIGTERM: Sikarugir's controller `winedevice.exe` ignores SIGTERM (RULE-WINE-87). It widens nothing: `-k` is meant to end all of these. The wineserver itself is never signalled, because it saves the registry.

**Exit status.** `Exit.code` is `None` after a hand-off, because the launcher's status says nothing about the game. The log line then reads "not known", which `log_line` already supports. With no hand-off it is unchanged.

**Log.** One line in `native.log` per event, with no path: `the launcher ended; following N programs`, and `the session ended: <no program left | stopped | the look was cut short>`. When nothing followed the started process there is no line, but for a look that was cut short.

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
| **Two games in one prefix** | Each library entry has its own prefix (`game_root`), and one game is open at a time. It can happen when vuretro was quit during a game and Play is pressed again. The older program (there before Play) does not keep the session open. While an older *program* lives, the end of this session runs neither `wineserver -k` nor the ending of what is left, so it is not stopped. Stop ends both |
| Another game's prefix, or Steam's | never matched: other folder, other inode |

**Quick-exit card:** still decided by time and by Stop only (REQ-QEXIT-01, -02, -17). The time is `ran_for`, which `App::quick_exit` already prefers.

**Play time:** `App::finish` already takes `ran_for`. No change in core.

**Discord or other status:** the app has none (searched in `crates`, `src-tauri`, `ui`). The Playing banner, the Play lock and the stop keys all hang on `game-exited`, which still comes once, at the real end.

**Saves:** a game is no longer killed in the middle of its run, which is the gain here. At a normal end every program that counts is gone before `-k`, so no game is cut off while it saves. An updater or crash reporter may be.

**Quitting vuretro meanwhile:** as today. The quit hook handles Steam only, so the game keeps running, the watch ends, and nothing is stopped. The next vuretro does not pick the game up again. The play time of that session is lost, today as well, because only `finish` writes it: a finding for a row of its own, not changed here.

## 6. Rulings

- **Level: 1 by its nature, 2 by its size.** No command, event, stored format, port or dependency changes; the behaviour is the one in the row's criteria; no screen changes. The code is now about four hours in six runs (section 11). That passes "half a day at most", so by size alone it is level 2. The spec and this design exist already; what level 2 adds is the Engineer's short plan, checked by the TA. The PM decides. The time limit of choice 1 goes beyond criterion (1) ("until that process ends or Stop is pressed"), so it is a separate run. The coordinator reports that the user approved all recommendations of this evening in advance; it stays marked for the final review.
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
| End with something passing | at most 5 s before `-k`; a new process that appears meanwhile gets its own 5 s | fake clock |
| Looks while waiting | one every 250 ms, about 4 % of one core for 5 s | fake clock (count); real Mac |
| Play | one look before the start, about 25 ms (Steam's cold look, debug build) | real Mac |
| Stop | as today, plus at most 3 s | fake clock |

All of it runs on the watch thread, never on the UI's.

## 8. Tests

**Must fail first (H1):** `a_game_started_by_a_launcher_that_ends_is_not_stopped`, in `launcher.rs`, macOS, real processes and no Wine. The stand-in `wine` starts a stand-in game and exits 0. The game is the test's own binary with `arg0` `C:\Game\game.exe`, with a file in a temporary `.wine-<uid>/server-<dev>-<ino>` of a temporary prefix. It **maps** that file and closes it, as real Wine processes do. The stand-in of DEF-034's test T10 (`steam/tests.rs:6748`) keeps it open, so it would pass even with a broken region walk; how to map and close is at `steam/tests.rs:5507`. A test binary has no short name `wine`; its Windows path makes it a candidate. The stand-in `wineserver` writes a line to a file and ends the game. It uses only `spawn_native`, so it compiles today. It checks that 2 s after the launcher ended `poll` gives `None`, the game is alive and `wineserver` was not called. When `poll` gives `Some`, as today, the test calls `wait` as `App::watch` does, and fails because the game is dead.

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
| H11 | A cut look goes on at the next. A new program that stays undecided holds past 5 s, until it ends; its time counts and Stop frees it. With only an older program undecided: over after 5 s with the log line, and `-k` does not run. While waiting for 5 s, 21 looks at most | fake |
| H12 | `CrashBandicoot.exe`, `Patchwork.exe`, `GameConfig.exe`, `CubeClient.exe` and `CrashPaddle.exe` are programs; `crashpad_handler.exe`, `BEClient.exe` and `BEService.exe` are passing | pure |
| H13 | Candidates: short name `wine` with a bare name, with no arguments, and with a loader followed by a path; a Windows path without the short name. Never: `wineserver`, a Mac program | pure |
| H17 | The game shows `game.exe`, `Game.exe -dx11` or a name in quotes: it holds the session, and Stop ends it | fake; one real, run from a copy of the test binary named `wine` |
| H18 | A new process shows no arguments, then its parent's `cmd.exe`, then `game.exe`: never over, and it ends as a program. The table reads it again although it had an answer | fake clock; fake `ProcTable` |
| H19 | Bare `cmd`, `start.exe`, `CMD.EXE`, `services.exe` and `winedevice.exe` are passing; `command.exe` and `starter.exe` are programs | pure |
| H20 | Five leftover services, with and without a new server: the session is over at the first look, `-k` runs, and all five are gone after it | fake clock |
| H14 | `stop` without `WINEPREFIX` (a disc dismount), or no `stop`: today's behaviour. The existing tests of `launcher.rs` stay as they are | existing and fake |
| H15 | `App::watch` with a process that follows: one end, play time from `ran_for`, no card at 30 min, a card at 8 s | core, fake process |
| H21 | The Mac sleeps: the session's clock stands still while the wall clock and the ages of the processes jump by an hour. During the 5 s of rule 4, with a process that had just started: not over, and the game is then followed. During play: the hour is not in `ran_for` | fake clock and fake `now_secs`, moved apart |
| H22 | The wall clock is set back an hour during the session: a program started after Play is not taken for an older one | fake |
| H16 | The move: all Steam tests pass with no expected value changed, after the move and at the end | existing |

**Only on a real Mac:** a launcher game on Wine Staging and one ordinary game (it ends without an added wait).

## 9. Choice 1: a program we do not know stays for ever after the game

Taken: **B**, on recommendation, for the final review. Stop works in every option.

| Option | For | Against |
|---|---|---|
| A. "Playing" stays until it ends or Stop is pressed | no more work; never wrong about a game | play time grows, and no other game can be started until Stop. **Not** "never thinks for ever that a game runs" |
| **B. A program that never did any work is let go after 10 minutes and left alone (recommended)** | the common leftover no longer blocks; a game that was played is never let go | one run of 45 min; a leftover that was busy once still needs Stop, as in A |
| C. As B, but the program is stopped | nothing stays behind | a program we do not know is stopped |

**B costs one run, not more.** `App::watch` already has the way out it needs (below), so core does not change. If run 3 passes 45 minutes, stop and ship A: the runs before it are complete without it.

**The rule (answers to Q-10 and Q-11)**
1. It applies only after the process that Play started has ended. A game with no launcher can stay paused for ever.
2. The time is cut into minutes, from the end of the launcher. For each program that holds the session, the app takes the processor time (user and system) it used in that minute.
3. A program is **busy**, for the rest of its life, once it used 1 % of one core or more in one minute. The first minute after its own start is not counted, because starting under Rosetta is work too.
4. It is also busy when, at the first look, it had used more than 60 s of processor time, or at least 6 s that are 1 % or more of the time since Play. This covers a game that was played while its launcher was still open. The 6 s keep an ordinary start from counting as work.
   - **It is also busy once it showed a window** (added 2026-12-29, after run 3): at the first look, or at the end of a minute, the Mac's list has a window of its PID that is on screen, not fully transparent and at least 200 x 150 points, on any layer (a full-screen game is not on layer 0). A list that cannot be read makes the minute unjudged. This keeps a quiet game, such as a card game or a visual novel that waits for a click. A leftover that shows a window can be closed by the person. No permission is needed: owner, size, layer and visibility only, as in STEAM-STARTING-1.
5. The session is let go after 10 minutes in a row in which every program that holds it was there, past its first minute, and never busy. A new program, or one whose time cannot be read, starts the count again. So does a new Wine process that is this prefix's or not decided yet; one proven to be another prefix's does not.
   - **So it is 11 minutes after the launcher**, for a program first seen then: its first minute is counted from when it was first seen and is not judged. A leftover known since before the game ended is let go 10 minutes after the game.
6. So a game that was really played keeps the session however long it is paused. When it ends and only a quiet leftover stays, the count starts then.
7. **Sleep does not count.** The clock is `SystemClock` of `vuretro_core::steam_play`, on `Instant`. In the library of the toolchain here, `Instant::now` asks for clock 8, `CLOCK_UPTIME_RAW` (read in its machine code), which stands still while the Mac sleeps; the share is taken over the time that really passed on it.

**What letting go does**
- `poll` answers `Err`. `App::watch` already reads that as "over, but not known to have ended by itself", so there is **no quick-exit card** and no log line that says the game closed. This answers Q-10 point 4 without a new field.
- `wait` returns at once: **no `wineserver -k`, no SIGKILL**, not even for services.
- `ran_for` ends where the 10 minutes began, so they are not play time.
- `native.log` gets one line: `the session ended: N quiet programs were left alone`.

**Afterwards**
- The next Play of that game treats it as an older program: it holds nothing, and `-k` is not run while it lives. Stop ends it.
- A setup step that fails at that next Play still runs `wineserver -k` on the prefix (`wine_installer.rs`, two places), as today. For a program that never did any work, nothing is lost.
- **Removing the game is not refused**, neither then nor today while the game is open: `App::remove_one` and `remove_installed` check nothing, and the page asks only the usual question. The files go and the program runs on without them. B does not make it worse for a quiet program. For a game that is being played it is a fault of its own, for a row of its own. Proposed there: refuse for the open game; otherwise end what runs in that prefix first, then delete.

**How it is measured:** `proc_pid_rusage`, one call per held program per minute. Its times are in ticks. Ticks per second come from `hw.tbfrequency`, not from `mach_timebase_info`, which answers 1/1 under Rosetta while the kernel still counts at 24 MHz (measured by the Engineer). Native on Apple silicon both give 24 MHz. On an Intel Mac the kernel counts in nanoseconds and `hw.tbfrequency` is 1 000 000 000 (from knowledge of the kernel, not run). If it cannot be read, no time is known and nothing is let go.

**The page unlocks Play** when `game-exited` comes. The shell sends it whenever `App::watch` returns, whatever the end was (`watch` in `src-tauri/src/commands/launch.rs`), so nothing is added there and the core half of I10 is enough.

**The BA has corrected REQ-QEXIT-25 and closed Q-10 and Q-11.** Two of its lines say "no test in the design": sleep is now H21 and I9, the log line and the unlocked Play are I10.

| # | Tests of run 3 (fake clock, fake processor times) |
|---|---|
| I1 | A quiet program first seen when the launcher ends: let go at 11 min, not a moment earlier; nothing signalled, `-k` not run |
| I2 | A game busy for one minute, then paused for 3 hours: not let go |
| I3 | A game played for an hour ends, a quiet program stays: let go 10 min later; play time to the end of the game |
| I4 | Work in the first minute only: still let go. More than 60 s of processor time at the first look, or 6 s and 1 % of the time since Play: never. 2 s used in a launcher of 90 s: let go |
| I5 | A new program, or an unreadable time, starts the count again. Another prefix's new processes, one every minute, do not |
| I6 | The process Play started still runs: never |
| I7 | `App::watch` with a process that answers `Err` at 2 s of `ran_for`: no card, play time 2 s, one end |
| I9 | Quiet for 9 min, the Mac sleeps for an hour (the clock stands still, the wall clock jumps), quiet for 59 s more: not let go; one second later it is. The hour is not in the play time |
| I10 | **After letting go.** At `Runner`: `native.log` ends with the line `the session ended: 1 quiet programs were left alone`, with no path in it, and nothing after it. At `App`, with the process of I7: another game can be started at once (not "is already open"), `stop_game` answers that none is open, and the log has no line that the game closed |
| I11 | A program at 0.1 % of a core whose window is on screen at one minute only: never let go. With a hidden, transparent or 100 x 100 window: let go at 11 min. An unreadable list: not let go |
| I8 | A real child that works for 2 s is measured as 2 s, within 20 % (the Mach units) |

## 10. Risks and what is not verified

| # | Risk | Guard |
|---|---|---|
| R1 | A real game maps so many files that the walk is cut at every look for 5 s | it is in doubt and holds the session (section 2); H11. Only past 65 536 calls, or when its regions cannot be read, is it taken for not ours and stopped, as today |
| R2 | An unknown program keeps "Playing" on | Stop; choice 1 |
| R3 | A game started more than 5 s after its launcher ended (a script that waits) is still stopped | as today; a line in the log |
| R4 | The move breaks Steam | a move only, H16; Steam's rules stay as they are; done when no other item writes there |
| R5 | A desktop start with a crash reporter left on the desktop: `explorer` stays, so "Playing" stays | as today; Stop |
| R6 | A desktop start with DXMT whose program cannot start: `explorer` stays for ever (seen) and "Playing" with it | as today; Stop; a row of its own |
| R7 | The Wine server dies during a game: on Staging the game freezes and "Playing" stays | Stop ends it by PID, although `-k` reaches nothing (H3, H20) |
| R8 | The limits of choice 1 (1 %, first minute, 60 s, 10 min) are chosen, not measured. A quiet leftover that works now and then stays until Stop | it errs on the side of the game. What is still let go: a played program under 1 % in every minute whose window was on screen at none of the looks, about eleven. It runs on unharmed; its play time stops, and Stop reaches it only after the next Play |
| R9 | Closed in run 2b: `Tie` is given ages from when a process was first seen, on the session's clock | H21 |

**Way back:** revert the commits of runs 2a to 3. The move of run 1b can stay.

**Seen since the first version** (Domain expert, 644ae78, on Staging 11.21 and Sikarugir 10.0, with Wine's own programs as launcher and game): the tie, the names, that a game is visible and tied before its launcher is gone (RULE-WINE-84), and the list of services.

**Not verified**
- No real game, launcher or window. A read of `ps` and the mapped files of one real game is still useful, for the time of the walk (R1). It no longer blocks the merge.
- The times of section 7 and the limits of section 9.
- A Mac that really sleeps during a session; the clock was only read in the library.

## 11. Runs

Four runs of 45 minutes were too few: H1 needs stand-ins that map a file, which does not fit beside the move, and the old run 2b held fifteen tests. Now six, one after the other, in one worktree.

| Run | Minutes | Files | Content and tests | Needs |
|---|---|---|---|---|
| 1a | 25 | `launcher.rs` (tests only) | the stand-ins (launcher, game that maps its file, `wineserver`); **H1 committed failing** | DATA-SAFE-SAVES-1 merged |
| 1b | 45 | `wine_procs/{mod,matching,tie_macos,real,prefix}.rs` new; `adapters/mod.rs` (one line); `steam/{mod,real,leftover,probe,play,window,client,tests}.rs` as in section 3 | the move, no change of behaviour; `ProcInfo.wine`; H16 | STEAM-1 slice 4 merged |
| 2a | 40 | `wine_procs/{matching,real}.rs`, `wine_procs/class.rs` new | the rule for games: candidates, arguments read again, classes. H12, H13, H19, the table half of H18; H16 again | 1b |
| 2b | 45 | `adapters/handoff.rs` new; `adapters/mod.rs` (one line); `wine_procs/{class,prefix,tests}.rs` and the three calls in `steam/leftover.rs` (bare services, the rule for `tied_now`) | the state machine, with fakes only. H5 to H11, H17 (fake half), H18, H20 (the end of the session), H21, H22 | 2a |
| 2c | 55 | first `handoff.rs` and its tests (doubt holds, looks every 250 ms; H11), 10 min, a commit of its own; then `launcher.rs`; `crates/core/tests/service.rs`; `CHANGELOG.md` | `Runner` follows and ends the prefix. H1 turns green; H2, H3, H4 (status 0 and not 0), H14, H15, H17 (real half), H20 (all five gone) | 1a, 2b |
| 3 | 45 | `handoff.rs`, `wine_procs/{tie_macos,mod,real}.rs`, `launcher.rs`, `crates/core/tests/service.rs`; handoff report | option B. I1 to I10 | 2c |
| 3b | 30 | `handoff/quiet.rs`, `handoff.rs`, `wine_procs/{mod,real}.rs`, `steam/window_macos.rs` moved to where both can use it | the window, the 6 s, the new process of another prefix. I4, I5, I11; H16 again | 3 |
| T | 45 | | library crate, its dependents, core; H16 | 3 |

- **Engineer: 285 minutes, under five hours.** Without runs 3 and 3b (option A): 210.
- **Stop points:** after 1b, 2a, 2b and 2c `main` can take the work (order of the plan: 1b, 2a, 2b, 1a, 2c, 3). After 1a it cannot, because H1 is red.
- Times are estimates and include one build of the library crate and its tests per run; none was measured.

**Beside other items** (at most two Rust builds at a time on this Mac)

| Run | May run beside | Not beside |
|---|---|---|
| 1a | everything but the next column | DATA-SAFE-SAVES-1 (`launcher.rs`) |
| 1b | DATA-SAFE-SAVES-1, REN-04, PLAY-LOCK-01, RAISE-WRONG-WINE-1, SEC-AUDIT-1.3 step 2, SCAN-UNREADABLE-1 | anything in `adapters/steam/` |
| 2a, 2b | the same, and work in `adapters/steam/` outside the look | nothing known |
| 2c, 3 | REN-04, RAISE-WRONG-WINE-1, SCAN-UNREADABLE-1. PLAY-LOCK-01 too, but both add tests to `crates/core/tests/service.rs`: whoever merges second joins them | anything else in `launcher.rs` |

- **1b can start first,** as soon as slice 4 is merged, even if DATA-SAFE-SAVES-1 is not. 1a then follows it.
- REN-04 does not touch `launcher.rs` (its design, and its branch today), so it does not have to wait for this item. Both add a line to `adapters/mod.rs`.
