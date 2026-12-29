---
id: SPEC-PC-WINDOW
status: draft (built in part: per the backlog row WIN-41, partly merged 2026-12-10 with Tester PASS for the scoped code checks only; a first centring for every Wine game is on main since c6dc0fc, the one that suits GGST is built on branch design/WIN-41, 2026-12-29, the hold lifted by the user, not yet checked on a real run; CD-014 Q1 = A by the user, Q2 = A on recommendation, for the final review; nobody has seen GGST in Windowed mode yet; not approved)
date: 2026-12-23
author-role: ba
sources: docs/03-design/WIN-41/tech-design.md of 2026-12-29 (BA: REQ-WIN-02, 03, 07, 12, the part "What is there now", Q-01, Q-02, Q-04, Q-07); DOCREF-SPECFIX-1 of 2026-12-23 (status note, REQ-WIN-12 corrected per C-05 of docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md, Q-07, Q-08, DR-WIN prefix note, proposed priorities; no requirement meaning changed); backlog WIN-41; user request 2026-12-10 (user decision); CD-014 (open); docs/09-user-guide/PC-INSTALL.md; crates/core/src/pcprofile.rs (WINDOW_MODES frame/desktop/zoom); crates/library/src/adapters/wine_installer.rs `spec` (~534-568) and `Launch.zoom` (~444-469); crates/core/src/service.rs ~1790 (zoom of the window by the app); observation by the user of GGST (top-left, jump to centre, back)
links: WIN-41, CD-014 (docs/06-governance/decisions/CD-014.md)
---
# The window of a Windows game: centred, with a title bar and three buttons

Status draft. Nothing here is approved; the user approves.

## Today (documentation, code read; not run on screen)
- Window modes of a profile/recipe: `frame` (own window by cnc-ddraw), `desktop` (Wine virtual desktop `wine explorer /desktop=Game,<size>`, no title bar, deliberate), `zoom` (own window of the game that the app makes as big as the screen).
- GGST (UE4, DXMT, desktop 1280x800) was seen at the top-left, then the centre, then the corner again (user observation). The cause is not known (hypothesis, Q-03). GGST has no entry in `pc_games.json` today.

## What is there now, and what is open (2026-12-29)
- **Already on `main`:** GGST starts in a window of its own. vuretro also centres the window of every Wine game, but it tries only once, about 3.5 s after the game appears, and only when the window is in the top-left corner. That is not enough for GGST (design, section 1). The backlog row says that centring is not built; that is not right.
- **Built on branch `design/WIN-41`, 2026-12-29 (the user lifted the hold); for GGST only:** the centring of REQ-WIN-02 and 03. Not yet checked on a real run.
- **Windowed is one choice in the game's own options.** The person makes it once and the game remembers it. vuretro cannot make it, because the game's settings file is encrypted. Until it is made the game is in full screen, and REQ-WIN-01 to 08 do not apply.
- **Nobody has seen GGST in Windowed mode yet**, neither the team nor the user. That the window then has a title bar is a hypothesis. **If it has none, nothing here helps and the item returns to the user.**
- The window's size is the one the person chooses in the game. The 1280x800 of REQ-WIN-04 and the new `window` value of REQ-WIN-10 come from the first plan and are not how it was built (a list in `game_windows.json`).
- **Limit: a copy started through Steam is not centred.** vuretro brings to the front and places only the window of a game from the PC library. GGST started with Play as a Steam game, or from Steam's own window, stays where the game puts it, and REQ-WIN-02 and 03 do not apply (noted by the Tester, 2026-12-29; the same limit is in [game-front.md](game-front.md)).

## Decisions (CD-014)
- **Scope (Q1)**: A, GGST only. Decided by the user, 2026-12-10. "The games in scope" is GGST alone.
- **Look and green button (Q2)**: A, centred, normal title bar, the green button does not change the size. Taken on recommendation (P-25), for the user's final review; not approved.

## Requirements
| ID | Requirement | Source | Acceptance criterion |
|---|---|---|---|
| REQ-WIN-01 | A game in scope opens in a window that has a normal macOS title bar with close, minimise and zoom buttons. | user request | Given a game in scope, When it starts, Then the three buttons are visible on the window's title bar. |
| REQ-WIN-02 | Once the window has settled and fits, vuretro puts it in the middle of the usable area (without the menu bar and the Dock) of the display it opened on. | user request; design of 2026-12-29, sections 2 and 8 | Given Windowed is chosen in the game and Accessibility is given to vuretro, When 10 s have passed since the window appeared, Then: (a) a window that fits the usable area has its centre within 10 points of the centre of that area, and all of it, title bar included, is on the screen; one that is there already, with nothing hidden, is not moved (W1, W10); (b) a window that fits below the menu bar but not above the Dock is in the middle from left to right, with its top just below the menu bar; its lower edge is then behind the Dock, and it is not made bigger (W1); (c) the window stays on the display where it opened, also a second one; that is the display that shows the most of the window (of two equal parts, the first in the Mac's list). If it is on no display, it is not moved (W6, W8); (d) with a Dock at the side, a window that is wider than the space beside the Dock, but not wider than the display, stands at the edge of the display away from the Dock, with nothing of it off the display; as little as possible of it is behind the Dock (W9); (e) all this holds for a window that comes up to 10 minutes after the start. vuretro stops waiting earlier when another game is started (W7). Only this game is treated so: W3, W4, W5. On the screen: the user. Without Accessibility, or when the window comes later than 10 minutes, it stays where the game put it. Too big: Q-04. |
| REQ-WIN-03 | No jumping about: vuretro moves the window once at the start, and at most once more, when the game has put it back. After that it moves only when the person or the game moves it. | user observation (GGST); design, section 2, rule 4 | (a) Given vuretro has centred the window, When it is back exactly at its old place 5 s later, Then it is centred once more and never again. (b) When it is anywhere else then, it is left there. Tests: W2; W5 (only one part of vuretro moves it). (c) On the screen, by the user: over 60 s one short move about 2 to 3 s after the window opens is allowed, and a second one about 5 s later; the place at 10 s equals the place at 60 s. If the game moves its window later by itself, that is a finding for the user. |
| REQ-WIN-04 | The window size is the game's configured size (`size` of the profile or recipe, GGST: 1280x800), and the picture fills the window content area (title bar excluded) without black bars or cropping beyond what the game does itself. | docs (size field) | Given size 1280x800, When the game runs, Then the content area is 1280x800 points and the title bar is on top of it, not over the picture. If the usable area is smaller than the window, the window is made to fit (hypothesis, Q-04). |
| REQ-WIN-05 | Close button: asks the game to quit like closing the game's window in Windows; the game and its Wine processes end and vuretro returns to the library. | user request | Given a running game, When close is pressed, Then within 10 s no process of that game's Wine is left and the library is shown. |
| REQ-WIN-06 | Minimise button: the window goes to the Dock and the game keeps running or pauses as it does today when its window is hidden; restoring it gives back the same position and size with the game working. | user request | Given a running game, When minimise then restore, Then the window is where it was, the picture is drawn, and input works. |
| REQ-WIN-07 | Green (zoom) button: nothing is built for it. vuretro does not press it on a window that is not too big (REQ-WIN-02 a, b and d; "too big": Q-04). What happens when the person presses it is up to the game and Wine. | CD-014 Q2 = A, on recommendation (P-25) | Given the window is not too big, Then vuretro does not press the button (W1 for the decision; the press itself cannot be tested without a game). On the screen, by the user: Given the person presses it, Then the game keeps running and drawing. If the size changes, that is a finding for the user, not a silent fix. As today, vuretro presses it once by itself when the window is too big (Q-04). |
| REQ-WIN-08 | The keyboard and the gamepad work in the game as before, and the keyboard focus is in the game when it appears and after minimise/restore, after a click on the title bar, and after zoom. | user request | Given the window shown, When a gamepad button and a key are pressed without a click, Then the game reacts to both; the same after each button of the title bar has been used. |
| REQ-WIN-09 | Games not in scope are unchanged: same arguments to Wine, same window, same position (NFS and every other recipe, every `frame` and `zoom` game). | CD-014 | Given the launch command and window mode of any game not in scope, When compared before and after the change, Then they are identical (an automatic test per existing recipe) and NFS looks and runs as before on a real run. |
| REQ-WIN-10 | The mode is chosen per profile/recipe through the `window` setting (a new value, name chosen by the TA), so the wizard and `profile.json` can state it; an unknown value is refused with a message, as the existing values are. | existing profile rules | Given `window` set to the new value, Then it is accepted and shown in the wizard's Advanced step (if the Designer needs a change there, it is a screen spec); an invalid value is refused. |
| REQ-WIN-11 | The window rules are only for macOS/Wine; on Windows and Linux nothing changes. | PC-INSTALL (Wine is for macOS and Linux); conflicts with SRS section 5 and C-02 (Wine on Linux out of scope): open question Q-08, not decided here | Given the CI on Windows, Then no test or behaviour changes there. |

## Data and docs (REQ-WIN-12)
- The recipe goes in `crates/library/data/pc_games.json` (it holds `window`, `renderer`, `size`, `screen`; matched by game). `game_fixes.json` is for Rosetta fixes of Windows games run through Wine (library and wizard games); it is not used for this item because it holds ini settings, not window modes. (Corrected 2026-12-23 from correction C-05 of the TA report docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md, read from the code on `main`; the earlier text said "for Rosetta fixes of native macOS games, not Wine games", which was wrong. The conclusion, not used here, is unchanged.)
- What was built differs from the first plan (backlog row WIN-41, 2026-12-10): GGST is listed in `crates/library/data/game_windows.json` and starts in a window of its own without the Wine virtual desktop. That list is the record of the recipe.
- Acceptance criteria for REQ-WIN-12 (Q-07, closed 2026-12-29):
  - GGST has its entry in `game_windows.json` and is the only game in it that is centred this way. Tests: W4; W3 (other games start as before, REQ-WIN-09).
  - `PC-INSTALL.md` says how to choose Windowed once, what vuretro then does, and that Accessibility is needed; `TROUBLESHOOTING.md` points to it. Checked by reading.
  - The guide says that it was not yet checked on a real run, until the user has seen it. The user's order was "fix first, then record".

## Acceptance test on a real GGST run (the user must look at the screen)
Needs: GGST owned and installed by the user and started from the PC library, not through Steam (see the limit above), the DXMT engine, a gamepad. The Tester starts it and asks the user to look; the Tester cannot see the window by itself (a screenshot and recording help, the user confirms).
0. Once: choose Windowed and 1280 x 720 in the game's display settings, close the game.
1. Press Play. Window shows with title bar and three buttons (REQ-WIN-01). If there is no title bar, stop: the item returns to the user.
2. At most 10 s later it is in the middle, and it stays there for a minute. One or two short moves before that are allowed (REQ-WIN-02, 03).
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
| Q-01 | Scope: CD-014 Q1 (A, B, C). **Closed: A, by the user, 2026-12-10.** | user via PM |
| Q-02 | Zoom button: CD-014 Q2 (A, B). **Closed on recommendation: A (P-25), for the final review.** | user via PM |
| Q-03 | Cause of the top-left/jump (hypothesis: Wine's virtual desktop window is placed by macOS before Wine's own move; hypothesis, not observed in logs). Ask the domain expert: does a `wine explorer` desktop always have no title bar on the Mac driver, and which Wine/engine setting gives a framed, centred window without a virtual desktop? | domain expert |
| Q-04 | If the display is smaller than the game size: shrink the window, or let it go beyond? (suggest shrink; user decision) Taken on recommendation: vuretro presses the green button once, as today, so the window fills the screen and is not centred. **For GGST "too big" means that the window does not fit below the menu bar, or is wider than the display** (W1, W8): 1280 x 800 on a screen of 1440 x 900 is not too big and is placed as in REQ-WIN-02. For the other games the limit of today stays: the screen's height less 120 points (`front.rs`). | user via PM, final review |
| Q-05 | Architecture: this adds a window mode inside the existing `window` setting and `spec` function; no new component and no new crate boundary, so the architecture does not change (the TA confirms; if the centring needs the app to place the window as `zoom` does today, it uses the same path). | TA |
| Q-06 | Domain rules about Wine/macOS windows (hypothesis until the domain expert answers; IDs DR-WIN-01.. to be recorded in the domain expert's report): what a Wine window on the Mac driver does at start; whether the title bar belongs to macOS or Wine. The prefix `DR-WIN-` is reserved for this spec (2026-12-23, DOCREF-SPECFIX-1: `DR-` prefixes are unique per spec: `DR-UI09-` in ui-09-home.md, `DR-LOCK-` in play-lock.md); no DR-WIN rule is recorded yet. | domain expert |
| Q-07 | **Closed 2026-12-29: both, the data entry and the guide note; see REQ-WIN-12.** (Added 2026-12-23, DOCREF-SPECFIX-1.) REQ-WIN-12 (data and docs) has no acceptance criterion, and REQ-WIN-07 waits for CD-014 Q2. What check closes REQ-WIN-12 now that the built path uses `game_windows.json` rather than a `pc_games.json` recipe (backlog WIN-41): a named data entry, a PC-INSTALL.md note, or both? Hypothesis; source: observation of this file and the WIN-41 row. | BA with the PM (the criterion), TA (which data file is the record); stakeholder only for CD-014 Q2 |
| Q-08 | (Added 2026-12-23, DOCREF-SPECFIX-1.) REQ-WIN-11 cites PC-INSTALL ("Wine is for macOS and Linux"), while SRS section 5 and C-02 say Wine on Linux is out of scope. Which is right for this requirement? Its criterion only covers Windows CI. Hypothesis; source: documentation (two documents disagree). Not decided here. | stakeholder via the PM (scope); TA (what the Linux build does today) |

## Proposed priority (awaiting stakeholder)
Added 2026-12-23 (DOCREF-SPECFIX-1). This spec had no M/S/C priority. The BA's proposal only; not decided.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-WIN-01, 03, 05, 08, 09 | M | The user's request (title bar, no jump, close works, input works) and no regression for other games |
| REQ-WIN-02 | M | The user's request (centred); the part for GGST is built on branch design/WIN-41, not yet checked on a real run |
| REQ-WIN-04, 06, 10 | S | Size, minimise and the profile value support the main request |
| REQ-WIN-07 | C | Nothing is built for it (CD-014 Q2 = A, on recommendation) |
| REQ-WIN-11 | M | Platform guard (subject to Q-08) |
| REQ-WIN-12 | S | Record of the recipe and the guide note (subject to Q-07) |

## Not copied
No reference source with a restricted licence was used.
