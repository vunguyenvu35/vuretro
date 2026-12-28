---
id: SPEC-GAME-FRONT
status: review (criteria written on the TA's design, decided on recommendation, for the user's final review; not approved by the user; built, 2026-12-29, Tester PASS r1, merged 14be1c6; not tried with a real game; except the 10 minutes for Guilty Gear -Strive- in REQ-FRONT-04, which belong to WIN-41)
date: 2026-12-29
author-role: ba
sources: docs/04-wbs/backlog.md (RAISE-WRONG-WINE-1); docs/03-design/RAISE-WRONG-WINE-1/tech-design.md (f21d724, tests R1 to R8); docs/01-business-analysis/spec/keyfocus.md (REQ-KEYFOCUS-03, Q-03); BA read of src-tauri/src/front.rs and src-tauri/src/commands/launch.rs in this worktree, not run. No restricted reference source was read
links: RAISE-WRONG-WINE-1; STEAM-KEYFOCUS-1; WIN-41; docs/02-architecture/adr/ADR-011-steam-process-tie-by-wine-server-dir.md; docs/01-business-analysis/spec/pc-game-window.md
---
# After Play, only the game that was started comes to the front

**Problem (observation, read in the code; never seen on a screen).** After every start of a game, vuretro brings the first Wine program with a Dock icon to the front. If Steam's window is open, that can be Steam, and Steam's window can be moved or made as big as the screen. It happens after a console game too, which has no Wine window at all.

**Words.** *The game's Windows* is the Wine prefix of the game that was just started. *Proven* means that the process is tied to that prefix by the files it has open (ADR-011), not by its name or its place on the disk. *Raise* means: bring to the front.

## Requirements
macOS only. Nothing changes on Windows and Linux. "(try)" is the user's own try on a real game; agents start no Wine or Steam for it.

| ID | Criterion | Test |
|---|---|---|
| REQ-FRONT-01 | **Only the game's own program.** Given a Windows game was started from the PC library, When vuretro raises, centres or zooms a window, Then it belongs to a program that is proven to be of that game's Windows. Without the proof vuretro does nothing to any window | R1, R3, R6, R7 |
| REQ-FRONT-02 | **Steam's window beside it.** Given Steam's window is open and vuretro is in front, When a Windows game is started, Then vuretro raises the game and does not raise, move or resize Steam's window, whichever of the two is older. The same for the window of another Windows game | R1, R2, R3; (try) |
| REQ-FRONT-03 | **A console game.** Given a console game, a native game or a demo is started, also with Steam's window open, Then vuretro looks for no Wine program and raises none | R4, R6; (try) |
| REQ-FRONT-04 | **The proof takes time.** Given the game's program is there but not proven yet, Then vuretro looks again every half second, for 60 s to raise it and for 90 s to zoom it, and raises nothing else meanwhile. For Guilty Gear -Strive- the wait to place its window is 10 minutes (REQ-WIN-02, with WIN-41) | R2, R5, R7; W7 |
| REQ-FRONT-05 | **The proof never succeeds.** Given 60 s have passed without the proof, Then the game goes on running and vuretro does not raise it. If the game does not take the front by itself, it stays behind vuretro's window until the person clicks its Dock icon. Without the proof, a window that is too big, or that should be centred, stays as the game made it. No message shows on the screen. One line in the game's `logs/native.log` says it: `[vuretro] after 60 s no window was proven to be this game's, so none was brought to the front`. The line is not written when a game was raised, when the person was in another program, when another game was started meanwhile, when the game ended within the 60 s, or for a console game. `TROUBLESHOOTING.md` says what to do | R2 (nothing is raised without the proof); R8 (the line; for a game that ended, R8 covers the rule and the two places in the code are read); R4 (a console game starts no search); the guide by reading. What the person then sees: not tested |
| REQ-FRONT-06 | **The person has moved on.** Given another program is in front when the game's window appears, Then vuretro raises nothing (as today, REQ-KEYFOCUS-03) | R5 |

## Limits
- Steam can still come to the front by itself while a Windows game starts, because vuretro lets every Wine program take the front in that time. The user accepted this (keyfocus, Q-03). REQ-FRONT-02 is about what vuretro does.
- If a window of an earlier run of the same game is still open, it may be the one that is raised.
- A game started with Play through Steam is not raised by vuretro, before and after this item.
- If the game takes the front by itself before vuretro looks, vuretro stops there, and the window is not centred by the raise. This is older than this item (design, section 7); the PM logs it as a row of its own.

## Architecture
No contract, stored format or dependency changes, and no new macOS permission. No ADR (the TA's ruling, design section 2).

## For the user's final review
| Choice taken on recommendation | The other way |
|---|---|
| Without the proof the game is not raised; only the log and the guide say so, not the screen (REQ-FRONT-05) | Raise the most likely Wine program after all, which can be Steam again; or a message on the screen to click the Dock icon |

## Not verified
The BA ran nothing. The fault was never seen, so the backlog's "reproduced before the fix" is met only by the tests that are red before it. That the proof works on both engines was seen by the team of PC-HANDOFF-1, not with this item. How often it does not succeed is not known.

From the Engineer's handoff r1 (docs/08-implementation/reports/engineer/2026-12-29-handoff-RAISE-WRONG-WINE-1.md; its checks are not a PASS):
- No real game, Steam or Wine was started. Not seen: the game coming to the front with Steam's window open, a console game keeping the front, the zoom with Steam open. These are the user's tries. The tries include one D3DMetal game, because the proof was not seen with one, and a look at the window's frame: a game that takes the front by itself before it is proven is not centred or fitted (design, section 9).
- No test runs the macOS calls that read the app in front and the list of apps and that bring the game forward by its process number; they only compile.
- How long the proof takes on a real game was not measured.
- That the start of a game hands over the right prefix was read in the code, not tested.
- The log line of REQ-FRONT-05 could land in the log of the next game. Correction C3 of the design closes this, but for the instant between the end of the game and the moment vuretro counts it.
- The changed stand-ins for Windows and Linux were not compiled there.
- Closed 2026-12-29 (TA, design section 9, C3): a game that ended within the 60 s gets no log line; REQ-FRONT-05 now says so. The build of handoff r1 (58cd833) still wrote it; C3 is in the code since dea9cf6, before the test and the merge.
