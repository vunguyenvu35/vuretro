---
id: SCREEN-SEC-AUDIT-1.3
status: draft; decided on recommendation, for the user's final review (section 10); not built
date: 2026-12-29
author-role: designer
sources: >
  docs/01-business-analysis/spec/data-files.md, part 2 (REQ-DATA-16 to 18, 20, 21); tech-design.md, section 4 (TA: proposed words), and on the branch
  design/SEC-AUDIT-1.3-S2 at f83f932 section 14 (contract, states) and ADR-014 (Proposed);
  PC-QUICKEXIT-1, STEAM-STARTING-1 and UI-09 screen specs; code read at 8640b5d: QuickExitCard, Toasts, PlayingBanner, HomeEmpty, App (.svelte),
  steamOpening.js, homeLayout.js, store.svelte.js. No reference product was used.
links: SEC-AUDIT-1.3, SEC-AUDIT-1.2 (docs/04-wbs/backlog.md); mockup.html, mockup/board.png; ../../04-wbs/context/SEC-AUDIT-1.3.md
---
Role: designer

# Screen spec: a damaged file, a file that cannot be opened, a save that failed

Final revision (4), the same day. It follows the contract and the page rules of the TA (tech-design 14.4 and 14.5 at f83f932) and the BA's final part 2 of data-files.md (16c, 16d, 17a, 17b, 18a to 18f). It replaces the rules of revisions 2 and 3 where they differ.

![Seventeen numbered pictures: the card on Home, on another page and on Home without games, the toast after a late save, and the other texts of the card.](mockup/board.png)

Rendered from `mockup.html` by `render-mockup.sh`. Numbers in brackets, such as [1], are its pictures.

## 1. Purpose
The person learns, once and in plain words, that something vuretro remembers is damaged, cannot be read, or is not saved; what is safe; and what to do. If all is well, nothing is ever seen.

## 2. The rule in short
- **One card**, in the layout and the place of the message card (`QuickExitCard`). No new kind of notice, no dialog, no question, no setting.
- It has no timer: it says something the person cannot find anywhere else in the app.
- It has at most one button, "Show in folder". It offers no repair, no reset and nothing that deletes. A game folder that is kept has no button here or anywhere else.

## 3. States
"14.5" is the number in the TA's table; `kind` and `why` are the fields of ADR-014.

| State | 14.5 | When | Title | Goes |
|---|---|---|---|---|
| L1 library, part [1] | 1 | `part` | N1 | X |
| L2 library, whole [6] | 2 | `whole` | N2 | X |
| S1 settings [3][7] | 3 | `part` or `whole` | N3 | X |
| LS both damaged [8] | 1 to 3 | both files damaged at the same load, and both with a copy or both without | N4: one card, not two | X |
| the same, no copy [12] | 4 | `copied` is false | as above, with NOCOPY and no row | X |
| O cannot be opened [9][10][11] | 5 | `unreadable`; one file or both | N5, N6, N7 | X |
| A is away [13] | 6 | `away`; one file or both | N10, N11 | X |
| F not saved yet [2][5][14] | 7, 8, 10 | `diskFull`, `cannotWrite`, `notMarked` | N8 | X, or by itself when that file is saved |
| G not being saved [15][16] | 9; and 5, 6 after O or A was closed | `appeared`; and `unreadable`, `away` | N12 | as F |
| F0 saved after all [4] | 12 | a file that F or G told about is saved | toast N9 | 4.2 s, as every toast |
| none | | missing, newer, or all is well | nothing | |

- L1 to A show after the first list of games is on the page, at most 300 ms later. Never over the loading state.
- F and G show at most 1 s after the failed save. A further failure for the same reason changes nothing while the card shows or after X. When the reason changes, the text changes in place, or the card comes again if it was closed (a new `id`).
- **F and G are two texts on purpose.** In F another try can work. In G none can help in that run, so "tries again" would be a false hope; it says that changes are not kept and what to do.
- **One file, one card.** While O or A is open, a refused save of that same file shows nothing. When it is closed, the page keeps the last `tries` of that file (0 when it saw none); as soon as `tries` is higher, G shows, once. The other file is told at any time.
- Both files damaged, both not to be opened, both away, or both with the same reason of F: one card, and X closes both. G is always for one file. Otherwise one after the other, in the order of section 6, then settings before library.
- F0 shows also when X had closed the card. **Not after a restore:** there the waiting changes are dropped, not saved. The page knows that a restore is running.
- NOCOPY goes when `copied` becomes true.
- Starting a game does not close the card, unlike a quick-exit card: L and S are told once only, and must not vanish unread.
- Changing page keeps it; it takes the place of the new page. A closed card is remembered by the page only, so a reload of the page may bring it back. The app reloads the page only after a restore, which sets new states anyway.

## 4. Texts
Exact, curly apostrophes. The app's name is written "Vuretro", as on the Steam cards.

| # | Where | Text |
|---|---|---|
| N1 | L1 title | `Some library information was damaged` |
| | L1 body | `Play time, favorites, names or collections may be missing for {n} games.` + SAFE. One: `for 1 game`. `games` null: `for some games` |
| N2 | L2 title | `Your library information could not be read` |
| | L2 body | `Play time, favorites, names and collections start again from empty.` + SAFE |
| N3 | S1 title | `Your settings file was damaged` |
| | S1 body | `Some settings are back to their standard values.` + LINK + SAFE |
| N4 | LS title | `Your library and settings were damaged` |
| | LS body, library in part | `Play time, favorites, names or collections may be missing for {n} games, and some settings are back to their standard values.` + LINK + SAFE. {n} as in N1 |
| | LS body, library whole | `Play time, favorites, names and collections start again from empty, and some settings are back to their standard values.` + LINK + SAFE |
| N5 | O title, library | `Vuretro cannot open its library file` |
| | body | `The file was left as it is.` + NOW-L + AGAIN |
| N6 | O title, settings | `Vuretro cannot open its settings file` |
| | body | `The file was left as it is.` + NOW-S + AGAIN |
| N7 | O title, both | `Vuretro cannot open two of its files` |
| | body | `The files were left as they are.` + NOW-B + AGAIN, with `the files` |
| N8 | F title | `Your last changes are not saved yet` |
| | `diskFull` | `The disk is full, so free some space.` + RETRY + RELINK |
| | `cannotWrite` | `Vuretro could not write to its data folder. Check that your account can write there.` + RETRY + RELINK |
| | `notMarked` | `Vuretro could not protect the folders of your Windows games, so your settings are not saved. Check that your account can change that folder.` + RETRY + RELINK |
| N9 | F0 toast, info | `Your changes are saved now.` |
| N10 | A title | `Vuretro cannot find its library file` / `… its settings file` |
| | body | `It is a link to a place that is not there, for example on a drive that is not connected.` + SEE-L or SEE-S + DRIVE |
| N11 | A title, both | `Vuretro cannot find two of its files` |
| | body | `The library file and the settings file are links to a place that is not there, for example on a drive that is not connected.` + SEE-B + DRIVE |
| N12 | G title | `Your changes are not being saved` |
| | `appeared` | `A settings file appeared after Vuretro started. It was left as it is, and changes you make now are not kept. To use that file, close Vuretro and start it again.` Library: `A library file` |
| | `unreadable` | `Vuretro could not open its settings file at the start, so changes you make are not kept.` + AGAIN. Library: `its library file` |
| | `away` | `Vuretro could not find its settings file at the start.` + DRIVE. Library: `its library file` |
| SAFE | | ` Your game files and saves were not touched.` |
| NOCOPY | last, when `copied` is false | ` No copy of the file could be made, so it stays as it is, and changes you make are not saved.` Both files: ` No copies of the files could be made, so they stay as they are, and changes you make are not saved.` |
| LINK | only when no folder is linked now | ` If you had linked a folder, link it again to see its games.` |
| RELINK [17] | only when the settings wait, and the person linked a folder in this run and those settings were not saved since | ` If the folder you linked is gone after that, link it again.` |
| SEE-L | | ` For now, play time, favorites, names and collections do not show.` |
| NOW-L | | ` For now, play time, favorites, names and collections do not show, and changes you make are not kept.` |
| SEE-S | | ` For now, Vuretro uses standard settings and does not see a linked folder.` |
| NOW-S | | ` For now, Vuretro uses standard settings and does not see a linked folder, and changes you make are not kept.` |
| SEE-B | | ` For now, your library information and settings are not used.` |
| NOW-B | | ` For now, your library information and settings are not used, and changes you make are not kept.` |
| AGAIN | | ` Close Vuretro, make sure your account can open the file, then start Vuretro again.` |
| DRIVE | | ` Changes you make are not kept until you connect the drive, then close Vuretro and start it again.` |
| RETRY | | ` Vuretro tries again at your next change and when you close it. Closing it can still lose the changes.` |
| X | `aria-label` | `Dismiss` |

**The row under the text**, label left, button "Show in folder" right:

| State | Label | "Show in folder" picks out |
|---|---|---|
| L1, L2, S1, LS with a copy | `A copy was kept.` Both files: `Copies of both files were kept.` | the copy in `damaged/` (`show`); both files: that of the library, the other lies beside it |
| O | the file name, mono: `library.json`, `settings.json`, or `library.json, settings.json` | the file (`show`); both: the library file |
| F `cannotWrite` | `Data folder` | the data folder (the page has its path, `overview.data_dir`) |
| F `notMarked` | `Folder native/pc in the data folder` | the data folder |
| all others, and whenever `show` is null | no row | |

The label is the app's own "Show in folder", because the file is picked out as everywhere else. If the Finder does not open, the card stays.

Not said: reason codes, "JSON", a full path, how a file got damaged. The log has the details.

## 5. Place

| Page | Place |
|---|---|
| Not Home | that of the message card: right 20, bottom 20, width `min(380px, 100vw - 40px)`. With a game open: 10 px above the Playing banner. Toasts stand 10 px above the card |
| Home | the slot of the message card: left 5vw, bottom = Play top - 24u, width `--home-slot`. With a game open: 12u above the banner |
| **Home without games** [3] | there is no Play, and in a low window the slot is over the Import buttons. So: left 5vw, bottom 5vh, width `min(1280u, 90vw)`; never above the lowest button's bottom + 8 px (a longer text scrolls inside). This page is likely here, because a lost linked folder can empty the library. While the demo is open the card waits |

Layout, sizes and colours are those of `QuickExitCard` 3.1 and 3.2, with its warning chip. The row is its log row. No new token, no new colour. Dark only, as the app.

Heights in the mockup (system font): off Home about 120 to 220 px; Home at u 0.7: 132 px [1][3].

## 6. Order: what can still be lost goes first
This card and the message card share one place, so only one shows; the others wait and come after it, at most 300 ms later.

| Order | What | Why |
|---|---|---|
| 1 | Play's Steam card and "Opening Steam…", **on Home only** (off Home they stand elsewhere) | they answer the press just made and go by themselves |
| 2 | **F, then G, O and A** | changes are being lost now, and the person can stop it |
| 3 | the message card (quick exit, Steam did not open) | a full disk can be the very reason a game closed, so F comes before it |
| 4 | **LS, L, S** | it is past; nothing gets worse by waiting |
| 5 | "Windows components" notice, then the notice about Steam's fix | as today |

- For every other card and for the toasts, this card **counts as the message card**: STEAM-STARTING-1 section 6 and 6.1 and the lift of the toasts hold without change.
- A toast on Home covers the slot for its few seconds; the card is hidden meanwhile, as the message card is.
- F or G arrives while a card of a lower order shows: it takes the place, the other comes back after it.
- Dialogs, menus and the wizard are drawn above it.
- A waiting quick-exit card still ends when a game is started, as today.

## 7. Keyboard, pad, screen reader, motion
- The card takes no focus. Tab reaches "Show in folder", then X. If the focus was in the card when it goes, it moves as in STEAM-STARTING-1 section 7.
- Esc and pad B close it as they close the message card: the first press closes the card and does nothing else.
- With a pad "Show in folder" is not reached; all the information is in the text.
- `role="status"`, polite, read once per state. Changing page reads nothing again.
- Fade in 200 ms, gone at once; no fade with reduced motion.

## 8. What the page is told: the contract of ADR-014
Used as the TA wrote it (section 14.4 at f83f932). `start` has one entry per file. `unsaved` is a list of `{ id, file, tries, why }`, at most one entry per file, empty when all is saved. The page uses `tries` for the rule "One file, one card" and closes a card by `id`. `copied` and `show` follow the present: they change, with an event, when a later try makes the copy. No request is open.

## 9. Measurable criteria
Page with the mock, 1280 x 800 unless stated; +/- 1 px, times +/- 100 ms. Boxes from `getBoundingClientRect`.

| ID | Check |
|---|---|
| VDN-1 | All good, newer or missing file: no card and no toast, on Home and in the Library |
| VDN-2 | Every state of section 3, for each file and for both where section 4 has a text: title, body, label and button are exactly those of section 4. `games` = 1, 3 and null |
| VDN-3 | S1 and LS with a folder linked now: no LINK sentence. Without: it is there |
| VDN-4 | `copied` false: NOCOPY is there, no row and no button. It becomes true while the card shows: NOCOPY goes, the row comes. `show` null: no row. One file with a copy and one without: two cards, one after the other |
| VDN-5 | Not Home: right 20, bottom 20, width 380; at 720 wide too. Padding, chip 30 x 30 and X 24 x 24 as `QuickExitCard` |
| VDN-6 | Home, 1280 x 800, 1000 x 640 and 1920 x 1080: left 5 % of the width, bottom = Play top - 24u, width `--home-slot`; overlap with Play, "…", the panel and the shelf frame is 0 px, for the longest texts (N6, N10 settings, N8 `notMarked` with RELINK) |
| VDN-7 | Home without games, same three sizes, with "Try the demo" shown, for each title N2 to N12: overlap with every button is 0 px, gap at least 8 px; left 5 %, bottom gap 5 % of the height. At 1000 x 640 N3 needs no scrolling |
| VDN-8 | A game open: 10 px (not Home) or 12u (Home) between the card and the Playing banner; the middle of Stop takes a click. A toast off Home: 10 px above the card |
| VDN-9 | L1 at start: not in the page while the list loads; there at most 300 ms after the first tiles |
| VDN-10 | L1 is still there after 60 s, after a change of page and after a game was started and closed. After X it is gone, also after 10 further events with the same `id` |
| VDN-11 | F at most 1 s after the failed save. Five more failures: one card, read once. After X, a further failure for the same reason: no card; for another reason: the card again |
| VDN-12 | Saving works again: F gone within 300 ms and one toast N9; the same toast if X had closed F. No F before: no toast. During a restore: no toast. A later failure: F again |
| VDN-13 | For O and for A, settings: five refused saves while the card is open: no further card. X: still nothing. The next refused save (`tries` higher): G once, with the text of that reason and no "tries again". X, five more: nothing. At any point a full disk and a library save: F for the library; it is saved: F goes and N9 shows, although the settings still wait. The same with the two files changed over |
| VDN-14 | F with a quick exit at the same time: F shows, the quick-exit card not; X on F: the quick-exit card at most 300 ms later. L1 with a quick exit: the other way round. At every sample (50 ms) at most one of them is drawn |
| VDN-15 | Home, "Opening Steam…" and L1: only the Steam card; L1 after it. Library: both, with no overlap |
| VDN-16 | "Show in folder": one `reveal_path` with the path of section 4; the card stays |
| VDN-16b | RELINK: there after a folder was linked and that save failed, for each reason of F; not there in G, when no folder was linked in this run, when only the library waits, or when the settings were saved since |
| VDN-17 | The focused element is the same before and after the card appears. Esc on Home: the card goes and Home stays; a second Esc goes to the Library |
| VDN-18 | Contrast: title, text and label at least 4.5:1 on the card; X and chip icon at least 3:1 |
| VDN-19 | No button or link of the card deletes, resets or repairs; buttons are "Show in folder" and X only. No text holds a full path, a reason code or "JSON"; the file names and `native/pc` in the label are the one exception |
| VDN-20 | Reduced motion: no animation |

## 10. For the user's final review
Not seen by the user yet; all decided on recommendation.

| # | Choice | Other way |
|---|---|---|
| 1 | The look and the words of the card, `mockup/board.png` | |
| 2 | The card stays until it is closed, also while a game is open | gone after some seconds; it could be missed, and L and S come only once |
| 3 | "Your changes are saved now." after a late save | the card only goes, and the person has to guess |
| 4 | An unsaved change is told before "the game closed right after it started" | the other order |
| 5 | When a file cannot be opened, or its drive is away: told at the start, and once more at the first change after that card was closed | only at the start |

## 11. Compared with the BA's criteria
Read once against the final text of 16a to 18f, 2026-12-29. Every criterion has its text here. No difference is left.

D4, a way to free the name of a kept folder: **not designed**, on the coordinator's instruction (no button that deletes a kept game folder). The existing message in the wizard stays.

## 12. Known differences
None yet: nothing is built. The mockup uses the system font where Inter is not installed, so line breaks can differ. Picture 3 is drawn at 88 %. Its backgrounds are real pages with sample data.
