Role: tester

# Test report: UI-PCART step 6 (UI), round r2

Verdict: **PASS** with one minor defect (DEF-PCARTUI-02, portrait icons, unreachable with the real backend, backlog). 0 blocker, 0 major. DEF-PCARTUI-01 is fixed. See "Judgement call" below: the PM may prefer to send DEF-PCARTUI-02 back.

## Version tested
Branch `ui-pcart-ui`, head `dc4d9b4` (docs-only commit on code head `9ab8571`), worktree `.claude/worktrees/eng-pcart-ui`. `git status --porcelain` empty (PRO-34). Tested a fresh `git archive HEAD` extract in the scratchpad (`p2/x`, node_modules symlinked, no dependency change). Merge base `c478bd9`.

## Scope (CD-006)
`git diff --name-only c478bd9 HEAD`: `ui/src/...`, `package.json` (test list), two engineer docs. No Rust, no Cargo file: Rust checks (PRO-32) skipped, reason: none touched. Not run: other crates, backend.

## Checks
- `npm run build`: run: ok.
- Full UI suite (`npm test`): run: 621 tests, 621 pass, 0 fail (r1: 618; 3 new tests).
- New/touched tests (tileArt, ArtPlate.render, Tile.render, pcIcons, pcIcons.wiring): run: 44 pass.
- Mutations (full scratch copy of the extract, unmutated copy first = 44 pass):
  1. fix reverted (`k = max(1, floor)` back, no smooth branch): caught, 3 tests (VW-PCART-25 64 px in 28.6 px, DEF-PCARTUI-01, boundaries).
  2. `side*dpr < n` -> `<=`: caught, 2 tests.
  3. `side*dpr < n` -> `side < n` (CSS px instead of device px): caught, 1 test (boundaries).
- Geometry in headless Chrome, `ArtPlate` harness (real component built with vite, "not the real window"), plates P = 28.6, 32, 48, 64, 66.6, 67, 77, 92.56, 96, 128 CSS px, `side` given and measured, dpr 1 and 2, 14 icon shapes (64, 80, 95, 48, 32, 33, 96, 128 square; 64x48, 95x40, 256x200, 256x100 landscape; 40x95, 100x256 portrait): 560 cases, 500 pass, 60 fail = all portrait icons on the smooth path (DEF-PCARTUI-02). All square and landscape cases: rendered longer side = P +/- 1 px when n > P in device px (it is exactly P), aspect +/- 1 %, centred +/- 1 device px, 0 px overflow (element box inside the plate), `image-rendering: auto`; when n <= P pixelated, size = n*k exact (k = floor(P*dpr/n)), including the boundary P*dpr == n (k 1); n >= 96 never pixelated. This includes the Home u = 0.5 plate (48 px with 64 px icon, `side` prop as `Tile` passes it) and 80/95 px icons in 67 px and 77 px plates.
- Real built Library on the mock (Mega Man X8, 64 px icon), 1280x800 and 1920x1080, dpr 1 and 2: run: list thumb plate 28.59 px (52 % of inner 28.60), icon 28.59 x 28.59, smooth, offset 0, no overflow (was 28.6 x 64 in r1); grid card plate 92.55 (inner 92.56) / 73.83, detail 88.13 / 82.02 / 76.95: pixelated k 1 (dpr 1) and k 2 (dpr 2), centred -0.01 px, 0 overflow. The Library hero card and Continue card with a Windows game: no such fixture on the mock (not seen).
- Regression of r1 (the 41 r1 tests inside the 621 pass; geometry assertions, hues 150/28/64/98/215 via wiring/tileArt tests, integer scaling for P >= n, null fallback, crossfade, contrast): run as unit tests, all pass; not re-measured in a browser (the r1 harness of Tile.svelte with 3216 assertions was not re-run this round; the diff touches `tileArt.js` and `ArtPlate.svelte` only for the size rule: read). Contrast >= 5.29:1 and the independent FNV hues are unchanged code (not in the r2 diff): not re-run.
- Home hero/console/cover tiles unchanged and no refresh button: run (Tile.render and wiring tests pass) and the Home screenshot shows them as before.
- `node scripts/ui-shots.mjs` home:open, home:states, home:contrast (1280x800): run: ok. home:many: ok (150 games, 41 tiles at most in the DOM). home:contrast ok (lowest 4.99:1 is the existing tab text on the scene at 640x400, not a plate).

## Design gate (looked at)
No mockup PNG exists (spec numbers define it). Headless pictures, "not the real window" (scratchpad `p2/out/` and `p2/shots/`): `lib_1280_dpr1_list.png` (the 64 px icon is now a whole, undistorted, centred small square in the row thumb), `lib_1280_dpr1_grid.png` (icon centred in a faint plate in the card), `harness_dpr2.png` (all sizes: square and landscape icons contained and whole; portrait ones cut, DEF-PCARTUI-02), `shots/home-open.png` (Sample Tycoon "ST" plate, Mega Man X8 icon plate, title one line). Large icons (95/128/256 px) seen only in the harness, not in the real Library (the mock has one 64 px icon). `docs/03-design/UI-PCART/real/` not written (worktree not mine to write; copy from scratch if wanted).

## Defects
- DEF-PCARTUI-01: fixed (verified by measurement, mutation and picture).
- DEF-PCARTUI-02 (minor): `docs/05-quality/reports/tester/2026-12-15-DEF-PCARTUI-02-portrait-icon-overflows-plate.md`.

## Judgement call
VW-PCART-25 says "0 px overflow" for any n > P, and a portrait icon breaks it. I rate it minor because `tile_icon.rs` squares every icon before it reaches the UI (read, its Rust test not run), so the real app cannot produce it. I did not downgrade silently: log it in the backlog and fix when convenient, or return it if the PM wants the spec literal. Observation closed: the "52 % box" ruling holds (92.55 vs 92.56, 76.95 vs 76.96).

## Not verified
No real window, no real icons (BBCF, Strive, NFS13), no Tauri end-to-end (`get_pc_icons`, `generate_pc_icons`, `icons-updated`), no human look, no Windows hero/Continue card, forced-colours, hover/focus/drag visuals, dpr other than 1 and 2. The r1 Tile geometry harness (VW-PCART-1..23 in browser) was not repeated.
