---
id: SDP-STEAM-1-slice2
status: draft
date: 2026-12-22
author-role: engineer
sources: docs/01-business-analysis/spec/steam.md (REQ-STEAM-12, -13); docs/03-design/STEAM-1/tech-design.md (sections 1, 5, 7.1-7.5, 10, 12); ADR-010; docs/02-architecture/INTERFACE-SPEC.md 2.8; docs/02-architecture/DATA-DICTIONARY.md (sections 1, 3, 10, 12.6); docs/03-design/STEAM-1/screen-spec.md (2.5, 2.6, 7 SL1-SL3, U1, T2, T3, T3b, T10, 9.1 VST-55..62b); docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md (Q-21)
links: STEAM-1 (docs/04-wbs/backlog.md); CD-029; branch feature/STEAM-1-slice2-library
---
Role: engineer

# Implementation plan — STEAM-1 slice 2, Steam games in the library   Branch: feature/STEAM-1-slice2-library

Built in parallel with slice 1 (setup) and slice 3 (Play), from `main` at c0e7190; merged only after G-1 and after slice 1 (stakeholder, 2026-12-22).

## 1. Scope: requirements, rules, ADRs, screens
- REQ-STEAM-12 (listing, titles, not-games hidden, updating game not playable), REQ-STEAM-13 (Uninstall in Steam, play time kept, nothing deleted by vuretro).
- TD 5.1-5.4 (manifest reader, rules, `steam:<appid>` keys, covers, detection), 7.1 `steam_uninstall_game`, 7.2 `steam-games-changed`; ADR-010 (K1).
- Screen spec 2.5, 2.6, SL1-SL3, U1, T2, T3/T3b, T10; VST-55..62b.

## 2. Approach
- `vuretro-core`, new `steam_library.rs` (pure): key format/parse, `SteamGame`, `SteamEntry`, the `StateFlags` rule, the not-a-game name rule, `steam_views` (GameView rows of Steam games). A separate file from slice 1's `steam.rs` to keep the merge additive.
- `vuretro-core`, `ports.rs`: trait `SteamLibrary` (`games`, `games_stamp`, `uninstall`), every method with a "no Steam" default. Seam: on merge with slice 1 these three methods are the ones TD 7.3 puts on `SteamHost`; the adapter implements both.
- `vuretro-core`, `model.rs`: `GameView.source`, `GameView.steam` (additive, TD 5.4). `service.rs`: `overview()` merges Steam games (Windows system only, sidebar count included), `remove_one` refuses `steam:` keys; new `service/steam_library.rs`: `with_steam_library`, `steam_uninstall_game`, `steam_games_tick`, `steam_game_dir`.
- `vuretro-library`, new `adapters/steam/{mod.rs, vdf.rs, library.rs}`: KeyValues text reader (64 levels, 1 MiB), library folders through `dosdevices`, manifests, `steam_hidden.json`, `SteamLibraryAdapter`. Uninstall needs slice 1's command builder: injected as a closure; until slice 1 lands it answers `other` (marked SEAM).
- `src-tauri`: `steam_uninstall_game` command, a small watcher thread for `steam-games-changed` (SEAM: slice 1's supervisor tick calls `steam_games_tick` instead), `reveal_path` maps a `steam:` key to the game's folder.
- UI: `lib/steamGames.js` (pure: source words, U1 lock, menu, new-game toasts), `gameMenu.js` Steam branch, `homeInfo.captionLine`, Library sub-line, details line and buttons, `api.js` calls, `mock.js` Steam games and `#steam=games` route, ui-shots scenarios.
- IPC: only what INTERFACE-SPEC 2.8 lists. Stored formats: none changed (`library.json` keys `steam:<appid>`, no migration). Uninstall errors use the `SteamIssue` wire shape `{kind, log, logShown}` through a local type (SEAM: replaced by slice 1's `SteamIssue`).

## 3. Order of work and estimate
1. Red tests (core, library, src-tauri, UI), one commit. 2. Core. 3. Adapter. 4. Shell. 5. UI + mock + ui-shots. 6. Checks, PRO-34, handoff. About one day.

## 4. Tests
- Existing: `vuretro-core`, `vuretro-library`, `src-tauri` suites; `gameMenu*.test.js`, `homeInfo.test.js`, `library.test.js`, `scripts/ui-shots.test.mjs`.
- New (red first): key round trip and rejects; `StateFlags` rule; name rule; `steam_views` (titles, custom name, blocked, Windows off); overview merge and count; `remove_one` refuses a Steam key; uninstall issues the request and deletes nothing, `notInstalled`, `busy` while the game plays; tick fires on stamp change; cover keying; VDF parser (escapes, comments, depth cap, size cap, malformed); manifests fixture (N + updating + first download + 228980 + Dedicated Server + mismatched appid + duplicate in two libraries + hostile `installdir` + symlinked manifest + oversize); library folders mapping (outside prefix skipped); UI pure helpers and menus.

## 5. Risks
- The manifest format, `StateFlags` and the hidden IDs are documentation (DE Q-21) until G-1 B0; fixtures are hand-written and marked to be replaced.
- Merge with slice 1: `adapters/steam/mod.rs`, `adapters/mod.rs`, `ports.rs`, `service.rs`, `api.js`, `mock.js` are touched by both; the steps are in the handoff.

## 6. Handoff conditions
fmt, clippy `-D warnings` and tests of `vuretro-core`, `vuretro-library`, `src-tauri`; touched UI tests; `npm run build`; ui-shots of the new scenarios; PRO-34 on a clean `git archive` extract.
