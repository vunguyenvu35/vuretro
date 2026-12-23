---
id: SCREEN-UI-03
status: built (on main in f4c3269 on 2026-12-08, Tester PASS r2); option A of section 2 was adopted without a recorded decision; approval of this screen spec not recorded (was `reviewed`); status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-08
author-role: designer
sources: the user's screenshot of the rail (2026-12-08): a bare "32" at the right of the column above a yellow icon; the user's request for a tooltip on rail icons; ui/src/components/Sidebar.svelte; docs/03-design/DES-17/screen-spec.md
links: UI-03 and UI-05 (docs/04-wbs/backlog.md), mockup.html, mockup/rail-tooltip.png, docs/03-design/UI.md (rail rule)
---
# Screen spec — UI-03 + UI-05 Rail: no bare count, a tooltip on every icon

One folder for both items (they touch the same strip of the sidebar): UI-03 removes the bare count, UI-05 adds the tooltip that carries the count and the name.

## 1. Purpose
In the folded sidebar (64 px rail) the user sees only icons. The number "32" in the screenshot is the Systems heading's count (`.cnt`, the number of systems), which `aside.rail` does not hide; it sits off the icon column and means nothing without its heading. And an icon alone does not say which system or screen it is (the system rows have a native `title` only, which shows after about 1 s, never on keyboard focus, and the rail rows have no accessible name at all: their text is `display: none`, so a screen reader reads an unnamed button).

## 2. Decision: where the count goes (recommendation, ONE)
The count is **not shown in the rail; it is part of the tooltip** ("Nintendo 64 · 32 games"). The Systems/Library/Native/Collections headings stay hidden in the rail as now; their counts go with them.

| Option | What the user sees by default in the rail | Verdict |
|---|---|---|
| A. No count in the rail, count in the tooltip (RECOMMENDED) | icons only, one column, a 1 px hairline between groups | calm; the rail's job is a fast icon target; the number is one hover away |
| B. Small badge on each icon corner | a number on every row (30+ systems) | clutter, covers the 20 px icon, 3-digit counts need a wider pill, the user just rejected a stray number |
| C. Badge only when it matters (e.g. 0 games dims, nothing else) | nothing for most rows | extra rule to learn; not asked for; can be a later item |

It changes what is visible by default only by removing a defect (a number the user called wrong), so the PM may adopt A without a new decision; if the PM judges it a visible-by-default choice, this table is the request. Without the PM's answer the Tester checks A.

Side effect to fix with it: with `.cnt` hidden the Systems heading row (`.headrow`, min-height 30 px) would be an empty 30 px gap. In the rail it becomes a separator: height 9 px with a centred 1 px `--border` hairline, inset 8 px each side (only the Systems heading gets a hairline: the Native and Collections headings' `.gap` rows are already hidden in the rail and leave no row, so there is no hairline before Programs or Collections; the mockup shows only the Systems one).

## 3. States
| State (file) | When | What differs |
|---|---|---|
| mockup/rail-tooltip.png, top row | before / option B / option A | the defect, the rejected badges, the recommendation |
| mockup/rail-tooltip.png, bottom row | hover, focus-visible, fold button | tooltip form; focus ring + tooltip |
| real/after/rail-tip-hover.png (to be made) | pointer 600 ms on a system row | tooltip right of the rail |
| real/after/rail-tip-focus.png (to be made) | Tab to a row | ring + tooltip at once |
| real/after/rail-no-count.png (to be made) | rail at rest | no bare number, hairline separators |

Light theme: the app has only a dark theme (`color-scheme: dark`, no light tokens), so there is nothing to shoot in light; if one is added, the contrast numbers below must be re-run.

## 4. Layout (px) and tooltip rules
Window 1280x800, rail 64 wide (6 px side padding, 52 px wide rows, centre line x 32).

**Tooltip box.** One shared element rendered as a child of the app root or `body` with `position: fixed` (not inside `nav`, which has `overflow: hidden`, nor inside `aside`), so it is never clipped by the list, the sidebar or the overlay thumb. `pointer-events: none`, `z-index` above the sidebar, the grip and the page. Left edge = the rail's right edge (the aside's border box) + 8 px. Vertically centred on the item's box centre, then clamped inside the window with 8 px margin top and bottom. Padding 6 x 10, radius 8, border 1 px `--border`, background `--surface-2`, shadow `0 8px 24px rgb(0 0 0 / .5)`, font 12.5 px / 1.3 Inter, weight 500; the name in `--text`, the part after " · " in `--muted` weight 400. Max width 280 px, wraps to a second line beyond that (never ellipsis, the name is the point). It adds no element to the layout flow: no sibling moves when it shows or hides.

**Text per item** (the same string is the `aria-label` of the button, see section 6):
| Item | Tooltip (name · count) |
|---|---|
| system row | "Nintendo 64 · 32 games"; one game "1 game"; none "0 games". A disabled system (`.off`, no core) adds " · no core": "Sega Saturn · 12 games · no core", "Nintendo 64 · 0 games · no core" (stakeholder decision 2026-12-08; Engineer's edit reviewed and kept by the Designer: the suffix is plain text in the muted part, same box, still one line at 280 px for the longest name; the mockup PNG does not show it, this table is authoritative) |
| All / Recent / Favorites | "All · 120 games", "Recent · 4 games", "Favorites · 3 games" |
| Programs (native) | "Programs · 5 games" |
| a collection | "<name> · N games" |
| bottom tiles | "Cores & BIOS", "Controls", "Macros", "Settings, data and backup" (the current `title`s; no count) |
| Add games button | "Add games" |
| fold button | "Open the sidebar · Ctrl/⌘ B" |
| logo | "Vuretro: back to the library" |
Not in the rail, so not covered: the "more ways to add" button (hidden), the update pill (hidden), the resize grip (not rendered). Expanded sidebar: no custom tooltip; the existing native `title`s stay (the names are visible), but the rail's `title` attributes are removed so the native and custom tooltips never show together.

**Timing.** Pointer: appears 400 ms after the pointer rests on an item (absent at 250 ms, present at 600 ms); moving to a neighbouring item while one is shown (or within 300 ms of one hiding) shows the new one at once with no delay; hides at once when the pointer leaves the item (within 100 ms) or on pointer down (click), scroll of the list, or window blur. Keyboard: shows on `:focus-visible` within 150 ms (no 400 ms wait), hides on blur. Escape hides it and keeps focus (it comes back only after a new focus or a new hover). Fade: 120 ms opacity; none under `prefers-reduced-motion` (opacity changes at once, no transform at any time).

## 5. Colours and tokens
No new colour. Contrast, computed from the tokens: `--text` #e8eaf0 on `--surface-2` #131724 = 14.85:1; `--muted` #8b93a7 on `--surface-2` = 5.81:1 (both over 4.5:1). Tooltip border `--border`; separator hairline `--border`.

## 6. Keyboard, focus, pointer, accessibility
- Every rail item is already a real `<button>` in the tab order; Tab shows its tooltip (focus-visible), the 2 px `--accent` ring is unchanged.
- Accessible name: each button has `aria-label` equal to its tooltip text, set always (also expanded: harmless, the visible text matches the start of it). The tooltip element is `aria-hidden="true"` (it repeats the label; a `role="tooltip"` plus `aria-describedby` would make a screen reader say it twice).
- The tooltip never takes focus and never blocks clicks (`pointer-events: none`): a click on the item under the pointer works while it shows.
- Deliberate, to flag: WCAG 1.4.13 asks that hover content stays visible when the pointer moves onto it ("hoverable"). Here the tooltip is a pure label, offset 8 px away and `pointer-events: none`, so the pointer cannot enter it; dismissible (Escape) and persistent (stays until the pointer or focus leaves) are met. The same text is in `aria-label`, so nothing is lost.
- The overlay-scrollbar list (DES-17 r7): scrolling the list hides the tooltip; the thumb (`pointer-events: none`) never receives the hover; the list's icons do not move sideways when the tooltip shows.
- The 400 px short window (UI-04: the list is about 31 px tall in the rail): an item partly hidden by the list's own scroll gets its tooltip only when its box is hovered or focused (focus scrolls it into view); the tooltip is clamped to the window so it is never cut off at top or bottom.

## 7. How it is checked: measurable criteria (for the Tester)
Measured in headless Chrome by `scripts/ui-shots.mjs`; the scenarios `sidebar:rail-tip-hover`, `sidebar:rail-tip-focus` (and for the short window `sidebar:rail-short-tip`) must be added by the Engineer with the tests. "Box" is `getBoundingClientRect`. Tolerance in px unless stated.

Count (UI-03)
- C1 rail at rest: no element with text matching `^\d+$` is visible (`display` not none, size > 0) inside `aside.rail`; the `.cnt`, every `small` and `.nm` are `display: none`. Expected 0 elements.
- C2 rail at rest: each of these has the same centre x = 32 (+/- 1): logo, one All/Recent/Favorites icon, a system icon, a tile icon, the fold box and its glyph (the existing `railAlignProblems`), and no visible text node lies right of x = 52 within the rail.
- C3 rail: the height of the Systems `.headrow` is 9 (+/- 1) and it contains a real element `.sepline` (not a pseudo-element, so it can be measured), 1 px high, centred in it (box centre y within 1 of the row centre), width = 52 - 16 = 36 (+/- 1); no empty gap taller than 10 px between the last Library/Native icon and the first system icon other than that separator.
- C4 expanded sidebar (224 and 180 px): the Systems heading count is still visible and unchanged (regression).

Tooltip (UI-05), for each item type: a system row (first and last of the list), All, a collection if the sample data has one, Programs, each of the 4 tiles, the Add games button, the fold button, the logo.
- T1 text: the tooltip's text equals the table in section 4 for that item and equals the button's `aria-label` (accessible name, from the accessibility tree or `getAttribute`), exactly.
- T2 delay (pointer): the tooltip's opacity is 0 or the element absent at 250 ms after pointer rest, and 1 at 600 ms (measured +/- 100 ms on the 400 ms mark). Moving from a shown item to its neighbour: visible at 100 ms. Focus (Tab): shown (`visibility: visible`, opacity above 0, class on) at 150 ms and opacity 1 at 300 ms (a keyboard focus has no delay and no fade-in is required; the 120 ms fade is allowed but must not push the check past these two marks).
- T3 position: tooltip box left - rail right edge = 8 (+/- 1); tooltip centre y - centre y of the visible part of the item = 0 (+/- 1), except when clamped. The visible part is the item's box intersected with its scroll container's (the list's) box, so an item half hidden by the 31 px list in the 400 px window gets its tooltip level with what the user sees; for items outside the list (logo, fold, tiles, Add games) it is the whole box; the whole tooltip box lies inside the viewport with at least 8 px to top, bottom and right (+/- 1) in 1280x800 and 1280x400, also for the first and the last rows and the bottom tiles (clamped: top >= 8, bottom <= window height - 8).
- T4 not clipped: with the tooltip shown for a list row, the harness sets `pointer-events: auto` on the tooltip for this one probe only (T6 requires `none` otherwise, so the probe cannot see it any other way); then `elementFromPoint` at its centre is the tooltip or its text. Its ancestors up to the root have `overflow: visible`, except `body` (the app shell sets `overflow: hidden`), which is accepted only because the tooltip is `position: fixed` (a fixed box is not clipped by `body`) and `html` is `overflow: visible`; any other ancestor with `overflow` not visible fails.
- T5 no layout shift: the boxes of every rail item, the dock and the page content, measured before and while the tooltip shows, are identical (0 px difference); the document's scroll width and height do not change.
- T6 not blocking: `pointer-events` of the tooltip is `none`; a click at the item's centre while the tooltip shows triggers the item (the view or filter changes, or the sidebar unfolds for the fold button).
- T7 contrast: the computed colour pairs in section 5 are at least 4.5:1 (14.85:1 and 5.81:1 expected, +/- 0.05); font size 12.5 (+/- 0.5).
- T8 Escape: while shown, Escape makes it gone within 100 ms and focus is still on the same item.
- T9 hide: it is gone within 100 ms of pointer leave, of a click, of a list scroll, and of focus leaving; one tooltip exists at a time (count of visible tooltips <= 1).
- T10 reduced motion: with `prefers-reduced-motion: reduce` emulated, the tooltip's `transition-duration` is 0s and no `transform` is applied.
- T11 one tooltip only: the rail's buttons have no `title` attribute (so no native tooltip shows beside the custom one); in the expanded sidebar the custom tooltip never shows (0 visible after 800 ms hover).
- T12 scrollbar list (400 px short window, real scrollbars): hovering a list row shows the tooltip; scrolling the list hides it; the icons' centre x stays 32 (+/- 1) with the tooltip shown (the thumb and tooltip do not move the icons).
- T13 states: pointer hover on a row, keyboard focus on a row, hover on the active row, hover on a disabled (`.off`) system: each shows the tooltip with the same box rules (T3). The item's own hover fill (`--surface-2`) and its focus ring are unchanged from DES-17.

Visual checks the Tester compares with the mockup (no taste needed, on the real shots next to `mockup/rail-tooltip.png`):
- L1 rail at rest: no number anywhere in the rail; one icon column; separators are hairlines, not blank gaps.
- L2 hover: tooltip right of the rail, vertically level with the icon, name bright, count dimmer, same box language as the sidebar's other floating menu (`--surface-2`, 1 px `--border`, rounded).
- L3 focus: ring on the icon and the tooltip together.
- L4 the 400 px window: tooltip fully visible.

## 8. Known differences (mockup vs real page)
Reviewed by eye on real/after (1280x800 and 1280x400), 2026-12-08, against mockup/rail-tooltip.png. Measured numbers are the Tester's; this is what the Designer sees.
- Match: tooltip left edge at x 72 (rail edge 64 + 8); vertically level with the icon (y 284 for the Neo Geo icon, y 126 in the short window); rounded 8 px box, 1 px border, `--surface-2`, name bright and count dimmer, no arrow (as the mockup: the 8 px gap and level position carry the link, an arrow would add clutter); text size and padding read as the mockup. It is opaque and sits over the cards without bleeding through (short shot: the card icon behind is hidden by the box).
- Match: no number in the rail at rest; one icon column; the hairline between Programs and the systems replaces the heading row; logo, bottom tiles and Add games unchanged. Count remains in the expanded heading.
- Match: focus shows the 2 px accent ring on the icon and the tooltip together (the ring is a rounded rectangle on the 52 px row, as the mockup).
- Differs, accepted: real icons are the 20 px glyphs, not squares; the rail's hairlines also appear under the logo and above the bottom tiles (DES-17, not in the mockup, unchanged); the mockup's hover fill on the item is stronger than the real one in the focus shot (focus shows ring only, hover shows the DES-17 fill, as intended); "no core" suffix and the "1 game" form are not in the mockup.
- Differs, to watch: in the hover shot the hovered icon is nudged 2 px right (DES-17 `translateX(2px)`, icon at x 34), so the tooltip's visual gap to the icon is 2 px smaller than to the rail; see decision D1 below. In the hover shot the Neo Geo row shows the active fill because the shot was taken after a click test (Engineer's note), not a defect.
- Not verifiable from stills: timing, Escape, scroll hide, accessible name, reduced motion (measured by T2, T8-T10, T1).
The mockup uses plain squares for icons and a hand-set position. The mockup cannot show timing, Escape, scrolling or the accessible name; those are checked only by the measurements above. The Tauri (WebKit) window is not part of the measurements; native `title` behaviour differs there, which is why the custom tooltip replaces it.

## 9. Designer decisions on the Engineer's spec gaps (2026-12-08)
Change note: criteria were clarified, not loosened; no expected value that could hide a defect was relaxed. T3 was tightened in meaning (visible part), T2 focus got two explicit marks instead of an opacity 0.95 at 150 ms.
1. T4 vs T6: both kept; T4 is probed with `pointer-events: auto` for that probe only (text in T4).
2. T4 `body` overflow: accepted under the stated condition (fixed tooltip, `html` visible).
3. T3 centring: centre on the visible part of the item (recommendation, not a user choice: it only removes a misalignment of at most half a row in the 400 px window, nothing visible by default at 800 px). Engineer: `tipPlace` takes the item rect intersected with its scroll container's rect.
4. C3: `.sepline` as a real element, in the text of C3.
5. No hairline before Programs/Collections: kept as designed (section 2 text corrected to say so).
6. T2 focus: shown at 150 ms, opacity 1 at 300 ms (text in T2).

D1 (2 px hover nudge, DES-17 `nav button:not(.label):hover { transform: translateX(2px) }`). Recommendation: remove it in the rail only (`aside.rail`), keep it expanded. Why: in the rail the hover fill already says "this one"; the nudge breaks the one-icon-column rule (x 32 becomes x 34 while hovered), makes the icon jitter against a tooltip that appears 400 ms later, and a 2 px shift of a 20 px glyph in a 52 px row reads as a glitch rather than feedback. Not implemented by the Designer. Options for the PM:
| Option | Effect | Verdict |
|---|---|---|
| A. Remove in the rail (RECOMMENDED) | hover = fill only; icon stays at x 32; T12-style check "hovered icon centre x = 32 +/- 1" | calm, consistent with the column rule |
| B. Keep | icon moves to x 34 on hover | existing DES-17 behaviour; no work |
It is a small visible change to existing hover feedback, so it needs the PM (the user approves if the PM judges it visible by default). Until decided, the Tester does not fail UI-03/05 on it.
