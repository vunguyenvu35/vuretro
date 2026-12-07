---
id: SCREEN-DES-17
status: draft
date: 2026-12-08
author-role: engineer
sources: user screenshots of the fold button; the user's reference icon (panel, left divider, chevron in the right pane) and "the icon sits in the middle"
links: DES-17 (docs/work/backlog.md), mockup/placement.png (mockup-edge.html), mockup/glyphs.png (mockup-glyphs.html, the r3 glyph study), real/before*/, real/after/
---
# Screen spec — DES-17 Sidebar fold button (r4)

## 1. Purpose
Fold the sidebar to an icon rail and open it again with the pointer (`Ctrl/⌘ B`, the `aria-label` and the `title` do not change). History: r0 a 22 px circle straddled the edge at the top and collided with the page's rounded top-left corner (the defect); r1-r3 moved it into the brand row; r4 follows the user's instruction: the reference icon, "sits in the middle".

## 2. States
| State (file) | When | What differs |
|---|---|---|
| real/after/sidebar-expanded.png | 224 px sidebar, pointer away | tab on the right edge at mid-height, glyph ‹ in `--faint`; always visible |
| real/after/sidebar-expanded-hover.png | pointer on the tab | glyph `--text`, `--surface-2` fill, `--faint` border |
| real/after/sidebar-expanded-narrow.png, -narrow-hover.png | sidebar at its 180 px minimum | same place and size |
| real/after/sidebar-rail.png, -rail-hover.png | folded (64 px) | same tab, glyph flips to › |
| (not shot) pressed | mouse down | fill `--border` |
| (not shot) focus-visible | keyboard | 2 px `--accent` ring, offset 2 |

**Placement (mockup/placement.png).** R (recommended, implemented): an edge tab at mid-height. B (alternative): the same tab centred in the brand row. Reasons for R: it is the literal reading of "in the middle" and of the reference (a handle on the edge it moves); at mid-height it is 130+ px below the page's rounded corner, which was the first defect; the brand row stays free (at 180 px the name has about 4 px to spare, B needs the brand tightened again); it is the same place in the expanded sidebar and in the rail, so the rail needs no extra row. Risk of R: it is an edge-sitting control again, so it must stay clear of text on both sides (checked by measurement). B is the safe fallback if the user prefers it.

**Glyph.** The reference: a rounded panel, a divider near the left, a chevron in the right pane. Outline style on the app's 20 grid, 1.6 round stroke (`Icon.svelte`): rect x1.5 y3 w17 h14 rx3.4, divider x6, chevron legs 3.2 px. ‹ when expanded (fold), › when folded (open). Drawn at 20 px so the chevron stays legible (at 18 px it was too small).

## 3. Layout (px)
Tab 26 x 44 (the hit area, above the 24 px minimum), radius 8, 1 px border, `top: 50%` of the sidebar's height, `right: -17` of the sidebar's padding box: 10 px inside the sidebar (its own padding: no list text, no scrollbar gutter) and 16 px outside (the page's 20 px padding: 4 px left before the cards). Above the sidebar's grip (z 6): the resize strip stays usable above and below the tab. Window 1280x800; the same at 224, 180 and the 64 px rail.

## 4. Colours and tokens
Rest: glyph `--faint` (#737b94, 4.45:1 on `--surface`, computed), fill `--surface`, border `--border`. Hover: glyph `--text`, fill `--surface-2`, border `--faint`. Pressed: fill `--border`. Focus: `--accent` ring. No new colour.

## 5. Keyboard, focus, pointer
Unchanged: `Ctrl/⌘ B`, a real `<button>` in the tab order, `aria-label` "Fold the sidebar" / "Open the sidebar", `title` with the shortcut. Always visible (no hover needed, so touch works).

## 6. Empty, error and long-content cases
- 180 px sidebar: the tab is in the padding, the brand is untouched (the r2 tightening is gone); the tagline is hidden below 190 px by an older rule.
- Rail (64): the tab covers the 6 px padding and 4 px of the edge of the nav buttons, not their icons.
- The page starts 20 px right of the sidebar; any page whose content starts closer than 16 px to the edge would be covered at mid-height (not checked on every page; only the library).
- Very short window (under about 250 px high): the tab would meet the top strip; the window minimum keeps it away.

## 7. How it is checked
`node scripts/ui-shots.mjs sidebar:expanded sidebar:expanded-narrow sidebar:rail ...` measures, for each of the six scenarios: the tab is visible; its box straddles the sidebar's right edge; its centre is within 15 % of the middle of the sidebar's height; it is below the 56 px strip (clear of the page's corner); it is at least 24 px each way; it covers no text box of the sidebar or of the page (a tree walker over every text node). A failure prints the reason and exits 1.
- L1 expanded: the tab at mid-height on the edge, quiet, the glyph shows panel, divider and ‹.
- L2 hover: fill and border, glyph brighter.
- L3 narrow: same, nothing covered.
- L4 rail: › and the tab not covering an icon.
- L5 `Ctrl/⌘ B` and a click both fold and open.

## 8. Known differences (mockup vs real page)
The mockup is a rough layout study (grey blocks); the real shots are the evidence. The mockup's alternative B is not built. Chrome only; the Tauri (WebKit) window was not seen.
