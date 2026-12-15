---
id: DIAGRAM-STYLE
status: Approved (stakeholder, 2026-12-15: "duyệt, vẽ lại hết đi", approve and redraw them all)
date: 2026-12-15
author-role: designer
sources: brand palette docs/assets/brand/README.md; the stakeholder's request of 2026-12-15 (Mermaid diagrams look ugly); sample docs/assets/diagrams/c4-containers.svg
links: docs/assets/diagrams/, docs/03-design/UI.md
---

# Diagram style guide

Every diagram in the docs is a hand-designed SVG generated from a small script (the text source), not Mermaid. The goal: professional, calm, readable in a few seconds. No reference product's look is copied; the C4 notation (people, containers, boundaries) is used as a vocabulary only.

## 1. Production method (decided from what is installed)

- Node 23 is on the machine; no Mermaid CLI, no Graphviz, no rsvg. So: **a Node script per diagram** (`docs/assets/diagrams/<name>.mjs`) that imports the shared kit `diagram-kit.mjs` and writes `<name>.svg` next to it. No dependencies, nothing to install.
- The script is the committed SOURCE; the SVG is generated and is never edited by hand (change the script, run `node docs/assets/diagrams/<name>.mjs`, commit both). Diffs of the script show what changed.
- Layout is explicit (coordinates in the script), so the result is stable and reviewable; there is no auto-layout. Flowchart helpers in the kit: `node()` returns its rectangle; `connect(a, b, {from, to, label, dashed, both, mid, via})` routes an orthogonal arrow between two nodes (sides `l r t b`, `r:0.3` = a fraction along the side, `r@25` = 25 px from the top or left end); `heading()` writes the title; `finish(legend)` sizes the picture from what was drawn and puts the legend at the bottom left. The kit prints a warning when text may not fit its node. Sequence, ER and state diagrams live in `diagram-kit-seq.mjs` (TA).
- PNG is not committed. For a visual check a renderer exists: Google Chrome headless (`--headless=new --screenshot=out.png --window-size=<w>,<h> file://<svg>`); view the PNG, do not commit it.
- Embed in Markdown as `![alt text](../assets/diagrams/<name>.svg)` followed by a one-line caption in italics. Alt text = the `<desc>` sentence of the SVG, word for word (D18) (what the picture says, for screen readers).
- Mermaid stays allowed only for throwaway sketches in reports, never in specs or architecture docs.

## 2. Palette (brand: docs/assets/brand; each pair meets contrast on its own fill)

| Element kind | Fill | Stroke | Text / sub text | Shape cue (so colour is never the only carrier) |
|---|---|---|---|---|
| Person / actor | `#FFE3EE` | `#C42760` | `#150F26` | pill (fully rounded) |
| vuretro code (our app, container, component) | `#2A2150` | `#150F26` | `#FFFFFF` / `#E3DDFB` | solid rounded rectangle, dark |
| Third-party or downloaded component (core, Wine, engines) | `#DDF3EE` | `#14705F` | `#150F26` / `#14453B` | rounded rectangle with a solid bar on the left edge |
| External system (GitHub, buildbot, ScreenScraper) | `#FFFFFF` | `#4A4560` | `#150F26` / `#4A4560` | dashed border |
| Data store (files, JSON, database) | `#FFF0CC` | `#9A6200` | `#150F26` / `#4A3A10` | cylinder |
| Step, phase, use case (flowcharts) | `#FFFFFF` | `#2A2150` | `#150F26` / `#4A4560` | solid rounded rectangle, light |
| Planned or designed, not built (no code yet; for example the torrent download) | `#FFFFFF` | `#150F26` | `#150F26` / `#4A4560` | rounded rectangle with a dark dotted outline (dash 2 4, round caps); legend entry "Planned, not built"; a sequence frame may use the same outline (`plan: true`) |
| Changed code (diff views only) | `#E3DDFB` | `#2A2150` | `#150F26` / `#2A2150` | solid rounded rectangle, light purple |
| Milestone | `#E3DDFB` | `#2A2150` | `#150F26` | pill |
| Decision | `#FFFFFF` | `#150F26` | `#150F26` / `#4A4560` | hexagon |
| Lives in another picture | `#F6F4FC` | `#8D86A8` | `#4A4560` | thin grey outline; its text says which picture |
| Boundary (process, crate group, layer) | `#F6F4FC` | `#8D86A8` | label `#4A4560` | dashed rounded frame, label top left |
| Arrow, label border | line `#4A4560`, label border `#D9D5E8` | | | solid = call or data flow; dashed = network or asynchronous |

Page background: its own white rect (`#FFFFFF`) as the first element of the SVG, so the picture is identical on GitHub light and dark mode. Magenta `#FF4F8B` and amber `#FFB93B` are brand accents and are not used as fills for text.

## 3. Measurable criteria (the Tester checks these on the SVG source and the rendered image)

| # | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| D1 | text on its fill | contrast ratio | at least 4.5:1 (all pairs in section 2 pass) | none |
| D2 | arrow vs. white or boundary fill | contrast | at least 3:1 | none |
| D3 | meaning | each kind has a shape cue and a legend entry; a greyscale print still tells kinds apart | yes | none |
| D4 | font | stack `-apple-system, Segoe UI, Helvetica, Arial, sans-serif`; diagram title 26 px bold; node title 18 px bold; node sub text 14 px; boundary label 15 px semibold; arrow label and legend 13 px | as listed | 0 |
| D5 | smallest text in the picture | size at the SVG's natural width | 13 px, never smaller | 0 |
| D6 | grid | every node, boundary, arrow point, legend swatch and the canvas width and height is a multiple of 5 (nodes and frames of 10). Exempt, because they follow their text: arrow-label pills (width, height and the rows of a sequence diagram that are derived from the pill heights), and text baselines | multiple of 5 | +/- 0 |
| D7 | node | corner radius 10 px (frame 12 px); stroke 2 px; boundary stroke 1.5 px | as listed | 0 |
| D8 | gap node to boundary edge | left, right, bottom | 30 px; top 50 px (room for the label) | +/- 2 |
| D9 | gap between two nodes in a column | vertical | 40 to 50 px | +/- 2 |
| D10 | text inside a node | padding to the node edge | at least 12 px on every side; no text crosses a border | none |
| D11 | arrows | orthogonal only (horizontal and vertical segments), stroke 2 px, one arrowhead per end, no crossing of node bodies, crossings of other arrows kept to the minimum (none in the sample) | as listed | none |
| D12 | arrow label | white pill, 6 px radius, sits on its own line, never on another arrow, no overlap with a node or text, and never over an arrowhead (the last 16 px of an arrow stay visible; on a short vertical edge use `beside: true`, on a horizontal one move the pill with `at`) | yes | none |
| D13 | reading direction | main flow left to right, detail top to bottom; the first node (person or trigger) is leftmost | yes | none |
| D14 | size | at most 12 nodes per diagram (boundaries and the legend do not count); more means split into two diagrams linked by name | max 12 | none |
| D15 | outer margin | gap from any element to the picture edge | at least 40 px | +/- 2 |
| D16 | title | one line at top left, 26 px, states what the picture shows ("vuretro containers: three processes, one app"); no number prefix | yes | none |
| D17 | legend | bottom left, one row, only the kinds used in this picture, 26 x 18 px swatches with the same shape cue as the node | yes | +/- 1 |
| D18 | accessibility | `<title>` and `<desc>` in the SVG; the doc gives alt text and a one-line italic caption below | yes | none |
| D19 | file | `docs/assets/diagrams/<kebab-name>.svg` plus `<kebab-name>.mjs` (source), shared code in `diagram-kit.mjs`; the name matches the heading it illustrates (`c4-containers`, `er-data-dictionary`) | as listed | none |
| D20 | width | natural width at most 1700 px, so it is readable on GitHub without zoom | max 1700 | none |
| D21 | content | node names and labels equal the text the source doc used before the redraw (checked by the owner role against code/ADR); style changes never change content | identical | none |

## 4. Rules of thumb for the author

- One idea per picture; if it needs more than 12 nodes, split by level (context, containers, components).
- Short node text: a bold name, then at most two lines of detail; the long explanation stays in the table below the picture.
- Sequence diagrams: lifelines left to right in the order of first use, kit support to be added when the first one is redrawn (same palette, 13 px labels, numbered steps).
- ER diagrams: entity = rounded rectangle with the data-store colour only if it is persisted; relation labels are verbs.
- Keep the old Mermaid source out of the docs once the SVG is reviewed (the script is the source). Until approval a collapsed `<details>` block may keep it.
