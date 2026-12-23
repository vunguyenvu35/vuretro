---
id: DEF-STEAM3-07
status: new
date: 2026-12-23
author-role: tester
sources: STEAM-1 slice 3 r9 (head bffab5c; app bundle built from 1d60646, x86_64 under Rosetta); tech design STEAM-1 section 9
links: docs/05-quality/reports/tester/2026-12-23-test-steam1-slice3-r9.md
---
Role: tester

# DEF-STEAM3-07: while a Steam game runs, vuretro used 1.07 % of one core (budget ≤ 1 %)

- Severity: minor. Nothing the person sees; the budget is in tech design 9, "over 1 % of a core, that is stop-and-report".   Priority (PM): to set
- Commit: bffab5c (app bundle from 1d60646, the same product code), x86_64 under Rosetta, Apple Silicon.   Frequency: 1 of 1 full 60 s window measured.
- Found in: STEAM-1 slice 3 r9, Part B, Play 3 (warm).   Owner: Engineer / TA   Status: new

## 1. Steps to reproduce
1. Play Pentasma Free through vuretro, with Steam already running (warm).
2. While the game runs, read the app process's cumulative CPU time (`ps -o time= -p <vuretro pid>`) at the start of the window, then every 2 s while the game process exists, for 60 s.
3. Divide the CPU seconds by the wall seconds.

## 2. Expected result
At most 1 % of one core while a Steam game runs: one probe every 2 s, at most 20 ms each, no `reg query` (tech design 9).

## 3. Actual result
- Play 3: 0.64 s of CPU in 60 s, which is 1.07 %.
- The app logged 68 process probes in about 135 s (one per 2 s); the slowest took 36 ms.
- Play 2 (a 20 s window cut by the game's exit) gave 1.55 % including the end handling. Its samples while the game ran were 0.0 %, 1.6 % and 0.0 %.
- The measurement resolution is 0.01 s of CPU, about 0.02 points over 60 s.

## 4. Test to add / what would settle it
- Re-measure on an arm64 build, which tech design 9 asks for before stop-and-report, and over a longer window (5 min).
- If it stays over 1 %, break the cost down: the Play follow probe, the supervisor's own tick, and the page.
- Possible levers, for the TA: one shared process look per tick, instead of a separate look by the follow and by the supervisor; fewer `sysinfo` refreshes per look.

## 5. Notes
At about 10 ms per warm probe, one probe every 2 s is already about 0.5 % of a core. A second look per 2 s, or the page's own work, reaches 1 %. This is inferred from the code and the timings, not measured per part.
