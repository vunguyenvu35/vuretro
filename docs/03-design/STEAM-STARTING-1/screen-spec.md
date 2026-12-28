---
id: SCREEN-STEAM-STARTING-1
status: approved 2026-12-28 by the user (section 11, option A); not built
date: 2026-12-28
author-role: designer
sources: >
  backlog row STEAM-STARTING-1; the user, 2026-12-28, "Làm luôn thông báo Steam đang mở" and "Duyệt, có báo" (relayed);
  steam-engine-patch.md section 15.4 and DEF-034/tech-design.md sections 4 and 6 (read on branch defect/DEF-034 at f486e48);
  STEAM-1/screen-spec.md 2.3, 2.7, 2.8, 4.3, 4.4, 6; code read at dae0428: SteamWaitCard, DownloadBanner, QuickExitCard,
  PlayingBanner, Toasts, Sidebar, App (.svelte), steam.js, steam.svelte.js, steamPlay.js. No reference product was used.
links: STEAM-STARTING-1, DEF-034 (docs/04-wbs/backlog.md); mockup.html, mockup/board.png; ../../04-wbs/context/STEAM-STARTING-1.md
---
Role: designer

# Screen spec: Steam is opening, and the notice when it runs without the fix

**Approval:** the user, 2026-12-28, "Duyệt, hiện suốt" (in chat, relayed by the coordinator), to "Duyệt hình mẫu, thẻ "Opening Steam…" hiện suốt lúc chờ chứ?", after seeing `mockup/board.png`. The changes marked "(P1)" to "(P6)" and "(H)" answer the [page test](../../05-quality/reports/tester/2026-12-28-test-STEAM-STARTING-1-page.md) of the same day; they were decided on recommendation, approved in advance by the user's word of 2026-12-28 (CD-046), and belong in the final review. The same day this spec was aligned with the [TA's design](tech-design.md) (TD-STEAM-STARTING-1, 1b53349) in the lines marked "(TD)"; the look did not change.

![Nine numbered pictures: the opening card in the Library, with the menu open and on Home; the notice after it; the longer wait; the uninstall text; two more notice texts; and the failure card.](mockup/board.png)

The board is rendered from `mockup.html` by `render-mockup.sh`. Numbers in brackets, such as [1], are its pictures.

## 1. Purpose
**Sign A, the opening card:** from the press of Open Steam until Steam's window is there, the person sees that it is on its way. On the user's Mac this took about a minute and was taken for a failure.

**Notice B:** when Steam runs without vuretro's Dock and menu-bar fix, one short card says so and how to get the fix back (REQ-STEAMPATCH-38, option B).

A and B share one place and never show together: A ends first, then B takes its place.

## 2. Decisions

| # | Decision | Why |
|---|---|---|
| D1 | A is a card, not a toast | a toast goes after 4.2 s; the wait is about a minute |
| D2 | Off Home the card stands **beside the sidebar**, bottom left of the page, on every page | Play's card (left 20) covers Add games and its "…" button, the place of the press. For a wait of a minute that place must stay free |
| D3 | On Home the card uses the existing slot above Play | as every other card on Home |
| D4 | The words are "Opening Steam…", not "Starting Steam…" | true for a cold start and for a slow answer of a running Steam; it matches the button "Open Steam" |
| D5 | The text says "a minute or more" | the length of the wait is what the person did not know. STEAM-1 avoids minutes in Play's card; this is a deliberate exception, and it promises no maximum |
| D6 | No percentage and no countdown | the app does not know them |
| D7 | X hides A; it does not stop Steam. There is no Stop button | the card may stand for minutes. Steam is closed in its own window |
| D8 | No "Steam is open" message | Steam's window says it |
| D9 | B waits for A, and its time runs only while vuretro is the front app | Steam's window has just come in front; a normal timer would run out unseen |
| D10 | A failure uses the existing message card, not a toast | the person may be away after a long wait; a toast is gone after 8 s |

Rejected: only a new label in the menu (the menu closes at the press); a dialog (blocks the app); a toast that is renewed (flickers, and is read aloud each time); B as a second paragraph of A (it is not true yet while Steam starts).

## 3. Sign A: states and timing

`t0` is the press. "Window" means section 8, item 1.

| State | When | What shows |
|---|---|---|
| A0 Steam already runs | Open Steam or Uninstall in Steam, Steam runs, and its window comes within 3 s | nothing. Two exceptions, where the person has already seen it not work: a press while a failure card shows (P3), and a press in the sign-in dialog (P1). Both show the sign at once, as A1, for at least 1 s |
| A1 opening [1][3] | Steam does not run: at once, at most 100 ms after `t0`. Steam runs but no window after 3 s: at 3 s | card, text S2 (Uninstall: S3 [6]) |
| A2 longer than usual [5] | 120 s after `t0`, still no window | same card, the text becomes S4; nothing else moves |
| A3 window there | the window is there | the card goes at most 1 s later, but never before it was visible for 1 s; no message |
| A3b window cannot be told (TD) | Steam's own interface process runs, and either macOS does not give the list of windows, or a window of Steam that vuretro does not recognise is on screen | the card goes, with no message and no failure: without the list 60 s after that process came up; with an unrecognised window once that window was on screen for 30 s in a row. Only without the list can the card go before the window. B follows if it is due |
| A4 failed [9] | the start fails, or Steam is gone for 10 s with no window seen, or no window 300 s after `t0` | the card goes; the message card shows F1 or F2 |
| A4b Steam updates itself (TD) | Steam's update window is on screen | the 300 s stand still. F2 comes at the latest 15 minutes (900 s) after `t0`. The card stays, with S4 from 120 s on |
| A4c not a failure (TD) | Steam is not set up any more, or its setup is running | the card goes at once, also before its 1 s; the existing toast shows: T13 (not set up), T4 (setup running; T5d for Uninstall in Steam). No failure card |
| A5 vuretro quits | any time | nothing, no message |
| A6 hidden | X was pressed | no card; the menu row still says "Opening Steam…"; A4 and B still show |

- A window that comes up to 30 minutes after F2 closes that message card by itself (TD); B then follows if it is due.
- An Uninstall in Steam pressed during an Open Steam joins it: the text becomes S3 (TD).
- The 1 s minimum holds only for A3 and A3b. A failure (A4) or a refusal (A4c) takes the card away at once, because a message takes its place.
- If the page is reloaded, A comes back in its true state and with its true time. A failure card that was not closed comes back too (TD). It is over when the person closes it, at the next opening, when the person starts a game (as every message card today), when the window comes, or when a newer message card replaces it.
- (P3) A press while the failure card shows, from its button or from a menu, takes that card away and draws A with S2 in the same 100 ms, whatever Steam's state is. There is no moment without a sign.
- (P4) F2 follows Steam's present state while it shows: when the status says that Steam is stopped, its text becomes F4; the card stays where it is, with its button and log row.
- The person may change page or go to Home and back: the card follows to that page's place, with no new announcement and no restart of its time.
- 120 s rests on one measured start (about 60 s). Adjust it when more starts are known.
- "Steam does not run" is what the backend finds, not only what the page remembers. If the page believed that Steam runs but the backend starts it cold, A1 shows as soon as the backend says so.

## 4. The button meanwhile

- The menu row reads **"Opening Steam…"** from A1 to A3 or A4 [2], and "Open Steam" again after that. The same holds for the row in a Steam game's menu. It stays enabled: a silently disabled row explains nothing.
- A press on it (mouse, Enter, Space, pad A) starts nothing again. It closes the menu, and shows the card again if X had hidden it.
- The "Open Steam" buttons of other cards keep their label and follow the same rule. The button of the sign-in dialog says it itself (section 4.1).
- The first press gives A1 even if the backend then waits (DEF-034, up to 10 s).

### 4.1 The dialog "Sign in to Steam" (P1)
The person is there to sign in in Steam's window, so the dialog stays open and says itself what happens. Closing it to show the card would take away the instructions they need when the window comes. Only the callout and the left button change; title, steps, width and the Close button do not. All other states of the dialog stay as they are.

| State | When | Callout | Left button |
|---|---|---|---|
| D0 | the dialog reaches the sign-in step; and again after D1 or D2 ended well | text DT0, then the small line | `Open Steam` |
| D1 | from the press, at most 100 ms, also when Steam already runs; for at least 1 s | first line S1 (13/19 600), 8 px, the 6 px bar of the card, 8 px, text DT1, then the small line | `Opening Steam…`, enabled; a press starts nothing |
| D2 | the opening is in its "longer than usual" stage | as D1 with DT2 | as D1 |
| D3 | the opening failed | the callout is replaced by the red notice block of the dialog's "failed" state (title F0, line DT3 or DT4) and, with a log, its log row | `Try again`: the same as Open Steam, goes to D1 at once |

- The small line is the existing one: "Vuretro never sees your password. …".
- **The dialog never says that Steam's window is open.** It did so as soon as Steam's interface process ran, which in the first measured start was 39 s before the window. DT0 is true at every moment. It replaces SD14 of STEAM-1.
- An opening that is already going on when the dialog shows its sign-in step is shown as D1 or D2.
- While the dialog is open, neither A nor the message card for this opening is drawn. Closed during D1 or D2: A shows at once in its place, and the opening goes on. Closed during D3: the failure counts as read, and no message card follows. A failure that comes after the dialog was closed uses the message card.
- D3 with "no window" follows P4 (DT5), and goes to D0 when the window comes later.
- Not set up, or setup running: the existing toast (A4c), and D0.
- The callout is never lower than in D0, so that the buttons do not move between D0, D1 and D2.
- The focus stays on the pressed button, which is the same element in all four states. Esc closes the dialog as today.
- D1 and D2 are read once (`role="status"`, polite), D3 once (`role="alert"`, existing).

## 5. Notice B

| Item | Rule |
|---|---|
| Due | once per Steam run, when that run started without the fix, except with the support override. Never for a Steam that vuretro found already running |
| After Open Steam or Uninstall in Steam | when A has ended with the window there or by A3b (at once if A was hidden) [4] |
| After Play | when Play's own card has gone. It may show while the game is open, off Home and on Home, where it stands above the Playing banner (section 6.1) |
| Failed start | no B |
| Stays | 12 s, counted only while vuretro is the front app, B is visible and nothing covers it. The count stands still while the pointer or the focus is in it |
| Goes | after the 12 s, by X, by Esc when the focus is inside, or when Steam has been gone for 10 s (TD: a shorter gap is Steam restarting itself). After that, not again in this run |
| Second sentence | only when something still running prevented the copy. B1 if no game is open [4]; B2 if any game is open in vuretro [8]. It follows the present state, also while B is visible |
| Tone | information: a circle with "i" in `--muted`. No warning sign, no sound |

The choice between B1 and B2 by "is a game open now" refines REQ-STEAMPATCH-38, which chooses by the button used. Both approved sentences stay as they are. The reason is the same: never ask someone to quit during a game. The BA adjusts the line and AC-25.

## 6. One card at a time

| Also there | What happens |
|---|---|
| Play's Steam card (W1 to W3) | it wins, in its own place; A is not drawn, but its time goes on. A stays until Play's card is drawn (1 s), so there is no gap |
| Setup card or core download card | (Q-05) it keeps its place, and A stands above it (section 6.1). B waits |
| "Windows components" notice | A wins over it; B waits for it |
| Message card (quick exit, failed Play) | off Home it is bottom right: A shows as usual, B waits until it is closed. On Home A takes the slot; the message card is kept and comes back after A. B waits |
| Playing banner | it always keeps its place, uncovered, because of its Stop button. A, B and the failure card stand above it where they would meet (section 6.1) |
| Toasts | unchanged. On Home a toast covers the slot for its few seconds; B's 12 s stand still |
| Steam's dialog | during setup it has its own steps, and A does not show. At the sign-in step the dialog itself is the sign (section 4.1). While it is open, B waits |
| A and B due together | A first, then B in the same place, at most 300 ms after A has gone |

Order when several are due: Play's card, A (above a setup or download card), message card, components notice, B.

### 6.1 A game is open, or the window is narrow (P2, P6, H)
One rule: **the Playing banner never moves and is never covered; the failure card stands above it, and A and B stand above both where they would meet.** Heights are measured on the page, as `--qx-lift` does today; a card that moves does so at once, without animation.

| Case | Place |
|---|---|
| Failure card, off Home, a game open (P2) | right 20 and 380 wide as today; its bottom edge 10 px above the top of the Playing banner. Without a game: bottom 20 as today. Toasts stay 10 px above the card |
| A, B or the failure card, on Home, a game open (P2, H) | left and width as always; its bottom edge 12u above the top of the Playing banner. The highest line stays the one of section 7, so the largest height is smaller by the banner's height + 12u; what does not fit scrolls inside the card. A toast covers only the banner; it hides none of these cards |
| A or B, off Home, when its right edge would pass the left edge of a message card or of the Playing banner (P6) | left and width as always; its bottom edge 10 px above the top of that card (the higher one if both are there). Otherwise bottom 20 |
| A, while the setup card or the core download card shows (Q-05) | left and width as always. Off Home, when its left edge is left of that card's right edge: its bottom edge 10 px above the top of that card; with the rule above also due, the higher of the two places. On Home: its bottom edge is the higher of its usual place and 10 px above the top of that card, whose own place (left 20, bottom 20) does not change |

- (Q-05) Why now: it was the last place where a press showed nothing but a changed menu row, and preparing a Windows game can take minutes. The parts exist: the other card publishes its size as the Playing banner does, and `cardLift` gets one more box. B and the failure card do not change.
- (H) So Open Steam on Home with a game open shows A, like everywhere else. It does not disturb the game: the game has its own window, and the card takes no focus, makes no sound and does not bring vuretro to the front.
- When the game ends or starts, the cards go to their other place at once; their time and their announcement do not start again.
- Unchanged: toasts lie over the Playing banner off Home for their few seconds, and may lie over A in a narrow window.

## 7. Layout, tokens, texts

**Off Home:** `left` = sidebar width + 20 (244 at the default 224, 84 with the rail), `bottom` 20, width `min(350px, 100vw - sidebar - 40px)`, z-index 40. Surface, border, radius 12, padding 12 14, gap 8, shadow and bar as `SteamWaitCard`. Head row 24 high: title 13/19 600, X 24 x 24 at its right end. Text 13/19 `--text-2`. The card moves with the sidebar when it folds.

**On Home:** exactly `.sw.sh` of `SteamWaitCard` (left 5vw, bottom = Play top - 24u, `--home-slot` wide), head row 40u, X 40u x 40u, text 20u/28u.

**B:** the same box without the bar and without a title. Icon 18 x 18, then the text 13/19 with the first sentence in `--text` 600 and the second in `--text-2`, then the X. On Home the icon is 24u and the text 20u/28u.

**Failure card:** the `QuickExitCard` layout, unchanged.

No new colour. The app has a dark theme only, so there is no light variant to check.

| # | Where | Text (exact, curly apostrophes) |
|---|---|---|
| S1 | card title and menu row | `Opening Steam…` |
| S2 | A1 | `This can take a minute or more. Steam’s window opens by itself.` |
| S3 | A1 after Uninstall in Steam | `This can take a minute or more. Then confirm the uninstall in Steam’s window.` |
| S4 | A2 | `This is taking longer than usual. Steam may be updating itself. You can keep using Vuretro.` |
| S5 | the X of A / of B (`aria-label`) | `Hide` / `Dismiss` |
| B0 | B, always | `Steam is running without Vuretro’s fix for the Dock and menu bar.` |
| B1 | B, cause to act on, no game open | `To bring the fix back, quit and reopen Vuretro, then open Steam.` |
| B2 | B, cause to act on, a game open | `To bring the fix back, finish your game, then quit and reopen Vuretro.` |
| F0 | failure title | `Steam did not open` |
| F1 | could not be started, or closed | `Steam closed before its window appeared. Open Steam to try again.` |
| F2 | no window after 300 s | `Steam is running, but its window has not appeared. Open Steam to try again. If that does not help, quit and reopen Vuretro.` The last sentence is left out while a game is open |
| F4 (P4) | F2 after Steam has stopped | `Steam’s window did not appear, and Steam is closed now. Open Steam to try again.` |
| F3 | added to F1, F2, F4, DT3, DT4 and DT5 when there is a log | ` The log below may say more.` |
| DT0 (P1) | dialog, D0 | `Sign in in Steam’s window with your Steam account name and password, or scan the QR code with the Steam mobile app. The window can take a minute to appear. If you do not see it, press Open Steam.` |
| DT1 | D1 | `This can take a minute or more. Then sign in in Steam’s window.` |
| DT2 | D2 | `This is taking longer than usual. Steam may be updating itself. You can close this and keep using Vuretro.` |
| DT3 | D3, closed | `Steam closed before its window appeared.` |
| DT4 | D3, no window | `Steam is running, but its window has not appeared. If trying again does not help, quit and reopen Vuretro.` The last sentence is left out while a game is open |
| DT5 | D3, no window, Steam has stopped | `Steam’s window did not appear, and Steam is closed now.` |
| DT6 | dialog, left button in D3 | `Try again` |

The failure card has the existing Open Steam button, and the log row when there is a log. These texts replace toast T1 and, for Open Steam and Uninstall in Steam, toast T10 of STEAM-1. T2 stays only when Steam already ran.

**Keyboard and pad.** No card takes the focus. After a press in the Add games menu the focus goes to the "…" button. Tab reaches the X after the page. Esc does nothing to A. If the X had the focus when its card goes, the focus moves to the first of these that is shown and can be pressed. Off Home: "…", Add games (the rail has no "…"), the first control of the sidebar. On Home: Play, "…", the first control of the top bar. (P5) "First" is the first button in page order that is shown and not disabled. This is part of this change, not of a later one. The cards are no pad stops, as in STEAM-1 section 6; they go by themselves. The failure card keeps its own rules (B or Esc closes it on Home).

**Screen reader.** The card is `role="status"`, polite. It is read once at A1, once at A2, and B once. The bar is a `progressbar` named "Opening Steam", with no value. Changing page reads nothing again.

**Motion.** Fade in 200 ms, gone at once. With reduced motion: no fade, the bar stands still (existing rule).

## 8. What the backend must tell the page

Answered by the [TA's design](tech-design.md), sections 2 to 5; ADR-013 has the fields. The request to watch Steam for as long as B is drawn is settled (78fa383; design section 4).

In plain words, for the TA. Names and shapes are the TA's.

1. **Steam's window is there.** Not "the process runs": on the user's Mac `steam.exe` came at 21 s and the window much later. It means a normal window of Steam's Windows that a person can see: the sign-in window or the main window. Steam's small update window does not count, because the wait goes on after it. A minimised window, or one on another Space, counts. The menu-bar icon does not. The check must not make macOS ask for a permission.
2. **An opening is in progress**, from the press on: since when, for Open Steam or for Uninstall, and whether Steam was started cold. It must be sent before the engine copy is made and before any wait of DEF-034, and it must be readable after a page reload.
3. **How it ended:** window there, failed (which of the two causes, with the log), or cancelled by quitting.
4. **This run has no fix:** no, yes with something still running as the cause, or yes for another reason (`stockEngine` in the DEF-034 design). Also whether the notice was already shown in this run, so that a reload does not repeat it.

## 9. Measurable criteria

Headless page with the mock, 1280 x 800 unless stated, tolerance 1 px and, for times, 100 ms unless stated. Boxes from `getBoundingClientRect`.

| ID | Check |
|---|---|
| VSS-1 | Steam stopped, press Open Steam: the card is in the page at most 100 ms later, with title S1 and text S2 |
| VSS-2 | Steam runs and the window comes after 0.5 s and after 2.9 s: the card is never drawn. No window at 3 s: it is drawn at 3 s. The two exceptions of A0 are VSS-30 and VSS-34 |
| VSS-3 | Library, sidebar 224: card left 244, bottom gap 20, width 350, height 110 (+/- 2). Rail 64: left 84. Same on Settings, Controls and Cores |
| VSS-4 | The card overlaps no part of the sidebar: overlap with Add games and "…" is 0 px, expanded and rail, also at 1000 x 640 |
| VSS-5 | Home at 1280 x 800 and 1000 x 640: left 5 % of the width, bottom = Play top - 24u, width = `--home-slot`; overlap with Play, "…", panel and shelf frame is 0 px. With a game open: VSS-33 |
| VSS-6 | X box 24 x 24 (Home 40u x 40u); its right edge is 15 px from the card's right edge (14 padding + 1 border); its centre is level with the title's centre, +/- 1 |
| VSS-7 | Text at 119 s is S2, at 121 s S4; left, bottom and width do not change |
| VSS-8 | Window reported at 10 s: card gone by 11 s, no toast. Window reported 200 ms after the card appeared: it goes between 1.0 and 1.2 s after it appeared |
| VSS-9 | `steam.exe` reported running, no window: the card stays |
| VSS-10 | Start fails, also 200 ms after the card appeared: card gone within 100 ms, the message card shows F0 and F1, still there after 60 s. At 300 s with no window: F0 and F2. Log row only with a log. No T1 or T10 toast |
| VSS-11 | From A1 to the end the rows read S1 and are not disabled; after it "Open Steam" |
| VSS-12 | A second press by mouse, Enter and pad A during A1: 0 further `open_steam` calls and one card. After X, a press shows the card again |
| VSS-13 | X on A: card gone, no backend call; B or a failure still shows later |
| VSS-14 | The focused element is the same before and after A1, A2, B and a failure appear. Focus on X when the card goes: the focus is then on "…" (rail: Add games; Home: Play; Home with a Play that cannot be pressed: "…"), never on `body`. (P5) Both buttons disabled by an import, sidebar and rail: the focus is on the first enabled button inside `aside`. Home without games: on the first enabled button of the top bar. Checked for A going by itself, for X on A and for X on B |
| VSS-15 | Uninstall in Steam, Steam stopped: text S3 and no T2. Steam running: T2 and no card |
| VSS-16 | Play on a Steam game during A: exactly one of the two cards is drawn at every sample (every 50 ms) and there is no sample with none |
| VSS-17 | Fix missing: no B while A shows; B at most 300 ms after A has gone, with the same left, bottom and width |
| VSS-18 | B stays 12 s (+/- 0.3) with the window in front. Window in the background for 30 s: B is still there and then takes its remaining time. The same with the pointer or the focus in it |
| VSS-19 | B text: other reason = B0 only; cause to act on = B0 + B1, with a game open B0 + B2. Override, start on the fix, Steam found running, failed start: no B |
| VSS-20 | B shows once per Steam run, also after a page reload; again in the next run without the fix. Steam stops while B shows, also after B was on screen for 60 s in the background: B goes 10 to 13 s after Steam stopped. A gap of 9 s: B stays |
| VSS-21 | Section 6: for each row, the number of cards drawn in the place is at most 1, and it is the one named there; the Playing banner does not count, see VSS-32 and VSS-33 |
| VSS-22 | Contrast of title and text to the card is at least 4.5:1, of the X and the info icon at least 3:1 |
| VSS-23 | `role="status"` and polite; S2 and S4 are each put into the live region once; the bar has the name "Opening Steam" and no `aria-valuenow` |
| VSS-24 | Reduced motion: no animation on the card or the bar |
| VSS-25 | No text contains `.exe`, a path (except the log row), an engine name or a reason code |
| VSS-26 | (TD) Window list not readable: the card is there 59 s after Steam's interface process came up and gone at 61 s. List readable, interface process running, an unrecognised Steam window on screen: the card is there after 29 s in a row and gone after 31 s; if that window goes at 20 s and comes back, the 30 s start again. Interface process running and no Steam window for 200 s: the card stays. No message and no failure card in any of these; B follows if it is due |
| VSS-27 | (TD) Update window on screen from 60 s to 400 s: no failure card at 300 s; F2 comes 640 s after the press (+/- 3 s). Update window on screen without end: F2 comes 900 s after the press (+/- 3 s) |
| VSS-28 | (TD) Not set up: T13. Setup running: T4, for Uninstall T5d. In each case one toast, no card 200 ms after the answer, no failure card, no T10 |
| VSS-29 | (TD) Reload while a failure card shows: it is back with the same text and log row. Reload after it was closed or replaced, or after a game was started: it is not. Starting a game while it shows: it goes at once. Window reported after F2: the card is gone within 3 s |
| VSS-30 | (P1) Sign-in dialog, Open Steam by mouse, Enter and pad A, with Steam stopped and with Steam running: at most 100 ms later the callout shows S1, the bar and DT1, and the button reads S1 and is enabled. One `open_steam` call; a second press makes none. Window after 0.2 s: D1 is gone between 1.0 and 1.2 s after the press. No card, no T1 |
| VSS-31 | (P1) The dialog's text never contains "window is open" in D0 to D3. Stage "slow": DT2. Closed: F0 and DT3; no window: F0 and DT4; both with `role="alert"`, a log row only with a log, the button `Try again`, and D1 at most 100 ms after a press on it. The tops of the two buttons differ by at most 1 px between D0, D1 and D2. The focus stays on the pressed button through D0, D1, D2, D3. The box does not scroll in D0 to D2 at 1280 x 800 and 1000 x 640. In D3 with a log at 1000 x 640 it may scroll inside; `Try again` is then scrolled into view and fully visible |
| VSS-31b | (P1) Close or Esc in D1: A is drawn at most 100 ms later, with no new call. Close in D3: no message card, and none after a reload. Dialog closed in D1, then a failure: message card with F1 |
| VSS-32 | (P2) A game open, the opening fails (F1 and F2, with a log), off Home at 1280 x 800 and 1000 x 640, sidebar and rail: overlap of the failure card with the Playing banner is 0 px; the gap between them is 10 px; right 20; a click on the centre of Stop reaches Stop. The game ends: bottom 20 |
| VSS-33 | (P2, H) The same on Home, for A, B and the failure card: overlap with the banner, Play, "…", panel and shelf frame is 0 px; gap to the banner 12u; Stop can be clicked; the button Open Steam of the failure card is fully visible without scrolling. Open Steam from a Home menu with a game open: A is drawn at most 100 ms later. A toast during it: A stays visible |
| VSS-34 | (P3) A failure card shows, Steam running or stopped, press its Open Steam: at most 100 ms later the failure card is gone and A with S2 is drawn; samples every 16 ms show none with neither. Window after 0.2 s: A goes between 1.0 and 1.2 s after the press. The menu row reads S1 meanwhile |
| VSS-35 | (P4) F2 shows and the status becomes `stopped`: at most 100 ms later the text is F4 (+ F3 with a log), the card has not moved by more than its change of height, and no text says "is running". Status running again without an opening: F2 |
| VSS-36 | (P6) 1000 x 640, sidebar 224, 300 and 440, with a message card and with a Playing banner of its full 360 px: overlap with A is 0 px, and A's bottom is 20 at 224, and 10 px above the other card at 300 and 440. The same for B with the Playing banner |
| VSS-37 | (Q-05) The setup card shows, then the core download card: Open Steam draws A at most 100 ms later, in the Library (sidebar 224 and rail) and on Home, at 1280 x 800 and 1000 x 640. Overlap of the two cards 0 px; gap 10 px off Home, at least 10 px on Home; the other card has not moved. Sidebar 440 at 1000 x 640: they do not meet, A's bottom is 20. The other card goes: A is at its usual place at once and is not announced again. A due B is not drawn before the other card has gone |

On the user's Mac, by the user's own press: V-M1, the card is there from the press until Steam's window and goes at most about 1 s after it; V-M2, macOS asks for no permission.

## 10. Known limits
- With a wide sidebar in a 1000 px window a toast can lie over the opening card for its few seconds, and the card can lie over the left part of the details panel. X takes it away.
- Play's own card still covers Add games. It is not changed here; proposed to the PM as an item of its own.
- The mockup's menu leaves out the linked-folder row, and its icons are simplified.
- The card covers the lower left of the page, in the Library often a tile's title. Accepted: the tile above the card still shows its picture and can be pressed, X takes the card away, and it goes by itself. Room below the grid would move the page twice for each opening.

### Real page against the mockup (designer, 2026-12-28, head 7fb4322)
All 17 pictures in `real/` were looked at: 12 at 1280 x 800, 5 at 1000 x 640. Read from the pictures, not measured in the page.

| Seen | Verdict |
|---|---|
| Place, size, spacing, wrapping and texts of the card, the notice and the failure card, with the sidebar, the rail and on Home | as the mockup and section 7 |
| Add games, "…", Play, the shelf and the panel | never covered |
| Menu row "Opening Steam…" | as specified; the card stands beside the open menu |
| Last resort of VSS-14 (an import is running; Home without games) | read in `App.svelte` `focusAfterCard`: not built at 7fb4322. It belongs to this change now (P5) |
| `library-steam-opening-failed.png`: small black specks on some letters, also on tile names that this item does not touch; not in the 1000 x 640 picture | taken for a fault of that one screenshot, not proven; take it again before the merge |
| `library-steam-opening-notice-game.png`: a toast lies over the Playing banner | existing behaviour |

No picture shows: the notice with the rail, the "no window" failure text, the notice on Home after a game, a sidebar dragged wide.

**After the page test (P1 to P6, H):** the mockup was not drawn again; the dialog and the cards above the Playing banner use existing parts only. Wanted real pictures, both sizes unless stated: dialog D0, D1, D3 (1280 x 800); failure with a game open, Library and Home; A on Home with a game open; A with a 440 px sidebar and a message card (1000 x 640). The designer looks at them before the merge.

**Second look (designer, 2026-12-28, head 0501339):** the 11 new and changed pictures were looked at: the dialog in D0, D1 and D3, the failure with a game open (Library and Home, both sizes), A on Home with a game open (both sizes), the 440 px sidebar, and the failure picture taken again. All match sections 4.1 and 6.1; nothing has to be fixed before the merge. The specks are gone. Accepted as they are:
- Home at 1000 x 640 with a game open: the last line of the log path is cut at the card's edge and has to be scrolled to; Open Steam and Show in folder are fully visible.
- The dialog in D3 keeps the turning ring at "Sign in in Steam’s window": that step is still to be done.
- In the Library the failure card and the Playing banner lie over the details panel; X takes the failure card away.

## 11. Decision of the user (closed)
**A, 2026-12-28, "Duyệt, hiện suốt":** the card as drawn stays for the whole wait and can be hidden with X. Not chosen, B: the card goes after 10 s and only the menu row says it.

Q-25 of the DEF-034 spec (a Steam left running after a crash) is a separate question, with the PM.

## 12. Not verified
Nothing was run in the app, with Steam, with a screen reader or with a gamepad. The one-minute wait is one start on one Mac. That Steam's update window can be told from its real window is an inference of the TA; the first real start with the Engineer's run 0 confirms or corrects it.

## 13. For an item of its own: Play's sign-in card (W2 of STEAM-1)
W2 says "Steam’s window is open" as soon as Steam's process runs and nobody is signed in, which can be well before the window. Not part of this item. The text that is true at every moment, for the backlog row:

| # | Now | New |
|---|---|---|
| W2, text | `Steam’s window is open. Sign in there with your account name and password, or scan the QR code with the Steam mobile app. {title} starts when you are signed in.` | `Sign in in Steam’s window with your account name and password, or scan the QR code with the Steam mobile app. The window can take a minute to appear. {title} starts when you are signed in.` |

Title, bar and buttons stay. Check: the card's text never contains "window is open"; it is at most one line higher than today at 350 px, and on Home it still ends below the shelf frame + 16u at 1000 x 640.
