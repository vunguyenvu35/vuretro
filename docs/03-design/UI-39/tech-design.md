---
id: TD-UI-39
status: draft (written against screen-spec rev 4; the Designer may still change it; CD-016 answers are being recorded by the PM)
date: 2026-12-11
author-role: ta
sources: docs/03-design/UI-39/screen-spec.md (rev 4, read), docs/06-governance/decisions/CD-016.md, docs/03-design/UI-09/tech-design.md, docs/03-design/UI-32/technical-design.md, ui/src/lib/homeLayout.js, homeDrag.js, homeInfo.js, ui/src/components/Home.svelte, home/Shelf.svelte, home/Tile.svelte, home/InfoBlock.svelte, ui/src/lib/homeLayout.test.js, homeDrag.test.js, home/Shelf.render.test.js
links: UI-39 (docs/04-wbs/backlog.md), docs/03-design/UI-09/tech-design.md, docs/03-design/UI-32/technical-design.md
---
Role: ta

# UI-39 technical design: smaller global scale, fixed selection frame, dimmed neighbours

Not run: the app was not launched; all numbers below are arithmetic on the spec and the code that was read. UI only (ui/), no Rust, no stored format, no IPC, no dependency.

## 0. Summary of decisions

| # | Decision |
|---|---|
| T1 | `homeScale` floor 0.85 -> 0.70 (same 1000x640 gate, 0.5 below). `TILE` 216 -> 184, `PITCH` 244 -> 212. The six places that repeat 216/244/256/352 read the constants from one place (CSS custom properties set once on the Home root from `homeLayout.js`). |
| T2 | The selection frame is ONE static element in `Shelf.svelte`, outside the moving `.track`, at the slot. It replaces the per-tile `:focus-visible`/pad ring. No JS runs per frame for it. |
| T3 | Caption during a drag: no new state. `view` (already `bind:`-ed from Shelf to Home; the tile nearest the slot, `null` at rest) gives the index; Home derives the title/info line from `list[view ?? cur]`. One derived value, not per pointermove. |
| T4 | Dimming = a black overlay (`::after`, 22 % alpha, `pointer-events: none`) on each non-lit tile, its opacity toggled. Not `filter`, not tile `opacity`. |
| T5 | No ADR. Two documents get a pointer note after acceptance (see 6). |

## 1. The global scale

### 1.1 Where the scale is applied (single point)
`Home.svelte`: `u = homeScale(innerWidth, innerHeight)` (initial and `onresize`), written as `--u: {u}px` on the Home root `<section>`; every size in Home is `calc(N * var(--u))`. Nothing else applies it (no zoom, no DPR). `Shelf.svelte` also uses `u` in JS once: `dragPress(..., pitch: PITCH * u)`; the Shelf's `$effect` cancels a drag when `u` changes. So changing the number inside `homeScale` and the two constants is the whole global change; no second scale to touch.

### 1.2 What depends on the constants (checked by grep of `ui/src`)
| Constant | Where it is repeated today | Action |
|---|---|---|
| floor 0.85 | `homeScale` only in code. Tests: `homeLayout.test.js` lines 5-27 (V1 test: 1280x800, 1000x640 = 0.85; `homeScale(1600,1080) === 0.85`). Other `0.85` hits in `homeLayout.test.js` (lines 72-107) and `homeDrag.test.js` are `u` passed in as an argument of pure functions: they stay valid; leave them (renaming them is optional). | change floor, rewrite the V1 tests (1.3) |
| 216 (tile) | `Tile.svelte` (css width/height; `art` width `216 * side`), `Home.svelte` skeleton `i`, `homeLayout.TILE` (test line 33) | read from `--tile` |
| 244 (pitch) | `Tile.svelte` (`left`), `Shelf.svelte` (track transform, `PITCH`), `Home.svelte` skeleton, `homeLayout.PITCH` (test line 34), `homeDrag.js` comment | read from `--pitch`; JS uses `PITCH` |
| 256 (band) | `Shelf.svelte` `.shelf` height, `Home.svelte` `.skeleton` height | `--band` = 20 + TILE + 20 = 224 |
| 352 (caption top) | `InfoBlock.svelte` `.caption`, `Home.svelte` `.bars` | `--cap` = 80 + band + 16 = 320 |
| 20 (left pad) | `Shelf.svelte` track transform, `Tile` top | keep 20 (it keeps the ring inside the clipped shelf: 20 - 11 - 7 = 2u) |
| 80 (shelf top) | `Shelf`, `Home.skeleton` | keep |
| Play, panel, top bar, hints | `Actions.svelte` is bottom-anchored (`bottom: sy + 56u`), panel bottom-anchored, bar top-anchored | no change; the gap between caption and Play grows by 32u (looser, wanted) |

How: export `TILE`, `PITCH`, add `BAND = 20 + TILE + 20` and `CAPTION_TOP = 80 + BAND + 16` in `homeLayout.js`; `Home.svelte` adds to the root style `--tile: {TILE}; --pitch: {PITCH}; --band: {BAND}; --cap: {CAPTION_TOP}` (unitless design px, set once, not per frame); components use `calc(var(--tile) * var(--u))`. Reason: today one change is seven edits and a missed one breaks the slot arithmetic silently (the position of a tile is `index * pitch`, nothing is measured, so a pitch that differs between Tile and Track misplaces the strip). With one source, the only way to be inconsistent is a wrong constant, which a pure test catches. The Engineer may instead keep literal numbers and edit all places if they prefer; then the test in 1.3 (source read) must assert no stray `244`/`216`/`352`/`256` remains in the five files.

### 1.3 Changing the formula without breaking 640x400 to 2560x1440
`homeScale`: `floor = width >= 1000 && height >= 640 ? 0.70 : 0.5`; the rest unchanged (min of the two ratios, cap 2, non-finite gives the floor). Properties that stay: monotonic non-decreasing in each dimension inside each regime, never 0 or NaN, 1920x1080 exact 1.0, capped at 2. The existing jump at the 1000x640 gate (0.5-0.52 to 0.70) is unchanged in kind (was to 0.85); it is smaller now. Not a regression; mention to the Designer only if they care.

Vertical fit (new invariant to test, it replaces nothing): caption bottom `0.05H + 404u` must stay above Play top `0.95H - 128u`, i.e. `532u <= 0.9H`. At 1000x640 u 0.70: 372 <= 576; at 640x400 u 0.5: 266 <= 360; it was 564u before, so the budget only loosens.
Horizontal: tiles on screen = `0.9W / (PITCH * u)`; at 5120x1440 (u 1.333) that is 16.3, more than the mounted buffer of 16 each side from the focus on the right side. Today that case is 14.1. Ultra-wide is rare, but the mount window is `buffer: 16`: either raise the buffer to 20 (cost: 8 more mounted tiles, 4 more per side; negligible) or accept an empty right edge at 5120 px. Recommendation: raise to 20 and add the test below. (`max: 60` stays above 41.)

Test strategy (pure, in `homeLayout.test.js`, no DOM): 
1. `homeScale` table of VF17: 1280x800 0.700, 1440x900 0.750, 1512x982 0.7875, 1920x1080 1.000, 2560x1440 1.3333, 1000x640 0.700, 640x400 0.5 (tolerance 0.005); keep the existing wide/narrow/2x cap/non-finite/999x640/1280x639 cases with the new expected values (`homeScale(1600,1080)` is now 0.833 from the fit, so the old "floor wins" case moves to e.g. 1280x720 = 0.70 vs fit 0.667).
2. Add one pure function `homeGeometry(width, height)` returning `{ u, tile, band, block, bodyPx }` in px (tile = TILE*u, block = 404u...) so VF7/VF17 numbers are testable without a browser: tile 129/138/145/184/245 (+/-1), block share 35.4/33.7/32.4/37.4/37.4 % (+/-1 point), body 16.8/18.0/18.9/24/32 (+/-0.3), smallest text 20u >= 14 px at the three desktop windows.
3. Invariant sweep over a grid (640..7680 x 400..4320): tile <= 25 % H and <= 15 % W for windows >= 1000x640, `532u <= 0.9H`, `0.9W / (PITCH*u) < buffer + 1 + 4` (mount window covers the visible tiles).
4. `TILE === 184`, `PITCH === 212`, `PITCH - TILE === 28` (gap), `BAND === 224`, `CAPTION_TOP === 320` (replaces lines 32-34 of the current test).
5. `Shelf.render.test.js`: update the expected resting transform (`20 - cur * 244` becomes `20 - cur * 212`) and add: exactly one `data-frame` element, and it is not inside `.track`.
What needs a real machine: the measured boxes of VF5-VF7 (Tester, ui-shots scenario, three windows), a Retina and a non-Retina check, and the `home:drag` scenario (UI-32) re-run, because its coordinates assume 244.

## 2. The fixed selection frame

### 2.1 Rendering
One `<div class="frame" data-frame aria-hidden="true">` in `Shelf.svelte`, a sibling after `.track`, inside `.shelf` (so the same clipping and right mask apply), `position: absolute; left: 20u; top: 20u; width/height: TILE u; border-radius: 16u; transform: scale(1.12); pointer-events: none; z-index: 3` (above the current tile, which is z 2), with the existing ring expression `box-shadow: 0 0 0 calc(var(--gap)/1.12) var(--bg), 0 0 0 calc((var(--gap)+var(--ring))/1.12) var(--accent)`. That reuses today's ring maths and numbers (3u dark gap, 4u accent, min 2/3 px) so the box is 206u and the ring identical to V50 (VF1, VF12). The frame never changes: no props, no state, no transition. A scale of 1.12 is shared with the tile: put `--focus-scale: 1.12` on the Home root and use it in both.

Remove from `Tile.svelte`: the `.tile:focus-visible, [data-input=pad] .tile:focus` ring (the frame is the ring now; VF2 "exactly one ring"). Keep `outline: none` on focus so the browser outline does not return. Keep the non-current hover outline.

`cur`/`keepFocus` model: unchanged. The tab stop is still the current tile (`tabindex=0`, `data-current`), focus follows it (`onrefocus`, `focusTile`), the frame is always on the slot where that tile is, so the keyboard focus indicator (WCAG 2.4.7) is the frame: it surrounds the focused element at rest. When focus is on Play or the top bar the frame still marks the selection; it is a selection mark, not a focus mark, and the Play focus ring is its own. Do not make the frame depend on `data-input`, window focus or `:focus-within`.

No per-frame layout work: the frame is outside the transformed track, so it neither moves nor is re-laid-out; the track keeps its single `transform` write per animation frame (existing).

### 2.2 During a drag (what exists, what is new)
Existing and reused: `drag` (Shelf `$state`, set at the threshold, cleared in `finish()`), `off` (one `translateX` per rAF), `view` (`viewIndex(st)` = `targetIndex(st)`: the tile nearest the slot, with the tie rule toward the start; `$bindable` to Home; `null` at rest and after `finish()`), `dragging` (bound to Home, also `data-dragging` on `<html>`). So the index under the slot already exists: **`view`**. It is written only when it changes (`if (v !== view)`), i.e. once per 212u of travel, not per pointermove. No new derived value is needed in Shelf and none in `homeDrag.js`. `view` is only valid while `drag` is true (it is also set from the first dragging frame; `pressed` phase never writes it).

New in Shelf: the start tile must shrink to 1.0 while dragging (VF13). Tile gets one new prop, `grow` (bool), passed as `t.index === cur && !drag`; `Tile.svelte` uses `class:grow` for `--s: 1.12`, while `current` stays for `tabindex`, `data-current`, `z-index`. `drag` flips once per drag, so only one tile re-renders; its existing 200 ms transform transition gives VF13's "within 200 ms". At release `finish()` sets `drag=false` and `onpick` sets `cur` in the same synchronous tick (`go(i)` is synchronous), Svelte batches them: the new current tile grows, no intermediate state where nothing is large.

New in Home (small): 
- `capGame = view != null ? list[view] : game` and the two strings the caption shows: title = `capGame.title`; info line = the line `homeInfo` builds from the game and the system name (it depends on the game and `systemName` only; `slots`/`loaded` feed play time and save states, not `infoLine`). Do not call the whole `homeInfo` with fake slots on every change; extract the one-line part as a pure `captionLine(game, { systemName, now })` in `homeInfo.js` and have `homeInfo` use it, so the two can never differ (test: equality with `homeInfo(...).infoLine` for a table of games).
- `InfoBlock.svelte` gets two optional props, `title` and `line`, defaulting to `game.title` and `info.infoLine`; the panel (play time, saves) keeps reading `info` of the start game. Text only, no transition (VF14: 0 animations on the caption).
- Hero, Play label, panel, `rest` timer, `slotList` all keep reading `game`/`cur`, never `view` (UI-32 4.2 reason: no picture flicker). The existing `pinCovers` effect already uses `view ?? cur`; unchanged.

What must not change (release): `dragRelease` computes the index from the event's x; `onup` calls `finish()` (view null, drag false) then `onpick(result.index)` once; the click swallow window (250 ms) and the Esc/blur/pointercancel path (`cancel()`: no pick, `view = null`, caption returns to the start game, VF16). The title shown at the instant of release equals `list[targetIndex]`, which is the tile that becomes current (VF15): same function, so they cannot disagree. The `$effect` that cancels a drag when `cur`, the list, `u`, the tab or a menu changes stays. Do not move `view` into the drag state machine.

Hover/pressed/chip rules during a drag: already suspended by `:root[data-dragging]`; add `.tile.grow` need not be touched there.

### 2.3 Open point for the Designer (through the PM), found while reading the code
Screen-spec 2.1 says "During a drag all stay as at rest", i.e. the start tile (travelling) keeps 100 % and every other tile 78 %, so when a tile passes through the frame it is dimmed and the start tile, undimmed, may sit elsewhere. That reads wrongly: the frame marks the tile inside it. Cheap alternative that I recommend: lit tile = `view ?? cur` (undimmed), so the tile inside the frame is at 100 % and others at 78 % while dragging; cost: one boolean per tile that changes only when `view` changes (two tiles flip per tile-crossing). Tile gets `lit` (bool) next to `grow`. If the Designer keeps the spec text, `lit = (t.index === cur)`. The Engineer implements `lit` as a prop either way, so only the expression in `Shelf.svelte` differs. Decision needed before step 5.

## 3. Dimming the non-lit tiles (22 % darker)

| Option | Cost on a weak GPU | Verdict |
|---|---|---|
| `filter: brightness(.78)` per tile | each filtered tile becomes its own render surface (offscreen pass); up to 33 mounted tiles, each with a `<canvas>` backdrop and an image, inside a track that moves by `transform`; on Intel UHD, old iGPUs and WebKitGTK software paths, many filter surfaces cost memory and a pass each. A transition on `filter` re-rasterises per frame (VF3 already forbids it) | reject |
| `opacity: .78` on the tile | not the same picture (the hero shows through; contrast of the placeholder text drops), group opacity also forces a surface | reject |
| Overlay: `.tile::after { content:''; position:absolute; inset:0; background:#000; opacity:.22; pointer-events:none; z-index:0 }`, `opacity: 0` on the lit tile and on `:hover` of a non-lit tile | a solid-colour quad over a tile that is already a paint-contained layer; black at 22 % alpha over an sRGB colour is exactly `0.78 * c`, the same result as `brightness(.78)`; no new render surface; toggling `opacity` of an element with no children is composited; at rest it is static | **choose** |

Details: the overlay is below the chip (`.chip` is `z-index: 1`, the overlay 0, so the Continue/New/Unavailable chips keep their 11:1 contrast; the chip is not dimmed). `border-radius`/clipping come from the tile (`overflow: hidden`, `contain: layout paint style`). `transition: opacity .2s` on the overlay only, so the change follows the 200 ms of the scale (V54); under reduced motion the existing mechanism that zeroes the tile's transitions gets the same rule (`transition: none`; the Engineer finds it with the existing reduced-motion CSS, VF10). The overlay is not drawn at all during `:active` pressed (the tile already has `filter: brightness(.85)` for a few hundred ms: leave).
Fallback if a real weak machine still stutters during the slide: (a) drop the overlay transition (instant, zero cost), then (b) render the overlay only for tiles in a +/-10 window around `view ?? cur` (the others are off-screen anyway; this is one `{#if}` in `Tile` driven by a prop and needs the mounted window anyway). Do not go back to `filter`.
Contrast to check (Tester): placeholder title `#e8eaf0` over the dimmed gradient >= 4.5:1 (VF8), ring accent over the dimmed neighbour >= 3:1 (VF4).

## 4. Performance budget, risks, accessibility

### 4.1 Budget
| Item | Budget | How measured |
|---|---|---|
| Per pointermove | 0 allocations beyond today; one rAF-coalesced `off` write (existing); the frame, overlay and caption cost nothing per move | code review: no new `$state` written in `onmove`/`frame` except `view` on change (existing) |
| Caption swap | at most one text update per 212u of drag | the `view` change rate |
| Drag and slide frame time | no frame over 16.7 ms attributable to Home on the dev Mac; no new layout (Layout events) during a drag in a DevTools performance trace; paint limited to the two caption nodes | ui-shots `home:drag` + a trace, Tester/Engineer; the existing `slowFrames.js` can be used if it is already on |
| Layers | +1 (frame) and 0 persistent per tile (overlays are children of existing tile layers) | DevTools Layers (Linux/Windows when available) |
| Mounted DOM | 41 tiles (buffer 20) vs 33; each tile gains 1 pseudo-element | node count |
| Startup | unchanged (no new import, 4 custom properties) | none needed |

### 4.2 Risks
| Risk | Effect | Mitigation |
|---|---|---|
| A constant left at 216/244/352 in one file | misaligned strip, caption not under the tile | single source (1.2) and a source-read test |
| Ring clipped at the shelf's left edge | the frame's outer edge is 2u inside the shelf; at 0.70 u that is 1.4 px | keep left pad 20u; verify at 1000x640 (VF12); the ring min is 3 px so at u 0.70 `max(3px,4u)` = 3 px: check edge is not cut (a 1.4 px margin is enough for an unclipped ring) |
| Frame and current tile not pixel-coincident (rounding of scale 1.12) | a 1 px halo at rest | both use the same scale and box; compare in a screenshot at 1280x800 and a Retina display |
| Caption flashes the start title for a frame at release | wrong text for 16 ms | batch in one tick (2.2); if a real run shows a flash, keep `view` until `cur` changes (clear it in the `onpick` path instead of `finish()`) |
| Tile in the frame dimmed (2.3) | frame marks a dark tile | Designer's answer; `lit` expression |
| High-contrast / forced-colors (Windows WebView2) | `box-shadow` is removed, so the frame disappears | `@media (forced-colors: active) { .frame { box-shadow: none; outline: 3px solid Highlight; outline-offset: 3px } }` |
| `homeScale` text at 16.8 px with 20u labels = 14 px: tight | below 14 px is a spec fail | the geometry test asserts 20u >= 14 px at the three desktop windows |
| UI-32 and UI-09 documents say otherwise (1.12 current, caption under the start tile) | future readers misled | note in 6 |
| `home:drag` ui-shots scenario uses 244-based coordinates | false failure | Engineer updates it with the constants |

### 4.3 Accessibility mechanics
Selection is not colour alone: the frame (shape, 3 px minimum, accent over dark gap), scale 1.12 at rest, dimmed neighbours and the caption. Keyboard and gamepad paths unchanged (arrows and pad step `cur`; the one tab stop is the current tile, `tabindex=0`; the frame follows because it is fixed and the strip moves); during a drag the keys that move the shelf are already dropped (STOLEN list). Add `aria-current="true"` to the current tile (the frame is `aria-hidden`; a screen reader gets the selection from `aria-current` and the label), optional but one attribute; if the Engineer adds it, assert it in the render test. Forced-colors rule in 4.2. Reduced motion: no new animation exists; the overlay transition and the scale transition follow the existing rule.

## 5. Test strategy (summary)
Unit with no DOM: `homeLayout.test.js` (1.3), `homeInfo.test.js` (`captionLine` equals `homeInfo().infoLine`; one-tile `list`; empty system name), `homeDrag.test.js` unchanged (pure; add one case pinning that `viewIndex` equals `targetIndex` for a drag and `start` while pressed, since the caption now depends on it, DRG-level, already implied by line 187). Render (vite SSR, `Shelf.render.test.js`): one frame outside the track, tiles carry `lit`/`grow` classes as expected for `cur`, for a drag state if the existing test already forces `drag` (it reads wiring from source; add source-reads for "no `filter: brightness` on non-active tiles" and "caption is not wired to `cur` only"). Needs a real machine (Tester, three windows, mouse + keyboard + pad): VF1-VF17 measured values, a 300 px drag with the caption changing exactly once per 212u, release landing in the frame, Esc mid-drag, dim cost on the weakest GPU available (the user's work Mac and, if reachable, a Windows/Ubuntu machine; CI cannot show frame time). Not verifiable here: all of it on screen.

## 6. ADR, documents, order of work

ADR: not needed. No stored format, API, IPC, dependency or module boundary changes; the choices (overlay, single frame, constants) are local to `ui/` and reversible. The drag change reverses UI-32 4.2 text, which is a product decision already taken in CD-016 (the PM records it). After acceptance, I will add a short "Superseded by UI-39" note in `docs/03-design/UI-32/technical-design.md` (the caption/`view` paragraph) and `docs/03-design/UI-09/tech-design.md` (V1 floor, 216/244); the SAD does not change.

Order of the Engineer's work (each step small, green on `npm test` for `ui/` and `npm run build`, one commit-sized change; tests first in each):
1. Constants and scale: `homeLayout.js` (floor 0.70, TILE 184, PITCH 212, BAND, CAPTION_TOP, `homeGeometry`), tests of 1.3 (1-4). No component yet (the app is inconsistent only until step 2; do 1 and 2 in one change).
2. Components read the constants: `--tile/--pitch/--band/--cap` on the Home root; `Tile`, `Shelf`, `InfoBlock`, `Home` skeleton/bars; mount buffer 20; update `Shelf.render.test.js`. Result: smaller Home, old ring/old drag.
3. The frame: `.frame` in `Shelf`, remove the tile ring, forced-colors rule, `--focus-scale`; render tests.
4. Dimming: `lit` prop and the overlay, hover rule, reduced motion; contrast values noted for the Tester.
5. Drag: `grow` prop (`!drag`), `lit` per 2.3, `captionLine` in `homeInfo.js`, `InfoBlock` `title`/`line`, Home derived caption from `view`; tests; update the `home:drag` scenario.
6. Hand-off: list what was not run (no app run, no weak-GPU trace, no Retina check), then the Tester.
Do not touch: `homeDrag.js` logic, the cancel `$effect`, the hero, Actions, panel, the Library.
