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

- **Fix 1, the rule.** The copy is made unless the prefix is *live*. An orphan does not make it live. This alone cures the defect, even when the orphan cannot be ended.
- **Fix 2, hygiene.** Orphans are ended before a cold start, and at quit.
- **Fix 3, the notice.** The user is told when Steam still runs on the stock engine (separate slice, section 6).

## 3. What counts as a leftover

New file `adapters/steam/leftover.rs`, pure over `SteamSys`. `prefix_look()` returns `{ server: Yes | No | Unknown, steam, helper, programs, services: Vec<ProcInfo> }`.

**Ours for certain** (all of them, else the process is not touched):
- it belongs to this user, and its first argument is a Windows path (`is_candidate`);
- it holds *this prefix's* server directory, `server-<dev>-<ino>`, open or mapped (ADR-011 T1). The name comes from the prefix folder's own device and inode, so another prefix never matches, whatever the program is called or engine it uses. The working folder and engine path are not used as proof;
- this is proven **now**: a fresh `Tie` with no kept verdicts and "other" processes walked. The walk budget is 500 ms in all, not the probe's 6 ms. A walk that is cut short proves nothing.

**Server state.** `Yes`: a `wineserver` holds that directory. `Unknown`: some `wineserver` of this user has unreadable descriptors, or the prefix cannot be read. `Unknown` is treated as `Yes`. (Today's `server_seen` reads this case as "no server", which is safe for a probe but not for a kill.)

**Services**: `winedevice`, `services`, `plugplay`, `svchost`, `rpcss`, `explorer`, `conhost` (`.exe`), under `C:\windows\` only. Anything else that is tied is a *program*.

| Found | Live? | Cold start | Quit (after `-k`, `-w`) |
|---|---|---|---|
| Service, server `No`, at least 5 s old (**orphan**) | no | SIGKILL, then `ensure` | SIGKILL |
| Service, server `Yes` or `Unknown` | yes | wait (section 4), never signalled | SIGKILL |
| `steam.exe`, web helper, the app's own child | yes | as today: `look` | SIGKILL if still there |
| A game or other program, with or without a server | yes | never signalled: `look` | SIGKILL if still there |
| A leftover wineserver alone | yes | wait; it ends by itself | `-k`, `-w` as today |
| Not tied, other user, unreadable | not ours | never signalled | never signalled |

Why an orphan is safe to end: a Wine process cannot work without its server (each server call ends the thread, `ntdll/unix/server.c`), and a new server does not take it back. The registry is saved by the server, not by this process.

## 4. When and how

**Cold start** (`start_with` for Open Steam and Uninstall; `play` when Steam does not run; once at the start of `setup`). New `prepare_engine()`, all under `engine_lock`:
1. `prefix_look()`. If Steam, the helper, the child or a program is there: `look`, as today.
2. Server `Yes`/`Unknown` with services only: if `look` gives the patched copy, use it. Otherwise wait for the server to leave, at most 8 s, looking every 250 ms. Wine ends an idle server by itself after a few seconds. Still there: `look`.
3. Server `No`: end the orphans, then `ensure`, **also when an orphan would not die**.

`engine_for` stays for `signed_in`, `shut_down` and setup steps, with the new rule (`ensure` only when not live). It never waits or signals.

**Ending one process.** New `SteamSys::signal_if(pid, start_time, kill) -> bool`: `tie_macos::alive(pid, start_time)`, then `libc::kill` at once. Just before it, the caller repeats the tie for that PID and the server check.
- SIGKILL directly. SIGTERM was ignored every time it was tried here (six processes), and an orphan has nothing to save.
- Then `alive` every 50 ms, at most 2 s for all of them together. One attempt per start, no loop.
- One `steam.log` line: `ended N leftover processes of Steam's Windows`, or `N leftover processes could not be ended`. No path and no command line.

**PID reuse.** PID and start time (seconds) are checked right before the signal. What remains is a reuse within microseconds: accepted.

**Races.** `engine_lock` covers two starts inside the app. A Steam started elsewhere always has its server before its first service, so a service with no server is never a start in progress. The 5 s age is a second guard.

**At vuretro start: nothing.** The app may be adopting a live Steam (ADR-008), and the next cold start clears orphans anyway.

**Time added to Open Steam**

| Case | Budget | Measured by |
|---|---|---|
| No Wine process on the Mac | at most 20 ms | log line, real Mac |
| Other Wine programs running | at most 500 ms (walk cap) | same |
| Orphans that die | at most 1 s | same |
| An orphan that will not die | at most 2.5 s | fake clock |
| Idle live server and no copy yet | at most 8 s, in practice only on the first start after an update | fake clock |

## 5. Quit path

Smallest change: in `shut_down`, after `ServerWait`, every process still tied to the prefix gets `signal_if(.., kill)`, then a wait of at most 2 s. This is what `wineserver -k` is meant to do, so it widens nothing (REQ-STEAM-26: no process is left).
- New limit `SHUTDOWN_LEFTOVER` = 2 s, counted in `quit_steam_wait()`. Steam's own time to close goes from 15 s to 13 s, and the total stays 35 s (ADR-008).
- A quit with only an orphan already takes this path, because `has_processes` stays `any`. Remove Steam uses it too.
- The wineserver itself is not sent SIGKILL: it saves the registry. If it is still there, the log says so.
- A crash, a force quit or Ctrl+C in `make dev` never runs this path. The cold start covers those.

## 6. What the user sees

Nothing when it works. When a cold start ends on the stock engine, one toast, once per Steam run, in place of "Starting Steam. Its window opens in a moment." (after Play, a toast of its own):

> Steam is running without Vuretro's Dock and menu bar fix. To get it back, quit Vuretro, then open Steam again.

The second sentence shows only for `no-copy` (something still ran), where quitting does help. For other reasons (the disk cannot clone, no patched build) only the first shows. The override `VURETRO_STEAM_ENGINE=stock` shows nothing. Final words: Designer and BA.

Contract: `SteamStatus` gets `stockEngine: "none" | "leftover" | "other"`, in memory only, set at a cold start and back to `none` when Steam stops. It travels with `steam_status` and `steam-state`, so Open Steam and Play share it. Additive: an older page ignores it. No stored format changes.

## 7. The old copy (r2) and disk use

- The copies have different folders (`sikarugir-10.0-<sha12>`), so r3.1 is made beside r2.
- `ensure` prunes r2 in the same call, unchanged. Orphans are ended first. If one survives, deleting its files is still safe on macOS: a mapped file stays until its last user ends.
- Disk: about 10 MB more while both exist (the copies are clones), freed when the orphan ends or the Mac restarts.

## 8. Risks

| # | Risk | Cost | Guard |
|---|---|---|---|
| R1 | A live Steam or game is taken for an orphan | unsaved game progress | only services are signalled, only with server `No`; `Unknown` counts as live |
| R2 | Another prefix's process is hit | that game stops | the server directory tie, repeated just before the signal |
| R3 | The copy is made or pruned under a live server we did not see | Steam may miss files of the old copy | same live check; Steam, helper, child and programs are each enough |
| R4 | An orphan `steam.exe` with no server | Open Steam hands off to a dead client, as today | not signalled; not seen so far; log it separately if it is |
| R5 | macOS changes what `proc_pidinfo` gives | orphans are not recognised | nothing is ended; Fix 1 still makes the copy |

**Way back:** revert the commit. There is no stored data. `VURETRO_STEAM_ENGINE=stock` still works.

## 9. Tests

Change the fake first: `server -k` ends only processes marked as reached by the server; orphans carry a flag "ignores SIGTERM" and, for one test, "ignores SIGKILL".

| # | Check | How |
|---|---|---|
| T1 | Orphan `winedevice.exe`, no server, copy missing: Open Steam ends it and starts on the patched copy. **Fails before the fix** | fake |
| T2 | Same for Play, and for Uninstall in Steam | fake |
| T3 | The orphan survives SIGKILL: Steam still starts on the copy, within 2.5 s | fake clock |
| T4 | Never signalled: another prefix's `winedevice.exe`, an unreadable one, one under 5 s old, a cut walk, a game, `reg.exe` | fake |
| T5 | Server `Yes` or `Unknown`: no signal; waits at most 8 s; then `look` | fake clock |
| T6 | PID reused with another start time: no signal | fake |
| T7 | Quit: a survivor of `-k` that ignores SIGTERM is gone afterwards; the waits still add up to at most 35 s | fake; `limits` test |
| T8 | Quit and cold start leave every other process of the list alone | fake |
| T9 | Steam running: Open Steam sends no signal and makes no copy (REQ-STEAMPATCH-11) | fake |
| T10 | Two real processes started by the test (its own binary, `arg0` = `C:\windows\system32\winedevice.exe`, SIGTERM ignored), each holding a file in its own temporary `server-<dev>-<ino>`: only the one of our temporary prefix ends | real, no Wine, macOS |
| T11 | The notice: `stockEngine` per reason, once per run, nothing for the override | core and UI unit tests |

**Only with a real Steam (the user, one round):** quit with Steam open, then no `winedevice.exe` whose folder is Steam's; `steam.log` says `the patched copy` on the next start. A real orphan cannot be made on demand without killing a wineserver, so its end on a real one stays unverified until it recurs.

## 10. ADR, spec and decisions

- **Slice A (Fix 1, Fix 2): no ADR.** ADR-008 (nothing left after quit), ADR-011 (the tie, signals by PID) and ADR-012 stand. This replaces "only when no process of the Steam prefix runs" in STEAM-TRAY-1 sections 3.2 and 5.1 by "only when the prefix is not live".
- **Slice B (Fix 3): a short ADR-013**, because the page's contract gets a field. The TA writes it once the user has chosen.
- **Spec (BA):** REQ-STEAMPATCH-11 (an orphan is not a running Steam), REQ-STEAMPATCH-10 and AC-05 (they say "no message to the person"; changed by the choice below), REQ-STEAM-26 (also a process that ignores a normal request), and new lines for sections 3, 4 and 6.

**For the user: when is the notice shown?**

| Option | For | Against |
|---|---|---|
| A. Only when something still running prevented the copy | smallest change to the spec | other causes stay silent, with the same symptoms |
| **B. Every time Steam runs without the fix, except the support override (recommended)** | the user always knows; a trial round is not wasted again | a Mac that can never make the copy shows it at each Steam start |
| C. Never, log only | no screen work, no ADR | misses criterion 3 of DEF-034 |

Decided by the TA: SIGKILL without SIGTERM; no signal while a server lives; nothing at vuretro start; the limits above.

## 11. Not verified

- What ended the wineserver on 23 December, and whether a normal quit can leave an orphan.
- That Sikarugir's build behaves like upstream Wine 10.0 in the parts cited.
- All time budgets: none was measured. Nothing was run.
