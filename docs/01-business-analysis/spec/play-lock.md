---
id: SPEC-PLAY-LOCK
status: approved (2026-12-23, stakeholder); built (2026-12-29, Tester PASS r1, merged 5669f95); the four additions of 2026-12-29 (see "Revisions") were not seen by the stakeholder and are for the final review
date: 2026-12-23
author-role: ba
sources: DOCREF-SPECFIX-1 of 2026-12-23 (BA: DR prefix note and proposed priorities only; no requirement changed; status unchanged: approved, at that date not yet built); additions of 2026-12-29: docs/03-design/PLAY-LOCK-01/screen-spec.md (S20), docs/03-design/PLAY-LOCK-01/tech-design.md (2.2, 2.3, R3, section 7), docs/08-implementation/reports/engineer/2026-12-29-handoff-PLAY-LOCK-01-r1.md; backlog row PLAY-LOCK-01 (stakeholder report 2026-12-15); stakeholder message 2026-12-15 (Home Play button must show a Playing state); stakeholder feedback 2026-12-23 on a running Steam game; stakeholder decisions 2026-12-23 recorded in docs/06-governance/decisions/CD-036.md (P-01 to P-09, F-2, F-3); docs/03-design/PLAY-LOCK-01/screen-spec.md (revision 2026-12-23, sections 3, 4, 7, 10, 11.2); BA read of the code at head 7795817 (not run); crates/core/src/service.rs begin() ~2290; src-tauri/src/commands/launch.rs; ui/src/lib/store.svelte.js; ui/src/App.svelte; ui/src/components/*.svelte
links: PLAY-LOCK-01 (docs/04-wbs/backlog.md, level 2 since CD-036), docs/06-governance/decisions/CD-036.md, docs/03-design/PLAY-LOCK-01/screen-spec.md, UI-PLAYBANNER-CUT (closed by REQ-LOCK-13), STEAM-1 screen spec 2.8 (F-2, folded into REQ-LOCK-12)
---
# While a game is open or starting, no other game can be started

Status approved 2026-12-23 by the stakeholder: "theo khuyến nghị, cài bison, tải wine-10.0, duyệt PLAY-LOCK-01" (relayed by the main session; the same answer took Q-07 = A, CD-036 addendum). Sourcing: "observation" = the user's report or what I read in the code (nothing was run); "decision" = the stakeholder's choice (CD-036 unless said otherwise); "documentation" = a project document; "hypothesis" = not confirmed, with a question ID. No reference source with a restricted licence was used.

## Revisions
| Date | What changed | Why |
|---|---|---|
| 2026-12-15 | First draft, Q-01 to Q-06 | backlog PLAY-LOCK-01 |
| 2026-12-23 | Q-01 to Q-06 answered (P-01 to P-09 decided). Changed: REQ-LOCK-01, 02, 03, 04, 05, 07, 09 (hypothesis to decision), 11 (rewritten: Home "Stop game" with a confirm, Library "Playing"). New: REQ-LOCK-12 (F-2), 13 (F-3), 14 (P-09). Scenarios 3, 10, 12, 13, 15, 16, 18, 19 rewritten; scenarios 20 to 25 added. Architecture note updated (P-06 adds a backend field; level 2). New open points Q-07, Q-08 | CD-036; screen spec revision 2026-12-23 |
| 2026-12-23 | Approved by the stakeholder. Q-07 decided A: REQ-LOCK-01's Home scenario aligned to screen spec 4.2 (the shelf widens in one step) | stakeholder 2026-12-23; CD-036 addendum (PM edit) |
| 2026-12-23 | Alignment to the approved screen spec 4.6 (R1, S19), no new stakeholder decision: REQ-LOCK-05 keeps the Home banner's Stop when the open game has no Home tile, its count criterion says so, and the demo's title is "Demo"; scenarios 12 and 23 aligned. IDs unchanged | screen spec 4.6 (TA tech design R1, under CD-036); PM request |
| 2026-12-29 | Built. Decided while building, by the Designer and the TA, for the stakeholder's final review: (1) the line for a game that is still starting, S20 (REQ-LOCK-01, 03); (2) a Windows set-up begun by Play counts as starting also after a reload (REQ-LOCK-09); (3) limit: a reload while a core is downloading (REQ-LOCK-09); (4) limit: about 3 s more after Stop for a game with a launcher (REQ-LOCK-06). Scenarios 10 and 24 follow. IDs unchanged | screen spec S20; tech design 2.2, 2.3, R3 and section 7; the handoff |

## Problem (observation)
The user plays game A, goes back to the app, picks game B and presses Play. The app answers with a red error toast: "A is already open. Close it before you open another game." The answer is right but late: the person should not have been able to choose B at all. On 2026-12-23, with a Steam game running, the stakeholder also saw the open game's own Play button still lit, and asked for it to look inactive or to become a Stop.

## Words
- Open: a game window or process started by vuretro is running (libretro, Windows/Wine, Steam, native, or the demo).
- Starting: Play was pressed and the answer has not come yet (core download, Windows setup card, "Starting").
- Busy: open or starting.
- Locked: the control cannot start a game and shows why. How it looks is the Designer's (screen spec).
- The open game: the game that is open. "Another game": any other game.
- View: one screen of the app (Home, Library, Settings, ...).

## What I verified in the code (observation; read only, head 7795817)
- The backend refuses a second game in one place, `begin()` in `service.rs`, for libretro, Wine, native and demo alike (tests `only_one_game_can_be_open_at_a_time`, `a_native_game_counts_as_the_one_open_game_and_can_be_removed`). Its text is plain English; `PC_BUSY` is a different answer, for setup, the base retry and the installer.
- The page knows "a game is open" only through `app.playing`. It is set in `play()` after `launchGame` returns, and cleared on `game-exited` (`App.svelte:40`). `playNative()` and `runDemo()` never set `app.playing`, though the backend emits `game-exited` for them too (`watch()` in `launch.rs`).
- Starting: `app.preparing` and `app.preparingPath` are set from `pc-preparing` events only for Windows games. There is no single "starting" flag on the page; only Home keeps its own (`home.starting`).
- A failed launch emits no `game-exited` (the error comes back from `launchGame`), so the lock must also lift from the failure path.
- Entry points, checked: unguarded: Library Play button (`Library.svelte:478`), Resume on the Continue card (290), double click on grid card (397) and list row (378), row play icon (388), Enter (195-196), menu `play` (205) feeding Play, Play from the start and Continue from slot (`gameMenu.js:69,84,86`), SaveSlots (`SaveSlots.svelte:51`), PcWizard "play now" (`PcWizard.svelte:339`), `playNative` (`NativeGames.svelte:104`), `runDemo` (Welcome 43, HomeEmpty 23, the menu bar item `run-demo`). Guarded: Home `startGame` (250, silent, only on `app.playing`).
- Not verified: the gamepad path into the Library and Home's `homeInput` (see "Not verified").

## Requirements
- REQ-LOCK-01 (decision; source: backlog (1), user report; P-01 A, P-08 D3 A): While busy, every way to start another game is locked, and the locked controls stay visible.
  - Entry points that must be covered (each needs its own check): Library Play button; double click on a grid card and on a list row; the row play icon; Enter in the Library; Resume on the Continue card; every Play item of the game menu in Library and Home (Play, Play from the start, Continue from slot N); the save-slot buttons; Home Play button, tile press on the current tile, and the Home gamepad confirm; the PC wizard "play now"; native games Play; "Try the demo" (Welcome, Home empty state, menu bar item); the Library gamepad confirm.
  - Covers every kind: libretro, PC/Wine, Steam, native, demo, as the game being started and as the game that is open.
  - Given game A is open, When the person looks at a control that starts another game B, Then the control is present at its usual place and size, cannot start B, and its label or note reads "A is open" (screen spec S1).
  - Given A is open, When the person presses a locked Play of B in the Library or the game menu (click, Enter, double click, gamepad confirm), Then `launchGame` is not called and one info toast "A is open. Close it to play another game." (S3) appears; a second press while that toast is on screen adds no second toast; no toast of kind error appears.
  - Given A is only starting, When the person does the same, Then the toast reads "A is still starting. Only one game can be open." (S20) in place of S3, in the same places and with the same rules.
  - Given A is open, When the person presses B's Play pill or confirms on B's tile on Home, Then the focus moves to A's tile (scrolled into view), no backend call is made and no toast appears (screen spec 4.2). If A is not on the current shelf, the shelf widens in one step to the first that lists A: the Games tab keeping the search and System, then Games with the search cleared, then Games with no search and System All; the focus then goes to A's tile as above (A's pill reads "Stop game"). If A is on no Home shelf, the focus, tab, search and System do not change and one S3 info toast shows (Q-07 = A).
- REQ-LOCK-02 (decision; source: code reading; P-02 A): "Open" is true for every kind of game, including native games and the demo, for the lock, the Playing banner and Stop.
  - Given a native game or the demo is running, When the person looks at the Library or Home, Then the same lock applies as for a libretro game, the Playing banner shows its title, and Stop (REQ-LOCK-05) ends it.
- REQ-LOCK-03 (decision; source: PM facts; P-08 D2 A, P-03 A, P-04 A): "Starting" is locked from the press of Play.
  - Given the person pressed Play on A and the answer has not come (core download, Windows setup card, "Starting"), When they try to start B by any entry point of REQ-LOCK-01, Then B does not start and no error toast appears; where REQ-LOCK-01 shows a toast, it is S20.
  - A's own button reads "Starting…" or, while A's Windows setup runs, "Setting up…"; the buttons of other games read "Starting A…" (S4, S5, S6).
  - No cancel of a start is offered in this item (P-04 A); the lock holds until the start ends or fails.
  - Setting up without starting a game (Retry Windows components, the installer, the PC wizard install) is not "busy" here: it does not lock Play, and keeps its own `PC_BUSY` behaviour, unchanged (P-03 A).
- REQ-LOCK-04 (decision; source: backlog (3); P-01 A, P-07 A): What stays free while busy: select a game, move the selection, browse, search and filter, favourite, rename, covers and cover changes, import, settings and Controls, the game menu items that are not Play (Retry stays disabled as today), save-slot listing, Remove from library of a game that is not the open one.
  - Given A is open, When the person selects B, searches, favourites B or renames B, Then it works as without a game open.
  - Given A is open, When the person looks at the Library grid or list, Then every game is still shown; the covers (or thumbnails) of games other than the selected one and A are dimmed (60 %, values in screen spec VW-PL-1), and A carries a "Playing" badge (text, not colour only).
  - Remove of the open game itself: out of scope here, existing behaviour (not verified).
- REQ-LOCK-05 (decision; source: backlog (2); P-05 C, P-04 A, P-09 b): Stop of the open game is never locked or hidden by the lock, and each view has exactly one Stop control.
  - On Home, when A has a Home tile: A's Play pill is the Stop (REQ-LOCK-11); the Playing banner on Home has no button.
  - On Home, when A has no tile on any Home shelf (the demo, a game whose system is turned off in Settings, a running game not in the library; the test of screen spec 4.6 R1 / WP-R8): the Playing banner keeps its one Stop button, the same as off Home (label "Stop", no confirm, reached by pointer and Tab, not by the pad), and it is the view's only Stop.
  - Off Home (Library, Settings, ...): the Playing banner keeps its one Stop button, which stops at once with no question.
  - The stop keys (CommandOrControl+Alt+Q) stop at once in every view, with no question; closing the game's own window works as today.
  - Given A is open, When the visible buttons named "Stop" or "Stop game" are counted in one view (the confirm dialog excluded), Then there is at most 1 on Home and exactly 1 off Home; on Home it is exactly 1 when A has no Home tile (the banner's Stop).
  - The demo's title is "Demo" wherever a title is shown (banner "Playing Demo", "Demo is open", the S3 toast, the menu note), after a Play press and after a reload; never the file stem "demo" (screen spec S19, WP-D6).
  - No Stop row is added to the open game's menu (P-09 b).
  - A game that is only starting has no Stop (P-04 A).
- REQ-LOCK-06 (decision; source: backlog (4)): The lock lifts at once, with no reload and no extra click, in all cases.
  - Given A is open and it ends by (a) the person closes it, (b) it crashes, (c) Stop, the Home "Stop game" confirm or the stop keys, (d) it exits by itself, When `game-exited` arrives, Then every control of REQ-LOCK-01 is usable again, the dim and badge are gone, and the Play buttons read "Play Game" or "Resume" (existing rule) within 250 ms.
  - Given a launch fails (no core, missing disc, `blocked`, Wine error, backend refusal), When the error is shown, Then the controls are usable again and no game is shown as open.
  - Given a start was refused because another press of the same game is setting it up (`PC_BUSY`), Then the lock state stays right for that other press (it lifts when that one ends).
  - Limit (PC-HANDOFF-1): for a Windows game with a launcher, the lock can stay about 3 s after Stop, while what is left of the game is ended. It lifts when `game-exited` arrives, not at the press.
- REQ-LOCK-07 (decision; source: backlog (5); screen spec S7): The race (two fast presses, or a press the page did not know to lock) never shows backend jargon.
  - Given the backend answers "<title> is already open. Close it before you open another game.", When the page receives it, Then the person sees one info line "A game is already open. Close it to play another one." (S7), not the red error toast, and the lock state is brought up to date when the page can tell which game is open.
  - Given two presses of Play within a few milliseconds on the same or two games, Then at most one game starts and at most one line is shown.
  - No toast of kind "error" carries the sentence "is already open", and no `PC_BUSY` text is shown for this case.
- REQ-LOCK-08 (decision; source: backlog (6)): The backend's refusal stays the safety net and does not change.
  - Given any way around the page lock (second window, a late event), Then `begin()` still refuses with the same text, and `PC_BUSY` and its text are unchanged. Existing backend tests still pass unchanged. (The new field of REQ-LOCK-09 adds to what the backend reports; it does not change the refusal.)
- REQ-LOCK-09 (decision; source: P-06 A, TA's reading of the code): The page knows a game is open even after it is reloaded.
  - The backend reports which game is open (if any) in the app's overview (`Overview` gains a `playing` field; its form: the TA's design).
  - Given A is open, When the page is reloaded, Then without any press the lock, the Playing banner and (on Home, with A focused) the "Stop game" pill are shown again for A.
  - Given Play of a Windows game A began its set-up, which can take minutes, When the page is reloaded, Then A counts as starting and the other games are locked, until A is open or the start fails. A set-up that Play did not begin (Retry, the disc installer) locks nothing, as in REQ-LOCK-03.
  - Given no game is open or starting, When the page is reloaded, Then nothing is locked.
  - Limit: a reload while a core is being downloaded for a console game is not locked until that game starts. A game played in that time wins, and the first one then does not start, with no message (tech design R3).
  - Consequence: PLAY-LOCK-01 is level 2 (CD-036).
- REQ-LOCK-10 (decision; source: user rule "no manual configuration"): The person does nothing to turn the lock on or off; it follows the state of the games by itself, and there is no setting.
- REQ-LOCK-11 (decision; source: stakeholder message 2026-12-15; stakeholder feedback 2026-12-23; P-05 C, P-08 D4 A): The primary play button shows the state, and on Home the open game's button is the Stop.
  - Applies to: the Home pill (hero), the Library side-panel Play button and the Continue card's Resume button. The rule of "Resume" versus "Play Game" when nothing is busy is unchanged.
  - (a-Home) Given A is open, When Home shows A's pill, Then it reads "Stop game" (accessible name "Stop A"), it is not disabled, and it does not use the amber Play look.
  - (a-Home, press) Given that pill, When the person presses it (click, Enter, gamepad confirm), Then a confirm opens and nothing is stopped yet. The confirm reads: title "Stop A?", message "The game closes at once. Anything it has not saved is lost.", buttons "Keep playing" (has the focus when it opens) and "Stop game"; for a Steam game only, the note "Steam stays open." (S12 to S16). The icon is not the trash glyph.
  - Given the confirm is open, When the person chooses "Keep playing", presses Esc, presses gamepad B or clicks outside it, Then it closes, `stopGame` is not called, A stays open, and the focus is back on the pill.
  - Given the confirm is open, When the person chooses "Stop game", Then `stopGame` is called once; after `game-exited` the pill reads "Play Game" or "Resume" and keeps the focus.
  - Given A is a Steam game, When it is stopped by any Stop control or the stop keys, Then the game's own processes end and Steam stays running (DR-LOCK-01).
  - (a-Library) Given A is open, When the Library shows A's side-panel button or A's Continue card button, Then it reads "Playing", is exposed as unavailable (`aria-disabled`, still focusable), and a press does nothing (REQ-LOCK-12).
  - (b) Given A is open, When a button of another game B is shown in either view, Then it reads "A is open" with the lock icon, is exposed as unavailable, and a press behaves as REQ-LOCK-01 says for that view.
  - (c) Given a game is starting, Then the buttons read as REQ-LOCK-03 says, with no gap back to "Play Game" until the game is open or the start fails.
  - The state is text, not colour only, and a screen reader gets the same text. While a game is open or starting, no Home pill or Library Play button reads "Play Game" or "Resume".
  - The state follows the whole app, not only a press made on this screen (a game started from the Library, the menu bar, a native game, the demo or a reload, REQ-LOCK-09, changes it too).
- REQ-LOCK-12 (decision; source: Designer review F-2, STEAM-1 screen spec 2.8, CD-036): A press on the open game's own Play reaches nothing.
  - Given A is open (any kind, Steam included), When the person presses A's own Play from any Library entry (tile double click or Enter, side-panel button, Continue card button, a menu Play row) or confirms on A's Home tile, Then no backend call is made (`launchGame`, `play_steam_game`, `stopGame`: 0 calls), no toast appears (in particular not the "another game is open" message nor a raw error), and no dialog opens.
  - On Home, confirming on A's tile moves the focus to A's pill and does nothing else (it does not open the Stop confirm).
  - A's own game menu shows the note "This game is open" (S8), with its Play rows disabled.
- REQ-LOCK-13 (decision; source: Designer review F-3, backlog UI-PLAYBANNER-CUT, CD-036): The Playing banner's second line is the stop keys only.
  - Given any game is open, When the Playing banner is shown in any view, Then its first line reads "Playing <title>" and its second line reads exactly "⌘⌥Q stops it from anywhere" on macOS, or "Ctrl+Alt+Q stops it from anywhere" on other systems (S17), for every game kind.
  - The banner's text and tooltips contain neither "Dock" nor "wine" (any case).
  - The second line is fully visible on one line, not cut, at the sizes listed in screen spec 11 (WP-1 to WP-3, WP-N1 to WP-N3). This closes UI-PLAYBANNER-CUT.
- REQ-LOCK-14 (decision; source: P-09, CD-036): Scope limits.
  - (a) A "show the game window" (bring the running game forward) command is not part of this item; it is a separate item, not logged until the user asks.
  - (b) No Stop row in the open game's menu (also REQ-LOCK-05).
  - (c) Whether the installers ("Run the disc's installer", `run_pc_installer`, the wizard install step) are refused while a game runs: the TA checks the code first; a choice goes back to the user only if the answer widens the scope (hypothesis, Q-08).

## Domain rules (Wine / macOS / games)
ID note (2026-12-23, DOCREF-SPECFIX-1): `DR-` prefixes are unique per spec. This spec owns `DR-LOCK-`; ui-09-home.md owns `DR-UI09-` (its rules were bare `DR-1`..`DR-13` before 2026-12-23); `DR-WIN-` is reserved for pc-game-window.md. The ids below are unchanged.
- DR-LOCK-01 (documentation; source: STEAM-1 tech design 6, already built; screen spec 4.1): Stopping a Steam game ends the game's own processes and leaves the Steam client running. The confirm says so ("Steam stays open.") only for Steam games.
- DR-LOCK-02 (observation; source: backlog rule in `begin()`): One game at a time, for every kind, because games share sound, pad and saves. Unchanged.
- DR-LOCK-03 (decision; source: screen spec 4.4, F-3; stakeholder decision CD-036): The Dock does not reliably show "wine" for a Windows game (some games show their own icon; the app sets a Windows game's icon for the Dock, UI-PCART), so the app does not tell the person what the Dock shows.
- I did not run a new domain-expert consultation for this revision: the rules above come from built and documented work. If the PM wants DR-LOCK-01 confirmed for Steam games that start helper processes (launchers, anti-cheat), the domain expert is the one to ask (Q-09).

## Proposed priority (awaiting stakeholder)
Added 2026-12-23 (DOCREF-SPECFIX-1). This spec had no M/S/C priority. The BA's proposal only; not decided, and the approval of 2026-12-23 is not changed by it.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-LOCK-01..12 | M | The reported defect and the decisions of CD-036 (lock, what stays free, Stop always reachable, lift at once, no jargon, backend safety net, reload, no setting, button state, no-op on the open game's Play) |
| REQ-LOCK-13 | S | Banner wording (F-3); closes UI-PLAYBANNER-CUT but does not change the lock |
| REQ-LOCK-14 | M | Scope limits (P-09) |

## Scenarios (Given/When/Then)
1. Library grid, A open: When B is double clicked, or Enter, or the side Play button is pressed, Then B does not start, the button reads "A is open", one S3 info toast shows, no toast of kind error.
2. Library list, A open: the row play icon is not shown for any row; double click on B's row does not start B and shows one S3 toast.
3. Home shelf, A open, B focused: B's pill reads "A is open"; pressing it, or confirming on B's tile, moves the focus to A's tile with no backend call and no toast; A's pill then reads "Stop game".
4. Continue card, A open: Resume on B's card reads "A is open" and does not start B.
5. Game menu on B (Library and Home), A open: the note "A is open" is under the title; Play, Play from the start and every Continue from slot are disabled; Favorite, Rename, Set a cover, Show in folder stay usable; there is no Stop row.
6. Save slots of B, A open: the slot buttons are unavailable, with the reason as tooltip.
7. PC wizard finished for B, A open: "play now" is disabled and the footer reads "A is open"; the wizard result is kept and B can be played later.
8. A crashes: the window closes without Stop; B can be played at once.
9. Launch of A fails (for example the core cannot be fetched): the error toast of that failure shows as today; B can be played at once.
10. Setup card visible for Windows game A (first run, minutes): A's button reads "Setting up…", other games' buttons read "Starting A…", every entry point is locked, and a press on B in the Library shows one S20 toast; no Stop and no cancel is offered (P-04 A); when setup ends and A starts, A is "open" with no gap in the lock.
11. Race: A pressed, B pressed 50 ms later, the page not yet locked: B is refused by the backend; the person sees one S7 info line, no red toast, and the lock is on.
12. Native game N or the demo is running: the Library, Home and Native games screen lock the other games; the Playing banner shows N or "Demo" (S19); on Home N's pill reads "Stop game" with the confirm when N has a Home tile, while the demo (no Home tile) is stopped by the banner's Stop on Home too (screen spec 4.6); off Home the banner's Stop ends it; Esc for the demo works as today.
13. Gamepad only: with A open, on Home, confirm on B's tile moves the focus to A's tile; confirm on A's tile moves it to A's pill; confirm on the pill opens the confirm; B closes it. Moving the selection reaches every tile (none skipped). In the Library, confirm on B shows one S3 toast and does not start B.
14. Keyboard only: with A open, Enter on B in the Library shows one S3 toast and does not start B; arrows, F (favourite), Delete rules unchanged.
15. (a) Home shows A, and A is the open game: the pill reads "Stop game" (not amber, not disabled). Pressing it opens the confirm "Stop A?" with "Keep playing" focused; "Keep playing", Esc, pad B or a click outside close it and A keeps running; "Stop game" stops A. For a Steam game the confirm also reads "Steam stays open." and after Stop the Steam client is still running. When A ends by any means, the pill reads "Play Game" or "Resume" at once. On Home there is no other Stop button (the banner has none).
16. (b) Home shows B and A is running: B's pill reads "A is open", does not start B, and B is still selectable and browsable; when A ends, B's pill reads "Play Game" (or "Resume").
17. Launch of A is in progress (setup card): A's pill reads "Setting up…" (or "Starting…"), other games' pills read "Starting A…"; if the launch fails, they return to "Play Game" and the failure shows as today.
18. A is open and the Library side panel shows A: its button reads "Playing" (scenario 20); the Playing banner (bottom right) has one Stop button, which stops A at once without a question.
19. B has saves and A is open: B's Resume reads "A is open", not "Resume".
20. (new, F-2) Library, A open (any kind, Steam included): When the person clicks A's side-panel "Playing" button, A's Continue card "Playing" button, double clicks A's cover, presses Enter on A, or chooses a Play row of A's menu (disabled), Then no backend call is made (no `launchGame`, `play_steam_game` or `stopGame`), no toast appears (no "another game is open", no raw error, no S3), no dialog opens, and A keeps running. The button is reachable by Tab and a screen reader reads "Playing" as unavailable.
21. (new, F-3) Any view, any game kind open: the banner's second line reads exactly "⌘⌥Q stops it from anywhere" (macOS) or "Ctrl+Alt+Q stops it from anywhere" (others), on one line, not cut, at 1280x800, 1000x640, 720x800 and (Home) 1920x1080, sidebar expanded and as a rail; no "Dock" and no "wine" in the banner.
22. (new) Any view, A open: pressing CommandOrControl+Alt+Q stops A at once with no confirm.
23. (new) One Stop per view, A open: on Home the visible Stop controls are the pill only (at most 1) when A has a Home tile, or the banner's Stop only (exactly 1) when A has none (the demo, a game whose system is off, a game not in the library; screen spec 4.6); in the Library and Settings, the banner's Stop only (exactly 1). The confirm dialog is not counted.
24. (new, REQ-LOCK-09) A is open and the page is reloaded: with no press, the lock, the banner and (A focused on Home) the "Stop game" pill come back for A. The same reload while Play sets up a Windows game A: A counts as starting and the other games are locked.
25. (new) A starts and the start ends in under 300 ms (a quick console game): the Play label changes at once, the covers never dim during that time (screen spec VW-PL-31).

## Why the architecture changes a little (to be confirmed by the TA)
Before CD-036 the item was page behaviour only. P-06 A adds one field to the backend's overview (`Overview.playing`: which game is open), so the page can recover the state after a reload (REQ-LOCK-09). This changes a data contract between the backend and the page, not the layers of the SAD: the one-game rule stays in `begin()`, the events (`game-exited`, `pc-preparing`, `pc-prepared`) stay, and Stop of a Steam game uses the behaviour already built for STEAM-1. Native games and the demo must also be known as "open" on the page (REQ-LOCK-02); whether that needs the backend to emit or report anything new is the TA's design. Whether ARCHITECTURE.md or an ADR needs a line for the new field is the TA's call. The item is level 2 (CD-036). I did not read ARCHITECTURE.md in depth.

## Questions (Q-01 to Q-06 answered 2026-12-23, CD-036)
| ID | Question | Answer | Where |
|---|---|---|---|
| Q-01 | Locked controls visible and inert, or hidden | Visible and inert (P-01 A) | REQ-LOCK-01, 04 |
| Q-02 | Native games and the demo count as open (lock, banner, Stop) | Yes to both (P-02 A) | REQ-LOCK-02, scenario 12 |
| Q-03 | A Windows setup that starts no game locks Play | No (P-03 A) | REQ-LOCK-03 |
| Q-04 | Cancel a game that is only starting | Not in this item (P-04 A) | REQ-LOCK-03, 05 |
| Q-05 | The page can lose "a game is open" | Add `playing` to the overview (P-06 A, level 2) | REQ-LOCK-09 |
| Q-06 | What a press on the open game's own Play does | Home: "Stop game" with a confirm; Library: "Playing", inert (P-05 C, review option B) | REQ-LOCK-11, 12 |

## Open questions for the PM (my recommendation; not decided)
- Q-07 (decided 2026-12-23: A, the shelf widening of screen spec 4.2; CD-036 addendum; REQ-LOCK-01 aligned). The question as asked: On Home, when the open game is not on the current shelf (for example Favourites, game not a favourite), a press on another game's pill does nothing visible; Stop is then reachable only by the stop keys (the banner on Home has no button). This may meet REQ-LOCK-05 only through the keys. Recommendation: accept for this item (keys plus banner text), and have the Tester report it if it feels like a gap; a shelf switch would be a new design and needs the user's choice.
- Q-08 (hypothesis; source: P-09 c): Are the installers refused while a game runs? The TA answers from the code; if the answer widens the scope, the PM brings a decision request to the user.
- Q-09 (hypothesis; source: DR-LOCK-01): For a Steam game that starts helper processes (launcher, anti-cheat), does Stop end all of them while leaving Steam running? Recommendation: the PM asks the domain expert, or the Tester checks on one real Steam game; not a blocker for approval.

## Not verified
State of the build (2026-12-29, from the Engineer's handoff r1 and the Tester's PASS r1): the real app, a real game, Steam, Wine, a real gamepad, Windows and Linux were not tried. The Tester measured the 300 ms rule (scenario 25), reduced motion and the contrast of the locked and Stop pills; the contrast of the Library's locked buttons, the menu note and the wizard is not measured. Two small known gaps: PL-T1 and PL-T2 (backlog).

By the BA: nothing was run (no app, no tests). Not read in full: `gamepadNav.js` and `homeInput`, `ARCHITECTURE.md`, `NativeGames.svelte` beyond the Play button, and what Remove of the open game does. Line numbers are from head 7795817 and may move (the STEAM-1 slice 3 branch has changed some of these files). The screen spec's measured values are from hand-written mockups, not the real app.
