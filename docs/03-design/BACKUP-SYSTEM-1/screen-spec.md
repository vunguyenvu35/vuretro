---
id: SCREEN-BACKUP-SYSTEM-1
status: draft; decided on recommendation, for the user's final review (section 8); not built
date: 2026-12-29
author-role: designer
sources: >
  docs/01-business-analysis/spec/backup.md at 07129f4 (T1 to T9, REQ-BACKUP-01 to 08); tech-design.md at 3b0a974 (TA: contract, codes, rulings in section 9); PLAY-LOCK-01 and PC-QUICKEXIT-1 screen specs;
  SEC-AUDIT-1.1 and SEC-AUDIT-1.3 screen specs on the branch design/NOTICES-RESUME at d7d98f5; code read at a93a700, not run: Backup, ConfirmDialog,
  Toasts, QuickExitCard (.svelte), ui.svelte.js, store.svelte.js. No reference product was used.
links: BACKUP-SYSTEM-1, BACKUP-WORDS-1, BACKUP-OVERWRITE-1, BACKUP-SAVES-SKIPPED-1 (docs/04-wbs/backlog.md); mockup.html, mockup/board.png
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
The error toast of today, but for 20 s (it waits under the pointer), one line of the toast for each line here.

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

## 3c. Something could not be read (run B1b, BACKUP-SAVES-SKIPPED-1)
Two plain lines and the refusals, in the toast and the question the app has. No new layout, so no picture. No text speaks of memory cards. In all of them line 1 alone tells the outcome, because on Home a toast is cut to one line.

**`{place}`** is a name, then the path the backend gives, in brackets: `Game saves (saves/snes/Zelda.srm)`; for a folder `Game saves (folder saves/snes)`.

| Path begins with | Name |
|---|---|
| `settings.json` / `library.json` | `Settings` / `Library` |
| `config` / `dats` | `Controls` / `Game names` |
| `saves` / `covers` | `Game saves` / `Cover pictures` |

- The path is the covered place itself (`saves`, `settings.json`): the name alone. With `why` = `away`: `Game saves, all or in part`, because the drive can go away halfway. Only for the four folders: `settings.json` and `library.json` are one file, in the backup or not, so they stay plain `Settings` and `Library`.
- A path of more than 60 characters: its first 20, `…`, its last 39. The end has the file name.
- **How many:** n = the length of the list + the number beyond it (`left_out_more`, `missing_more`). n = 1: one. n = 2 or 3: all. n = 4 or more: the first two, then `and {n - 2} more`.

### a. The backup was made, but something is not in it
One toast of kind `error`, **in place of** the usual one: no "Backup saved: 214 files, 3 MB", no folder of the backup, no green mark. Made in the page from `left_out`.

| Line | One | Several, many |
|---|---|---|
| 1 | `Backup saved, but not everything is in it` | the same |
| 2 | `Not in it: {place}` | `Not in it:`, then each `{place}` on a line of its own, then `and {n - 2} more` |
| last | by `why`, below | by `why`, below |

| `why` | Last line, one | Last line, several |
|---|---|---|
| `unreadable` | `Check that it can be opened, then back up again.` | all `unreadable`: `Check that they can be opened, then back up again.` |
| `away` | `It leads to a place that is not there. If that is a drive, connect it, then back up again.` | all `away`: `They lead to places that are not there. If that is a drive, connect it, then back up again.` |
| `link` | `It is a link, and a backup does not follow it. Put the real file or folder there, then back up again.` | any other mix: `Check these places, then back up again.` |
| `notFile` | `It is not a normal file or folder. Move it away, then back up again.` | as above |

"All" is judged on the entries in the list. With an empty `left_out` the usual toast stays as it is.

**A file already had the chosen name** (`older_kept`, 09g): two more lines at the end of the same toast, for one, several and many:
`Saved as “{file}”` / `Your older backup is unchanged.`
- `{file}` is the file name at the end of `path`, without the folder. More than 60 characters: its first 20, `…`, its last 39, so that "(not complete)" and `.zip` stay in sight.
- Without `older_kept` neither line is there: the backup has the name the person chose.

**The name of that file**, confirmed: `<name> (not complete).zip`, then `<name> (not complete 2).zip`, `(not complete 3)`. The same words as in line 1, readable in Finder a year later. If the chosen name already ends so, only the number goes up: never `(not complete) (not complete)`. A name that is too long is cut before the bracket.

### b. The question before a restore
One more line in the message, directly after the line "• Replaces …". Made in the page from `missing`. With nothing missing it is not there.

| | Text |
|---|---|
| One | `• Not in this backup: {place}. What is not in it stays as it is on this computer.` |
| Several | `• Not in this backup: {place}; {place}. What is not in it stays as it is on this computer.` |
| Many | `• Not in this backup: {place}; {place}; and {n - 2} more. What is not in it stays as it is on this computer.` |
| The list cannot be read | `• Something is not in this backup, but the list of it cannot be read. What is not in it stays as it is on this computer.` |

It does not say why: at a restore that cannot be repaired any more. Title, buttons and the focus on Cancel stay.

### c. Refusals
Error toast of today; the backend sends the whole text, with line breaks, so it needs the names of `{place}` too.

| What | Line 1 | Then |
|---|---|---|
| The chosen file exists and may not be written | `The file you chose is read-only` | `Vuretro did not replace it. Save under another name, or in another folder.` / `Your older backup is unchanged.` |
| Backup: nothing at all could be read | `No backup was made: nothing could be read` | `Check that the Vuretro data folder can be opened, then back up again.` / with an older backup: `Your older backup is unchanged.` |
| Restore: the safety copy lacks something the restore would replace, one | `Nothing was restored, and nothing was changed` | `Vuretro could not copy this first, and the restore would replace it:` / `{place}` / the last line, below |
| the same, several or many | the same | `Vuretro could not copy these first, and the restore would replace them:` / each `{place}` on its own line / `and {n - 2} more` / `Check these places, or move them to another folder, then restore again.` |
| Restore: nothing could be read for the safety copy | the same | `Vuretro could not read what you have now, so it could not copy it first.` / `Check that the Vuretro data folder can be opened, then restore again.` |

Last line for one: `unreadable`: `Check that it can be opened, or move it to another folder, then restore again.` `link`, `notFile`: `Move it to another folder, then restore again.` `away`: `It leads to a place that is not there. If that is a drive, connect it, then restore again.`

- Read-only: only when the file itself is the obstacle. A read-only drive gives "Vuretro cannot save a backup in this folder" (3b). The raw "cannot create the backup file: …" is no longer shown for a read-only file.
- "Vuretro could not make a copy of what you have now", with the “backups” folder (3b), stays for errors in **writing** the safety copy, and only for them.
- What the safety copy lacks and the restore does not touch: no text on the screen, only the line in `logs/data.log`.

### What B5 replaces
Toast (a) goes; the message card of section 3 takes its place, for files and cards together, with all names, "Show in folder", and no timer. Its words are written before B5. Line (b) stays in the question, after line 2 of T4. The refusals (c) stay.

**Until B5 the message goes after 20 s** (it waits under the pointer). The same time holds for toast (a) and for every error of Back up and Restore, also those of 3b; an error of Export keeps 8 s. So 10a's "until the person closes it" is met only with B5. What is missing also stands in the backup, and line (b) tells it again.

### Fit
`.msg` of `ConfirmDialog` needs `overflow-wrap: anywhere` (toasts have it), or a long path runs out of the dialog.

**A question taller than the window: its message scrolls** (every `ConfirmDialog`; the Engineer's finding at 1000 x 640). Icon, title, warning, note and buttons never shrink or move out of sight.
- `.dialog`: `display: flex; flex-direction: column; max-height: calc(100vh - 48px)`. `.msg`: `flex: 0 1 auto; min-height: 63px; overflow-y: auto` (63 px: three lines). All other parts: `flex: none`.
- While there is more below, the last 24 px of `.msg` fade out (`mask-image`), because a Mac hides its scroll bars. At the end of the text there is no fade.
- The focus stays on the buttons. While the message is longer than its area, Up and Down on the keyboard and on the pad (D-pad, stick) scroll it by 63 px a press; Left, Right, Tab, Enter, A, B and Esc do what they do today. The wheel scrolls it too. The screen reader reads the whole message, as today.
- The names in the question are not cut further: they are what the person decides on.
- A question that fits does not change in any way: same size, same places, no fade, Up and Down as today.

The Engineer checks the longest texts in the page with the mock at 1000 x 640: three places and many, each path of 60 characters without a space, `folder` in front, all in `covers/` (the longest name); the toast also with `older_kept` and a file name of 60 characters.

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

Run B1b (section 3c), in Settings, data made up:

| ID | Check |
|---|---|
| VBK-17 | `left_out` with n = 1, 2, 3, 4 and 250 (200 listed): text (a) exact, with `and 2 more` at 4 and `and 248 more` at 250; exactly one toast, kind `error`; no "files", no size, no folder of the backup in it. n = 0: the usual toast, unchanged. With `older_kept`: `Saved as “{file}”` and `Your older backup is unchanged.` are the last two lines, with the name of the file that is really there; without it neither. A file name of 61 characters is shortened to 60 |
| VBK-17b | Chosen name taken, something missing, three times: `x (not complete).zip`, `x (not complete 2).zip`, `x (not complete 3).zip`. Chosen `x (not complete).zip`, taken: the next free number, the words once |
| VBK-17c | Toast (a) and an error of Back up and of Restore go after 20 s (+/- 0.5) without the pointer on them; an error of Export after 8 s (+/- 0.5) |
| VBK-18 | Each `why` alone, two alike, and a mix: last line exact. Each of the six names; a whole place without brackets; `away` on `saves`; a path of 60 characters whole, one of 61 shortened to 60 |
| VBK-19 | `missing` with n = 0, 1, 2, 4, and a list that cannot be read: line (b) exact, directly after "• Replaces", absent at 0; focus on Cancel |
| VBK-20 | Each refusal of (c): lines exact. `Your older backup is unchanged.` is last where it stands. No "permission denied", no "cannot create the backup file" for a read-only file; the word "backups" is in none of the texts of (c) |
| VBK-21 | Longest texts (section 3c, Fit) at 1000 x 640 and 1280 x 800: toast and dialog lie whole in the window, at least 20 px free above and below (+/- 1); on `.toast`, `.body`, `.dialog` and `.msg` `scrollWidth` = `clientWidth`; on `.toast` and `.dialog` `scrollHeight` = `clientHeight` (`.msg` may be higher inside); title and both buttons whole inside `.dialog`, no overlap with `.msg` |
| VBK-21b | The question with three of the longest names at 1000 x 640: opened at the top (`scrollTop` 0), focus on Cancel, fade of 24 px at the bottom. Down, by key and by pad: `scrollTop` + 63 (+/- 1) a press until the last line is whole in view, then no fade; Up goes back; the focus is on Cancel all the time |
| VBK-21c | Questions that fit (a short one, one with `warn`, the restore question with nothing missing) at both sizes, before and after the change: `.dialog`, title, `.msg` and buttons at the same place and size (+/- 0.5 px), no fade, `.msg` `scrollHeight` = `clientHeight` |
| VBK-22 | On Home at 1000 x 640 line 1 of (a) and (c) is whole: the right edge of its text is left of the ellipsis |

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
