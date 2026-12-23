---
id: ADR-008
status: accepted
date: 2026-12-23
author-role: ta
sources: docs/01-business-analysis/spec/steam.md (approved 2026-12-21; D-Q01, D-Q05, D-Q07, D-LOGIN; REQ-STEAM-04, -08..11, -19, -25, -26); docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md (E1, RULE-WINE-14, -15, -20, -21); docs/03-design/STEAM-1/tech-design.md (sections 2, 3, 4); code read at e27da39 (storage.rs report, wine_installer.rs sandbox_prefix/make_prefix/stop_wine, engines.rs, service.rs begin/finish, src-tauri main.rs); build state checked on main at 82836a3 on 2026-12-23 (git log, the files named in the Status line; DOCREF-SAD-1), decision text unchanged
links: STEAM-1; ADR-004 (staging, .del rename); ADR-005 (marks, capped logs); ADR-009; ADR-010; PC-HANDOFF-1; INST-ENGINE-1; PFX-WINVER-1
---
Role: ta

# ADR-008: Steam lives in one shared setup under `native/steam/`, runs on Sikarugir only, and is supervised by a probe that follows "start when needed, close on quit"
- Status: Accepted (2026-12-21); built: slice 1 merged 8ceb5d5 (2026-12-22; setup, Open Steam, Remove, the quit hook, `state.json` v1), the supervisor's tie replaced by ADR-011 at the slice 3 merge 35150c3 (2026-12-23). **Superseded in part by [ADR-011](ADR-011-steam-process-tie-by-wine-server-dir.md) (2026-12-22):** probe P1's "processes carrying `WINEPREFIX`" is replaced by the Wine server-directory tie (G-1: Sikarugir shows no process environment); the `ActiveUser` half of P1, the setup and the lifecycle are unchanged
- Date: 2026-12-21   Proposed by (role): ta   Decided by: the stakeholder (vuvn), 2026-12-21, in his own words "theo khuyến nghị, duyệt hết ADR" (relayed by the PM), accepting option A with probe P1 and the lifecycle as recommended   Links: tech-design STEAM-1 sections 2-4

## Context (problem, forces, constraints)
The approved spec wants one Steam per Mac user (D-Q01), set up with no question (REQ-STEAM-04), on the Sikarugir 10.0 engine (Steam's window is black on the default Wine Staging 11.21, RULE-WINE-24 in the Domain expert's renumbering, the spec's diagnosis RULE-WINE-09; it draws on Sikarugir, RULE-WINE-20), reporting Windows 10 (RULE-WINE-15), running while vuretro is open and closed when it quits (D-Q05), removable in one action (REQ-STEAM-25), and never touching credentials (D-LOGIN). The app's model today is one prefix per game under `native/pc/<id>/`; `storage::report` treats any unused folder there as a removable leftover. A game that needs Steam must run under the same wineserver as Steam (RULE-WINE-14, hypothesis). Wine processes of Sikarugir need `DYLD_FALLBACK_LIBRARY_PATH` and must not be started through a `/usr/bin` launcher (RULE-WINE-21). There is no quit hook in `src-tauri/src/main.rs` today.

## Options (each: pros, cons, cost)

Where Steam lives:
| Option | Pros | Cons | Cost |
|---|---|---|---|
| **A. One setup at `<data>/native/steam/{state.json, prefix/}`** (recommended) | one login and one client (about 2.2 GB, E1); every Steam game in the same prefix as Steam (RULE-WINE-14); outside `native/pc/`, so no leftover or per-game rule touches it; Remove is one folder | removing Steam removes all its games and the saves kept in the prefix; one broken setup affects every Steam game | new module, one new stored file |
| B. A Steam prefix registered as a special "game" under `native/pc/steam/` | reuses per-game code paths | every per-game rule (leftover sweep, profiles, winetricks base verbs with `vcrun2015` → Windows 7, PFX-WINVER-1) must learn an exception | similar code, more risk of the wrong rule applying |
| C. Steam in each game's prefix | matches the current model | rejected by D-Q01 (a login and about 1 GB per game) | n/a |

How the supervisor knows Steam's state:
| Option | Pros | Cons | Cost |
|---|---|---|---|
| **P1. Probe: processes carrying `WINEPREFIX=<steam prefix>` (sysinfo, already a dependency) for "running"; `wine reg query HKCU\Software\Valve\Steam\ActiveProcess /v ActiveUser` only while a launch waits, for "signed in"** (recommended) | no credential file opened; survives a vuretro crash (a running Steam is adopted); cheap while idle | relies on Wine exposing the prefix in the process environment and on Steam setting `ActiveUser` under Wine (the value is `0` with no login, DE confirmed (read); non-zero after sign-in is documentation, to see at G-1); `ActiveProcess\pid` cannot be used, it stays after Steam is killed (RULE-WINE-29); `reg query` spawns a Wine process (about 1 s) but is live, where `user.reg` lags (RULE-WINE-30) | adapter code only |
| P2. Hold the child handle of `steam.exe` | simple | `steam.exe` restarts itself during updates and hands off; a handle goes stale; no adoption after a crash | low, fragile |
| P3. Read `loginusers.vdf` / Steam's logs | no Wine process | reads files that hold account names (REQ-STEAM-08 forbids credential content); log wording changes | rejected |

Lifecycle: start on Open Steam, Play or the end of setup (`-silent` for Play); never at vuretro start; no automatic restart after a crash; on quit, `steam.exe -shutdown`, then `wineserver -k` for the Steam prefix only, bounded to 35 s, through a `RunEvent::ExitRequested` handler that hides the window first.

Common to all options: one command builder starts every Steam process with the engine's absolute `bin/wine`, `engines::env_for` + `machine_env` + `WINEPREFIX` + `WINEDEBUG=-all`, and a closed set of arguments that cannot carry `-login`; the engine is always `engines::SIKARUGIR` through one function (independent of the user's default engine and of INST-ENGINE-1); the setup sets Windows 10 last (`winecfg /v win10`, as E1) and runs no `vcrun2015` (so PFX-WINVER-1 does not block); `sandbox_prefix` removes `z:` and makes the user folders real.

## Decision (one sentence)
Accepted: option A with probe P1 and the lifecycle above; `state.json` version 1 records the engine and the setup steps done, never a credential.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: one login; nothing of Steam mixes with per-game rules; retry resumes from marks; removal is atomic from the user's view (rename to `.steam-del-<time>`, delete on a thread, guarded path).
- Bad: a new long-lived third-party process tied to the app; quitting the app can take up to 35 s in the background; Remove Steam deletes game saves kept inside the prefix (the Designer's confirmation must say it).
- Follow-up: on acceptance, the TA updates ARCHITECTURE.md (containers: "Wine and renderer" gains the Steam client; deployment data dir; runtime view of setup and quit), DATA-DICTIONARY (`native/steam/state.json` v1), SECURITY-PRIVACY (files never read). The Engineer adds the quit hook in `main.rs`.
- Done on acceptance (TA, 2026-12-21): ARCHITECTURE sections 2, 3, 4, 5.4, 6, 7, 9, 10 and "Data directory", DATA-DICTIONARY sections 1 and 12.6 (`state.json` v1), SECURITY-PRIVACY sections 2, 6 and 7, all marked "accepted, not built". The probe facts (`WINEPREFIX` and the Windows program visible in process data, `ActiveUser` non-zero after sign-in) still wait for G-1 B0/B2; if G-1 contradicts them, the fallbacks of tech-design 4.2 apply, and a condition for revisiting below is met only if those fallbacks fail too.
- Remaining risks: a Steam update that stops drawing on Sikarugir (only "UI process not up in time" is detectable, Q-19); a forced kill of vuretro leaves Steam running until the next start.

## Validation (spike, test, measurement) and results if run
Environment: the stakeholder's Mac (M5 Pro, macOS 26), E1 by the Domain expert, 2026-12-21.
| Item | Result |
|---|---|
| Steam build 1797451042 on Sikarugir 10.0, Windows 10 prefix, `steam.exe` with no flag | login form drawn, 2 runs out of 2 (DE confirmed (machine)) |
| Same on Wine Staging 11.21 | black (RULE-WINE-24, formerly diagnosis 09) |
| `wineserver` without `DYLD_FALLBACK_LIBRARY_PATH`, or through `/usr/bin/nohup` | fails on `libinotify.0.dylib` (RULE-WINE-21) |
| Size of the prefix after the first client update | 2.2 GB |
Conclusion: a dedicated Sikarugir prefix reporting Windows 10 is the only configuration seen to show Steam's login. Remaining work: G-1 (login, library page, a download, a game started with `-applaunch`), and during that run, record whether the probe sees `WINEPREFIX` and the Windows program name in the process data and whether `ActiveUser` changes on sign-in.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
The TA ran nothing. `-silent`, `-shutdown`, the second-`steam.exe` hand-off, `ActiveProcess\ActiveUser`, and the process environment of Wine processes as seen by `sysinfo` on macOS are from documentation or knowledge, not re-read and not run. Manual checks needed: G-1; R-4 of the spec (no Steam or Wine process of the setup after quit, in Activity Monitor); the time the quit hook takes.

## Conditions for revisiting
G-1 shows a game cannot run in Steam's prefix (RULE-WINE-14 false the other way) or the probe cannot see Steam's processes; the stakeholder wants Steam to keep running after vuretro quits (D-Q05 option C) or a second Steam library outside the prefix; a newer default engine that draws Steam, making a Sikarugir-only path unnecessary.
