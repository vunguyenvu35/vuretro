---
id: TD-DEF-034
status: ready
date: 2026-12-28
author-role: ta
sources: >
  code on 1acfbd9: crates/library/src/adapters/steam/{client,probe,matching,play,setup,mod,real,tie_macos,engine_copy,command,tests}.rs,
  crates/core/src/{steam,steam_play,ports}.rs, crates/core/src/service/steam.rs, src-tauri/src/main.rs 255-292;
  Wine 10.0 upstream source of the r3.1 spike (server/{process,request,signal,thread}.c, dlls/ntdll/unix/{server,thread}.c), read only;
  docs/05-quality/reports/tester/2026-12-23-test-steam-tray-1-r1.md 119-122;
  docs/01-business-analysis/reports/domain-expert/2026-12-23-{winemac-trial,steam-helper-dock-icon,steam-handoff-app-prefix}.md;
  facts of 2026-12-28 relayed by the main session (ps, lsof, steam.log). No process was started or signalled
revised: 2026-12-28, after the BA's spec section 15 (Q-22, Q-23, Q-24, the notice text) and the user's first start on r3.1 (steam.log figures relayed by the main session)
links: DEF-034; STEAM-TRAY-1; STEAM-DOCK-2; ADR-008; ADR-011; ADR-012; CD-038; SPEC-STEAM-ENGINE-PATCH; docs/04-wbs/context/DEF-034.md
---
Role: ta

# Tech design: a leftover Wine process no longer keeps Steam on the stock engine (DEF-034)

## 1. Cause

**Proven from the code**
1. `engine_for` (`client.rs:61`) asks `probe().any`. One tied process of any kind sets it (`probe.rs:93`), so a dead session's `winedevice.exe` counts like a running Steam. The app then only looks for a copy and never makes one, at every start, for as long as the process lives.
2. The quit path cannot end such a process. `shut_down` (`client.rs:174`) runs `steam.exe -shutdown`, `wineserver -k` and `wineserver -w`. With no wineserver, the last two reach nothing. It then sees that processes are left, writes "processes of Steam's Windows are still listed" and quits.
3. The tests could not show it: the fake's `server -k` empties the whole process list (`tests.rs`, `"server -k" => w.procs.clear()`).
4. The only sign is `(no-copy)` in `steam.log`.

**Supported by evidence, not proven**
- vuretro's own session started PID 5821. At 20:21 on 23 December the Tester saw the packaged trial app running, with a `wineserver` from the r2 copy and `steam.exe -silent`. The process started at 20:21:38, from that copy, in that prefix. The trial scripts used another prefix and another copy (`wine-spike/engine-copy`).
- Its server was gone by 20:37 (Domain expert, `ps`). Four older orphans of the app's prefix were listed that same day, so it recurs.

**Not known: what ended the wineserver first.** In upstream Wine 10.0, both `wineserver -k` and a normal end send SIGKILL to a process that lingers, after about 0.5 s and before the server leaves (`process.c`, `process_sigkill`). A server that gets SIGTERM, gets SIGKILL or crashes leaves its processes behind. So the code allows a crash or outside kill of the server, or a difference in Sikarugir's build (its source was not read). It does not show that a normal quit did it. Why SIGTERM has no effect is not known either: upstream sets no handler for it.

The design therefore does not depend on who left the process.

## 2. Design in short

- **Fix 1, the rule.** The copy is made unless the prefix is *live*: its wineserver runs or may run, or `steam.exe` or the app's own child is there. Nothing else makes it live. This alone cures the defect, even when a leftover cannot be ended.
- **Fix 2, hygiene.** Orphans are ended before a cold start, and at quit.
- **Fix 3, the notice.** The user is told when Steam still runs on the stock engine (separate slice, section 6).

## 3. What counts as a leftover

New file `adapters/steam/leftover.rs`, pure over `SteamSys`. `prefix_look()` returns `{ server: Yes | No | Unknown, steam, programs, services: Vec<ProcInfo>, complete }`. `complete` is false when a walk was cut short.

**Ours for certain** (all of them, else the process is not touched):
- it belongs to this user, and its first argument is a Windows path (`is_candidate`);
- it holds *this prefix's* server directory, `server-<dev>-<ino>`, open or mapped (ADR-011 T1). The name comes from the prefix folder's own device and inode, so another prefix never matches, whatever the program is called or engine it uses. The working folder and engine path are not used as proof;
- this is proven **now**: a fresh `Tie` with no kept verdicts and "other" processes walked. The walk budget is 500 ms in all, not the probe's 6 ms. A walk that is cut short proves nothing.

**Server state.** `Yes`: a `wineserver` holds that directory. `Unknown`: some `wineserver` of this user has unreadable descriptors, or the prefix cannot be read. A prefix that is not there yet is `No`; one that is there but cannot be read is `Unknown`. `Unknown` is treated as `Yes`. (Today's `server_seen` reads this case as "no server", which is safe for a probe but not for a kill.)

**Services**: `winedevice`, `services`, `plugplay`, `svchost`, `rpcss`, `explorer`, `conhost` (`.exe`), directly in `C:\windows`, `system32` or `syswow64` only. Anything else that is tied, Steam's web helper included, is a *program*.

| Found | Live? | Cold start | Quit (after `-k`, `-w`) |
|---|---|---|---|
| Service, server `No`, at least 5 s old (**orphan**) | no | SIGKILL, then `ensure` | SIGKILL |
| Service, server `No`, under 5 s old | no | never signalled; `ensure` | SIGKILL |
| Game, web helper or other program, server `No` (dead, for example `reg.exe`) | no | never signalled; `ensure` | SIGKILL |
| Service, server `Yes` or `Unknown` | yes | wait (section 4), never signalled | SIGKILL |
| `steam.exe` or the app's own child, any server state | yes | as today: `look` | SIGKILL if still there |
| Game, web helper or other program, server `Yes` or `Unknown` | yes | never signalled; `look`, no wait | SIGKILL if still there |
| A leftover wineserver alone | yes | wait; it ends by itself | `-k`, `-w` as today |
| Not tied, other user, unreadable | not ours | never signalled | never signalled |

Why an orphan is safe to end: a Wine process cannot work without its server (each server call ends the thread, `ntdll/unix/server.c`), and a new server does not take it back. The registry is saved by the server, not by this process.

**Why the copy may be made beside a dead program or a young service** (Q-22, Q-23). With server `No`, nothing in the prefix can still work, so no running Steam is switched. Making the copy only adds a folder. It is safe even if `No` were wrong, on one condition: **`ensure` prunes other copies only when the look was complete and nothing is tied any more**. A live process we misjudged would otherwise lose files it has yet to load. New argument: `steam_engine_ensure(stock, prune)`. The next cold start with nothing left prunes. Two things are deleted all the same, because no process can lose by it: unfinished `.work-*` folders (nothing ever ran from one), and a damaged copy of the current build, which is made again in the same place with the same files. A program is not signalled, because a wrong guess there could cost a saved game; a service has nothing to lose. The 5 s age limits the signal only, never the copy.

## 4. When and how

**Cold start** (`start_with` for Open Steam and Uninstall; `play` when Steam does not run; once at the start of `setup`). New `prepare_engine()`, all under `engine_lock`:
1. `prefix_look()`. If `steam.exe` or the child is there: `look`, as today.
2. Server `Yes`/`Unknown`: if `look` gives the patched copy, use it. If a program is there, `look`, with no wait. With services only, and only when `look` says `no-copy`, wait for the server to leave, at most 6 s, looking every 250 ms and at Play's `stop`. An idle server ends by itself after about 5.5 s in upstream Wine (3 s idle, 2 s after it asks the services to end, 0.5 s to end them). Still there: `look`.
3. Server `No`: end the orphans (services at least 5 s old), then `ensure`, **whatever is still there**: an orphan that would not die, a younger service or a dead program.

`engine_for` stays for `signed_in`, `shut_down` and setup steps, with the new rule (`ensure` only when not live). It never waits or signals.

**Ending one process.** New `SteamSys::signal_if(pid, start_time, kill) -> bool`: `tie_macos::alive(pid, start_time)`, then `libc::kill` at once. Just before it, the caller repeats the tie for that PID and the server check.
- SIGKILL directly. SIGTERM was ignored every time it was tried here (six processes), and an orphan has nothing to save.
- Then `alive` every 50 ms, at most 0.5 s for all of them together (2 s at quit). A longer wait gains nothing, since the copy does not depend on it. One attempt per start, no loop.
- One `steam.log` line: `ended N leftover processes of Steam's Windows`, or `N leftover processes could not be ended`. No path and no command line.

**PID reuse.** PID and start time (seconds) are checked right before the signal. What remains is a reuse within microseconds: accepted.

**One start at a time** (ruling of 2026-12-28). A second press while nothing shows is normal behaviour and must be harmless. It is not today: `engine_lock` covers only the choice of the engine, so until `steam.exe` is there a second press rotates the log, writes the values and spawns again. The log of 2026-12-28 shows two such starts 8 s apart, and the user confirmed the second press ("Có bấm lại"). This design can add 7 s to that gap and ends processes in it, so the rule belongs here:
- One lock, `starting`, is held from before `prepare_engine()` until the spawned `steam.exe` is followed (`follow_child`), or the start failed. Open Steam, Uninstall in Steam and Play take it; Play lets go of it at once when Steam already runs. Setup already refuses Open Steam by its claim.
- Whoever waited for it looks again. If Steam is there now (the app's child counts), it is not a cold start: no clearing, no values, no log rotation. A waiting Open Steam whose first start was also Open Steam is then done, with nothing sent. Any other request is handed to the running Steam as today (Open Steam after Play's silent start, Uninstall, `-applaunch`).
- If the first start failed, the one that waited makes its own attempt.
- Play's `stop` ends its wait for the lock.
- A cold start by Uninstall in Steam is followed as the app's child too (`start` detaches it today), else the next press does not see that Steam is starting.
- A start under way when vuretro quits or Steam is removed gives up: section 5.

**Other races.** A Steam started elsewhere always has its server before its first service, so a service with no server is never a start in progress. The 5 s age is a second guard for the signal.

**At vuretro start: nothing.** The app may be adopting a live Steam (ADR-008), and the next cold start clears orphans anyway.

**Time added to Open Steam**

| Case | Budget | Measured by |
|---|---|---|
| No Wine process on the Mac | at most 20 ms | log line, real Mac |
| Other Wine programs running | at most 500 ms (walk cap) | same |
| Orphans, whether they die or not | at most 1 s, the look included | same; fake clock |
| Idle live server and no copy yet | at most 6 s, in practice only on the first start after an update | fake clock |
| **All of these together** | **at most 7 s, one shared deadline**, so at most 10 s with the copy | fake clock |

The copy's budget is 3 s, once per build; it took 1.065 s on the user's Mac on 2026-12-28.

**What shows meanwhile** (Q-24, read from the code)
- **Play:** the wait card needs a line, and the first line is sent after the engine is chosen, so nothing shows during these waits. `play` therefore sends the existing line "Starting Steam" before `prepare_engine` when Steam does not run. The existing card then shows after 1 s, and its Stop works. No new design.
- **Open Steam:** nothing shows until `steam.exe` was started; then one toast for 4.2 s; then nothing until Steam's own window (`steam.svelte.js:119`; the menu row reads "Open Steam" throughout). The user's first start on r3.1 had no leftover: `steam.exe` came about 14 s after the copy was made and the window about a minute after the click, and the user took it for a failure. This gap is there without DEF-034, and a toast moved to the press would not cover a minute. It needs a Designer and **a backlog item of its own**. DEF-034 changes nothing here.

## 5. Quit path

Smallest change: in `shut_down`, after `ServerWait`, every process still tied to the prefix gets `signal_if(.., kill)`, then a wait of at most 2 s. This is what `wineserver -k` is meant to do, so it widens nothing (REQ-STEAM-26: no process is left).
- New limit `SHUTDOWN_LEFTOVER` = 2 s, counted in `quit_steam_wait()`. Steam's own time to close goes from 15 s to 13 s, and the total stays 35 s (ADR-008).
- A quit with only an orphan already takes this path, because `has_processes` stays `any`. Remove Steam uses it too.
- The wineserver itself is not sent SIGKILL: it saves the registry. If it is still there, the log says so.
- A crash, a force quit or Ctrl+C in `make dev` never runs this path. The cold start covers those.

**A start under way at quit or Remove Steam** (ruling of 2026-12-28, run 1). A start can now take up to 10 s before `steam.exe`, and it runs Wine commands in that time. A quit must not wait for all of it, and nothing may start after the clean-up.
- **`shut_down` only looks for the engine** (`steam_engine_look`), never `engine_for`: a quit makes and deletes no copy. It does not take `engine_lock`.
- **A counter, `closings`**, goes up at the very start of `shut_down`, before its first look. A start notes it at the press and gives up as `cancelled` once it has changed. It checks while it waits (for the lock or the server), after `prepare_engine`, before each registry write and right before the spawn. A counter and not the flag `stopping`: the flag is cleared at the end, and a start still waiting would then go on.
- **Then `shut_down` waits for `starting`, at most 5 s**, and only then takes its first look. A copy being made is not interrupted (1.065 s measured). After 5 s it goes on: the start does nothing more by then, and `wineserver -k` ends a registry write that still runs.
- What it waited is taken off Steam's own 13 s, so the total stays 35 s.
- **`has_processes` is also true while a start is under way.** Otherwise a quit in the first seconds sees no process, skips `shut_down`, and leaves a Wine command running.

**Play after a start that failed:** `prefix_seen` (`play.rs`) counts Steam, the app's child, the server and programs, not services alone. A leftover that cannot be ended would otherwise keep Play waiting for 210 s instead of 10 s.

## 6. What the user sees

Nothing when it works. When a cold start ends on the stock engine, one toast, once per Steam run, in place of "Starting Steam. Its window opens in a moment." (after Play, a toast of its own):

- Always: "Steam is running without Vuretro's fix for the Dock and menu bar."
- Then, only for `leftover`, after Open Steam: "To bring the fix back, quit and reopen Vuretro, then open Steam."
- Then, only for `leftover`, after Play: "To bring the fix back, finish your game, then quit and reopen Vuretro." Quitting stops the game, so the notice must not ask for it at once.

`leftover` means that no copy could be made because the prefix was live. The page knows which action was used and picks the sentence. For other reasons (the disk cannot clone, no patched build) only the first shows. The override `VURETRO_STEAM_ENGINE=stock` shows nothing. The texts are the BA's (REQ-STEAMPATCH-38).

Contract: `SteamStatus` gets `stockEngine: "none" | "leftover" | "other"`, in memory only, set at a cold start and back to `none` when Steam stops. It travels with `steam_status` and `steam-state`, so Open Steam and Play share it. Additive: an older page ignores it. No stored format changes.

## 7. The old copy (r2) and disk use

- The copies have different folders (`sikarugir-10.0-<sha12>`), so r3.1 is made beside r2.
- `ensure` prunes r2 in the same call only when nothing is tied any more (section 3). Otherwise r2 stays until a later cold start.
- Disk: about 10 MB more while both exist (the copies are clones).

## 8. Risks

| # | Risk | Cost | Guard |
|---|---|---|---|
| R1 | A live Steam or game is taken for an orphan | unsaved game progress | only services are signalled, only with server `No`; `Unknown` counts as live |
| R2 | Another prefix's process is hit | that game stops | the server directory tie, repeated just before the signal |
| R3 | The copy is made under a live server we did not see | none expected: a folder is added, and both engines are the same Wine build | no pruning while anything is tied or a walk was cut |
| R4 | A dead `steam.exe` with no server | as today: the app takes it for a running Steam, so no copy is made until quit | not signalled; not seen so far. The one leftover that criterion 2 does not cover |
| R5 | macOS changes what `proc_pidinfo` gives | orphans are not recognised | nothing is ended; Fix 1 still makes the copy |
| R6 | A dead process of the very game that is played | Play may follow it as the game, as today | not changed here; not seen |

**Way back:** revert the commit. There is no stored data. `VURETRO_STEAM_ENGINE=stock` still works.

## 9. Tests

Change the fake first: `server -k` ends only processes marked as reached by the server; orphans carry a flag "ignores SIGTERM" and, for one test, "ignores SIGKILL".

| # | Check | How |
|---|---|---|
| T1 | Orphan `winedevice.exe`, no server, copy missing: Open Steam ends it and starts on the patched copy. **Fails before the fix** | fake |
| T2 | Same for Play, and for Uninstall in Steam | fake |
| T3 | The orphan survives SIGKILL: Steam still starts on the copy, within 1 s; r2 is not pruned | fake clock |
| T4 | Never signalled: another prefix's `winedevice.exe`, an unreadable one, one under 5 s old, a cut walk, a dead game, a dead `reg.exe`. With no server and no Steam, each still gets the patched copy; r2 is not pruned while one of ours is left or the walk was cut | fake |
| T5 | Server `Yes` or `Unknown`: no signal; waits at most 6 s, or not at all with a program or a ready copy; then `look`; Play's Stop ends the wait; the shared 7 s holds | fake clock |
| T6 | PID reused with another start time: no signal | fake |
| T7 | Quit: a survivor of `-k` that ignores SIGTERM is gone afterwards; the waits still add up to at most 35 s | fake; `limits` test |
| T8 | Quit and cold start leave every other process of the list alone | fake |
| T9 | Steam running: Open Steam sends no signal and makes no copy (REQ-STEAMPATCH-11) | fake |
| T10 | Two real processes started by the test (its own binary, `arg0` = `C:\windows\system32\winedevice.exe`, SIGTERM ignored), each holding a file in its own temporary `server-<dev>-<ino>`: only the one of our temporary prefix ends | real, no Wine, macOS |
| T12 | Two Open Steam at once, the first held in its first registry write: one engine line, three writes, one spawn, one log rotation; both answer Ok. **Fails before the fix** | fake, two threads |
| T13 | Open Steam during Play's cold start: one cold start, then one hand-off. The first start fails: the second tries itself. Play's Stop ends its wait for the lock | fake, two threads |
| T14 | Quit and Remove Steam during a cold start, once in each step (waiting for the lock, for the server, in the copy, in a registry write): no Wine command and no `steam.exe` is started afterwards; `shut_down` goes on after at most 5 s; the waits still add up to 35 s; a quit with only a leftover makes and deletes no copy | fake, two threads |
| T15 | An unkillable leftover and a Steam that ends at once: Play fails after 10 s, not 210 s | fake clock |
| T11 | The notice: `stockEngine` per reason, once per run, nothing for the override | core and UI unit tests |

**Only with a real Steam (the user, one round):** quit with Steam open, then no `winedevice.exe` whose folder is Steam's; `steam.log` says `the patched copy` on the next start. A real orphan cannot be made on demand without killing a wineserver, so its end on a real one stays unverified until it recurs.

## 10. ADR, spec and decisions

- **Slice A (Fix 1, Fix 2): no ADR.** ADR-008 (nothing left after quit), ADR-011 (the tie, signals by PID) and ADR-012 stand. This replaces "only when no process of the Steam prefix runs" in STEAM-TRAY-1 sections 3.2 and 5.1 by "only when the prefix is not live".
- **Slice B (Fix 3): a short ADR-013**, because the page's contract gets a field. The TA writes it once the user has chosen.
- **Spec (BA):** REQ-STEAMPATCH-11 (a leftover is not a running Steam), REQ-STEAMPATCH-10 and AC-05 (they say "no message to the person"; changed by the choice below), REQ-STEAM-26 (also a process that ignores a normal request), and new lines for sections 3, 4 and 6.

**For the user: when is the notice shown?**

| Option | For | Against |
|---|---|---|
| A. Only when something still running prevented the copy | smallest change to the spec | other causes stay silent, with the same symptoms |
| **B. Every time Steam runs without the fix, except the support override (recommended)** | the user always knows; a trial round is not wasted again | a Mac that can never make the copy shows it at each Steam start |
| C. Never, log only | no screen work, no ADR | misses criterion 3 of DEF-034 |

Decided by the TA: SIGKILL without SIGTERM; no signal while a server lives; nothing at vuretro start; the copy is made whenever no server and no Steam is there (Q-22, Q-23); one shared limit of 7 s (Q-24); one start of Steam at a time (criterion 2 of DEF-035 moves here).

**Not part of DEF-034, each for a row of its own:** the missing sign while Steam starts (section 4), and a Mac Driver value that is not written within `APPDEFAULT_WRITE` (5 s; seen once on 2026-12-28, on the first start of the new copy). That one (DEF-035) needs another fix, and it leaves a prefix without the values with the wrong Dock state for one start. The second press does not explain its timeout: the line is stamped 4 s after the second start was logged, and a write is given 5 s, so the write began before the second start and belongs to the first.

## 11. Not verified

- What ended the wineserver on 23 December, and whether a normal quit can leave an orphan.
- That Sikarugir's build behaves like upstream Wine 10.0 in the parts cited.
- The time budgets of this design: none was measured. Only the making of the copy was (1.065 s, one Mac, relayed). I ran nothing.
