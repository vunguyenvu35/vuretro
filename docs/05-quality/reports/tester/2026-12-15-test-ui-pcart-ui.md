Role: tester

# Test report: UI-PCART step 6 (UI), round r1

Verdict: **FAIL** (1 major defect: DEF-PCARTUI-01; no blocker). Round 1.

## Version tested
Branch `ui-pcart-ui`, head `f500dcc` (docs-only commit on code head `85a3793`), worktree `.claude/worktrees/eng-pcart-ui`. `git status --porcelain` empty (PRO-34). Tested a clean `git archive f500dcc` extract in a fresh scratch dir (node_modules symlinked to the main checkout, no dependency change). Merge base `c478bd9`.

## Scope (CD-006)
`git diff --name-only c478bd9 f500dcc`: UI files (`ui/src/...`), `package.json` (test list), two engineer docs. No Rust, no Cargo file: Rust checks skipped (reason: none touched). Not run: full suite beyond the UI suite, other crates.

## Checks
- `npm run build`: run: ok.
- UI suite (`npm test` file list, node --test): run: 618 tests, 618 pass, 0 fail, 0 todo.
- New and touched tests only (tileArt, pcIcons, pcIcons.wiring, Tile.render, ArtPlate.render): run: 41 pass.
- Mutations (scratch copy, then discarded): run:
  - hue salt `'5:'` -> `''`: caught (VW-PCART-18 fails).
  - integer scaling floor removed: caught (VW-PCART-9 fails).
  - null icon treated as "ask again" (pcIcons): caught; null icon not generated (ArtPlate, two variants): caught (3 tests each).
  - extra: smooth threshold 96 -> 128: caught (2 tests).
- `scripts/ui-shots.mjs` home:open, home:states, home:contrast, home:many at 1280x800 and home:open at 1920x1080 (headless Chrome the script starts itself, mock only, not the real window): run: all ok.
- Geometry in headless Chrome, harness page mounting the real `Tile.svelte` (13 fixtures: 128 round, 256 x2, 64, 48, 32, 16 px icons, null, absent, empty title, emoji, CJK, blocked, "Continue" marker) at u = 0.704 and 1.0, dpr 1 and 2, lit and not lit: run: 3216 assertions, 0 problems. Covers VW-PCART-1 (184u, radius 16u), 2 (slot 44/44/96/96, centred +/-0), 3 (plate radius 22u), 4 (chip bottom 42u, gap 2u), 5 (title 12u/146u/28u, 22u/600, one line, centred), 6 (gap 6u), 7 (fill rgba(255,255,255,.08), no shadow/filter/backdrop-filter), 8 (n >= 96 smooth, contained, centred), 9 (32/48/64 px pixelated, size = n*k device px exact, k as formula: e.g. 1x u=1: 32->k3, 48->k2; 2x: 32->6, 48->4, 64->3), 10 (16 px -> generated), 11 (256 px square is `auto`), 12 (slot and title rectangles identical before and after the icon arrives), 13 (gradient 150deg and shadow-inset 1px rgba .14 read from computed style), 14 (monogram font 700 40u, white, text box <= 88u), 19 (Unavailable chip left 12u, top 12u, right <= 168u, no overlap with slot), 22 (all tiles share slot and title rectangles), 23 (aria-label = title, plus ", unavailable: reason"; img alt "" and aria-hidden; plate aria-hidden; no new focusable).
- VW-PCART-12 crossfade (separate harness, WAAPI): run: both layers animate `opacity` only for 150 ms (icon in, monogram out, svelte samples cubic-out as keyframes); the mono layer is removed afterwards; under `prefers-reduced-motion: reduce` no animation at all.
- VW-PCART-14 contrast: run: 360 hues, min 5.29:1 at h = 60 (independent calculation, 8-bit rounded colours); the rendered colour at h 60 was rgb(111,111,32).
- VW-PCART-15: run: title #e8eaf0 on the sampled backdrop under the title (about rgb 28,40,59 lit) 12.3:1; dimmed (x0.78) 13.8:1.
- VW-PCART-16 initials: run: all fixtures as the spec (BC, BB, NF, A, KU, YP, GG, В3, ブレ, 戰國, emoji alone, empty -> Windows icon), rendered with no missing-glyph box (seen in the screenshot).
- VW-PCART-17/18: run: independent FNV-1a (BigInt) of `'5:' + normalised title` gives 150, 28, 64, 98, 215 for BlazBlue Centralfiction, KC Ultimate Masters, YUGI POC YUGI, GUILTY GEAR STRIVE, NFS13 (unsalted 271, 61, 281, 325, 78): matches the Designer's ruling; min distance 34.
- VW-PCART-20: run: existing Tile/Shelf/home tests pass unedited; read: cover and console branches of `Tile.svelte` unchanged (only the chip `artchip` class added), `Hero.svelte` not in the diff.
- VW-PCART-21 focus/hover/drag states: read only (unchanged CSS: tile scale, overlay, ring); not re-measured.
- Three states (icon / null / absent) in Home grid: run (screenshot at 1920x1080: Mega Man X8 icon, Sample Tycoon generated "ST"); in Library grid, list, detail, Continue card: run on the mock at 1280x800 and 1920x1080 (grid and detail plates centred 0 px off, 52 % of the inner box height; list thumb: see defect). Continue/hero card: the plate is wired (read); the mock's hero game is a console game, so the Windows hero plate was not seen.
- No refresh control: run (no matching button in the Library DOM) and read (wiring test asserts it; none added in the diff).
- Lazy request flow and events: read plus mock: `requestCovers` asks `get_pc_icons` only for on-screen/pinned Windows games not yet known, then `generate_pc_icons` for those still unknown; `icons-updated` -> `loadIcons([path])`; null is final (never asked again, tested); errors are swallowed. Not run against the backend.
- Rust checks: skipped, no Rust file changed.

## Design gate
No mockup PNG exists for UI-PCART (the spec says the numbers define it), so the comparison is against the spec numbers (above). Screenshots (headless browser of the built UI on the mock / a harness of the real Tile component; "not the real window"): in the scratchpad `out/harness_u*_dpr*_lit*.png`, `out/lib_*_{grid,detail,list}.png`, `shots/1920/home-open.png`, `shots/1280/home-open.png`; I looked at the 1920 Home, both harness strips, Library grid and list. They match the spec's look: a faint plate for icons, tinted monogram plates, one title line with an ellipsis, the chip at the top-left. The `docs/03-design/UI-PCART/real/` set was not written (read-only scope for me in the worktree; the PM can copy the scratch shots if wanted).

## Defects
- DEF-PCARTUI-01 (major): `docs/05-quality/reports/tester/2026-12-15-DEF-PCARTUI-01-small-plate-distorts-icon.md`: a 32-95 px pixelated icon that does not fit its plate is stretched and cropped; always in the Library list thumb (plate 28.6 px), and on Home at small windows / in the detail panel for 80-95 px icons.
- Observation (not a defect, within the spec's own ambiguity): Library plate side is 52 % of the inner box (border excluded): 92.55 of a 180 px card (52 % of 180 = 93.6, 1.05 px under the +/-1 px tolerance if the border-box is meant), 76.95 of 150. The Designer can rule whether "box" includes the 1 px border.

## Not verified
No real window, no real game tiles or real icons (BBCF, Strive, NFS13, BMP-with-alpha), no Tauri end-to-end run (`get_pc_icons`, `generate_pc_icons`, `icons-updated` only mock and source), no human look. Not run: forced-colours, hover/focus/drag visual states, a Windows game in the Library hero/Continue card (no such fixture), dpr 2 in the Library. The screenshots are from a headless browser on the mock only.
