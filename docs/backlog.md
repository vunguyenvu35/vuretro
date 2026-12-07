---
id: BACKLOG
status: approved
date: 2026-12-07
author-role: pm
sources: work of 2026-12-07 with the user
links: docs/process.md
---
# Backlog

States: New → Triaged → Ready → Selected → In progress → Awaiting test → Done (side states: Blocked, Cancelled). Only items in **Selected** are worked on; the user sets the priority and may reorder.

| ID | Description | Type | Level | Acceptance criteria | State |
|---|---|---|---|---|---|
| STO-01 | Disk space page in Settings: what each game, engine, system takes; clean what is made again (engine copies, Windows templates, logs); engine copies are taken away by themselves when nothing uses them | feature | 2 | The page lists the data folder by group with sizes; "Clean" frees engine copies/templates/logs and nothing else; a name outside the list is refused; the copies of a running game's engine are not lost; tests for the report and the clean | Done: PASS in test report r2 (docs/reports/2026-12-07-test-report-STO-01-r2.md); DEF-004 fixed by the Engineer after the report (needle with `/`, `ps` failure refuses), checked by the tests only; the page was never seen in a window |
| GPT-01 | The card "Game Porting Toolkit / D3DMetal (Apple)" in the PC wizard has a design error (the user reported it; no screenshot yet) | defect | 1 | The card looks right next to the other fields of the wizard (spacing, layout, wording); the user confirms | Selected (needs the user's screenshot or description) |
| DOC-01 | docs/PC-INSTALL.md: a section on known fixes per game (`game_fixes.json`) and on engine copies | change | 0 | The section exists, matches the code, lists how to add a game | Ready |
| SND-02 | When a run of a game logs many `Probable buffer underrun` lines, tell the person the sound stutters and to turn off reverb / 3D sound in the game | feature | 2 | A run's log is kept; with N underruns the app shows the hint once per game; test with a sample log | New |
| WIN-03 | The window size of a game that draws with DXMT follows the screen (now fixed 1280×800 in `pe_info.rs`) | change | 1 | Size comes from the display minus the menu bar; test with a sample profiler text; the user checks a real game | New (low: the lag was the reverb, not the size) |
| REN-04 | Switching the renderer of an installed game puts back the Wine DLLs that the previous renderer replaced (known: DXMT left its `dxgi.dll`) | defect | 2 | Switching dxmt → dxvk → wined3d and back leaves a game that starts; test with a fake prefix | New |
| DEP-05 | Detect what a game needs (DirectX 9 runtime, Visual C++) from the imports of its program, and offer it | feature | 2 | A PE with `d3dx9_43.dll` gets directx9; one with `msvcp140.dll` gets vcrun; tests on sample PEs | New |
| INS-06 | Warn at install when files of the game are zero bytes (broken archive) | change | 1 | A game folder with empty files shows a warning naming them | New |
| TST-08 | Test `frontend::env_tests::other_threads_do_not_count_as_nested` failed once in 5 runs (thread timing), found by the Tester | defect | 1 | The test passes 50 runs in a row | New |
| REL-07 | Push the commits of 2026-12-07 after 174b330 | release | 0 | The user asks; CI green | Waiting for the user |

## Decisions waiting for the user
None.

## Done today (2026-12-07), for the trail
DXMT engine copy, DXVK full release, window as virtual desktop, known fixes per game (NFS Most Wanted 2012 reverb), serde_json update (RUSTSEC-2026-0649/0650); CI and Audit green on 174b330.
