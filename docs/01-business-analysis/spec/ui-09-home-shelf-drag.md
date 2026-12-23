---
id: SPEC-UI-09-SHELF-DRAG
status: draft (built: UI-32 Done 2026-12-09, Tester PASS r3 docs/05-quality/reports/tester/2026-12-09-test-UI-32-r3.md, merged to main per the backlog row UI-32; the user's approval of this spec text is not recorded, so it is not marked approved; numbers updated 2026-12-11 for UI-39 rev 6: pitch 212u, half pitch and rubber-band limit 106u; no requirement changed)
date: 2026-12-23
author-role: ba
sources: DOCREF-SPECFIX-1 of 2026-12-23 (status note and prefix note only; backlog row UI-32 as evidence); docs/06-governance/decisions/CD-008.md (the user's decision 2026-12-09, "theo khuyen nghi": Q1 A, Q2 A, Q3 A); the PM's defaults for the Designer (task of 2026-12-09); ui/src/components/home/Shelf.svelte and ui/src/lib/homeLayout.js (read: no pointer handler on the shelf today; wheelSteps 60 px per tile; shelfWindow buffer 15, max 60; track offset = 20 - cur x 244 design px, as read on 2026-12-09; the pitch is 212 since UI-39 rev 6, 2026-12-11); docs/01-business-analysis/spec/ui-09-home.md (R13, R14, R17, R26, R49, R50, R51, R78); docs/03-design/UI-09/screen-spec.md (D2, V52, click rule 5.3)
links: docs/01-business-analysis/spec/ui-09-home.md (R49, D2 in the screen spec), docs/06-governance/decisions/CD-008.md, UI-32 (docs/04-wbs/backlog.md)
---
# Dragging the Home shelf with the mouse (UI-32)

An addition to `docs/01-business-analysis/spec/ui-09-home.md`, kept in its own file so the two can change at the same time. It does not change any existing requirement; it adds a way to move the shelf (R49 lists wheel and swipe; this adds the drag). `status` stays `draft`; only the user approves.

## 1. Goal
The user can press on the Home shelf, move the pointer sideways, and the row of tiles moves with it like a grabbed strip. On release the shelf settles with one tile as the current one, at the left edge, as in D2.

## 2. Decided and assumed
| Item | Status | Source |
|---|---|---|
| The track follows the pointer; on release it snaps to a tile (fallback B, one tile per 60 px, only if the TA finds A too costly) | decided | CD-008 Q1 = A |
| No momentum: it stops at the nearest tile to where the pointer was released | decided | CD-008 Q2 = A |
| Home shelf only; drag logic pure and separate from the component so other rows can reuse it later | decided | CD-008 Q3 = A |
| Threshold about 6 px; click without drag as today; a drag never plays or selects; cursor grab then grabbing; reduced motion = no animated snap; wheel, swipe, keys, pad unchanged; focus in sync; hero updates on release; trackpad horizontal scroll stays on wheelSteps | assumed (PM default, for the Designer to review) | PM, task of 2026-12-09 |
| Everything marked `hypothesis` below | not confirmed | BA, with a question ID |

Prefix note: the ID prefix `DR-` is already used inside `docs/01-business-analysis/spec/ui-09-home.md` (for example "DR-8", "DR-9", as sources of R9 and R12), so the new IDs here are written `DRG<n>` (drag requirement) to avoid two meanings. See Q-04. (Update 2026-12-23, DOCREF-SPECFIX-1: the domain rules of ui-09-home.md are now `DR-UI09-01` to `DR-UI09-13`, with an old-to-new table in its section 5; `DRG<n>` here is unchanged. Whether `UI-09-R<n>` and `DRG<n>` move to the `REQ-` scheme is still SRS OQ-02, not decided here.)

Units: "px" is a CSS pixel of the pointer. "u" is one design pixel (`--u`). One tile pitch is 212u (tile 184u + gap 28u; UI-39 rev 6, 2026-12-11; it was 244u).

## 3. Requirements
Priority M = must. Criteria types: Look (a person looks), Read (read the code or the page), Unit (a test of a pure function).

### 3.1 Starting and following
| ID | P | Requirement | Source | Criterion |
|---|---|---|---|---|
| DRG1 | M | A drag starts when the primary mouse button is pressed on the shelf (a tile or the space between tiles) and the pointer then moves at least 6 px sideways from the press point. Below 6 px nothing moves and the press is still a possible click. The 6 px is measured in CSS px and does not scale with `--u`. A right or middle button does not start a drag, and the right-click menu on a tile (R49 context) is unchanged. | PM default; the scaling is `hypothesis` (Q-05, Designer) | Unit: a function of (press point, current point) returns "not dragging" for a distance of 5 px and "dragging" for 6 px, in either direction. Look: press and move 3 px, nothing moves; move 10 px, the track moves. |
| DRG2 | M | While dragging, the track follows the pointer one to one: after the threshold is crossed, the track is offset by the pointer's distance from the press point (no jump of 6 px at the moment the threshold is crossed: the offset counts from the press point, so the strip is under the pointer all the time). The movement uses `transform` only (no layout, as the shelf does today) and has no transition while the pointer is down. | CD-008 Q1 = A | Look: drag slowly; the tile under the pointer stays under it. Read: no `left`, `width` or `margin` is written while dragging; the 0.22 s transition is off while the pointer is down. |
| DRG3 | M | While dragging, the current tile (the enlarged one, R13) stays the tile that was current when the press happened. Focus, hero, title block, "Play" and the remembered game (R78) do not change during the drag. | CD-008 Q1 = A (the hero changes on release); PM default | Look: during a long drag the hero and the title do not change. Read: the callback that sets the current tile (`onpick`) is not called before release. The look of the enlarged tile while it moves away from the left edge is `hypothesis` (Q-06, Designer). |
| DRG4 | M | The drag follows only horizontal movement. Vertical movement of the pointer is ignored for the track (the shelf has no vertical scroll). | BA | Look: drag diagonally; the track moves sideways only. |
| DRG5 | M | While dragging, the page does not select text, does not start the browser's own image drag (no ghost picture of a cover), and does not scroll. | BA; the browser does these by default on pointer press and move | Look: drag across covers and titles; nothing is highlighted, no ghost image follows the pointer. |

### 3.2 Releasing: the nearest tile
| ID | P | Requirement | Source | Criterion |
|---|---|---|---|---|
| DRG6 | M | On release, the shelf settles on one tile: the tile that would be current if the track were left where it is, meaning the tile whose left edge is nearest to the left anchor (the place where the current tile sits, D2). With the pointer moved by `dx` px to the right, the new index is `start - dx / (212 x u)` rounded to the nearest whole number. Dragging left (negative `dx`) moves to later tiles; dragging right moves to earlier tiles. | D2 (current tile at the left edge); CD-008 Q2 = A | Unit: with u = 1, start 10, 100 tiles: dx = 0 gives 10; dx = -105 gives 10; dx = -107 gives 11; dx = -318 gives 11 (1.5 tiles: see DRG7 for the tie); dx = +250 gives 9; dx = -1000 gives 15. |
| DRG7 | M | A tie (a drag of exactly half a pitch, or an odd multiple of it) resolves toward the tile that was current at the start (the smaller move). | BA; `hypothesis`, a default to avoid accidental moves (Q-07, Designer) | Unit: dx = -106 (exactly 106 = half of 212, u = 1) gives the start index; dx = -318 gives start + 1. |
| DRG8 | M | There is no momentum. The speed of the pointer at release has no effect; only the final position matters. | CD-008 Q2 = A | Unit: the function that gives the target tile takes no speed or time. Look: a fast flick of 20 px moves nothing (below half a pitch, 106u). |
| DRG9 | M | A drag that ends where it started (the same tile as the start) does not change the current tile and does not reload the hero; the track returns to its place. | BA | Look: drag 50 px and back or release; the same tile is current, the hero does not flicker. Read: no `onpick` for the same index. |
| DRG10 | M | Release beyond an end: the target is clamped to the first tile (index 0) or to the last tile (count - 1). Dragging past the ends is allowed visually only with resistance (the track follows at a reduced rate, never more than half a pitch, 106u, beyond the position of the first or last tile); on release it settles on the end tile. No error, no wrap. With 0 or 1 tile a drag does nothing. | R17 (no wrap at the ends); resistance rate and distance are `hypothesis` (Q-08, Designer) | Unit: start 0, dx = +500 gives 0; start 99 of 100, dx = -500 gives 99; count 1 or 0 gives the start index and no error. Look: drag past each end; the strip stretches a little and comes back. |
| DRG11 | M | On release the track slides from where it is to the target tile with the same motion the shelf uses for the keys (the current 0.22 s ease). Reduced motion: no animated snap; the track is at its place in the next frame. The following of the pointer (DRG2) is not an animation and is the same with or without reduced motion. | PM default; R26 (instant when reduced motion applies) | Look: release; the track slides. With the system's "reduce motion" on: it jumps. Read: the snap uses the same `prefers-reduced-motion` rule as the other Home motion (the app has no JS check or setting, see `docs/01-business-analysis/spec/ui-09-home.md` section 2). |

### 3.3 Click versus drag; focus; hero
| ID | P | Requirement | Source | Criterion |
|---|---|---|---|---|
| DRG12 | M | A press and release without crossing the threshold is a click and behaves exactly as today (R49, click rule): a click on a tile that is not current makes it current; a click on the current tile plays it; a click in empty space does nothing. | R49; PM default | Look: click a non-current tile, then the current one. Read: the existing `onpick`/`onplay` paths are used unchanged. |
| DRG13 | M | A drag never plays or selects a tile as a side effect. The click event that the browser sends after the release of a drag is swallowed (it does not reach the tile), including when the release happens over a different tile than the press. The only change a drag makes is the new current tile of DRG6. | PM default | Look: start a drag on the current tile, release over it: the game does not start. Start on tile A, release over tile B: neither is played, and the current tile is the one DRG6 gives. A click right after (a new press) works again. |
| DRG14 | M | The new current tile is set once, on release, through the same path as the keyboard and the pad (so Left/Right, Home/End, the 10-tile jump and the remembered game of R78 continue from the tile the drag ended on). The ring of the focused element is not shown after a drag with the mouse (`data-input="mouse"`, V52); the next key or pad press shows it on the new current tile. | R50, R78, V52; PM default | Look: drag two tiles; press Right: the tile after the new current one is current, with the ring. Read: one call to the pick callback per drag. |
| DRG15 | M | The hero, the title, the "Play" target and the cover cross-fade update once, on release, together with the slide (R26: no flash, no queue of old pictures). | CD-008 Q1 = A; R26 | Look: after a drag the hero changes once to the game of the new current tile, with the cross-fade (instant under reduced motion). |
| DRG16 | M | Other inputs are unchanged when no drag is in progress: wheel and trackpad horizontal scroll still step through `wheelSteps` (one tile per 60 px), keys and the gamepad work as in R17, R18, R78, tab changes as before. | PM default | Unit: `wheelSteps` tests still pass unchanged. Look: wheel, arrow keys, Home/End, pad each still move the shelf. |
| DRG17 | S | While a drag is in progress (pointer down and past the threshold), wheel steps and arrow/pad moves are ignored until the release or the cancel, so the shelf cannot be moved from two inputs at once. | BA; `hypothesis` (Q-09, Designer) | Look: hold a drag and press Right or turn the wheel; the current tile does not change before release. |

### 3.4 Cursor
| ID | P | Requirement | Source | Criterion |
|---|---|---|---|---|
| DRG18 | M | With the pointer over the shelf and no button down: cursor `grab`. While the button is down and the drag is on (threshold crossed): `grabbing`, and it stays `grabbing` wherever the pointer goes until the release or cancel (also outside the shelf and outside the window). When the drag ends the cursor returns to what the place under the pointer gives. | PM default | Look: hover, press and move, move outside the shelf, release. Before the threshold is crossed the cursor stays `grab`. |
| DRG19 | S | The cursor over a tile, which may show a pointer/hand today for the click, is the same `grab` as the rest of the shelf; whether the tiles keep a pointer cursor is open. With 0 or 1 tile the cursor is the normal arrow (nothing to drag). | BA; `hypothesis` (Q-10, Designer) | Look: hover on a tile, between tiles, on an empty shelf. |

### 3.5 Window and loading (for the TA)
| ID | P | Requirement | Source | Criterion |
|---|---|---|---|---|
| DRG20 | M | While dragging, the tiles that the drag makes visible exist: no empty gap, no tile that appears late at the edge of the visible area, at any scale (`--u` from 0.5 to 2). The DOM window (R14, `shelfWindow`: 15 tiles each side of the current one, at most 60 in all) is built around the start tile; a drag of more than 15 tiles (3180u) reaches the edge of that window. The TA chooses: refill the window live around the tile that is nearest to the left anchor, or limit the drag to the window (the visible length of the shelf is about 7 tiles, so a limit of 15 tiles is almost never reached by the mouse). Either way: no blank area, no more than 60 tiles in the DOM, no flash of the tiles when the window moves. | R14; PM note; open design for the TA (Q-11) | Look: drag from tile 0 of a 1000-game library as far as the window allows, and back; no blank area. Measure: DOM tile count never above 60 during the drag. Unit: a function that gives the window for a given offset never returns more than 60 tiles and always includes the visible ones. |
| DRG21 | M | Starting a drag with 1000+ games does not freeze the interface and the covers are not all loaded at once (R14). Covers of the tiles that the drag shows may arrive late; a tile without its cover shows the placeholder and does not change size when the cover arrives (R12). | R12, R14 | Look/Measure: 1000-game library, drag across 60 tiles: no visible hitch (limit set by the TA); no tile changes size. |
| DRG22 | M | The drag logic is pure and separate from the component: a module with no DOM access (the inputs are numbers: press and move distance, start index, count, pitch in px) and with unit tests, so other rows can reuse it later (CD-008 Q3 = A). The shelf component only reads pointer events and applies the result. | CD-008 Q3 = A | Read: the module imports nothing from the DOM or Svelte; Unit: DRG1, DRG6, DRG7, DRG10 and DRG23 criteria are tests of it. |

### 3.6 Interruptions
| ID | P | Requirement | Source | Criterion |
|---|---|---|---|---|
| DRG23 | M | Esc during a drag cancels it: the track returns to the start tile (with the snap of DRG11), the current tile does not change, the later release does nothing (no pick, no click). The Esc is used up by the cancel (it does not also go back to the Library, R5/Esc rule of the screen spec). A second Esc, with no drag, behaves as before. | PM; BA | Look: press, move 300 px, press Esc, release: the start tile is current, the Library did not open. Press Esc again: as before. Unit: the state function gives "idle, no result" after a cancel and ignores the following release. |
| DRG24 | M | A lost drag is cancelled the same way as Esc (back to the start tile): `pointercancel`, loss of the window's focus (blur) while the button is down, the window or tab becoming hidden, the shelf being removed (the user leaves Home), a different tab of Home chosen, or the list changing under the drag (R15). A shelf that vanishes leaves no stuck `grabbing` cursor and no dragging state; the next press starts normally. | BA; `hypothesis` for each trigger (Q-12, TA) | Look: start a drag and switch to another app with Cmd+Tab; come back: no stuck drag, the start tile is current. Press, move, change tab with the pad: no stuck cursor. |
| DRG25 | M | The pointer leaving the shelf or the window during a drag does not end it: the pointer is kept (pointer capture) and the track keeps following the horizontal position, wherever the pointer is. The release outside the window ends the drag normally (DRG6) if the browser reports it; if it does not report it (`lostpointercapture` without a release), DRG24 applies. | BA; `hypothesis` for the webview behaviour on macOS, Windows and Linux (Q-13, TA) | Look: press on the shelf, move the pointer far below and outside the window, release there: the shelf settled on the nearest tile, no stuck state. Not verified: one webview per platform. |
| DRG26 | M | A menu (the "..." menu, the right-click menu on a tile, search results) or a modal being open: the shelf does not move (R51). A press on the shelf then is not the start of a drag (the press does what it does today, for example closing the menu); the drag starts only with a new press after the menu is closed. | R51; `hypothesis` on whether the press closes the menu today (Q-14, Engineer/Tester to read) | Look: open "...", press and drag on the shelf: the track does not move. |
| DRG27 | M | A menu or modal that opens during a drag (a key or a pad button) cancels the drag as in DRG23. The "Playing" banner and toasts are not modal: a drag works while they are shown and they do not move or cancel it. | BA; PM note | Look: during a drag press the key that opens the menu or search: the drag is cancelled. Look: with the banner shown, drag works. |

### 3.7 Touch and pen
| ID | P | Requirement | Source | Criterion |
|---|---|---|---|---|
| DRG28 | S | Touch and pen use the same drag as the mouse (the same 6 px, the same following, the same snap), through the same pointer events. Only the first pointer counts; a second finger is ignored. The primary contact (touch) and the pen tip start a drag; the hover cursor states of DRG18 do not apply to touch. | PM note; `hypothesis` (Q-15, no touch device is known to be used with vuretro; not tested) | Look (if a touch screen or a pen is available): drag with a finger. Not verified: no touch device. |

### 3.8 If the TA finds Q1 A too costly (fallback)
| ID | P | Requirement | Source | Criterion |
|---|---|---|---|---|
| DRG29 | C | Only if the TA's design rejects following the pointer (CD-008 Q1 fallback B): DRG2, DRG3 and DRG15 are replaced by one tile per 60 px dragged, using `wheelSteps` (the hero updates at once on each step); DRG1, DRG12 to DRG14, DRG16, DRG18, DRG23 (cancel returns to the start tile) and DRG24 still apply, and DRG6 to DRG10 become "the number of whole 60 px steps, clamped". The BA must be told; this is a change to the user's decision A and goes through the PM. | CD-008 Q1 (fallback) | Unit: with 60 px per tile, dx = -125 gives 2 tiles, a remainder of 5 px. |

## 4. Architecture
No change to the architecture (SAD, ADRs). The change is inside the UI: a pointer handler on `Shelf.svelte` and one new pure module next to `homeLayout.js`; no new dependency, no Rust, no Tauri command, no data file, no setting. The existing layout rule (D2, the track moves by transform, the DOM window) stays. The TA confirms this in the design (Q-11).

## 5. Not verified
- Nothing was run or tried; the shelf has no pointer handler today (read from the code). The 6 px, the rounding, the resistance and the tie rule are not yet tried on a real shelf.
- Pointer capture and the loss of the pointer when it leaves the window are not checked in the Tauri webview on macOS (WKWebView), Windows (WebView2) and Linux (WebKitGTK); behaviour may differ.
- No touch or pen device was available to the BA.

## 6. Open questions
For the Designer:
- Q-05: is the 6 px in CSS px (as written) or in u? (A fixed CSS px is the default of this spec.)
- Q-06: while dragging, what does the enlarged current tile and its title look like when the track moves it away from the left edge? (Stays enlarged and moves with the track; or shrinks as the tile leaves the anchor; the tile nearest the anchor grows?) DRG3 assumes it stays the start tile and moves with the track.
- Q-07: the tie rule of DRG7.
- Q-08: the resistance beyond the first and last tile (the rate, the limit, 106u since UI-39 rev 6), or a hard stop.
- Q-09: wheel and keys during a drag are ignored (DRG17) or allowed.
- Q-10: cursor on tiles: `grab` everywhere (DRG19) or keep a pointer on tiles.
- Q-03: whether the drag area is only the shelf band (256u high when written, 224u since UI-39) (as the code has it now) or also the strip between the shelf and the hero; the spec assumes the shelf band only.

For the TA:
- Q-11: window refill live or limit (DRG20), and confirmation that A is not too costly (otherwise DRG29); confirm that the architecture does not change (section 4).
- Q-12: the list of cancel triggers of DRG24 and how to detect them in the webview.
- Q-13: pointer capture on the three webviews (DRG25).
- Q-01: where the pure module lives and its name (suggested: next to `homeLayout.js`).

For the PM / Engineer / Tester:
- Q-14: what a press on the shelf does today when a menu is open (DRG26).
- Q-15: whether touch or pen is a target at all (DRG28 is Should).
- Q-02: priority of the "S" items if the item is cut.
- Q-04: the prefix `DR-` already exists in `docs/01-business-analysis/spec/ui-09-home.md` with another meaning; this file uses `DRG`. If the PM insists on `DR`, the two sets need renaming at merge.
