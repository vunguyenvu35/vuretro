---
id: SDP-STEAM-1-S1
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/01-business-analysis/spec/steam.md (approved); docs/03-design/STEAM-1/tech-design.md (approved-for-build; sections 2, 3, 4, 6.5, 7, 10, 12); ADR-008, ADR-009, ADR-010 (Accepted); docs/02-architecture/INTERFACE-SPEC.md 2.8; DATA-DICTIONARY 12.6; SECURITY-PRIVACY 7, 8; docs/03-design/STEAM-1/screen-spec.md (approved-for-build); CD-029 = B
links: STEAM-1 (docs/04-wbs/backlog.md); docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md (E1); 2026-12-21-steam-answers-g1-plan.md
---
Role: engineer

# Implementation plan — STEAM-1 slice 1 "Set up Steam + Open Steam"   Branch: `feature/STEAM-1-slice1-setup`

Built ahead of gate G-1 (CD-029 = B); merged by the PM only after G-1 items 1-2 pass.

## 1. Scope: requirements, rules, ADRs, screens
Tech design section 12 row 1: REQ-STEAM-01..11, -14, -22..26 without the parts about games. ADR-008 (layout, `state.json` v1, Sikarugir only, probe supervisor, close on quit), ADR-009 (pinned installer, 8 MiB cap, `cdn.cloudflare.steamstatic.com`). Screen spec parts: the Add games menu row (SM1..SM3), the Steam dialog (intro with SD4s, working, sign in, ready, failed; SD*, SS*, SF*), the Disk space Steam group and the Remove Steam confirmation (SR*, RC*), toasts T1, T4..T11. Not in this slice: manifests, `steam:` keys, `GameView.source/steam`, `steam-games-changed`, `steam_uninstall_game`, Play, the `ActiveUser` registry probe (the design puts "probe (processes only)" in slice 1), the wait and message cards, `setup-nospace` (deferred by the screen spec).

## 2. Approach: modules touched; API, stored format or IPC changes
- `crates/core/src/steam.rs` (new, pure): `SteamState`, `SteamStatus`, `IssueKind`, `SteamIssue`, `SetupStep` (event names), `PlanStep`, `SetupRecord` (`state.json` v1), `setup_plan`, `effective_done`, `run_plan` (the step loop behind a `SetupWork` trait), `space_verdict`, `derive_state`, `Probe`, the time limits of 6.5, `ProgressGate` (at most 4 progress events a second, a new step always passes).
- `crates/core/src/ports.rs`: `SteamHost` with the slice-1 methods (`status`, `setup`, `open`, `space`, `remove`, `shutdown`, `has_processes`), each with a default "this build has no Steam" body. The slice-2/3 methods of design 7.3 are added additively by those slices.
- `crates/core/src/service/steam.rs` (new submodule of `service`): `App::with_steam`, `steam_status`, `setup_steam`, `cancel_steam_setup`, `open_steam`, `steam_space`, `remove_steam`, `steam_shutdown`, `steam_needs_shutdown`, `steam_tick`; one claim `steam` in the existing `Busy` set.
- `crates/library/src/adapters/steam/` (new, macOS only): `command.rs` (the one command builder: absolute engine `bin/wine` / `bin/wineserver`, `env_for` + `machine_env` + `WINEPREFIX` + `WINEDEBUG` + `WINEDLLOVERRIDES`, closed `Action`/`SteamArg`, no `-login`), `setup.rs` (the `SetupWork` of the plan, pins, installer fetch and verification, `/S` from `C:\steamsetup`, Windows 10 + `system.reg` check), `probe.rs` (processes whose environment has `WINEPREFIX=<steam prefix>`, or whose command line holds the prefix; classification `steam.exe` / `steamwebhelper.exe`), `client.rs` (start, open, shutdown in order), `remove.rs` (guards, rename to `.steam-del-<time>`, delete on a thread, sweep), `guard.rs` (the only file reads, refusing credential paths), `mod.rs` (`SteamAdapter` and the `SteamSys` seam: processes, free space, fetch, engine, prefix, run, spawn; the real one and fakes in tests). `wine_installer::{machine_env, sandbox_prefix, make_prefix}` and `storage::size_of` become `pub(crate)`/reachable, behaviour unchanged.
- `crates/library/src/adapters/storage.rs`: one item, group `steam`, label "Steam (with its games)", not cleanable.
- `src-tauri`: `commands/steam.rs` (six commands, `steam-setup-progress` through `ProgressGate`, `logShown` with `~`), `steam_watch.rs` (tick every 10 s while Steam or setup runs, 60 s otherwise; emits `steam-state` on change), `main.rs` (register; `with_steam` on macOS only; `.build()` + `.run()` with the `ExitRequested` hook: prevent exit, hide windows, `steam_shutdown` on a thread, exit; a second request passes).
- UI: `lib/steam.js` (pure view logic and every string), `lib/steam.svelte.js` (state, listeners, actions), `components/SteamDialog.svelte`, `Sidebar.svelte` (one row, macOS and `available` only), `Storage.svelte` (group, row, Remove Steam…), `Icon.svelte` (`store` glyph), `App.svelte` (mount), `api.js`, `mock.js` (`#steam=notSetUp|incomplete|settingUp|signedOut|ready|failed-<kind>|nonmac`), ui-shots scenarios.
- IPC: the six commands and two events of INTERFACE-SPEC 2.8, as written. Stored format: `state.json` v1 exactly as DATA-DICTIONARY 12.6. No new dependency (sysinfo `system` feature already on).

## 3. Order of work and estimate
1. Red tests, one commit: core unit + service tests, adapter tests (fakes only), tauri quit-hook and payload tests, UI lib + render tests, ui-shots lib tests. About 0.5 day.
2. Core, adapter, shell. About 1 day.
3. UI, mock, ui-shots scenarios and screenshots. About 0.5 day.
4. Scoped checks, PRO-34 clean extract, handoff.

## 4. Tests: existing ones to run, new ones to write first (red)
Design section 10 rows for slice 1: setup plan (Sikarugir whatever the settings, `windows10` after every winetricks step, resume from each `done` subset, `install` never after a failed verification, marks dropped without `system.reg`); free space (`noSpace` with both numbers, unreadable goes on); installer verification (wrong hash or over 8 MiB: `installerUnverified`, the runner never called, nothing left in `drive_c/steamsetup`); command builder (absolute program not under `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`; `DYLD_FALLBACK_LIBRARY_PATH`, `WINEPREFIX`, `WINEDEBUG`; no `-login`; same `bin/wine` for every action); retry (a half-made fixture completes on a second run); credentials (fixture `config/loginusers.vdf`, `config/config.vdf`, `ssfn123`, `userdata/` with sentinel strings: none in `steam.log`, `steam-setup.log`, `state.json`; the read guard refuses them; a source scan finds no file read outside the guard); isolation and removal (a Steam-for-Mac-like folder byte-identical; symlinked `steam`, missing `state.json`, wrong parent refused; a link inside the prefix pointing outside is not followed); shutdown order (`-shutdown` before `wineserver -k`, nothing when no process); probe classification; state derivation; service (claim, `busy`, `notMac` without a host, cancel, tick on change only); payload JSON; quit-hook decision; UI (labels by state, step mapping, failure strings by kind, no raw line, SR3/RC3 by count, no credential input in the dialog). Existing: tests of `vuretro-core`, `vuretro-library`, src-tauri; dependents `vuretro-play` (clippy only, it does not use the new API); touched UI tests; `node --test scripts/ui-shots.test.mjs`.

## 5. Risks, points needing a spike
- Whether `sysinfo` 0.33 returns the environment of Sikarugir's Wine processes on macOS (doc/knowledge, G-1 B2); fallback by command line is built in.
- `status()` cannot tell signed in from signed out without the slice-3 registry probe: a running Steam reports `signedOut`, so the dialog stays on "Sign in to Steam" (the screen spec's fallback) and never jumps to "ready" by itself.
- Nothing here runs Wine, Steam or the network; every real step is unverified until R-1/R-4 on the stakeholder's Mac.

## 6. Handoff conditions
Tests green; scoped checks of CD-006 green; `git status --porcelain` empty; scoped tests green on a clean `git archive` extract of the head; real screenshots under `docs/03-design/STEAM-1/real/`; handoff report with head hash, checks, deviations and what G-1 items 1-2 must confirm.
