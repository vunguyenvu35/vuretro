Role: designer

---
id: REPORT-DESIGNER-DOCREF-IMAGES-1-INVENTORY
status: draft
date: 2026-12-23
author-role: designer
sources: docs/04-wbs/backlog.md (DOCREF-IMAGES-1), docs/03-design/UI.md, docs/03-design/DIAGRAM-STYLE.md, docs/03-design/*/screen-spec*.md, scripts/ui-shots.mjs, scripts/ui-shots.lib.mjs, scripts/ui-shots.cold.mjs, docs/presentation/vuretro-reference-2026-12-23.docx (word/media), crates/controls/src/lib.rs (default keys, read only)
links: DOCREF-IMAGES-1, DOCREF-UIMD-1, DOCREF-SCRINV-1, docs/03-design/reports/designer/2026-12-23-reference-ch5-design.md
---

# DOCREF-IMAGES-1: inventory of the UI-side images (Designer part)

Scope: every image and HTML mockup under `docs/03-design/` (except `SCREEN-INVENTORY/`, `SCREEN-INVENTORY.md` and `STEAM-TRAY-1/`, which other sessions are editing), `docs/assets/brand/`, `docs/assets/images/`, the images used by `docs/09-user-guide/*.md` and `docs/README.md`, and the 6 images embedded in `docs/presentation/vuretro-reference-2026-12-23.docx`. The architecture figures in `docs/assets/diagrams/` are the TA's part of this item.

## 1. Method

- **Inventory:** `find` on the folders above (374 files: 352 PNG, 8 SVG, 14 HTML mockup sources). References searched in every `.md`, `.html` and `.sh` of the repository by exact path, by file stem in the item's own documents, and by folder (`real/after/`, `w3a-before/` and so on).
- **Classes:** A = shown by a living document a reader uses today (UI.md, README, a screen spec's design reference for a built or approved item, brand, the docx); B = historical record (before/after, round shots, review shots in `real/`, superseded or rejected options kept as history); C = referenced by nothing.
- **Renderers:** PNG opened directly (Read tool, whole image, at 100 % or in labelled contact sheets of 2 x 2 at about 60 %, then the suspicious ones re-opened at 100 % or cropped at 100 %); SVG rendered with `rsvg-convert` (librsvg); HTML mockups re-rendered with Google Chrome headless (`--headless=new --window-size=W,H --screenshot`, a throwaway profile in the session scratchpad) on the mockup file only, never the app. Before any fix each pipeline was checked to reproduce the committed PNG pixel for pixel (`magick compare -metric AE` = 0 on UI-09 `settings`, PLAY-LOCK-01 `home`, `library`, `list`, `menu`, STEAM-1 `confirm-remove`, `setup-intro`, PC-QUICKEXIT-1 `home`, `library-generic`).
- **Class B:** looked at as thumbnail sheets (7 per row, 300 px) per folder; decoded and non-blank checked for all 352 rasters (`magick` standard deviation; lowest are `UI-09/real/w3b-home-shell*.png`, which really are the near-empty W3b shell).

## 2. Inventory

### 2.1 Class A (151 files)

| Path | Class | Used by | Renderer | Verdict | Note |
|---|---|---|---|---|---|
| docs/assets/images/app-library.png | A | UI.md, README.md, docs/08-implementation/DEVELOPMENT.md, SCREEN-INVENTORY.md | PNG 100 % | re-shoot pending | 2026-12-07, old sidebar (no Home row, PC (Windows), Native games, Collections, App tiles, Add games). Caption in UI.md (DOCREF-UIMD-1) and now in README.md; DEVELOPMENT.md (Engineer's file) still says only "sample data" |
| docs/assets/images/app-welcome.png | A | UI.md, SCREEN-INVENTORY.md | PNG sheet | re-shoot pending | old sidebar; since UI-31 the first start shows Home's Welcome, so the picture should become Home's empty state |
| docs/assets/images/app-cores.png | A | UI.md, SCREEN-INVENTORY.md | PNG sheet | re-shoot pending | old sidebar |
| docs/assets/images/app-controls.png | A | UI.md, SCREEN-INVENTORY.md | PNG sheet | re-shoot pending | old sidebar |
| docs/assets/images/dock-badges.png | A | README.md | PNG 100 % | ok | 890 x 392, labels clear, alt text lists the ten badges |
| docs/assets/images/test-core.png | A | DEVELOPMENT.md | PNG | ok | 320 x 224, the fake core's native output; the square and bars match the caption |
| docs/assets/images/controls.svg | A | README.md | rsvg | fixed | the note "Amber keys … (top label = RetroPad, bottom = Neo Geo)" ran into "Arrows = D-pad / joystick" (overlapping text). Hand-written SVG (no generator): note split into two lines at 12 px. Keys checked against `default_keyboard(0)` in crates/controls: they match |
| docs/assets/images/architecture.svg | A | README.md, ARCHITECTURE.md | rsvg | ok (content: TA) | readable, no clipping; older dark style, not DIAGRAM-STYLE; ARCHITECTURE.md section 11 already lists its stale labels (TA) |
| docs/assets/images/game-flow.svg | A | ARCHITECTURE.md | rsvg | ok (content: TA) | readable; "linear resampling" is stale per ARCHITECTURE.md section 11 (TA) |
| docs/assets/images/rom-detection.svg | A | ARCHITECTURE.md | rsvg | ok (content: TA) | readable; matches `detect.rs` per ARCHITECTURE.md |
| docs/assets/brand/ (logo-mark.svg, logo-mark-1024.png, logo-mark-256.png, logo-horizontal.svg/.png, logo-horizontal-light.svg/.png, favicon.svg, favicon-64.png, favicon-16.png, appicon.png; 11 files) | A | README.md, docs/assets/brand/README.md | rsvg / PNG | ok | each checked on dark and light; horizontal logos have clear space on the right; favicon-16 is legible as intended at 16 px |
| docs/03-design/UI-09/mockup/sidebar-1280.png | A | UI-09 screen spec 2 | Chrome | fixed | the brand row overlapped the "Home screen" row ("vuretro" clipped at the top edge, rail "v" cut): the brand-scene rule `.brand{position:absolute;inset:0}` also hit the sidebar's `.sb .brand`. `mockup.html` fixed (`position:static` and friends on `.sb .brand`) and the state re-rendered; no layout or wording change |
| docs/03-design/UI-09/mockup/*.png except sidebar-1280 (50 files: blocked-1000x640, blocked-1280, brand-variants-1920, empty-1000x640, empty-1280, empty-1920, empty-640x400, empty-A/B/C-1920, empty-tab-1280, guides-1920, hero-bright-1920, hero-bright-noblur-1920, hero-noblur-1920, hero-thumb-1280, home-1000x640, home-1280, home-1920, home-640x400, home-more-hover-1280, home-mouse-hover-1280, home-moved-1280, home-play-focus-1280, loading-1280, loading-1920, longtitle-1280, menu-1000x640, menu-1280, menu-1920, menu-640x400, menu-windows-1280, never-1280, nocover-1280, notime-1280, reduced-noblur-1920, running-1280, search-1000x640, search-1280, search-none-1280, settings-1280, starting-1280, states-1920, tab-added-1280, tiles-1920, windows-1000x640, windows-1280, windows-1920, windows-B-1920, windows-C-1920) | A | UI-09 screen spec 2, 7, F-table | Chrome-made PNG, sheets | redraw pending | readable, no clipped text (menu-640x400 cuts its last row on purpose: the menu scrolls, V103). All drawn before UI-39 / UI-40 / UI-PCART (tile 216, floor 0.85, ring on the tile, no fixed frame, no dimmed neighbours, no System pill, generic Windows icon). A note above the state table now says so and that the numbers win; `settings-1280` now says the seventh tab is not built. Redrawing needs `mockup.html` brought to UI-39 geometry: a design task of its own |
| docs/03-design/UI-09/mockup.html | A | source of the above | Chrome | fixed | the `.sb .brand` rule above |
| docs/03-design/UI-40/mockup/*.png (15: sys-closed-1000x640, sys-closed-1280, sys-empty-1280, sys-filtered-1280, sys-filtered-focus-1280, sys-filtered-open-1000x640, sys-filtered-open-1280, sys-focus-1280, sys-hover-1280, sys-open-1280, sys-open-hover-1280, sys-search-1280, sys-search-none-1280, sys-worst-1000x640, sys-worst-open-1000x640) and mockup.html | A | UI-40 screen spec | PNG sheets | ok | at the UI-39 scale; menus and labels fit; the spec already notes the mockup does not shrink the label |
| docs/03-design/UI-32/mockup/drag-frames-1280.png | A | UI-32 screen-spec-drag 2, L1-L3 | PNG 100 % | redraw pending | content predates UI-39 (pitch 244, the enlarged tile travels in F2); serif fallback font for tile numbers and captions; caption lines touch the dashed dividers and the F3 caption sits under the ring. Note added to the spec's section 2. L1 still describes the pre-UI-39 behaviour: follow-up for the owner of UI-32 (not changed here) |
| docs/03-design/UI-32/mockup-drag.html | A | source | not re-rendered | redraw pending | same |
| docs/03-design/UI-03/mockup/rail-tooltip.png and mockup.html | A | UI-03 screen spec | PNG sheet | ok | option sheet; the chosen option A matches the built rail tooltip |
| docs/03-design/STEAM-1/mockup/data-steam.png | A | STEAM-1 screen spec | Chrome (render-mockup.sh flags) | fixed | the total-size patch read "23.4 GB in e Vuretro data folder" (the patch covered only "in", leaving the tail of the screenshot's "the"); the patch now carries the whole line; re-rendered at 1280 x 1000 |
| docs/03-design/STEAM-1/mockup.html | A | source | Chrome | fixed | the `.totpatch` text only |
| docs/03-design/STEAM-1/mockup/*.png except data-steam (17: confirm-remove, home-compact-wait, home-wait-signin, library-failed-signin, library-quickexit-steam, library-steam-menu, library-wait-signin, menu-open-steam, menu-setup, setup-failed, setup-intro, setup-narrow, setup-nospace, setup-ready, setup-signin, setup-working, wait-cards) | A | STEAM-1 screen spec, slice reviews | PNG sheets | ok | the red mono notes are deliberate spec annotations |
| docs/03-design/PC-QUICKEXIT-1/mockup/home-compact.png | A | PC-QUICKEXIT-1 screen spec | Chrome (render-mockup.sh flags) | fixed | the guide label "card bottom = Play top - 24u (501.2)" sat on the panel's "Save states 3"; moved into the empty gap between "…" and the panel; re-rendered at 1000 x 640 |
| docs/03-design/PC-QUICKEXIT-1/mockup.html | A | source | Chrome | fixed | the label position only |
| docs/03-design/PC-QUICKEXIT-1/mockup/ (home, library-generic, library-narrow, library-onlinefix, library-states, library-steam; 6) | A | PC-QUICKEXIT-1 screen spec | PNG sheets | ok | in home-compact the card covers the title block by design (it may grow over it), so the title's top half shows above the card; not changed (design) |
| docs/03-design/PLAY-LOCK-01/mockup/home.png, states.png | A | PLAY-LOCK-01 screen spec C1-C7 | Chrome | fixed | showed the Home case (a) as the "Playing" pill and the Home banner with a Stop button; the stakeholder's 2026-12-23 decision (4.4, CD-036) is "Stop game" and no button in the Home banner. `mockup.html` updated (a `.play.stop` style copied from `mockup-while-playing.html`, the Home banner's Stop removed, case (a) relabelled); both sheets re-rendered; `library`, `list`, `menu` re-render to 0 px difference. C5 caption updated |
| docs/03-design/PLAY-LOCK-01/mockup.html | A | source | Chrome | fixed | as above, with a dated comment in its header |
| docs/03-design/PLAY-LOCK-01/mockup/ (library, list, menu, while-playing-a, while-playing-b, while-playing-b-confirm, while-playing-b-library, while-playing-b-other, while-playing-before, while-playing-c; 10) and mockup-while-playing.html | A | PLAY-LOCK-01 screen spec | PNG sheets | ok | a and c are the rejected options and "before" is the reported state, each labelled in the picture; 11 px footnotes are small but are design notes, not UI text |
| docs/03-design/WIZ-ARCHIVE/mockup/requirements-states.png, other-states.png and mockup.html | A | WIZ-ARCHIVE screen spec | PNG, cropped at 100 % | ok | 1000 x 5100 and 1000 x 3850 strips; readable at 100 % |
| docs/03-design/SET-13/mockup/ (data, display, gameplay, help, shortcuts, sound) and mockup.html | A | SET-13 screen spec | PNG sheet | ok | the sidebar is a sketch (no Home row); the pictures are about the Settings page, which matches |
| docs/03-design/STO-18/mockup/ (data-confirm-clean, data-leftover, library-confirm-remove) and mockup.html | A | STO-18 screen spec, UI.md | PNG sheet | ok | |
| docs/03-design/SET-13/real/display.png | A | docx (Ch5, via the ch5 report) | PNG 100 % | re-shoot pending | the Settings page is right; the sidebar is old (no "Home screen" row, no fold button). Caption added in the ch5 report |
| docs/03-design/STEAM-1/real/steam-intro.png | A | docx (Ch5) | PNG 100 % | ok | 2026-12-22, current |
| docs/03-design/UI-03/real/after/rail-tip-hover.png | A | docx (Ch5), UI-03 screen spec | PNG 100 % | re-shoot pending | the tooltip is right; the rail has no "Home screen" row (shot before UI-09 W3b). Caption added in the ch5 report. Byte-identical to `sidebar-rail-tip-hover.png` in the same folder |

### 2.2 The docx (6 embedded images)

Extracted from `word/media` and matched by MD5 to repository files. The docx is generated by `scripts/docs-reference/build.sh` from the chapter reports; it was **not** rebuilt here (pandoc run left to the PM), so the three new captions reach the docx at its next rebuild.

| docx media | Repository file | Verdict |
|---|---|---|
| rId132 | docs/03-design/SCREEN-INVENTORY/real/home-open.png | re-shoot pending (predates UI-PCART: Windows tiles show the generic icon); caption added in the ch5 report; the file itself is in the SCREEN-INVENTORY folder (not edited, DOCREF-SCRINV-1) |
| rId135 | docs/03-design/SCREEN-INVENTORY/real/library-menu-normal.png | ok (2026-12-15; current Library and sidebar) |
| rId146 | docs/03-design/UI-03/real/after/rail-tip-hover.png | re-shoot pending (above) |
| rId153 | docs/03-design/SET-13/real/display.png | re-shoot pending (above) |
| rId162 | docs/03-design/STEAM-1/real/steam-intro.png | ok |
| rId166 | docs/03-design/PLAY-LOCK-01/mockup/while-playing-b.png | ok |

### 2.3 User-guide images (TA's folder)

`docs/09-user-guide/NETPLAY.md` uses 10 SVGs in `docs/assets/diagrams/` (netplay-big-picture, -frame-loop, -layers-app, -layers-runner, -phases, -rollback, -seats, -transport-layers, seq-netplay-connection, state-netplay-session). Rendered with rsvg and looked at whole at overview size: house style, no clipped text seen. Verdict and any fix are the TA's (generated from `.mjs`). Widths 1660 to 1700 px (frame-loop, layers-app, phases, transport-layers) scale down in a narrow column. `docs/README.md` has no image.

### 2.4 Class B (223 files, grouped)

All looked at in thumbnail sheets; all decode, none broken. Verdict for every row: **historical, keep**.

| Folder | Files | Used by | Note |
|---|---|---|---|
| docs/03-design/DES-17/mockup/ (fold-button, glyphs, placement) and mockup.html, mockup-edge.html, mockup-glyphs.html | 6 | DES-17 spec ("superseded", "rejected"), r1 handoff and test | fold-button.png is the r1 design and its right label is cut at the image edge; glyphs/placement show options the spec records as superseded or rejected |
| docs/03-design/DES-17/real/ (after, before, before-r3, -r5, -r6, tester-*) | 42 | DES-17 spec, Engineer handoffs r1-r7, Tester r1-r7 | round records |
| docs/03-design/UI-03/real/ (after except rail-tip-hover, before) | 15 | UI-03 spec, DES-17 r2 handoff, Tester UI-03 r1 | |
| docs/03-design/UI-06/real/ (before, after) | 4 | UI-06 spec 8 | |
| docs/03-design/UI-10/real/ (before, after, and 26 root shots of a full `--item UI-10` run) | 44 | UI-10 handoffs r1-r2, Tester UI-10 r1-r2 | the root shots (settings tabs, sidebar) are a full scenario run kept by the reports |
| docs/03-design/UI-09/real/ (w3a-before, w3a-after, w3b-*, w3c-*) | 31 | UI-09 spec 8, W3 handoffs and tests | w3b-home-shell(-rail) are near-empty on purpose (the shell step) |
| docs/03-design/SET-13/real/ except display | 6 | SET-13 spec 8 | |
| docs/03-design/STO-18/real/ | 3 | STO-18 spec 8 | |
| docs/03-design/STEAM-1/before/, real/ except steam-intro | 34 | STEAM-1 spec, render-mockup.sh (backgrounds), slice reviews | `before/` is also the mockups' background: keep |
| docs/03-design/PC-QUICKEXIT-1/before/, real/ | 38 | PC-QUICKEXIT-1 spec, render-mockup.sh, review and test reports | |

### 2.5 Class C

None. Every file is referenced at least by its folder in a spec or report. Weakest links (folder-level only, no file named): DES-17 `real/after/sidebar-expanded-short.png`, `sidebar-rail-hover.png`, `sidebar-rail-short-bar15.png`; UI-09 `real/w3c-*` (6); UI-10 `real/before|after/*` (18) and the 26 root shots. Listed, not deleted.

## 3. Re-shoot list (6 in scope, plus 2 outside the folders)

All need `npm run build` first (a separate step for the stakeholder to approve); the script writes into the repository. None was run here.

| # | Image | Command | Note |
|---|---|---|---|
| 1 | docs/assets/images/app-library.png | `node scripts/ui-shots.mjs --out docs/assets/images sidebar:expanded` | writes `sidebar-expanded.png` there: rename it to `app-library.png` (the Library with the expanded sidebar; whether the details panel is open as in the old shot was not checked) |
| 2 | docs/assets/images/app-welcome.png | no scenario exists | the Welcome is now Home's empty state; `home:cold` checks it but its picture is the last (fast start) state. The Engineer adds a scenario (for example `home:empty` on the mock's `#empty`), or the caption becomes a Home Welcome picture |
| 3 | docs/assets/images/app-cores.png | no scenario exists | the dev hash `#cores` exists; the Engineer adds a `cores` scenario |
| 4 | docs/assets/images/app-controls.png | no scenario exists | the dev hash `#controls` exists; the Engineer adds a `controls` scenario |
| 5 | docs/03-design/SET-13/real/display.png | `node scripts/ui-shots.mjs --item SET-13 settings:display` | same path |
| 6 | docs/03-design/UI-03/real/after/rail-tip-hover.png | `node scripts/ui-shots.mjs --out docs/03-design/UI-03/real/after sidebar:rail-tip-hover` | writes `sidebar-rail-tip-hover.png`; copy it over `rail-tip-hover.png` (or point the ch5 report at the new name) |
| 7 | docs/03-design/SCREEN-INVENTORY/real/home-open.png (outside: SCREEN-INVENTORY) | `node scripts/ui-shots.mjs --item SCREEN-INVENTORY home:open` | for DOCREF-SCRINV-1 and the docx |
| 8 | the missing Home screenshot for UI.md (outside: no file yet) | `node scripts/ui-shots.mjs --out docs/assets/images home:open` | writes `home-open.png` into the assets images folder; UI.md then links it |

After 5, 6 and 7, rebuild the docx with `scripts/docs-reference/build.sh`.

Redraws (not re-shoots; design work on a mockup source, then re-render): UI-09 `mockup.html` to UI-39/UI-40 geometry (50 PNGs); UI-32 `mockup-drag.html` to UI-39 drag rules and a loaded font (1 PNG).

## 4. Summary

| Class | Files | ok | fixed | re-shoot pending | redraw pending | historical | orphan |
|---|---|---|---|---|---|---|---|
| A | 151 | 84 | 10 (6 images, 4 sources) | 6 | 51 | | |
| B | 223 | | | | | 223 | |
| C | 0 | | | | | | 0 |
| Total | 374 | 84 | 10 | 6 | 51 | 223 | 0 |

Plus: the docx's 6 images (2 already counted in A, 1 is a PLAY-LOCK-01 mockup counted in A, 2 in SCREEN-INVENTORY: 1 re-shoot pending, 1 ok); 10 user-guide diagrams in the TA's folder (looked at, TA's verdict).

## 5. What was not verified

- Class A mockups were viewed mostly in 2 x 2 sheets at about 60 %; only the suspicious ones (UI-09 sidebar and menu-640x400, UI-32, STEAM-1 data-steam, PC-QUICKEXIT-1 home-compact, the docx images, the assets images) were viewed at 100 %. Small notes (10-11 px annotations) were not read word by word.
- Class B only as thumbnails: content was not compared with what each round claimed.
- SVGs were rendered with librsvg, not a browser; GitHub renders them in the browser with its own fonts, so text widths may differ slightly (controls.svg now leaves room).
- Whether the built UI today matches the mockups judged "ok" was not checked on the running app (no build, no app run); "ok" means clear, unclipped and consistent with the spec text.
- The docx was not rebuilt; the three new captions reach it at the next `build.sh` run.
- The re-shoot commands were derived from the scripts' code, not run.
