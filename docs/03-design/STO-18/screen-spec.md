---
id: SCREEN-STO-18
status: built (on main since 06702f0 on 2026-12-07; Tester PASS r1 ef0b500 and r1b 2489990); behaviour decided by the user (spec Q1 = b, Q2 = a, 2026-12-07); approval of this screen spec not recorded; status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-07
author-role: designer
sources: docs/01-business-analysis/spec/pc-game-removal.md (SPEC-PC-REMOVE); ui/src/components/ConfirmDialog.svelte, Storage.svelte, Library.svelte; ui/src/app.css
links: STO-18 (docs/04-wbs/backlog.md); mockup.html; mockup/*.png; real/*.png
---
Role: designer

# Screen spec — STO-18 Removing a Windows game: the warning, and the folders it leaves behind

> **Adopted by the Designer, 2026-12-23 (DOCREF-DSPEC-1).** Written by the Engineer on 2026-12-07, before the Designer role owned screen specs (front matter was `author-role: engineer`). Reviewed against `docs/03-design/templates/screen-spec.md`: front matter, sections 1 to 8, the mockup (`mockup.html`, `mockup/<state>.png`) and the real shots (`real/<state>.png`) are present. Added on adoption: the `Role:` line, this note and section 7b (measurable criteria, proposed, awaiting stakeholder approval), plus items 7 to 9 of section 8 (shortfalls found while writing them).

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
Only tokens of `ui/src/app.css`: the warning block uses `--bad` (border 30 % of `--bad` over `--border`, fill 8 % of `--bad` over `--bg`, text 30 % of `--bad` over `--text`, the round icon `--bad`); the Remove and Clean buttons of the box use the existing danger style (red, like Remove game today; its label stays white, CD-042, with a contrast under 4.5:1 that the stakeholder accepted, 8.7); Cancel keeps the focus. The group header and rows use `--surface-2`, `--border`, `--muted`, `--accent` as the other groups. The green note stays for reassurance (the original file is not touched). No new token.

## 5. Keyboard, focus, pointer
Unchanged from the existing box: Cancel has the focus when the box opens; Tab goes Cancel, then the danger button; Esc or a click outside means Cancel; Enter on the focused button presses it. The Clean button of a row is a normal button in the page Tab order. While a measurement or a clean runs the buttons are disabled (as now).

## 6. Empty, error and long-content cases
- Nothing left behind: no group. The library cannot be read completely (a linked folder that is not there): no group, and the folders stay in "Windows games" with no button.
- A refused Clean (a game runs from the folder, a library game uses it, the folder is not what it seems): an error toast with the reason; nothing is deleted; the list is measured again.
- Folder names longer than the name column are cut by the row with an ellipsis; the fixed labels of "Can be cleaned" wrap (T-STO-15); the box wraps lines. How the full name stays reachable: 7c, DEF-DSPEC-04.
- 720 px wide: rows keep name and size, the button stays at the right; the description wraps.

## 7. How it is checked
`npm run build`, then `node scripts/ui-shots.mjs --item STO-18 settings:data:leftover settings:data:confirm-clean library:confirm-remove` and `node scripts/ui-shots.mjs --item STO-18 mockup:docs/03-design/STO-18/mockup.html#data-leftover` (and `#data-confirm-clean`, `#library-confirm-remove`). Compare `real/<state>.png` with `mockup/<state>.png`:
- L1 data-leftover: the group "Left behind by a removed game" with the explanation line, its rows have a size and a Clean button; "Windows games" rows have none; sizes are readable.
- L2 data-confirm-clean: title names the folder; the message says the game is not in the library and gives the size; red warning block says saves are deleted and it cannot be undone; Cancel focused; red Clean button.
- L3 library-confirm-remove: title names the game; message mentions the Windows and game files; red warning says saves are deleted and it cannot be undone; the green note says the installer or archive is not touched; Cancel focused; red "Remove game".
- L4 no clipping or overlap in the box at 1280 x 800; the box stays inside the window at 720 x 800 (`--size 720x800`).
- Needs a person on the running app: real folders in a real data folder; a game running while Clean is pressed.

## 7b. Proposed criteria (awaiting stakeholder approval)

Added 2026-12-23 (DOCREF-DSPEC-1). **Proposed, not approved**: the Tester may measure them, but a failure is a finding for the PM, not a FAIL of STO-18, until the stakeholder approves them. Rows marked "target of DEF-DSPEC-NN" give the approved fix (7c), not yet on `main` on 2026-12-23. The others describe what is built: every value is read from the CSS on `main` (`ui/src/components/Storage.svelte`, `ConfirmDialog.svelte`, `ui/src/app.css`) and the copy in `ui/src/lib/removal.js`; a few were then checked by pixel reading on the committed shots of 2026-12-07 in `real/` (`data-leftover.png`, `data-confirm-clean.png`: group header, size bar, Clean button, box, warning block and Cancel button). The rest was not measured on a render, and no new shot was made.

Conditions: window 1280 x 800 unless a row says otherwise, sidebar expanded at 224 px, the mock backend with the leftover folders of section 8.5, dark theme. Light theme: not applicable (the app has only a dark theme; DOCREF-DEC-STYLE-1). Rail: the Data list only gets wider; C-STO-4 and C-STO-5 hold at any width. Measure with the scenarios of section 7 (`settings:data:leftover`, `settings:data:confirm-clean`, `library:confirm-remove`). "px" is a CSS pixel; "inner" = inside the 1 px border.

**Disk space list (`data-leftover`)**

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| C-STO-1 | group header "Left behind by a removed game" (`.gh`) | height; padding; text | 33 px (8 + 8 padding, about 16 px line of the 12 px mono total, 1 px bottom border); 18 px left and right; 11 px weight 600 uppercase, letter spacing 0.08 em, `--muted`; fill `--surface-2` | +/- 1 px; +/- 1 px; exact |
| C-STO-2 | header title and total | left edge of the title; right edge of the total | panel inner left + 18 px; panel inner right - 18 px | +/- 1 px |
| C-STO-3 | description row (`.gd`) | presence; padding; text; left edge | only under the "Left behind" and "Steam" groups (count 1 for "Left behind" in this state); 8 px top/bottom, 18 px left/right; 12 px `--muted`; on the header title's left edge (C-STO-2) | exact; +/- 1 px; exact; +/- 1 px |
| C-STO-4 | item row (`.row.item`) | padding; gap between name block, size and button; divider | 12 px top/bottom, 18 px left/right; 18 px; 1 px `--border` under every row but the last of the panel | +/- 1 px; +/- 1 px; exact |
| C-STO-5 | row parts | name; size bar; size text | name 13 px weight 500; bar 4 px high, radius 2 px, 6 px under the name, fill width at least 2 % of its track; size 12 px mono `--muted`, at least 72 px wide, right aligned | exact; +/- 0.5 px; +/- 1 px |
| C-STO-6 | Clean button (`.btn`) | right edge; height; vertical centre; gap to the size text | panel inner right - 18 px; 37 px (8 + 8 padding, 13 px x 1.45 line, 2 px border); equal to the row's centre; 18 px | +/- 1 px |
| C-STO-7 | Clean button states | rest; hover; disabled (while measuring or cleaning) | fill `--surface-2`, border `--border`, radius 8 px; border `--faint`; opacity 0.55 | exact |
| C-STO-8 | rows of "Windows games" | Clean button | none (count 0 in that group) | exact |
| C-STO-9 | nothing left behind (a state with no leftover folder) | the group | not in the DOM (no header, no description, no rows) | exact (count 0) |
| C-STO-10 | text contrast (computed, WCAG) | description and size `--muted` on `--surface`; name `--text` on `--surface`; button label `--text` on `--surface-2` | 6.09:1; 15.56:1; 14.85:1 (each at least 4.5:1) | +/- 0.05 |

**Confirmation box (`data-confirm-clean`, `library-confirm-remove`)**

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| C-STO-11 | box (`.dialog`) | width; centre | 400 px; centre x = 640 and centre y = 400 (window centre) | +/- 1 px |
| C-STO-12 | box | radius; border; padding | 22 px; 1 px `--border`; 30 px top, 26 px left/right, 24 px bottom (icon top = box top + 31, buttons left = box left + 27, buttons bottom = box bottom - 25) | exact; exact; +/- 1 px |
| C-STO-13 | icon (`.icon`) | size; horizontal centre; gap to the title | 60 x 60 px; on the box centre; 18 px | exact; +/- 1 px; +/- 1 px |
| C-STO-14 | title and message | title size; gap title to message; message size, colour, maximum width | 20 px; 8 px; 14 px `--muted`, at most 32 ch, centred | exact; +/- 1 px; exact |
| C-STO-15 | warning block (`.warn`) | width; left edge; gap from the message | 346 px (box inner width 398 - 2 x 26); on the buttons' left edge; 18 px | +/- 1 px |
| C-STO-16 | warning block | padding; radius; text | 11 px top/bottom, 14 px left/right; 12 px; 13 px, line 1.45, left aligned | +/- 1 px; exact; exact |
| C-STO-17 | warning icon (`.warn i`) | size, shape, colour; gap to the text; top | 16 x 16 px circle `--bad`; 10 px; 1 px below the text block top | exact; +/- 1 px; +/- 1 px |
| C-STO-18 | green note (`.note`) | presence; gap from the warning | Remove box: present, 10 px under the warning; Clean box: absent | +/- 1 px; exact (count 0) |
| C-STO-19 | buttons (`.buttons`) | layout; gap; height; width; gap from the last block | two equal columns; 10 px; 44 px; 168 px each ((346 - 10) / 2); 24 px | exact; +/- 1 px; exact; +/- 1 px; +/- 1 px |
| C-STO-20 | order | box top to bottom | icon, title, message, warning, note (Remove box only), buttons: each box's top below the previous box's bottom | exact (no overlap) |
| C-STO-21 | focus | element focused when the box opens; ring when the keyboard moves the focus | Cancel; 2 px, `--accent` at 80 %, offset 2 px | exact |
| C-STO-22 | contrast (computed, WCAG) | warning text on the warning fill; warning icon on the fill; message `--muted` on the box top fill; Cancel label on `--surface-2`; focus ring against the box fill (the white label of the red button is not part of this row: accepted exception, CD-042, 8.7) | 11.85:1; 7.14:1; 5.87:1; 14.85:1; 6.87:1 (text at least 4.5:1, icon and ring at least 3:1) | +/- 0.05 |
| C-STO-23 | 720 x 800 window (`--size 720x800`) | box | still 400 px wide, fully inside the window, at least 24 px from every edge | +/- 1 px |
| C-STO-24 | long folder name (80 characters at 720 x 800, 120 at 1280 x 800, with and without spaces) | row and title | the name is one line cut with an ellipsis, at least 18 px left of the size text; the size text and the Clean button keep their places (C-STO-5, C-STO-6); the box wraps the title inside its 346 px (targets of DEF-DSPEC-04, T-STO-9 to T-STO-14; before the fix see 8.9) | +/- 1 px |
| C-STO-25 | motion | scrim fade; box rise; under `prefers-reduced-motion: reduce` | 150 ms; 200 ms; none (targets of DEF-DSPEC-02, T-STO-1 and T-STO-2; before the fix see 8.8) | exact |

## 7c. Targets for DEF-DSPEC-02 (confirmation box), DEF-DSPEC-03 and DEF-DSPEC-04

Added 2026-12-23. The stakeholder approved fixing these defects on 2026-12-23 ("Sửa cả bốn"), so unlike 7b **a failure here is a FAIL of the defect**. Conditions as in 7b. The Settings part of DEF-DSPEC-02 is in `docs/03-design/SET-13/screen-spec.md` 7c.

**DEF-DSPEC-02, motion of the box** (`ConfirmDialog.svelte`)

| # | Element | Normal motion | Under `prefers-reduced-motion: reduce` | Tolerance |
|---|---|---|---|---|
| T-STO-1 | scrim (`.scrim`) | unchanged: fade 150 ms | computed `animation-name` is `none` | exact |
| T-STO-2 | box (`.dialog`) | unchanged: rise 200 ms | computed `animation-name` is `none`; the box is at its final place, full size and opaque in the first frame | exact |

Not changed: the buttons' 80 ms press scale and 150 ms hover colour. This applies to every confirmation box.

**DEF-DSPEC-03, the label of the red confirm button: closed, won't fix** (`ConfirmDialog.svelte`, `.danger .go`)

The stakeholder decided on 2026-12-23 to keep the white label ("Giữ chữ trắng", CD-042), against the Designer's proposal of a dark one. The contrast under 4.5:1 is known and accepted for this label only; the rule stands everywhere else. **Nothing about the button changes**, so T-STO-3 to T-STO-8 now check that it is the same as before this branch. The ratios are for the record (computed): they are not a pass mark, and they are not to be reported as a defect.

| # | State | Background | Label | Contrast, for the record | Tolerance |
|---|---|---|---|---|---|
| T-STO-3 | rest; keyboard or gamepad focus (the ring is outside the button) | gradient #ff6b6f (top) to #ef4146 (bottom) | #ffffff | 2.77:1 to 3.81:1 | colours exact |
| T-STO-4 | hover | the same with `brightness(1.08)` | white | 2.62:1 to 3.37:1 | filter exact |
| T-STO-5 | pressed | as rest or hover, scale 0.98 | white | as above | exact |
| T-STO-6 | disabled | the box has no disabled button | | | none to check |
| T-STO-7 | button against the box fill | #ef4146 on `--surface` | | 4.92:1 (at least 3:1) | +/- 0.05 |

Every place that draws this button (one component, one rule): Remove game and Remove N games (`lib/removal.js`, from the Library and Home); Clean for a folder left behind (`lib/removal.js`, from `Storage.svelte`); Remove Steam (`lib/steam.js`); Remove a native game (`lib/store.svelte.js`); Restore a backup (`Backup.svelte`); Delete a macro profile (`Macros.svelte`); Turn on a system the computer runs poorly (`Cores.svelte`); and later the Stop game box of PLAY-LOCK-01 (4.3).

Must not change either (T-STO-8, exact): the box's icon tone `--tone: #ff5a5f`; the amber confirm button; and the other red things, which use `--bad` and not these colours: the `.warn` block, the "Remove" entries of menus (`ContextMenu.svelte`), `.btn.danger` in the Library details panel and Macros, `.danger-btn` in the Library selection bar.

**DEF-DSPEC-04, long names in Disk space** (`Storage.svelte`, `.t.small`; the rows named after a folder: every group except "Can be cleaned", see T-STO-15)

Test names, each once with spaces and once without: **80 characters at 720 x 800** and **120 characters at 1280 x 800**. Corrected on 2026-12-23 after the Engineer's measurement: at 1280 the name column is 649 px (732 px in a row without a button), so an 80-character name fits there and T-STO-12 applies to it, not T-STO-9.

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-STO-9 | item name longer than its column (the test names above) | lines; overflow | 1 line, ending in an ellipsis (`white-space: nowrap`, `overflow: hidden`, `text-overflow: ellipsis`; `scrollWidth` > `clientWidth`) | exact |
| T-STO-10 | item name box | right edge | at the size bar's right edge, at least 18 px left of the size text box | +/- 1 px |
| T-STO-11 | row, size text, button | row height; x of the size text's right edge and of the button | the same as in a row with a short name and the same button | +/- 1 px |
| T-STO-12 | a name that fits (also 80 characters at 1280 x 800) | look | unchanged, no ellipsis | exact |
| T-STO-13 | full name, pointer | `title` attribute of the name | the full, uncut label (always set, as the sidebar's system names do) | exact text |
| T-STO-14 | full name, keyboard and gamepad | title of the Clean box | the full name, wrapped inside the box's 346 px, also without spaces (`overflow-wrap: anywhere` on the box's `h2`); no sideways overflow; the box stays inside the window | +/- 1 px |
| T-STO-15 | fixed labels of "Can be cleaned" (group `cleanable`: "Engine copies (made again when a game needs them)", "Windows templates (made again for the next game)", "Logs") | lines at 720 x 800; lines at 1280 x 800; size text and button | wrapped, never cut: the whole label is visible, with no ellipsis ("Engine copies…" on 2 lines, the row 72.7 px high, 10.8 px taller than a one-line row of 61.8 px, whose height the 37 px button already sets); 1 line; both keep their x and stay on the row's vertical centre | exact; exact; +/- 1 px |

**Ruling on the fixed labels (Designer, 2026-12-23; T-STO-15 is a change to the code at 1ce6ce0).** The first version of this section said "every item row", which also cut "Engine copies (made again when a game needs them)" at 720 px. That was too wide: the defect is about folder names, and the words in brackets tell the person why cleaning is safe, so they must be readable before Clean is pressed. These labels wrap, as on `main` before the fix. The `title` of T-STO-13 may stay on them. The app's smallest window is 1000 px wide, where they fit by calculation, so the cut shows only in a narrower view, such as a zoomed page.

A screen reader reads the full name, because the cut is only visual. Known limit: a row without a button ("Windows games") shows its full name to the pointer and the screen reader only. What the person sees: long names end in "…"; short names look the same. The `h2` rule only acts on a single word wider than the box, so no other box changes.

## 8. Known differences (mockup vs real page)
Read from the PNGs on 2026-12-07 (Chrome headless, mock backend, 1280 x 800). The real page is the standard for wording; the mockup is a layout mock.
1. **Cancel's focus ring is not drawn in the real shots** (headless Chrome does not show `:focus-visible` for a script focus); the mockup draws it. Mockup shortcut, not a defect; the Tester can see it on the running app (the focus goes to Cancel as before).
2. **The green note has a check icon in the real page**, none in the mockup (the mockup shortcut; the existing note style).
3. **The real sidebar is the full one** (icons, native games, systems); the mockup's is simplified.
4. **The real "Disk space" head text is longer** (it keeps the sentence about copies on a Mac's disk), so the head row is taller than in the mockup; the group rows are as drawn. The scroll shows a sliver of the previous card above the heading (the shot scrolls the heading to the top of the scroller).
5. **The real list uses the mock's sizes** (total 9.2 GB, sample-tycoon 6.6 GB, sample-runner 1.1 GB, sample-rally 312.0 MB; the pictures of 2026-12-07 show the old names nfs13, megaman-x8 and road-rash); the mock backend does not remove a folder after Clean (the real one does, and the list is measured again).
6. **A single game picked with the selection tool now gets the same box as one removed from its details** (title with the game's name instead of "Remove this game?"). Other wording of a non-Windows game is as before.
7. **Danger button label contrast (found 2026-12-23 while writing 7b, computed, not measured):** the red button ("Clean", "Remove game") draws white 14 px weight 600 text on a gradient from #ff6b6f to #ef4146: 2.77:1 at the top and 3.81:1 at the bottom, under the 4.5:1 of the design rules (14 px semi-bold is not large text). The style is the shared danger style of `ConfirmDialog.svelte`, used by every red confirmation, so it reaches further than STO-18. **Accepted by the stakeholder on 2026-12-23 ("Giữ chữ trắng", CD-042):** the label stays white, and DEF-DSPEC-03 is closed as won't fix. Not to be logged again; only the user reopens it. The mockups and shots of the box show the right label.
8. **Reduced motion (found 2026-12-23, code reading):** `ConfirmDialog.svelte` has no `prefers-reduced-motion` rule, so the scrim fade (150 ms) and the box rise (200 ms, with a scale from 0.97) still play. The durations are inside the 150 to 250 ms rule; only the reduced-motion part is missing. Logged as DEF-DSPEC-02 with SET-13 8.9; targets in 7c.
9. **Long names (found 2026-12-23, code reading):** section 6 says a long folder name is cut with an ellipsis, but the row's name (`.t.small` in `Storage.svelte`) has no `text-overflow`, `white-space` or `overflow` rule, so a name with spaces wraps onto more lines, and a name without spaces may run past its block towards the size text. Not seen on a render. Logged as DEF-DSPEC-04; targets in 7c; the design intent of section 6 stays.
