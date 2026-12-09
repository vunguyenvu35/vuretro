---
id: SCREEN-STO-18
status: draft
date: 2026-12-07
author-role: engineer
sources: docs/01-business-analysis/spec/pc-game-removal.md (SPEC-PC-REMOVE); ui/src/components/ConfirmDialog.svelte, Storage.svelte, Library.svelte; ui/src/app.css
links: STO-18 (docs/04-wbs/backlog.md); mockup.html; mockup/*.png; real/*.png
---
# Screen spec — STO-18 Removing a Windows game: the warning, and the folders it leaves behind

No new screen: one new group in the list of Settings > Data > Disk space, and two confirmation boxes that already exist (the Remove box of the library, the Clean box of Disk space) with new wording and one new block. The user decided the behaviour on 2026-12-07 (spec, Q1 = b, Q2 = a). Mockup: `mockup.html` rendered to `mockup/<state>.png`; real page: `real/<state>.png`; both 1280 x 800.

## 1. Purpose
A person who removes a Windows game must know before that its saves go too. A person who removed Windows games before this existed sees the room they still take, in plain words, and can free it.

## 2. States
| State (file) | When | What differs |
|---|---|---|
| `data-leftover` | Settings > Data scrolled to Disk space, folders left behind exist | new group "Left behind by a removed game" with a line of explanation and one row per folder (name, size bar, size, Clean) |
| `data-confirm-clean` | Clean pressed on a row of that group | the Clean box with the red warning block |
| `library-confirm-remove` | Remove pressed for a Windows game in the library | the Remove box with the red warning block |

Not drawn: the group when there is nothing left behind (it is simply not there); several games with one or more Windows games (same box, the warning counts them: "1 Windows game" / "N Windows games"); a game of another system (the box is unchanged from before); the toast after cleaning ("Gave back 1.1 GB.") and the error toast (as for the other Clean rows).

## 3. Layout (px)
- Group header: the existing `.gh` row (title left, total right, 11 px uppercase). Under it a description row only for this group: padding 8 18, 12 px, `--muted`, one line at 860 wide (it wraps in a narrow window), 1 px bottom border like the rows.
- Item row: the existing one: name 13 px weight 500; a 4 px size bar (width relative to the whole data folder, at least 2 %); size in 12 px mono, 72 px min width, right aligned; the Clean button (existing `.btn`, 36 high) at the right.
- Confirmation box (existing): 400 wide, radius 22, padding 30 26 24, icon 60 px, title 20 px, message 14 px max 32ch, buttons 44 high in two columns. New: a **warning block** between the message and the note: full width, left aligned, padding 11 14, radius 12, 13 px, 10 px gap between its icon (16 px round "!") and its text; 18 above (the note, when there is one, comes 10 below it).
- Order in the box: icon, title, message, warning block, note (Remove box only), buttons.

## 4. Colours and tokens
Only tokens of `ui/src/app.css`: the warning block uses `--bad` (border 30 % of `--bad` over `--border`, fill 8 % of `--bad` over `--bg`, text 30 % of `--bad` over `--text`, the round icon `--bad`); the Remove and Clean buttons of the box use the existing danger style (red, like Remove game today); Cancel keeps the focus. The group header and rows use `--surface-2`, `--border`, `--muted`, `--accent` as the other groups. The green note stays for reassurance (the original file is not touched). No new token.

## 5. Keyboard, focus, pointer
Unchanged from the existing box: Cancel has the focus when the box opens; Tab goes Cancel, then the danger button; Esc or a click outside means Cancel; Enter on the focused button presses it. The Clean button of a row is a normal button in the page Tab order. While a measurement or a clean runs the buttons are disabled (as now).

## 6. Empty, error and long-content cases
- Nothing left behind: no group. The library cannot be read completely (a linked folder that is not there): no group, and the folders stay in "Windows games" with no button.
- A refused Clean (a game runs from the folder, a library game uses it, the folder is not what it seems): an error toast with the reason; nothing is deleted; the list is measured again.
- Long folder names (up to about 80 characters) are cut by the row with an ellipsis; the box wraps lines.
- 720 px wide: rows keep name and size, the button stays at the right; the description wraps.

## 7. How it is checked
`npm run build`, then `node scripts/ui-shots.mjs --item STO-18 settings:data:leftover settings:data:confirm-clean library:confirm-remove` and `node scripts/ui-shots.mjs --item STO-18 mockup:docs/03-design/STO-18/mockup.html#data-leftover` (and `#data-confirm-clean`, `#library-confirm-remove`). Compare `real/<state>.png` with `mockup/<state>.png`:
- L1 data-leftover: the group "Left behind by a removed game" with the explanation line, its rows have a size and a Clean button; "Windows games" rows have none; sizes are readable.
- L2 data-confirm-clean: title names the folder; the message says the game is not in the library and gives the size; red warning block says saves are deleted and it cannot be undone; Cancel focused; red Clean button.
- L3 library-confirm-remove: title names the game; message mentions the Windows and game files; red warning says saves are deleted and it cannot be undone; the green note says the installer or archive is not touched; Cancel focused; red "Remove game".
- L4 no clipping or overlap in the box at 1280 x 800; the box stays inside the window at 720 x 800 (`--size 720x800`).
- Needs a person on the running app: real folders in a real data folder; a game running while Clean is pressed.

## 8. Known differences (mockup vs real page)
Read from the PNGs on 2026-12-07 (Chrome headless, mock backend, 1280 x 800). The real page is the standard for wording; the mockup is a layout mock.
1. **Cancel's focus ring is not drawn in the real shots** (headless Chrome does not show `:focus-visible` for a script focus); the mockup draws it. Mockup shortcut, not a defect; the Tester can see it on the running app (the focus goes to Cancel as before).
2. **The green note has a check icon in the real page**, none in the mockup (the mockup shortcut; the existing note style).
3. **The real sidebar is the full one** (icons, native games, systems); the mockup's is simplified.
4. **The real "Disk space" head text is longer** (it keeps the sentence about copies on a Mac's disk), so the head row is taller than in the mockup; the group rows are as drawn. The scroll shows a sliver of the previous card above the heading (the shot scrolls the heading to the top of the scroller).
5. **The real list uses the mock's sizes** (total 9.2 GB, megaman-x8 1.1 GB, road-rash 312.0 MB); the mock backend does not remove a folder after Clean (the real one does, and the list is measured again).
6. **A single game picked with the selection tool now gets the same box as one removed from its details** (title with the game's name instead of "Remove this game?"). Other wording of a non-Windows game is as before.
