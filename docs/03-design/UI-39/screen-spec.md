---
id: SCREEN-UI-39
status: approved-for-build (rev 7 = rev 6 with the 640x400 open band corrected from 110 to 94, a number slip, no change of decision; rev 6 = rev 5 plus the geometry and rubber-band corrections of 2026-12-11, no change of decision; stakeholder decision CD-016: Q1 = D, Q2 = the Designer's recommended global scale (floor 0.70, tile 184), Q3 = the amended reading rule); built, merged to main in 8e5dfb6 on 2026-12-11 (Tester PASS, headless checks only; not seen on a real Retina screen); status updated under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-11
author-role: designer
sources: the user's screenshot and words of 2026-12-11 (via the PM); docs/03-design/UI-09/screen-spec.md (3.1-3.4, 5.1, 5.3, V14-V19, V27-V29, V50-V52); docs/03-design/UI-32/screen-spec-drag.md; docs/03-design/UI-39/tech-design.md (TA, read); ui/src/components/home/Tile.svelte, Shelf.svelte, ui/src/lib/homeLayout.js (read). No reference product is used. Not seen running: the app was not launched.
links: CD-016 (docs/06-governance/decisions/CD-016.md), docs/03-design/UI-39/tech-design.md, docs/03-design/UI.md (Home), docs/04-wbs/backlog.md (UI-39), docs/03-design/UI-40/screen-spec.md (the next change in the same area)
---
Role: designer

# Screen spec: UI-39 the selected game is always marked and pinned, and Home is smaller (change to UI-09 Home)

Rev 5 is the approved version. The options that were open in rev 1-4 are decided (section 8 lists what was rejected). Nothing is drawn that is new except one fixed selection frame; the tile cue is replaced, not added.

## 1. What the user asked and what is decided

User (2026-12-11, paraphrased): the selected game must stand out and stay pinned, also while the list is dragged; and the Home screen is too big for a desktop (text and game images).

| Decision | Value (CD-016) |
|---|---|
| Q1 "pinned" | D: a fixed selection frame at the left slot, always visible, at rest and during a drag; during a drag tiles pass through it and the caption shows the game inside it |
| Q2 "smaller" | global scale floor 0.85 to 0.70, tile 216 to 184 design px |
| Q3 reading rule | amended (section 2.4) |

## 2. The design

### 2.1 Selection frame (one element)

- One frame, fixed at the shelf's left slot, outside the moving strip. Box 206.08u x 206.08u (the box of the enlarged tile: 184u x 1.12, called 206u below). Geometry (rev 6 correction): the tile sits 20u inside the shelf and grows 11.04u each side, so the box left is `sx` + 8.96u (about 9u) and its top is shelf top + 8.96u; the ring (3u + 4u = 7u) then reaches 1.96u (about 2u) from the shelf's left and top clip edges, so it is not cut. (Rev 5 said `sx` + 7u, which was the old 216 tile: 20 - 12.96 = 7.04.) `sx` is the shelf's left edge, not the ring edge.
- Look: the existing ring, always shown, with the mouse, keyboard or pad and also when the window is not focused: inner dark gap `max(2px, 3u)` `#090b10`, outer `max(3px, 4u)` `#ffb347`, radius follows the tile (16u x 1.12). No transition, no animation.
- It replaces the per-tile ring and the "no ring with the mouse" rule (UI-09 5.1 and V52 change). The hover outline of a non-current tile stays (V28). Forced-colors mode: a 3 px outline in the system highlight colour, offset 3 px.
- The Play, "..." and top-bar focus rings are unchanged. The frame marks the selection, not the keyboard focus: it stays visible while focus is on Play or the top bar.

### 2.2 Tile states

| State | Size | Brightness |
|---|---|---|
| Lit tile (the tile inside the frame: at rest the current tile; during a drag the tile nearest the slot, `view ?? cur`) | scale 1.12 at rest, 1.00 during a drag | 100 % |
| Any other tile | 1.00 | 78 % (22 % black overlay, not a per-tile filter: TA decision T4) |
| Hovered non-lit tile (not during a drag) | 1.04 + 2 px outline (V28) | 100 % |

Decided (TA point, 2.3 of the tech design): during a drag the lit tile is `view ?? cur`, not the start tile, because the frame marks the tile inside it. The "Continue" chip stays on its tile and is never dimmed (11:1).

### 2.3 Pinned behaviour, at rest and during a drag

At rest (unchanged from UI-09 D2): the current tile sits at the slot, the strip slides 220 ms under it, the title block and Play are below.

While the pointer is down and past the 6 px threshold:
1. Every tile is at scale 1.00 (the start tile shrinks back in the existing 200 ms scale); the strip follows the pointer 1:1; tiles pass through the still frame; the tile inside the frame is lit (100 %), the others 78 %.
2. The caption title and the info line show the game of the tile nearest the slot (`view`): a plain text swap, no animation, at most one per 212u of travel. Hero picture, Play label and progress panel stay on the start game until release (UI-32 4.2: no picture flicker).
3. On release the tile nearest the slot becomes current (tie toward the start), it grows to 1.12 inside the frame, hero, Play and panel cross-fade as today (220 ms slide, 200 ms scale and cross-fade). The caption does not change at release.
4. Esc, window blur or pointer cancel: the caption returns to the start game, nothing is selected, the frame has not moved.
5. Hover and pressed stay suspended during the drag, wheel and keys are ignored (UI-32 4.2). Reduced motion: scale and slide are instant; the frame and the text swap are identical.

This supersedes UI-32 section 4.2 first paragraph and the bullet "the caption no longer sits under its tile", checks VD11 and VD14 (title and info line only). Everything else of UI-32 stays; its pitch value 244u becomes 212u.

### 2.4 Scale and the reading rule

One number, as today: `--u = clamp(floor, min(h / 1080, w / 1920), 2)`; the only change is `floor = 0.70` for windows of at least 1000 x 640 (0.5 below, unchanged). No JavaScript zoom or devicePixelRatio is added; the Library and sidebar are unchanged.

New geometry (design px, multiplied by `u`): tile 184, gap 28, pitch 212, current box 206 (x 1.12), shelf band 224 (20 + 184 + 20), caption top = `sy` + 320 (shelf top `sy` + 80 plus band plus 16), title block bottom = `sy` + 404, Play and panel unchanged (bottom anchored), top bar 56. The open hero band grows by 32u.

Amended reading rule (CD-016 Q3, applies to every Home screen): at 1920 x 1080 and above, body text at least 24 px at 1080p as before; in a smaller window, body text at least 16 px and the smallest text at least 14 px (computed CSS px). Contrast rules are unchanged (4.5:1 over artwork with a scrim, ring at least 3 px, 3:1).

Values (these are the numbers the pure `homeGeometry(w, h)` of the tech design asserts):

| Window | `u` | body (24u) | smallest text (20u) | tile | tile share H / W | shelf+caption block (404u) share of H | top bar / Play height |
|---|---|---|---|---|---|---|---|
| 1000x640 | 0.700 | 16.8 | 14.0 | 129 | 20.1 % / 12.9 % | 44.2 % | 39 / 50 |
| 1280x800 | 0.700 | 16.8 | 14.0 | 129 | 16.1 % / 10.1 % | 35.4 % | 39 / 50 |
| 1440x900 | 0.750 | 18.0 | 15.0 | 138 | 15.3 % / 9.6 % | 33.7 % | 42 / 54 |
| 1512x982 | 0.7875 | 18.9 | 15.8 | 145 | 14.8 % / 9.6 % | 32.4 % | 44 / 57 |
| 1920x1080 | 1.000 | 24 | 20 | 184 | 17.0 % / 9.6 % | 37.4 % | 56 / 72 |
| 2560x1440 | 1.333 | 32 | 26.7 | 245 | 17.0 % / 9.6 % | 37.4 % | 75 / 96 |
| 640x400 | 0.500 | 12 | 10 | 92 | 23.0 % / 14.4 % | 50.5 % | 28 / 36 |

(640x400 is the 200 % zoom case; the 16 / 14 px minimums do not apply below 1000 x 640 because 12 CSS px are 24 device px there.)

Visible requirement from the mount window: at any supported window up to 5120 x 1440 the strip is filled with tiles right up to the right fade, never an empty stretch wider than one pitch (the buffer size is the TA's).

### 2.5 What stays unchanged

Top bar, caption layout, Play, "..." and panel layout and their `u` multiples; D2 anchoring; keyboard and pad paths (one tab stop on the current tile); click and double-click (5.3); drag threshold, snap and rubber-band (UI-32); chip rules; the hero and its scrims; reduced motion and blur fallbacks; the Library and the sidebar.

## 3. Measurable criteria (dark; windows 1920x1080, 1280x800, 1000x640 unless stated; `u` as above; tolerance in brackets)

- **VF1** Frame: exactly one element `[data-frame]`, not inside the moving strip; its `box-shadow` has an inner layer `max(2px,3u)` `#090b10` and an outer layer `max(3px,4u)` `#ffb347` (V50, total 7u +/- 1); it is present with `data-input` mouse, keyboard, pad and with the window blurred.
- **VF2** No tile has its own ring in any input mode; a non-lit tile has only the hover outline (V28).
- **VF3** Brightness: sampled on a flat placeholder tile, a non-lit tile is 0.78 (+/- 0.03) of the lit tile; the lit tile 1.00 (+/- 0.01); a hovered non-lit tile 1.00 (+/- 0.03). The change follows in 200 ms (+/- 20). No `filter` is set on tiles at rest or in the transition.
- **VF4** The accent ring against the inner gap at least 3:1 (V51: 11:1) and against the adjacent dimmed tile at least 3:1 at four sample points.
- **VF5** Tile box 184u x 184u (+/- 1), pitch 212u (+/- 1), enlarged current box 206u (+/- 1) at scale 1.12 (+/- 0.005), clear space from the ring's outer edge to the next tile 9.96u (about 10u; pass if at least 8u) (next tile left 232u, ring outer right 222.04u, both from the shelf left).
- **VF6** Shelf band height 224u (+/- 1); shelf band bottom to caption top 16u (+/- 1), and ring outer bottom to caption top 17.96u (about 18u, +/- 1) (ring bottom is 222.04u below the shelf top); caption title top to shelf band top 240u (+/- 1); caption top from the window top `sy` + 320u (+/- 1).
- **VF7** Hard caps at every window of at least 1000 x 640: current tile box at most 25 % of height and 15 % of width; shelf band at most 30 % of height; focus scale at most 1.15. Table values of 2.4 (+/- 1 point for shares, +/- 1 px for the tile box) at 1000x640, 1280x800, 1440x900, 1512x982, 1920x1080, 2560x1440; at 1000x640 shelf band 157 px = 24.5 % (+/- 1 point).
- **VF8** Placeholder title `#e8eaf0` over its dimmed gradient at least 4.5:1 (sample in the PNG).
- **VF9** Pinned at rest: after 20 random Left/Right steps the current tile's scaled box (scale 1.12) has left = `sx` + 8.96u and top = shelf top + 8.96u, each +/- 1 px (absolute CSS px, not u: 6.3 px at u 0.70, 8.96 px at u 1.0), every time; the caption title equals the current game's title.
- **VF10** Reduced motion: dimming and the frame change in 0 ms; scale and slide are instant; still one frame, still 0.78.
- **VF11** Light OS theme: Home is dark only; the same values hold.
- **VF12** The frame box is 206u (+/- 1), left `sx` + 8.96u and top shelf top + 8.96u (each +/- 1 px), equal to the VF9 box of the current tile at rest (the two boxes differ by at most 1 px), at rest and during a drag; its position changes by at most 0.5 px between the first and last frame of a 300 px drag; its outer ring edge is not cut by the shelf's clip at windows of at least 1000x640: margin = 8.96u - (max(2px,3u) + max(3px,4u)) is 1.96 px at u 1.0 and 1.17 px at u 0.70; pass if at least 1 px (a measured margin below 1 px fails). At 640x400 (u 0.5) the minimum-pixel ring (2 px + 3 px) is 0.5 px wider than the box offset (4.48 px), so up to 0.5 px of the ring may be clipped there; accepted, not tested (below the 1000x640 gate; a hairline of a 200 % zoom case).
- **VF13** During a drag (past 6 px) every tile has scale 1.00 (+/- 0.005); the former start tile returns to 1.00 within 200 ms (+/- 20); replaces VD11.
- **VF14** During a drag the caption title and info line equal those of the tile whose centre is nearest the frame centre; over a 300 px drag they change exactly once per 212u of travel (+/- 1 px at the switch point); 0 transitions or animations on the caption; hero image source, Play label and panel text are unchanged until release; the tile inside the frame is at 100 % and every other tile at 78 %.
- **VF15** Release: the tile named in the caption at release is the current tile 220 ms later (+/- 20), inside the frame at scale 1.12; the caption does not change at release.
- **VF16** Pointer cancel (Esc, blur): the caption returns to the start game, no selection change, the frame has not moved.
- **VF17** `--u` on the Home root: 1280x800 0.700, 1440x900 0.750, 1512x982 0.7875, 1920x1080 1.000, 2560x1440 1.333, 1000x640 0.700, 640x400 0.500 (+/- 0.005); computed body font-size 16.8 / 18.0 / 18.9 / 24 / 32 px (+/- 0.3) at the first five; no text below 14 px at windows of at least 1000 x 640 and none below 16 px for body text; tile box 129 / 138 / 145 / 184 / 245 px (+/- 1). The Library and sidebar are unchanged.
- **VF18** Forced-colors: the frame is drawn as a 3 px outline or thicker (not removed).
- **VF19** At 5120x1440 the strip has tiles up to the right fade (no empty stretch wider than 212u).

States to check per window: rest, hover on a neighbour, hover on the lit tile, keyboard focus, pad focus, focus on Play (frame still shown), pressed (V29), dragging, narrow 640x400.

## 4. Accessibility

Selection is carried by the frame (shape), size at rest, brightness and the caption, never colour alone. The "Continue" badge (20u black on `#ffb347`, 11:1) is unchanged and means "resume", not "selected". The tab stop is the current tile (an `aria-current` attribute is recommended, the TA's note). Contrast rules unchanged.

## 5. Mockup

None was made for this item: the numbers above are enough and the rest is the existing UI-09 mockup. The UI-40 mockup (`docs/03-design/UI-40/mockup/`) is drawn at this scale with the frame, the 78 % dimming and tile 184, so it shows the result.

## 6. UI-09 and UI-32 documents the Engineer must recompute (formula: every px = design value x `u`, with `u` as in 2.4)

The Engineer (with the TA's note in the UI-09 tech design) updates the numbers below in `docs/03-design/UI-09/screen-spec.md` and UI-32 and the tests that quote them. New geometry: tile 184, pitch 212, band 224, caption top `sy` + 320, title block bottom `sy` + 404, open band = Play top (`H` - `sy` - 128u) minus title block bottom.

| Where | Old value | New value |
|---|---|---|
| UI-09 3.1, D9 and V1 | floor 0.85, "u 0.85 at 1280x800 and 1000x640" | floor 0.70; u 1.000 / 0.700 / 0.700 / 0.500 at 1920x1080 / 1280x800 / 1000x640 / 640x400 |
| UI-09 3.2 regions table | tile 216, shelf viewport height 256, caption top `sy` + 352, title bottom `sy` + 436, open band 408 | tile 184, 224, `sy` + 320, `sy` + 404, open band 440 at 1080p |
| UI-09 section 7 value table (all columns that carry px at u 0.85) | e.g. top bar 47.6, tile 183.6, pitch 207.4, current box 205.6, shelf top 108 / 100, title block top 339.2 / 331.2, open band 240.6 / 96.6, Play 61.2, panel 476 x 166.6, hints 27.2, fonts 34 / 20.4 / 23.8 | at u 0.70 (1280x800 and 1000x640): top bar 39.2, tile 128.8, pitch 148.4, current box 144.3, shelf top 96 / 88, caption top 264 / 256, title block bottom 322.8 / 314.8, open band 347.6 / 203.6, Play 50.4 high, panel 392 x 137.2, hints 22.4, title 28, body 16.8, Play 19.6, hints 15.4, chip 14; the 1920x1080 and 640x400 columns keep u 1.0 and 0.5 but tile 184 / 92, caption top 374 / 180 (from the window top, `sy` 54 / 20), open band 440 / 94 (rev 7: 316 - 222 = 94; rev 6 wrote 110 by adding the 32 design px unscaled; derive the rest) |
| UI-09 V4, V17, V18, V19, V50 "3.4 px at u 0.85", the narrow-window row of section 6 ("open hero band shrinks from 408 to 96.6") | | recompute: the ring is `max(3px, 4u)` = 3 px at 0.70; the open band shrinks from 440 to 203.6 at 1000x640 |
| UI-09 V16 | focus scale 1.12 | unchanged (1.12 inside 1.08 to 1.15) |
| UI-09 V52, 5.1 | no ring with the mouse | superseded by VF1 and VF2 |
| UI-32 header, 4.3, VD16 and the drag table | pitch 244u, half pitch 122u, "207.4 px at 0.85", rubber-band 122u = 104 px | pitch 212u (148.4 px at 0.70), half pitch 106u; rubber-band limit 106u (74.2 px at 0.70), i.e. rev 6 DECIDES half a pitch (see 6.1), not 122u |
| UI-32 VD11, VD14 (title) | start tile stays enlarged; caption unchanged | superseded by VF13 and VF14 |
| `ui-shots` scenario `home:drag` | coordinates based on 244 | use the constants |

### 6.1 Rubber band decision (rev 6)

Question: UI-32 keeps 122u while the pitch becomes 212u (old rule: limit = 0.5 x pitch = 122u). Decision: **106u = 0.5 x 212u.** Reason: the rule in UI-32 was "half a pitch", the feel the user approved is that the end tile can be pulled less than the snap distance (never far enough to look like the next slot), and 122u would be 0.575 pitch, a longer, looser stretch than approved. Effect in px: 106u is 74.2 px at u 0.70, 106 px at u 1.0. The curve `s(o) = M x o / (o + M)` is unchanged with `M = 106u`: o 106u gives 53u, o 212u gives 70.7u. Engineer: change one constant, `RUBBER_LIMIT = 122 / 212` back to `0.5` in `ui/src/lib/homeDrag.js` (the old value of the constant), and the tests that quote 122u (homeDrag.test.js, ui-shots drag fixture, VD26 numbers) to M = 106u. This overrides the Engineer's current 122u and the UI-39 rev 5 wording "unchanged in u"; it is a design detail inside UI-32's own rule, not a new stakeholder choice (the PM may still raise it).

### 6.2 Caption without a clock parameter

`captionLine(game, { systemName })` without `now`, with `formatAgo` reading the clock, is acceptable: the caption is plain text, and VF14 compares it with the tile's own line computed by the same function. Tests of "ago" text must use a faked clock or dates relative to the real clock (e.g. played 3 days ago), never a fixed date.

## 7. Not verified

Not seen running; the user's window size is unknown (a window between 1000x640 and about 1630x920 is likely); contrast values are arithmetic until the Tester samples a PNG; dimming cost on a weak GPU is for the TA and Tester.

## 8. Rejected (decided in CD-016)

Q1 A (ring only), B (a previous tile peeks) and C (centre slot); Q2 A, B, C and E (floors 0.85, 0.85 with smaller tile, 0.75, 0.667) and F (two scales by last input, kept as a later idea if a 1080p desktop monitor must also be smaller); Q3 B (keep the 24 px rule at all sizes).
