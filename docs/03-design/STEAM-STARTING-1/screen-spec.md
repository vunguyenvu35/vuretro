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

**Approval:** the user, 2026-12-28, "Duyệt, hiện suốt" (in chat, relayed by the coordinator), to "Duyệt hình mẫu, thẻ "Opening Steam…" hiện suốt lúc chờ chứ?", after seeing `mockup/board.png`. The same day this spec was aligned with the [TA's design](tech-design.md) (TD-STEAM-STARTING-1, 1b53349) in the lines marked "(TD)"; the look did not change.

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
| A0 Steam already runs | Open Steam or Uninstall in Steam, Steam runs, and its window comes within 3 s | nothing |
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
- The person may change page or go to Home and back: the card follows to that page's place, with no new announcement and no restart of its time.
- 120 s rests on one measured start (about 60 s). Adjust it when more starts are known.
- "Steam does not run" is what the backend finds, not only what the page remembers. If the page believed that Steam runs but the backend starts it cold, A1 shows as soon as the backend says so.

## 4. The button meanwhile

- The menu row reads **"Opening Steam…"** from A1 to A3 or A4 [2], and "Open Steam" again after that. The same holds for the row in a Steam game's menu. It stays enabled: a silently disabled row explains nothing.
- A press on it (mouse, Enter, Space, pad A) starts nothing again. It closes the menu, and shows the card again if X had hidden it.
- The "Open Steam" buttons of the dialog and of other cards keep their label and follow the same rule.
- The first press gives A1 even if the backend then waits (DEF-034, up to 10 s).

## 5. Notice B

| Item | Rule |
|---|---|
| Due | once per Steam run, when that run started without the fix, except with the support override. Never for a Steam that vuretro found already running |
| After Open Steam or Uninstall in Steam | when A has ended with the window there or by A3b (at once if A was hidden) [4] |
| After Play | when Play's own card has gone. Off Home it may show while the game is open; on Home the Playing banner has the slot, so B comes when the game ends |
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
| Setup card or core download card | it wins; A and B wait |
| "Windows components" notice | A wins over it; B waits for it |
| Message card (quick exit, failed Play) | off Home it is bottom right: A shows as usual, B waits until it is closed. On Home A takes the slot; the message card is kept and comes back after A. B waits |
| Playing banner | off Home it is bottom right: no conflict. On Home it keeps the slot, because of its Stop button; the menu row still tells that Steam is opening |
| Toasts | unchanged. On Home a toast covers the slot for its few seconds; B's 12 s stand still |
| Steam's setup dialog | setup has its own steps; A does not show during setup |
| A and B due together | A first, then B in the same place, at most 300 ms after A has gone |

Order when several are due: Play's card, setup or download, A, message card, components notice, B.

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
| F3 | added to F1 and F2 when there is a log | ` The log below may say more.` |

The failure card has the existing Open Steam button, and the log row when there is a log. These texts replace toast T1 and, for Open Steam and Uninstall in Steam, toast T10 of STEAM-1. T2 stays only when Steam already ran.

**Keyboard and pad.** No card takes the focus. After a press in the Add games menu the focus goes to the "…" button. Tab reaches the X after the page. Esc does nothing to A. If the X had the focus when its card goes, the focus moves to the first of these that is shown and can be pressed. Off Home: "…", Add games (the rail has no "…"), the first control of the sidebar. On Home: Play, "…", the first control of the top bar. The cards are no pad stops, as in STEAM-1 section 6; they go by themselves. The failure card keeps its own rules (B or Esc closes it on Home).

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
| VSS-2 | Steam runs and the window comes after 0.5 s and after 2.9 s: the card is never drawn. No window at 3 s: it is drawn at 3 s |
| VSS-3 | Library, sidebar 224: card left 244, bottom gap 20, width 350, height 110 (+/- 2). Rail 64: left 84. Same on Settings, Controls and Cores |
| VSS-4 | The card overlaps no part of the sidebar: overlap with Add games and "…" is 0 px, expanded and rail, also at 1000 x 640 |
| VSS-5 | Home at 1280 x 800 and 1000 x 640: left 5 % of the width, bottom = Play top - 24u, width = `--home-slot`; overlap with Play, "…", panel and shelf frame is 0 px |
| VSS-6 | X box 24 x 24 (Home 40u x 40u); its right edge is 15 px from the card's right edge (14 padding + 1 border); its centre is level with the title's centre, +/- 1 |
| VSS-7 | Text at 119 s is S2, at 121 s S4; left, bottom and width do not change |
| VSS-8 | Window reported at 10 s: card gone by 11 s, no toast. Window reported 200 ms after the card appeared: it goes between 1.0 and 1.2 s after it appeared |
| VSS-9 | `steam.exe` reported running, no window: the card stays |
| VSS-10 | Start fails, also 200 ms after the card appeared: card gone within 100 ms, the message card shows F0 and F1, still there after 60 s. At 300 s with no window: F0 and F2. Log row only with a log. No T1 or T10 toast |
| VSS-11 | From A1 to the end the rows read S1 and are not disabled; after it "Open Steam" |
| VSS-12 | A second press by mouse, Enter and pad A during A1: 0 further `open_steam` calls and one card. After X, a press shows the card again |
| VSS-13 | X on A: card gone, no backend call; B or a failure still shows later |
| VSS-14 | The focused element is the same before and after A1, A2, B and a failure appear. Focus on X when the card goes: the focus is then on "…" (rail: Add games; Home: Play; Home with a Play that cannot be pressed: "…"), never on `body`. Last resort, when none of these can be pressed (an import is running; Home without games): the first control of the sidebar or of the top bar |
| VSS-15 | Uninstall in Steam, Steam stopped: text S3 and no T2. Steam running: T2 and no card |
| VSS-16 | Play on a Steam game during A: exactly one of the two cards is drawn at every sample (every 50 ms) and there is no sample with none |
| VSS-17 | Fix missing: no B while A shows; B at most 300 ms after A has gone, with the same left, bottom and width |
| VSS-18 | B stays 12 s (+/- 0.3) with the window in front. Window in the background for 30 s: B is still there and then takes its remaining time. The same with the pointer or the focus in it |
| VSS-19 | B text: other reason = B0 only; cause to act on = B0 + B1, with a game open B0 + B2. Override, start on the fix, Steam found running, failed start: no B |
| VSS-20 | B shows once per Steam run, also after a page reload; again in the next run without the fix. Steam stops while B shows, also after B was on screen for 60 s in the background: B goes 10 to 13 s after Steam stopped. A gap of 9 s: B stays |
| VSS-21 | Section 6: for each row, the number of cards drawn in the place is at most 1, and it is the one named there |
| VSS-22 | Contrast of title and text to the card is at least 4.5:1, of the X and the info icon at least 3:1 |
| VSS-23 | `role="status"` and polite; S2 and S4 are each put into the live region once; the bar has the name "Opening Steam" and no `aria-valuenow` |
| VSS-24 | Reduced motion: no animation on the card or the bar |
| VSS-25 | No text contains `.exe`, a path (except the log row), an engine name or a reason code |
| VSS-26 | (TD) Window list not readable: the card is there 59 s after Steam's interface process came up and gone at 61 s. List readable, interface process running, an unrecognised Steam window on screen: the card is there after 29 s in a row and gone after 31 s; if that window goes at 20 s and comes back, the 30 s start again. Interface process running and no Steam window for 200 s: the card stays. No message and no failure card in any of these; B follows if it is due |
| VSS-27 | (TD) Update window on screen from 60 s to 400 s: no failure card at 300 s; F2 comes 640 s after the press (+/- 3 s). Update window on screen without end: F2 comes 900 s after the press (+/- 3 s) |
| VSS-28 | (TD) Not set up: T13. Setup running: T4, for Uninstall T5d. In each case one toast, no card 200 ms after the answer, no failure card, no T10 |
| VSS-29 | (TD) Reload while a failure card shows: it is back with the same text and log row. Reload after it was closed or replaced, or after a game was started: it is not. Starting a game while it shows: it goes at once. Window reported after F2: the card is gone within 3 s |

On the user's Mac, by the user's own press: V-M1, the card is there from the press until Steam's window and goes at most about 1 s after it; V-M2, macOS asks for no permission.

## 10. Known limits
- With a very wide sidebar in a 1000 px window, the card can come near a message card or toast at the bottom right. At the default sidebar the gap is 6 px (594 to 600).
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
| Last resort of VSS-14 (an import is running; Home without games) | read in `App.svelte` `focusAfterCard`: not built, the focus would be lost. Rare and small; may follow the merge |
| `library-steam-opening-failed.png`: small black specks on some letters, also on tile names that this item does not touch; not in the 1000 x 640 picture | taken for a fault of that one screenshot, not proven; take it again before the merge |
| `library-steam-opening-notice-game.png`: a toast lies over the Playing banner | existing behaviour |

No picture shows: the notice with the rail, the "no window" failure text, the notice on Home after a game, a sidebar dragged wide.

## 11. Decision of the user (closed)
**A, 2026-12-28, "Duyệt, hiện suốt":** the card as drawn stays for the whole wait and can be hidden with X. Not chosen, B: the card goes after 10 s and only the menu row says it.

Q-25 of the DEF-034 spec (a Steam left running after a crash) is a separate question, with the PM.

## 12. Not verified
Nothing was run in the app, with Steam, with a screen reader or with a gamepad. The one-minute wait is one start on one Mac. That Steam's update window can be told from its real window is an inference of the TA; the first real start with the Engineer's run 0 confirms or corrects it.
