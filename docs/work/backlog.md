---
id: BACKLOG
status: approved
date: 2026-12-07
author-role: pm
sources: work of 2026-12-07 with the user
links: docs/work/process.md
---
# Backlog

States: New → Triaged → Ready → Selected → In progress → Awaiting test → Done (side states: Blocked, Cancelled). Only items in **Selected** are worked on; the user sets the priority and may reorder.

| ID | Description | Type | Level | Acceptance criteria | State |
|---|---|---|---|---|---|
| STO-01 | Disk space page in Settings: what each game, engine, system takes; clean what is made again (engine copies, Windows templates, logs); engine copies are taken away by themselves when nothing uses them | feature | 2 | The page lists the data folder by group with sizes; "Clean" frees engine copies/templates/logs and nothing else; a name outside the list is refused; the copies of a running game's engine are not lost; tests for the report and the clean | Done: PASS in test report r2 (docs/work/reports/2026-12-07-test-report-STO-01-r2.md); DEF-004 fixed by the Engineer after the report (needle with `/`, `ps` failure refuses), checked by the tests only; the page was never seen in a window |
| GPT-01 | The card "Game Porting Toolkit / D3DMetal (Apple)" in the PC wizard has a design error (the user reported it; no screenshot yet) | defect | 1 | The card looks right next to the other fields of the wizard (spacing, layout, wording); the user confirms | Selected (needs the user's screenshot or description) |
| DOC-01 | docs/guide/PC-INSTALL.md: a section on known fixes per game (`game_fixes.json`) and on engine copies | change | 0 | The section exists, matches the code, lists how to add a game | Ready |
| SND-02 | When a run of a game logs many `Probable buffer underrun` lines, tell the person the sound stutters and to turn off reverb / 3D sound in the game | feature | 2 | A run's log is kept; with N underruns the app shows the hint once per game; test with a sample log | New |
| WIN-03 | The window size of a game that draws with DXMT follows the screen (now fixed 1280×800 in `pe_info.rs`) | change | 1 | Size comes from the display minus the menu bar; test with a sample profiler text; the user checks a real game | New (low: the lag was the reverb, not the size) |
| REN-04 | Switching the renderer of an installed game puts back the Wine DLLs that the previous renderer replaced (known: DXMT left its `dxgi.dll`) | defect | 2 | Switching dxmt → dxvk → wined3d and back leaves a game that starts; test with a fake prefix | New |
| DEP-05 | Detect what a game needs (DirectX 9 runtime, Visual C++) from the imports of its program, and offer it | feature | 2 | A PE with `d3dx9_43.dll` gets directx9; one with `msvcp140.dll` gets vcrun; tests on sample PEs | New |
| INS-06 | Warn at install when files of the game are zero bytes (broken archive) | change | 1 | A game folder with empty files shows a warning naming them | New |
| GFX-09 | NFS Most Wanted 2012 (DXMT): on the first load the game's window has no title bar (the three buttons of the Mac) until the person goes to another app and back. Measured with the harness, outside the app: the window is `x=0 y=33 1024×768` of layer 3 (floating), as high as the picture, still so 8 s later | defect | 1 | On the first load the window has its title bar without switching apps; the user checks with the real game from the app | Awaiting test: fix written in `front.rs` (`give_frame`: once the game has the front the app takes it for 350 ms and hands it back); not seen working, needs the user's try |
| POS-10 | The window of a Wine game opens in the middle of the screen, not in the top left corner | change | 1 | A window that opens at the left edge under the menu bar is moved to the middle (in `front.rs`, `center_window`, after the frame is put on); a window the person moved, or one that does not fit, is not touched; the user checks with the real game | Awaiting test: written, builds, clippy clean; not seen working; needs the permission of Accessibility: macOS is asked once (file `accessibility-asked` in the app's data folder), the window is moved from the next start on; not seen working |
| SET-13 | Settings split into six tabs; the data of vuretro has its own tab (Display, Gameplay, Sound, Data, Shortcuts, Help) | feature | 2 | `spec/settings-layout.md` | Merged to main (2ea5b59) after PASS (static) in docs/work/reports/2026-12-07-test-report-SET-13-r1.md; the cases that need a look at the page (REQ-SET-04 and the `Look` ones) are NOT verified: awaiting the user's look, and a mockup to compare with (see DES-16) |
| SET-14 | In the Data tab, show the path of the data folder with an "Open folder" button | feature | 1 | The path is shown and the button opens it in the Finder/Explorer/file manager; needs a backend command (ADR) | New (split from SET-13) |
| SET-15 | Follow-ups of SET-13: DEF-009 (orphan bullet in USAGE.md section 8, README says Help and support), DEF-011 (scoped editor note says Sound stays general), decide whether 'Follow … again' resets only the open tab, aria-controls of unselected tabs, gamepad quirk on the last tab (gamepadNav.js) | defect | 1 | Each DEF closed with a Tester check | New |
| SET-16 | DEF-010: put 'Data and backup…' also in the native menu bar (`menu.rs`, `view-data` in `handleMenu`), as the spec's REQ-SET-15 said; now it is only in the sidebar add-games menu | change | 1 | The item is in the menu bar and opens Settings on Data | New (the user decides if wanted) |
| DES-16 | UI items must have a design the Tester can compare with (a mockup or screen spec, and a way to see the real page: a headless render of the built UI with the mock backend) before step 3; make it a gate in the process | process | 1 | `docs/work/process.md` says it; SET-13 gets a mockup and a rendered check | Selected (the user raised it) |
| TST-08 | Test `frontend::env_tests::other_threads_do_not_count_as_nested` failed once in 5 runs (thread timing), found by the Tester | defect | 1 | The test passes 50 runs in a row | New |
| DOC-11 | Root instructions for every agent are in `AGENT.md`; `CLAUDE.md` only points to it (`@AGENT.md`) | change | 0 | No other mention of CLAUDE.md; links resolve; AGENT.md unchanged but for the name | Done: PASS in docs/work/reports/2026-12-07-test-report-AGENT-rename-r1.md (that Claude Code loads the import was not run: needs a new session) |
| DOC-12 | After the Tester's PASS the PM commits and pushes by itself (the user's standing instruction); AGENT.md and process.md say so | change | 0 | Both files say it, with PASS first, no force push and CI watched; no rule left that says to push only when asked; no other change | Done: PASS in docs/work/reports/2026-12-07-test-report-DOC-12-r2.md (r1 FAIL, DEF-008 closed); follow-up not done: align `.claude/agents/pm.md` with AGENT.md (it says merge, not push and CI) |
| DEF-012 | A Windows game that came as an archive or a disc image is removed from the library but its folder `native/pc/<id>` (Windows, files, 1.1 GB for megaman-x8) stays, and Settings > Data still lists it (found by the user) | defect | 1 | Removing any Windows game deletes its folder; a failure is told; spec `spec/pc-game-removal.md`; leftover folders of already removed games: decision Q2 | Fix on branch worktree-agent-a64a65d65f1cd9e1d, awaiting the Tester (handoff docs/work/reports/2026-12-07-handoff-DEF-012-r1.md); open questions Q1 (saves), Q2 (leftovers) for the user |
| REL-07 | Push the commits of 2026-12-07 | release | 0 | Pushed; CI green | Cancelled: covered by the standing instruction (DOC-12); pushes follow the Tester's PASS |

## Decisions waiting for the user
None.

## Done today (2026-12-07), for the trail
DXMT engine copy, DXVK full release, window as virtual desktop, known fixes per game (NFS Most Wanted 2012 reverb), serde_json update (RUSTSEC-2026-0649/0650); CI and Audit green on 174b330.
