---
id: TEST-DATA-SAFE-SAVES-1-r1
status: final
date: 2026-12-29
author-role: tester
sources: docs/01-business-analysis/spec/game-saves.md; docs/03-design/DATA-SAFE-SAVES-1/tech-design.md; docs/09-user-guide/TROUBLESHOOTING.md and USAGE.md (at 545b339)
links: docs/08-implementation/reports/engineer/2026-12-29-handoff-DATA-SAFE-SAVES-1.md; docs/04-wbs/context/DATA-SAFE-SAVES-1.md
---
Role: tester

# Test report: DATA-SAFE-SAVES-1 (E1 to E3), r1

- Code tested: `3080eb3`, on a clean `git archive` extract. Up to `545b339` only documents came on top; the guide was tested as it stands there. One Intel Mac, macOS, other builds running. Estimate 40 min, used about 30, no child agent.

## 1. Verdict: FAIL
**The code has no blocker or major defect. The guide has one (G1):** a player who follows it and has "Carry on where I left off" switched on gets the wrong save in place of the one put back. It takes a sentence or two to mend; no code has to change. r2 then needs only the guide steps again, if no code changes.

## 2. Checks
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| clippy `--all-targets -D warnings`: core, play, library, runner, test-core | run: clean |
| tests `core` | run: 131 (1 ignored), 4, 233 passed |
| tests `library` | run: 794 (24 ignored), 25 (1 ignored), 16, 16 passed |
| tests `play` | run: 123 passed |
| tests `runner` | run: 118 (4 ignored), `saves` 8, `stop` (R1) 5 passed |
| `src-tauri`: `cargo check`, tests | run: ok, 51 passed |
| `scripts/smoke.sh`, temporary `HOME` | run: ok |
| clippy of `src-tauri`; npm; ui-shots | skipped: no file changed there |
| full suite | skipped: not asked for (CD-006) |

The first run of clippy and tests did not count: my script passed the package list wrongly. The figures are of the second run.

## 3. Defects
| # | Severity | What |
|---|---|---|
| **G1** | **major** (guide) | TROUBLESHOOTING, "The game does not start because of its save": "you can put it back later". By then the new game has left a new `<game>.stateauto`. With carry on switched on the game goes on from that one and writes its save over the one that was put back |
| G2 | minor (guide) | "Get an earlier save back", step 5: "do the same with `<game>.srm.bak2`". After the try of step 6 there is a new `.stateauto` again, and a new `.srm`. A player who repeats only the renaming sees the save of the first try, and `.srm.bak2` is written over. Nothing is lost: step 3 made copies |
| C1 | minor (code) | A game whose file name has about 235 letters or more can no longer save: the temporary name is too long. It worked before. The title bar tells it. 225 works, 240 does not |
| T1 | minor (tests) | Two of my 17 breaks were not caught: an erased save written shorter than the memory at the start (04g), and the second copy replaced before the new first copy is whole (a full disk would then cost a copy) |
| **X1** | **outside this item, serious; also on main** | **Mega Drive, Master System and Game Gear: the runner crashes at the start of every game I tried** with the `genesis_plus_gx` core (x86_64, 51348f6) of `cores/offline` |

**G1, to repeat** (carry on switched on): save 3, close. Move `.srm` and `.stateauto` out. Play new, save 20, close. Put the old `.srm` back. Start: the game has 20, and a few seconds later `.srm` holds 20. Save 3 is then only in `.srm.bak`, where two more sessions that save push it out. With carry on switched off (the default) it works. Mend: say to move `<game>.stateauto` out again, and to keep a copy, before putting the save back. G2 needs the same: repeat steps 4 and 5, not only 5.

**X1, to repeat:** `vuretro-runner --headless-frames 60 --core genesis_plus_gx_libretro.dylib --rom <any .md>`: exit 139 in a release build. A debug build names the place: `crates/runner/src/frontend.rs:215`, a null pointer in `SET_DISK_CONTROL_INTERFACE`. With a check for null in my copy the core plays. This branch does not touch that file. Tried with three ROMs of my own; whether the core that the app downloads is the same build was not checked. Proposed: a row of its own, first in line.

## 4. What I did beyond the suite
**Bench** (scratch folder only): the real session and files with a made-up core whose states hold the save memory, as real ones do (the core of the repository leaves it out), and with memory that can change size, come late or go away.

- **Random kills, writing code alone:** 150 rows of 40 sessions, 13,113 saves, 763 kills between any two steps, 4,715 erasures, late memory, a core that writes the file itself, a small core, 0xFF tails. The file was always whole, the last or the one before; the newest good save was always in the file or a copy. The save from the start of a session lost its copy only in the cases that the spec names (a longer second copy stays; late memory; several erasures in one session).
- **Random kills, whole game:** 60 sessions in a row, 31 killed, 29 stopped. No save lost at Stop, none after a kill 4.3 s or more after saving, never a state beside a save that differs from it.
- **Real cores, my own small ROMs, no window:** `gambatte`, `mgba`, and `genesis_plus_gx` (with the check of X1). Save, Stop, start again; nothing played; killed 8 s after a save; carry on: all right. `genesis_plus_gx` keeps its pointer at 0 bytes: an erased save became 65,536 bytes of 0xFF, and stayed erased. The handoff had this from reading only.
- **Full disk,** small images, checked before each write, all detached and deleted. APFS, HFS+, ExFAT: told, the old save whole, written within 31 s once there was room, also right after a kill. FAT: files vanish when it is full, and they do so with a plain Python script too, so it is the Mac's FAT driver, not vuretro.
- **Other trouble:** read-only file, folder in the way, link, a copy that cannot be made: told, nothing good replaced, written when the cause was gone.
- **Cost** (release, load about 12), 128 KiB: write 4.0 ms median, 5.2 ms p95 (limit 16); a look without a change 5 us. 16 MiB: 21 ms, p95 56 ms. Stop took 0.01 to 0.05 s.
- **Broken on purpose:** 17 ways, 15 caught (T1).
- **The guide:** an earlier save back from `.bak`, and from `.bak2` with step 4 repeated; an older place through slot 10 with `F6` and `F7`; the present save stays in the copy. All work. What it says on carrying on after a close and after a crash is what the code does, Dreamcast and GameCube included.

**The gap between S14 and S15: low.** Shown: with copies 2 and 1 beside save 3, one short session moves 1 out. It costs one older copy, once; the newest save stays, and an ordinary session moves copies the same way. It needs a core that offers its memory late, and none is known.

## 5. Criteria
| Requirement | Result | By |
|---|---|---|
| 01a, 01b | pass | kills, full disks, suite |
| 02a, 02c, 02d, 02e | pass (02a: 4.0 s; 02c for 5 s, 10 minutes by the suite) | bench, real cores |
| 02b | pass | suite only (made-up clock) |
| 03a to 03e | pass | bench; 03c by the suite |
| 04a to 04i | pass; 04g has a test gap (T1) | bench, suite; 04g also with the real core |
| 05a, 05c, 05f | pass | suite (real runner and launcher) |
| 05b, 05d, 05e | pass | bench (05b); reading (05d); 05e: G1 is in the guide's part |
| 06a | pass | suite |
| 07a to 07i | pass | bench |
| 08a, 08c | pass; full screen and "one notice for ten" by the suite | bench, suite |
| 08b | unchanged | reading |
| 09a | pass | measured |
| 10a to 10k | pass | suite; 10b, 10f also on the bench |

## 6. Not verified
- No window, no app, no real game. No core that writes only at unload (Saturn, Neo Geo Pocket, Lynx): only the made-up one. No real Dreamcast or GameCube core.
- No power cut. Windows and Linux not compiled. arm64 not tried.
- A restore over a folder in use: read, not run.

**Only the user can try:** save in a real game, press Stop, start again, once each with a Neo Geo Pocket, Lynx or Saturn game; the title bar; and whether a Mega Drive game starts at all in the app (X1).

## 7. Risks to know
- A save file up to 10 s newer than the state is still carried over by the state (07f, as specified); the newer one is then in `.srm.bak`.
- A core whose memory shrinks in the middle of a session replaces a longer save made in that session without a copy; only the save from the start is kept. No such core is known.
- On a full disk the state can be set aside although the save then fails; it is kept as `.stateauto.old`.
