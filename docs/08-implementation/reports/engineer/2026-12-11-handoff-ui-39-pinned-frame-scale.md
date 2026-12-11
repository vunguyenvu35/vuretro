---
id: HANDOFF-UI-39-r1
status: draft
date: 2026-12-11
author-role: engineer
sources: docs/03-design/UI-39/screen-spec.md (rev 5), docs/03-design/UI-39/tech-design.md (TD-UI-39), docs/06-governance/decisions/CD-016.md (read from the main checkout; they are uncommitted there)
links: UI-39 (docs/04-wbs/backlog.md)
---
Role: engineer

# Handoff: UI-39 fixed selection frame, dimmed neighbours, caption follows the drag, smaller global scale (r1)
- Branch: `ui-39-pinned-frame-scale` (worktree `.claude/worktrees/eng-ui39`), r1 head `61d9546`, r2 head see section 6; each step is a red test commit then the code commit. Not pushed, not merged.
- Environment: macOS, Node (repo's), headless Google Chrome started by `scripts/ui-shots.mjs`. UI only: no Rust, no stored format, no IPC, no dependency.

## 1. Done (TA's six steps)
| Step | What | Where |
|---|---|---|
| 1 | `TILE` 184, `PITCH` 212, `BAND` 224, `CAPTION_TOP` 320, `FOCUS_SCALE` 1.12, `SHELF_BUFFER` 20, `homeScale` floor 0.70 (gate 1000x640, 0.5 below), pure `homeGeometry(w, h)` | `ui/src/lib/homeLayout.js` |
| 2 | Components read the constants once: Home root sets `--tile --pitch --band --cap --focus-scale`; Tile/Shelf/Home skeleton use `PITCH`/`TILE` in JS and the variables in CSS; mount buffer 20 | `Home.svelte`, `home/Shelf.svelte`, `home/Tile.svelte`, `home/InfoBlock.svelte` |
| 3 | One static `<div class="frame" data-frame aria-hidden>` after `.track` inside `.shelf` (left 20u, top 20u, tile box, scale 1.12, same ring maths, `pointer-events:none`, z 3, no transition, no input-mode dependency); forced-colors rule (3 px `Highlight` outline); the per-tile `:focus-visible`/pad ring is removed; `aria-current` on the current tile | `Shelf.svelte`, `Tile.svelte` |
| 4 | Dimming as `.tile::after` (black, 22 % alpha, `opacity` only, `transition: opacity .2s`, z 0, below the chip); `lit` prop: overlay off on the lit tile and on a hovered non-lit tile (not while dragging). No `filter` added; the only filter left is the old pressed look | `Tile.svelte` |
| 5 | `grow` prop = `current && !drag` (start tile shrinks to 1.0 while dragging); `lit` = `view ?? cur`; pure `captionLine` extracted from `homeInfo` (which now uses it); `InfoBlock` optional `title`/`line`; Home derives `capGame` from `view`, hero/Play/panel/rest timer still read the start game | `Shelf.svelte`, `homeInfo.js`, `InfoBlock.svelte`, `Home.svelte` |
| 6 | ui-shots: `home:drag` uses `PITCH`, expects 41 tiles, caption of the tile under the frame, 0 enlarged tiles, exactly one lit tile (the one nearest the frame), a still frame of 206u; `home:keys` now judges the fixed frame (VF1/VF2) instead of V52's per-tile ring; judges `homeOpenProblems` etc. read the constants | `scripts/ui-shots.home.mjs`, `ui-shots.lib.mjs`, `ui-shots.test.mjs` |

Reduced motion: no new mechanism. `.home.calm` and `@media (prefers-reduced-motion: reduce)` already set `transition:none` on `*, *::before, *::after` inside Home, which covers the overlay (`::after`), the scale and the frame (a render test pins both rules).

Values changed in tests and judges (recomputed, not hidden): `homeLayout.test.js` (V1 table, constants, geometry), `Shelf.render.test.js` (41 tiles, `20 - cur*212`, buffer), `homeDrag.test.js` (pitch 212, half-pitch tie 106, `0.85` cases now `0.70`, targets such as `t(-1000)` 14 to 15), `homeInfo.test.js`, `ui-shots.test.mjs` (`OPEN` fixture at u 0.70: tile 128.8, pitch 148.4, caption top 264, Play 196x50.4, panel 392x137.2; bar, menu, slot fixtures floor 0.70; drag fixture; the tall-menu cases now pass `natural: 600` because a 3-slot menu fits at 0.70).

## 2. Build, run, check
```
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-ui39   # node_modules is a git-ignored symlink to the main checkout's
npm test                                   # 489 tests, about 1.5 s
npm run build
node --test ui/src/lib/homeLayout.test.js ui/src/lib/homeDrag.test.js ui/src/lib/homeInfo.test.js ui/src/components/home/Shelf.render.test.js scripts/ui-shots.test.mjs
node scripts/ui-shots.mjs --item UI-39 --out /tmp/ui39 --size 1280x800 home:open home:keys home:drag     # needs the build; PNGs in the out folder
UI_SHOTS_DRAG_SHOT=/tmp/ui39/mid-drag.png node scripts/ui-shots.mjs --item UI-39 --out /tmp/ui39 --size 1280x800 home:drag   # also a picture in the middle of a drag
```
To look at it: the ui-shots PNGs above are the quickest way. A dev server (`npx vite`, then `#home,many1000` in the URL with the mock backend) was not tried here. The real app from this worktree (`npm run tauri dev`) was not built or run.

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| `npm test` (whole UI suite, fast so run in full) | run: 489 pass, 0 fail |
| `npm run build` | run: ok, no warnings |
| `node scripts/ui-shots.mjs` 1280x800: home:open, keys, settings, states, pad, reduced, many, contrast, shell, menu-bottom, cold, update-toast, drag | run, all `ok` (home:keys and home:open after the judge changes below); home:open also at 1000x640 `ok` and internally at 1920x1080, 1000x640, 640x400 |
| cargo fmt / clippy / cargo test | skipped: no Rust change (CD-006) |
| `svelte-check` | not run |

Pictures looked at (1280x800 and 1000x640 `home-open`, mid-drag 1280x800, end of `home:drag`): the frame sits on the first slot with the ring intact (not clipped at 1000x640), tiles are 184 design px, the open band under the caption is larger as the spec says, neighbours look slightly darker, the Continue and New chips are not dimmed; mid-drag no tile is enlarged, the frame stays, the tile nearest it is bright, the caption shows that game. What I could not judge by eye: the 0.78 factor itself (the mock covers are busy), contrast numbers (home:contrast passed at 4.99:1 or better on its own samples, see its output), Retina.

VF coverage. In tests (pure, render-by-source, or headless judge): VF1 (one frame, outside the track, in render and in the scenario), VF2 (source and scenario), VF3 structure (overlay, no filter; not the sampled 0.78), VF5 and VF7 and VF17 (`homeGeometry` table, grid invariants), VF9 partly, VF10 (the two rules, pinned by source), VF12 size and "does not move" (scenario), VF13, VF14 (scenario: caption and lit tile follow the nearest tile), VF15 and VF16 (existing release/cancel judges unchanged and green), VF18 (CSS rule read from source), VF19 (pure window arithmetic at 5120x1440). Needs the Tester on a real machine: measured boxes VF5/VF6 at the three windows, VF3 sampled brightness and timing (0.78 +/- 0.03, 200 ms), VF4 and VF8 contrast samples in a PNG, VF11, the 300 px drag with exactly one caption change per 212u (VF14 timing), VF15 landing in 220 ms, VF18 on Windows high-contrast, hover and pad states, a Retina and a non-Retina display.

## 4. Spec gaps, contradictions (expected values not changed)
Both r1 gaps are closed by the Designer (UI-39 screen-spec rev 6, UI-32 drag spec) and implemented in r2, see section 6. Still open or noted:
1. TD-UI-39 says `captionLine(game, { systemName, now })`; `formatAgo` reads the clock itself, so `now` is not a parameter.
2. Lit tile `view ?? cur` is decided in the spec (2.2); the start tile stays `current` (tab stop, z-index) but is not `lit` while the drag is on another tile.
3. `data-input="mouse"` still hides the Play and other control rings; only the tile ring is gone (the frame ignores it).
4. The ui-shots judges check VF9 (tile box at `sx` + 8.96u, +/- 1 absolute px) but not yet VF12's "frame box equals the tile box within 1 px" and VF6's 17.96u ring-bottom distance; they check the frame's size and that it does not move.

## 5. Not done, not verified, risks
- Docs I did not edit (Designer/BA-owned) that still named old values at r1 (the Designer has since updated UI-39 rev 6 and UI-32 drag spec; re-check the rest): `docs/03-design/UI-09/screen-spec.md` (floor 0.85, 216/244/256/352/436, section 7 table at u 0.85, V1, V4, V17-V19, V50, V52, 5.1, narrow-window row), `docs/03-design/UI-09/tech-design.md` (1 hit), `docs/03-design/UI-32/screen-spec-drag.md` (19 hits: 244u, 122u half pitch, 207.4 px, VD11, VD14, VD16, VD26, drag table, release text "20 - k x 244"), `docs/03-design/UI-32/technical-design.md` (6 hits, 4.2 caption/`view` paragraph), `docs/01-business-analysis/spec/ui-09-home-shelf-drag.md` (line 27 "pitch is 244u", DRG6/DRG7 numbers), `docs/03-design/UI.md` is already updated. Also VF9/VF12 (gap 1 above).
- The Tile `.chip` is 20u text (14 px at 0.70) and the tile placeholder is unchanged.
- Not verified: weak-GPU cost of the 22 % overlay and of 41 mounted tiles (no trace, no Intel/Windows/Linux machine; the headless run reports 17 ms slowest frame with no GPU and says little); Retina versus non-Retina pixel coincidence of the frame and the 1.12 tile (not looked at on a Retina screen here); forced-colors (rule read from source only); the drag on a real machine with a real mouse and a trackpad; the caption at the instant of release (Svelte batches `view = null` and `cur = ...` in one tick by design; no real-run check, TD 4.2 fallback is to clear `view` in the `onpick` path); keyboard and gamepad paths on screen (`home:keys` and `home:pad` ran green, but only through the mock); 640x400 and 5120x1440 visually; Windows and Linux.
- The scenario's lit-tile check samples `::after` opacity after a 260 ms pause; if it turns out flaky on a slow machine, widen the pause.
- Left for the PM: nothing is committed to main; the worktree contains only code, tests and this report.

## 6. Fix round r2 (Designer rev 6)
- `RUBBER_LIMIT` in `ui/src/lib/homeDrag.js` is `0.5` again (106u at pitch 212). Tests first (red commit), then the code commit. `homeDrag.test.js` now quotes 106u and the VD26 values at u = 1: o 10 gives 9.1, 53 gives 35.3, 106 gives 53.0, 212 gives 70.7, 424 gives 84.8, 1060 gives 96.4; the other 122u mentions (mirrored end, start in the middle, bound, u 0.70 scaling) are recomputed. The ui-shots judge uses M = 106u and its fixture band values (49.5 and 67.5 px at u 0.70) are recomputed.
- VF9/VF12 judge vs rev 6: `homeOpenProblems` wants the current tile box left = `sx` + 8.96u and top = shelf top + 8.96u, tolerance 1 absolute px: matches. VF6's two distances (band bottom 16u, ring outer bottom 17.96u to the caption top) are not measured by any judge yet (the caption top at `sy` + 320u is).
- Re-run: `npm test` 489 pass, 0 fail; `npm run build` ok; `home:drag` at 1280x800 ok (rubber band 49.5 / 63.6 px, 41 tiles, release on tile 104). Not re-run: the other home scenarios (unchanged by this fix).
- r2 head: see the commit hash given in the chat report.
