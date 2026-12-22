---
id: DEF-STEAM3-03
status: draft
date: 2026-12-22
author-role: tester
sources: crates/library/src/adapters/steam_play/matching.rs (`program_of`) at 61e1e1b; tech design 4.2 step 1
links: STEAM-1 slice 3; TEST-STEAM-1-S3-r1
---
Role: tester

# DEF-STEAM3-03 — A game whose program name starts with "wine" is not recognised as the game
- Severity: trivial   Priority (PM): P4 (proposed)
- Commit: 61e1e1b   Environment: as DEF-STEAM3-01   Frequency: always for such a name
- Found in: r1, extra case `tx_a_game_program_named_wine_something_is_the_game`   Owner: Engineer   Status: new

## 1. Steps to reproduce
`classify` of a process whose command line is `["C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta\WineryTycoon.exe"]`, with the install folder `.../common/dota 2 beta`.

## 2. Expected result
`Kind::Game`: the program is inside the install folder.

## 3. Actual result
`Kind::Other`. `program_of` treats any first argument whose file name starts with `wine` as a Wine loader and reads the second argument, which is absent here. Play would end with "did not start" after 180 s while the game runs.

## 4. Failing test / test to add
`tx_a_game_program_named_wine_something_is_the_game` (scratchpad extract `x-61e1e1b-extra`).

## 5. Notes on cause
Match the known loader names exactly (`wine`, `wine64`, `wine-preloader`, `wine64-preloader`, `wineloader`), or only names without `.exe`.
