---
id: SCREEN-UI-PCART
status: built (all steps merged to main, the UI step in e34f434 on 2026-12-15, Tester PASS r2; not Done until the stakeholder sees the real app, backlog UI-PCART; status updated under DOCREF-DSPEC-1, 2026-12-23); was draft (stakeholder approved the direction "theo khuyến nghị, duyệt hết" on 2026-12-14; the pixel numbers below are the Designer's and are not yet seen on a real screen; options table in section 9 for the one thing that goes past the approval)
date: 2026-12-14
author-role: designer
sources: docs/01-business-analysis/spec/pc-tile-art.md (requirements, Q-01, Q-02, Q-03, Q-09); docs/03-design/UI-PCART/tech-design.md (sections 1-8); docs/06-governance/decisions/CD-018.md; ui/src/components/home/Tile.svelte, ui/src/components/home/Shelf.svelte, ui/src/components/home/Hero.svelte, ui/src/components/Library.svelte, ui/src/lib/homeLayout.js, ui/src/lib/imageKind.js, ui/src/app.css; docs/03-design/UI-39/screen-spec.md (tile, focus, dimming numbers); Domain-expert facts on the icons of this machine (BBCF 128 px round 32-bit BMP, GGST square 256 px 24-bit no alpha, NFS13 square 256 px PNG; others 16-48 px). No reference product was used.
links: UI-PCART (docs/04-wbs/backlog.md), SPEC-PCART, TD-UI-PCART, CD-018, docs/03-design/UI.md
---
Role: designer

# Screen spec: UI-PCART the tile of a Windows game (change to UI-09 Home and the Library grid)

Not a new screen: one change to the tile, for games of the system `windows` that have no manual cover. Console tiles, tiles with a manual or downloaded cover, the focus frame, the dimming, the hover, the chips' colours and the shelf geometry are unchanged. Dark theme only (the app has no light theme). No mockup PNG: the look is fully defined by the numbers in section 3 and the sketches below; a real-page screenshot set (`real/`) is for the Tester after the build. Units: `u` = one design pixel at 1080p (`--u`, homeLayout.js); at 1920x1080 `u` = 1 px, at 1280x800 `u` = 0.70 px.

## 1. Purpose
The person scans the Home shelf (and the Library grid) and must tell Windows games apart at a glance, from the game's own icon when it has one, otherwise from a calm generated tile. Nothing to configure, no refresh button.

## 2. The three kinds of tile (one family)

```
  184u x 184u, radius 16u, tile backdrop = today's .ph gradient of the system colour (Windows blue, unchanged)
  +--------------------------------+
  | [Continue]  <- chip 12u,12u    |  y 12..42  (30u high)
  |                                |  gap 2u
  |        +--------------+        |  y 44..140  slot 96u x 96u, x 44..140, radius 22u
  |        |  icon  OR    |        |
  |        |  monogram    |        |
  |        +--------------+        |
  |  The Witcher 3: Wild H...      |  y 146..174 title, 22u / 600, one line, ellipsis, centred
  +--------------------------------+  10u to the bottom edge
```

| Kind | When | The slot (96u square) contains | The tile backdrop | Title line |
|---|---|---|---|---|
| Cover tile | a manual cover exists | nothing: today's tile (canvas backdrop + contained cover), unchanged | unchanged | unchanged |
| Icon tile | no manual cover, a usable exe icon exists | the icon in the plate (3.1) | `.ph` gradient | yes (3.4) |
| Generated tile | no manual cover, no usable icon, not yet extracted | the monogram plate (4) | `.ph` gradient | yes (3.4) |
| Console tile with no cover | other systems | today's placeholder (system icon + 2-line title), unchanged (REQ-PCART-04) | unchanged | unchanged |

An icon tile and a generated tile have the same backdrop, the same slot box, the same radius and the same title line, so only what is inside the slot differs. The shelf stays calm: every Windows tile is the same blue-dark; the colour variety lives only in the 96u slot of generated tiles.

## 3. The icon tile

### 3.1 The plate and the two icon shapes (answers Q-01)
Decision (Q-01 = option b: icon plus the title line, the same title block as the generated tile; reason: REQ-PCART-43 and the title must stay readable at a distance).

- The slot is a plate: 96u x 96u, radius 22u, `overflow: hidden`, fill `rgba(255, 255, 255, 0.08)` over the tile backdrop (a faint lighter square). No shadow, no border, no `filter` and no `backdrop-filter` (cost, and a square shadow would look wrong around a round badge).
- The icon is drawn inside the plate, centred horizontally and vertically, `object-fit: contain`.
  - Full-bleed opaque square (Strive 256 px, NFS13 256 px): fills the plate, its corners are clipped by the plate's 22u radius, so it reads as an app icon.
  - Round or transparent badge (BBCF 128 px, transparent corners): sits on the faint plate; its transparent corners show the plate; the clip does not touch it.
  - Both end up with the same outer silhouette (the 96u rounded square) or sit inside it, so the shelf is consistent.
- The icon never goes through `imageKind` / `isPixelated` (TD section 1 trap: a 256 px square would be classed "screenshot" and drawn nearest-neighbour). The icon branch decides by its own natural size (3.2).
- No trimming of a transparent border in this item (REQ-PCART-15 is a Should; the plate and `contain` already give a stable size, trimming needs a canvas pass per icon; logged in section 8 as a known deviation).
- The Continue / New chip stays at left 12u, top 12u (30u high, bottom edge at y 42u) and never overlaps the slot (slot top 44u, gap 2u). The Unavailable chip moves, on Windows art tiles only, to the same top-left corner (the chips are already exclusive in code: `blocked` hides the marker), because its console position (bottom-left, 12u) would cover the title line; its width is at most 156u so it stays inside x 12..168. Consoles are unchanged. This is a small deviation from the wording "chips unchanged in position" of REQ-PCART-42; flagged to the BA/PM (section 8).

### 3.2 Size rules (answers Q-02 size and Q-03)
Let `n` = the longer side in pixels of the stored icon (the backend stores the biggest entry unscaled and lossless, TD section 1). `S` = the slot in device pixels = `96 * u * devicePixelRatio`.

| `n` | Treatment |
|---|---|
| `n` < 32 | not usable: treated as "no icon", generated tile (a 16 px icon is 6x too small to be sharp or recognisable) |
| 32 <= `n` < 96 | sharp: `image-rendering: pixelated`, shown at the integer factor `k = max(1, floor(S / n))` of device pixels (so a whole number of device pixels per icon pixel), centred in the plate; never smoothed while `n` <= P. **Small-plate rule (ruling 2026-12-15, DEF-PCARTUI-01):** let `P` = the plate's inner side in device px (not the 96u slot: Library list thumb 28.6 px, Home small windows, 77 px detail plate, 67 px Home plate). If `n` > P integer scaling cannot fit (k would be below 1), so the icon is downscaled smoothly (`image-rendering: auto`) to `contain` in the plate: side = P, aspect ratio kept, centred, never cropped, never larger than the plate, never distorted. At 1080p, 1x display: 32 px -> k 3 (96), 48 px -> k 2 (96), 64 px -> k 1 (64). At a 2x display: 32 -> 6, 48 -> 4, 64 -> 3 |
| `n` >= 96 | smooth: `image-rendering: auto`, `contain` in the plate (BBCF 128 -> 0.75x; Strive/NFS13 256 -> 0.375x). At 2x display the icon is drawn at 192 device px: a 128 px source is upscaled 1.5x, accepted (smooth, not pixelated) |

Reason for 96 (not TD's 128): the slot is 96u, so any icon at least as big as the slot is only ever shrunk or drawn about 1:1 at 1x; the 128 px BBCF badge falls in the smooth case without a special rule.

### 3.3 "Unusable" rule (answers Q-02 content); evaluated once by the backend when the icon is extracted, result cached (a zero-byte `.icon` = "none", per TD)
An icon is unusable (generated tile shown) when any holds, computed over the RGBA pixels of the stored icon:
1. fewer than 5 % of pixels have alpha >= 32 (almost fully transparent); or
2. over the pixels with alpha >= 32, the standard deviation of each of R, G, B is below 8 (out of 255) (flat colour, no shape); or
3. fewer than 4 distinct colours after reducing every channel to 4 bits (a flat or two-tone blob).
A 32-bit icon with an all-zero alpha channel and real colour is first treated as opaque (some old icons store alpha 0 everywhere) before rule 1. These numbers are starting values: the TA's spike on the five real games confirms no real icon is rejected; if one is, the Designer is told and the number changes here.

### 3.4 Title line (same on icon and generated tiles)
Box: left and right 12u, top 146u, height 28u (22u x 1.25, rounded up), bottom gap 10u. `font: 600 22u`, colour `--text` (#e8eaf0), centred, one line, `text-overflow: ellipsis`, `white-space: nowrap`. Contrast against the tile backdrop at least 4.5:1 (the backdrop under the title is the `.ph` gradient, darkest part; with the 22 % dimming overlay it is darker still). One line, not the 2 lines of today's placeholder, because two lines (55u) would not fit under a 96u slot that clears the chip. The full title is shown in the caption under the shelf for the lit tile and is the accessible name (REQ-PCART-41); the picture is `alt=""`, `aria-hidden`.

## 4. The generated tile (answers Q-02 palette, initials)

### 4.1 Plate
The slot is the same 96u box, radius 22u, filled by a gradient from the hash of the title: `linear-gradient(150deg, hsl(h1 55% 28%), hsl(h2 55% 20%))`, plus a 1u inner border `rgba(255,255,255,0.14)` so the plate edge reads against the blue tile. The monogram is on top: `font: 700 40u`, colour `#ffffff`, centred, no shadow, `letter-spacing: 0`, text box at most 88u wide, `overflow: hidden`, no wrapping.
- Hash: FNV-1a 32 bit of the title after NFC normalisation, `trim`, whitespace collapsed to one space, lowercased. The same title gives the same art on every run and machine; the system and the exe do not enter (REQ-PCART-31, 33).
- Hue salt (decided 2026-12-15, after the Engineer found 10 degrees between BlazBlue Centralfiction and YUGI POC YUGI): the hashed bytes are the UTF-8 of `"5:" + normalisedTitle` (the two characters `5` and `:` put in front of the normalised title; one named constant `HUE_SALT = '5:'`). Normalisation is unchanged and comes first. `h1 = fnv1a32(HUE_SALT + normalisedTitle) mod 360`, `h2 = (h1 + 40) mod 360`. Expected h1 for the five example titles (in the order BlazBlue Centralfiction, then the next four of the fixture): 150, 28, 64, 98, 215 (minimum pairwise distance 34, was 10). Without the salt they were 271, 61, 281, 325, 78. The salt depends only on the title, so art never changes when the library changes. Saturation 55 % and lightness 28 % / 20 % saturation 55 % and lightness 28 % / 20 % are fixed for every hue.
- Contrast: white text on the lighter end `hsl(h, 55%, 28%)`; the worst hue is yellow-green (about 60 deg): rgb(111,111,32), relative luminance 0.148, contrast with white 5.3:1; every other hue is higher. So the rule is: >= 4.5:1 for all 360 hues (the Engineer's test loops over h = 0..359).
- No artwork pretence: no gradient scene, no symbol, no logo, no system icon on the plate (the system is already given by the tile colour); it is plainly a monogram.
- Collisions: with 360 hues two of 200 random titles share an identical hue often (about 40 % of titles have a twin somewhere in 200). Accepted: the monogram and the title line always differ, and two neighbouring tiles share a hue with chance 1/360. For the five example titles the hues must differ pairwise by at least 15 degrees; this is met by the salt above (one change, closed).

### 4.2 Initials (graphemes via `Intl.Segmenter`, never `slice` on code units)
1. Split the title into words on whitespace and `- _ . : ; , ' ’ / & + ( ) [ ]`. Drop a leading English article (the, a, an) only when at least two other words remain.
2. Two or more words: the first grapheme of the first two words (uppercased with `toLocaleUpperCase` where the script has case). "BlazBlue Centralfiction" -> BC, "Ведьмак 3" -> В3, "Tom Clancy's GRAW 2" -> TC.
3. One word:
   - Latin or Cyrillic or Greek with a lower-to-upper boundary (camel case): the capital letters, up to two: "BlazBlue" -> BB.
   - otherwise the first two graphemes, uppercased: "NFS13" -> NF, "A" -> A, "2048" -> 20.
   - CJK and Hangul without spaces ("ブレイブルー", "戰國無雙"): the first two graphemes (ブレ, 戰國); at 40u two full-width glyphs are 80u, inside the 88u text box.
   - Arabic and Hebrew: the first grapheme of the first word only (joining letters look wrong when two are cut apart).
4. A title that starts with an emoji or another extended pictographic grapheme: that one grapheme alone, drawn in the system emoji font (not tinted).
5. Empty, whitespace or punctuation-only title: the Windows system icon (`Icon name="windows"`) at 48u, colour `--c`, on the plate, instead of text.
6. Font: the UI font stack first, then the system fallback for missing glyphs (`font-family: var(--font-ui), system-ui, sans-serif`). A square box or "?" glyph is a fail.
7. Titles of more than 120 characters: only the first two words and the title line's ellipsis matter; nothing grows beyond the boxes.

## 5. States

| State | What the person sees | Rule |
|---|---|---|
| Loading (icon not yet extracted, or the shelf just opened) | the generated tile (the monogram plate) | same slot box, so nothing moves |
| Icon ready | the icon replaces the monogram in the same slot | crossfade 150 ms: the icon fades in (opacity 0 to 1) while the monogram plate fades out (1 to 0), both `ease-out`, only `opacity` animates, then the monogram is removed from the DOM. Under `prefers-reduced-motion`: swap with no animation. Never blocks or queues input; no layout shift (VW-PCART-12) |
| No icon / unusable / exe missing / error | the generated tile stays, forever, no further swap and no error mark | |
| Manual cover set | the cover tile at once (no crossfade from icon needed beyond today's behaviour); removing it brings the icon (or the generated tile) back | REQ-PCART-01, 02 |
| Games added after the change | the icon is extracted at install time, so the first shelf view after install is already final and shows no swap | TD section 8 ruling 1 |
| Hover, focus, selected, dimmed, dragged | exactly as UI-39: hover 1.04 + 2 px outline, lit 1.12, dimmed 22 % black overlay, the fixed frame, 1.00 during a drag | the slot and the title line sit inside the tile, so they scale with it |
| Blocked | Unavailable chip top-left (3.1); the slot and title unchanged | |
| Light / dark | the app is dark only; nothing to specify for light. If a light theme ever exists this spec is reopened | |
| Forced colours / high contrast | the tile keeps its structure; the monogram uses `CanvasText` on `Canvas`; the icon is unchanged | |

## 6. Other places that show the game's picture (answers Q-09)

| Place | Code | Decision |
|---|---|---|
| Home shelf tile | `home/Tile.svelte` | icon tile / generated tile as above |
| Home hero (the blurred full-bleed backdrop behind the shelf, "continue playing") | `home/Hero.svelte` | unchanged: it keeps its existing chain (cover, then a save-state picture, then a generated gradient). A 96-256 px icon blown up full-bleed and blurred would be a colour wash that adds nothing and changes the first screen (options in section 9, option A is recommended) |
| Library grid card | `Library.svelte` `.cover` (l. 390-392) | option B (section 9): the same icon plate / monogram plate, scaled to the card's cover box (the plate is 52 % of the card's short side, centred, same radius ratio 23 %), not `object-fit: cover` (it would crop and pixelate an icon) |
| Library list row thumb | `Library.svelte` `.thumb` (l. 374) | option B: the icon (or the monogram) inside the thumb square, contained, no title (the row has one) |
| Library detail panel big picture | `Library.svelte` `.crt.big` (l. 414) | option B: the icon plate centred, 96u-equivalent at the panel's scale, no title (the panel has one) |
| Library hero card | `Library.svelte` l. 276 | option B: same as the detail panel |
| Search results, menus, wizard | rows with a title only | no picture; nothing to do |
| Native games (`NativeGames.svelte` 96x72 cover) | manual cover field only | unchanged |

The same plate component and the same size rules (3.2, 3.3, 4) are used everywhere the icon appears, so there is one rule, not one per screen.

## 7. Measurable criteria (VW-PCART)
Units: `u` per section header. A length measured in px on screen is `value * u`; tolerance is `+/- 0.5u` unless stated, never less than `+/- 1` device px. Measure with `node scripts/ui-shots.mjs` or the DOM (`getBoundingClientRect`, `getComputedStyle`) of the tile with `data-tile`. The default window is 1280x800 (`u` = 0.70) and the reference check is 1920x1080 (`u` = 1.00); both must pass.

| ID | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| VW-PCART-1 | Windows tile (any kind) | box | 184u x 184u, radius 16u | +/- 0.5u |
| VW-PCART-2 | slot (icon plate or monogram plate) | box in the tile | left 44u, top 44u, width 96u, height 96u (centred horizontally: left gap = right gap) | +/- 0.5u; left gap minus right gap 0 +/- 1 px |
| VW-PCART-3 | slot | corner radius | 22u | +/- 0.5u |
| VW-PCART-4 | gap from the Continue / New chip bottom to the slot top | distance | 2u (chip bottom y 42u, slot top y 44u) | +/- 0.5u; chip and slot rectangles do not intersect |
| VW-PCART-5 | title line | box and style | left/right 12u from the tile edges, top 146u, height 28u, bottom gap 10u; font 22u, weight 600; one line; centred | +/- 0.5u; computed line count 1 |
| VW-PCART-6 | gap slot bottom to title top | distance | 6u | +/- 0.5u |
| VW-PCART-7 | icon plate fill | colour | `rgba(255,255,255,0.08)` over the tile backdrop; no `box-shadow`, no `filter`, no `backdrop-filter` on the plate or the icon | colour +/- 2 per channel after blending; computed style `none` |
| VW-PCART-8 | icon `n` >= 96 (BBCF 128, Strive 256, NFS13 256) | rendering | `image-rendering: auto`; rendered box = contain in the 96u plate (longer side 96u); centred | +/- 0.5u; centre offset 0 +/- 1 px |
| VW-PCART-9 | icon 32 <= `n` < 96 (fixture 32 px and 48 px) | rendering | `image-rendering: pixelated`; rendered size = `n * k` device px with `k = max(1, floor(96 * u * dpr / n))`; centred in the plate; no smoothing visible at 1:1 zoom of the screenshot | size exact +/- 0 device px (an integer multiple of `n`) |
| VW-PCART-10 | icon `n` < 32 (fixture 16 px), fully transparent, flat grey, < 5 % opaque | tile kind | generated tile (monogram plate present, no `img`) | exact |
| VW-PCART-11 | a 256 px square icon | route | does not go through `imageKind`/`isPixelated`: `image-rendering` is `auto` (a unit test fails if it is `pixelated`) | exact |
| VW-PCART-12 | slot and title boxes before and after the icon arrives | box | identical rectangles (0 layout shift); the swap lasts 150 ms (opacity only); with `prefers-reduced-motion` the swap is instant (0 ms) | rectangles +/- 0 px; duration +/- 20 ms |
| VW-PCART-13 | monogram plate | gradient | `linear-gradient(150deg, hsl(h1 55% 28%), hsl(h2 55% 20%))`, `h2 = (h1 + 40) mod 360`, 1u inner border `rgba(255,255,255,0.14)` | hsl +/- 1 |
| VW-PCART-14 | monogram text | contrast and style | white `#ffffff` on the lighter gradient end, contrast >= 4.5:1 for every h in 0..359; font 700 40u; text box <= 88u wide | ratio >= 4.5 exact |
| VW-PCART-15 | title line (every kind) | contrast | `--text` against the sampled tile backdrop under the title >= 4.5:1, in the lit and in the dimmed (78 %) state | >= 4.5 exact |
| VW-PCART-16 | initials for the fixtures | text | "BlazBlue Centralfiction" BC, "BlazBlue" BB, "NFS13" NF, "A" A, "KC Ultimate Masters" KU, "YUGI POC YUGI" YP, "GUILTY GEAR STRIVE" GG, "Ведьмак 3" В3, "ブレイブルー" ブレ, "戰國無雙" 戰國, an emoji-first title = that emoji alone, "" = the Windows icon; none renders a missing-glyph box | exact |
| VW-PCART-17 | determinism | hash | the same title gives the same `h1` and initials in two runs and in two library orders; renaming changes them | exact |
| VW-PCART-18 | the five example titles | hue spread | `h1 = fnv1a32('5:' + normalisedTitle) mod 360` gives 150, 28, 64, 98, 215; pairwise `h1` distance >= 15 degrees (circular) | h1 exact; distance >= 15 exact |
| VW-PCART-19 | Unavailable chip on a Windows art tile | position | left 12u, top 12u, width <= 156u (right edge <= 168u), does not intersect the slot or the title line; on console tiles it stays at left 12u, bottom 12u | +/- 0.5u |
| VW-PCART-20 | cover tile (manual cover) and console tiles | look | unchanged: the existing Tile tests and the UI-39 numbers (V14-V19, VF checks) pass without edits | exact |
| VW-PCART-21 | focus, hover, selected, drag states of an art tile | look | identical to UI-39: lit scale 1.12, hover 1.04 + 2 px outline, 22 % dim overlay, frame ring; the plate and title scale with the tile and stay inside the 16u-radius clip | scale +/- 0.01 |
| VW-PCART-22 | five example tiles side by side | family | all five share VW-PCART-1..6 rectangles exactly (same slot, same title baseline), no two identical | exact |
| VW-PCART-23 | accessible name | aria | `aria-label` = title (plus ", unavailable: reason"); the picture is `alt=""` and `aria-hidden` for icon, monogram | exact |
| VW-PCART-24 | Library (only if option B is chosen) card cover, list thumb, detail picture, library hero | picture | the icon / monogram plate centred in the box, contained, same size rules, never `object-fit: cover`, never cropped; plate side = 52 % of the box's shorter side, where "box" = the inner (content) box inside the 1 px border (ruling 2026-12-15: 180 px card -> inner 178 -> 92.56 px; 150 px box -> inner 148 -> 76.96 px) | +/- 1 px; 52 % of the inner box +/- 1 point |
| VW-PCART-25 | any icon plate where `n` > plate inner side P (list thumb 28.6, detail 77, Home 67, small windows) | drawn icon | rendered side = P (+/- 1 px) on its longer side, aspect ratio n_w:n_h kept (+/- 1 %), centred (+/- 1 px), fully inside the plate (0 px overflow, 0 px cropped), `image-rendering: auto` (smooth); when `n` <= P it stays pixelated at integer k with side = n*k (+/- 0 px) | as stated |

The Tester checks VW-PCART-1..23 on the Home shelf at 1280x800 and 1920x1080, with fixtures: a 128 px round 32-bit BMP-with-alpha icon, a 256 px opaque square, a 256 px PNG square, a 48 px, a 32 px, a 16 px, a fully transparent, a flat grey, and no icon.

## 8. Engineer-facing numbers and known deviations

Numbers (all in `u`, add to `homeLayout.js` as named constants, not ad-hoc): `ART_SLOT = 96`, `ART_SLOT_TOP = 44`, `ART_SLOT_RADIUS = 22`, `ART_TITLE_TOP = 146`, `ART_TITLE_H = 28`, `ART_TITLE_SIDE = 12`, `ART_PLATE_FILL = rgba(255,255,255,.08)`; `ICON_MIN = 32` (below: no icon), `ICON_SMOOTH_MIN = 96`; unusable rule: alpha >= 32 counts as opaque, share < 5 %, std < 8 per channel, < 4 colours at 4 bits per channel; monogram: `h1 = fnv1a32('5:' + normalisedTitle) mod 360`, `h2 = h1 + 40`, S 55 %, L 28 / 20 %, text 700 40u white, text box 88u; crossfade 150 ms `ease-out`, opacity only; the 22 % dim overlay, 1.12 / 1.04 scales and `contain: layout paint style` of the tile are unchanged.

Known deviations and open points, to be recorded and not hidden:
1. REQ-PCART-15 (trim a transparent border, Should): not done in this item (3.1). A 256 px icon whose picture fills 50 % of its canvas will look about half the plate. Revisit after the real icons are seen.
2. REQ-PCART-42 wording "chips unchanged in position": the Unavailable chip moves to the top-left on Windows art tiles (3.1). The BA may reword; no other chip moves.
3. One title line instead of two on Windows art tiles (3.4): console placeholders keep two.
4. The menu item "Reset cover" does nothing for a Windows game with only an icon (TD section 4); hiding it when no manual cover exists is a small separate behaviour change, not specified here.
5. Q-08 (console tiles with no cover also get generated art): not in this item, as the BA recommended.

## 9. Options for the stakeholder (the one thing past the approval)

The approval covers "Windows game tiles". Whether the Library screens and the Home hero also change is a visible default, so it is asked here and not decided.

| Option | What changes | For | Against | Cost |
|---|---|---|---|---|
| A. Home shelf only; Library and hero keep the generic monitor | one screen | smallest change | the same game has two different pictures on two screens, which looks like a bug | smallest |
| B (recommended). Home shelf plus Library grid, list thumb, detail panel and Library hero card; Home hero unchanged | every tile and thumbnail of a Windows game shows the same picture | one rule everywhere; the Library no longer shows the generic monitor for PC games | more places to build and check (VW-PCART-24) | medium |
| C. B plus the Home hero uses the icon as a tinted backdrop | the Home first screen changes for a PC game | the hero matches the shelf | a blurred 96-256 px icon is a flat colour wash, and the hero is a stable, calm first screen the stakeholder already approved (UI-31) | medium, and a visible default change |

Until the stakeholder answers, the Engineer builds the Home shelf part (sections 2-5, VW-PCART-1..23), which is the same under A, B and C.

## 10. Keyboard, focus, pointer
Unchanged (UI-39). The tile remains one `button`; no new focusable element, no new action, no refresh control (Q-11).

## 11. How it is checked and what was not verified
Checks are the table in section 7. Not verified: no screenshot, no real icon and no real shelf was seen by the Designer; the numbers 96u, 44u, 5 %, 8 and 4 colours are design values from the geometry (chip 42u, tile 184u) and the Domain-expert's icon facts, not measured on the five real games; the hue contrast (5.3:1 worst case) was computed by hand for the yellow-green hue, not by a script; the real width of the Continue and Unavailable chips was estimated (about 108u and 156u), not measured; the mockup before/after review is empty because there is no build yet.
