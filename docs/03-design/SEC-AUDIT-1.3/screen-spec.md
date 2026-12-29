---
id: SCREEN-SEC-AUDIT-1.3
status: draft; decided on recommendation, for the user's final review (section 10); not built
date: 2026-12-29
author-role: designer
sources: >
  docs/01-business-analysis/spec/data-files.md, part 2 (REQ-DATA-16 to 18, 20, 21); tech-design.md, section 4 (TA: proposed words, outline);
  PC-QUICKEXIT-1, STEAM-STARTING-1 and UI-09 screen specs; code read at 8640b5d: QuickExitCard, Toasts, PlayingBanner, HomeEmpty, App (.svelte),
  steamOpening.js, homeLayout.js, store.svelte.js. No reference product was used.
links: SEC-AUDIT-1.3, SEC-AUDIT-1.2 (docs/04-wbs/backlog.md); mockup.html, mockup/board.png; ../../04-wbs/context/SEC-AUDIT-1.3.md
---
Role: designer

# Screen spec: a damaged file, a file that cannot be opened, a save that failed

![Eleven numbered pictures: the card on Home, on another page and on Home without games, the toast after a late save, and the other texts of the card.](mockup/board.png)

Rendered from `mockup.html` by `render-mockup.sh`. Numbers in brackets, such as [1], are its pictures.

## 1. Purpose
The person learns, once and in plain words, that something vuretro remembers is damaged, cannot be read, or is not saved; what is safe; and what to do. If all is well, nothing is ever seen.

## 2. The rule in short
- **One card**, in the layout and the place of the message card (`QuickExitCard`). No new kind of notice, no dialog, no question, no setting.
- It has no timer: it says something the person cannot find anywhere else in the app.
- It has at most one button, "Show folder". It offers no repair, no reset and nothing that deletes. A game folder that is kept has no button here or anywhere else.

## 3. States

| State | When | Title | Goes |
|---|---|---|---|
| L1 library, part [1] | part of `library.json` was damaged | N1 | X |
| L2 library, whole [6] | nothing of it could be read | N2 | X |
| S1 settings [3][7] | `settings.json` was damaged, in part or whole | N3 | X |
| LS both damaged [8] | L1 or L2, and S1, at the same load | N4: one card, not two | X |
| O cannot be opened [9][10][11] | a file is there but does not open; one file or both | N5, N6, N7 | X |
| F save failed [2][5] | a save failed | N8 | X, or by itself when a save works again |
| F0 saved after all [4] | a save works again and F was shown since the last good save, also if X closed it | toast N9 | 4.2 s, as every toast |
| none | file missing, file from a newer version, or all is well | nothing | |

- L1 to O show after the first list of games is on the page, at most 300 ms later. Never over the loading state.
- F shows at most 1 s after the failed save. A further failure changes nothing while the card shows or after X. If the reason changes while it shows, the text changes in place.
- **O says it already.** While a file cannot be opened, a refused save of that same file shows no F: the card said that changes are not kept. A failed save of the other file does show F.
- One file cannot be opened and the other is damaged: O first; L or S after it is closed.
- Starting a game does not close the card, unlike a quick-exit card: L and S are shown once only, and must not vanish unread.
- Changing page keeps it; it takes the place of the new page. A page reload brings back a card that was not closed, and not one that was.

## 4. Texts
Exact, curly apostrophes. The app's name is written "Vuretro", as on the Steam cards. The number of games is a real count.

| # | Where | Text |
|---|---|---|
| N1 | L1 title | `Some library information was damaged` |
| | L1 body | `Play time, favorites, names or collections may be missing for {n} games.` + SAFE. One: `for 1 game`. Count not known: `for some games` |
| N2 | L2 title | `Your library information could not be read` |
| | L2 body | `Play time, favorites, names and collections start again from empty.` + SAFE |
| N3 | S1 title | `Your settings file was damaged` |
| | S1 body | `Some settings are back to their standard values.` + LINK + SAFE |
| N4 | LS title | `Your library and settings were damaged` |
| | LS body | `Play time, favorites, names or collections may be missing, and some settings are back to their standard values.` + LINK + SAFE |
| N5 | O title, library | `Vuretro cannot open its library file` |
| | body | `The file was left as it is. For now, play time, favorites, names and collections do not show, and changes you make are not kept.` + AGAIN |
| N6 | O title, settings | `Vuretro cannot open its settings file` |
| | body | `The file was left as it is. For now, Vuretro uses standard settings and does not see a linked folder, and changes you make are not kept.` + AGAIN |
| N7 | O title, both | `Vuretro cannot open two of its files` |
| | body | `The files were left as they are. For now, your library information and settings are not used, and changes you make are not kept.` + AGAIN, with `the files` |
| N8 | F title | `Your last changes are not saved yet` |
| | F body, disk full | `The disk is full, so free some space.` + RETRY |
| | F body, any other reason | `Vuretro could not write to its data folder. Check that your account can write there.` + RETRY |
| N9 | F0 toast, info | `Your changes are saved now.` |
| SAFE | | ` Your game files and saves were not touched.` |
| LINK | only when no folder is linked now | ` If you had linked a folder, link it again to see its games.` |
| AGAIN | | ` Close Vuretro, make sure your account can open the file, then start Vuretro again.` |
| RETRY | | ` Vuretro tries again at your next change and when you close it. If that fails too, the changes are lost.` |
| X | `aria-label` | `Dismiss` |

**The row under the text**, label left, button "Show folder" right:

| State | Label | "Show folder" opens |
|---|---|---|
| L1, L2, S1, LS | `A copy of the damaged file was kept.` Two copies: `Copies of both files were kept.` **No copy: no row** | `damaged/` |
| O | the file name, mono: `library.json`, `settings.json`, or `library.json, settings.json` | the data folder |
| F, other reason | `Data folder` | the data folder |
| F, disk full | no row | |

The label is "Show folder", not the app's "Show in folder", because no single file is picked out. If the folder does not open: the existing error toast with the reason; the card stays.

Not said: reason codes, "JSON", a path, how a file got damaged. The log has the details.

## 5. Place

| Page | Place |
|---|---|
| Not Home | that of the message card: right 20, bottom 20, width `min(380px, 100vw - 40px)`. With a game open: 10 px above the Playing banner. Toasts stand 10 px above the card |
| Home | the slot of the message card: left 5vw, bottom = Play top - 24u, width `--home-slot`. With a game open: 12u above the banner |
| **Home without games** [3] | there is no Play, and in a low window the slot is over the Import buttons. So: left 5vw, bottom 5vh, width `min(1280u, 90vw)`; never above the lowest button's bottom + 8 px (a longer text scrolls inside). This page is likely here, because a lost linked folder can empty the library. While the demo is open the card waits |

Layout, sizes and colours are those of `QuickExitCard` 3.1 and 3.2, with its warning chip. The row is its log row. No new token, no new colour. Dark only, as the app.

Heights in the mockup (system font): off Home 121 to 204 px; Home at u 0.7: 132 px [1][3].

## 6. Order: what can still be lost goes first
This card and the message card share one place, so only one shows; the others wait and come after it, at most 300 ms later.

| Order | What | Why |
|---|---|---|
| 1 | Play's Steam card and "Opening Steam…", **on Home only** (off Home they stand elsewhere) | they answer the press just made and go by themselves |
| 2 | **F, then O** | changes are being lost now, and the person can stop it |
| 3 | the message card (quick exit, Steam did not open) | a full disk can be the very reason a game closed, so F comes before it |
| 4 | **LS, L, S** | it is past; nothing gets worse by waiting |
| 5 | "Windows components" notice, then the notice about Steam's fix | as today |

- For every other card and for the toasts, this card **counts as the message card**: STEAM-STARTING-1 section 6 and 6.1 and the lift of the toasts hold without change.
- A toast on Home covers the slot for its few seconds; the card is hidden meanwhile, as the message card is.
- F arrives while a card of a lower order shows: F takes the place, the other comes back after it.
- Dialogs, menus and the wizard are drawn above it.
- A waiting quick-exit card still ends when a game is started, as today.

## 7. Keyboard, pad, screen reader, motion
- The card takes no focus. Tab reaches "Show folder", then X. If the focus was in the card when it goes, it moves as in STEAM-STARTING-1 section 7.
- Esc and pad B close it as they close the message card: the first press closes the card and does nothing else.
- With a pad "Show folder" is not reached; all the information is in the text.
- `role="status"`, polite, read once per state. Changing page reads nothing again.
- Fade in 200 ms, gone at once; no fade with reduced motion.

## 8. Assumptions about ADR-014 (the TA writes it on another branch)

| # | The page can learn |
|---|---|
| A1 | at start and after a reload: for each of the two files, one of good, damaged in part, damaged whole, cannot be opened. "Newer" and "missing" reach the page as good |
| A2 | for the damaged library: the number of games touched, or "not known" |
| A3 | for each damaged file: whether a copy exists now |
| A4 | whether this start is one that must tell (16f), so that the page stores nothing between starts |
| A5 | when a save fails: which file, and one of two reasons, disk full or anything else. A read-only file, a mark `kept` that cannot be made, a copy that cannot be made and a file that appeared later are all "anything else" |
| A6 | when saving works again: only when nothing at all is waiting to be saved any more, in both files |
| A7 | a card that was closed stays closed over a reload of the page: the app is told, or the page keeps it for this run. A new load after a restore can give new states |
| A8 | "Show folder" is a request by name (copies, or data folder), never a path from the page |
| A9 | whether a folder is linked now: the page has it already (`overview.rom_dir`) |

If one does not hold, the TA says so and the spec follows; A2 has its text already.

## 9. Measurable criteria
Page with the mock, 1280 x 800 unless stated; +/- 1 px, times +/- 100 ms. Boxes from `getBoundingClientRect`.

| ID | Check |
|---|---|
| VDN-1 | All good, newer or missing file: no card and no toast, on Home and in the Library |
| VDN-2 | Each state L1, L2, S1, LS, O (three), F (two): title, body, label and button are exactly those of section 4. `n` = 1, 3 and not known |
| VDN-3 | S1 and LS with a folder linked now: no LINK sentence. Without: it is there |
| VDN-4 | No copy: no row and no "Show folder" in L1, L2, S1, LS |
| VDN-5 | Not Home: right 20, bottom 20, width 380; at 720 wide too. Padding, chip 30 x 30 and X 24 x 24 as `QuickExitCard` |
| VDN-6 | Home, 1280 x 800, 1000 x 640 and 1920 x 1080: left 5 % of the width, bottom = Play top - 24u, width `--home-slot`; overlap with Play, "…", the panel and the shelf frame is 0 px, for the longest text (N6) |
| VDN-7 | Home without games, same three sizes, with "Try the demo" shown, for each of N2 to N8: overlap with every button is 0 px, gap at least 8 px; left 5 %, bottom gap 5 % of the height. At 1000 x 640 N3 needs no scrolling |
| VDN-8 | A game open: 10 px (not Home) or 12u (Home) between the card and the Playing banner; the middle of Stop takes a click. A toast off Home: 10 px above the card |
| VDN-9 | L1 at start: not in the page while the list loads; there at most 300 ms after the first tiles |
| VDN-10 | L1 is still there after 60 s, after a change of page and after a game was started and closed. After X it is gone, also after a reload |
| VDN-11 | F at most 1 s after the failed save. Five more failures: one card, read once. After X, a further failure: no card |
| VDN-12 | Saving works again: F gone within 300 ms and one toast N9; the same toast if X had closed F. No F before: no toast. A later failure: F again |
| VDN-13 | O for the library, then a refused save of the library: no F. A failed save of the settings: F |
| VDN-14 | F with a quick exit at the same time: F shows, the quick-exit card not; X on F: the quick-exit card at most 300 ms later. L1 with a quick exit: the other way round. At every sample (50 ms) at most one of them is drawn |
| VDN-15 | Home, "Opening Steam…" and L1: only the Steam card; L1 after it. Library: both, with no overlap |
| VDN-16 | "Show folder": one request for the right folder (section 4); the card stays |
| VDN-17 | The focused element is the same before and after the card appears. Esc on Home: the card goes and Home stays; a second Esc goes to the Library |
| VDN-18 | Contrast: title, text and label at least 4.5:1 on the card; X and chip icon at least 3:1 |
| VDN-19 | No button or link of the card deletes, resets or repairs; buttons are "Show folder" and X only. No text holds a path, a reason code or "JSON"; the file names in the label are the one exception |
| VDN-20 | Reduced motion: no animation |

## 10. For the user's final review
Not seen by the user yet; all decided on recommendation.

| # | Choice | Other way |
|---|---|---|
| 1 | The look and the words of the card, `mockup/board.png` | |
| 2 | The card stays until it is closed, also while a game is open | gone after some seconds; it could be missed, and L and S come only once |
| 3 | "Your changes are saved now." after a late save | the card only goes, and the person has to guess |
| 4 | An unsaved change is told before "the game closed right after it started" | the other order |
| 5 | A file that cannot be opened is told once per start; refused saves of it are not told again | a second card that says the same |

## 11. For the BA
- 18a says every failed save is told. The rule "O says it already" (section 3) is an exception for a file that cannot be opened. Please add it, or say no.
- 16c says the notice tells the person to link the folder again. The sentence is left out when a folder is still linked. Please add it.
- REQ-DATA-21: if a new link cannot be saved, F is the only sign. It is enough as a text; no words of its own.
- D4, a way to free the name of a kept folder: **not designed**, on the coordinator's instruction (no button that deletes a kept game folder). The existing message in the wizard stays.

## 12. Known differences
None yet: nothing is built. The mockup uses the system font where Inter is not installed, so line breaks can differ. Picture 3 is drawn at 88 %. Its backgrounds are real pages with sample data.
