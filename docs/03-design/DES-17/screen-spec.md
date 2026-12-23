---
id: SCREEN-DES-17
status: built (merged to main in 0bc201f on 2026-12-08, Tester PASS r7); placement and scrollbar decided by the user (r6 option A, r7, recorded in sections 1 and 3); approval of this screen spec as a document not recorded; status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-08
author-role: designer
sources: user screenshots of the fold button; the user's reference icon (panel, left divider, chevron in the right pane); the user's correction of 2026-12-08 (brand row and rail row are right)
links: DES-17 (docs/04-wbs/backlog.md), mockup/glyphs.png (mockup-glyphs.html), mockup/placement.png (mockup-edge.html, rejected), real/before-r5/, real/after/
---
Role: designer

# Screen spec — DES-17 Sidebar fold button (r6)

> **Adopted by the Designer, 2026-12-23 (DOCREF-DSPEC-1).** Written by the Engineer on 2026-12-07 and 2026-12-08, before the Designer role owned screen specs (front matter was `author-role: engineer`). Reviewed against `docs/03-design/templates/screen-spec.md`: front matter, sections 1 to 8, mockups and real shots are present, and section 7 already has measured checks with tolerances (3 to 8 px gap, 1 px centre line). Added on adoption: the `Role:` line and this note. Kept as open points, not blockers: the pressed and focus-visible states have no shot (section 2); the 720 px window case of the template does not apply (the button's place depends on the sidebar width, 180 to 224 px and the 64 px rail, not on the window); `mockup/fold-button.png` (`mockup.html`) is not named in this spec and shows the early study (button hidden when the pointer is away, the old glyph), superseded by r5 to r7 and the real shots in `real/after/`; it is kept as history and not redrawn (the image audit DOCREF-IMAGES-1 classes it as historical).

## 1. Purpose
Fold the sidebar to an icon rail and open it again with the pointer (`Ctrl/⌘ B`, the `aria-label` and the `title` do not change). History: r0 a 22 px circle on the edge collided with the page's rounded top-left corner (the defect); r1-r3 moved it into the sidebar; r4 tried the middle of the edge (rejected by the user); r5 = the r3 placement with the user's reference glyph; r6 (stakeholder decision, option A, the edge tab B dropped again) = r5 with the button flush against the sidebar's right border (4 px clear, never touching it) and the rail column aligned.

## 2. States
| State (file) | When | What differs |
|---|---|---|
| real/after/sidebar-expanded.png | 224 px sidebar, pointer away | button at the top right of the brand row, ‹ glyph in `--faint`, always visible |
| real/after/sidebar-expanded-hover.png | pointer on the button | glyph `--text`, `--surface-2` fill, `--border` border |
| real/after/sidebar-expanded-narrow.png, -narrow-hover.png | sidebar at its 180 px minimum | same, the brand tightened so the name stays clear |
| real/after/sidebar-rail.png, -rail-hover.png | folded (64 px) | a full-width row under the logo, › glyph, always visible; hover fills it |
| (not shot) pressed | mouse down | fill `--border` |
| (not shot) focus-visible | keyboard | 2 px `--accent` ring |

Before (r3 glyph, same placement): `real/before-r5/`.

**Placement (decided by the user).** Expanded: top right of the brand row. Rail: the row under the logo. Rejected by the user (twice, r4 and again at r6): the edge tab at mid-height (r4, `mockup/placement.png` option R) and the alternative "tab centred in the brand row on the edge" (option B of the same mockup). The glyph alternatives of r3 (`mockup/glyphs.png`) are superseded by the user's reference icon.

**Glyph.** The user's reference: a rounded panel, a divider near the left, a thin chevron in the right pane. Outline, the app's 20 grid, 1.6 round stroke (`Icon.svelte`): rect x1.5 y3 w17 h14 rx3.4, divider x6, chevron legs 3.2 px. ‹ when expanded (fold), › in the rail (open). Drawn at 20 px in the 28 px button (the r3 glyph was 18 px): at that size the chevron is legible (checked on a 4x enlargement of the real shot), which it was not at 18 px with the shorter panel.

## 3. Layout (px)
Window 1280x800, sidebar 224 (rail 64). Expanded: button 28 x 28, radius 8, `top: 8; right: 4` of the sidebar (r5: 10; the 4 px gap to the border is measured on the hover box, 3 to 8 px allowed, border and scrollbar excluded), level with the name so the tagline stays clear (button bottom y36, tagline below). At a content width of 175 px or less (sidebar about 196 px or narrower) the brand tightens (gap 8, left padding 4) (the button is already at `right: 4`): at 180 the name ends x137, the button starts x147. Rail: in the column under the logo, full width (52, 6 px clear of each side), 32 high, `margin: -2 0 2`. The list's native scrollbar (8 px in the app, 15 px classic) put the list icons 4 to 8 px left of the logo, the tiles and the button whenever the list overflowed. r7 (stakeholder decision: hidden normally, shown only while scrolling, fade after about 1 s): the list's native scrollbar is off (`nav::-webkit-scrollbar { display: none }`, so it takes no width, expanded and rail) and a 4 px overlay thumb (`.navthumb`, absolutely positioned from the scroll position, `pointer-events: none`) shows only while the list scrolls, fades out 1 s after the last scroll (0.3 s opacity transition, none under `prefers-reduced-motion`). Wheel, trackpad and keys still scroll. No width is reserved, so the logo, list icons, tile icons, the button box and its glyph share one centre line (x 32).

## 4. Colours and tokens
Rest: glyph `--faint` (#737b94, 4.45:1 on `--surface`, computed), no fill, no border. Hover: glyph `--text`, fill `--surface-2`, border `--border`. Pressed: fill `--border`. Focus-visible: `--accent` ring. No new colour.

## 5. Keyboard, focus, pointer
Unchanged: `Ctrl/⌘ B`, a real `<button>` in the tab order, `aria-label` "Fold the sidebar" / "Open the sidebar", `title` with the shortcut. Always visible (no hover needed, so touch works).

## 6. Empty, error and long-content cases
- 180 px sidebar: see section 3 (DEF-013 fix); the tagline is hidden below 190 px by an older rule.
- The button never leaves the sidebar, so it cannot meet the page's rounded corner.

## 7. How it is checked
`node scripts/ui-shots.mjs sidebar:expanded sidebar:expanded-hover sidebar:expanded-narrow sidebar:expanded-narrow-hover ...` measures on all six scenarios: the button is visible (opacity 1, shown), covers neither the text of the name nor of the tagline, and its box ends 3 to 8 px before the sidebar's inner right edge (hover and rest, 224 and 180 px); in the rail also that the logo, a list icon, a tile icon, the button box and its glyph have the same centre x within 1 px (a failure prints the reason and exits 1). The scenarios `sidebar:rail-short`, `sidebar:rail-short-bar15` (a forced 15 px classic bar) and `sidebar:expanded-short` use a 400 px high window and real scrollbars (Chrome is not started with `--hide-scrollbars` for them; run them apart from the others) and check with `scrollbarProblems`: the list reserves 0 px, the thumb is invisible at rest, visible 450 ms after a scroll, gone after 1.9 s idle, and no list icon, count or active box moves sideways between the three states. Unit tests: `foldProblems`, `railAlignProblems`, `scrollbarProblems`.
- L1 expanded: ‹ visible at rest, quiet, top right; panel, divider and chevron can be told apart.
- L2 hover: fill and border, glyph brighter; same at 180 px.
- L3 rail: › row under the logo, not clipped.
- L4 `Ctrl/⌘ B` and a click both fold and open.

## 8. Known differences (mockup vs real page)
The mockups are rough studies; the real shots are the evidence. Chrome only; the Tauri (WebKit) window was not seen. The app styles an 8 px classic scrollbar (`app.css`), also in WebKit, so the earlier gutter shift was real there too; the thumb is a plain element and behaves the same in both engines in principle, but was not seen in WebKit.
