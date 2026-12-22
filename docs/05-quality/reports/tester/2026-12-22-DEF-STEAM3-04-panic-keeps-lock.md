---
id: DEF-STEAM3-04
status: draft
date: 2026-12-22
author-role: tester
sources: crates/core/src/service.rs `App::begin` (the playing slot) and crates/core/src/service/steam_play.rs at 61e1e1b; src-tauri/src/commands/steam_play.rs (`blocking` maps a panic to `other`); test plan 3.3 L1 ("the lock lifts on each exit path ... a panic in the adapter")
links: STEAM-1 slice 3; TEST-STEAM-1-S3-r1
---
Role: tester

# DEF-STEAM3-04 — A panic in the Steam adapter while Play waits leaves the playing slot taken until the app restarts
- Severity: minor (it needs a bug that panics; the root is the shared `begin`, which predates this slice)   Priority (PM): P3 (proposed; the PM decides whether it belongs to STEAM-1 or to a backlog item for `begin`)
- Commit: 61e1e1b   Environment: as DEF-STEAM3-01   Frequency: always after such a panic
- Found in: r1, extra case `tx_a_panic_in_the_adapter_does_not_keep_the_lock`   Owner: Engineer   Status: new

## 1. Steps to reproduce
1. Use an `App` with a `SteamPlayHost` whose `launch` panics. `can_play` is Ok and `game` returns an installed game.
2. Call `play_steam_game("steam:570")` inside `catch_unwind`. In the app, the Tauri `blocking` task catches the panic and the page gets `other`.
3. Call `stop_game()`.

## 2. Expected result
Test plan L1: the lock lifts on every exit path, including a panic in the adapter. Play of any game should work again.

## 3. Actual result
`stop_game()` returns `true`: the slot is still taken. Every later Play of any game is refused with "Dota 2 is already open…" (or `busy` for a Steam game). Stop sets a flag that nothing reads. Only an app restart clears it. The same holds for `launch_game` if a runner panics in `begin`'s spawn closure. With Steam the closure runs far longer, because the waits last up to about 16 minutes.

## 4. Failing test / test to add
`tx_a_panic_in_the_adapter_does_not_keep_the_lock` (scratchpad extract `x-61e1e1b-extra`, `crates/core/tests/steam_play/service.rs`).

## 5. Notes on cause
`begin` frees the slot on `Err` but not on unwind. A drop guard that frees the slot, and `forget_open` for Steam, would cover both paths.
