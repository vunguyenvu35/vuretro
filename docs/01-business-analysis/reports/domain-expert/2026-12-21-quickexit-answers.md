Role: domain-expert

---
id: DE-QEXIT-ANSWERS-2026-12-21
status: draft
date: 2026-12-21
author-role: domain-expert
sources: >
  docs/01-business-analysis/spec/pc-quickexit.md (Q-03..Q-06); docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md (confirming run, exit status 9, log lines);
  crates/library/src/adapters/wine_installer.rs spec() (start modes, WINEDEBUG "-all", stop = <engine bin>/wineserver -k);
  crates/library/src/adapters/launcher.rs (Runner::poll/stop/wait/cleanup, spawn_native); crates/core/src/service.rs watch()/finish();
  crates/library/src/adapters/engines.rs (engine_for: dxmt -> sikarugir-10.0); crates/library/data/game_windows.json (Sparking ZERO stub entry);
  read-only look at ~/Library/Application Support/dev.vuvn.vuretro (native/pc/*/profile.json, ready, game folders, library.json play_secs, engine binaries with `file`);
  Wine behaviour from my knowledge of Wine's source and community documentation (marked hypothesis)
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); SPEC-PC-QUICKEXIT; DE-DIAG-BBTAG-2026-12-21
---

# PC-QUICKEXIT-1: answers to Q-03, Q-04, Q-05, Q-06

Nothing was launched for this report (no Wine, no game, no downloaded program). Labels:
**confirmed (code)** = read in this repository at head 077a178; **confirmed (machine)** = seen in files or a past run log on this Mac;
**hypothesis** = from my knowledge of Wine's source and community documentation, not run here.

## Start modes, as the code builds them (confirmed (code))

`wine_installer::spec` picks the arguments of `wine` by window mode, not by renderer:

| Mode | When | `wine` arguments | Process `wine` the app waits on |
|---|---|---|---|
| A. direct | `zoom` (own window), a `game_windows.json` program, or `framed` (cnc-ddraw) | `<program> [args]` | the game itself |
| B. desktop, DXMT | not zoom/framed, `dxmt` | `explorer /desktop=Game,<size> <program>` | `explorer.exe` |
| C. desktop, default | not zoom/framed, not dxmt (wined3d, DXVK, D3DMetal) | `explorer /desktop=Game,<size> cmd /c <program>` | `explorer.exe` |

The engine (default Wine Staging 11.21, or `sikarugir-10.0` which `engine_for` picks for `dxmt`) and the renderer (D3DMetal adds overrides and env only) do not change the process model. Both engines' `bin/wine` are real Mach-O x86_64 loaders, not shell wrappers (confirmed (machine), `file`), so nothing sits between the app and the Wine loader.

`watch()` polls `wine`; when it ends, `wait()` runs `<engine bin>/wineserver -k` with the same `WINEPREFIX` (confirmed (code), `Runner::cleanup`). Run time is `started.elapsed()` from spawn (confirmed (code), `finish`), so it includes Wine start-up.

## Q-03: is T = 10 s sound?

Facts:
- BBTAG fail-fast: ~4 s per launch from `wine` start to exit (confirmed (machine), confirming run); `library.json` holds 8 s for its two launches (confirmed (machine)).
- Slow first frames and shader compilation do not matter: the process is alive while it compiles, so it is not an exit. They cannot cause a false quick exit (confirmed (code): only the end of `wine` stops the watch).
- What lengthens a *failing* start past 10 s (false negatives, hypothesis): first run of a large 64-bit exe under Rosetta (AOT translation of a 100+ MB Unreal Shipping exe can take 10-30 s before `main`); `wineboot` prefix update inside the same `wine` call after an engine change (10-60 s); Unreal/Unity games that die at RHI creation after their splash (typically 5-20 s); mode B/C add the desktop close delay of explorer (about 1 s, see Q-04).
- What makes a *wanted* exit short (false positives, hypothesis): a program that opens a config or launcher dialog the person closes at once; a person who quits from the title screen within seconds. Both are rare under 15-20 s, because a PC game under Wine itself takes 5-10 s to show a menu. A Stop pressed in the app is not "ended by itself", so it is excluded by REQ-QEXIT-01 already.

Recommendation: **T = 15 s** (hypothesis; acceptable range 10-20 s). It keeps a wide margin over the one confirmed case (4 s), catches more init-time renderer crashes under Rosetta, and stays well below any real play session. 10 s is not wrong, only narrower: it would miss start-up failures that take 10-15 s. A false positive is cheap if the message only states what happened ("closed after N s"), which the spec already does. A fixed value in the code is right; it is not worth a setting.

## Q-04: is the exit status reliable per start mode?

- **Mode A (direct), both engines: reliable, as the low 8 bits of the Windows exit code.** Confirmed (machine) for one case: BBTAG ended with `Unhandled exception code c0000409`, and `wine` exited with status 9 = `0xc0000409 & 0xff`. So `ExitProcess(0)` gives 0, `c0000005` (access violation) gives 5, `c0000409` gives 9, `abort()` gives 3 (the last two by the same rule, hypothesis). The code is truncated, so 0 cannot be told from 0x100, and a game that ends after an error it handled can still exit 0.
- **Modes B and C (explorer desktop), both engines: not reliable; expect 0 almost always.** Hypothesis (Wine source knowledge, not run here): `explorer /desktop` starts the program with `CreateProcess`, does not wait for it, runs the desktop's message loop and ends with `ExitProcess(0)` when wineserver closes the desktop (after its last other user has gone, about 1 s later). `cmd /c` in mode C passes on the game's code to `cmd`, but `explorer` does not pass on `cmd`'s. So the status says nothing about the game. Also hypothesis: if a desktop named `Game` already exists in the prefix (a leftover that `wineserver -k` did not end), the new `explorer` hands the program to it and exits at once with 0, which would look like a quick exit of a game that is in fact running.
- **Renderer (DXMT, D3DMetal, DXVK, wined3d) and engine (Staging, Sikarugir): no effect on the status beyond the mode** (confirmed (code) for the arguments; that CrossOver-based Sikarugir explorer behaves like upstream is a hypothesis).
- **A stop by the app is a signal, not a code** (confirmed (code): `stop()` runs `wineserver -k` then `child.kill()`, SIGKILL). On Unix `ExitStatus::code()` is `None` for it, and `Display` prints `signal: 9 (SIGKILL)`. Status 9 from a game (`code() == Some(9)`) must not be confused with it: compare `code()`, never the text.

So the spec's REQ-QEXIT-03 is right: the status must not be a condition of a quick exit. It can be recorded in the log as "exit code N" (mode A) or "exit code not known" (modes B/C).

## Q-05: does `wineserver -k` end a game a launcher handed off to?

`wineserver -k` ends every Windows process of the prefix (confirmed (code) that it is run, with this game's `WINEPREFIX`, after `wine` ends, in every mode; that it kills all processes of the prefix is standard Wine behaviour, and `stopping_the_real_game_ends_it` in launcher.rs tests it on a real Wine when run). The effect differs by mode:

- **Mode A (direct): yes, and that is a latent defect.** The process `wine` is the launcher. When the launcher starts the game (`CreateProcess`) and exits, `wine` ends, the app runs `wineserver -k`, and the game is killed seconds after it started. Confirmed (code) for the sequence; not seen on a real launcher game here. The app then sees a quick exit, and REQ-QEXIT-06 reporting it as one is honest. Launchers that *wait* for their child are safe. I believe Unreal's root stub (`<Game>.exe` beside the `<Game>` folder, for example `SparkingZERO.exe`, which `game_windows.json` starts in mode A) waits for the Shipping exe and returns its exit code (hypothesis, Unreal's bootstrap design; not checked on this machine). Launchers that exit after the hand-off (some publisher launchers, `SteamAPI_RestartAppIfNecessary` handing off to Steam) are killed.
- **Modes B and C (desktop): no, the handed-off game keeps running and the app keeps waiting.** Hypothesis (Wine source knowledge): the game inherits the `Game` desktop, so `explorer` stays alive until the last process on that desktop has gone. The run time is then the whole session, the launcher's quick exit is invisible, and `wineserver -k` runs only at the real end.
- **Can the app tell a launcher's quick exit from the game's?** Not with the present design: in mode A both look the same (the launcher's code is what `wine` returns), and in modes B/C a launcher's exit is not seen at all. Telling them apart would need the app to ask wineserver whether other Windows processes of the prefix are still alive before running `wineserver -k` (for example by waiting on `wineserver -w` with a time limit). That changes how a hand-off is handled, which the spec puts out of scope, so I propose it as a separate backlog item (PM to log, user to prioritise), not part of PC-QUICKEXIT-1.

## Q-06: which other OnlineFix file names are specific enough?

| Name | Seen on this machine? | Specific? | Advice |
|---|---|---|---|
| `OnlineFix.dll` | yes (BBTAG) | yes, carries the crack's name | detect (already in the spec) |
| `OnlineFix.ini` | yes (BBTAG) | yes | detect (already in the spec) |
| `OnlineFix64.dll` | no | yes, same name family | the 64-bit counterpart used by 64-bit OnlineFix releases (community documentation). Specific enough to add on name alone; per the spec's rule ("only names confirmed on a real release") it waits until a release with it is seen. I recommend allowing it, since the false-positive risk is nil; the BA and the user decide |
| `OnlineFix.url` | no (not in the BBTAG release) | yes, but it is only a web shortcut | weak: a shortcut alone does not prove the loader is present. Do not detect on it alone |
| `dlllist.txt` | yes (BBTAG; lists `OnlineFix.dll`, `StubDRM32.dll`) | no, a generic name that other loaders and mods may use | not on its name; only if its content names `OnlineFix` (that is reading a file, which the spec does not do now) |
| `winmm.dll`, `winhttp.dll`, `version.dll`, `dinput8.dll` in the game folder | `winmm.dll` yes (BBTAG) | no: the usual proxy names of ASI loaders, ReShade-style injectors, mods, other cracks and Steam emulators | never a cause on their own; a false positive would blame the wrong thing |
| `StubDRM32.dll` / `StubDRM64.dll` | `StubDRM32.dll` yes (BBTAG) | no, it is the unpacker of Valve's SteamStub and appears with other cracks too | do not use |

So the specific set is `OnlineFix.dll`, `OnlineFix.ini` (confirmed) and `OnlineFix64.dll` (documentation). Everything else needs the content or another marker beside it.

## Note on REQ-QEXIT-05 (not asked, but it affects the design)

The `[S_API FAIL] SteamAPI_Init() failed` line was printed by Wine as `warn:seh:dispatch_exception` (confirmed (machine), confirming run): it is the game's `OutputDebugString`, which Wine shows only when the `seh` channel is on. With the default `WINEDEBUG=-all` (confirmed (code)), it **never reaches `logs/native.log`**. So REQ-QEXIT-05 can only match when the person has set `VURETRO_WINEDEBUG`. To make it work by default, the default would have to become something like `-all,warn+seh` (hypothesis: cheap for most games, but noisy for games that throw many handled exceptions; not measured). That is a TA/BA choice; I only flag it.

## Proposed domain rules (for spec/domain-wine.md, which does not exist yet; not created in this task)

- RULE-WINE-07: In the direct start (`wine <program>`), `wine`'s exit status is the low byte of the Windows exit code. **Confirmed (machine)**: `c0000409` -> 9 (BBTAG, 2026-12-21).
- RULE-WINE-08: In a start through `explorer /desktop=...`, `wine`'s exit status is explorer's (0), not the game's. **Hypothesis** (Wine source).
- RULE-WINE-09: In the direct start, a launcher that exits after starting the game ends the app's watch, and the app's `wineserver -k` then kills the game. In the desktop starts, the game keeps the desktop and the watch alive. **Confirmed (code)** for the direct sequence; **hypothesis** for the desktop lifetime; no launcher game tried.
- RULE-WINE-10: Steam API messages (`[S_API FAIL]`) go through `OutputDebugString` and appear in the Wine log only with the `seh` (or `debugstr`) channel on. **Confirmed (machine)** for the channel (`warn:seh`); that `-all` hides it follows from Wine's channel rules (confirmed (code) that the default is `-all`).
- RULE-WINE-11: Of the OnlineFix files, only names with `OnlineFix` in them identify the crack; proxy DLL names and `dlllist.txt` do not. **Confirmed (machine)** for the names present in one release; the rest is documentation.

## Data files

Nothing proposed for `pc_games.json` or `game_fixes.json`: no fix was run.

## Not verified

- No launch in mode B or C, so the desktop-mode exit status (0) and the desktop close delay (~1 s) are not seen here; nor is the leftover-desktop case.
- No launcher game was tried in any mode; the kill-after-hand-off in mode A is from the code only. Whether the Sparking ZERO stub waits for its Shipping exe is not checked.
- The Sikarugir engine's explorer and status behaviour (same as upstream assumed).
- Rosetta first-run translation times and the wineboot-update duration that motivate T = 15 s are general knowledge, not measured on this Mac.
- `OnlineFix64.dll` and `OnlineFix.url` were not seen on a real release on this machine.
- The cost of turning on `warn+seh` by default.
