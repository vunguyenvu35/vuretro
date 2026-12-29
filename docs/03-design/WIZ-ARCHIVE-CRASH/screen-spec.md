---
id: SCREEN-WIZ-ARCHIVE-CRASH
status: draft; decided on recommendation, for the user's final review; not built
date: 2026-12-29
author-role: designer
sources: tech-design.md, section 3 (TA: proposed words); docs/01-business-analysis/spec/pc-game-removal.md, part D (REQ-LO-10 to 19); code read at 8640b5d - Storage.svelte, removal.js, wine_installer.rs (messages). No reference product was used.
links: WIZ-ARCHIVE-CRASH (docs/04-wbs/backlog.md); STO-18; ../../04-wbs/context/WIZ-ARCHIVE-CRASH.md
---
Role: designer

# Words: an install that did not finish

No new screen and no mockup: the row and the question box are those of "Left behind by a removed game" (STO-18), with other words. The texts are exact. The app's name is written "Vuretro".

## 1. Settings > Data > Disk space

| Where | Text |
|---|---|
| Group | `Installs that did not finish` |
| Line under it | `Vuretro closed before these installs were finished. The games are not in the library.` |
| Button | `Clean` |

The group shows only when it has a row. It stands by size among the others, as every group.

**The question** (`ConfirmDialog`, danger tone, focus on Cancel as today):

| Slot | Text |
|---|---|
| Title | `Clean “{name}”?` |
| Message | `This install did not finish, so the game is not in the library.` |
| | `• Gives back about {size}.` |
| | `• Deletes what was installed so far.` |
| Red block | `If you already played it from its installer, those saves are deleted too. This cannot be undone.` |
| Green note | `The file or folder you installed from is not touched.` |
| Buttons | `Cancel` · `Clean` |

After it: the existing `Gave back {size}.`

**Refused** (error toast, for all cases of REQ-LO-14):
`The installer of this game may still be running. Close it, then try again. If you see no installer, restart your computer first.`

"May", because one text also serves the case where vuretro cannot find out. The last sentence is for an installer that runs without a window; without it the person has no way on.

## 2. The install wizard

| When | Text |
|---|---|
| Name taken by an unfinished install, no mark `kept` | `An earlier install of "{name}" did not finish. Choose another name, or clean it in Settings > Data > Disk space if it is listed there.` |
| Name taken by any other such folder | unchanged (test N29) |
| The install cannot write its mark | `The install did not start: Vuretro cannot write to its data folder ({reason}).` |

`{reason}` is `the disk is full` or `access was refused` when it is one of these, else the system's own words. Straight quotes, as the messages beside them.

## 3. Checks

| ID | Check |
|---|---|
| VWC-1 | One unfinished install in the mock: group, line, row with size and Clean, texts exact. None: no group |
| VWC-2 | The question: all slots exact, in this order; red and green block both there; bin glyph; focus on Cancel |
| VWC-3 | The question at 1000 x 640 fits: overlap with the window edge 0 px, both buttons in view without scrolling |
| VWC-4 | Cancel and Esc: no request, the row is still there |
| VWC-5 | Refused: the toast text exact, its text not cut, the row is still there |
| VWC-6 | Both new wizard messages exact, not cut at 1000 x 640; the name in the field is kept |

## 4. Changed from the proposal
- "The file you installed from is not touched" moved to the green note, "cannot be undone" added to the red one: as the two boxes beside it.
- The refusal says "may" and gives a way on.
- "(reason)" has two plain forms.

For the final review: these words. That nothing is said at start is row 28 there already.
