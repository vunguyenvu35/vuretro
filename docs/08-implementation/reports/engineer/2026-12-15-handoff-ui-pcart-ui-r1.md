---
id: HO-UI-PCART-6-r1
status: draft
date: 2026-12-15
author-role: engineer
sources: docs/03-design/UI-PCART/screen-spec.md, tech-design.md (9, 10), docs/01-business-analysis/spec/pc-tile-art.md
links: docs/08-implementation/reports/engineer/2026-12-15-plan-ui-pcart-ui.md
---
Role: engineer

# Handoff: UI-PCART step 6 (UI), round 1   Branch: ui-pcart-ui (not pushed, not merged)

Code head: `3f1665ffb4a7d8fa387fb1d1ecc7651b74b7b292` (the handoff commit after it adds this file only). Red commit: `4b603d3`.

## Done
- `ui/src/lib/tileArt.js` (hash, gradient, contrast, initials, PNG size, icon render rule), `pcIcons.js`, constants in `homeLayout.js`.
- `ui/src/components/ArtPlate.svelte` (one plate for every place; icon or monogram; 150 ms opacity crossfade, 0 ms under reduced motion).
- `Tile.svelte` art branch (Windows, no cover): plate at 44u, one title line, Unavailable chip top-left; `Shelf`/`Home` pass `icons` and `u`.
- `api.js`, `mock.js` (icon / null / absent), `store.svelte.js` (`icons`, lazy `get_pc_icons` then `generate_pc_icons` for on-screen Windows games, reload on reset cover), `App.svelte` (`icons-updated`).
- `Library.svelte`: grid card, list thumb, detail picture, Continue card (plate = 52 % of the box height, boxes are all landscape). Home hero untouched. No refresh control.

## Commands (from the worktree root)
- `npm run build`
- `node --test $(node -e "console.log(require('./package.json').scripts.test.replace('node --test ',''))")` (the whole UI suite, including the new `tileArt`, `pcIcons`, `pcIcons.wiring`, `Tile.render`, `ArtPlate.render` tests)

## Self-check (not a PASS confirmation)
Run on a clean `git archive` extract of `3f1665f` (node_modules symlinked to the main checkout's, no dependency change): `npm run build` ok; UI suite 618 tests, 617 pass, 0 fail, 1 todo. `git status --porcelain` empty before the extract. No cargo run (no Rust touched).

## For the PM and the Designer (open)
1. VW-PCART-18 fails with the spec's hash: BlazBlue Centralfiction h1 271 and YUGI POC YUGI h1 281 are 10 degrees apart (hues of the five: 271, 61, 281, 325, 78). The spec says "one salt constant added to the hash"; an additive salt cannot help (every hue shifts the same). A salt in the hashed text can: `"5:" + title` gives 150, 28, 64, 98, 215 (min distance 34). I did not apply it (the Designer's call, spec 4.1) and marked that one test `todo` (expected value unchanged), so it shows as todo in the run. If the salt is accepted: one constant in `hueOf` and remove the `todo`.
2. My first fixture "a_b-c" expected AB; by spec 4.2 the leading article "a" is dropped when two other words remain, so BC is right. I corrected my own test before handing over (no handed-over test changed).
3. The title block in the spec has the chip/slot/title as absolute boxes; the Windows icon on an empty-title plate uses `--c` as its colour.
4. Icons below 32 px are also refused in the UI (guard in `iconRender`), harmless as the backend does it already.

## Not verified
- No real window, no real game, no real icon (BBCF, Strive, NFS13...) was seen by a human; no Tauri run, so `get_pc_icons`/`generate_pc_icons`/`icons-updated` were not exercised end to end (only the mock and source reads).
- Pixel numbers (VW-PCART-1..7, 12, 19, 21, 22, 24) are only checked by source reads and server-side render, not measured in a browser: the Tester measures with `ui-shots`. `cqw` font sizing and the grid `.pw` 52 % box were looked at once in a headless mock screenshot of `home:open` (not the real window; a 64 px mock icon and a generated "ST" tile looked right at 1280x800), nothing in the Library or at 1920x1080.
- Contrast of the title line (VW-PCART-15) and the dimmed state were not measured. Focus, hover, drag states are unchanged code, not re-checked visually.
- Forced-colours and reduced-motion behaviour are by source only.

## Update (Designer's ruling on VW-PCART-18)
Applied `HUE_SALT = '5:'` in `hueOf` (hash of salt + normalised title). Code head now `85a3793242136044256967be5fafbc0c22f2db2c` (this update is a docs-only commit after it). The VW-PCART-18 test has no `todo` and asserts the five hues 150, 28, 64, 98, 215. Changed expectations: only that test (hue list) and the determinism test, which now derives from `HUE_SALT + normalised title`; no other test depended on a hue value. Clean `git archive` extract of `85a3793`, `git status --porcelain` empty: `npm run build` ok; UI suite 618 tests, 618 pass, 0 fail, 0 todo. Item 1 under "open" above is closed by this. The "not verified" list is unchanged.

## Update 2 (DEF-PCARTUI-01)
Fix in `iconRender`: when `side * dpr < n` (plate smaller than the icon's longer side) the icon is drawn smooth and contained (scaled down, aspect kept, never pixelated, never cropped); otherwise k = floor(S / n) >= 1 as before. Reading of the spec: 3.2 says "never larger than the plate, never smoothed" only for the integer case; for a plate smaller than the icon it says nothing, so I took the least surprising result (fit, smooth). QUESTION for the Designer: confirm smooth down-scaling (not nearest-neighbour) for icons of 32-95 px in plates smaller than the icon. Red test first (`b` commit "failing test ... red"), then the fix; the new test covers 64 px in a 28.6 px plate, 80/95 px in 67.2 and 77 px plates, 2x display, non-square, exact fit, and "pixelated always fits both sides". Library plate being 52 % of the inner box (excluding the 1 px border) is left as is, for the Designer.

## Update 3 (Designer's ruling, VW-PCART-25)
The ruling matches the fix: P < n smooth and contained, P >= n pixelated at k = max(1, floor(P / n)); P is the plate's own side. The question under Update 2 is answered. Added boundary tests (P = 47.9 / 48 / 95.9 / 96, device pixels at 2x, a 64x40 icon in 28.6 px rendered with no fixed size). Code head `9ab857150f15618ab76c282980f87e8066d9ef49` (docs-only commit after it). Clean `git archive` extract of that head, status empty before: `npm run build` ok; UI suite 621 tests, 621 pass, 0 fail, 0 todo. Not measured in a browser: rendered side, aspect, centring and 0 px overflow of VW-PCART-25 (CSS `object-fit: contain` in the plate, by source and SSR only).
