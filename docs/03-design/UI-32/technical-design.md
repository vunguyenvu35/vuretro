---
id: TD-UI-32
status: draft
date: 2026-12-09
author-role: ta
sources: docs/01-business-analysis/spec/ui-09-home-shelf-drag.md (DRG1-DRG29, section 6), docs/06-governance/decisions/CD-008.md, docs/01-business-analysis/reports/ba/2026-12-09-ba-UI-32.md, ui/src/components/home/Shelf.svelte, ui/src/components/home/Tile.svelte, ui/src/components/Home.svelte, ui/src/lib/homeLayout.js, ui/src/lib/shellNav.js, ui/src/lib/motion.svelte.js, scripts/ui-shots.home.mjs, docs/06-governance/process.md (scoped checks)
links: UI-32 (docs/04-wbs/backlog.md), docs/01-business-analysis/spec/ui-09-home-shelf-drag.md, docs/03-design/UI-09/tech-design.md
---
Role: ta

# UI-32 Drag the Home shelf: technical design

> **Superseded in part by UI-39 (2026-12-11, CD-016 Q1 = D).** The geometry numbers below (pitch 244, rubber band 122u, buffer 15/16) are the values of 2026-12-09 and are kept as history; the built values are pitch 212, rubber band 106u (`RUBBER_LIMIT` 0.5 x pitch, unchanged as a ratio), mount buffer 20 (`SHELF_BUFFER`). The caption rule changed too: during a drag the title and the info line show the game in the fixed frame (`view ?? cur`); the hero, Play and the panel still read the start game and update on release. Details: `docs/03-design/UI-39/tech-design.md`.

Nothing here was run. The code was read; no real Tauri window was started and no webview was tried (see section 12).

## 1. Summary of decisions
| Question | Decision |
|---|---|
| Q1 A (track follows the pointer) too costly? | No. One transform write per frame on an element that is already a compositor layer; the same property the 0.22 s key slide moves. Fallback B (DRG29) is not needed. Numbers in section 7. |
| Q-11 window | Refill live. The DOM window follows the tile nearest to the anchor (`view`), not the start tile. Cost: one tile mounted and one removed per tile crossed. Limiting the drag to 15 tiles is rejected (section 5). |
| Q-01 module | `ui/src/lib/homeDrag.js` + `ui/src/lib/homeDrag.test.js`, pure, no DOM, no Svelte (section 3). |
| Architecture change / ADR | None. Confirmed (section 11). |
| Q-12 cancel | Window-level listeners that exist only while a drag runs, plus two props from Home (section 6). |
| Q-13 capture | `setPointerCapture` after the threshold, plus window-level listeners and a `buttons === 0` check as the net (section 8). Not verified on any of the three webviews. |
| Q-14 | The `section.home` element is `inert` while any overlay is open (Home.svelte `inert={overlay}`), so the shelf receives no pointer event then; no drag can start (section 6). |

## 2. Components and where they live
| Piece | File | Change |
|---|---|---|
| Pure drag logic | `ui/src/lib/homeDrag.js` (new) | State machine, delta to index, rubber band, cancel. Imports nothing. |
| Its tests | `ui/src/lib/homeDrag.test.js` (new) | Added to the `test` script in `package.json`. |
| Pointer handling, transform, cursor, click swallow | `ui/src/components/home/Shelf.svelte` | Reads events, calls the pure module, writes `$state`. |
| Cursor, hover and press hooks | `Shelf.svelte` and `Tile.svelte` style blocks | Look values belong to `docs/03-design/UI-32/screen-spec-drag.md` (Designer); this design only names the hooks (section 9). |
| Glue to Home | `ui/src/components/Home.svelte` | Passes `u`, `locked`; reads `dragging`, `view`; one extra callback. |
| Harness | `scripts/ui-shots.home.mjs`, `ui-shots.lib.mjs`, `ui-shots.test.mjs` | New scenario `home:drag` and its pure judge. |

`homeLayout.js` (`shelfWindow`, `wheelSteps`, `PITCH`) is not changed.

## 3. The pure module: `homeDrag.js`
Units: `x`, `dx`, `pitch`, `threshold` are CSS px. `pitch` is `PITCH * u` px (`PITCH` = 212 since UI-39; it was 244 when this was written) and is passed in (no DOM read, no `getComputedStyle`). Vertical movement never enters: callers pass `clientX` only (DRG4).

```
export const DRAG_THRESHOLD = 6          // CSS px, does not scale with --u (DRG1)
export const RUBBER_LIMIT = 0.5          // pitches, the most the strip may be pulled past an end (DRG10, Designer may change)

export function canDrag(count)           // count >= 2 (DRG10: 0 or 1 tile = nothing to drag)

// Index the track settles on. move = -dx / pitch in tiles; whole = sign(move) * ceil(|move| - 0.5 - 1e-9)
// (a tie, |move| = k + 0.5, goes to k: toward the start, DRG7); result clamped to 0..count-1 (DRG10).
// count < 1 returns start; no NaN: a non-finite input returns start.
export function targetIndex({ start, dx, pitch, count })

// Offset in px to add to the resting transform: dx inside the reachable range, beyond an end the excess e is
// shown as L * e / (e + L) with L = RUBBER_LIMIT * pitch (slope 1 at the end, never more than L, monotonic). count < 2: 0.
export function trackOffset({ start, dx, pitch, count })

// The state machine. State is a plain frozen object; every function returns a new one.
export const IDLE                        // { phase: 'idle' }
export function dragPress(x, { start, count, pitch })      // -> { phase: 'pressed', x0, start, count, pitch, dx: 0 }; IDLE when !canDrag(count)
export function dragMove(s, x)           // pressed -> dragging once |x - x0| >= DRAG_THRESHOLD, and it stays dragging even if the pointer comes back (latched; DRG9, DRG13). dx = x - x0 from the press point, no jump (DRG2). Idle returns s.
export function dragRelease(s, x)        // -> { state: IDLE, result }, result = { kind: 'click' } (never crossed) | { kind: 'drag', index, changed } | { kind: 'none' } (state was idle)
export function dragCancel(s)            // -> { state: IDLE, result: { kind: 'cancel', index: s.start } } or { kind: 'none' } when idle (the later release does nothing, DRG23)
export const isDragging = (s) => s.phase === 'dragging'
export function viewIndex(s)             // idle/pressed: s.start (or null when idle); dragging: targetIndex(s). The window follows this (section 5).
```
There is no speed or time anywhere in the API (DRG8). The release uses the `x` of the `pointerup` event, not the last rAF value, so the last pixels are not lost.

BA numeric examples that the tests must contain (written for u = 1, pitch 244, start 10, count 100; since UI-39 the pitch is 212, so the same cases scale: half a pitch is 106, 1.5 pitches 318; the tests in `homeDrag.test.js` carry the current numbers): dx 0 gives 10; -121 gives 10; -122 gives 10 (tie, DRG7); -123 gives 11; -366 gives 11 (tie 1.5 goes to 1); +250 gives 9; -1000 gives 14. Ends: start 0 dx +500 gives 0; start 99 of 100 dx -500 gives 99; count 1 and 0 give start and no throw. Threshold: 5 px gives pressed, 6 px gives dragging, either direction; latch after return to 0. Cancel then release gives `none`. `trackOffset`: inside range equals dx; at the end plus 1000 px stays below 0.5 pitch (106 px at u = 1 and the 212 pitch since UI-39; 122 px at the old 244 pitch) and is monotonic; `count` 1 gives 0.

## 4. Shelf.svelte: data flow
Props added: `u` (number, Home already has it), `locked` (boolean, Home passes `overlay`), `dragging` and `view` as `$bindable`, `onrefocus()` (optional). Existing props unchanged.

State: `st` (the `homeDrag` state, plain `let`, not reactive), `off` (`$state` px, the rubber-banded offset), `drag` (`$state` bool), `view` (`$bindable`, `null` when not dragging).

1. `pointerdown` on `.shelf`: only if `e.button === 0`, `e.isPrimary`, `!locked`, no drag already running, and `window.PointerEvent` exists. `st = dragPress(e.clientX, { start: cur, count: list.length, pitch: PITCH * u })`. Add window listeners (`pointermove`, `pointerup`, `pointercancel`, `blur`, capture `keydown`, `visibilitychange` on document) in one function `arm()`; `disarm()` removes them. Reset `acc = 0`. Do not call `preventDefault` and do not capture yet: a plain click must reach the tile unchanged (DRG12).
2. `pointermove` (window): store the latest `clientX`, `buttons`, `pointerId` in plain variables and schedule one `requestAnimationFrame` if none is pending. If `e.buttons === 0` (the release was lost) cancel (section 6). Ignore other `pointerId`.
3. rAF: `st = dragMove(st, x)`. On the frame where `isDragging` first becomes true: `setPointerCapture`, set `drag = true`, `dragging = true`, set `document.documentElement.dataset.dragging = ''`. Every frame while dragging: `off = trackOffset(st)`; `const v = viewIndex(st); if (v !== view) view = v`.
4. Template: `style="transform: translateX(calc({20 - cur * PITCH} * var(--u) + {off}px))"` and `class:dragging={drag}` on the track (`transition: none` then). `win = shelfWindow(view ?? cur, list.length)`.
5. `pointerup` (window): cancel the pending rAF, `const { state, result } = dragRelease(st, e.clientX)`; `disarm()`; then in one synchronous block (Svelte batches it into one flush): `drag = false; off = 0; view = null; dragging = false;` remove `data-dragging`; if `result.kind === 'drag'`: set `swallowUntil = performance.now() + 250`; `result.changed ? onpick(result.index) : onrefocus?.()`. `kind: 'click'` does nothing; the tile's own `onclick` runs as today.
6. Because `drag`, `off` and `cur` change in the same flush, the style is rewritten once with the transition re-enabled: the transition starts from the dragged value (the last computed one) to the new rest value, 0.22 s, which is DRG11. Under reduced motion or `.calm`, the existing `.home :global(*) { transition: none !important }` rules apply and the track jumps; no new JS check (the app has none, spec ui-09-home section 2).
7. `onclickcapture` on `.shelf`: if `e.detail > 0 && performance.now() < swallowUntil` then `e.stopPropagation(); e.preventDefault()`. See section 10 for why both the capture and the time limit.

Why `onrefocus`: a press on a non-current tile moves DOM focus to that button (default of mouse down). If the drag then ends on the start tile there is no `onpick`, and focus would stay on the pressed tile, where Enter would act as a click that selects it. `onrefocus` is Home's `focusTile` (one line in Home). DRG14's "one pick per drag" holds: `onpick` is called at most once.

Why `u` as a prop and not a DOM read: `getBoundingClientRect` or `getComputedStyle` in a pointer handler forces layout; the pitch is arithmetic (the same rule as the shelf, R14: "nothing is measured").

## 5. Q-11: window refill live vs limit (decision: refill live)
Facts from the code: tile `i` is placed with `left: calc(i * var(--pitch) * var(--u))` (`--pitch` = `PITCH` = 212 since UI-39; 244 when written) and the track transform depends only on `cur`. Moving the window therefore moves no existing tile; a keyed `{#each}` mounts or removes only the ends. `shelfWindow` is pure and already clamps to 60.

| Option | What it costs | Verdict |
|---|---|---|
| A. Window around `view` (nearest tile to the anchor), `shelfWindow(view ?? cur, n)` | One `$derived` reads a number that changes only when the rounded index changes (Svelte does not re-run on an equal number). Per tile crossed: 1 mount, 1 unmount. At the ends of a fast flick, a stalled frame can cross several tiles at once. No change to `shelfWindow` or its tests. | Chosen. No blank area at any distance; DOM never above 60 (the existing cap, and 31 at the default buffer). |
| B. Limit the drag to the 15-tile buffer (3660u at the original 244 pitch; the buffer is 20 tiles, 4240u at 212, since UI-39) | Needs a clamp in `trackOffset` that is not the library end; a long library cannot be crossed in one drag (a user must drag several times). Rubber band at a place that is not an end contradicts DRG10. | Rejected. |

Numbers. A tile mount is a button, a placeholder or an `<img>` plus a canvas backdrop (`tileBackdrop`, only when the cover is already in `covers`); estimate 0.3 to 1 ms each, to be measured (section 7). A hard flick of 4000 px/s at u = 1 crosses 16 tiles/s, 0.27 tile per frame at 60 Hz. A frame that stalls 100 ms crosses about 1.6 tiles. The worst plausible burst (a 10-tile jump in one frame after a hitch) is 10 mounts and 10 unmounts, about 10 to 20 ms once; accepted, not mitigated.

Covers: the cover effect in `Home.svelte` pins `list.slice(cur, cur + 10)` and, for libraries above 300 games, deletes cached covers further than 100 from `i`. With the window on `view` but the effect on `cur`, the tiles mounted by the drag would stay placeholders until the release, and the trim could delete covers of tiles the drag is showing. So the effect must use `const i = view ?? cur` (it reads `view`, the bindable from Shelf). Late covers show the placeholder and do not change size (V22, DRG21). `loadCovers` is already asynchronous and throttled by the shared store; no new request path.

One pre-existing limit to be aware of, not introduced here: the DOM holds `view - 15 .. view + 15`. On a very wide window where `--u` is clamped low (for example 3840 x 1000, u about 0.93) the shelf shows about 15 tiles to the right of the anchor, so the right edge touches the buffer already with the keys. During a drag the strip is up to half a pitch off the integer, so a sliver could be blank at the right edge there. Recommendation to the Engineer: call `shelfWindow(i, n, { buffer: 16 })` (still under the 60 cap) when it is both cheap and tested; if not done, the Engineer logs it to the backlog. This is a one-line change to a constant, no new contract.

## 6. Q-12: cancel triggers and detection
Cancel means: `dragCancel(st)`, `disarm()`, `drag = false; off = 0; view = null; dragging = false`, remove `data-dragging`, release pointer capture if held (`try`, it throws if not held), clear the rAF. The track returns to `cur` with the normal 0.22 s (DRG23 and DRG11). No `onpick`, no `onrefocus`, no swallow flag needed (the click after a cancel is also swallowed: set `swallowUntil` the same way if the drag had crossed the threshold).

| Trigger | How it is detected | Notes |
|---|---|---|
| Esc | Capture `keydown` on `window`, registered by `arm()` only: if `st` is dragging and `e.key === 'Escape'`: `e.preventDefault(); e.stopPropagation();` then cancel. | `escapeTarget` in `shellNav.js` returns null on `defaultPrevented`; Home's `onkeydown` returns on `defaultPrevented`. The key is used up, so Home does not go back to the Library and the search ladder does not run (DRG23). The pad's B is sent as Escape and takes the same path. No drag, no listener: a second Esc behaves as before. |
| Other keys during a drag (DRG17) | Same capture handler: arrows, Page keys, Home/End, `/` without ctrl/meta/alt: `preventDefault` and `stopPropagation`. Keys with a modifier (for example the native Home shortcut) are not touched. | This also stops a key from opening search or a menu by itself. `Home.svelte`'s `onAnyKey` (capture, V52) still runs on any key and may drop `data-input="mouse"`, so the ring can flash until the next mouse move; harmless and not worth a flag. |
| Pad directions during a drag | `Home.svelte` `move(cmd)`: add `if (dragging) return true;` after the overlay check (Home reads the bound `dragging`). | The pad does not arrive as a key event, so it needs this line. |
| Wheel during a drag | `wheel(e)` in `Shelf.svelte`: `if (drag) return;` (no `acc` update). | DRG17. `acc` is reset to 0 on press and on release so a half-step from before is not applied after. |
| `pointercancel` | Window listener, same `pointerId`. | With `touch-action: none` on `.shelf` the browser does not take a touch for scrolling (section 8). |
| Lost capture without release | `lostpointercapture` on `.shelf`: if the state is still dragging (a normal release has already set it to idle) cancel. | |
| Release not delivered | In `pointermove`: `e.buttons === 0` while the state is not idle: cancel. Also a new `pointerdown` while the state is not idle resets it first. | The most useful net; it does not depend on `blur`. |
| Window loses focus | `window` `blur`. | Cmd+Tab on macOS and Alt+Tab elsewhere fire `blur` in a normal webview. Unverified in the Tauri windows (section 12). |
| Hidden | `document` `visibilitychange` when `document.visibilityState === 'hidden'`. | Minimise, other desktop. |
| Leaving Home or the shelf vanishing | Svelte teardown of `Shelf` (an `$effect` cleanup or `onDestroy`): disarm, remove `data-dragging`. | Without this the cursor class on the root would stay (DRG24). Never leave `data-dragging` on the root: the cleanup is a required test (section 11). |
| List changed (R15) | `$effect` on `list.length` and `list[start]?.path`: if either differs from the values taken at the press, cancel. | Comparing the identity of `list` would cancel on any refresh of `app.overview` that returns the same games; the two values are what really matter. If Home's keep-focus effect changes `cur` under the drag (`cur !== st.start`), cancel too. |
| Tab changed | `tab` prop changes: the same effect. | |
| Window resized | `u` changes: cancel (the pitch in `st` is stale). | |
| A menu or modal opens | `locked` (= `overlay` in Home) turns true: the same effect cancels (DRG27). | The banner and toasts are not part of `overlay`, so they do not cancel. |
| A press while a menu is open (DRG26, Q-14) | `section.home` is `inert={overlay}`, so the shelf gets no pointer event at all. `locked` is a second guard in `pointerdown`. | Verified by reading `Home.svelte` only. |

## 7. Performance budget
Hardware reference: the Tester's machine (Mac, WKWebView) is the one that matters; headless Chrome in the harness is only a smoke check and has no GPU, so its numbers are not the budget.

| Item | Budget | How measured |
|---|---|---|
| Work in `pointermove` handler | O(1), no allocation beyond the small state object; no layout read, no style read | Read; plus in the scenario `Performance.getMetrics` LayoutCount delta over a 60-move drag with no window change (within about 3 tiles) at most 2 |
| rAF callback (pure math, one `$state` write, one style attribute write) | p95 at most 1 ms scripting per frame | CDP trace or `performance.measure` around the callback in the scenario (headless); a real window by hand with the browser's profiler |
| Frame time while dragging, 1000 games | At 60 Hz, p95 at most 16.7 ms, no frame above 33 ms during a steady drag; one burst allowed (section 5) | Scenario: `requestAnimationFrame` timestamps over a scripted drag of 120 moves across 60 tiles; judge in `ui-shots.lib.mjs` with a loose bound in headless (p95 at most 25 ms) and the strict bound reported but not asserted |
| Tiles in the DOM | At most 60 at every sample; 31 at the default buffer | `querySelectorAll('[data-zone="shelf"]').length` sampled each 10 moves (as `home:many` does) |
| Tile mount | At most 1 ms each (estimate, to be measured) | Same trace |
| Style recalc from the `data-dragging` flip | One-time, under 2 ms at Home's DOM size | Trace; the rule is limited to the cursor (section 9) |
| Memory | No growth from drag: no array of moves kept; one state object per frame | Read |
| Press to first movement | Within one frame after the threshold | Scenario samples the transform after the first move past 6 px |
| Release | One flush: `onpick` once; the hero change is the existing 150 ms rest timer | Scenario counts `data-current` changes (one) |

Why Q1 A is cheap: the track is already `will-change: transform` and the tiles are `contain: layout paint style`; the mask on `.shelf` is composited. The write per frame changes the transform of one layer; no tile is repainted by the movement. Moving the window adds or removes at most a tile or two per frame. The hero, the panel and `slots` do not change during the drag (`cur` is untouched), so no backend call and no hero redraw happen (still true after UI-39: only the title and the info line follow `view`, as text, through `captionLine` in `homeInfo.js`; `Home.svelte` derives `capGame = view != null ? list[view] ?? game : game`); the blur, the heaviest part of Home, is not touched. The one extra cost is the `data-dragging` flip, which is a cursor rule only (section 9).

`motionWindow()` (the slow-frame detector) is called by `go()` on release already. It need not be called during the drag.

## 8. Q-13: pointer capture and the three webviews
| Fact | State |
|---|---|
| `setPointerCapture` on a mouse pointer is in the Pointer Events spec and implemented in Chromium (WebView2), in WebKit since Safari 13 (WKWebView on current macOS), and in WebKitGTK builds that ship Pointer Events (the Tauri 2 Linux baseline is WebKitGTK 4.1) | Documented, not verified in a vuretro window |
| In Chromium, while a pointer is captured, the cursor is the captured element's cursor for the whole page; in WebKit the cursor outside the element is not guaranteed | Not verified. Safeguard: the root attribute `data-dragging` with a `cursor: grabbing` rule (section 9), which does not depend on capture |
| Mouse events outside the window while a button is held: delivered by Cocoa (macOS), Win32 mouse capture (Windows) and the GTK implicit grab (Linux) to the view that took the press | Expected, not verified |
| Release outside the window: `pointerup` normally still arrives with capture or with the window-level listeners | Expected, not verified; the nets of section 6 (`buttons === 0`, `blur`, `lostpointercapture`, `visibilitychange`) cover a webview that does not deliver it |
| Capture before the threshold changes the target of `click` to the captured element, which would break a plain click | Certain from the spec. So capture is taken only on the frame where the threshold is crossed (section 4). After capture the `click` goes to the shelf, not to a tile; the swallow below is still kept for a webview that does otherwise |
| `inert` on the `section.home` ancestor while a pointer is captured | Unknown whether capture is released with an `pointercancel`; `locked` cancels explicitly |
| Touch | `touch-action: none` on `.shelf` so the browser does not claim a horizontal pan; a second pointer (`!e.isPrimary`) is ignored (DRG28). There is no touch device to test; Should, as the BA has it |

Without `window.PointerEvent` (an old webview) the shelf registers no drag at all: click and wheel and keys are as today. No mouse-events fallback is built.

Listeners are on `window` (and not on `.shelf` only) so the drag follows the pointer whether or not capture is honoured; capture is for the cursor and the click target.

## 9. Text selection, image ghost, cursor, hover, animation
- Selection: `user-select: none` and `-webkit-user-select: none` on `.shelf` (the WebKit prefix is needed). No `preventDefault` on `pointerdown` or `mousedown`, because it would also change the focus behaviour of a click that is meant to stay as today.
- Ghost image: the tile `<img>` already has `draggable="false"`; the canvas and the buttons are not draggable by default. Add `ondragstart={(e) => e.preventDefault()}` on `.shelf` as a net.
- Cursor: `.shelf { cursor: grab }` (and over the tiles, `cursor: inherit`, the Designer decides DRG19/Q-10). While dragging: `:global(:root[data-dragging]), :global(:root[data-dragging] *) { cursor: grabbing !important; }` (one flip; works with or without capture). With `list.length < 2`: no `grab` cursor (the Shelf adds a class only when `canDrag`).
- Hover and press: `.tile:not(.current):hover` (scale 1.04, outline) and `.tile:active` (scale .97, dim) would flicker as tiles pass under a still-pressed pointer and the pressed tile would stay dimmed during the drag. Hook for the Designer: `:global(:root[data-dragging]) .tile { pointer-events: none }` neutralises both (set only after the threshold, never at the press, or the click path breaks). The look is the Designer's; this design only provides the attribute.
- Animation: only `transform` is written (through the `style` attribute with the existing `calc(... * var(--u))` plus `+ {off}px`); no `left`, `width` or `margin` anywhere; `.track.dragging { transition: none; }` while the pointer is down, the transition returns on release (section 4, step 6).
- Wheel: unchanged outside a drag. The trackpad horizontal scroll still goes through `wheelSteps`; `wheel` ignores events while a drag runs.

## 10. Click swallow
After a drag the browser sends `click` to a target that depends on the engine: the captured element (shelf) in Chromium, the nearest common ancestor of the press and release targets elsewhere (when they differ, the shelf or a container, not a tile), or the same tile when the release is over the press tile. `onclickcapture` on `.shelf` swallows the event for 250 ms after a drag release, only if `e.detail > 0` (a real mouse click). A keyboard click (Enter, Space, `detail` 0) is never swallowed, so a keypress right after a drag still works. The next `pointerdown` clears the flag. A new press 250 ms later clicks normally (DRG13 last sentence).

## 11. Architecture, contracts and ADR
Confirmed: no architecture change and no ADR. No new dependency, no Rust, no Tauri command or IPC, no data file, no setting, no stored format. `Shelf.svelte` keeps its present role. The props added to the shelf (`u`, `locked`, `dragging`, `view`, `onrefocus`) are internal to Home; `Shelf` is used in one place. The SAD (`docs/02-architecture/ARCHITECTURE.md`) needs no edit. One new module in `ui/src/lib`, next to `homeLayout.js`, following the existing pattern (pure module with its own test file, no Svelte). The module has no Home import so another row can use it later (CD-008 Q3).

## 12. Risks
| Risk | Severity | Mitigation |
|---|---|---|
| Stuck drag or stuck `grabbing` cursor if an end event is missed | High if it happens | Nets of section 6; Svelte teardown always removes `data-dragging`; a test removes the Shelf during a drag. |
| A plain click broken by early capture or by the swallow | High | Capture only after the threshold; swallow limited to `detail > 0` and 250 ms; the scenario checks "click without drag still plays". |
| Esc leaves the Library as well as cancelling | Medium | Capture handler with `preventDefault` and `stopPropagation`; the scenario checks it. |
| Covers missing during a drag, or trimmed from under it | Medium | Home's cover effect uses `view ?? cur` (section 5). |
| `.tile:active` and `:hover` effects during the drag look wrong | Low | The `data-dragging` hook (Designer). |
| Pointer events or capture behave differently on WKWebView, WebView2, WebKitGTK | Unknown | Nets and no dependence on capture; real check by hand per platform; reported as not verified. |
| DOM window too small on an ultra-wide window | Low, pre-existing | Section 5, `buffer: 16` or a backlog line. |
| Sub-pixel `clientX` on high-DPI screens and the tie rule | Low | The tie has an epsilon; a tie is almost unreachable with a non-integer pitch; the tests include a non-integer pitch (u = 0.85). |
| Home `cur` changed under the drag by the keep-focus effect | Low | Cancel in section 6. |

## 13. Test strategy
Pure (the part that gives certainty), in `ui/src/lib/homeDrag.test.js`, no DOM, no fakes needed:
- the BA's numeric examples (section 3), both directions, ties, the clamps, count 0, 1, 2;
- `dragPress`/`dragMove`/`dragRelease`/`dragCancel` as a machine: below and at the threshold; the latch; release without a drag is `click`; cancel then release is `none`; idle in, idle out; a second `dragPress` does not need a release (the Shelf resets);
- `trackOffset`: equals `dx` in range, bounded and monotonic outside, no NaN with non-finite input;
- `viewIndex` equals `targetIndex` while dragging (so the window does not churn at the release);
- `wheelSteps` and `shelfWindow` tests unchanged and still green (`homeLayout.test.js`).

Shelf behaviour:
- The repo has no DOM test library (no jsdom) and `package.json` has none to add (no new dependency without an ADR). So component behaviour that needs events is tested in the real page by the CDP scenario below, in the style of `home:many`.
- One render test in the style of `ui/src/lib/pcwizard.render.test.js` (`ui/src/components/home/Shelf.render.test.js`, new; added to the `test` script): SSR with a list of 1000 fake games and `cur` 500 draws at most 31 tiles, a track `transform` using `calc(... + 0px)`, `grab` class present with 2 games, absent with 1 or 0, no `data-dragging` attribute at rest.
- `ui-shots.lib.mjs`: a pure `homeDragProblems(m)` judge, with a unit test in `scripts/ui-shots.test.mjs`, and `home:drag` added to the scenario list (`listScenarios`) and to the list assertion at `ui-shots.test.mjs` line 512.

CDP scenario `home:drag` in `scripts/ui-shots.home.mjs` (real `Input.dispatchMouseEvent`, 1000-game fixture as `,many` but larger, 1280 x 800):
1. Press on the shelf, move 3 px: the track transform is unchanged; the cursor (read from `getComputedStyle(shelf).cursor`) is `grab`; release: a click, as today.
2. Press on a tile, move 10 px, then 400 px left in steps: the track transform moves with the pointer within 1 px; the cursor of the root is `grabbing` (computed on `:root[data-dragging] *`), also with the pointer moved below the shelf; `data-current` is still the start tile and the hero title is unchanged during the drag (DRG3; since UI-39 the caption title and info line follow the game in the frame, the hero does not).
3. Release at 3 tiles: after the 250 ms slide, the current tile is the target tile of `targetIndex`; the hero title is the game of that tile (after the 150 ms rest timer); exactly one change of `data-current`; no game started (the "Playing" state absent); `data-dragging` is gone; cursor back to `grab`.
4. Drag past the first tile: the strip is at most 106u (half a pitch, UI-39 rev 6; 122u at the old 244 pitch) beyond the first position; release: tile 0.
5. Drag 40 tiles in one gesture from tile 0 in a 1000-game fixture: tiles in the DOM at most 60 at each sample; the tile under the anchor exists at each sample (no blank area).
6. Esc during a drag: the start tile is current, the view is still Home (not the Library), the release does nothing, a second Esc afterwards goes back as before.
7. Press, move past the threshold, then dispatch `window` `blur` (via `Emulation` or `dispatchEvent`): cancelled, `data-dragging` absent.
8. Press and move, then open the menu with the keyboard is not possible (keys are swallowed), so open it through the app: the drag is cancelled; or navigate to the Library with the sidebar: the Shelf is torn down, `data-dragging` absent.
9. Click on the current tile after a drag, 300 ms later, plays (starts); a click on a non-current tile selects it; the first click right after the drag release does not.
10. Wheel and keys: Right key moves one tile after a drag from the new current tile (DRG14).
11. Metrics: the rAF delta sample and the LayoutCount delta of the budget table, judged in `homeDragProblems` (loose in headless).
12. With `prefers-reduced-motion: reduce` emulated: after the release the transform is at the target within the next frame (no transition).

What needs a real machine (not run by the harness): a real Tauri window on macOS (WKWebView), Windows (WebView2), Linux (WebKitGTK): the cursor outside the shelf and outside the window, a release outside the window, Cmd/Alt+Tab, a trackpad, a touch screen or pen, the 60 fps feel with a real GPU and a 1000-game library with real covers. The Tester asks the user for these or reports them as not verified.

## 14. Scoped checks for the Tester (process.md, PRO-26)
Changed paths will be `ui/src/**`, `package.json`, `scripts/*.mjs`, and a change a person sees.
| Check | Command |
|---|---|
| New and touched unit tests | `node --test ui/src/lib/homeDrag.test.js ui/src/lib/homeLayout.test.js ui/src/components/home/Shelf.render.test.js` |
| The scripts test (the harness changed) | `node --test scripts/ui-shots.test.mjs` |
| Build | `npm run build` |
| The new scenario, then the scenarios of the touched screen the PM or Tester names | `node scripts/ui-shots.mjs --item UI-32 home:drag` and, as the touched screen, `home:open` and `home:keys` (their shelf paths use click and keys) |
| Not run, and to be named as such | `cargo` (no Rust changed), the whole `npm test`, all ui-shots scenarios, a real Tauri window, Windows and Linux |

## 15. Deviations from the BA's wording to be aware of
- DRG9 says "no `onpick` for the same index" and DRG14 "one call per drag": kept. The added `onrefocus` is not a pick; it only restores focus.
- DRG1 ("a right or middle button does not start a drag"): `e.button === 0` only.
- DRG24 trigger "list changing": narrowed to the count and the start game, not the identity of the array (section 6).
- DRG20 asks the TA to choose: refill live (section 5).
- DRG29 (fallback B) is not triggered; it stays in the spec unused.
- Q-14 is answered from the code only: `inert={overlay}`; to be confirmed by the Tester in the scenario or by hand.

## 16. Rulings after the implementation (2026-12-09, TA)
1. Window buffer: use `buffer: 16` at rest as well as while dragging (33 tiles at rest, `homeLayout.js` default unchanged; Shelf passes the option always). This removes the 15 to 16 growth at the first drag frame. The budget stays at most 2 layouts for a short drag.
2. `dragRelease` applying the release `x` before deciding (a quick move and release past 6 px is a drag), and the extra `crossed` flag of `dragCancel`: accepted, additive to the API of section 3.
3. VD41 (press during the 220 ms slide): not built; a known difference. Without it the track jumps to the end of the running slide at the threshold (at most the remaining slide: one pitch for a single key step, more after a PageUp/PageDown or a big wheel turn within 220 ms). Building it costs one `getComputedStyle(track).transform` read at the threshold frame (one forced style recalc, not per frame) and a carry that decays over about 120 ms in the rAF loop (it must decay, or the visual position and `targetIndex` disagree). Build it only if the Designer makes VD41 a must.
4. The cursor override in `Shelf.svelte` instead of `app.css`: accepted (global rule bundled with the component; the teardown removes `data-dragging`). Esc before the threshold goes to Home as before: accepted (DRG23 and Q-12 speak of Esc during a drag; no drag runs before the threshold).
5. UI-39 update (2026-12-11, TA, after CD-016 Q1 = D): (a) the caption (title and info line) shows `view ?? cur` while dragging and `cur` at rest; this replaces the earlier rule that the whole block, title included, stays on the start game until release (the hero, Play label, panel, `slots` and the rest timer still read `cur`, so no picture flickers). (b) Window buffer is now 20 (`SHELF_BUFFER`), not 16, so ruling 1 above is history. (c) Pitch 212, rubber band 106u (half a pitch), as in the note at the top.
