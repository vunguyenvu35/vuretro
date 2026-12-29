---
id: SCREEN-BACKUP-SYSTEM-1
status: draft; decided on recommendation, for the user's final review (section 8); not built
date: 2026-12-29
author-role: designer
sources: >
  docs/01-business-analysis/spec/backup.md at 07129f4 (T1 to T9, REQ-BACKUP-01 to 08); tech-design.md at 3b0a974 (TA: contract, codes, rulings in section 9); PLAY-LOCK-01 and PC-QUICKEXIT-1 screen specs;
  SEC-AUDIT-1.1 and SEC-AUDIT-1.3 screen specs on the branch design/NOTICES-RESUME at d7d98f5; code read at a93a700, not run: Backup, ConfirmDialog,
  Toasts, QuickExitCard (.svelte), ui.svelte.js, store.svelte.js. No reference product was used.
links: BACKUP-SYSTEM-1, BACKUP-WORDS-1, BACKUP-OVERWRITE-1 (docs/04-wbs/backlog.md); mockup.html, mockup/board.png
---
Role: designer

# Screen spec: a backup with memory cards, and what it does not hold

![Eighteen numbered pictures: the Back up row, the messages while a game is open, three restore questions, the cards about memory cards left out, two failed backups, and the messages when Play waits.](mockup/board.png)

Rendered from `mockup.html` by `render-mockup.sh`. Numbers in brackets, such as [1], are its pictures.

## 1. Purpose and rule
A person who makes or restores a backup knows, before it matters, which saves are in it. Only words change, in parts the app already has: the row, the question, the toast and the message card. No new tick, no setting, no new part, no new colour.

No text says or suggests that a Dreamcast or PS2 game can be played: "if you have any" is said of the cards (08f).

## 2. Texts on the page and in the question
Exact, curly quotation marks. `{game}` is the title the page shows for the open game.

| # | Where | Text |
|---|---|---|
| T1 [1] | row Back up | `Saves your settings, favorites, collections, controls, cheats and game names in one file. Not in it: games, BIOS files, and the saves of Windows, Steam and native games.` |
| T2 [1] | first tick | `Saves and save states of console games`, then quieter, in `--muted`: `(and Dreamcast and PS2 memory cards, if you have any)` |
| T4 [4][5][6] | question, line 1 | `• Made on {when} by Vuretro {version}.` (as today) |
| | line 2, saves in the file | `• Replaces your settings, favorites, collections, controls, cheats and the saves of console games.` |
| | line 2, none in the file | `• Replaces your settings, favorites, collections, controls and cheats. This backup has no game saves.` |
| | line 3 | `• Not changed, and never in a backup: your games, BIOS files, cores, and the saves of Windows, Steam and native games.` |
| | line 4, a good card in the file | `• What you have now, memory cards too, is copied to the “backups” folder first.` |
| | line 4, else | `• What you have now is copied to the “backups” folder first.` |
| T3 | warning block of the question | `Each {cards} memory card in this backup replaces your whole card. The saves of all games on it are replaced, also those made after the backup.` |
| T7 [2][3] | toast, info | `Close {game} first, then back up.` / `Close {game} first, then restore.` |
| T8 [17][18] | toast, info | `Wait until the backup is done, then play.` / `Wait until the restore is done, then play.` |

- `{cards}`: `Dreamcast`, `PS2`, or `Dreamcast and PS2`: only the consoles with a good card in the file. No good card: no block. "Each" is true for one card and for eight, and does not touch a card that is not in the file.
- T3 uses the `warn` block that the question already has, so the one thing that can cost a save stands apart from the list. Title, buttons, icon and the focus on Cancel stay.
- The row Restore, the tick Cover pictures and `Restored N files. Reloading…` stay as they are.
- T7: both buttons stay enabled while a game is open, because a dead button cannot say why. The same text while the game is only starting. If the backend refuses after the page looked (`gameOpen`), the page shows this same text, never the raw error. `Close the game first, then …` only if there is no title.
- Native games: the game itself decides where it saves, so a backup does not hold it (tech-design, section 9). The word is that of the sidebar, "Native games".
- T8: Play looks as always; only a press answers. It is short because a toast on Home is one line.

## 3. The message card: T5, T6 and T9
Layout, place, colours and keys are those of the message card (`QuickExitCard`, PC-QUICKEXIT-1 3.1 and 3.2). It has no timer and goes with X, Esc or pad B, so it cannot vanish unread (03e). Under the text: a label with the button "Show in folder", then the names in the mono line, one line per console: `Dreamcast: vmu_save_A1.bin, vmu_save_B1.bin`. Without a file name: `PS2: folder memcards`, `Dreamcast: folder dc`.

| | Title, one | Title, several, or a folder | Label |
|---|---|---|---|
| T5 [7][8][9] | `A memory card is not in the backup` | `Some memory cards are not in the backup` | `Left out` |
| T6 [10][15][16] | `A memory card was not restored` | `Some memory cards were not restored` | `Not restored` |
| T9 [11] | `Your old memory card was kept` | `Your old memory cards were kept` | `Kept as`, with the **new** file name |

`why` is the code of the TA's contract (tech-design, section 3).

| | `why` | Text |
|---|---|---|
| T5 | `size` [7] | `The file is not a complete memory card. Everything else was saved. Put a good copy in its place, then back up again.` |
| | `link`, `notFile`, `unreadable` with a file name | `Vuretro could not read it as a memory card. Everything else was saved. Check this file, then back up again.` |
| | `unreadable`, no file name [9] | `Vuretro could not open the folder they are in. Everything else was saved. Check that your account can open it, then back up again.` |
| | several, any reasons [8] | `Vuretro could not read them as memory cards. Everything else was saved. Check these files, then back up again.` |
| T6 | damaged in the backup: `damaged`, `size` [10] | `It is damaged in the backup. A card you already had is unchanged. Everything else was restored.` |
| | not damaged: `link`, `notFile`, `unreadable`, `notKept` [15] | `The card in the backup is good, but Vuretro could not put it in its place. What is there now is unchanged. Everything else was restored. Check that place, then restore again.` |
| | several, all damaged | `They are damaged in the backup. Cards you already had are unchanged. Everything else was restored.` |
| | several, else | `Vuretro could not put them in their place. What is there now is unchanged. Everything else was restored.` |
| T9 | one [11] | `Its size or its name is not that of a memory card, so the copy made before the restore could not hold it. It is now in the “backups” folder.` |
| | several | `Their size or their name is not that of a memory card, so the copy made before the restore could not hold them. They are now in the “backups” folder.` |

- "Show in folder" opens `show` of the first entry that has one. In T6 it is not there when all are damaged: nothing on the disk is wrong then.
- T5 comes with the backup, beside the usual `Backup saved` toast. A new backup takes an open T5 away.
- T6 and T9 come after the reload (0.9 s, as today), not before it. They are kept until the person closes them, also over a further reload. Quitting the app without closing them ends them (the TA's ruling, tech-design, section 4).
- If the page cannot keep the codes over the reload, the same titles, texts and names stand in the app's small dialog with its one button `Close` (`Modal`), all in one, in the order of section 4. The reload comes when it is closed.

## 3b. A backup or a restore that failed
The error toast of today (8 s; it waits under the pointer), one line of the toast for each line here.

| What failed | Line 1 | Line 2, with an older backup of that name | Line 2, without |
|---|---|---|---|
| Backup: no room [13] | `Not enough room for the backup` | `The new backup needs room beside the older one. Free some space, or save it in another place.` | `Free some space, or save it in another place.` |
| Backup: no file can be made in that folder [14] | `Vuretro cannot save a backup in this folder` | `It could not make a new file beside the older one. Choose another folder.` | `Choose another folder.` |
| Backup: the new file could not be read back | `The new backup could not be read back` | `It was not kept. Try again, or save it in another place.` | the same |
| Backup: anything else | the message of today | none | none |
| Restore: no room for the safety copy | `Not enough room for a copy of what you have now` | `Nothing was restored. Free some space, then restore again.` | the same |
| Restore: safety copy, anything else | `Vuretro could not make a copy of what you have now` | `Nothing was restored. Check that your account can change the “backups” folder, then restore again.` | the same |

**Last line of every failed backup when there was an older one:** `Your older backup is unchanged.` Without an older one it is not there. It never stands under a failed restore.

The backend sends these texts whole (`BackupError.text`), with a line break between the lines.

## 4. Order
One card at a time; closing one shows the next within 300 ms.

1. After a restore: **T6, then T9, then the line about an old ScreenScraper password** (SEC-AUDIT-1.1). First what the person did not get back, then what was put aside, last what lost nothing.
2. Among the other cards of this place (SEC-AUDIT-1.3 section 6): after "changes are not saved" (F, G, O, A), before the quick-exit card and before L, S and LS.
3. A toast on Home covers the place for its few seconds; the card is hidden meanwhile, as today.
4. On Home without games the place is that of SEC-AUDIT-1.3 section 5, when that item is built.

**The password line of SEC-AUDIT-1.1** [12] uses this card after a restore, until it is closed (agreed with the coordinator, 2026-12-29). A toast would be cut: after a reload the app starts on Home, where a toast is one line of about 480 px at 1000 x 640, and the line has 113 characters, about 740 px. Its words and its check are in that item's screen spec.

## 5. What the page is told
As in the tech design at 3b0a974, sections 3 to 5; no request is open. No text is needed for "no previews of Dreamcast and PS2 games": the page offers none while they are locked. If the page of core options is opened during a backup or a restore, the refusal is `Wait until the backup is done, then open this page again.` or `Wait until the restore is done, then open this page again.`

## 6. Keyboard, pad, screen reader
As the existing parts. The card takes no focus; Tab reaches Show in folder, then X. `role="status"`, read once. The question is read as title, list and warning: the warning must be part of what `aria-describedby` names, because today only the list is.

## 7. Measurable criteria
Page with the mock, 1280 x 800 unless stated; +/- 1 px, times +/- 100 ms.

| ID | Check |
|---|---|
| VBK-1 | T1 and T2 exact, with the tick on and off; visible without hover or click. The tick is one line at 1280 wide; at 1000 wide nothing is cut |
| VBK-2 | The quieter part of T2 has a contrast of at least 4.5:1 (`--muted` on `--surface`: 6.1; `--faint` has 4.45 and is not enough) |
| VBK-3 | The question, four files: Dreamcast, PS2, both, none. T3 names exactly those consoles; with none there is no warning block. Lines 1 to 4 exact, with and without saves |
| VBK-4 | The question with both consoles at 1000 x 640: whole dialog in the window, at least 24 px free above and below, no text cut (mockup: 566 px high) |
| VBK-5 | Focus is on Cancel; Esc closes; the description read for the dialog holds the text of T3 |
| VBK-6 | A game open, and a game starting: a press of Back up… and of Restore… gives T7 with its title, once per press; no file window; both buttons are enabled. After the game has ended both work without a reload |
| VBK-7 | The backend refuses although the page saw no game: the same T7, no raw error |
| VBK-8 | Play pressed during a backup and during a restore: T8 and no start, from Home, the Library and Native games. On Home at 1000 x 640 T8 is not cut (`scrollWidth` = `clientWidth`) |
| VBK-9 | T5 and T6: each `why`, with one file, and several; T9: one, several. Title, text, label, names and button exactly as in section 3. All 16 names at once at 1000 x 640: the card stays in the window, and scrolls inside if needed |
| VBK-10 | The card is still there after 60 s and after a change of page; X, Esc and pad B close it. T6 and T9: there after the reload, and after a second one; closed, they do not come back |
| VBK-11 | T6, T9 and the password line together: that order, never two at once, the next at most 300 ms after X |
| VBK-12 | Off Home: right 20, bottom 20, width 380. Home at 1280 x 800, 1000 x 640: left 5 % of the width, bottom = Play top - 24u; overlap with Play and the shelf frame 0 px |
| VBK-13 | A backup with no card on the disk: no card, and no text about cards except T2. A restore of an old backup: no T3, no T6, no T9 |
| VBK-14 | No text of the page says "all saves" or "all console saves", or that a Dreamcast or PS2 game can be played. No text holds a full path or a size in bytes; the existing toast `Backup saved` with its path is the exception |
| VBK-15 | Each row of section 3b, with and without an older backup: lines exact; `Your older backup is unchanged.` is last, and only when there was one; not cut at 1000 x 640; no `Backup saved` toast |
| VBK-16 | The storage of the page refuses: one dialog with all texts, no reload before `Close`, the reload after it |

## 8. For the user's final review
Not seen by the user yet; all decided on recommendation. The BA's choices C-1 to C-6 are in the spec.

| # | Choice | Other way |
|---|---|---|
| 1 | The words, `mockup/board.png`, and the texts of sections 3 and 3b that have no picture | |
| 2 | A card that was left out or not restored is told in a card that stays until it is closed | a toast; it goes by itself and can be missed |
| 3 | "Back up…" and "Restore…" stay enabled during a game, and a press says why not | greyed out, with no reason |
| 4 | "They are large and already yours" is gone from the row, to make room for what is not in the file | keep it; the row gets a third line |
| 5 | After a restore the line about an old ScreenScraper password also stays until it is closed | a toast of 12 s; it is cut on Home |
| 6 | A card message that was not closed before the app quits does not come again | keep it over a new start; it can be untrue by then |

## 9. Compared with the BA's criteria
Every criterion that needs a text has one: 03a to 03c [T5, T6], 03e [no timer], 04f [T9], 05a to 05c and 05e [T3, T4], 07a and 07c [T7, T8], 08a, 08b, 08d and 08f [T1, T2]. 08e is for the guide.

The TA's proposed REQ-BACKUP-09 has its texts in section 3b. T1 and T4 name native games too, which 08a and 05e get from the BA (tech-design, section 9).

## 10. Known differences
Nothing is built. The mockup uses the system font where Inter is not installed, so line breaks and heights can differ. The Play button and the background of picture 16 are drawn, not photographed.
