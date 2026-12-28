Role: domain-expert

---
id: DE-WINE-PROCESS-LOOK-2026-12-28
status: final
date: 2026-12-28
author-role: domain-expert
sources: >
  runs on this Mac (Apple M5 Pro, Darwin 27.2.0), 2026-12-28 18:16 to 18:33, in two new prefixes of the team;
  source of Wine 10.0 (the copy of the winemac spike): dlls/ntdll/unix/{env,loader,process,server,thread}.c, server/{process,request,signal}.c,
  dlls/winebus.sys/bus_sdl.c, programs/explorer/desktop.c;
  docs/03-design/PC-HANDOFF-1/tech-design.md at 28cc905; branch defect/DEF-034 at f49881c: spec/steam-engine-patch.md section 15,
  crates/library/src/adapters/steam/{matching,tie_macos,leftover}.rs
links: PC-HANDOFF-1; DEF-034 (Q-20, RULE-STP-07); ADR-011; RULE-WINE-09, RULE-WINE-67
---

# How Wine's processes look on Staging 11.21 and Sikarugir 10.0, and what stays when the wineserver ends

Marks: **seen** = seen in these runs; **read** = Wine 10.0 source only (the source of 11.21 was not read); **inferred** = the best explanation of what was seen.

## 1. Answers

1. **Staging ties to its prefix like Sikarugir, by mapped files only.** Its name is not always a Windows path: a program started by a bare name shows `game.exe`, on both engines. The look of DEF-034 and PC-HANDOFF-1 skips such a process, so that game would still be stopped. The design must change (section 4).
2. **Q-20: RULE-STP-07 holds in what matters, but its wording is too strong.** A process without its server has nothing left to save and does not come back. It can keep running for hours, though. After SIGTERM to a whole Sikarugir session, exactly one process stayed: the `winedevice.exe` that polls game controllers. That is the picture from the user's Mac.

## 2. Setup

| | Staging 11.21 | Sikarugir 10.0 |
|---|---|---|
| Engine | unpacked from `cores/offline/downloads/` (SHA-256 `d7bcd5ab…d452`, the name it is saved under) | clone of the spike's `engine-copy` (patched `winemac.so`, not loaded here) |
| Variables | none for sync | `WINEMSYNC=1`, as the app sets it |

- Nothing was downloaded. The app's data folder, Steam, games and vuretro were not touched.
- The display driver was off, so no window could open. "Launcher" is a copy of Wine's `cmd.exe`, "game" a copy of its `ping.exe`, both in `C:\Game`.
- A script read the process table, arguments, current folder, descriptors and mapped regions in a loop. The Mac was busy with other builds, so gaps between looks were up to about 1 s and all times are upper bounds.

## 3. Question 1: how the processes look

| Point | Staging 11.21 (seen) | Sikarugir 10.0 (seen) |
|---|---|---|
| Tie | `tmpmap-*` in `/private/tmp/.wine-501/server-<dev>-<ino>/`, **mapped only**; no open descriptor in any sample of a Windows process | the same; one sample of a process just starting also had a descriptor |
| `server-<dev>-<ino>` | device and inode of the prefix folder, in hex | the same |
| `wineserver` | holds the folder by descriptors; its current folder is the server folder, and for moments the prefix | the same |
| Short name (`ucomm`) | always `wine` | the same |
| Executable file | first process `bin/wine`; all others `lib/wine/x86_64-unix/wine` | `bin/wine` for all |
| First argument | normally `C:\...\name.exe`; exceptions below | the same |
| Parent | 1 for all but the process the app starts | the same |
| Start time | stays the same while the name changes | the same |
| Current folder of a program | the one its launcher had (`C:\Game`) | the same |
| Current folder of services | `C:\windows\system32` | `C:\windows` |
| `STAT` | services `Ss`, programs `S` | the same |

**The parent and the current folder prove nothing about the prefix. Only the tie does.**

First arguments that are not a Windows path:

| Seen | When |
|---|---|
| `game.exe` | the launcher starts the game by a bare name (`cmd /c "game.exe ..."`), or `wine game.exe`. Seen on both engines |
| `cmd` | the app's own desktop start, `explorer /desktop=... cmd /c <program>`. Seen on both |
| `start.exe /exec ...` | Wine's helper in the process the app started: for `explorer` and `wineboot` on Staging and Sikarugir, for a 32-bit program on Staging. It stays until that program ends |
| `<path>/wine C:\...` | a process that has only just started |

**A process that has only just started**
- For a moment it shows the loader's name and no tie. Children showed name and tie within about 0.2 s wherever the look was close enough.
- On Sikarugir a child can for a moment have no readable arguments, or show its parent's.
- The first process of a cold prefix kept the loader's name for **5.4 s** (Staging) and **13.4 s** (Sikarugir) while Wine's services started. This is longer than the 5 s limit of the design. It is the app's own child, so the design does not need its name.

**A launcher that ends**
- The game lived on in every run, with parent 1. In every sample it was visible, named and tied no later than the launcher was gone.
- Read: `CreateProcess` returns only after the new process has reported to the server, which is after it was renamed. So the launcher cannot end before the game is visible.

**The virtual desktop**
- `explorer.exe /desktop=Game,...` stayed after the launcher ended, and ended about 1 s after the game (Staging). This confirms RULE-WINE-09 there. On Sikarugir the desktop command also returned only after the game.
- A second `explorer.exe /desktop` belongs to Wine and ended about 2 s after the last program (Staging). A console program also has a `conhost.exe` until it ends.
- **If the program cannot be started, the desktop's `explorer` stays for ever.** Seen on Staging for over 2 minutes (once with quoted arguments, reason not studied) and for 14 s with a bare name; 14 s on Sikarugir. Read: `explorer` ignores the failure and goes on to its message loop. The normal start goes through `cmd`, which itself starts; the DXMT start does not, so it is exposed.

**Services.** Seen: `services`, `winedevice` (two), `plugplay`, `svchost`, `rpcss`, `explorer`, `conhost`, all from `C:\windows\system32`. The service list of the designs is complete for these runs. `wineboot.exe` and `rundll32.exe` run while a prefix starts or updates; they are "passing".

## 4. Question 2: when the wineserver ends

| How the server ended | Sikarugir 10.0 (seen) | Staging 11.21 (seen) |
|---|---|---|
| By itself, after the last program | nothing left; all gone about 3 s after it | nothing left |
| `wineserver -k` | nothing left; checked after 3 s | nothing left; one `winedevice` about 0.5 s later than the rest, all before the server |
| SIGKILL to the server only | **all five services stay**; the game ended | **all five services and the game stay**; the game was frozen |
| SIGTERM to every process of the session, server included | **only the controller `winedevice.exe` stays**; a repeat of the user's case | not run |
| SIGTERM to a leftover | `plugplay` ends; the controller `winedevice` does **not** in 4 s | all end: the game, both `winedevice`, `services`, `plugplay`, `svchost` |
| SIGKILL to a leftover | ends | not needed |

- **Why the services stay (part inferred).** Read: a normal end first asks the services to exit, then kills what is left; `-k` kills at once and uses SIGKILL after about half a second. A server that gets SIGTERM saves the registry and leaves at once, and one that gets SIGKILL just stops. Neither ends its clients. They should notice the closed connection, but on this Mac they did not. `WINEMSYNC=0` gave the same result, so msync does not look like the cause. The exact reason was not found.
- **Why SIGTERM does not end that one `winedevice.exe` (inferred, strong).** It runs the SDL library for controllers, and SDL takes SIGTERM for itself. Its stack showed the SDL loop. Staging's `winebus.so` contains the switch `SDL_NO_SIGNAL_HANDLERS`, Sikarugir's does not, and the behaviour differs in just that way.
- **Why it uses processor time.** The same loop runs without a server: on Staging about 1 % of one core (0.65 s to 1.51 s in about 75 s). 31 s over hours is the same kind of slow growth.
- **What happened on the user's Mac is not proven.** The picture fits a SIGTERM to the whole session. What sent it is not known. A normal end and `-k` left nothing in these runs.
- **A leftover beside a new session (seen, Sikarugir).** A new server and a full set of services started next to four leftovers. `wineserver -k` ended the new session and left the four. This confirms RULE-WINE-67 again. Old and new share one server folder, so **the tie alone cannot tell a leftover from a live service**.

## 5. What the designs must change

**PC-HANDOFF-1**

| # | Change | Why |
|---|---|---|
| P1 | Do not require a Windows path as first argument. Take as candidates the processes whose short name is `wine` or whose executable is a Wine loader; the tie then decides | a game started by a bare name is missed and stopped, on both engines. H13's "loader followed by a Windows path" does not cover it |
| P2 | Class of a bare name: `cmd`, `start.exe` and Wine's other own programs are passing; any other bare name is a program | `cmd` is not under `C:\windows\` in the text |
| P3 | Tests H1 to H3: the stand-in must **map** the server file and close it, at least in one test | real processes hold no descriptor; a stand-in with an open file would pass with a broken region walk |
| P4 | New tests: the game as `game.exe` (bare); no arguments readable yet | seen |
| P5 | Section 1 and R5: "`explorer` lives as long as a program is on its desktop" is confirmed on Staging | was a hypothesis |
| P6 | R1 and "Owed before the merge": the tie and the command line are now seen on Staging. The check with a real game is still useful, but no longer the only evidence | |
| P7 | Keep SIGKILL for what is left after `-k` | on Sikarugir SIGTERM is not enough; without a server, `-k` reaches nothing |

If the server dies during a game on Staging, the game freezes and "Playing" stays until Stop. Stop then works only through P1 and P7.

**DEF-034**

| # | Change | Why |
|---|---|---|
| S1 | Q-20 can be closed. Proposed text of RULE-STP-07: "A Windows process whose Wine server is gone has nothing left to save and cannot join a new server. It may go on running and using some processor time." | seen on Sikarugir; that settings are saved by the server is read |
| S2 | Keep SIGKILL at once, keep "the server is certainly not running", keep the repeated proof | all three confirmed as needed |
| S3 | Expect up to five leftovers, not one | seen after a server crash |
| S4 | For the TA: `is_candidate` has the same gap as P1. For services it does no harm, they always showed the full path. A Steam game started by a bare name could be missed | seen for the name, not for Steam |

Proposed backlog row (the PM decides): on the DXMT start, a program that cannot be started leaves an empty desktop and "Playing" until Stop.

## 6. Rules

`spec/domain-wine.md` does not exist, so the rules stand here. The last number in use was 80.

- **RULE-WINE-81** Every Windows process maps a `tmpmap-*` file of its prefix's server folder; normally no descriptor is open. *Confirmed (seen, Staging 11.21 and Sikarugir 10.0).*
- **RULE-WINE-82** The first argument is the command line as the starter wrote it. It can be a bare name. *Confirmed (seen, both).*
- **RULE-WINE-83** Parent, current folder and first argument do not tell the prefix. *Confirmed (seen, both).*
- **RULE-WINE-84** When a launcher ends, the program it started is already visible, named and tied. *Confirmed (seen, both, within the gaps of the looks; read, 10.0).*
- **RULE-WINE-85** A desktop's `explorer` ends about 1 s after the last program on it, and never if its program could not start. *Confirmed (seen: the first part on Staging, the second on Staging for 2 min; read, 10.0).*
- **RULE-WINE-86** A server that ends by itself or by `-k` leaves nothing; one that is killed leaves the services, and on Staging the game too. *Confirmed (seen, one or two runs each).*
- **RULE-WINE-87** On Sikarugir 10.0 the `winedevice.exe` that polls controllers ignores SIGTERM; on Staging 11.21 it does not. *Confirmed (seen); the cause, SDL, is inferred.*

## 7. Not verified

- No real game, launcher, Steam, window, display driver or DXVK/DXMT/D3DMetal was used. A game with many mapped files makes the region walk longer; its time was not measured.
- One Mac, a few runs each, under load. SIGTERM to a whole Staging session was not run.
- What left the user's `winedevice.exe` behind, and why clients do not notice a dead server on macOS.

## 8. State afterwards

- At 18:13, before the runs, no Wine process was running; at 18:33, after them, none. I signalled only processes of these two prefixes: by `wineserver -k`, or by PID after a check of the server folder or of the start time (the scripted Sikarugir runs checked the folder only, not the start time).
- One mix-up without effect: two of my tests overlapped, so one listing in the raw output shows both prefixes. The two are kept apart in the tables by PID and server folder.
- Left on disk: `/private/tmp/claude-501/s/837890841234/scratchpad/wlook` (engines, prefixes, scripts, raw samples in `run/`) and the empty-of-processes folders `server-1000011-3cbc03b` and `server-1000011-3d5cd2b` in `/private/tmp/.wine-501/`. They can be deleted.
- The context note of PC-HANDOFF-1 was not extended: the BA is editing it. Sections 1 and 5 hold what belongs there.
