---
id: SCREEN-DES-17
status: draft
date: 2026-12-07
author-role: engineer
sources: user screenshot of the fold button
links: DES-17 (docs/work/backlog.md), mockup.html / mockup/fold-button.png, real/before/, real/after/
---
# Screen spec — DES-17 Sidebar fold button

## 1. Purpose
Fold the sidebar to an icon rail and open it again with the pointer (the shortcut `Ctrl/⌘ B` and the `aria-label` do not change). Defect: the 22 px circle straddled the sidebar's edge (`right:-11px`), next to the rounded top-left corner of the page, so circle, border and corner collided.

## 2. States
| State (file) | When | What differs |
|---|---|---|
| real/after/sidebar-expanded.png | wide sidebar, pointer away | the button is shown at rest: « in `--faint`, top right, level with the name (r3: always visible) |
| real/after/sidebar-expanded-hover.png | pointer on the button | glyph `--text`, `--surface-2` fill, `--border` border |
| real/after/sidebar-rail.png | folded | a row under the logo, » in `--faint`, always shown |
| real/after/sidebar-rail-hover.png | folded, pointer on it | the row gets the `--surface-2` fill and border, glyph `--text` |
| real/after/sidebar-expanded-narrow*.png | sidebar at 180 | same, tightened brand (section 6) |

Glyph alternatives (mockup/glyphs.png, mockup-glyphs.html), one line each: (A) rounded panel with a divider (r1): rejected by the user, a box says "window" not "fold". (B) single chevron: clear, but the same glyph as every expand/menu control. (D) arrow to a bar: reads as "go to start". (E) panel with a filled left pane: still a box, busy at 18 px. (C, chosen) a pair of chevrons, « to fold and » to open: it says the direction, the state is readable because it flips, and it is plain strokes on the app's 20 grid with a 1.6 round stroke like `Icon.svelte`, no container shape to look heavy at 18 px.

Placement alternatives, one line each: (A) keep the circle, restyle it: still on the edge, still collides. (B) A grip handle on the edge (like the resize strip): hard to find, nothing to click on touch. (C) Put the button in the dock at the bottom: far from the thing it folds, shortcut-like, hidden at small heights. (D, chosen) A square ghost button inside the sidebar: nothing crosses the edge, same place as in editors people know, the rail shows it as a visible row because there is no free room beside the logo.

## 3. Layout (px)
Window 1280x800, sidebar 224 (rail 64). Expanded: 28x28, radius 8, `top: 8; right: 10` of the sidebar, glyph 18 (the chevron pair «, 20 grid, 1.6 round stroke). It sits level with the name, so the tagline stays clear (button bottom y36, tagline below). Rail: in the column under the logo, full width (52), 32 high, the glyph flipped to », `margin: -2 0 2`.

## 4. Colours and tokens
Rest: glyph `--faint` (#737b94), no fill, no border: contrast 4.45:1 on `--surface` (WCAG non-text needs 3:1; computed from the hex values, not measured on screen), and quieter than the brand name and the nav text (`--muted`). Hover: `--text` (14.9:1 on `--surface-2`), fill `--surface-2`, border `--border`. Active (pressed): fill `--border`. Focus-visible: 2 px `--accent` ring. No new colour.

## 5. Keyboard, focus, pointer
Unchanged: `Ctrl/⌘ B`, a real `<button>` in tab order, `aria-label` "Fold the sidebar" / "Open the sidebar", `title` with the shortcut. r3: the button is always visible (no hover needed, so touch works too); focus shows an accent ring.

## 6. Empty, error and long-content cases
Narrowest sidebar (180, the drag minimum): r1 let the button cover the last letter of "Vuretro" (DEF-013, `real/after/tester-sidebar-expanded-hover-180px.png`). Fixed in r2: when the sidebar is 175 px or less of content width (about 196 px wide or narrower) the brand tightens (gap 8, left padding 4) and the button moves to `right: 4`, so button and name never overlap (name ends x137, button starts x147 at 180). At 224 the button is clear of the name and the tagline (top 8, bottom 36, tagline below). `node scripts/ui-shots.mjs sidebar:expanded-hover sidebar:expanded-narrow-hover` measures the text boxes and fails if the button covers the name or the tagline; shots `real/after/sidebar-expanded-narrow*.png`. Touch: closed by r3, the button is always visible, so it does not depend on hover.

## 7. How it is checked
- L1 expanded (pointer away): « visible at rest, quiet, top right; nothing crosses the sidebar's right border; the script's check prints "button visible, clear of the name and the tagline".
- L2 expanded-hover: the button gets the fill and border, name and tagline not covered; same at 180 px (narrow shots).
- L3 rail: a quiet » row under the logo, not clipped, not over the page.
- L4 rail-hover: fill and border appear.
- L5 `Ctrl/⌘ B` and a click both fold and open; the tooltip names the shortcut.

## 8. Known differences (mockup vs real page)
The mockup has plain grey blocks for the logo and the page and shows only the head of the sidebar. The rail and expanded buttons use the same size and offsets (not compared pixel by pixel). Chrome only: the Tauri (WebKit) window was not seen.
