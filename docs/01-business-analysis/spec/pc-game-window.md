---
id: SPEC-PC-WINDOW
status: draft (built in part: per the backlog row WIN-41, partly merged 2026-12-10 with Tester PASS for the scoped code checks only; centring not built; CD-014 Q2 open; not approved)
date: 2026-12-23
author-role: ba
sources: DOCREF-SPECFIX-1 of 2026-12-23 (status note, REQ-WIN-12 corrected per C-05 of docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md, Q-07, Q-08, DR-WIN prefix note, proposed priorities; no requirement meaning changed); backlog WIN-41; user request 2026-12-10 (user decision); CD-014 (open); docs/09-user-guide/PC-INSTALL.md; crates/core/src/pcprofile.rs (WINDOW_MODES frame/desktop/zoom); crates/library/src/adapters/wine_installer.rs `spec` (~534-568) and `Launch.zoom` (~444-469); crates/core/src/service.rs ~1790 (zoom of the window by the app); observation by the user of GGST (top-left, jump to centre, back)
links: WIN-41, CD-014 (docs/06-governance/decisions/CD-014.md)
---
# The window of a Windows game: centred, with a title bar and three buttons

Status draft. Nothing here is approved; the user approves.

## Today (documentation, code read; not run on screen)
- Window modes of a profile/recipe: `frame` (own window by cnc-ddraw), `desktop` (Wine virtual desktop `wine explorer /desktop=Game,<size>`, no title bar, deliberate), `zoom` (own window of the game that the app makes as big as the screen).
- GGST (UE4, DXMT, desktop 1280x800) was seen at the top-left, then the centre, then the corner again (user observation). The cause is not known (hypothesis, Q-03). GGST has no entry in `pc_games.json` today.

## Pending decisions (CD-014, do not decide here)
- **Scope (CD-014 Q1)**: A = GGST only; B = every game in desktop mode; C = every PC game with a per-game override. Until answered, the safe assumption is A. Requirements are written for "the games in scope"; under A that is GGST alone.
- **Zoom button (CD-014 Q2)**: A = zoom does nothing useful (window stays its fixed size); B = zoom goes full screen and back. Until answered: REQ-WIN-07 is `pending`.

## Requirements
| ID | Requirement | Source | Acceptance criterion |
|---|---|---|---|
| REQ-WIN-01 | A game in scope opens in a window that has a normal macOS title bar with close, minimise and zoom buttons. | user request | Given a game in scope, When it starts, Then the three buttons are visible on the window's title bar. |
| REQ-WIN-02 | The window opens centred on the display it appears on, within the area below the menu bar (and clear of the Dock). | user request | Given a main display, When the window first appears, Then its centre is within 10 px of the centre of the usable area (display minus menu bar and Dock), and all of the window including its title bar is on screen. |
| REQ-WIN-03 | No jump: from the first visible frame until the game closes, the window does not move unless the person drags it. | user observation (GGST) | Given a run of 60 s from start, When the screen is watched or a screen recording is looked at, Then the window never shows at the top-left, never moves to another place on its own, and the position at 5 s equals the position at 60 s. |
| REQ-WIN-04 | The window size is the game's configured size (`size` of the profile or recipe, GGST: 1280x800), and the picture fills the window content area (title bar excluded) without black bars or cropping beyond what the game does itself. | docs (size field) | Given size 1280x800, When the game runs, Then the content area is 1280x800 points and the title bar is on top of it, not over the picture. If the usable area is smaller than the window, the window is made to fit (hypothesis, Q-04). |
| REQ-WIN-05 | Close button: asks the game to quit like closing the game's window in Windows; the game and its Wine processes end and vuretro returns to the library. | user request | Given a running game, When close is pressed, Then within 10 s no process of that game's Wine is left and the library is shown. |
| REQ-WIN-06 | Minimise button: the window goes to the Dock and the game keeps running or pauses as it does today when its window is hidden; restoring it gives back the same position and size with the game working. | user request | Given a running game, When minimise then restore, Then the window is where it was, the picture is drawn, and input works. |
| REQ-WIN-07 | Zoom button (pending CD-014 Q2). A: it does not break the game (no crash, no black window, size unchanged or a harmless result). B: it makes the game full screen and a second press returns to the size and position of REQ-WIN-02. | CD-014 Q2 | A: Given zoom pressed, Then the game keeps running and drawing. B: Given zoom pressed, Then the game fills the display, draws correctly, input works; pressing again restores the earlier size and place. |
| REQ-WIN-08 | The keyboard and the gamepad work in the game as before, and the keyboard focus is in the game when it appears and after minimise/restore, after a click on the title bar, and after zoom. | user request | Given the window shown, When a gamepad button and a key are pressed without a click, Then the game reacts to both; the same after each button of the title bar has been used. |
| REQ-WIN-09 | Games not in scope are unchanged: same arguments to Wine, same window, same position (NFS and every other recipe, every `frame` and `zoom` game). | CD-014 | Given the launch command and window mode of any game not in scope, When compared before and after the change, Then they are identical (an automatic test per existing recipe) and NFS looks and runs as before on a real run. |
| REQ-WIN-10 | The mode is chosen per profile/recipe through the `window` setting (a new value, name chosen by the TA), so the wizard and `profile.json` can state it; an unknown value is refused with a message, as the existing values are. | existing profile rules | Given `window` set to the new value, Then it is accepted and shown in the wizard's Advanced step (if the Designer needs a change there, it is a screen spec); an invalid value is refused. |
| REQ-WIN-11 | The window rules are only for macOS/Wine; on Windows and Linux nothing changes. | PC-INSTALL (Wine is for macOS and Linux); conflicts with SRS section 5 and C-02 (Wine on Linux out of scope): open question Q-08, not decided here | Given the CI on Windows, Then no test or behaviour changes there. |

## Data and docs (REQ-WIN-12)
- The recipe goes in `crates/library/data/pc_games.json` (it holds `window`, `renderer`, `size`, `screen`; matched by game). `game_fixes.json` is for Rosetta fixes of Windows games run through Wine (library and wizard games); it is not used for this item because it holds ini settings, not window modes. (Corrected 2026-12-23 from correction C-05 of the TA report docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md, read from the code on `main`; the earlier text said "for Rosetta fixes of native macOS games, not Wine games", which was wrong. The conclusion, not used here, is unchanged.)
- What was built differs from the first plan (backlog row WIN-41, 2026-12-10): GGST is listed in `crates/library/data/game_windows.json` and starts in a window of its own without the Wine virtual desktop; the PC-INSTALL.md note is not written yet.
- Acceptance criteria for REQ-WIN-12: none are written yet (open question Q-07). Not invented here.
- Docs: a note in `docs/09-user-guide/PC-INSTALL.md` (the new window mode, which game uses it); an entry in the backlog on completion. The recipe is recorded only after the Tester's PASS of the real run (user's order: fix first, then record).

## Acceptance test on a real GGST run (the user must look at the screen)
Needs: GGST owned and installed by the user, the DXMT engine, a gamepad. The Tester starts it and asks the user to look; the Tester cannot see the window by itself (a screenshot and recording help, the user confirms).
1. Press Play. Window shows with title bar and three buttons (REQ-WIN-01).
2. It is centred under the menu bar and does not appear at the corner at any time for 60 s (REQ-WIN-02, 03).
3. Move a gamepad stick and press a key: the game reacts without clicking (REQ-WIN-08).
4. Click the title bar, then the game: input still works.
5. Minimise, restore: same place, input works (REQ-WIN-06).
6. Zoom: per CD-014 Q2 (REQ-WIN-07).
7. Close: game ends, no Wine process left (REQ-WIN-05).
8. Repeat the start 3 times: same place each time.
9. Non-regression on a real NFS run: looks and behaves as before (REQ-WIN-09).

## Cannot be verified without the real game
Position over time and the jump (the cause is unknown); whether UE4/DXMT accepts a resize or full screen (zoom, REQ-WIN-07 B); whether focus and gamepad survive title-bar clicks; behaviour with an external or second display; the unexplained start failure of GGST (logged in the backlog; it can hide all of the above). Automatic tests can only check the arguments and the mode choice (REQ-WIN-09, 10).

## Open questions
| ID | Question | Owner |
|---|---|---|
| Q-01 | Scope: CD-014 Q1 (A, B, C). | user via PM |
| Q-02 | Zoom button: CD-014 Q2 (A, B). | user via PM |
| Q-03 | Cause of the top-left/jump (hypothesis: Wine's virtual desktop window is placed by macOS before Wine's own move; hypothesis, not observed in logs). Ask the domain expert: does a `wine explorer` desktop always have no title bar on the Mac driver, and which Wine/engine setting gives a framed, centred window without a virtual desktop? | domain expert |
| Q-04 | If the display is smaller than the game size: shrink the window, or let it go beyond? (suggest shrink; user decision) | user via PM |
| Q-05 | Architecture: this adds a window mode inside the existing `window` setting and `spec` function; no new component and no new crate boundary, so the architecture does not change (the TA confirms; if the centring needs the app to place the window as `zoom` does today, it uses the same path). | TA |
| Q-06 | Domain rules about Wine/macOS windows (hypothesis until the domain expert answers; IDs DR-WIN-01.. to be recorded in the domain expert's report): what a Wine window on the Mac driver does at start; whether the title bar belongs to macOS or Wine. The prefix `DR-WIN-` is reserved for this spec (2026-12-23, DOCREF-SPECFIX-1: `DR-` prefixes are unique per spec: `DR-UI09-` in ui-09-home.md, `DR-LOCK-` in play-lock.md); no DR-WIN rule is recorded yet. | domain expert |
| Q-07 | (Added 2026-12-23, DOCREF-SPECFIX-1.) REQ-WIN-12 (data and docs) has no acceptance criterion, and REQ-WIN-07 waits for CD-014 Q2. What check closes REQ-WIN-12 now that the built path uses `game_windows.json` rather than a `pc_games.json` recipe (backlog WIN-41): a named data entry, a PC-INSTALL.md note, or both? Hypothesis; source: observation of this file and the WIN-41 row. | BA with the PM (the criterion), TA (which data file is the record); stakeholder only for CD-014 Q2 |
| Q-08 | (Added 2026-12-23, DOCREF-SPECFIX-1.) REQ-WIN-11 cites PC-INSTALL ("Wine is for macOS and Linux"), while SRS section 5 and C-02 say Wine on Linux is out of scope. Which is right for this requirement? Its criterion only covers Windows CI. Hypothesis; source: documentation (two documents disagree). Not decided here. | stakeholder via the PM (scope); TA (what the Linux build does today) |

## Proposed priority (awaiting stakeholder)
Added 2026-12-23 (DOCREF-SPECFIX-1). This spec had no M/S/C priority. The BA's proposal only; not decided.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-WIN-01, 03, 05, 08, 09 | M | The user's request (title bar, no jump, close works, input works) and no regression for other games |
| REQ-WIN-02 | M | The user's request (centred); note: not built (WIN-41 row) |
| REQ-WIN-04, 06, 10 | S | Size, minimise and the profile value support the main request |
| REQ-WIN-07 | C | Waits for CD-014 Q2; may be moot with the game's own window (WIN-41 row) |
| REQ-WIN-11 | M | Platform guard (subject to Q-08) |
| REQ-WIN-12 | S | Record of the recipe and the guide note (subject to Q-07) |

## Not copied
No reference source with a restricted licence was used.
