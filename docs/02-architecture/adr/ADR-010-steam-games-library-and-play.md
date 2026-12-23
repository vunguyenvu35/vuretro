---
id: ADR-010
status: accepted
date: 2026-12-23
author-role: ta
sources: docs/01-business-analysis/spec/steam.md (REQ-STEAM-12, -13, -15..20, -24; D-Q04; Q-10, Q-13, Q-16); docs/03-design/STEAM-1/tech-design.md (sections 5, 6, 7); docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md (Q-05, start modes); backlog PC-HANDOFF-1; ADR-007; code read at e27da39: service.rs (launch_native key `native:<id>`, begin, watch, quick_exit, finish, remove_one), model.rs (GameView, game_views), paths.rs (cover_file), launcher.rs (cleanup), wine_installer.rs spec (stop = wineserver -k), src-tauri launch.rs (watch, Exited), ui/src/lib/api.js 81; build state checked on main at 82836a3 on 2026-12-23 (git log, the files named in the Status line; DOCREF-SAD-1), decision text unchanged
links: STEAM-1; ADR-007; ADR-008; PC-HANDOFF-1; INTERFACE-SPEC 2.2, 2.4, 4.1; DATA-DICTIONARY section 3
---
Role: ta

# ADR-010: Steam games are library entries keyed `steam:<appid>`, started with `-applaunch` through a new `play_steam_game` command, and followed by their own processes, not by the launcher
- Status: Accepted (2026-12-21); built: the library in slice 2 merged 5e3f3fc (2026-12-23), Play in slice 3 merged 35150c3 (2026-12-23); 8 Steam commands in `src-tauri/src/commands/steam.rs`, `steam_library.rs`, `steam_play.rs`. **Superseded in part by [ADR-011](ADR-011-steam-process-tie-by-wine-server-dir.md) (2026-12-22):** which processes count as "of the Steam prefix" in F1 is now the Wine server-directory tie, then the Windows program path (case-insensitive, program path only); the rest of F1 (install folder, 5 s debounce, Stop by PID), K1 and I1 are unchanged. The "then F2" in the conditions below was not taken (ADR-011, option T3)
- Date: 2026-12-21   Proposed by (role): ta   Decided by: the stakeholder (vuvn), 2026-12-21, in his own words "theo khuyến nghị, duyệt hết ADR" (relayed by the PM), accepting K1 + F1 + I1 as recommended   Links: tech-design STEAM-1 sections 5-7

## Context (problem, forces, constraints)
Games that Steam installs must appear in vuretro's library by themselves with Steam's title (REQ-STEAM-12), keep their play time when uninstalled (REQ-STEAM-13), start from any Play button with the lock, Stop and play time working (REQ-STEAM-15..19), and get the quick-exit card (REQ-STEAM-20). Today the library, play time and covers are keyed by a path string; a Windows game is a `.pcgame` file under a system folder, and Play watches the `wine` process, then runs `wineserver -k` (PC-HANDOFF-1: this kills a handed-off game). A Steam launch is a hand-off by nature, and in a shared prefix `wineserver -k` would also kill Steam. Every Steam failure must map to a Designer string with no raw output (REQ-STEAM-24); `launch_game` returns plain strings today.

## Options (each: pros, cons, cost)

Identity in the library:
| Option | Pros | Cons | Cost |
|---|---|---|---|
| **K1. A virtual key `steam:<appid>` used as `GameView.path` and the `library.json` key; `GameView` gains `source` and `steam {app_id, playable}`** (recommended) | stable across renames and reinstalls; same pattern as `native:<id>`; no file written in the library; no migration; covers map to `covers/steam_<appid>.png` with the existing sanitising | every place that treats `path` as a file must not be reached with a Steam key (remove, PC art, detect) | additive fields; guards in a few use cases |
| K2. A stub file per game (`roms/windows/<title>.steamgame`) | the existing scan finds it | a second copy of Steam's truth to keep in sync; renames break play time; files written behind the person's back | more code, fragile |
| K3. A separate list like native games (ADR-002) | isolated | the spec wants them among the Windows games | more UI work |

Following the game:
| Option | Pros | Cons | Cost |
|---|---|---|---|
| **F1. Probe the processes of the Steam prefix whose program is under the game's install folder (from its manifest); alive while one exists, ended after 5 s without one; Stop ends those PIDs only** (recommended) | independent of PC-HANDOFF-1; Steam keeps running; cheap (one process listing every 2 s); exact run time through `ran_for()` | a game whose real process lives outside its folder (a publisher launcher) is not followed; relies on process data under Wine (G-1) | adapter + pure rules |
| F2. Steam's registry `HKCU\Software\Valve\Steam\Apps\<appid>\Running` / `RunningAppID` | Steam's own view | reading it needs a Wine process each time (about 1 s, so polling costs several % of a core), or `user.reg` with a save lag; Stop still needs the PIDs | heavier |
| F3. Fix PC-HANDOFF-1 first and watch the hand-off generically (`wineserver -w`) | one mechanism for all games | in Steam's prefix the server never goes idle (Steam is always there), so it never ends | does not work here |

Interface:
| Option | Pros | Cons |
|---|---|---|
| **I1. New command `play_steam_game(key) -> Result<(), SteamIssue>`; `api.launchGame` routes `steam:` keys to it; the rest of the flow (`pc-preparing`, `pc-prepared`, `game-exited`) is shared; plus `steam_status`, `setup_steam`, `cancel_steam_setup`, `open_steam`, `steam_space`, `remove_steam`, `steam_uninstall_game` and events `steam-setup-progress`, `steam-state`, `steam-games-changed`** (recommended) | `launch_game`'s contract is unchanged for every other game; Steam errors are structured (`SteamIssue.kind`) for the Designer's strings | one more Play entry in the shell |
| I2. Change `launch_game`'s error to an untagged `string \| {kind,...}` (the `PcInstallError` precedent) | one command | every caller of `launchGame` must handle objects |

Internal port change (not IPC): `GameProcess` gets `fn ran_for(&self) -> Option<Duration> { None }`; `App::watch`/`finish` use it when present, so play time and the 15 s quick-exit rule (ADR-007) measure the game, not the probe's delay. `game-exited` is unchanged; its `game` field is the `steam:` key, which is how the page tells a Steam game's quick exit.

## Decision (one sentence)
Accepted: K1 + F1 + I1, with `-applaunch <appid>` as the launch request (`steam://rungameid/<appid>` as the fallback if G-1 shows a problem), the playing slot taken from Play until the game ends (including the wait for Steam to be Ready), and no `wineserver -k` at the end of a Steam game.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: no migration; Steam games behave like other games for favorites, tags, renames and play time; PC-HANDOFF-1 does not block STEAM-1; ADR-007's payload is untouched.
- Bad: a second kind of non-file key in `GameView.path` (after `native:`), so use cases that open `path` as a file must skip Steam keys (tested); per-game renderer and fixes are not possible in the MVP because games inherit Steam's environment (S2 through Wine `AppDefaults`).
- Follow-up on acceptance (TA): INTERFACE-SPEC 2.2 (8 commands), 2.4 (3 events), 2.6 (`SteamStatus`, `SteamIssue`), 4.1 (`SteamHost`, `ran_for`), 8 (mock routes); DATA-DICTIONARY section 3 (keys `steam:<appid>`); ARCHITECTURE 5 (a runtime view "Play a Steam game").
- Done on acceptance (TA, 2026-12-21): INTERFACE-SPEC section 2.8 (8 commands, 3 events, `SteamStatus`, `SteamIssue`, mock routes), 4.1 (`SteamHost`, `GameProcess::ran_for`), 5 and 8; DATA-DICTIONARY sections 3 and 10 (`steam:<appid>` keys, `covers/steam_<appid>.png`); ARCHITECTURE 5.4; all marked "accepted, not built". `-applaunch` and following a game by its install folder still wait for G-1 item 4 (slice 3 does not start before it).
- Remaining risks: games with publisher launchers; first-run redistributable installers longer than the 180 s game-start limit; `-applaunch` showing a Steam dialog (launch options, cloud conflict) that the person must answer in Steam's window.

## Validation (spike, test, measurement) and results if run
Not run. Planned: unit and service tests with fake probes and a fake clock (a launcher that ends at 1 s while the game runs 20 min; Steam alone for 10 min then a 30 min game gives 30 min; Stop ends the game and not Steam; `game-exited` once; quick exit at 4 s keyed `steam:<appid>`); G-1 item 4 (a game started with `-applaunch` plays for a few minutes) with the Domain expert recording what the process list shows for the game; R-3 of the spec.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
The manifest format (`appmanifest_*.acf`, `libraryfolders.vdf`, `StateFlags`), `-applaunch`, `steam://rungameid` and `steam://uninstall`, and the process command lines and environment of Wine processes on macOS are from documentation or knowledge, not re-read and not run. Manual checks needed: G-1 item 4; R-2, R-3 of the spec.

## Conditions for revisiting
G-1 shows Wine processes do not expose the prefix or the program path (then F2); many wanted games run through launchers outside their folder; a typed IPC layer that makes a separate command unnecessary; S2 needs per-game environment (then a different launch mechanism).
