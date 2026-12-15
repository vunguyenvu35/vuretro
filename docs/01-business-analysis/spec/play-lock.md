---
id: SPEC-PLAY-LOCK
status: review
date: 2026-12-15
author-role: ba
sources: backlog row PLAY-LOCK-01 (stakeholder report 2026-12-15); BA read of the code at head 7795817 (not run); crates/core/src/service.rs begin() ~2290; src-tauri/src/commands/launch.rs; ui/src/lib/store.svelte.js; ui/src/App.svelte; ui/src/components/*.svelte
links: PLAY-LOCK-01 (docs/04-wbs/backlog.md), docs/03-design/PLAY-LOCK-01/screen-spec.md (Designer, to come)
---
# While a game is open or starting, no other game can be started

Status review (not approved; the user approves). Sourcing: "observation" = the user's report or what I read in the code (nothing was run); "decision" = the stakeholder's choice; "hypothesis" = not confirmed, with a question ID. No reference source with a restricted licence was used.

## Problem (observation)
The user plays game A, goes back to the app, picks game B and presses Play. The app answers with a red error toast: "A is already open. Close it before you open another game." The answer is right but late: the person should not have been able to choose B at all.

## Words
- Open: a game window or process started by vuretro is running (libretro, Windows/Wine, native, or the demo).
- Starting: Play was pressed and the answer has not come yet (core download, Windows setup card, "Starting").
- Busy: open or starting.
- Locked: the control cannot start a game and shows why. How it looks is the Designer's.

## What I verified in the code (observation; read only)
- The backend refuses a second game in one place, `begin()` in `service.rs`, for libretro, Wine, native and demo alike (tests `only_one_game_can_be_open_at_a_time`, `a_native_game_counts_as_the_one_open_game_and_can_be_removed`). Its text is plain English; `PC_BUSY` is a different answer, for setup, the base retry and the installer.
- The page knows "a game is open" only through `app.playing`. It is set in `play()` after `launchGame` returns, and cleared on `game-exited` (`App.svelte:40`). Not confirmed by the PM's note, but found: `playNative()` and `runDemo()` never set `app.playing`, though the backend emits `game-exited` for them too (`watch()` in `launch.rs`). So while a native game or the demo runs, the page believes nothing is open: no PlayingBanner, no lock, and Home does not guard. This is a larger gap than the PM's list (see Q-02).
- Starting: `app.preparing` and `app.preparingPath` are set from `pc-preparing` events only for Windows games (and "Starting" is ignored for the card). A libretro game that downloads its core shows `app.downloading`, not `preparing`. There is no single "starting" flag on the page; `play()` has none. Only Home keeps its own (`home.starting`).
- A failed launch emits no `game-exited` (the error comes back from `launchGame`), so the lock must also lift from the failure path.
- Entry points, checked: confirmed unguarded: Library Play button (`Library.svelte:478`, disabled only if `blocked`), Resume on the Continue card (290), double click on grid card (397) and list row (378), row play icon (388), Enter (195-196), menu `play` (205) which feeds Play, Play from the start and Continue from slot (`gameMenu.js:69,84,86`), SaveSlots (`SaveSlots.svelte:51`), PcWizard "play now" (`PcWizard.svelte:339`), `playNative` (`NativeGames.svelte:104`), `runDemo` (Welcome 43, HomeEmpty 23, the menu bar item `run-demo` in `handleMenu`). Guarded: Home `startGame` (250, silent; it only looks at `app.playing`, so Home is unlocked during "starting" except for its own `home.starting`). The menu already disables only the Retry item when busy (`busy` option).
- Not verified: how the gamepad reaches the Library (I found no Play call in `gamepadNav`; it probably sends key events, so Enter would cover it) and Home's gamepad path (`homeInput`, which ends in `startGame`). See "Not verified".

## Requirements
- REQ-LOCK-01 (decision; source: backlog (1), user report): While busy, every way to start another game is locked.
  - Given game A is open, When the person looks at any control that starts a game, Then it cannot start one and shows the reason (wording and look: Designer).
  - Entry points that must be covered (each needs its own check): Library Play button; double click on a grid card and on a list row; the row play icon; Enter in the Library; Resume on the Continue card; every Play item of the game menu in Library and Home (Play, Play from the start, Continue from slot N); the save-slot buttons; Home Play button, tile click on the current tile, and the Home gamepad confirm; the PC wizard "play now"; native games Play; "Try the demo" (Welcome, Home empty state, menu bar item); the Library gamepad confirm.
  - Covers all four kinds: libretro, PC/Wine, native, demo, as the game being started and as the game that is open.
- REQ-LOCK-02 (observation; source: code reading): "Open" is true for every kind of game, not only the ones started through `play()`.
  - Given a native game or the demo is running, When the person looks at the Library or Home, Then the same lock applies as for a libretro game. (Whether the Stop banner also shows for them is Q-02.)
- REQ-LOCK-03 (observation; source: PM facts): "Starting" is locked as well.
  - Given the person pressed Play on A and the answer has not come (core download, Windows setup card, "Starting"), When they try to start B by any entry point of REQ-LOCK-01, Then B does not start.
  - The setup card is shown for A, the lock reason is still shown, and no error toast appears.
  - Setting up without starting (Retry Windows components, the installer, the PC wizard install) is not part of "busy" here; they keep their own `PC_BUSY` behaviour, unchanged (hypothesis, Q-03: should they lock Play too?).
- REQ-LOCK-04 (decision; source: backlog (3)): What stays free while busy: select a game, move the selection, browse, search and filter, favourite, rename, covers and cover changes, import, settings and Controls, the game menu items that are not Play (Retry stays disabled as today), save-slot listing, Remove from library of a game that is not the open one.
  - Given A is open, When the person selects B, searches, favourites B or renames B, Then it works as without a game open.
  - Remove of the open game itself: out of scope here, existing behaviour (not verified; see "Not verified").
- REQ-LOCK-05 (decision; source: backlog (2)): Stop and Quit of the open game are never locked or hidden by the lock.
  - Given A is open, Then the Stop button of the Playing banner works, the stop keys (CommandOrControl+Alt+Q) work, and closing the game's own window works.
  - The lock does not stop Stop while A is only "starting" (hypothesis, Q-04: is there a way to cancel a start today; I found none).
- REQ-LOCK-06 (decision; source: backlog (4)): The lock lifts at once, with no reload and no extra click, in all four cases.
  - Given A is open and it ends by (a) the person closes it, (b) it crashes, (c) Stop or the stop keys, (d) it exits by itself, When `game-exited` arrives, Then every control of REQ-LOCK-01 is usable again.
  - Given a launch fails (no core, missing disc, `blocked`, Wine error, backend refusal), When the error is shown, Then the controls are usable again and no game is shown as open.
  - Given a start was refused because another press of the same game is setting it up (`PC_BUSY`), Then the lock state stays right for that other press (it lifts when that one ends).
- REQ-LOCK-07 (decision; source: backlog (5)): The race (two fast presses, or a press the page did not know to lock) never shows backend jargon.
  - Given the backend answers "<title> is already open. Close it before you open another game.", When the page receives it, Then the person sees one plain line (an info line, not the red error toast) and the lock state is brought up to date with the truth (a game is open).
  - Given two presses of Play within a few milliseconds on the same or two games, Then at most one game starts and at most one line is shown.
  - Acceptance is on the visible result: no toast of kind "error" carries the sentence "is already open" (the wording of the plain line: Designer).
- REQ-LOCK-08 (decision; source: backlog (6)): The backend stays the safety net and does not change.
  - Given any way around the page lock (second window, a late event), Then `begin()` still refuses with the same text, and `PC_BUSY` and its text are unchanged. Existing backend tests still pass unchanged.
- REQ-LOCK-09 (hypothesis, Q-05; source: observation): The lock state survives what the page can lose: if the page is reloaded while a game runs, it must still know a game is open (otherwise the lock is gone while the backend still refuses). Criterion if confirmed: Given A is open, When the page is reloaded, Then the lock is shown again without waiting for a press. This may need a backend query, which would raise the item to level 2 (PM's escalation condition); I do not know whether a reload can happen in the shipped app.
- REQ-LOCK-10 (decision; source: user rule "no manual configuration"): The person does nothing to turn the lock on or off; it follows the state of the games by itself, and there is no setting.

- REQ-LOCK-11 (decision; source: stakeholder, screenshot of the Home hero, 2026-12-15: "when a game is running this button must show a Playing state"): The primary play button shows its state.
  - Observation: today `playAction()` (`homeInfo.js:69`) gives "Starting…" (disabled) only for the game this Home pressed (`home.starting === game.path`) and only until `launchGame` answers; after that it reads "Play Game" or "Resume" again while the game runs, and for a different game, a native game or the demo it never changes. The same button (label "Play Game", "Resume") also exists as the Library side-panel Play and Resume buttons (`Library.svelte:290, 478`); the Home and Library ones are the "same button" I found. The Designer must confirm any other place.
  - Given a game is open or starting (REQ-LOCK-01 "busy"), When the person sees the primary play button of Home (hero) or of the Library (side panel Play, Resume on the Continue card), Then it reads a state instead of "Play Game" or "Resume": "Playing" when a game is open, a setup or starting word when it is starting or being prepared (wording: Designer; this replaces the old "Starting…" and covers the whole time until the game is open, with no gap back to "Play Game").
  - The state is visible (text, not colour only) and accessible: a screen reader gets the same text (the accessible name or the status is the state, and the button is exposed as disabled or unavailable, not as a working Play).
  - Pressing it does nothing in the locked cases (see Q-06 for the one case that may differ), with no toast of kind error.
  - Given the game exits, crashes, is stopped, or the launch fails, Then the button reads "Play Game" (or "Resume" when it has a save) again at once, with no reload; the rule of "Resume" versus "Play Game" is unchanged.
  - The state follows the truth of the whole app, not only the press made on this screen (a game started from the Library, the menu bar, a native game or the demo also changes it).

## Scenarios (Given/When/Then)
15. (a) The game shown on Home hero (A) is the one running: the button reads Playing and does nothing (or what Q-06 says); when A is closed, crashes or is stopped, it reads "Play Game" or "Resume" at once.
16. (b) The hero shows B and A is running: the button reads Playing (or the locked state with the reason that A is open, wording: Designer), does nothing, and B is still selectable and browsable; when A ends, it reads "Play Game" for B.
17. Launch of A is in progress (setup card): the hero button of A and of any other game reads the setup or starting state; if the launch fails, it returns to "Play Game" and the failure shows as today.
18. The same game is shown in the Library side panel while it runs: its Play button reads the same state as Home.
19. A Resume button (game with saves) while another game runs: reads the state, not "Resume".
1. Library grid, A open: When B is double clicked, or Enter, or the side Play button is pressed, Then B does not start, the reason is shown, no toast of kind error.
2. Library list, A open: double click on a row, and the row play icon, do nothing but show the reason.
3. Home shelf, A open: Play button, click on the current tile, and gamepad confirm do nothing but show the reason (today silent; now the reason is visible, REQ-LOCK-01).
4. Continue card, A open: Resume on B's card does not start B.
5. Game menu on B (Library and Home), A open: Play, Play from the start and every Continue from slot are disabled with a reason; Favorite, Rename, Set a cover, Show in folder stay usable.
6. Save slots of B, A open: the slot buttons are disabled with a reason.
7. PC wizard finished for B, A open: "play now" does not start B; the wizard result is kept and B can be played later.
8. A crashes: the window closes without Stop; B can be played at once.
9. Launch of A fails (for example the core cannot be fetched): the error toast of that failure shows as today; B can be played at once.
10. Setup card visible for Windows game A (first run, minutes): every entry point is locked; Stop is not offered for a game not yet open (Q-04); when setup ends and A starts, A is "open" with no gap in the lock.
11. Race: A pressed, B pressed 50 ms later, the page not yet locked: B is refused by the backend; the person sees one plain line, no red toast, and the lock is on.
12. Native game N or the demo is running: the Library, Home and Native games screen lock the other games, and N or the demo can be stopped (Esc for the demo as today).
13. Gamepad only: with A open, confirm on B's tile or card does nothing but show the reason; moving the selection still works.
14. Keyboard only: with A open, Enter on B does nothing but show the reason; arrows, F (favourite), Delete rules unchanged.

## Why the architecture does not change (hypothesis, to be confirmed by the TA)
The backend already holds the single rule (one game at a time) and the events the page needs (`game-exited`, `pc-preparing`, `pc-prepared`). The item adds only page behaviour: a single "busy" state on the page and its use in each entry point. The ARCHITECTURE (SAD) layers and the data stay. It changes if the TA finds that the page cannot know "a game is open" without a new query or event (REQ-LOCK-02, REQ-LOCK-09, native and demo not setting `app.playing`, no event on a start that fails); then the PM raises the level to 2. I did not read ARCHITECTURE.md in depth.

## Open questions for the PM (my recommendation; not decided)
- Q-01: Should locked controls stay visible but inert (with the reason), or be hidden? Recommendation: visible and inert with a one-line reason, so the person understands why and where the game is; this is also what the user's words ("locked") say. Hiding makes Home and the menu jump. The look is then the Designer's.
- Q-02: Should native games and the demo count as "a game is open" for the lock and for the Playing banner (Stop button)? Today the backend refuses them as the same single slot, but the page does not show or lock them. Recommendation: yes to both, because the user's rule is "one game at a time" and the demo and native games hold the same sound, pad and saves. The Stop button for them is a small scope growth the user decides.
- Q-03: Should running a Windows setup that does not start a game (Retry Windows components, the installer, the wizard install) also lock the Play of other games? Recommendation: no; they keep their own busy answer, and the user's report is about a game that is open.
- Q-04: Can the person cancel a game that is only "starting" (setup card, minutes)? I found no cancel. Recommendation: not in this item; keep the lock until the start ends or fails, and log "cancel a start" as a separate backlog item if the user wants it.
- Q-05: Can the page lose "a game is open" (reload, a second window)? Recommendation: the TA answers from the code; if yes, ask whether the user accepts a small backend query (level 2) or accepts the backend refusal plus the plain line as enough.

- Q-06: When the button shows Playing for the very game that is running (scenario 15), should pressing it do anything: bring the game window forward, offer Stop, or stay inert? Recommendation: stay inert in this item (the Stop button and the stop keys already exist in the Playing banner; bringing a Wine window forward needs window control that macOS may ask permission for, and the user asked for a state, not an action); log "bring the running game forward" as a separate backlog item if wanted. In case (b) (a different game runs) it is inert in every option.

## Domain expert
No Wine, macOS or game rule is needed to state these requirements: the rule "one game at a time" is already in the backend with its reasons (sound, pad, saves). I did not ask the domain expert; if a question arises about a Wine game that has no window of its own (the stop keys are the only way to end it), the PM can route it.

## Not verified
Nothing was run (no app, no tests). Not read in full: `gamepadNav.js` and `homeInput` (the gamepad confirm path), `ARCHITECTURE.md`, `NativeGames.svelte` beyond the Play button, and what Remove of the open game does. I did not check whether a page reload or a second window is possible in the shipped app (Q-05). Line numbers are from head 7795817 and may move.
