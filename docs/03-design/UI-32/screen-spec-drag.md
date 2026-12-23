---
id: SCREEN-UI-32-DRAG
status: built (on main since f33a13f, Done 9f7c332, both 2026-12-09; Tester PASS r3); the user decided the visible choices in CD-008 and CD-010; approval of this screen spec as a whole not recorded; numbers updated for UI-39 on 2026-12-11 (pitch 212u, floor 0.70, rubber band M = 106u; section 4.2 caption/enlarged-tile rules superseded by UI-39 2.3); the mockup is superseded (see the note under the heading); status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-23
author-role: designer
sources: docs/01-business-analysis/spec/ui-09-home-shelf-drag.md (DRG1-DRG29, BA); docs/06-governance/decisions/CD-008.md (Q1 A, Q2 A, Q3 A); docs/03-design/UI-09/screen-spec.md (D2, 3.4, 5.3, 5.5, V15-V17, V28, V29, V52); ui/src/components/home/Shelf.svelte, Tile.svelte, ui/src/app.css (read). No reference product is used; the drag of a strip is a common direct-manipulation gesture and nothing of another product is copied.
links: UI-32 (docs/04-wbs/backlog.md), docs/03-design/UI-09/screen-spec.md, docs/01-business-analysis/spec/ui-09-home-shelf-drag.md, docs/03-design/UI-32/mockup/drag-frames-1280.png, docs/03-design/UI-32/mockup-drag.html
---
Role: designer

# Screen spec: UI-32 dragging the Home shelf (addition to UI-09)

> **Status note (2026-12-23, DOCREF-DSPEC-1).** Built: on `main` since f33a13f, Done in 9f7c332 (2026-12-09, Tester PASS r3). **The mockup `mockup/drag-frames-1280.png` is superseded:** it is drawn at `u` 0.85 and pitch 244 with the start tile enlarged during the drag, before UI-39; the numbers of this spec (pitch 212u, rubber band 106u) and `docs/03-design/UI-39/screen-spec.md` 2.3 (no tile enlarged during a drag, the fixed selection frame, VF14) win, and L1 below is read with that rule. The image is not redrawn here: the redraw is DOCREF-REDRAW-1 (from the image audit DOCREF-IMAGES-1).

This is an addition, in its own file so it can be written while `docs/03-design/UI-09/screen-spec.md` is edited by another change. It adds no screen, no region and no colour. It **extends** these UI-09 numbers: D2 and section 3.4 (the shelf is focus-anchored: the drag ends on an anchored tile), section 5.3 (Pointer: adds the drag next to click, wheel and swipe, R49), section 5.5 (Motion: adds rows, no new duration), V16 and V28 and V29 (enlargement, hover, pressed: refined while a drag is on), V52 (no ring after a mouse action). V14, V15, V17 to V21 are unchanged and must hold again after every drag. New checks are numbered `VD1` to `VD43` so they never collide with V1 to V106.

Units: `u` = `--u` (UI-09 3.1 as changed by UI-39; 1.00 / 0.70 / 0.70 / 0.50 at 1920x1080, 1280x800, 1000x640, 640x400). "px" is a CSS pixel. One tile pitch = 212u (tile 184 + gap 28), half a pitch = 106u. (UI-39, 2026-12-11: was 244u / 122u and u 0.85; the prose below keeps the original reasoning, only numbers are updated.) `sx` = 5vw (safe margin).

## 1. Purpose
A person using a mouse can grab the Home shelf and pull it sideways; the strip follows the pointer, and on release one tile becomes the current one at the left anchor (CD-008 Q1 A, Q2 A, Q3 A). Keys, pad, wheel and click stay as they are. Nothing new is drawn: the only visible change is the cursor and the movement itself.

## 2. States
One mockup file with four frames (`mockup/drag-frames-1280.png`, made from `mockup-drag.html` by `node scripts/ui-shots.mjs --item UI-32 --out <dir> --size 1280x1190 mockup:docs/03-design/UI-32/mockup-drag.html#data`, the PNG renamed; the shots script has no "drag" state name, so the `#data` state name is only a carrier). The mockup is a static picture of the shelf strip and caption at 1280 wide, u 0.85; it has no hero, no top bar and no pointer cursor graphic other than a ring and a label.

**Redraw pending (DOCREF-IMAGES-1, 2026-12-23):** the picture predates UI-39: pitch 244 at `u` 0.85, and in F2 the enlarged tile travels with the track. Since UI-39 (`docs/03-design/UI-39/screen-spec.md` 2.3) every tile is 1.00 during a drag and passes through the fixed selection frame; the numbers and rules of UI-39 and section 7 win over the picture. The render also falls back to a serif font for the tile numbers and captions, and the caption lines touch the dashed frame dividers (F3 caption under the ring).

| State (frame) | When | What differs from rest |
|---|---|---|
| F1 rest | no button down | cursor `grab` over the strip; everything as UI-09 |
| F2 dragging | button down, 6 px passed, pointer left of the press by 100 px | track moved 100 px left; the start tile is still the only enlarged tile and travels with the track; caption, hero, Play unchanged; no ring; no hover on any tile; cursor `grabbing` |
| F3 settled | released at 130 px left | track slid to tile 6 at the anchor (220 ms); tile 6 enlarged, tile 5 normal; caption and hero are game 6 (one cross-fade); cursor `grab` |
| F4 end | first tile, dragged 150 px right | track stretched about 50 px (resistance, max 106u = 74 px at 0.70); the empty strip shows the hero; on release it returns in 220 ms |

Light and dark: Home has one dark presentation over the hero artwork; the drag adds no colour, so no check depends on a theme. The checks hold with every brand/hero background of UI-09 4.1.

## 3. Layout (the drag area, Q-03)

**Decision Q-03: the drag area is exactly the existing shelf viewport (`[data-shelf]`, 256u high, from `sx` to `width - sx`), nothing else.** It includes the empty 20u above and below the 216u tiles, the 28u gaps and the 48u faded end at the right.

Reasons: (1) it is what the user sees as "the shelf" (the clip edge is where tiles are cut); (2) the strip between the shelf and the caption is 16u, too thin to be a target, and the caption, title and the open band below are where the hero must stay visible and clickable (no interactive element may sit under an invisible drag area); (3) the safe margin (left of `sx`, right of `width - sx`) holds no control (UI-09 safe margins), so it does not drag either; (4) the top bar sits 24u above, tabs and search must not be hit by a stray press. The band stays the same element; no hit box grows (the hover-box rule of UI-09: a hit box is never bigger than what it shows).

```
 top bar (not a drag area)
 24u gap  (not a drag area)
 sx |==== shelf viewport 256u: drag area ====(48u fade)| width - sx
 16u gap (not a drag area)
 caption, open band, Play ...  (not a drag area)
```

## 4. Decisions and numbers (the Engineer implements to these)

### 4.1 Q-05: the 6 px threshold
**6 CSS px, not u.** The distance is a property of the hand and the pointer device, not of the screen scale: 6u would be 3 px at 640x400 (a shaky hand starts a drag) and 12 px at 2x. Measured on the horizontal axis only: `|dx| >= 6` starts a drag (inclusive); a vertical move never starts one. Once crossed, the drag stays a drag even if the pointer comes back to `dx = 0` (the release is then not a click). From the crossing on, the track offset is `dx` counted from the press point (not from the crossing point), so there is no 6 px jump. A right or middle button, a second pointer, and a press on a non-primary pointer do nothing.

| Window | u | 6 px in u | pitch px | half pitch px |
|---|---|---|---|---|
| 1920x1080 | 1.00 | 6.0 | 212.0 | 106.0 |
| 1280x800 | 0.70 | 8.57 | 148.4 | 74.2 |
| 1000x640 | 0.70 | 8.57 | 148.4 | 74.2 |
| 640x400 | 0.50 | 12.0 | 106.0 | 53.0 |

### 4.2 Q-06: the enlarged tile, the title and the Continue chip while dragging
**UI-39 (2026-12-11) supersedes the first paragraph and the first bullet below: during a drag no tile is enlarged (the start tile shrinks to 1.00), the caption title and info line follow the tile nearest the fixed selection frame, and the lit tile is at 100 % with the others at 78 %. Hero, Play label and panel still stay on the start game until release. The ring bullet is superseded by the always-shown frame (UI-39 2.1). See docs/03-design/UI-39/screen-spec.md 2.3, VF13 and VF14.**

**Decision: nothing changes in what is current while the pointer is down.** The start tile keeps its x1.12 and its place in the track: it moves left or right with the strip like every other tile and is clipped by the viewport edge like any tile (hard edge at `sx`, 48u fade at the right). The enlargement never "walks" to the tile nearest the anchor during the drag. Reasons: one enlarged tile at all times (R13, V16); the current tile is what the hero and caption show, and they must change once, on release (DRG15, R26: no flicker, no queue of pictures while the pointer moves); a live-following enlargement would change the caption 20 times in a second drag.

- Caption (title, system, last played), hero, Play/Resume label, progress panel: those of the start game for the whole drag. The caption does not move with the track (it is anchored under the left edge, D2); it then no longer sits under its tile; that is accepted and honest, no dimming, no extra label (no clutter).
- The Continue / New / Unavailable chip belongs to its tile: it moves and is clipped with the tile (offset 12u from the tile corner, unchanged). It never jumps to another tile.
- The ring: none, because a mouse action sets `data-input="mouse"` (V52). No other focus ring appears.
- Hover (V28, x1.04 and the 2 px outline) and pressed (V29, x0.97, brightness 0.85) are suspended while a drag is on: tiles under the moving pointer show neither. When the drag starts, the pressed look of the tile under the press ends (it returns to its resting scale with the existing tile transition, no new motion). Reason: the strip moves under a still-down pointer, so hover would flicker across 5 tiles per second.
- **Release:** the current tile becomes the snapped tile `k` in the same frame the transition is switched back on. Three motions start together, all existing: the track slides from where it is to `20 - k x 212` (u), **220 ms** `cubic-bezier(.2,.8,.2,1)` (UI-09 5.5 shelf slide); the old current tile goes x1.12 to x1.0 and the new one x1.0 to x1.12, **200 ms** same easing (UI-09 tile scale); the hero cross-fades **200 ms** linear (UI-09 hero). The longest is 220 ms, inside 150 to 250. The slide is never longer than half a pitch (106u) because the snap is to the nearest tile, so the duration is fixed, not scaled by distance. If `k` equals the start tile: slide back only, no scale change, no hero change.
- A press that lands while a key or wheel slide (220 ms) is still running starts from the rendered position (no visible jump above 1 px). If the TA finds this costly, the fallback is that the jump is at most the unfinished slide; raise it to the PM, do not hide it.

### 4.3 Q-07: the tie rule
**Agreed with DRG7: a tie resolves toward the start tile (the smaller move).** Rule in numbers: with `d = |dx| / (212u)` and `m = ceil(d - 0.5)`, the target is `start - sign(dx) x m`, then clamped to `0 .. n-1`. At u = 1: `|dx|` 106 gives 0 tiles, 107 gives 1, 318 gives 1, 319 gives 2. Reason: a fast, accidental flick that stops exactly at half does not change the game and the hero; and a tie is nearly unreachable with a real mouse at u not 1. Table (u = 1, start 10, 100 tiles): dx 0 gives 10; -105 gives 10; -106 gives 10; -107 gives 11; -318 gives 11; -319 gives 12; +250 gives 9; -1000 gives 15; +2000 gives 1.

### 4.4 Q-08: beyond the first and the last tile
**Decision: rubber-band resistance, not a hard stop.** Let `o` = how far (px, along the drag) the pointer goes past the position where the first (or last) tile sits at the anchor. The strip shows `s(o) = M x o / (o + M)` with `M = 106u` (px = 106 x u; UI-39 rev 6 sets half a pitch, was 122u at the old pitch). It starts at slope 1 (no kink at the end), `s(M) = M/2`, and `s` never reaches `M`. On release the end tile is the target and the strip returns in 220 ms (the same ease). A hard stop gives no sign that the end was reached or that the drag is working; resistance tells the hand "this is the end" (the same cue as DRG10) and costs one formula. Values at u = 1: `o` 0 gives 0; 10 gives 9.1; 53 gives 35.3; 106 gives 53; 212 gives 70.7; 424 gives 84.8; 1060 gives 96.4. At the first tile the empty space shows the hero (no new element is drawn there); at the last tile the space after it is empty likewise. With 0 or 1 tile there is nothing to drag (4.6).

### 4.5 Q-09: wheel, keys and pad during a drag
**Decision (DRG17 agreed): while the button is down after the threshold, wheel, trackpad scroll, arrow keys, Home/End, the pad's directions and the tab keys that move the shelf are ignored: not applied, not queued.** The release target depends on `dx` only, and the wheel accumulator is left at zero when the drag ends (so no step appears after the release). Esc cancels (DRG23) and the key or pad button that opens a menu, search or modal cancels (DRG27). Reason: two inputs moving one track at once makes the target unpredictable; "never block or queue input" (UI-09 5.5) is respected because the ignored inputs are dropped, not held.

### 4.6 Q-10: the cursor
**Decision: with 2 or more tiles, the cursor is `grab` over the whole drag area, including over tiles, chips and blocked tiles; it is `grabbing` for the whole drag (until release or cancel), on every element and also outside the shelf and the window.** Today `button { cursor: pointer }` (ui/src/app.css) makes every tile show a hand; the shelf must override it for its tiles. Reasons: one cursor over one surface is stable; a pointer on tiles and a grab in the 28u gaps would flicker every 212u while the hand moves; the tile already signals "clickable" with the x1.04 hover and outline (V28), so the pointer cursor adds nothing there. Cost: a person who expects a hand over a tile sees an open hand; it is the same family of cursor and the click still works. With 0 or 1 tile: no `grab` anywhere; the tile keeps `pointer`, the band is the default arrow. Other places (tabs, buttons, menu) keep their cursors.

### 4.7 Affordance (does the user need a hint)
**Recommendation: the cursor only.** No arrow, no "drag" text, no tooltip, no first-run tip, no edge grip, no scrollbar. The strip already tells the story: the right end shows tiles cut by a 48u fade (more to the right) and the end resistance gives feedback. A hint would add a string, an element and a state for a gesture that a mouse user tries anyway; keyboard, pad and wheel stay the primary ways and are fully equivalent (nothing is available only by dragging). This is shown to the PM as an options table (section 9) because "what the user sees by default" is the user's; the recommendation is A.

### 4.8 Reduced motion
`prefers-reduced-motion` (the app has no JS check; the CSS rule that removes the Home transitions applies): the **following of the pointer is the same** (it is direct manipulation, not an animation); the snap, the rubber-band return, the scale change and the hero cross-fade are instant (the next frame). No other change. Nothing about drag adds an animation that is not already in UI-09 5.5.

### 4.9 Touch and pen (not verified)
Same numbers (6 px, snap, resistance). The strip needs `touch-action` that lets the page deliver the horizontal move to the script (the shelf has no vertical scroll, so `touch-action: none` on the band is the Designer's expectation; the Engineer confirms). Not verified: no touch device, no pen.

## 5. Keyboard, focus, pointer
- Focus order, tab order, focus ring: unchanged. After a drag with the mouse no ring shows (V52); the next key or pad press shows it on the new current tile (DRG14), then Left/Right continue from it.
- Click without crossing 6 px: as UI-09 5.3 (non-current: becomes current; current: plays; gap: nothing). A drag never plays or selects; the click that follows the release is swallowed, also when the release is over a different tile.
- B/Esc: Esc during a drag cancels it and is used up; with no drag as before (goes up one level).
- Right-click on a tile: menu as before; it does not start a drag.

## 6. Empty, error and long-content cases
- 0 or 1 tile: no drag, no `grab` (VD29, VD37).
- 1000+ games: the window of 60 tiles (R14) is the TA's matter (DRG20); the look requirement is: no blank gap, no tile appearing late inside the band, no tile changing size.
- Narrow 1000x640, 640x400: the same rules with the numbers of the table in 4.1.
- Hero not yet loaded, or a brand background: no difference.

## 7. How it is checked: measurable criteria (VD)
Method: a mouse (or synthetic pointer events with the same sequence), the real page at the four windows of UI-09 section 2 and the mock backend with 3, 100 and 1000 games; positions are `getBoundingClientRect` of `[data-tile]`, the track and the shelf; `dx` is the pointer move in px; "rest" is the position before the press. Tolerance +/- 1 px unless written; time tolerances in 4.2 are for the declared durations.

### 7.1 Drag area (Q-03)
- **VD1** `[data-shelf]` box: left = `sx` +/- 1, right = width - `sx` +/- 1, top = top bar bottom + 24u +/- 1, height = 256u +/- 1 (unchanged from rest). A press at any point inside it, 4u from each of its four corners, followed by a 40 px horizontal move, moves the track by 40 px +/- 1.
- **VD2** The same press and move starting at: 4u above the shelf top, 4u below the shelf bottom, 4u left of `sx`, 4u right of `width - sx`, in the caption, on a tab, on Play, in the open band: the track moves by at most 0.5 px; nothing is selected by the drag; those elements behave as before (a click on a tab still switches the tab).
- **VD3** A press in the 20u strip under the tiles, in a 28u gap between tiles, and on the faded last 48u: each moves the track as in VD1.

### 7.2 Threshold (Q-05)
- **VD4** At each of the four windows: press, move 5 px (either direction): track offset 0 +/- 0.5, the release is a click (R49 behaviour). Move 6 px: a drag; track offset = 6 px +/- 1 in the direction of the move (no jump).
- **VD5** The threshold is identical (6 px, not 6u) at u = 0.5, 0.85, 1.0 and 2.0 (the Tester checks 5 px and 6 px at u = 0.5 and u = 1.0, and 2.0 if available).
- **VD6** Press, move dx 3 and dy 60: no drag (offset 0 +/- 0.5). Press, move dx 10 and dy 60: offset = 10 px +/- 1 horizontally, the track's vertical position unchanged +/- 0.5.
- **VD7** Press, move 40 px, move back to dx = 0, release: no click reaches a tile (no play, no pick), the hero does not change, the track is at its rest position +/- 1.

### 7.3 Following (DRG2, DRG4, DRG5)
- **VD8** For dx = -10, -100, -500 (u = 1; scaled to a window, see VD16): every tile's left edge = its rest left + dx +/- 1; the track's computed `transition-duration` is `0s` (or `transition-property: none`) while the button is down.
- **VD9** While dragging, only `transform` of the track changes: the sizes of the track, the shelf and every tile do not change (+/- 0.5); no tile has `left`, `width` or `margin` written during the drag; the DOM holds at most 60 tiles (R14).
- **VD10** After a drag across covers and titles: `getSelection().toString()` is empty; no image drag starts (no `dragstart` default, the covers have `draggable=false`); `document.scrollingElement.scrollTop` and `scrollLeft` unchanged.
- **VD41** A press during a running key slide (within 100 ms of a Right key): the track's position at the moment of the threshold crossing differs from its position one frame earlier by at most the 6 px of the move + 1 px (no jump to the slide's end). If the TA documents a simpler rule (a jump of at most one pitch), the Tester records it as a known difference, not a failure.

### 7.4 The current tile, caption and chip during the drag (Q-06)
- **VD11** During a drag exactly one tile has transform scale 1.12 +/- 0.005 (box 241.9u +/- 1) and it is the start tile (`data-tile` = start index); its left edge = rest left + dx +/- 1 while it is inside the shelf; every other tile has scale 1.00 +/- 0.005.
- **VD12** During a drag, with the pointer over a non-current tile: no tile has scale 1.04 or 0.97, no tile has a 2 px light outline (V28, V29 suspended); `document.activeElement`, `data-current` and the current index are unchanged; no ring is visible (V52).
- **VD13** At the press (before 6 px) the pressed tile has scale 0.97 x the scale it had under the pointer: a non-current tile 0.97 x 1.04 (hover) = 1.009 +/- 0.01, the current tile 0.97 x 1.12 = 1.086 +/- 0.01 (this is how V29 is built: the pointer is always over a tile when it is pressed, so "resting scale" in V29 means the scale in force, hover included; brightness 0.85 +/- 0.03). Within 200 ms after the threshold is crossed its scale is back to 1.00 +/- 0.005 (non-current) or 1.12 +/- 0.005 (current), because hover and pressed are suspended during a drag.
- **VD14** During the drag: the caption title text equals the start game's, the caption box is unchanged +/- 0.5 and does not move with the track; the hero image source, the Play label and the progress panel are unchanged; the pick callback is called 0 times; the cross-fade count is 0.
- **VD15** The Continue chip: stays a child of its tile, offset 12u from the tile's top-left corner +/- 1, moves with the tile and is clipped by the same edge; it exists on no other tile.

### 7.5 Release (Q-06, Q-07; DRG6-DRG11, DRG14, DRG15)
- **VD16** The target tile for `dx` uses `212u` as the pitch (`m = ceil(|dx| / (212u) - 0.5)`, 4.3). At u = 1 the table of 4.3. At u = 0.70 (pitch 148.4 px, half 74.2 px): start 10: dx -74 gives 10, -75 gives 11, -222 gives 11 (1.5 pitches = 222.6), -223 gives 12, +250 gives 8. At u = 0.5 (pitch 106, half 53): dx -52 gives start, -54 gives start + 1. The tie itself is checked only where u makes it an integer pixel (u = 1: 106 gives start; u = 0.5: 53 gives start).
- **VD17** 260 ms after the release: the new current tile's left edge = `sx` + 20u +/- 1 (V17), exactly one tile has scale 1.12 +/- 0.005 and it is the target, the previous current tile has scale 1.00 +/- 0.005, `data-current` is on the target, the caption and hero are the target game's.
- **VD18** Motion at the release: the track `transition-duration` is 0.22 s +/- 0.01 with `cubic-bezier(.2,.8,.2,1)`; the tile scale 200 ms +/- 10; the hero cross-fade 200 ms +/- 10 (all values of UI-09 5.5, not new); the three animations start within one frame (17 ms +/- 5) of each other.
- **VD19** Release on the start tile (target = start): the hero source and the caption are unchanged, no cross-fade runs, the pick callback is called 0 times, the track is back at rest +/- 1 within 260 ms, no scale change on any tile.
- **VD20** The slide at release moves the track by at most 106u + 1 (the snapped offset minus the offset at release; measure the offset on the last pointer move and at the end).
- **VD21** One drag causes exactly one pick call and exactly one hero cross-fade (or none for VD19). After it, `data-input="mouse"`, no ring; one Right key press then makes the following tile current and shows the ring on it (DRG14); the wheel steps resume (60 px = one tile).
- **VD22** Reduced motion on: during the drag VD8 holds; after the release the track is at `20 - k x 212` (u) +/- 1 within 34 ms (two frames), no animation is running (`document.getAnimations()` for the shelf and tiles is empty), the hero is swapped in the next frame; the numbers of VD16 are the same.

### 7.6 Click versus drag (DRG12, DRG13)
- **VD23** Press and release without crossing 6 px: on a non-current tile it becomes current (shelf slides 220 ms); on the current tile it plays; in a gap nothing happens; same as before UI-32.
- **VD24** Press on tile A, drag 40 px or more, release over tile B (or over A): play is called 0 times, the click handlers of A and B are called 0 times; the target tile is the one of VD16.
- **VD25** After any drag a new press and release without movement 100 ms later behaves as VD23 (the swallowed click leaves no stale state), also after a release outside the shelf and outside the window, where no click arrives.

### 7.7 The ends (Q-08)
- **VD26** With the first tile current and a pointer move right of `o` px (u = 1): shown track offset beyond the rest = `106 x o / (o + 106)` +/- 1: o 10 gives 9.1, 53 gives 35.3, 106 gives 53.0, 212 gives 70.7, 424 gives 84.8, 1060 gives 96.4. At u != 1 multiply `o`, `M` and the result by u. The same for the last tile dragged left.
- **VD27** The shown overshoot never exceeds 106u (at o = 5000 px it is below 106u and 106u - result < 3 px at u = 1).
- **VD28** After release at an end the target is index 0 or `n - 1`, the track is at the anchor position (V17) +/- 1 within 260 ms, no wrap, no error in the console.
- **VD29** With 0 or 1 tile: press and move 100 px: the track and the tile do not move (+/- 0.5), the pick callback is called 0 times, no error.

### 7.8 Other inputs during a drag (Q-09, DRG17, DRG23, DRG24, DRG26, DRG27)
- **VD30** During a drag (button down, 50 px moved): a wheel of 300 px, ArrowRight, End, a pad right press: the current index, `data-current`, the shown offset (+/- 1 beyond the pointer's) and the hero are unchanged. After the release the target equals VD16 for the pointer's dx only, and a following wheel of 59 px gives no step, 60 px gives one (the accumulator was reset).
- **VD31** Esc during a drag: within 260 ms the start tile is current and at the anchor, the pick callback is called 0 times, the Library did not open, the later release does nothing (no pick, no click). A second Esc goes up one level as before.
- **VD32** A key that opens search or the menu during a drag cancels it as VD31; with the menu or a modal already open, a press and move on the shelf does not move the track.
- **VD33** Window blur (the app loses focus) with the button down, the tab changed with the pad, or the list changing under the drag: the drag ends as a cancel (start tile current), the cursor is not `grabbing`, `[data-dragging]` (or the engineer's equivalent state) is gone, and the next press starts a normal drag (VD4).
- **VD34** Pointer leaves the shelf and the window during a drag and the button is released outside: the shelf settled on the target of VD16 and the state is clean (VD33). Not verified in the three webviews (WKWebView, WebView2, WebKitGTK).

### 7.9 Cursor (Q-10)
- **VD35** With >= 2 tiles and no button down, computed `cursor` is `grab` on: `[data-shelf]`, every tile, the chip of a tile, a blocked tile, the gap between tiles, the strip under the tiles. It is `grab` (not `pointer`) on tiles. Before the threshold is crossed (button down, < 6 px) it stays `grab`.
- **VD36** During a drag (past 6 px) the computed `cursor` of the element under the pointer is `grabbing` when the pointer is over the shelf, 200 px below it, over the tabs or the top bar, and (where the webview reports it) outside the window; it returns to the normal cursor of that place (`grab` on the shelf, `pointer` on a tab) in the frame after release or cancel.
- **VD37** With 0 or 1 tile no element has `cursor: grab`; the single tile keeps `pointer`; the band shows the default arrow.
- **VD38** Cursors outside the shelf (tabs, search, settings, Play, menu rows) are unchanged from before UI-32 (computed values equal).

### 7.10 Affordance and rest state
- **VD39** No hint: `[data-shelf]` has no new child other than `.track`; no element, icon, text node, `title` or `aria-label` is added to the shelf or to Home for the drag; the copy table of UI-09 section 10 is unchanged (the drag adds 0 strings).
- **VD40** Pixel diff of the Home screenshot at rest, before vs after UI-32, at the four windows, with the same data: 0 changed pixels (tolerance 0; the cursor is not in a screenshot).
- **VD42** After every drag test above, V14, V15, V17, V19, V20 and V21 of UI-09 hold again (measured 300 ms after the last release).
- **VD43** The hit box of every tile, and V28's hover outline, are unchanged at rest (equal to before UI-32 +/- 0.5).

### 7.11 Touch and pen (not verified)
Where a device is available: a finger or pen drag gives the same VD4, VD8, VD16 and VD26 values; a second finger is ignored. Not verified: no device.

### 7.12 Look checks (a person, at 1280x800 and 1920x1080)
- **L1** Compare with `mockup/drag-frames-1280.png` F2: the enlarged tile stays enlarged and moves; the caption stays at the left. Superseded in part by UI-39 2.3 (2026-12-23 note, DOCREF-DSPEC-1): during a drag no tile is enlarged and the caption follows the tile nearest the fixed selection frame; check those against UI-39 VF14, not against the frame.
- **L2** F3: after the release one slide, one scale change, one picture change; nothing flickers.
- **L3** F4: the stretch is small and soft, not a big gap, and it returns.
- **L4** The shelf feels continuous: no tile is missing at the right edge while dragging 20 tiles from tile 1 of a 1000-game library.

## 8. Known differences (mockup vs real page)
Filled after the Engineer's work and the screenshots. The mockup is a hand-made static picture at u 0.85 and pitch 244 (before UI-39, now stale: not redrawn; UI-39 and UI-40 mockups show the current scale) (not the real page); a pointer is drawn as a ring with a label, not the system cursor, and the F3 label partly overlaps the cursor note (a mockup shortcut). Nothing was run on a real window. No before/after real screenshots exist yet (the shelf has no drag), so the screenshot review is open: the Tester compares the real page with F1 to F4 and the VD list.

## 9. Decisions for the PM / the user
Designer decisions (taken above, reversible, no scope change): Q-03 band only, Q-05 6 CSS px, Q-06 nothing changes during the drag, Q-07 tie toward the start tile, Q-08 rubber-band, Q-09 other inputs ignored, Q-10 `grab` over tiles. Two of them change what the user sees by default, so the PM may route them to the user:

| ID | Question | Options | Recommendation |
|---|---|---|---|
| A1 | A hint that the shelf can be dragged | A: cursor only; B: A plus a one-time tip; C: a permanent grip or arrows | **A**: no clutter, no new string, keyboard/pad/wheel are equivalent |
| A2 | Cursor over tiles | A: `grab` everywhere in the shelf; B: `pointer` on tiles, `grab` in gaps | **A**: B flickers every 212u |
| A3 | Behaviour at the ends | A: rubber-band (max 106u); B: hard stop | **A**: feedback at the end |

## 10. UI-09 cross-reference for the PM to add at merge
Add one line to `docs/03-design/UI-09/screen-spec.md`, at the end of section 5.3 (Pointer): "Dragging the shelf with the mouse (UI-32) extends R49, D2 and 5.3: see `docs/03-design/UI-32/screen-spec-drag.md` (checks VD1 to VD43; it refines V16, V28, V29 and V52 while a drag is on)."

## 11. Not verified
No real window was used and no drag was run; the numbers are computed from the code and the spec (Shelf.svelte track offset `20 - cur x 244` (old; now 212), pitch 244u (old; now 212u), buffer 15 / max 60, transition .22 s). The cursor override, the WKWebView, WebView2 and WebKitGTK pointer behaviour (capture, release outside the window), touch and pen, trackpad horizontal scroll feel, and 1000-game drag performance are not verified. The rubber-band constant (M = 122u) and the tie rule are untried on a real shelf; the PM or user may ask to tune them after seeing it.
