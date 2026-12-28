---
id: SCREEN-REN-04
status: draft
date: 2026-12-29
author-role: designer
sources: tech-design.md section 3 (rev 5); PC-QUICKEXIT-1/screen-spec.md; ui/src at 602a08a (Toasts, QuickExitCard, DownloadBanner, App, store.svelte.js, quickExit.js, launchcard.js, gamepadNav.js). No reference product.
links: REN-04 (docs/04-wbs/backlog.md); docs/01-business-analysis/spec/renderer-change.md
---
Role: designer

# Screen spec: REN-04, what the person is told about the graphics parts

No new screen, component, style or setting, so no mockup: the card is the message card of PC-QUICKEXIT-1 with other words. The app has one theme (dark).

## 1. Texts (final, exact)
| # | Text | Where |
|---|---|---|
| T1 | `DXVK could not be added. Until it is, the game uses Wine's own graphics. vuretro tries again the next time you press Play.` | message card (section 2); at an install, a line of the result's notes, whole |
| T2 | `Some graphics parts could not be changed. Until they are, the game may not run as it should. vuretro tries again the next time you press Play.` | the same |
| T2b | `Some graphics parts could not be changed. The game may not run as it should.` | the same card and title as T2. For a link or folder that was left in place of a graphics part: nothing is tried again, so it promises nothing. Told once, not at every Play |
| T3 | `DXMT could not be set up, and this game does not start without it: (reason)` | the error toast of Play, 8 s, as today: no game window opens over it |
| T4 | `Putting Wine's own graphics parts back` | status line of the set-up card (confirmed) |

Why reworded: T1 and T2 are now read after the game, so "the game starts" would be wrong; the new words are true before, during and after it. T2 says what it means for the person. T3: "Retry Windows components" uses the same code (`resolve_wine`) and starts no game, so "was not started" would be odd there.

**On the card** the text is cut after its first sentence. Title: `{game title}: DXVK could not be added` (T2: `{game title}: Some graphics parts could not be changed`); no title in the library: the first sentence alone. No full stop at the end of the title. Body: the rest of the text.

## 2. Where and when T1 and T2 are seen
**The message card, when the game has ended.** Not a toast: 9 seconds pass behind the game's window. Not a card that is up during the game: the page also reads the gamepad then, with no check that vuretro is in front, so B in the game could close it unread. When the game ends the person is back, and the next Play is what the text is about.

| Question | Answer |
|---|---|
| Place | The message card's own. Other views: right 20, bottom 20, 380 px wide. Home: bottom 24u above Play, `--home-slot` wide. It never covers Play, "…" or the shelf |
| Parts | Warning chip, title, body, X. No log row and no button: there is nothing to do |
| Stays | No timer. Until X, Esc or B, the next start of any game, or a newer message |
| During the game | Nothing is shown. The line does not become the set-up card's status either, and does not open that card |
| The start failed | Only the error toast. The text is dropped |
| Two sentences in one start | The last one counts |
| A second game | Its start removes the card. A press that is refused because a game is open does not lose the open game's text |
| The same game again | The card goes at Play. It comes back after the game only if it failed again (T2b: never for the same change) |
| The game closed right after it started | One card, the quick-exit one, unchanged, with one sentence more at the end of its body: `DXVK could not be added.` or `Some graphics parts could not be changed.` It may be the cause |
| Steam's cards | A failed Steam message already in the place stays; this text is then not shown (`logs/renderer.log` has it, and the next Play says it again if still true). While "Opening Steam…" is up on Home, the card waits behind it, as built |
| Gamepad | It takes no focus. B closes it and does nothing else; the next B goes back as usual. Play stays one press away |
| Screen reader | `role="status"`, `aria-live="polite"`, named by its title; the X is "Dismiss". The icon is hidden, the words say it all |

**How (for the Engineer, a proposal).** `onPreparing` recognises T1, T2 and T2b, compared whole, keeps the text and returns. `play()`: on success it moves the text to the open game (a new field beside `playingPath`; null when there is none); on an error it drops it. `showQuickExit` (called at `game-exited`, before `playingPath` is cleared) puts `{ game, graphics }` in `app.quickExit`, or adds `graphics` to the quick exit, and clears the field. `cardText` words it. Esc, B, X, the place, the order with other cards: as they are.

## 3. Checks
Boxes +/- 1 px. Sizes: 1280x800 and 720x600; Home also 1920x1080.

| # | Check |
|---|---|
| V1 | From Play until the game ends: no `.qx`, no toast with T1, T2 or T2b, and the line alone opens no set-up card |
| V2 | Within 1 s after `game-exited`: exactly one `.qx`; title and body are the exact texts of section 1; it is still there after 15 s |
| V3 | Other views: right and bottom gap 20 px, width `min(380, window - 40)`. X 24x24, 13 px from the right edge, 16 px from the top (+/- 0.5) |
| V4 | Home: left 5 % of the window, bottom = Play top - 24u, width `--home-slot`; overlaps none of Play, "…", panel, selection frame, top bar. X 40u x 40u, 16u from the right, 14u from the top (+/- 0.5) |
| V5 | In the card: 1 button (Dismiss); no `.logrow`, `.path`, `.opensteam`. No text scrolls sideways or is cut, also with the long title |
| V6 | The focus is where it was before the card came. Tab reaches the X, with a visible ring |
| V7 | One Esc (or B) removes the card and the view is the same; X removes it; Play removes it before the Playing banner is drawn |
| V8 | (unit test) Quick exit with a text: one `.qx`, quick-exit title, the added sentence is last in the body, the log row is there |
| V9 | A start that fails after T1: the error toast, and no `.qx`; a later good start and end of that game shows none |
| V10 | Game A open with T1, a press on B is refused: when A ends, the card names A |
| V11 | A Steam failure in the place when the game ends: it stays, one `.qx` |
| V12 | T4 is the set-up card's status for the raw put-back line. T3 begins with `DXMT could not be set up`; on Home the toast is one line and the reason may be cut, as every toast there |

V8 to V11, the words of T2b and the "two sentences" row are unit tests (`quickExit.test.js` and a store test); the rest is seen in the screenshots:

| Scenario (`scripts/ui-shots`) | Shows |
|---|---|
| `library:quick-exit:dxvk` | Play, the T1 line, the Playing banner without a card, the end, the card (V1, V2, V3, V5, V6) |
| `library:quick-exit:parts` | T2, with the long title |
| `home:quick-exit:dxvk` | V4, then Esc (V7) |

The picture `library:quick-exit:dxvk-closed` (V8) is replaced by a unit test: the card is the quick-exit one, with one sentence more. The existing `quick-exit` scenarios must give the same result as before.

## 4. Not verified
- Nothing was run or drawn: this is by reading the code. The Tester looks at the pictures.
- Whether macOS gives the page the gamepad while a game is in front: the code has no check for it; not tried.
- That VoiceOver speaks the card when it comes: not tried, for this card or the quick-exit one.
- If vuretro is quit during the game, the card is not shown; the log has it.
