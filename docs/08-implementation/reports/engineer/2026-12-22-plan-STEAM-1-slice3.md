---
id: SDP-STEAM-1-S3
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/01-business-analysis/spec/steam.md (REQ-STEAM-15..20, -26); docs/03-design/STEAM-1/tech-design.md (sections 4.2, 6, 6.5, 7, 7.5, 10, 12 row 3); ADR-010 (K1+F1+I1), ADR-007; docs/02-architecture/INTERFACE-SPEC.md 2.4, 2.8; docs/03-design/STEAM-1/screen-spec.md (2.7-2.9, 4.3, 4.4, 7 W*/PF*/QXS*/L*/T12-T14, 9.1 VST-34..62c); docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md (Q-23, Q-27)
links: STEAM-1 (docs/04-wbs/backlog.md); slice 1 plan docs/08-implementation/reports/engineer/2026-12-22-plan-STEAM-1-slice1.md (branch feature/STEAM-1-slice1-setup); slice 2 branch (library)
---
Role: engineer

# Implementation plan — STEAM-1 slice 3 "Play through Steam"   Branch: `feature/STEAM-1-slice3-play`

Built in parallel with slices 1 and 2 (stakeholder 2026-12-22, "làm hết"); merged only after G-1 confirms the Steam facts and after slices 1-2.

## 1. Scope: requirements, rules, ADRs, screens
REQ-STEAM-15..20 (Play, play time, lock, follow the game, Stop, quick exit) and the Play part of -26 (Steam started by Play, kept after the game). ADR-010 K1 (`steam:<appid>` keys), F1 (follow the game by its install folder; Stop ends only its PIDs), I1 (`play_steam_game`; `launch_game` and `game-exited` unchanged); ADR-007 payload unchanged. Screens: the Steam wait card W1-W3 (Library and the Home slot), the message card for PF1-PF5 with the Open Steam row, toasts T12-T14, the quick-exit body QXS1/1b/1c for `steam:` keys, line constants L1-L3.

Not in this slice: setup, Open Steam, the shutdown on quit (slice 1); manifests, `GameView.source/steam`, the Steam game menu (slice 2).

## 2. Approach
- `crates/core/src/steam_play.rs` (new, pure): L1-L3, `PlayLimits` (6.5 values, injectable), the key `steam:<appid>`, the wait-and-launch sequence (`wait_and_launch`) over a `LaunchOps` trait and a `Clock` trait, the follow rules (`Follow`: probe every 2 s, end after 5 s unseen, `ran_for` = last seen - first seen, end at once after Stop), the port `SteamPlayHost` (`can_play`, `game`, `launch`, each with a "no Steam" default). **Seams**: `IssueKind`/`SteamIssue` mirror slice 1's `core::steam` field for field (one `pub use` at merge); the key functions belong with slice 2's library code; `SteamPlayHost` folds into slice 1's `SteamHost` (`launch`, `games`) at merge.
- `crates/core/src/ports.rs`: `GameProcess::ran_for()` with a default `None` body (additive, 7.3).
- `crates/core/src/service.rs`: one field `steam_play`, `mod steam_play;`; `quick_exit` and `finish` use `ran_for()` when a process gives it (every other process unchanged). `crates/core/src/service/steam_play.rs`: `with_steam_play`, `play_steam_game(key, log)` (lock through `begin`, `program_dir` = install folder, track = key).
- `crates/library/src/adapters/steam_play/` (new): the process match strategy (`EnvPrefix` primary, `ServerCommandLine` fallback, switchable after G-1 B2), classification (Windows `C:\...` and Unix forms, case-insensitive), the `ActiveUser` parser (value compared with 0 in memory, never kept), `PlaySys` (the machine: processes, start `-silent`, `-applaunch`, `reg query`, signal a PID), `SteamGameProcess: GameProcess`, `SteamPlayAdapter: SteamPlayHost`. The real `PlaySys` lists processes and signals PIDs through `sysinfo` (already a dependency); starting Steam, `-applaunch` and `reg query` go through slice 1's command builder at merge (**seam**; until then they answer "not wired" and the adapter answers `notSetUp` before any of them is reached).
- `src-tauri/src/commands/steam_play.rs` (new): `play_steam_game(key)` emits L1-L3 as `pc-preparing`, `pc-prepared` at the end, then the existing `watch` (no window raise for Steam games, 6.4); the `SteamIssue` payload gets `logShown`. `launch.rs`: `watch` becomes `pub(crate)`. `main.rs`: one handler line; the adapter plugged in on macOS.
- UI: `ui/src/lib/steamPlay.js` (pure view logic: route, line → state, issue → card/toast, QXS wording, 1 s card delay), `ui/src/components/SteamWaitCard.svelte` (new), `api.launchGame` routes `steam:` keys, `quickExit.js`/`QuickExitCard.svelte` gain the Steam wording, the message variant and the Open Steam row, `DownloadBanner` ignores Steam lines, `store.play` maps Steam failures, `mock.js` routes `#steamplay=`, `scripts/ui-shots.steamplay.mjs` scenarios.
- No new crate, no stored format change, no new event; one new command as INTERFACE-SPEC 2.8 lists.

## 3. Order of work and estimate
1. Red: core unit tests, service tests, adapter tests, shell payload tests, UI tests, ui-shots registration tests (commit). 2. Core + service. 3. Adapter. 4. Shell. 5. UI + mock + ui-shots. 6. Scoped checks, clean-extract check, handoff. About one day.

## 4. Tests
Existing to run: `vuretro-core` (incl. `tests/service.rs`, `tests/architecture.rs`), `vuretro-library`, `src-tauri`, `ui` touched tests (`quickExit`, `QuickExitCard`, `launchcard`), `scripts/ui-shots.test.mjs`. New (red first): tech design 10 rows "Key", "Follow rules", "Service" (lock from Play to end incl. the wait, Steam alone no lock/no time, 10 min Steam + 30 min game = 30 min, launcher ends at 1 s and the game runs 20 min, Stop ends the game and not Steam, `game-exited` once, quick exit at 4 s with `game = steam:<appid>`, not-Ready lifts the lock), "Payloads" (issue JSON), adapter classification, `ActiveUser` parse, Stop by PID only, UI mapping of L1-L3/PF1-PF5/T12-T14/QXS1*.

## 5. Risks, points needing a spike
G-1 B2 (whether `ps` shows `WINEPREFIX`; Windows or Unix program path), B3 (time to Ready; whether `ActiveUser` is 0 during a tray start, which would show W2 early), B4 (`-applaunch` to a starting Steam). All live behind `ProcessMatch`, `LaunchOps` and `PlayLimits`, so they change the adapter, not the contracts.

## 6. Handoff conditions
Scoped checks green on a clean `git archive` extract of the head; `git status --porcelain` empty; seams listed for the merge with slices 1-2.
