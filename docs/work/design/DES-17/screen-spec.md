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
| real/after/sidebar-expanded.png | wide sidebar, pointer away | no button (as before) |
| real/after/sidebar-expanded-hover.png | pointer over the sidebar | square button, top right, level with the name |
| real/after/sidebar-rail.png | folded | a row under the logo, always shown, quiet |
| real/after/sidebar-rail-hover.png | folded, pointer on it | the row gets the `--surface-2` fill and border |

Alternatives, one line each: (A) keep the circle, restyle it: still on the edge, still collides. (B) A grip handle on the edge (like the resize strip): hard to find, nothing to click on touch. (C) Put the button in the dock at the bottom: far from the thing it folds, shortcut-like, hidden at small heights. (D, chosen) A square ghost button inside the sidebar: nothing crosses the edge, same place as in editors people know, the rail shows it as a visible row because there is no free room beside the logo.

## 3. Layout (px)
Window 1280x800, sidebar 224 (rail 64). Expanded: 28x28, radius 8, `top: 9; right: 10` of the sidebar, glyph 18 (a rounded panel with a left divider, the app's 20-grid, 1.6 stroke). It sits level with the name, so the tagline stays clear. Rail: in the column under the logo, full width (52), 32 high, same glyph, `margin: -2 0 2`.

## 4. Colours and tokens
`--muted` glyph, `--text` on hover; hover fill `--surface-2` and border `--border`; resting fill `--surface` (to mask the brand if it ever sits under it); focus ring `--accent`. No new colour.

## 5. Keyboard, focus, pointer
Unchanged: `Ctrl/⌘ B`, a real `<button>` in tab order, `aria-label` "Fold the sidebar" / "Open the sidebar", `title` with the shortcut. New: it is shown on `:focus-visible` with an accent ring.

## 6. Empty, error and long-content cases
Narrowest sidebar (180): the button can touch the end of the name only at an extra-wide name; it has an opaque fill so it stays readable. Touch: hover does not exist, so on touch the button is shown only in the rail (open) and by focus; the shortcut is the other way (open question: the app is a desktop one).

## 7. How it is checked
- L1 expanded: no circle on the edge; nothing crosses the sidebar's right border.
- L2 expanded-hover: a 28 px square with the panel glyph, top right, tagline not covered.
- L3 rail: a quiet row under the logo, not clipped, not over the page.
- L4 rail-hover: fill and border appear.
- L5 `Ctrl/⌘ B` and a click both fold and open; the tooltip names the shortcut.

## 8. Known differences (mockup vs real page)
The mockup has plain grey blocks for the logo and the page and shows only the head of the sidebar. The rail and expanded buttons use the same size and offsets (not compared pixel by pixel). Chrome only: the Tauri (WebKit) window was not seen.
