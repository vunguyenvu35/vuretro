---
id: SDP-UI-PCART-6
status: draft
date: 2026-12-15
author-role: engineer
sources: docs/03-design/UI-PCART/screen-spec.md (VW-PCART-1..24), docs/03-design/UI-PCART/tech-design.md (sections 4, 9, 10), docs/01-business-analysis/spec/pc-tile-art.md, CD-018, CD-019
links: docs/04-wbs/backlog.md (UI-PCART)
---
Role: engineer

# Implementation plan: UI-PCART step 6 (the UI)   Branch: ui-pcart-ui

## 1. Scope
Screen spec VW-PCART-1..24 (Home shelf tile, Library grid card, list thumb, detail picture, Continue card), option B / Q-09 = B. Home hero unchanged, console tiles unchanged, no refresh button, PC games only (system `windows`). Backend is merged (`get_pc_icons`, `generate_pc_icons`, events `icons-updated`, `icons-done`); the backend decides "unusable" icons, the UI shows what it gives (a pure guard below 32 px is kept in `iconRender`, never reached with real data).

## 2. Approach (no Rust, no IPC change, no new dependency)
- `ui/src/lib/tileArt.js` (pure): FNV-1a, normalisation, hue and gradient, contrast, initials (`Intl.Segmenter`), PNG header size from the data URL (no onload needed, testable), `iconRender` (none / pixel with integer k / smooth).
- `ui/src/lib/homeLayout.js`: named constants of spec section 8.
- `ui/src/components/ArtPlate.svelte` (new, shared by every place): the plate, monogram or icon, Svelte `in:`/`out:fade` 150 ms (reduced motion: 0 ms), `aria-hidden`.
- `Tile.svelte`: art branch when `game.system === 'windows'` and no cover: backdrop, plate at 44u, one title line, Unavailable chip top-left. `Shelf.svelte` and `Home.svelte` pass `icons` and `u`.
- `api.js`, `mock.js` (three states: icon, null, absent), `store.svelte.js` (`icons` state, lazy request for on-screen windows games, `icons-updated` handler in `App.svelte`, reset/choose cover reload icons), `pcIcons.js` (pure: which games to ask for).
- `Library.svelte`: ArtPlate in grid card, list thumb, detail picture and Continue card for windows games without a cover (plate = 52 % of the box's shorter side).

## 3. Order
1. Plan, 2. red tests (commit), 3. tileArt/constants/ArtPlate/Tile, 4. store/api/mock/events, 5. Library, 6. checks on a clean extract, handoff.

## 4. Tests (written first, red)
`tileArt.test.js` (VW-13, 14, 16, 17, 18 and size rules 8-11), `ArtPlate.render.test.js` and `Tile.render.test.js` (SSR render, like Shelf.render.test.js: kinds, chain, chips, aria, console and cover tiles unchanged), `pcIcons.test.js` (+ mock three states), source-reading wiring checks for Library and App. Added to the `test` script in package.json. Existing tests run unchanged.

## 5. Risks
Not verifiable without a real window: pixel numbers, crossfade, container-query font size (`cqw`), focus/scale states. SSR cannot show layout; VW boxes are checked by CSS source reads and by the Tester's `ui-shots`.

## 6. Handoff conditions
PRO-34: clean status, scoped checks on a `git archive` of the head (`node --test` of touched/new UI tests plus the existing UI suite, `npm run build`).
