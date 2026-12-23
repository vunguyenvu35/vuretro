---
id: SCREEN-UI-06
status: built (merged to main in 53aa661 on 2026-12-08, Tester PASS 2026-12-08); the design choice was made by the user (option A, 2026-12-08, backlog UI-06); approval of this screen spec as a document not recorded; text rev 2, 2026-12-08; status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-08
author-role: designer
sources: the user's decision 2026-12-08 (UI-06 option A); UI-03 r2 finding D1; ui/src/components/Sidebar.svelte line 469 (`nav button:not(.label):hover { transform: translateX(2px) }`)
links: UI-06 (docs/04-wbs/backlog.md), docs/03-design/DES-17/screen-spec.md (rail column x 32, fold button), docs/03-design/UI-03/screen-spec.md (tooltip, 8 px from the rail), docs/03-design/UI.md (rail rule)
---
Role: designer

# Screen spec — UI-06 Rail: no hover nudge

Level 1, no new screen and no new mockup (the change removes a movement; there is nothing new to draw). Real-page shots are made by the Tester with `node scripts/ui-shots.mjs`.

## 1. Purpose
In the rail the icons sit on one centre line (x 32). The 2 px hover nudge moves the hovered icon to x 34, off that line. Decision (user, option A): remove the nudge in the rail only; the hover shows the fill only. The expanded sidebar keeps the nudge.

## 2. States
| State | What differs from today |
|---|---|
| rail, rest / hover / focus-visible | hover: fill only, no transform; focus ring and tooltip unchanged |
| expanded, hover | unchanged: row moves 2 px right |

Dark only (the app has no light theme; if one is added, re-run C4).

## 3. Layout (px)
Rail 64 wide with a 1 px border, rows 51 wide (x 6 to 57), icon centre line x 31.5 at rest, called x 32 in DES-17 (measured by the Engineer; within 1 px). The change is a rail-scoped override (`aside.rail nav button:hover { transform: none }` or equivalent); no size, padding or colour changes. No transition on transform in the rail may leave a residual offset.

## 4. Colours and tokens
Unchanged. The hover fill keeps its token (the existing hover background); no new colour.

## 5. Keyboard, focus, pointer
Focus-visible ring and the tooltip (immediate on focus, 400 ms on hover, 8 px right of the rail, level with the item) are unchanged. Focus never nudges (check anyway).

## 6. Edge cases
Window 1280x400 (list scrolls, rows near the edges): same criteria. Scrolling while hovered: no offset.

## 7. How it is checked (measurable)
Items ("every rail item type"): a system row (an enabled and a `.off` one), All, Recent, Favorites, Programs, a collection, each bottom tile (Cores & BIOS, Controls, Macros, Settings), Add games, the fold button, the logo. Sizes 1280x800 and 1280x400. Measure with `getBoundingClientRect()` on the item's button and its icon; wait 300 ms after hover (past any transition).

- C1 Icon column: for every item, the icon's centre x at hover and at focus-visible = the same item's centre x at rest, +/- 1 (relative form: the rule is that nothing moves; the old nudge gave +2). In addition the rest value is 31.5 +/- 1 for every item (the column, DES-17).
- C2 No box moves: for every item, the button's bounding box (x, y, width, height) and the icon's box at hover and at focus equal those at rest, tolerance 0.5 px per value, except the system icon's own box: it scales about 12 % on hover (its own effect, `.sysico` scale 1.12 and rotate, kept), so for icons compare the icon's CENTRE (+/- 0.5), not its width/height; `getComputedStyle(button).transform` at hover is `none` (or `matrix(1,0,0,1,0,0)`).
- C3 Neighbours: the boxes of the items above and below the hovered one are unchanged, 0.5 px.
- C4 Hover cue unchanged (this item removes only the nudge, so the colours must not change). Per item type:
  - rows with no resting fill (system rows, All/Recent/Favorites not active, Programs, collections) and the fold button: computed `background-color` at hover = today's `--surface-2` rgb(19, 23, 36), on the rail rgb(15, 18, 26): contrast 1.05:1, tolerance +/- 0.05 (i.e. equal to before the change; a value of 1.1 is NOT required). The fill box spans the whole row width, 51 px +/- 1.
  - the active row (it already has the same fill at rest): no fill change expected; check only C1-C3.
  - bottom tiles (`.tile`): border colour changes to `--faint` and text to `--text`; background unchanged.
  - Add games (`.addbtn`): `filter: brightness(1.08)`; background unchanged.
  - logo: its own lift effect (`.brand:hover .mark img`, translateY -1 px and shadow) is unchanged and is a vertical move, not x: C1 (x) applies, C2 is waived for the logo's vertical -1 px (+/- 0.5).
  Report the before and after colours; any difference beyond the tolerance fails.
- C5 Tooltip unchanged (UI-03 C-criteria re-run): after 600 ms hover its left edge = the rail's right edge + 8 +/- 1; its vertical centre = the item's centre y +/- 1 (not clamped case); it appears 400 ms +/- 150 after rest and at once on focus-visible.
- C6 Expanded sidebar unchanged: a row hovered in the expanded sidebar has `transform` translateX 2 px (button x at hover = x at rest + 2 +/- 0.5), still, and returns to rest on leave. Include a system row, All and a collection.
- C7 Fold transition: fold and unfold with the pointer resting on an item: after 300 ms the item at hover satisfies C1 and C2 (no stuck offset from the expanded state).
- C8 Rail click and drag-free: clicking a hovered item still activates it (no hit-box change follows from C2).

## 8. Review of the fill strength (decided 2026-12-08)
Decided by the user: the hover fill is raised to `color-mix(in srgb, var(--text) 8%, var(--surface))` (1.19:1) as its own item, **UI-10** (`docs/03-design/UI-10/screen-spec.md`), implemented after UI-06 merges. **UI-06 keeps the fill unchanged** (C4 as written: rgb(19,23,36), 1.05:1 +/- 0.05); no colour changes in this item, and UI-06 does not wait for UI-10. When UI-10 merges, its criteria C1/C2 replace UI-06 C4.

## 9. Known differences (mockup vs real page)
No mockup. Tester PASS 2026-12-08, no difference from the criteria found, no mockup (real/before and real/after of one system row hovered, rail 1280x800). Rev 2 changes (from the Engineer's measurements, `docs/06-governance/reports/main/2026-12-08-wip-UI-06.md`): C1 relative, rows 51 px and column 31.5, C2 icon centre, C4 per item type and colour unchanged, section 8 added.
