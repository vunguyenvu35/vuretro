---
id: SCREEN-UI-09
status: approved-for-build (revision 2, the user, 2026-12-08, CD-002); built, the Home screen (W3c) on main in a56c41a on 2026-12-09 (Tester PASS r3), the UI-39 numbers in 8e5dfb6 on 2026-12-11; not built, the seventh Settings tab "Home" (5.6, V72); the mockup PNGs are superseded (see the status note under the heading); status updated under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-23
author-role: designer
sources: docs/01-business-analysis/spec/ui-09-home.md (rev 4, 79 requirements, sections 10 and 14), docs/06-governance/decisions/CD-001.md, docs/03-design/UI.md, ui/src/app.css (tokens), ui/src/components/Library.svelte, Sidebar.svelte, SaveSlots.svelte, Welcome.svelte, PlayingBanner.svelte, ContextMenu.svelte, Icon.svelte, ui/src/lib/systems.js (formatAgo, formatPlaytime, colorOf), gamepadNav.js, settingsTabs.js, docs/03-design/UI-03/screen-spec.md (format and rail rules), src-tauri/tauri.conf.json (minimum window 1000 x 640)
links: UI-31, CD-007, UI-09 (docs/04-wbs/backlog.md), docs/01-business-analysis/spec/ui-09-home.md, mockup.html, mockup/*.png
---
Role: designer

> **Status note (2026-12-23, DOCREF-DSPEC-1).** Built: the Home screen (W3c) is on `main` in a56c41a (2026-12-09, Tester PASS r3) and the UI-39 numbers in 8e5dfb6 (2026-12-11); the sentence of the paragraph "Saved in ..." below that says the screen is not built is history. **Not built: the seventh Settings tab "Home" (5.6, V72, the copy row "Settings" in section 10).** Evidence: `SETTINGS_TABS` in `ui/src/lib/settingsTabs.js` (line 23) lists six tabs and `settingsTabs.test.js` (line 17) pins those six ids; `docs/03-design/UI.md` ("Home", "Settings") says the tab is not built and Settings keeps six tabs; the preference `vuretro.homeBlur` and its setter `setBlurSetting` exist in `ui/src/lib/motion.svelte.js`, but no component calls the setter, so the blur runs on Auto. Decision D5 itself (where the setting would live) is unchanged. **Superseded mockups:** the PNGs in `mockup/` were drawn before UI-39 at tile 216 and `u` 0.85, with a ring on the current tile (the Revision 4 note below; for example home-1920/1280/1000x640/640x400, home-moved, home-mouse-hover, states-1920, tiles-1920, windows-*, menu-*, search-*, blocked-*, loading-*); wherever they show a tile, the shelf or a Home px value they are superseded by the numbers of section 7 and by `docs/03-design/UI-39/screen-spec.md` (tile 184, floor 0.70, the fixed selection frame, VF1-VF19); the mockups of `docs/03-design/UI-40/` show the current scale. `mockup/settings-1280.png` shows the unbuilt tab. The images are not redrawn here: the redraw is DOCREF-REDRAW-1 (from the image audit DOCREF-IMAGES-1).

> **Revision 4 (2026-12-11, UI-39, CD-016): numbers recomputed.** Sections 3.1-3.4, 3.5 (last paragraph), 5.1, 5.3, 6 (narrow window), 7 (table and V1, V14-V19, V22, V25, V30, V50, V52, V73, V74, V99, V100, V109, V112), 15.1-15.5 and decisions D1 and D9 now carry the UI-39 values: floor 0.70, tile 184, pitch 212, shelf band 224, caption top `sy` + 320, title block bottom `sy` + 404, open band 440 at 1080p, and one fixed selection frame instead of the per-tile ring (criteria VF1-VF19 of `docs/03-design/UI-39/screen-spec.md`, which win on any conflict about the frame, the 78 % dimming and the drag). Recomputed by hand from UI-39 rev 6 section 6 (formula: design px x `u`); the Tester's run is the proof. Not recomputed and still old: the PNGs in `mockup/` and `real/` (drawn at tile 216, u 0.85; regenerate with the scripts after the build, the UI-40 mockup is drawn at the new scale), the revision-2 and 2b change tables (history), and sections 8 onward that quote no Home px.

# Screen spec: UI-09 Home (the console-style screen)

**Revision 3 (2026-12-09, UI-31, CD-007):** Home is the screen the app opens on; section 1 reworded, the first-screen frames and checks V107-V126 are section 16, the update toast on Home is 16.8 (V127-V138); the empty library row and the copy table now name Rescan and Try the demo. No layout, token or mockup changed.

## 0. Change note, revision 2 (2026-12-08): the shelf moves to the top

The user looked at revision 1 and asked for the order of their reference screen: top bar, then the shelf immediately under it, then a large open area where the hero shows through, then Play and "..." at the bottom left and the progress panel at the bottom right. Revision 1 had the shelf in the lower third.

| What moved | Revision 1 | Revision 2 | Why |
|---|---|---|---|
| Shelf | bottom third (ring top at y 502) | right under the top bar: ring top = top bar bottom + 24u (y 134 at 1080p) | the user's reference order |
| Title block (title, system, last played) | under the shelf near the bottom (y 774) | still right under the shelf, now at the top (y 406 in rev 2; y 374 since UI-39) | same rule, "title right under the shelf" |
| Open hero area | the top (y 110-502) | the middle band, between the title block and the buttons (y 490-898, 408 px at 1080p in rev 2; y 458-898, 440 px since UI-39) | the reference |
| Play and "..." | bottom left | unchanged | |
| Progress panel, pad hints | bottom right | unchanged | |
| Scrims | top .66 short, bottom .90 | top .64 solid down to 46 % of the height (bar, shelf and title live there), bottom .90 down to 26 % (buttons, panel, hints), the middle band is only dimmed; dim .42 to .32 so the open band shows more artwork | text must stay at 4.5:1 over a white picture at the new positions |
| Gradient hero | glow at 78 % x, 18 % y | glow at 72 % x, 58 % y (inside the open band) | the artwork shows where nothing else is |
| Caption max-width | window - 2 sx - 584u | unchanged (kept so a long title never reaches the panel at 1000 x 640) | |
| Running banner | centred under the top bar | left, 24u above the buttons (the top is now the shelf) | the old place is covered by the shelf |
| "..." menu | up to the safe top | up to the top bar bottom + 24u | the shelf is at the top |
| Empty-tab and "No games match" message | bottom | in place of the shelf, under the bar (top = bar bottom + 40u) | it takes the shelf's place |
| Focus ring of tiles | box-shadow transition with the scale | ring appears at once (no transition), only the scale animates | TA rule: only transform and opacity animate |

**Revision 2b (same pass): the Home background is designed from the Vuretro logo.** The old fallback (two plain radial glows) is replaced by a brand scene built from `docs/assets/brand/logo-mark.svg` (night violet `#1B1530` to `#0B0916`, magenta `#FF4F8B`, amber `#FFB93B`, mist `#F4F1FF`): see section 4.1. It is used when the focused game has no usable picture (always for a Windows game without a cover), for the empty library, for loading, and, tinted by the game's system colour, as the per-game fallback. Behind real artwork only a faint brand glow is added. It is static, needs no live blur, and is cheap (section 4.1). New: D14, D15 in section 9; V75 to V87.

**Revision 2c (2026-12-08): decision D16.** The user decided YES: the Windows system colour `#6ea8fe` applies to the Library tiles and the sidebar rail too, not only to Home (this extends D10). Effects: (1) `colorOf('windows')` is the single source for Home, Library and Sidebar; (2) **BA note:** `docs/01-business-analysis/spec/ui-09-home.md` R1 says "The Library, its sidebar and all its features are unchanged"; D16 is a required wording exception (the only visual change to the Library and the rail is the Windows system colour, nothing else; V94 checks that); the BA edits R1, the Designer does not; (3) **Tester note:** the Library `ui-shots` baseline for Windows games (grid tile, list row system cell, sidebar and rail icon) changes from grey `#8b93a7` to blue `#6ea8fe`; do not compare against the old baseline, compare against V88 to V95, and refresh the baseline only after PASS; other systems must be pixel-equal to the old baseline (V94). Contrast against the real backgrounds (computed, dark theme): tile gradient start `#23334e` 5.25:1 (grey was 4.42, below 4.5), rail/sidebar icon on `--surface` 7.75:1 (grey 6.09), on the active tint 5.73:1 (grey 4.71), on hover 7.40:1. All pass 4.5:1; the change improves every number. New criteria V88 to V95.

Not changed: D1 to D11, now approved by the user (2026-12-08, as recommended), tile, focus scale, anchoring (D2), type scale, tokens, every other state. Section 9 has the new rows D12 to D14 (the reference's info block, the TA's constraints). Criteria V1 to V72 were recomputed where positions changed; V73, V74 (layout) and V75 to V87 (brand backgrounds) were added: 87 in total.

Saved in `docs/03-design/UI-09/screen-spec.md`, with the mockup (`mockup.html` + `mockup/<state>-<size>.png`). Real-page screenshots (`real/<state>-<size>.png`, `node scripts/ui-shots.mjs`) do not exist yet (the screen is not built); section 8 is filled when they do. **Status: approved-for-build, revision 2: screen design approved by the user 2026-12-08 (D1-D15 and the final layout with the logo-based backgrounds).**

Nothing of any console vendor is used: no name, logo, icon, font, sound, artwork or wording. Only the layout idea (a row of tiles, a big picture behind, one Play button) is taken. All icons are drawn for vuretro in the style of `Icon.svelte` (20x20, 1.6 round strokes); all pictures in the mockup are generated by script (made-up games).

## 1. Purpose

A second, couch-style way to open a game: one full-window screen with a single row of tiles, a large blurred picture of the focused game behind, and one big Play (or Resume) button. It is driven by a gamepad, keyboard or mouse with no configuration. Goal (spec section 1): from a cold start of Home, "A" on the first tile, then "A" on Play, starts what you played last. Home is the screen the app opens on at every cold start, with its Welcome state when the library is empty (UI-31, CD-007, 2026-12-09; nothing is remembered, no "Start in" setting; the Library and its sidebar are one Esc / B or the "‹ Library" button away; section 16). **Superseded by CD-007:** the earlier sentence "The Library is unchanged and stays the start screen" (UI-09 Q1 = A) no longer applies; the Library itself (apart from D16) is still unchanged.

## 2. States

Sizes: `-1920` = 1920x1080 (a TV, safe margins), `-1280` = 1280x800 (the default window), `-1000x640` = the smallest window the app allows, `-640x400` = the Library at 200 % zoom (R63). Open `mockup.html#<state>` in a browser sized to the window to see the same thing; `mockup.html#m:<state>` writes the measured boxes into the page (the numbers in section 7 come from it).

**Redraw pending (DOCREF-IMAGES-1, 2026-12-23):** every Home PNG in this table was drawn before UI-39 and UI-40 (tile 216, `u` floor 0.85, a ring on the tile, no fixed selection frame, no dimmed neighbours, no "System: All" pill) and before UI-PCART (Windows tiles show the generic screen icon). Where a picture and the numbers of section 7, `docs/03-design/UI-39/screen-spec.md` or `docs/03-design/UI-40/screen-spec.md` differ, the numbers win. `sidebar-1280.png` was re-rendered on 2026-12-23 (its brand row overlapped the "Home screen" row in the old render; layout unchanged).

| State (file) | When | What differs |
|---|---|---|
| mockup/home-1920.png, home-1280.png, home-1000x640.png, home-640x400.png | first open, Games tab, a libretro game with 3 save states played 2 h ago, pad in use | the reference state (PNGs drawn before UI-39: tile 216, u 0.85, a ring on the tile; the numbers of section 7 win), top to bottom: bar, shelf with the selection frame on the current tile and a "Continue" chip, title block, open hero band, "Resume" and "..." (left), panel with the newest slot picture and pad hints (right) |
| mockup/guides-1920.png | same, with the 5 % safe area drawn | the dashed line is the safe area (96 x 54 px at 1920x1080) |
| mockup/home-moved-1280.png | focus moved to the 3rd tile (box art, portrait) | the shelf slid so the current tile stays at the left anchor; hero follows |
| mockup/home-mouse-hover-1280.png | mouse in use, pointer over a tile | no control rings, no hints; the selection frame stays; current tile still enlarged; hovered tile x1.04 + light outline |
| mockup/home-play-focus-1280.png, home-more-hover-1280.png | focus on Play / pointer over "..." | scale 1.04 + ring / lighter fill |
| mockup/states-1920.png | specimen sheet | tile rest / current / focus / hover / pressed; Play rest / hover / focus / pressed / unavailable / starting; "..." rest / hover / focus / open; tab selected / focus / hover; icon rest / focus |
| mockup/tiles-1920.png | specimen sheet | tile shapes: box art 0.7 and 1.4, 4:3 screenshot, portrait arcade frame, tiny handheld frame, no cover, Windows, loading, blocked, Continue, New |
| mockup/windows-1920.png, windows-1280.png, windows-1000x640.png | a Windows game, played, no cover | gradient hero in the Windows colour, placeholder tile, "Play Game", "about 2h", "No save states (the game saves by itself)", no thumbnail, panel 400 wide |
| mockup/never-1280.png | never played, libretro, cover, no slots | "Not played yet", panel shows only "No save states" (no play-time row), "New" chip |
| mockup/nocover-1280.png | libretro game with no cover, played, no time | placeholder tile and gradient hero, "No time recorded", "No save states" |
| mockup/notime-1280.png | played once, no play time, no slots | cover as a plain screenshot, same two empty lines |
| mockup/blocked-1280.png, blocked-1000x640.png | blocked game (BIOS missing) | "Unavailable" chip with lock, Play with lock and outline (disabled), the reason in the panel, hint "A" removed |
| mockup/longtitle-1280.png | 38-character title | title one line (ellipsis only beyond the caption width), slot without a picture in the panel (placeholder) |
| mockup/starting-1280.png | after Play was pressed | "Starting…", disabled, dimmed accent |
| mockup/running-1280.png | a game is running | "Playing <title> / Stop" banner on the left above the buttons, inside the safe area |
| mockup/menu-1920.png, menu-1280.png, menu-1000x640.png, menu-640x400.png | "..." open on a libretro game | veil, menu above the buttons (it covers the open band and may reach the shelf), first row focused, "..." shows the open state |
| mockup/menu-windows-1280.png | "..." open on a Windows game, Wine tools flyout | no "Play from the start" and no slots; "Set a cover…" offered; flyout right of the menu |
| mockup/search-1280.png, search-1000x640.png | typing "st" | field replaces the tab strip; the shelf is the result |
| mockup/search-none-1280.png | no match | "No games match", no shelf, no buttons |
| mockup/loading-1280.png | the overview is loading | 8 flat tiles of the final size at the top, two grey bars for the title block, no Play, no panel |
| mockup/empty-1280.png | new user, no games | Welcome content over a magenta/amber gradient, first button focused; top bar has only Library, settings, clock |
| mockup/empty-tab-1280.png | Favorites with none | message in place of the shelf; the tab strip stays |
| mockup/tab-added-1280.png | optional "Recently added" tab (R79) | fourth tab, only when the date-added data exists |
| mockup/hero-thumb-1280.png | no cover, a plausible slot picture | hero from the slot picture (pixelated source, blurred) |
| mockup/hero-bright-1920.png | worst case: a pure white 256x192 picture as hero | the contrast test picture (V45) |
| mockup/hero-noblur-1920.png, reduced-noblur-1920.png, hero-bright-noblur-1920.png | blur off (slow frames, reduced motion, setting Off) | flat dark stage, picture contained, pixelated, dim, centred (V47) |
| mockup/brand-variants-1920.png | specimen sheet | the three brand scenes A (logo mark + aurora), B (retro horizon grid), C (pixel dust), each default and tinted for Windows, SNES, Game Boy |
| mockup/empty-1280.png, empty-1000x640.png, empty-640x400.png (variant A), empty-A-1920.png, empty-B-1920.png, empty-C-1920.png | empty library, each variant | brand scene behind Welcome |
| mockup/windows-B-1920.png, windows-C-1920.png | a Windows game without cover, variants B and C (A is windows-1920.png) | tinted `#6ea8fe` scene behind the real layout |
| mockup/loading-1920.png | loading, 1920x1080 | brand scene, default tint |
| mockup/sidebar-1280.png | the Home entry | "Home screen" first row of the sidebar and of the rail, with the rail tooltip |
| mockup/settings-1280.png | the blur setting | a seventh Settings tab "Home" (not built: blur is automatic and Settings keeps six tabs, see `docs/03-design/UI.md`) |

Light theme: the app has only a dark theme (`color-scheme: dark`, no light tokens), so there is nothing to design or shoot in light; Home is a dark screen by purpose (a bright TV room). If a light theme is ever added, Home keeps its dark hero and only the Settings tab changes.

## 3. Layout (px)

### 3.1 The scale rule (one number, `--u`)

Every Home size is written as N design pixels at 1080p. The real size is N x `--u`. `--u` is set once on the Home root by script (CSS cannot divide two lengths):

`--u = clamp(floor, min(innerHeight / 1080, innerWidth / 1920), 2)` px, with `floor = 0.70` when the window is at least 1000 x 640, else `0.5` (UI-39, CD-016: was 0.85).

Why: a TV at 1080p must be exact (1.0); a desktop window (1280x800) is read at about 60 cm, so a floor of 0.70 (it was 0.85 until UI-39; the pure scale at 1280x800 would be 0.667, body 16.0 px) keeps body text at 16.8 px (1.29 times the app's 13 px) and the smallest text at 14 px (amended reading rule, CD-016 Q3: at 1920x1080 and above body is at least 24 px, in a smaller window body at least 16 px and the smallest text at least 14 px); the 0.5 floor exists only for the 200 % zoom case (R63), where 12 css px are 24 device px. A TV at 1440p or 4K scales up (max 2). Values at the four windows of section 2: 1.000 / 0.700 / 0.700 / 0.500.

Derived tokens (all on the Home root): `--sx = 5vw`, `--sy = 5vh` (safe margins, R74), `--ring = max(3px, 4u)`, `--gap = max(2px, 3u)`.

### 3.2 Regions (1920x1080, in design px; left edge `sx` = 96, top `sy` = 54)

```
y 54    [‹ Library | Games Recent Favorites ............ (search)(settings) 9:41]   top bar, 56 high
y 134   ┌───────┐ ┌─────┐ ┌─────┐ ┌─────┐ ┌─────┐ ┌─────┐ ┌─────┐ ┌─ ...fade         shelf band 224 (tiles 184, gap 28)
        │current│ │     │ │     │ │     │ │     │ │     │ │     │                   current x1.12 = 206, ring 7 out (frame)
y 358   └───────┘                                                                    (band bottom; ring bottom at y 356)
y 374   Starlight Racer                                                              title block, right under the shelf
y 426   SNES · Last played 2 h ago
y 458   ........................ open band: only the hero shows (440 high) ..........
y 774                                                         ┌ panel 560 x 196 ──────┐
y 898   [   Resume   ] (...)                                  │ [thumb 208x156] Play time 12h 40m
y 970   └ 280 x 72 ┘  72                                      └ Save states 3 ────────┘
y 994                                                           [A] Resume   [B] Back   hints, 32 high
y 1026  (safe bottom)
```

All left-aligned content (Back button, caption, Play) shares the left edge x = 96; the current tile's box is 9 right of it (8.96, so its ring is 2 inside the shelf's clip edge, UI-39 2.1). All right-aligned content (clock, panel, hints, right end of the shelf clip) shares x = 1824.

| Region | Size and position (design px) | Notes |
|---|---|---|
| Top bar | left `sx`, right `sx`, top `sy`, height 56 | one row, items centred vertically |
| Back button | 56 high, padding 0 20 0 12, radius 28; chevron 28 + label "Library" 24 | R4 (the visible way out); hover box is the full pill |
| Separator | 1 x 28, margin 0 16 | between Back and the tabs |
| Tabs | 56 high, padding 0 28, radius 28, gap 8; text 24 | selected: weight 700, fill `rgba(232,234,240,.14)`, 3 high accent underline inset 28 each side, 6 from the bottom |
| Right group | search 56 circle, settings 56 circle, gap 8; clock 24 text, margin-left 16, min-width 72, right aligned | order fixed (R41); clock is not focusable |
| Shelf viewport | left `sx`, width window - 2 sx, top = top bar bottom + 24, height 224 (20 + 184 + 20); the current tile's box top is 8.96 below it and its ring outer top 1.96 below it; the band bottom is 16 above the caption top | clips at both safe edges; right 48 fades to transparent (mask) |
| Tile | 184 x 184, radius 16, gap 28; layout left of the current tile = `sx` + 20, top = shelf top + 20 | see 3.3 |
| Caption | left `sx`, top `sy` + 320 (= shelf bottom + 16); title 40/48 Space Grotesk 700, info 24/32 | max-width = window - 2 sx - 584 |
| Actions | left `sx`, bottom `sy` + 56, height 72, gap 16 | Play 72 high, min-width 280, radius 36; "..." 72 circle |
| Progress panel | right `sx`, bottom = Play bottom (`sy` + 56); width 560 (400 without a thumbnail); padding 20 24; radius 20; gap 24 | thumbnail 208 x 156 (4:3), radius 12; rows gap 12, min-height 36, icon 28 |
| Pad hints | right `sx`, bottom `sy`, height 32, gap 32 | text 22; key box 32 square, radius 8, 2 outline |
| Open band | from the caption bottom (`sy` + 404) to the Play top (H - `sy` - 128): 440 at 1080p | nothing is placed here: the hero shows through. It is the only flexible part: it shrinks with the window (see section 6) |
| Running banner | left `sx`, bottom = `sy` + 152, max-width 760 | `PlayingBanner` content, same words, Home placement (R6); sits in the open band just above Play |

Vertical budget (design px): from `sy` down, top bar 56, gap 24, shelf band 224 (tiles and ring), gap 16, title block 84: they end 404 below `sy`. From the bottom up, hints 32 (at `sy`), gap 24, Play row 72: they start 128 above the bottom margin. The open band is what is left between them: 440 at 1920x1080, 347.6 at 1280x800, 203.6 at 1000x640 (the smallest window), 94 at 640x400 (V73, V74).

### 3.3 Tile: the choice (R70, DR-9, DR-12)

**Chosen: one fixed 184 x 184 (1:1) tile (216 until UI-39); the picture is contained (never cropped, never stretched) over a backdrop made from the same picture (cover-fit, blurred, darkened).** Screenshots (the default cover, DR-9) are scaled pixelated (`image-rendering: pixelated`), box art smooth (`auto`). The backdrop is a cached, pre-blurred small copy (R27), never a live `filter` per tile (nine tiles at once would cost too much on a weak GPU).

| Option | Result for the five shapes of R70 | Verdict |
|---|---|---|
| A. Square 184, contain over backdrop (chosen) | box art 0.7 uses 70 % of the width, 1.4 uses 71 % of the height, 4:3 screenshots 75 % of the height (bars 23 px each, filled by the backdrop), the 7:9 arcade frame 78 % of the width, the 160x144 handheld 100 % of the width at x1.35 | The user described the tiles as square (R9). The worst loss is 30 %, and the backdrop makes the bars look intentional. Uniform pitch (212) gives O(1) index to x for 1000+ games (R14) |
| B. 4:3 tile (the Library's) | box art 0.7 would use 52 % of the width (small, hard to read) | The Library crops (`object-fit: cover`); Home must not (R70) |
| C. Per-system shapes | each shape exact | Ragged row on the Games tab (all systems mixed), jumping pitch, and the shape of a game's art is unknown when the cover is a screenshot (the default). Rejected |

Focus scale **1.12** (inside the 1.08-1.15 default): it grows the tile by 11.04 px each side at 184; with ring 7 the outer edge is 18.04 px, and the gap is 28, so the neighbour clearance is 9.96 px (needs at least 4; V19 asks 8). 1.15 would leave 7.2 px (below the 8 px of V19, rejected). Tile radius 16 matches the 8 px of Library tiles scaled for 10 feet.

### 3.4 The shelf is focus-anchored

The current tile always sits at the left anchor (x = `sx`); Left/Right slides the track by one pitch (212u, 220 ms); tiles that pass the left edge are clipped there, the right end fades out. Reasons: (1) the current tile is always directly above the caption and Play, so "Down" and "Up" are plain geometry (`pickNext`, R18) and the eye never searches; (2) one caption under the current tile serves both R13 (title below the focused tile) and R36 (title block), so the title shows once (R40); (3) a 1000+ game shelf needs no scroll-into-view maths. Cost: the tiles before the current one are not visible; the hint is that Left works until the first tile. With the shelf at the top the current tile is also right under the top bar, so Up from the shelf reaches the tabs in one step; Down from the shelf crosses the open band to Play (R18), the focus jump is longer but still one key.

### 3.5 Type scale (design px at 1080p; real = x `--u`)

| Role | Size / line | Font | Where |
|---|---|---|---|
| Title | 40 / 48, 700 | Space Grotesk | caption title; Welcome title is 56 / 64 |
| Body | 24 / 32, 500 | Inter | info line, tabs, Back, clock, panel rows, menu rows, message text |
| Button | 28 / 1, 700 | Inter | Play; Welcome buttons 26 / 1, 600 |
| Small | 22 / 28 | Inter | pad hints, placeholder tile title (600) |
| Smallest | 20 | Inter, 700 for chips | chips ("Continue", "New", "Unavailable"), key letter in the hints, menu header and menu right-hand text |

Nothing on Home is smaller than 20 x `--u`. This is below the "24 px body" default only for secondary marks (chips, hints, menu header): 20 px at 1080p is 1.54 times the Library's 13 px and these carry no information that is not elsewhere (the chip text repeats nothing, the hints are labels of keys the user sees). Body is exactly 24 at 1080p and 16.8 px in the default window (smallest text 14 px; reading rule amended by CD-016 Q3, see 3.1).

## 4. Colours and tokens

Only `ui/src/app.css` variables, plus one new token.

| Token | Value | Use on Home |
|---|---|---|
| `--bg` #090b10 | hero dim and scrims; the 3u gap inside the focus ring; Unavailable chip fill |
| `--surface` #0f121a, `--surface-2` #131724 | panel (`rgba(15,18,26,.86)`), menu, flat loading tile, disabled Play |
| `--border` #1c2130 | panel and menu outline, separators |
| `--text` #e8eaf0 | primary text, selected tab, icons |
| `--muted` #8b93a7 | not used over the hero (6.4:1 on `--bg` but under 4.5:1 on a bright hero) |
| `--accent` #ffb347 | Play fill, focus ring, selected-tab underline, "Continue" chip, open "..." border |
| `--brand-magenta` #ff4f8b | "New" chip fill, empty-library gradient |
| `--bad` #ff7a7a | "Remove from library…" text (with the words, not colour alone) |
| `colorOf(system)` | placeholder tile gradient and icon, gradient hero |
| **NEW `--text-2` #c4cad8** | secondary text on the hero (info line, inactive tabs, hints, panel labels). Reason: `--muted` fails 4.5:1 over the worst-case hero; `--text-2` measures 6.0:1 or better there (V45) |

Derived (no new colours): "..." fill = `color-mix(in srgb, var(--text) 14%, var(--surface-2))`, hover 24 %; icon/tab hover fill and selected-tab fill `rgba(232,234,240,.14)`; placeholder tile = `linear-gradient(150deg, color-mix(system 34%, #0f121a), color-mix(system 8%, #090b10))`.

**Proposed addition to `systems.js` (Engineer): `windows: '#6ea8fe'`.** `colorOf('windows')` returns the fallback grey `#8b93a7`, which makes the Windows placeholder and gradient dull and lowers the icon contrast to 3.5:1 (the others measure 4.0-5.1). With `#6ea8fe` the icon measures 4.0:1 and the title 8.0:1 (computed).

Hero layers (bottom to top), all static, no per-frame work:

| Layer | Value |
|---|---|
| Picture | `background-size: cover`, `transform: scale(1.12)` (so the blur never shows a transparent edge), `filter: blur(32u)` |
| Dim | `rgba(9,11,16,.32)` over the whole window |
| Top scrim | `rgba(9,11,16,.64)` from 0 down to 46 % of the height (it holds the bar, the shelf and the title block), to 0 at 62 % |
| Bottom scrim | `rgba(9,11,16,.90)` from the bottom up to 26 % of the height (Play, panel, hints), to 0 at 52 % |
| Fallback scene (R24) | the brand scene of 4.1 in place of the picture; no text; dim off, light scrims (4.1) |
| Brand glow behind real artwork | two faint radial glows above the scrims: `rgba(255,79,139,.14)` at 6 % x, 104 % y (55 % x 45 %) and `rgba(255,185,59,.09)` at 98 % x, 104 % y (45 % x 40 %); `transparent` at 70 %; they sit at the bottom corners, behind Play and the panel, and never over the middle band |
| Blur off (R28, R29, R53, R73) | picture hidden; instead a stage image: contained, centred, `image-rendering: pixelated` for screenshots, `width = min(100 %, 4 x natural width)`, `opacity .5`, edges feathered by `radial-gradient(closest-side, #000 55%, transparent)`; the dim and both scrims stay; no `filter` anywhere. This is the flat, cheap look the TA's slow-frame rule drops to |

### 4.1 Brand backgrounds (designed from the logo)

The logo (`docs/assets/brand/README.md`): the V of the Vu family turned 90 degrees into a play button; two round-capped strokes, magenta on top and amber below, meeting in a flat seam at the tip; a white (mist) rounded block like a cartridge. Night violet tile `#1B1530` to `#0B0916`. Brand rules: flat strokes (no gradient or glow on the mark), not rotated, not outlined, arm colours not swapped.

**One scene, three variants, one rule for tinting.** Every variant is static art made of flat shapes and CSS/SVG gradients, drawn once and composited as a layer: no `filter`, no `backdrop-filter`, no live blur, no canvas work, no raster file, no network. Layers (bottom to top): night gradient `linear-gradient(180deg, #1B1530, #0B0916)`; aurora (three radial glows of the two tint colours); the variant's motif; a vignette `radial-gradient(120% 100% at 50% 52%, transparent 52%, rgba(5,4,12,.60) 100%)` that darkens the corners toward the UI areas. Tint colours: default `t1` = `#FF4F8B`, `t2` = `#FFB93B`; for a game `t1` = `colorOf(system)` and `t2` = `color-mix(in srgb, t1 45%, #F4F1FF)` (a light tone of the same hue). The tile placeholder and the hero therefore share the system colour, so the tile and its hero look related; the system icon and the title stay as designed.

| Variant | Motif | Look | Markup size (mockup, measured) | Verdict |
|---|---|---|---|---|
| A. Logo mark + aurora | the mark, oversized (x1.5 of its 1024 box on a 1600 x 900 canvas, centre at x 1230, y 480), cropped by the window, flat arm colours, group opacity .15, with a soft mist light behind it (`#F4F1FF` .10 radial) | calm, recognisably the logo, lets the cover colours of the tiles stand out | 1.1 KB | **recommended**: the most direct use of the logo, the cheapest, and the shape (a play chevron) points at the Play button area |
| B. Retro horizon grid | a striped sun (t2 to t1) on a horizon at 58 % of the height and a perspective grid below it (t1 lines, 2 px, opacity .42), fading to night | the strongest retro mood, but a big bright sun competes with the shelf row and reads as a generic synthwave poster, not as the logo | 3.4 KB | a good alternative for a later theme |
| C. Pixel dust | about 170 square pixels (8, 16, 24 on a 16 grid) in t1, t2 and mist, opacity .1-.4, denser toward the right | quiet and playful, pixel motif from the logo block, but the busiest under text (worst text-2 contrast 5.5:1) | 15.3 KB as generated (over the budget: cut to 90 squares, about 8 KB) | acceptable; needs trimming |

**Asset format and budget.** The scene is drawn by an inline SVG plus CSS gradients in a small component (`HomeScene.svelte`, name for the Engineer): no new binary file. The path data of the mark is copied verbatim from `docs/assets/brand/logo-mark.svg` (two polylines, the clip at the seam, the block rectangle), so it is a **new bundled source (ours, same licence as the logo), derived from the logo; the origin is written in the handoff (R66)**. Budget: at most 12 KB of markup per variant (the recommended A: 1.1 KB), no raster image, no font, no request. It is rasterised once by the webview and stays a static layer; the cross-fade with the hero picture is an `opacity` transition (V46) and nothing else. If banding appears on 8-bit panels, a 1 % noise tile (a 64 px PNG under 2 KB) may be added; not needed in the mockup.

**Motion.** None by default: nothing animates while idle (R56). There is no ambient drift. If one is ever wanted it must be optional, slower than 40 s per cycle, `transform` only, and off under `prefers-reduced-motion`; it is not part of this design.

**Light touch behind real artwork.** Only the faint bottom-corner glow of the hero table above (V86), above the scrims, away from the middle band, so the picture is untouched; it adds under 1 % to the luminance behind the buttons (white test: text-2 10.25:1 at the Play row, was 10.39).

**Scrims over the brand scene.** The scene is dark by itself, so it uses lighter scrims than a picture: no dim layer, top scrim `rgba(9,11,16,.28)` from 0 to 46 % of the height (0 at 62 %), bottom scrim `rgba(9,11,16,.50)` from the bottom to 26 % (0 at 52 %). Contrast sample of `--text-2` next to the text at 1920x1080: A 8.1:1 or better at the top bar, title block, info row, Play row and hints; B 9.7:1 or better; C 6.5:1 or better (worst 5.5:1 with the lightest tints, `#ffd24d`, `#c2c8d6`). Tile placeholder: a small copy of the mark (170u, right -34u, bottom -40u, opacity .09, colour = the system colour) sits under the icon and the title.

**Brand-rule note (D15).** The brand README forbids recolouring the mark; the tinted scenes recolour it at 15 % opacity as a background texture, not as a logo. Section 9 asks.

Worst-case numbers (a pure white 256x192 picture as hero, blur on, sampled next to the text, mockup at 1920x1080): background luminance 0.063 around the top bar, the shelf gaps and the title block (text 7.7:1, text-2 5.65:1), 0.012 around Play, the panel and the hints (text 14.2:1, text-2 10.4:1). The open band is the brightest part (luminance 0.136) and holds no text. The 4.5:1 line is met at the new positions; the margin (5.65 against 4.5) is smaller at the top than before because the title block now lives in the scrim that starts to fade at 46 % of the height, so the top scrim must not be thinned. Sampled gap between shelf tiles: luminance 0.096 (the ring is 4.3:1 against it).

Computed contrast of fixed pairs (WCAG): Play text #090b10 on #ffb347 = 11.05; "New" chip text on magenta = 6.32; menu text on `--surface-2` = 14.85, `--text-2` = 10.88; "Remove" `--bad` on `--surface-2` = 7.07; ring `--accent` against its inner gap `--bg` = 11.05; placeholder title on the gradient = 6.5-8.9 and icon = 4.0-5.1 for the 10 system colours checked (3.5 for the grey default, hence the `windows` proposal). Disabled menu rows use `--faint` (4.24 on `--surface-2`; disabled text is exempt from WCAG, and still readable).

## 5. Keyboard, focus, pointer

### 5.1 Focus ring (one rule for everything)

Ring = `box-shadow: 0 0 0 var(--gap) var(--bg), 0 0 0 calc(var(--gap) + var(--ring)) var(--accent)`: a 3u dark gap, then a 4u accent line (at least 2 and 3 device px). The dark gap guarantees 11:1 on the inside; the outside neighbour is the dimmed hero (at least 4.3:1 even over the white worst case). For a scaled element the spread is divided by the scale so the ring is the same size everywhere. Shown on `:focus-visible` and when `data-input="pad"` (the existing rule in `app.css`); for controls. The selected tile is marked by ONE fixed selection frame at the shelf's left slot, drawn with this same ring, always shown with any input and when the window is blurred (UI-39 2.1, VF1, VF2; this replaces the per-tile ring and the "no ring with the mouse" rule); a tile has no ring of its own. The ring is never the only cue on the tile (it is enlarged and the other tiles are 78 % bright) or on Play (x1.04).

### 5.2 Order and paths (R16-R21, R47, R78)

Roving tabindex: only the current tile is a tab stop; only the selected tab is a tab stop. Tab order: Back, selected tab, Search, Settings, current tile, Play, "...".

| From | Key (pad / keyboard) | To |
|---|---|---|
| shelf | Left / Right | previous / next tile (no wrap; at the ends nothing moves, no error) |
| shelf | shoulder buttons / PageUp, PageDown | 10 tiles, stopping at the ends; Home / End = first / last tile |
| shelf | Down | Play |
| shelf | Up | the selected tab |
| shelf | A / Enter / Space | Play (same as the Play button; one press) |
| Play | Right / Left | "..." / Play |
| Play, "..." | Up | the current tile |
| top bar | Left / Right | Back, tabs, Search, Settings in that order (tabs move focus without choosing) |
| top bar | Down (from any item) | the current tile |
| tab | A / Enter | choose the tab; focus goes to the first tile (R42) |
| Search icon | A (pad) | opens the Library search (R43); mouse and keyboard: the filter field on Home takes the focus; `/` also |
| Back / Esc / B | | menu or search open: closes it first; else the Library. Focus returns to the control that opened the thing (R19) |
| "..." | A | opens the menu; the first row takes the focus; Up/Down move; Right or A on "Wine tools" opens the flyout, Left or B closes only the flyout; B closes the menu and focus returns to "..." |
| empty library | | focus on "Import ROMs…" (R35) |

Remembered per session (R78): last tile and tab; after Settings or the Library, focus returns to the same tile (or its neighbour if it is gone).

### 5.3 Pointer (R49, the click rule chosen here)

One rule: **a click on a tile makes it current (the shelf slides); a click on the tile that is already current plays it.** So a double-click anywhere on a tile plays it (the first click makes it current, the second lands on the current one), as in the Library. Hover on a non-current tile only shows x1.04 and a 2 px light outline; it never moves the focus or the current tile. Right-click on a tile opens the menu for that game (it also makes it current). The wheel and a horizontal swipe move the current tile by one tile per 60 px of accumulated delta (the same as Left/Right). Clicking Play, "...", the tabs and the icons works as usual. `data-input="mouse"` hides the hints and the controls' rings; the selection frame stays (VF1).

Dragging the shelf with the mouse (UI-32) extends R49, D2 and 5.3: see docs/03-design/UI-32/screen-spec-drag.md (checks VD1 to VD43; it refines V16, V28, V29 and V52 while a drag is on; UI-39 changes its pitch to 212u and its rubber band to 106u).

### 5.4 Pad hints (R52, R67)

`A Play` (`A Resume` when the button says Resume, `A Select` inside a menu or the empty library, no "A" while the game is blocked), and `B Back`. Neutral: a square outlined key box with the letter in the mono font, then the word. Shown while the last input was the pad, hidden on the first mouse move or key press (150 ms fade). No vendor glyph shape, colour or `PsGlyph`.

### 5.5 Motion (R26, R53-R56; all inside the 150-250 ms default)

| Motion | Duration / easing | Reduced motion |
|---|---|---|
| Tile scale (current changes) | 200 ms, `cubic-bezier(.2,.8,.2,1)`; the ring is not animated (it appears with the focus, TA: only transform and opacity animate) | no animation, the tile is just larger |
| Shelf slide | 220 ms, same easing | none (instant) |
| Hero cross-fade (two stacked layers) | 200 ms linear; only the picture where focus rests (the key-held skipping of R26) | instant swap; blur off |
| Press feedback (Play, "...", tab, icon) | 150 ms | none |
| Menu appear | 160 ms fade + 8 px rise; closes instantly | none |
| Pad hints fade | 150 ms | none |

Animations never block or queue input: a new key press retargets the running transition. No idle animation: the loading tiles are flat (no shimmer), "Starting…" is a text change (no spinner), the only timer is the clock minute (R56). Blur: on by default (Auto); off for reduced motion or slow frames, or by the Settings choice (R28, R29); the off look is the "blur off" row above.

### 5.6 Settings: where the blur setting goes (R29)

**Not built (2026-12-23, DOCREF-DSPEC-1):** Settings has six tabs in the built app (`ui/src/lib/settingsTabs.js` line 23, pinned by `settingsTabs.test.js` line 17; `docs/03-design/UI.md` "Settings"); `setBlurSetting` in `ui/src/lib/motion.svelte.js` has no caller in a component, so the blur runs on Auto. The design below (D5) is kept unchanged as decided; it applies if the tab is ever built.

A seventh tab **Home** at the end of the Settings tab strip (after Help), kind `app` (like Data, Shortcuts, Help): no scope bar, no "Saved" pill, no "Reset". One card: "Home background blur", a three-option segmented control `Auto` (default) / `On` / `Off` (a `radiogroup`), one sentence of explanation. Applies on Home at once (mockup/settings-1280.png). It is a tab and not a group inside Display because Display is a game-settings tab with the scope bar ("Applies to: all games / a system / a game"), and an app preference under it would read as a per-game setting and be wiped by its Reset. Section 9 asks the user.

### 5.7 The way in (R2)

A row **Home screen** (icon: a screen with two small tiles, drawn for the app) is the first row of the sidebar, above the Library group, with the existing 1 px hairline under it; in the rail it is the first row, icon only, on the centre line (x 32), with the UI-05 tooltip "Home screen · ⌘⇧H" (Ctrl+Shift+H elsewhere). A menu item "Home screen" in the app menu; shortcut `⌘/Ctrl + ⇧ + H` (to be listed in Settings > Shortcuts; the Engineer checks it is free, `⌘H` itself is "Hide" on macOS and is not used).

## 6. Empty, error and long-content cases

| Case | What shows | Why |
|---|---|---|
| Cold start, library with games (R7, R16, section 16) | Home is the first and only frame: the reference state of section 2 with the ring on the first tile (the game to continue) and the hero showing it; no Library, no sidebar before it | the goal in section 1 |
| Cold start, empty library (R80, 16.2) | the next row, as the very first screen | no exception that opens the Library |
| No games at all (R35) | no tabs, no search, no shelf, no Play, no panel; the Welcome words (reused strings, section 10) in a 56 title and a 24 paragraph, three pill buttons of 72 high, the first focused; top bar: Back, settings, clock; hero = the brand scene in its default colours (variant A: the oversized mark and the magenta/amber aurora) | nothing to filter, so nothing to show |
| A tab with no games | the tab strip stays; in place of the shelf, right under the bar: a 40 title and a 24 line (section 10); no caption, no Play, no panel | R35 |
| No match (R43) | field with the query; "No games match"; Esc clears | |
| Loading (R77) | 8 flat `--surface-2` tiles of the final size (184), two grey bars (420 x 40 and 300 x 24, radius 8) in the title block; no Play, no panel; keys work; when the data arrives the first tile grows in place (same layout box, no jump) | no blocking "Loading…" |
| No cover (R12, R24) | the same tile with a gradient, a faint copy of the logo mark, the system icon (60) and the title (22, 2 lines); the hero is the brand scene tinted by the system colour (4.1) | normal for Windows |
| Cover still loading | the placeholder above; the picture replaces it in the same box | no jump |
| Windows game (DR-2, DR-5, DR-8) | brand-scene hero tinted `#6ea8fe`, placeholder tile, label "Play Game", time "about 2h", "No save states (the game saves by itself)", panel without a thumbnail (400 wide), menu without slots and with "Set a cover…" | |
| Never played (R38) | info line "<System> · Not played yet"; no play-time row; only the save-state line | one place for the fact |
| Played, no time (DR-3) | "No time recorded" (muted, with the clock icon) | |
| Blocked (R11) | tile chip with lock + "Unavailable"; Play shows the lock, is outlined, disabled; panel starts with a lock row "Unavailable" and the reason text (wraps); no "A" hint | text and icon, not colour |
| Starting (R75) | "Starting…", disabled, accent mixed 42 % into `--surface-2`; no second launch | |
| Game running (R6, R71) | banner in the open band above Play (left, 20 radius): "Playing <title>", the stop keys, "Stop"; Home values unchanged | inside the safe area, not at the old bottom-right 20 px, and not over the shelf |
| Long title (R13) | one line, ellipsis beyond (window - 2 sx - 584); full title is the tile's accessible name | |
| Many slots | the menu shows every slot; it scrolls (thin scrollbar) when taller than the space between the top bar bottom + 24u and the buttons | |
| Slot picture black or missing | the panel thumbnail becomes a flat box with the stack icon (same plausibility rule as the hero, R22); with zero slots there is no thumbnail and the panel is 400 wide | a black rectangle reads as a bug |
| Narrow window 1000x640 | `--u` 0.70; the three bands (bar + shelf + title block at the top, Play row and panel at the bottom) keep their order; the open hero band shrinks from 440 to 203.6 px and is the only thing that gives; panel (392) stays clear of Play and "..." (250 px apart) | nothing is hidden |
| 200 % zoom (640x400) | `--u` 0.5; same order, the open band is 94 px; text 12 css px = 24 device px; the shelf shows 5 tiles and a cut sixth | R63 |
| Weak machine | blur off automatically (R28); the stage look; no setting to touch | |

## 7. How it is checked: measurable criteria

Method for the Tester. Open the built UI (or the real app) at each window size of the table, put Home in the named state, read boxes with `getBoundingClientRect()` (current tile: the transformed box), computed styles and the `--u` custom property, and take a PNG for the contrast samples. **Contrast sample** = the maximum luminance in a 40 x 20 px box of background next to the text (the text pixels excluded), then WCAG contrast of the text colour against it. Tolerance is +/- 1 px unless stated (+/- 2 px for text widths: the mockup used the system font; Inter and Space Grotesk may differ by a few px in width, never in height). `u` = `--u`. All values are written "design px x u"; the table below gives the real px at the four windows (recomputed by formula in rev 4 from UI-39 rev 6 section 6; the mockup PNGs predate UI-39).

| Quantity | 1920x1080 | 1280x800 | 1000x640 | 640x400 |
|---|---|---|---|---|
| `--u` | 1.000 | 0.700 | 0.700 | 0.500 |
| safe x / safe y | 96 / 54 | 64 / 40 | 50 / 32 | 32 / 20 |
| top bar height; Back, icons, tabs height | 56 | 39.2 | 39.2 | 28 |
| tile edge (layout) | 184 | 128.8 | 128.8 | 92 |
| tile pitch (neighbour left to left) | 212 | 148.4 | 148.4 | 106 |
| current tile box (x1.12) | 206.1 | 144.3 | 144.3 | 103.0 |
| current tile box left (`sx` + 8.96u) | 105.0 | 70.3 | 56.3 | 36.5 |
| shelf viewport top (`sy` + 80u; the current tile box top is 8.96u below it) | 134 | 96 | 88 | 60 |
| current tile box top (shelf top + 8.96u) | 143.0 | 102.3 | 94.3 | 64.5 |
| title block top (title box top = `sy` + 320u) | 374 | 264 | 256 | 180 |
| title block bottom (info box bottom = `sy` + 404u) | 458 | 322.8 | 314.8 | 222 |
| open band height (Play top - title block bottom) | 440 | 347.6 | 203.6 | 94 |
| Play top / height / width | 898 / 72 / 280 | 670.4 / 50.4 / 196 | 518.4 / 50.4 / 196 | 316 / 36 / 140 |
| "..." left (Play right + 16u) | 392 | 271.2 | 257.2 | 180 |
| panel with thumbnail: left / width / height | 1264 / 560 / 196 | 824 / 392 / 137.2 | 558 / 392 / 137.2 | 328 / 280 / 98 |
| panel thumbnail | 208 x 156 | 145.6 x 109.2 | 145.6 x 109.2 | 104 x 78 |
| hints top / height | 994 / 32 | 737.6 / 22.4 | 585.6 / 22.4 | 364 / 16 |
| font: title / body / Play / hints / chip | 40 / 24 / 28 / 22 / 20 | 28 / 16.8 / 19.6 / 15.4 / 14 | same as 1280x800 | 20 / 12 / 14 / 11 / 10 |

(The 1000x640 and 1280x800 windows share `--u` and therefore all sizes; only the positions from the right and the bottom differ. At 1000x640 the panel's top, 431.6, is now below the title block's bottom, 314.8, so the two never share a row at any window; the title block is still capped at `width - 2 sx - 584u`.)

### 7.1 Window, margins, hero

- **V1** Home root, property `--u`: the four values above, +/- 0.01. Rule: floor 0.70 if width >= 1000 and height >= 640, else 0.5; clamp max 2.
- **V2** Back button box left: `0.05 x width`, +/- 1. Clock right, panel right, hints right: `width - 0.05 x width`, +/- 1.
- **V3** Top bar top: `0.05 x height`, +/- 1. Hints bottom: `height - 0.05 x height`, +/- 1 (at all four windows).
- **V4** No button, tab, input or menu row has a box edge closer to any window edge than the safe margin minus 1 px. Exceptions: unfocused tiles inside the shelf's right fade zone; the focus ring of the current tile at 640x400 (3 px minimum ring, +/- 2 px).
- **V5** Hero box: 0, 0, width, height, +/- 0 (reaches all four edges; R3).
- **V6** No sidebar on Home: the element at point (2, height / 2) is the hero (or its layers), not a sidebar.

### 7.2 Top bar

- **V7** Top bar box: left = safe x, right = width - safe x, top = safe y, height = 56u, +/- 1.
- **V8** Back button: height 56u, left = safe x, font 24u +/- 0.5, label text "Library", accessible name "Back to the Library"; its hover box equals its visible pill (no smaller hit area).
- **V9** Separator: width 1, height 28u, horizontal margin 16u each side (8u each side below 1280 css px wide, 15.1), +/- 1.
- **V10** (amended, section 15.1) Each tab: height 56u, one line (label `white-space: nowrap`); box width = text width + 2 x tab padding, +/- 2, where the tab padding is 28u when the window is at least 1280 css px wide and 16u below 1280 (narrow bar); gap between tabs 8u; font 24u; exactly one tab has `aria-selected="true"`, weight 700, fill alpha .14 (+/- .02), underline 3u high (+/- 1), inset = the tab padding each side (28u from 1280 css px wide, 16u below) so the underline is as wide as the label (+/- 1), bottom offset 6u (+/- 1). (r2: below 1280 the old fixed 28u left the underline 24u shorter than the label; at 1280 and above nothing changes.)
- **V11** (amended, 15.1) Right group order, left to right: Search, Settings, clock. Search and Settings boxes 56u square (+/- 1) at every window, never narrower (`flex: none`), gap 8u; the clock is one line (`white-space: nowrap`, box height at most 32u + 1), `flex: none`, its box width = its text width (min-width 72u only at 1280 or wider); clock margin-left 16u; clock right edge = width - safe x.
- **V12** The vertical centres of Back, every tab, Search, Settings and the clock are equal to the bar centre, +/- 1.
- **V13** The bar holds only: Back, 3 tabs (4 with "Recently added"), Search, Settings, clock. No element for an avatar, news or a feed (R41); the clock is not a tab stop (`tabindex` absent, not a button).

### 7.3 Shelf and tiles

- **V14** Every tile layout box: 184u x 184u, +/- 1; width = height, +/- 0.5; all tiles identical, +/- 0.5, in one row (equal top, +/- 0.5).
- **V15** Pitch between neighbouring non-current tiles' left edges: 212u, +/- 1 (gap 28u).
- **V16** Exactly one tile has transform scale 1.12 (+/- 0.005; box 206.1u +/- 1). No other tile has scale above 1.04. Moving the focus moves the enlargement; two tiles are never enlarged together (R13).
- **V17** Current tile box left = safe x + 8.96u, +/- 1 (so the ring's outer left edge = safe x + 1.96u, +/- 1, inside the shelf's clip edge); current tile box top = shelf viewport top + 8.96u, +/- 1, where the viewport top = top bar bottom + 24u (134 / 96 / 88 / 60 at the four windows; box top 143.0 / 102.3 / 94.3 / 64.5). The same box is the selection frame's box (VF12).
- **V18** Ring bottom of the current tile (box bottom + 7u) is 17.96u above the title box top, +/- 1 (the band bottom is 16u above it; the title block is right under the shelf).
- **V19** Clear space between the ring's outer edge of the current tile and the next tile's edge: 9.96u (about 10u), pass if at least 8u and never below 4 px (VF5).
- **V20** Shelf viewport: left = safe x, right = width - safe x, +/- 1; a tile past the right edge is not painted beyond it (the element at (width - safe x + 4, tile row centre) is not a tile).
- **V21** The last 48u of the shelf viewport is masked from opaque to transparent (computed `mask-image` is a gradient, stop at `100% - 48u`, +/- 2). With 1000+ games the shelf's DOM has at most the visible tiles plus a buffer (R14; Read).
- **V22** Picture containment, for each of five test pictures (0.7, 1.4, 4:3, 7:9, 160x144): the rendered picture box lies inside the tile box on all four sides; its aspect ratio equals the file's, +/- 0.01 (not stretched); it is centred, +/- 1; width for 0.7 = 0.7 x 184u (+/- 2), height for 1.4 = 184u / 1.4 (+/- 2). No side of the picture is cut (its box is complete).
- **V23** Rendering: a screenshot-kind picture has `image-rendering: pixelated`; a box-art-kind picture has `auto`. The backdrop of the same picture is present on every picture tile, and its mean luminance is at most 0.6 x that of the picture (sample the bars in a 0.7 box art).
- **V24** Placeholder tile (no cover): gradient start (top-left corner sample) within 6 per channel of `color-mix(system 34%, #0f121a)`; system icon 60u (+/- 2) centred horizontally +/- 1; title 22u, weight 600, centred, at most 2 lines (clamp), colour `--text`.
- **V25** Loading tile: size 184u; fill `#131724` +/- 2 per channel; no text node; `getAnimations().length` = 0; two screenshots 1 s apart are identical.
- **V26** No jump: the box (x, y, w, h) of a tile before and after its cover arrives (or the overview loads) is identical, +/- 0.5.
- **V27** Chips: "Continue" and "New": height 30u, font 20u weight 700, offset 12u from the tile's top and left (+/- 1), "Continue" fill `#ffb347`, "New" fill `#ff4f8b`, text `#090b10`. "Unavailable": 12u from the left and bottom (+/- 1), contains a lock icon (20u) and the text, outline 1.5 px `--text-2`. "Continue" exists only on the first tile of the Games tab, when `last_played` > 0 and the game is not blocked (R79).
- **V28** Hover on a non-current tile: scale 1.04 (+/- 0.005) and a 2 px outline `rgba(232,234,240,.72)`; `document.activeElement` and the current tile do not change (R49).
- **V29** Pressed tile: scale = 0.97 x its resting scale (+/- 0.01), brightness 0.85 (+/- 0.03). Clarification (UI-32, the Designer): "resting scale" is the scale in force, hover included: a pressed non-current tile under the pointer is 0.97 x 1.04 = 1.009; the current tile is 0.97 x 1.12.

### 7.4 Title block, actions, panel, hints

- **V30** Caption box: left = safe x, +/- 1; title box top = `safe y + 320u`, +/- 1 (374 / 264 / 256 / 180); title font 40u, line 48u, weight 700, family Space Grotesk; info font 24u, line 32u, 4u below the title; both on one line each (`white-space: nowrap`, `text-overflow: ellipsis`); caption max-width = `width - 2 safe x - 584u`, +/- 2.
- **V31** Info line text matches `^<System name> · (Last played (just now|\d+ min ago|\d+ h ago|\d+ d ago)|Not played yet)$`. The visible text "Last played" occurs exactly once on the page (R36, R40).
- **V32** The current tile's accessible name is the full title (also when the visible title is cut with an ellipsis); a 60-character title at 1280x800 has `scrollWidth > clientWidth` and ellipsis computed.
- **V33** Play button: height 72u, min-width 280u, radius = height / 2, left = safe x, bottom = `height - safe y - 56u` (all +/- 1); fill `#ffb347` (+/- 2), text `#090b10`, font 28u weight 700.
- **V34** "..." button: 72u circle (+/- 1), left = Play right + 16u, vertical centre = Play's, +/- 1; accessible name "More actions for <title>"; open: `aria-expanded="true"` and a 3u inner border `#ffb347`.
- **V35** Label rule: a game with 1 or more save slots reads "Resume"; one with none "Play Game"; while the slot list is loading "Play Game" (R76); after Play: "Starting…" with `disabled`, fill = accent 42 % mixed into `#131724` (+/- 4 per channel).
- **V36** Blocked: Play is `disabled`, shows a lock icon (28u) before the label, fill `#131724` with a 1.5 px outline `rgba(232,234,240,.3)`; cursor `not-allowed`; the pad hint "A" is absent.
- **V37** (amended, 15.4) Panel: right = width - safe x, bottom = Play bottom, +/- 1; width 560u with a thumbnail, 400u without (+/- 1); padding 20u 24u; radius 20u; fill `rgba(15,18,26,.86)` (+/- .02); 1 px border `#1c2130`; height with a thumbnail 196u (+/- 1) measured on the outer box including the 1 px border (the border is an inset shadow or is counted inside the 196u, as in the mockup; it adds no height).
- **V38** Panel thumbnail: only with 1 or more slots; 208u x 156u (+/- 1, ratio 4:3 +/- 0.01), radius 12u, `image-rendering: pixelated`, picture contained (not cropped); gap to the text 24u; a missing or implausible picture shows the stack icon on `#131724`.
- **V39** Panel rows: font 24u, icon 28u, row gap 12u (+/- 1), row min-height 36u; labels `--text-2`, values weight 700 `--text`.
- **V40** Panel text by case (exact strings, section 10): played with time: "Play time <formatPlaytime>"; Windows or native: "Play time <formatPlaytimeApprox>"; played, no time: "No time recorded"; never played (last_played 0 and play_secs 0): no play-time row at all; slots: "Save states <n>"; none (libretro): "No save states"; none (Windows, native): "No save states (the game saves by itself)". The strings "0 min", "1970", "-" and "No saves" never occur (R38).
- **V41** Spacing between regions (no overlap, at all four windows): the boxes of the top bar, shelf, caption, Play row, panel and hints do not intersect; the shelf viewport top is at least 24u under the top bar bottom; panel left minus "..." right is at least 24u (111 px at 1000x640, +/- 1); panel left minus the caption's right edge is at least 24u.
- **V42** Pad hints: right = width - safe x, bottom = height - safe y (+/- 1), height 32u; key box 32u square (+/- 1), radius 8u, outline 2u `--text-2`, letter 20u mono 700; text 22u; gap between hints 32u. Visible only when `data-input="pad"`; absent within 200 ms after a mouse move. Labels exactly "A Play" / "A Resume" / "A Select" and "B Back".

### 7.5 Hero, blur, contrast

- **V43** Blur on (what the user sees; the real page draws the blurred picture on a small canvas, TA, so this reads the computed look): the picture is scaled by at least 1.12 and blurred at the equivalent of 32u (the mockup's CSS filter; the Tester checks the look by V44 and the pixels, not the property); the dim layer `rgba(9,11,16,.32)` (+/- .02); top scrim alpha .64 (+/- .03) solid from 0 to 46 % of the height, 0 at 62 % (+/- 1 %); bottom scrim alpha .90 (+/- .03) solid from the bottom to 26 %, 0 at 52 % (+/- 1 %). The pixels in the four window corners are never transparent or white.
- **V44** The hero is never sharp (R73): for any source narrower than 640 px the hero shows no 1:1 pixel edges (a pixel row of the test picture, a 1-px black/white stripe pattern, is smoothed to a gradient at least 24u wide); with blur off see V47. A sharp `cover` picture never occurs.
- **V45** Worst-case contrast (hero = a pure white picture, blur on): contrast sample against `--text` for the title, selected tab, clock, icons: at least 4.5 (the mockup measures 7.7 in the top zone including the title block and shelf gaps, 14.2 at Play, the panel and the hints); against `--text-2` for inactive tabs, Back, info line, panel labels, hints: at least 4.5 (the mockup: 5.65 in the top zone, 10.4 at the bottom). Sample at the top bar, the title row, the info row, the Play row and the hints row. Repeat with a pure black picture (still at least 4.5 for `--text-2`). The open band is exempt: it holds no text. (Amended, 15.5: on the real page a pure white picture cannot occur because `plausible()` rejects it, so the real-page test uses the Tester's very bright plausible fixture; the 4.5 limit is unchanged at all four windows; the pure white test stays on the mockup.)
- **V46** Cross-fade: the hero swaps with two layers; duration 200 ms (+/- 20); at no sampled frame (16 ms steps) is the combined opacity below 1; holding Right across 30 games shows no more than one decoded hero load per rest, and none queued after the key is released.
- **V47** Blur off (slow frames, `prefers-reduced-motion`, setting Off): no element on Home has a `filter` with blur; the stage picture is contained (never `cover`), centred (+/- 1), `opacity .45` (+/- .03; was .5, 15.8), `pixelated` for screenshot kinds, rendered width at most 4 x natural width (+/- 1) and at most the window width; the dim and scrims are unchanged (V43); V45 holds again with a white picture.
- **V48** Fallback hero (no usable picture: Windows without a cover, no cover, loading, empty library, all picture sources implausible): the hero holds one brand scene (V75-V81) and no `img`, no text; the same game gives the same scene on every open (R24).
- **V49** Hero source order (R22) is Look-checked with five games: plausible cover; no cover plus a plausible slot picture (newest `saved_at`); black slot picture falls to the gradient; no slots plus no cover (Windows) = gradient.

### 7.6 Focus, hover, pressed, motion

- **V50** Focus ring on any element: `box-shadow` has an inner layer of `max(2px, 3u)` colour `#090b10` and an outer layer of `max(3px, 4u)` colour `#ffb347`, total offset `3u + 4u` (+/- 1); the ring is 3 px or thicker at every window (`max(3px, 4u)` = 3 px at `u` 0.70; the inner gap is 2 px). The selection frame of the shelf uses the same ring (VF1). On a tile with scale s the painted ring is the same size (spread divided by s).
- **V51** Ring contrast: the ring colour against the inner gap at least 3:1 (11.05 computed) and against the outside neighbour at least 3:1 at four sampled points, also over the white test hero (the mockup: 4.3).
- **V52** (changed by UI-39: VF1, VF2 win for tiles) After Tab, an arrow, or a pad press exactly one control (Back, tab, icon, Play, "...") shows the ring; after a mouse move the controls show none and `data-input="mouse"`; the selection frame `[data-frame]` stays shown in every input mode and no tile has a ring of its own (R50).
- **V53** Play focus: scale 1.04 (+/- 0.005) + ring; "...", a tab, an icon, Back: ring only. Hover: Play brightness 1.08 (+/- 0.02); "..." fill = mix(`--text` 24 %, `#131724`) (+/- 4 per channel); icon/tab/Back fill `rgba(232,234,240,.14)`, text `--text`. Pressed: Play scale 0.97 + brightness 0.9; "..." scale 0.94; tab/icon/Back scale 0.96.
- **V54** Durations (computed `transition-duration`): tile scale 200 ms, shelf slide 220 ms, hero 200 ms, press 150 ms, menu 160 ms, hints 150 ms, each +/- 20; none is outside 150-250. Only `transform` and `opacity` have a transition on the shelf, the tiles and the hero (no `box-shadow`, `filter`, `width`, `left`; TA).
- **V55** Reduced motion (the OS option on): every `transition-duration` and `animation` on Home is 0 or none; the current tile is still scale 1.12 and the ring still shows; the blur is off (V47).
- **V56** Idle: after 5 s on Home with no input, `document.getAnimations().length` is 0 and the only timer is the clock's minute tick (R56).
- **V57** Holding Right for 2 s on a shelf of 100: the index rises by one per repeat (first after 380 ms, then every 110 ms, +/- 15), skips none, and is still within one repeat interval of its final value 110 ms after release (R48).

### 7.7 Menu and flyout (R34)

- **V58** Menu box: width 480u, left = safe x (+/- 1), bottom = Play top - 16u (+/- 1), top not above top bar bottom + 24u; radius 20u, padding 8u, fill `#131724`, 1 px border `#1c2130`, shadow `0 16u 48u rgba(0,0,0,.6)`; header row 44u (font 20u `--text-2`, the game title); item rows 56u high (+/- 1), font 24u, right-hand text 20u `--text-2`, radius 12u; separators 1 px `#1c2130` inset 12u. When it would be taller than the space between the top bar and Play, it scrolls. (Amended, 15.2: the cap and the scrolling are measurable in V102-V103.)
- **V59** Veil: `rgba(9,11,16,.55)`, no `backdrop-filter`.
- **V60** Rows for a libretro game with slots, in order: "Play from the start", one "Continue from slot N" per slot (right-hand: `formatAgo(saved_at)`), separator, [optional "Set a cover…"], "Add to favorites" or "Remove from favorites", "Rename…", separator, "Show in folder", "Apply patch…", separator, "Remove from library…" (colour `#ff7a7a`, ends with an ellipsis). A game without slots has no "Play from the start" and no slot rows (the Play button already does it). A Windows game adds "Wine tools" (right-hand ›) before the last separator. "Select…" is never offered on Home. The entries come from the Library's own definition.
- **V61** Flyout: left = menu right + 8u (+/- 1), width 360u, same row metrics; Left or B closes only the flyout.
- **V62** Focus: opening puts the ring on the first row; Esc/B closes and the ring is on "..." (R19); the shelf does not move while the menu is open (R51).

### 7.8 Other states

- **V63** Empty library: no element with role tab, no shelf, no Play, no "...", no panel, no Search icon; the title 56u (+/- 1), buttons 72u high (+/- 1), gap 16u, first button focused with the ring and scale 1.04; top bar items: Back, Settings, clock only; hero is the gradient (no picture).
- **V64** Empty tab: the three tabs remain and are focusable; message title 40u, line 24u, left = safe x, top = top bar bottom + 40u (+/- 1); no caption, Play or panel; no shelf box.
- **V65** Search: the field replaces the tab strip: height 56u, pill radius, max-width 640u, left after the separator; shows the query; "Esc" hint at its right end; no results: title "No games match"; the first Esc clears the text, the second closes the field and restores the tabs.
- **V66** Loading: 8 skeleton tiles (V25); title bars 420u x 40u and 300u x 24u, radius 8u, fill `rgba(232,234,240,.14)`; no Play, "...", panel; a key press during loading moves the focus (input is not blocked).
- **V67** Running banner: left = safe x (+/- 1), bottom = `height - safe y - 152u` (+/- 1), max-width 760u or `width - 2 safe x`, radius 20u, padding 12u 16u 12u 24u; its words as `PlayingBanner`; it does not intersect the shelf, the title block, Play or the panel; all of it inside the safe area. Toasts on Home also stay inside the safe area (V4). (Amended, 15.3: width, height and the shared toast slot, V104-V106.)
- **V68** Windows game: V40 strings; no thumbnail (panel width 400u, V37); hero gradient (V48); the tile is the placeholder (V24) with the desktop icon.

### 7.9 Narrow and zoomed

- **V69** At 1000x640 and 640x400: every box listed in the table matches its column (+/- 1); no horizontal or vertical scrollbar on Home; the title, info, Play and "..." are fully inside the window; V41 holds. The layout collapses only by the open band shrinking (V74); no control or text is hidden or reflowed. (Amended, 15.1: this holds with four tabs; V99-V101 are the extra bar checks.)
- **V70** At 640x400 the caption, Play and "..." are fully inside the window with at least the safe margin; the text sizes are `u` 0.5 x the table values (title 20, body 12, Play 14); nothing is clipped except an ellipsis.

### 7.10 The way in

- **V71** Sidebar expanded: "Home screen" is the first row of the list, row height 36 px, icon 20 px, a 1 px `#1c2130` hairline below it inset 8 px (9 px separator block, see section 14). Rail: the same row first, 52 px wide row (as the other rail rows), icon centre on x 32 (+/- 1), `aria-label` = tooltip text (see section 14), tooltip "Home screen · ⌘⇧H" by the UI-05 rules (400 ms after rest, at once on keyboard focus).
- **V72** (not built, 2026-12-23: not checkable until the tab of 5.6 is built; the built strip has six tabs) Settings: the tab strip has 7 tabs, "Home" last; on it no scope bar, no "Saved" pill, no "Reset"; one `radiogroup` "Home background blur" with Auto, On, Off, Auto selected by default; choosing changes Home without a restart (Look).

- **V73** Shelf position: shelf viewport top = top bar bottom + 24u (+/- 1); box top of the current tile = shelf viewport top + 8.96u and its ring top = viewport top + 1.96u (+/- 1); no element other than the hero lies between the top bar bottom and the shelf top.
- **V74** Open band: from the title block bottom to the Play top its height is 440 / 347.6 / 203.6 / 94 px at the four windows (+/- 1; = Play top - title block bottom) and at least 202 px at 1000x640 (was 96). No box of a control, text, chip or panel intersects the band, except the running banner and the open "..." menu (V58, V67).

### 7.12 Brand backgrounds (4.1)

- **V75** The scene element (`data-variant` = A, B or C; A by default) is in the hero exactly when there is no usable picture; with a picture there is none (a brand glow layer instead, V86). Its box = the window (0, 0, width, height).
- **V76** Base: `linear-gradient(180deg, #1B1530, #0B0916)` (computed stops, +/- 2 per channel).
- **V77** Aurora (A): three radial gradients centred at (74 %, 56 %), (18 %, 40 %) and (52 %, 104 %) of the box, colours t1 at 52 %, t2 at 34 %, t1 at 26 % mixed with transparent (+/- 3 %), each `transparent` by 70-72 %.
- **V78** Watermark (A): the mark's two arms (stroke width 92 in its 1024 box, round caps, flat colours t1 top / t2 bottom, no gradient, no filter, a straight seam at y 512) and the block `#F4F1FF`, scale 1.5 +/- 0.05, centred at (1230, 480) +/- 8 on the 1600 x 900 canvas (slice-fit), group opacity .15 +/- .02; its right and bottom parts are cut by the window (the mark is never shown whole).
- **V79** Tint: default scene t1 `#FF4F8B`, t2 `#FFB93B`; for a game t1 = `colorOf(system)` +/- 1 per channel and t2 = 45 % of it mixed into `#F4F1FF`; the Windows tint is `#6ea8fe`; the tile placeholder's gradient start and the hero's t1 use the same system colour (equal +/- 1).
- **V80** Vignette: `radial-gradient(120% 100% at 50% 52%, transparent 52%, rgba(5,4,12,.60) 100%)` (+/- .03); the four window corners are darker than the box centre.
- **V81** Over a brand scene: no dim layer; top scrim alpha .28 (+/- .03) from 0 to 46 % (0 at 62 %, +/- 1 %); bottom scrim alpha .50 (+/- .03) from the bottom to 26 % (0 at 52 %, +/- 1 %). At innerHeight <= 700 the bottom scrim is .50 (+/- .03) solid to 26 % and 0 at 66 % (+/- 1 %); above 700 unchanged (15.8).
- **V82** Contrast over every scene: contrast sample against `--text-2` (inactive tabs, Back, info line, panel labels, hints) and `--text` (title, selected tab, clock) at the top bar, title row, info row, Play row and hints row is at least 4.5 for variants A and B and for the chosen variant with each system colour of `systems.js` (the mockup measured A at least 8.1, B at least 9.7, C at least 5.5 with `#ffd24d` and `#c2c8d6`, `--text-2`).
- **V83** The scene does not depend on the blur: with blur On, Off, Auto-dropped or reduced motion it is the same; no element of the scene has a `filter` or `backdrop-filter` (computed `none`).
- **V84** No `animation` and no `transition` on the scene or its layers except the hero's opacity cross-fade (200 ms, V46); idle `document.getAnimations().length` is 0 (V56).
- **V85** Asset: the scene's markup is at most 12 KB for the chosen variant (A measured 1.1 KB; B 3.4 KB; C must be cut from 15.3 KB), no raster file, no font, no network request, no new binary in the diff; the origin note (derived from `logo-mark.svg`, ours) is in the handoff.
- **V86** Over a real picture: a glow layer above the scrims with two radial gradients, `rgba(255,79,139,.14)` at (6 %, 104 %) and `rgba(255,185,59,.09)` at (98 %, 104 %), transparent by 70 % (+/- .02); no brand colour is added to the middle band (sample at (50 %, 62 %): within 3 per channel of the same picture without the glow); V45 still holds (Play row text-2 at least 10.0 over the white picture).
- **V87** Tile placeholder: a copy of the mark (170u square, `right: -34u`, `bottom: -40u`, +/- 1) at opacity .09 (+/- .02) in the system colour, clipped by the tile, below the icon and the title; the title keeps at least 4.5:1.
- **V88** (D16) `colorOf('windows')` returns `#6ea8fe` (exact) in Home, Library and Sidebar; no screen shows the grey fallback `#8b93a7` for a Windows game or the Windows system row.
- **V89** (D16) Library grid tile of a Windows game without a cover (`.cover`, gradient start = `#6ea8fe` 24 % into `#0b0e16` = `#23334e` +/- 1 per channel, end `#0b0e16`): the system colour text/icon `#6ea8fe` against the gradient start >= 4.5:1 (computed 5.25:1; against the middle 6.72, the end 7.99); the title `--text` over the gradient start >= 4.5:1 (computed 10.55). Before (grey): 4.42, so the new colour is the better one.
- **V90** (D16) Library tile hover and selected states for a Windows game: hover border `#6ea8fe` 1 px (+/- 0) against `--bg` `#090b10` >= 3:1 (computed 8.15); the selected ring stays `--accent` 2 px and is unchanged (the Library's selected state does not use the system colour).
- **V91** (D16) Library list row, system cell (`.sico`, 16 px icon, `#6ea8fe`) on `--surface` `#0f121a` >= 4.5:1 (computed 7.75); on the Library list-row hover fill >= 4.5:1 (value to be re-measured by the Tester against the actual hover fill).
- **V92** (D16) Sidebar expanded, Windows row icon (`.sysico`, 20 px) `#6ea8fe` on `--surface` >= 4.5:1 (7.75); on the active-row tint (`#6ea8fe` 18 % over `--surface` = `#202d43` +/- 1) >= 4.5:1 (computed 5.73); on hover `--hover` rgb(32,35,43) >= 4.5:1 (the 7.40 computed on `--surface-2` is to be re-measured; the Tester measures it). Count and name keep their existing colours.
- **V93** (D16) Rail, Windows icon on the centre line x 32 (+/- 1), colour `#6ea8fe`, same four numbers as V92 (7.75 / 5.73 / 7.40) and >= 3:1 as a non-text icon in the worst state; the focus ring (3 px `--accent`) and the tooltip are unchanged. Active state is not shown by colour alone (the row keeps its fill and left bar), light and dark.
- **V94** (D16) No other system's colour, size, position or spacing changes in the Library or the rail: every pixel region outside the Windows tiles, rows and icons equals the previous baseline (tolerance 0 outside Windows elements, +/- 1 per channel inside).
- **V95** (D16) Contrast table recomputed on the real page: the Tester measures the rendered pixels (icon stroke colour and the tile gradient start) and compares with V89 to V93 with a tolerance of +/- 0.1:1. If the Library theme is light, the numbers are re-computed against the light surfaces and recorded here before PASS (the dark numbers above are the only ones computed; the app has no light theme today).

Count: 98 criteria (V1-V98), plus the table of expected values at four windows.

### 7.11 Look checks (a person, per state)

- **L1** Reference state (home-1920 / 1280 / 1000x640 / 640x400): compare with the PNG: positions, ring, chip, Resume, panel, hints.
- **L2** One tile of each of the five picture shapes: none cut off, none stretched, bars look intentional (tiles-1920).
- **L3** Hero: white and very bright pictures readable (hero-bright-1920); blur-off look (hero-noblur-1920); a 160 px screenshot never shows as a sharp full-bleed picture.
- **L4** States sheet: every state of states-1920 is distinguishable from its neighbours without colour (shape, size, text, outline).
- **L5** Every state in section 2 has its real screenshot and the differences are listed in section 8.

## 8. Known differences (mockup vs real page)

No real page exists yet: nothing to compare. To be filled by the Designer after the Engineer saves `real/<state>-<size>.png` for at least: home (4 sizes), windows, never, nocover, blocked, starting, menu, menu-windows, search, search-none, loading, empty, empty-tab, hero-bright, hero-noblur, sidebar, settings. The mock data for `ui-shots` needs a library with: a game with 3 slots, a Windows game, a game without cover, a never-played game, a blocked game, a 38-character title (names made up).

Known mockup shortcuts, not defects in the design:
- The mockup draws the tile backdrop and the hero with live CSS `filter: blur`; the real page uses cached pre-blurred copies (R27) and must not blur per tile (section 3.3).
- Text uses the system font in the mockup (Inter and Space Grotesk are not loaded in the standalone HTML), so text widths differ by a few px; heights come from fixed line heights.
- The "Wine tools" flyout lists placeholder entries; the real ones come from the Library's `wineTools(g)`.
- The pad hints, ring and hover states are static; the transitions of 5.5 cannot be seen in a PNG.
- Pictures are generated (made up); the real covers are screenshots or box art.
- WKWebView, WebView2 and WebKitGTK were not tried: `mask-image` needs the `-webkit-` prefix (the mockup writes both), `color-mix` is already used by the app.

## 9. Decisions: D1-D16 all approved by the user 2026-12-08 (as recommended)

The user approved D1 to D11 exactly as recommended ("duyệt theo gợi ý", 2026-12-08), and D8 is A: `⌘/Ctrl + ⇧ + H` (the TA's `⌘/Ctrl + 6` is not used). D12 to D15 and the final screen (shelf at the top, section 0, and the brand backgrounds, 4.1) were approved by the user on 2026-12-08 as well.

The mockup shows the recommendation of each row.

| # | Choice | Options | Recommendation and reason |
|---|---|---|---|
| D1 | Tile shape (R9, R70) | A square 216 contain over backdrop (184 since UI-39, CD-016); B 4:3 like the Library; C per-system shapes | **Approved by the user 2026-12-08 (as recommended).** **A** (section 3.3; the size changed to 184 by UI-39, the choice did not): matches "square" in R9, no cropping, uniform pitch for 1000+ games |
| D2 | Shelf motion | A focus-anchored (current tile fixed at the left edge, shelf slides); B free scroll (the focus walks, the shelf scrolls only at the edge) | **Approved by the user 2026-12-08 (as recommended).** **A**: Down/Up are plain geometry, one caption serves R13 and R36, no scroll maths. Cost: tiles before the current one are hidden |
| D3 | Title block (R13 vs R36, R40) | A one caption under the current tile (title once, then system and last played); B the caption under the tile plus a second large title in a separate block | **Approved by the user 2026-12-08 (as recommended).** **A**: B shows the title twice, against "no fact twice". The no-cover tile still carries its title on the placeholder (it stands in for the picture) |
| D4 | The way out of Home (R4 vs R41) | A a "‹ Library" button at the left of the top bar; B a "Library" tab | **Approved by the user 2026-12-08 (as recommended).** **A**: a tab selects a shelf and R4 allows a button; R41's "exactly these" is read as the exclusion list (no avatar, news). If the user wants the bar strictly as R41, the way out is B or Esc/B only (not mouse-visible, breaks R4) |
| D5 | Where the blur setting lives (R29) | A seventh Settings tab "Home"; B a group at the bottom of Display | **Approved by the user 2026-12-08 (as recommended).** **A**: Display is scoped to games and has Reset; an app preference there reads as per-game. The tab also takes the future "Start in" setting |
| D6 | Menu entry "Play from the start" (R34) | A shown only when the game has save states; B always | **Approved by the user 2026-12-08 (as recommended).** **A**: without slots it is the same action as the Play button (redundant). R34 lists it unconditionally, so this is a small change of the BA's text, approved with D6 (the BA records it in R34) |
| D7 | Sidebar entry (R2) | A first row above the Library group; B a bottom tile beside Cores, Controls | **Approved by the user 2026-12-08 (as recommended).** **A**: it is a mode switch, not a tool; first row is reachable by pad and mouse in the rail |
| D8 | Shortcut (R2) | A `⌘/Ctrl + ⇧ + H`; B `⌘/Ctrl + 6` (next in the 1-5 row) | **Approved by the user 2026-12-08 (as recommended).** **A**: mnemonic; `⌘H` is Hide on macOS; the Engineer checks it is free |
| D9 | Text size in a desktop window | A floor 0.85 (body 20.4 px at 1280x800); B pure scale (17.8 px). Amended 2026-12-11 by CD-016 Q2/Q3 (UI-39): floor 0.70, body 16.8 px at 1280x800, smallest text 14 px, 24 px kept at 1080p and above | **Approved by the user 2026-12-08 (as recommended).** **A**: the 24 px / 1080p rule is for a TV; 17.8 px is too small for a "couch" screen used at a desk too |
| D10 | Windows colour | A add `windows: '#6ea8fe'` to `systems.js`; B keep the grey fallback | **Approved by the user 2026-12-08 (as recommended).** **A**: otherwise every Windows tile and hero is grey and the icon falls to 3.5:1 (Engineer's one-line change) |
| D11 | Spelling | "Favorites" (the app's) or "favourites" (R35's example) | **Approved by the user 2026-12-08 (as recommended).** **Favorites** everywhere ("No favorites yet"), as the tab and the Library use |
| D12 | The reference's info block (a tag, a headline, a line of text, "Learn more") in the open band | A leave it out: the title block under the shelf already holds the title, system and last played, the tile chips ("Continue", "New") are the tags, and the open band stays artwork; B a local-only block in the band (one line from local data, for example "Continue from slot 2, saved 3 d ago"), no "Learn more"; C also a "Learn more" button that opens a game details view | **Approved by the user 2026-12-08 (as recommended).** **A.** The reference block is online editorial content, which CD-001 Q3 and R41 exclude (no news, no feed, no network); a "Learn more" with no target would be a dead control; B repeats facts already on screen (R40); C is a new screen outside UI-09's scope. Revision 2 changes no requirement |
| D13 | Shelf slide time against the TA's repeat rule (tech-design: the track transition must be shorter than 110 ms or retarget) | A keep 220 ms; the transition retargets from its current value on each key repeat (CSS does this, nothing queues); B shorten to 100 ms | **Approved by the user 2026-12-08 (as recommended).** **A**, if the TA confirms retargeting meets R48 and V57 (hold Right 2 s: one tile per repeat, stop within one interval). B if the TA's measurement at 4x throttle fails. The tile scale (200 ms) and the hero fade (200 ms) already retarget |
| D14 | The Home fallback background (the logo scene) | A logo mark + aurora; B retro horizon grid; C pixel dust (section 4.1, mockup/brand-variants-1920.png) | **Approved by the user 2026-12-08 (as recommended).** **A**: it is literally the logo, 1.1 KB, calm behind the tiles; B's bright sun competes with the shelf; C is busiest under text and over budget as generated. This changes what the user sees by default (Windows games, empty library, loading) |
| D15 | Tint of the watermark per game | A recolour the mark with the game's system colour (all scenes look related to their tile); B keep the brand magenta/amber mark and tint only the aurora | **Approved by the user 2026-12-08 (as recommended).** **A**: B puts a magenta/amber mark on a blue Windows scene and breaks the relation with the tile. The brand README forbids recolouring the mark; A does it at 15 % opacity as a background texture, so the user decides |
| D16 | Windows colour `#6ea8fe` beyond Home (2026-12-08) | A Home only; B also the Library tiles and the sidebar rail (one system colour everywhere) | **Approved by the user 2026-12-08: B.** One colour per system everywhere is the app's rule (UI.md); a Windows game blue on Home and grey in the Library would contradict it. Changes the Library and the rail: R1 "Library unchanged" needs a wording exception (BA note below); the Library ui-shots baseline for Windows games changes (Tester note below). Contrast numbers: V88 to V95 |

### D17-D19: edge cases raised by the Engineer (UI-17 b, c, d; 2026-12-08, Designer)

None of the three changes what the user approved in the final screen: D17 makes the code match the approved mockup, D18 and D19 fill cases the approved spec left open.

- **D17 Windows play-time text.** "about 2h" (mockup) wins; "about 2h 0m" is wrong for an estimate. Add a formatter `formatPlaytimeApprox(secs)`: under 1 min "about <1m"; under 1 h "about 48m" (whole minutes); 1 h or more rounded to whole hours, "about 2h" (7200 -> "about 2h", 8400 -> "about 2h", 9900 -> "about 3h"). `formatPlaytime` is unchanged (exact, libretro). Copy table (section 10) and V40 now read "Play time <formatPlaytimeApprox>" for Windows and native. Tests affected: the Home panel/info tests for Windows and native games (expected strings), new unit tests for `formatPlaytimeApprox` (0, 59, 60, 3599, 3600, 7200, 8400, 9900), and V40's test; the `formatPlaytime` tests do not change.
- **D18 `last_played == 0` and `play_secs > 0` (after "Clear recent").** Caption under the tile: the system name only (no "Last played", no "never"). Panel: "Play time <formatPlaytime or Approx>" shown; no "Last played" row. The Resume/Play label follows the save states as usual. "never", "1970", "0 min" stay forbidden (R38).
- **D19 Empty shelf, a direction key or A-less press.** Focus lands on the selected tab (not top-bar item 0 = Back). Reason: on a console the user is "in" the tab whose empty message is on screen; Back is a leave action and one slip of a thumb stick must not pick the way out as the nearest target; the three tabs stay focusable (V64) so left/right then moves between tabs at once. Up from an empty shelf: same landing. The Engineer changes one line in `homeMove`; the TA's "first focusable thing (R21)" still holds, with the selected tab as the first focusable thing in an empty tab. With an empty library (no tabs) the landing is the first button of the Welcome state (V63).

New criteria:
- **V96** Windows game with 7200 s: panel row text is exactly "Play time about 2h"; with 2820 s "Play time about 47m"; with 30 s "Play time about <1m". Never "2h 0m" or "about 2h 0m".
- **V97** `last_played` 0, `play_secs` 3600 (libretro): caption equals the system name only; panel shows "Play time 1h 0m" and no "Last played" row; text never contains "never" or "1970".
- **V98** Empty tab, focus on the shelf area, press each of Down, Left, Right, Up: document.activeElement is the selected tab (aria-selected true), ring visible (3 px, 3:1); never Back.


Checked against the TA's constraints (`tech-design.md`), no conflict left after revision 2: the hero is a small blurred canvas, not a CSS filter (the design fixes the look by the dim, the scrims and the contrast test, V43-V45, not by how the blur is made); only `transform` and `opacity` animate (the tile ring no longer transitions, 5.5, V54); the shelf is windowed with a constant pitch (244u, V15); focus is index-based (the design's paths in 5.2 are index moves, not geometry, so the shelf-on-top order needs nothing else); the hero cache is untouched. Against the BA's requirements: R13 and R36 ("title below the focused tile", "info block under the shelf") are now met literally; R18 "Down from the shelf goes to Play" still holds across the open band; R3, R74 unchanged. No requirement conflicts with the reference order except the info block (D12).

Also raised, not options: the Home entry in the sidebar adds one row to a screen the user has already approved (the rail's rules are unchanged); and the new token `--text-2`.

## 10. Copy: every string in one table

| Where | String | Notes |
|---|---|---|
| Tabs | Games, Recent, Favorites; optional: Recently added (the full label at every window, never abbreviated) | R42, R79 |
| Back button | Library (accessible name: "Back to the Library") | R4 |
| Search icon | accessible name "Search"; field placeholder "Search games"; right-hand hint "Esc" | R43 |
| Settings icon | accessible name "Settings" | |
| Clock | the machine's time, no seconds; accessible as a time | R44 |
| Primary button | Play Game / Resume / Starting… (U+2026) | R32, R75 |
| "..." button | accessible name "More actions for <title>" | R31 |
| Info line | "<System name> · Last played <ago>" or "<System name> · Not played yet"; `<ago>` = `formatAgo`: just now, N min ago, N h ago, N d ago | the app has no weeks or months, so none here |
| Chips on tiles | Continue, New, Unavailable | R79, R11 |
| Panel, rows | Play time <formatPlaytime> (e.g. 12h 40m, 48m, <1m); Play time <formatPlaytimeApprox> (Windows, native); No time recorded; Save states <n>; No save states; No save states (the game saves by itself) | R37, R38; no play-time row when never played |
| Panel, blocked | Unavailable + the game's own reason text (`blocked`) | R11 |
| Panel thumbnail | accessible name "Newest save state" | |
| Pad hints | A Play, A Resume, A Select, B Back | R52 |
| Menu header | the game title | |
| Menu rows | Play from the start; Continue from slot <N> (right: <ago>); Set a cover…; Add to favorites; Remove from favorites; Rename…; Show in folder; Apply patch…; Wine tools (Windows); Remove from library… | exactly the Library's words; R34, R77 |
| Empty tab | Favorites: "No favorites yet" + "Open the “…” menu on a game and choose Add to favorites."; Recent: "Nothing played yet" + "Games you start show up here."; Recently added: "Nothing new in the last 7 days" | R35 |
| Empty Games tab (every system switched off, 15.6) | "No games to show" + "Check which systems are switched on in Settings." | R35 |
| Search, no result | "No games match" + "Nothing in <tab> has “<query>” in its name. Esc clears the search." | R43 |
| Empty library | the strings of `Welcome.svelte`: "Welcome to vuretro", "Play your retro games with one clean library. Import your ROMs and vuretro keeps a copy in its own library; your original files are never changed.", buttons "Import ROMs…", "Import a folder…", "Add a Windows game (installer)…"; plus, only when they apply as in `Welcome.svelte`, "Rescan" (a folder is linked but empty) and "Try the demo" (`demo_available`), both after the three (Q9, 16.5) | R35, R80, reused so the two cannot drift |
| Running banner | "Playing <title>", "<keys> stops it from anywhere", "Stop" (as `PlayingBanner`) | R6 |
| Sidebar, rail | Home screen; tooltip "Home screen · ⌘⇧H" (Ctrl+Shift+H) | R2 |
| Asset: Home scene | inline SVG + CSS (component `HomeScene.svelte`), at most 12 KB markup, derived from `docs/assets/brand/logo-mark.svg`; no raster file; ours, same licence as the logo; origin recorded in the handoff (R66) | 4.1 |
| Asset: tile watermark | the same mark path, 170u, opacity .09, in the tile placeholder | 4.1 |
| Not on Home (D12) | the reference's tag, headline, text line and "Learn more"; any editorial or online text | excluded by CD-001 Q3 / R41 |
| Settings | tab "Home"; card "Home background blur"; options Auto, On, Off; text "The blurred picture behind the Home screen. Auto turns it off by itself when the machine is slow or reduced motion is on." | R29 |
| Shortcuts list | "Home screen" with ⌘/Ctrl + ⇧ + H; and "/" (Home: search) | R2, R47 |

## 11. Requirements covered (pointer)

R2 5.7; R3 V5-V6; shelf order of the reference V73-V74, section 0; R4 D4, V8; R9, R70 3.3; R10-R15 5.2, V14-V21; R16-R21 5.1-5.2; R22-R30 4, 5.5, 5.6, V43-V49; R31-R35 V33-V36, V58-V62, V63-V64; R36-R40 V30-V31, V40; R41-R45 V7-V13; R46-R51 5.2, 5.3, V52, V57; R52, R67 5.4, V42; R53-R58 5.5, V54-V56 (numbers of the TA are not set here); R59-R63 V8, V32, V34, V69-V70 and section 4 contrast; R64-R66 the note at the top (drawn icons, generated pictures); R71 section 6 (running); R72 native games follow the Windows rules (section 6); R73 V44, V47; R74 V2-V4; R75-R79 section 6, V27, V35, V60.

R68 (documents) is the Engineer's; `docs/03-design/UI.md` has the Home section (this item).

## 12. Not measured / open

- Revision 2 moved only positions and scrims; contrast was re-measured on the white picture at the new positions (the margin of the title block, 5.65:1 against 4.5:1, is the smallest). The 4x throttle, real-pad and real-TV points below still hold.
- The logo's licence is the project's own (the brand README); nothing from any console vendor was used. Real GPU cost of the scene was not measured: it is gradients and a few SVG shapes drawn once, but a weak-GPU run (TA's 4x throttle) is the Tester's. Banding of dark gradients on 8-bit panels was seen in compressed previews only; not verified on a real TV. The PNG set is large (about 23 MB); the Engineer or PM may optimise it.
- The real page is not built: no check was run against real code. All numbers come from the mockup (headless Chrome 1920x1080, 1280x800, 1000x640, 640x400).
- Nothing was tried on a real TV, a real gamepad, VoiceOver or a slow GPU. The blur cost and the frame numbers (R54-R58) are the TA's.
- Text widths use the system font, not the bundled Inter / Space Grotesk.
- Contrast was measured on generated pictures; real pictures only reach the same numbers because of the scrims (V45 is the test).
- The shelf's behaviour with 1000+ games, focus memory, and the click and wheel rules are design statements; only the Tester's run can show them.
- Whether `PsGlyph`-free hints look right on a real pad: they are plain labels, so any pad is covered.

## 13. Build notes for the Engineer

- Brand scene (R66): variant A, an inline SVG + CSS component (at most 12 KB markup, no raster, no filter, no animation). Copy the mark's path data from `docs/assets/brand/logo-mark.svg` and write in the handoff: "derived from the project's own logo, same licence". Tinted by `colorOf(system)` with the watermark recoloured at .15 opacity (D15 A); tile placeholders carry the small mark (V87).
- Add the token `--text-2: #c4cad8` to `ui/src/app.css`; add `windows: '#6ea8fe'` to `SYSTEM_COLORS` in `systems.js` (D10).
- Shelf slide stays 220 ms with retargeting (D13 A); the TA/Engineer confirm R48 in the W1/W3 tests. Only `transform` and `opacity` animate; the ring is not animated.
- Left out on purpose: the reference's info block and any "Learn more" control (D12 A). Strings: section 10.
- The Tester uses V1-V98 (98 criteria) and the table in section 7, on the real page at 1920x1080, 1280x800, 1000x640 and 640x400. Checkable only on the real page: V1-V6 and V69-V70 (the `--u` rule, real boxes), V8-V13, V14-V29 (tiles, ring, covers, 1000+ games V21), V30-V42 (the real fonts), V43-V49 and V82-V87 (the hero as drawn by the TA's canvas, contrast, asset size), V50-V57 (focus, hover, motion, reduced motion, idle, the 2 s hold), V58-V68 and V71-V74. Mockup-only today: nothing is yet verified on code.

## 14. Designer rulings on the W3b handoff (2026-12-08)

None of these changes what the user approved in the final screen: the row, its text, icon, position, shortcut and tooltip are as approved; only an attribute value, a margin of 4 px and the case of a native menu label are settled.

1. **Accessible name (V71 amended).** The UI-05 rule wins: the rail row's `aria-label` equals its tooltip text, "Home screen · ⌘⇧H" (UI-05 T1, no exemption in `ui-shots.tip.mjs`). Reason: one rule for every rail item keeps the check simple, the name starts with the visible words "Home screen" (WCAG 2.5.3 label in name), and the shortcut is useful to a screen-reader user. V71 now reads: "`aria-label` equals the tooltip text, 'Home screen · ⌘⇧H' (Ctrl+Shift+H elsewhere), and starts with 'Home screen'". Expanded sidebar: visible text "Home screen" is the name; `aria-label` as UI-05 (same string) is accepted.
2. **Hairline under the Home row (V71 amended).** The mockup's 6 px margins are replaced so UI-03 C3 holds (no empty gap over 10 px). Value: a separator block 9 px high (+/- 1) containing a 1 px line `#1c2130`, centred vertically (line centre within 1 px of the block centre, so 4 px above and 4 px below). Width: expanded 100% minus 8 px inset each side; rail 36 px (+/- 1) (52 - 16). Criterion V71b (reworded; box to box, as the UI-03 judge measures it): UI-03's 10 px limit is box-to-box, not icon-to-icon (`ui-shots.tip.mjs` takes the `getBoundingClientRect()` of the visible `nav button:not(.label)` boxes, sorts them by top, and the gap is `next.top - previous.bottom`, with the separator row `.headrow` counted as part of the gap; `railCountProblems` fails above 10). So V71b is: the bottom edge of the Home row's button box to the top edge of the next row's button box (the first Library row) = 9 px (+/- 1), and never over 10 (no tolerance above 10); equal in the expanded sidebar and in the rail. The icon-to-icon distance (17 px in the rail, because the 20 px icon is centred in its 36 px row, 8 px above and below) is not a criterion. Home row states (same as the other rows, the Library row of UI-10 included): rest label `--text`, no fill; hover = the UI-10 row hover fill `--hover` (`color-mix(in srgb, var(--text) 8%, var(--surface))`, measured rgb(32,35,43) +/- 1) over the full row box (rail: the full 52 x 36 box), label stays `--text` (13.06:1 on the hover fill, per UI-10); keyboard focus = 2 px `--accent` ring, offset 0, inside the row box, never clipped (contrast of the ring against `--surface` at least 3:1); pressed = the hover fill, no scale; active (selected tint) never occurs, the sidebar is unmounted on Home. In the rail the tooltip (UI-05) shows on hover and on focus. All four states checked in light and dark; label on every state at least 4.5:1.
3. **Native menu text: "Home Screen"** (title case) in the View menu, following the other menu items ("Recently Played") and platform convention. The sidebar row, tooltip, shortcut list and prose stay sentence case "Home screen". The Tester compares the menu label case-insensitively with the row text and the exact case with this ruling.
4. **Row colour confirmed:** `--text` (full text colour), not the muted colour of the filter rows, as in the mockup (it is a door, not a filter). The row is never active (sidebar unmounted on Home). Hover and focus use the same rules as the other rows (hover background, 2 px `--accent` focus ring); contrast of the label on the sidebar background at least 4.5:1 in light and dark.

## 15. Designer rulings after the Tester's FAIL of W3 step 5 (2026-12-08, DEF-W3C-01..06)

Source: `docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3c.md`, real shots `real/w3c-*.png`. Docs only; no code. **The app's minimum window is 1000 x 640** (`src-tauri/tauri.conf.json` minWidth 1000, minHeight 640). So 1000x640 is the real minimum and the case that must always work; 640x400 is only the 200 % zoom case (R63) and the same rules apply. Nothing below changes what the user approved: no control, text, position or order is removed or added; only paddings, line-breaking, caps and one scrim number are fixed. Item 15.6 lists the points that need the user.

### 15.1 DEF-W3C-01: the top bar with four tabs (V10, V11, V12, V69; new V99-V101)
Arithmetic at 1000x640 (bar 900 px = 1059u at the old u 0.85; at u 0.70 it is 1286u, so the 1130u total below would now fit with about 109 px spare; recomputed in rev 4, the ruling below is kept unchanged because UI-40 and the built bar rely on it). With Inter, text widths at 24u: Games about 70u, Recent 79u, Favorites 119u, Recently added 178u = 446u; tab padding 4 x 56u = 224u; gaps 3 x 8u = 24u; Back 12 + 28 + 92 + 20 = 152u; separator 1 + 2 x 16 = 33u; right group 56 + 8 + 56 + 16 + clock (8 characters, about 115u) = 251u. Total about 1130u = 960 px: 60 px too wide, which is why things wrapped and shrank. The old budget assumed a 72u clock.
Ruling, in this order of what gives (nothing is hidden, nothing is renamed):
1. Every text in the bar is one line: tab labels, Back label, clock use `white-space: nowrap`; the clock, Search and Settings are `flex: none` (a 56u icon never shrinks).
2. Narrow bar (window width below 1280 css px, which includes 1000x640 and 640x400): tab padding 28u becomes 16u (saves 96u), separator margin 16u becomes 8u (saves 16u), the clock's min-width is dropped. New total about 1018u = 865 px at 1000x640 (35 px, about 41u, spare); at 640x400 the bar is 1152u wide and needs the same 1018u.
3. Last resort, if a future label or font still does not fit: the tab strip (the only flexible item, `min-width: 0`) scrolls horizontally without a visible scrollbar and keeps the selected tab fully in view; no wrapping, no hiding the clock. This must not occur with 4 tabs at 1000x640 (V100 fails if it does).
Not chosen: hiding the clock (R44 approved), shortening "Recently added" (copy approved), shrinking icons.
- **V99** At 1000x640 and 640x400, with four tabs ("Recently added" present, the longest realistic data), after `home:open`: every tab box height = 56u (+/- 1) and its label is one line (text node height at most 32u + 1); the clock box height at most 32u + 1 and its text has no line break ("11:18 PM" in one line); Search and Settings boxes 56u square (+/- 1) (39.2 px at 1000x640, 28 px at 640x400).
- **V100** The bar has room: (Search left) - (last tab right) is at least 16u (11.2 px at 1000x640; 8 px at 640x400); `scrollWidth` of the bar equals `clientWidth`; the tab strip is not scrolled (`scrollWidth` = `clientWidth`).
- **V101** The `home:open` scenario (Tester and Engineer) also runs at 1000x640 with four tabs and checks V99, V100, V12 (centres within 1) and V69; the same data at 1280x800 and 1920x1080 keeps tab padding 28u (V10) and the clock box at least 72u wide.

### 15.2 DEF-W3C-02: the "..." menu height (V58; new V102-V103)
Cap: the menu's top is never above the bar bottom + 24u; its bottom is Play top - 16u. So max height = (Play top - 16u) - (bar bottom + 24u) = 419.2 px at 1000x640 (Play top 518.4, bar bottom 71.2), 563.2 px at 1280x800 (Play top 670.4, bar bottom 79.2), 748 px at 1920x1080, 248 px at 640x400 (316 - 8 - 60) (rev 4 values at u 0.70; they were 385.6 and 529.6 at u 0.85). Correction (r2): the earlier 383.2 and 527.2 were arithmetic slips at u 0.85; the FORMULA WINS and the Tester computes the cap from the measured Play top and bar bottom of the same run, the numbers here being only the expected values (tolerance +/- 1 as in V102). The box uses `max-height` of that value with `overflow-y: auto`; the header row (the title) stays pinned at the top, the rows scroll under it; thin scrollbar 6u; the focused row is always scrolled fully into view (keyboard and pad), and Esc/B still close the menu first.
- **V102** For a game with 3 save states (and with 10): menu top >= bar bottom + 24u (-1) and menu bottom = Play top - 16u (+/- 1) at all four windows; menu height <= the cap above (+ 1), the cap being recomputed from the measured boxes (formula wins over the printed numbers).
- **V102b** Every Home menu, also the right-click menu on a tile (no anchor): fully inside the safe area (V4), top >= bar bottom + 24u (-1), `overflow-y` auto when taller than the space, V103 rules for the header and the last row. Reason: the same content can overflow the same band; the cost is one rule. Checked at 1000x640 with a 3-slot game. A tile menu that already uses the window-based cap passes if it meets these numbers; otherwise it is a defect.
- **V103** When the content is taller than the cap: `scrollHeight` > `clientHeight`, `overflow-y` is auto, the header row's top equals the menu's top + 8u (+/- 1) after scrolling the list to the end, and after Down presses to the last row that row is fully inside the menu box (+/- 1). When the content fits (the 0-slot game), the height is the natural height and there is no scrollbar.

### 15.3 DEF-W3C-03: the "Playing" banner and toasts at narrow windows (V67; new V104-V106)
Facts at 1000x640: the open band (title block bottom to Play top) is 203.6 px (rev 4, u 0.70; it was 96.6 at u 0.85); the banner sits 24u (16.8 px) above Play, so the room for it is 203.6 - 16.8 - 8u (5.6) = 181.2 px (258.9u); the panel starts at x = 558, so the banner must also stay left of it.
Ruling: the banner is a fixed-height row of at most 80u: padding 12u 16u 12u 24u, a text block of two lines (title 24u/30u, ellipsis; stop keys 20u/26u) and the Stop button 48u high, vertically centred. Its width is `min(760u, panel left - 24u - safe x)` (491 px, about 702u, at 1000x640; 532 px = 760u at 1280x800, where the first term caps it). The title truncates with an ellipsis; nothing wraps further. Rulings (r2): (a) the toast keeps one joined line, ellipsis; its full text is also in a `title` and in the live region, and a long error is accepted as cut on the narrowest slot. (b) The toast never takes focus and has `pointer-events: none`, so the Stop button under it stays clickable, and Tab, pad and the stop keys (Esc/B per the banner hint) work unchanged; only the ring and the button are covered for at most the toast's 4.2 s (accepted, V106). (c) The banner's second line may be cut at its end; its full text is in `title`/`aria-label`. Putting the stop keys first would change the approved wording, so it is not decided here (see the report). Toasts on Home use the same slot (left = safe x, bottom = Play top - 24u, same max-width, one line, ellipsis, at most 56u high): a toast is drawn over the banner for its few seconds, so the shelf, the title block, Play and the panel are never touched. (Reason when ruled: at 1000x640 and u 0.85 the band could not hold a banner and a toast stacked, 68 + 8 + 48 > 69.4. At u 0.70 the band is 181.2 px and would hold them (56 + 6 + 34 = 96 px); the ruling is kept unchanged, it is a decided behaviour and not a numbers item; the PM may reopen it.)
- **V104** With the banner shown, at all four windows: banner height <= 80u (+1); banner top >= info line bottom + 8u (-1); banner bottom = Play top - 24u (+/- 1); banner right <= panel left - 24u (+1); no intersection with the shelf, title block, Play, "..." or the panel.
- **V105** A toast on Home (with and without the banner): left = safe x (+/- 1), bottom = Play top - 24u (+/- 1), right <= panel left - 24u, height <= 56u (+1); no intersection with the shelf, title block, caption, Play, "..." or the panel; the Tester checks it at 1000x640 first.
- **V106** The banner text is never hidden by the toast longer than the toast's own duration, and the banner returns at its place (box equal to V104) when the toast leaves.

### 15.4 DEF-W3C-05: the progress panel is 198u, not 196u (V37)
The spec number wins. Arithmetic: the thumbnail is 156u and the padding 20u + 20u, so the panel is 156 + 40 = 196u; the mockup draws the 1 px border as `box-shadow: inset 0 0 0 1px` (mockup.html line 120), which adds no height, and every table value (137.2 px at 0.70, 98 px at 0.5; 166.6 at the old 0.85) comes from that. The build used a real `border`, which adds 2 px outside the content and gives 198. The 196u rule is also the one that keeps the panel bottom = Play bottom and the panel top at the table value (431.6 at 1000x640 at u 0.70) that V41 and V74 rely on; the build's 2 px have no benefit. The Engineer draws the border as the same inset shadow (or subtracts 1 px from the padding on every side). V37's height now says: outer box 196u (+/- 1), 137.2 px at 0.70.

### 15.5 DEF-W3C-06: info-line contrast over a very bright plausible picture (V45)
Cause (my arithmetic): the scrims are fractions of the window height, but the title block's position is fixed in px of the layout. The info line sat at 62.9 % of the height at 1000x640 (402.6 / 640, old u 0.85) and 59.5 % at 640x400 (238 / 400). Since UI-39 it sits at 49.2 % (314.8 / 640) and 55.5 % (222 / 400), nearer the top scrim, so the contrast can only improve; the compact-window ruling below is kept unchanged and not re-measured (the Tester's V45b run is the proof). There the top scrim is already 0 (0 at 62 %) and the bottom scrim is only partly on (solid below 74 %, 0 at 48 %): alpha about .52 at 1000x640 and .40 at 640x400. On a 1280x800 window the same line is at 51 % and gets the full help; on 1920x1080 it is at 45 %. So the small windows are the ones that lack scrim, while the band they cover had only 96.6 / 78 px of open hero to lose (203.6 / 94 since UI-39).
Ruling: strengthen, do not relax the limit. The 4.5 limit stays at all four windows for every real picture (a pure white hero cannot occur; the Tester's very bright plausible fixture is the real worst case, and the mockup keeps the pure white test). For compact windows (`max-height: 700px`, which is 1000x640 and 640x400 and nothing else of the four) the bottom scrim stays .90 solid from the bottom to 26 % but reaches 0 at 66 % of the height instead of 52 %. Resulting alpha at the info line: about .65 at 1000x640 and .58 at 640x400 (the light that gets through drops to about 0.7 of today's), enough for a contrast of about 6 against the readings of 4.34 and 4.16 (to be confirmed by measurement; if a reading is below 4.5, raise the solid part to .94, never lower the limit). The top zone, the dim (.32) and the brand-scene scrim (.28 / .50) are unchanged; windows of 1280x800 and above are byte-for-byte unchanged (V43).
- **V43b** At innerHeight <= 700: the bottom scrim is .90 (+/- .03) solid from the bottom to 26 % and 0 at 66 % (+/- 1 %); above 700 it is V43 as written. (Amended, 15.8: the same compact rule holds over the brand scene with alpha .50, see V81.)
- **V45b** With the Tester's very bright plausible fixture, blur on and off, at 1000x640 and 640x400: the info line (`--text-2`) and every other text reach at least 4.5, measured by the method of section 7 (40 x 20 px box, text pixels excluded). The report names the fixture and the measured minimum. (Amended, 15.8: V45b also holds at 1280x800 and 1920x1080 with blur off, and over a generated scene (the Tester's noise fixture: every hero rejected, system Super Nintendo and Game Boy Advance, plus Turbografx/PC Engine `#ffd24d`, the lightest tint) at 1000x640 and 640x400: title and info line at least 4.5. The scene is exempt from nothing; the limit is 4.5 everywhere.)

### 15.6 The four gaps and DEF-W3C-04
1. **R42 vs R78: reading B is the design.** The first visit to a tab puts the focus on its first tile (R42); a revisit restores the remembered game (R78, which is the specific rule). The BA should reword R42 to "the first time a tab is opened". No visible change, no user decision.
2. **Settings back control.** Sidebar row "Home screen" + Esc/B (the R5 words) is already a way back and a visible one, with no new control in a settings screen that Settings must keep clean. A visible "‹ Home" is not specified. Because it would add something to a screen the user approved, the PM may put this to the user:

| Option | What the user sees | Cost | Verdict |
|---|---|---|---|
| A. As built: sidebar row "Home screen", Esc, B | no change | none; the pad user has B, the mouse user the row | Recommended |
| B. Add a visible "‹ Home" pill at the top of Settings | one more control, a second way to the same place | new layout in all Settings tabs, new criteria, extra focus stop | Not recommended |

3. **Empty Games tab copy** (section 10, row added): "No games to show" (title) and "Check which systems are switched on in Settings." (line). It appears only when the library has games but every system is switched off; the line names the one real cause; same title and line sizes as the other empty tabs (V98 applies). It is a new string; the PM may mention it to the user on the next review, no layout is affected.
4. **Tile backdrop wording.** Replace "pre-blurred copy" with: "a small copy of the picture (24 x 24, made once per cover and cached), stretched to the tile and smoothed by the browser, darkened (mean luminance at most 0.6 x the picture, V23); no `filter`, no per-tile blur pass". Built as described, so it meets the spec; sections 3.3 and 8 now read this way in meaning.
5. **DEF-W3C-04 (Engineer's).** Expected behaviour is V52 as written: after a mouse move (any `mousemove` with real movement) `data-input="mouse"` is set, the current tile shows no ring, and the next key or pad press restores the ring on the focused element with no click. The Tester repeats it after the keyboard.

### 15.7 Also changed
V9 (separator) at the narrow bar: margin 8u each side below 1280 css px wide (+/- 1). The section 6 row "Narrow window 1000x640" stays true: only the open band gives, plus the paddings above. Count of criteria: V1-V106 (V43b and V45b are amendments of V43 and V45). The Engineer's handoff and the retest set: `home:open` at 1000x640 with four tabs, `home:states` (banner, toast), `home:menu-bottom` with 3 slots at all four windows, then the Tester's four-window measurement.

### 15.8 DEF-W3C-10: contrast just under 4.5 at 1280x800 blur off and over a light scene at 1000x640
Ruling: **the limit stays 4.5:1 and the approved look is not touched.** Fix (a), in two small parts; (b) is refused. Reasons: both failures are the same cause as 15.5 (the info line sits low in a short window, or the picture is not blurred, so the brightest pixel in the 40 x 20 box counts instead of the mean); darkening the scene's lightness (b) would change the approved SNES/GBA/PC Engine scenes at every window.
1. **Scene, compact windows (innerHeight <= 700, that is 1000x640 and 640x400 only).** The bottom scrim over the brand scene is `rgba(9,11,16,.50)` solid from the bottom to 26 % and 0 at 66 % (was 0 at 52 %); the top scrim, the vignette and the scene art are unchanged; at 1280x800 and above nothing changes (byte for byte), so the approved mockups hold. Computed (scrim arithmetic of this spec on the real scene CSS rendered in Chrome, all 32 colours of `ui/src/lib/systems.js` plus the grey fallback `#8b93a7`, `--text-2` #c4cad8 info line, `--text` #e8eaf0 title, box method of section 7): before at 1000x640 the info line is 4.31 (pce), 4.44 (gba), 4.55 (nds), 4.57 (wonderswan), every other colour 4.6 or more; at 640x400 4.37 (pce), 4.43 (gba), 4.54, 4.57. After: 4.99 (1000x640) and 5.14 (640x400) as the worst (pce), title 6.58 / 6.27. At 1280x800 the same computation gives 4.55 (pce), 4.65 (gba) and 1920x1080 5.22: they pass, with a thin margin that no change is asked for. My model reproduces the Tester's info line within 0.05 (gba 4.44 against 4.48) but not the title (SNES 4.33 against 5.63 modelled; the Tester's page has something in the title box that my static render lacks), so the title gain is stated as the model's +1.15 and the Tester's measurement decides. If a reading is still under 4.5, raise the scene's compact alpha to .60 (model: 5.55 info, 7.13 title); never lower the limit.
2. **Blur off, picture.** The stage picture's opacity is .45 (was .5; V47 tolerance was +/- .05 so the old value was inside it). The flat blur-off look is the TA's fallback, not the approved blur-on look; blur on is unchanged. Estimate: the brightest pixel next to the info line at 1280x800 drops to about 0.79 of its luminance, contrast from 4.46 to about 5.1; the Tester measures. The blur-off result at 1000x640 (5.54) and 640x400 (5.45) only goes up.
Condition for (b), not applied: the maximum luminance next to the text must be at most 0.090 for `--text-2` and 0.139 for `--text`; it would mean a visibly darker SNES, GBA, PC Engine, NDS and WonderSwan scene, which is the user's choice if ever wanted.
Retest: `home:contrast` adds (1) blur off at 1280x800 and 1920x1080, (2) a scene hero (noise fixture) at 1000x640 and 640x400 for the colours above.

## 16. UI-31: Home is the screen the app opens on (Designer, 2026-12-09; CD-007 Q1-Q4 = A)

Scope: no new screen and no new layout. Home and its Welcome state are the approved ones; what is new is that they are now the FIRST thing seen, so the first second (before the data is there) has to look intentional. Requirements: `docs/01-business-analysis/spec/ui-09-home.md` R7, R8, R16, R80, R81, R82; open questions Q8-Q13 of its section 15. Sizes, `--u`, safe x and the tokens are those of section 7; `u` = design px, safe x = 0.05 x window width (96 / 64 / 50 / 32 px at 1920 / 1280 / 1000 / 640 wide), `--u` = 1 / 0.7 / 0.7 / 0.5 (0.85 before UI-39). The app has one theme (dark); the numbers below are dark. The one light-versus-dark matter is the window's own colour before the first paint (V121), which depends on the OS appearance and is checked in both.

### 16.1 The frames (no new picture is needed)

No new layout means no new mockup: the existing generated PNGs in `mockup/` are the reference frames, and nothing is edited by hand. A transition frame (the middle of a cross-fade) cannot be a PNG; it is checked by sampling (V122-V123).

| Frame | When | Reference picture | What the Tester compares |
|---|---|---|---|
| F0 | cold start, window shown, the library list has not arrived (`app.loaded` false) | `mockup/loading-1920.png`, `loading-1280.png` (brand scene, 8 flat tiles, two grey bars; no tabs, no search, no Play, no panel) | V66, V25, V121-V123 |
| F1 | cold start, library with games, data arrived, no key pressed yet | `mockup/home-1920.png`, `home-1280.png`, `home-1000x640.png`, `home-640x400.png` (ring on the first tile, "Continue" chip, Resume or Play Game, panel) | V107-V114 |
| F2 | cold start, first run, empty library, data arrived | `mockup/empty-1920.png`, `empty-1280.png`, `empty-1000x640.png`, `empty-640x400.png` (Welcome over the brand scene, first button focused) | V115-V120 |
| F3 | any later showing of Home in the same session | as F1, but focus per R78 | R78 (not changed) |

There is never an "F-1": no Library frame, no sidebar frame, no empty window before F0 (V107).

### 16.2 Home at cold start with a non-empty library (F1)

Dark theme only. "Window" = the four sizes of section 7.

- **V107** The first frame the user can see after the window is shown is Home (F0 or F1), never the Library. Method: start the real page with a MutationObserver installed at document start (the `ui-shots` harness) and with the overview call delayed 1500 ms; the Tester records frames every 16 ms (or 60 ms steps) from the window show. Expected: the Library root, the sidebar and the rail are never in the DOM before Home has mounted (count 0), and in no frame is a region of 240 px (sidebar) or 52 px (rail) at the left edge filled with `--surface` `#0f121a` (+/- 2 per channel). Tolerance: 0 frames.
- **V108** Home root box: x 0, y 0, width = window width, height = window height (+/- 0); no sidebar or rail box with width > 0 exists on Home (this is also V1-V6 at cold start).
- **V109** Focus at F1: `document.activeElement` is the first tile of the Games tab (data-index 0), no later than the frame in which the tiles are first painted. Its ring (when the input mode is not "mouse") passes V50 and V51; its scale is 1.12 (+/- 0.01); its box top = shelf viewport top + 8.96u (V73, +/- 1). Before any key press the initial input mode must not be "mouse" (the ring is visible; the real WKWebView / WebView2 behaviour of a script focus is not verified, see 16.7).
- **V110** The hero shows that game: tile 0, the title block text and the hero source (V43-V49: cover, else slot picture, else brand scene tinted by its system) name the same game, the same one the Continue chip marks (R10); title text equals the game's title.
- **V111** Play is ready: the Play / Resume button is enabled (no `disabled`, `aria-disabled` false) in the frame after the data is there, its label follows V35 ("Resume" with slots, else "Play Game"), box per V37-V40 (unchanged) and it is reachable by one Down key from the shelf, or by Enter or A on the focused tile (R33). If the first game is blocked (R11) Play is disabled with the lock and the reason (V-blocked rows of section 6), not hidden.
- **V112** Layout equals the reference: at the four windows the boxes of the cold-start F1 frame equal the boxes of section 7 (V1-V74) with the same tolerances, in particular V73 (shelf top), V74 (open band 440 / 347.6 / 203.6 / 94 px) and V69 (no scrollbar). The cold start is not allowed its own measures.
- **V113** The way to the Library is visible at F1 without any input: the "‹ Library" pill is present, text "Library" (not an icon only), box left = safe x (+/- 1), height 56u (+/- 1), first in the tab order of the bar (V8 unchanged); its label colour `--text-2` over the scene or picture reaches 4.5:1 by the V45 method at the four windows (the 4.5:1 limit, not a new number).
- **V114** Esc and B at F1 with nothing open: the Library shows within 250 ms with its sidebar (expanded or rail as the user left it; the sidebar state is the Library's own and is unchanged); a second trip Library to Home and back repeats with no limit (R81). With the "..." menu or the search open, the first Esc closes it only (V62, V65). Esc never leaves Home with no result and never closes the window.

### 16.3 Home's Welcome as the first screen (F2)

- **V115** No false Welcome: with the overview call delayed 1500 ms on a profile that HAS games, the Welcome title ("Welcome to vuretro") never exists in the DOM or on screen in any frame before the data arrives (0 frames); `data-state` is `loading` until `app.loaded` and only then `empty`, `shelf` or `empty-tab`. Reason: a user with 200 games must not see a "first run" screen for a moment.
- **V116** On a profile with no games, the first frame after the data arrives is F2: title, paragraph and buttons present; no tabs, no search, no shelf, no Play, no "...", no panel (V63 holds); the top bar holds "‹ Library", Settings and the clock only. There is no Library frame between F0 and F2.
- **V117** Focus at F2: `document.activeElement` is the first button ("Import ROMs…") in the same frame in which the buttons are painted; ring per V50, scale 1.04 (V63); a Down, Left, Right or Up key press keeps the focus on a Welcome button or the bar, never on `body` (R21).
- **V118** Layout of F2 as the approved picture (section 6 row "No games at all", `mockup/empty-<size>.png`): title and paragraph text left-aligned, title left edge = safe x (+/- 1) and button row left edge = safe x (+/- 1); title 56u, buttons 72u high, pill radius 36u, gap 16u (V63, +/- 1); the buttons wrap onto a second row when they do not fit (three buttons wrap at 1280 x 800 as drawn); the bottom of the last button row = the bottom of the Play button of the reference F1 at the same window (712 px at 1280 x 800, +/- 1; the Tester reads the other three from F1); every button inside the safe area (V4) and no button box intersects the pad hints row; the optional buttons of 16.5 follow the three in the same row flow with the same metrics. **Difference to settle:** `HomeEmpty.svelte` as read centres the block (`align-items: center`, `text-align: center`), the approved picture is left-aligned at safe x; the Tester's screenshot decides, the picture wins (the Engineer aligns the code, not the picture).
- **V119** Hero at F2 = brand scene, variant A, default colours, no picture, no text (V48, V75-V81); the same scene as F0, so F0 to F2 changes only the foreground, with no re-tint.
- **V120** First game added from F2 (import or Windows game): without a restart Home shows the shelf with that game focused (R80); at every sampled frame (16 ms steps) exactly one of {Welcome, skeleton, shelf} is on screen, never an empty frame; the Welcome title is gone at the end (0 nodes).

### 16.4 The loading moment, no flash and no jump (F0 to F1 / F2)

- **V121** First paint colour: the window's own background before the page paints is dark: the sampled pixel at (width/2, height/2) in the first captured frame has luminance at most that of `#1B1530` (relative luminance 0.014), never white, with the OS appearance set to light and to dark. A white or grey flash is a defect. (Native window colour and the page's `<html>` background; owner: the Engineer / TA, `src-tauri` and `app.css`.)
- **V122** No layout jump from F0 to F1: between the last F0 frame and the first F1 frame these boxes are identical (+/- 1): Home root, "‹ Library", Settings, clock, shelf viewport top, tile 0 box (216u, V25) and its ring top, title block top, Play top, panel box where shown, hint row. Only these may change: tiles gain their pictures or placeholders in the same boxes; the grey bars become the title text; tabs and search appear in the bar's free middle and left of Settings (no other bar item moves; the Settings and clock boxes are identical, +/- 0); Play, "..." and the panel appear in the fixed bottom band. The open band (V74) is the same in both.
- **V123** No flash in the hero: from F0 to F1 the hero goes from the brand scene to the game's picture or scene by the existing cross-fade (opacity only, 150-250 ms, V50-V57 rules), or instantly under reduced motion (V55); sampling 10 frames across the change, the mean colour of the hero region of every frame lies between the means of the first and last frame (+/- 8 % per channel) and no frame has both layers at opacity 0 (no black or white frame). Covers arriving later replace the placeholder in the same tile box with no change of the focus or of the ring.
- **V124** Focus is not stolen: when the data arrives, if `document.activeElement` is `body` (the user pressed nothing) it moves to tile 0 (F1) or the first Welcome button (F2); if the user already moved the focus to a bar item during loading (V66: keys work), it stays there; the data arriving never moves it. Time from data arrival to the focus on tile 0 at most one frame (16 ms + 1 frame).
- **V125** Fast load: when the overview arrives within 100 ms, F0 may last one or two frames; it is the same flat F0 (no spinner, no "Loading..." text, V66), so there is nothing to flicker. When it takes 2 s or more, F0 stays unchanged and still (two screenshots 1 s apart are identical, V25), keys keep working, and no text appears.

### 16.5 Answers to the BA's questions (Designer, 2026-12-09)

**Q8, how a first-time user finds the Library and its sidebar from Home.** Reviewed against the approved picture (`mockup/home-1280.png`, `empty-1280.png`; a real window was not looked at). Finding: **no change needed.** Reasons: (1) the top-left item of the first row is a labelled pill, "‹ Library", the first thing in the focus order of the bar and the place the eye starts; it names the destination (the Library is where the sidebar lives), it is 56u high, 4.5:1 or better (V113); (2) on a pad the hint row shows "B Back" at the bottom right, accurate because Back from Home is the Library (the neutral hint text of R52 is kept; "B Library" would break the one-word hint rule); (3) Esc and B work with no explanation needed, because on a TV-style screen "back" is the first thing everyone tries; (4) three more ways exist after the first visit (the sidebar's first row "Home screen", the menu item, the shortcut), so no one is trapped on either side. Adding a first-run tip or a second "Library" icon would be clutter, and a "seen it" flag would be one more stored value in a design whose rule is to store nothing (R8). The minimum is therefore zero visual change; what is added is the measurable guarantee (V113, V114) that the pill and the keys keep working at cold start. A hypothesis, not a fact: nobody has been observed; if a first-time user is seen not finding it, the first thing to try is the tooltip or accessible name "Back to the Library (Esc)" on the pill (text only, no layout change), and the user decides if more is wanted (Q11 is the PM's watch item for this).

**Q9, does Home's Welcome offer "Try the demo".** Recommended: **yes, the same way as the Library's Welcome**: "Try the demo" only when `demo_available`, and "Rescan" only when a folder is linked but empty, both after the three main buttons, the same metrics (V118). Reason: R35 says Home shows "the same first-run help as the Library's Welcome", the demo is the only way for a first-time user to check video, sound and controls before owning a game, and USAGE.md section 1 already promises it on the Library's Welcome; leaving it out of the first screen the app now shows would take that away by accident. It costs nothing when absent (no placeholder), and nothing changes by default for a machine without the demo, so it is not a user decision. `HomeEmpty.svelte` already has both buttons; the copy table in section 10 now lists them. The BA's R35 wording ("import ROMs, add a Windows game") should then add "and, when available, try the demo" (BA's change, not made here).

**Q10, Esc / B in the Library after Home to Library.** Recommended: **keep it as it is: Esc and B do nothing in the Library (R1, no change), and Home is reached by the sidebar's "Home screen" row, the menu item or the shortcut.** Reason: with CD-007 Q3 = A, B on Home goes to the Library; if B in the Library went back to Home, B would swap the two screens for ever and no button would ever "go up and out": a loop is worse than a button that does nothing. The Library is also the app's real top level (all games, the sidebar, Settings); Home is the shortcut in front of it. The "up one level" rule of the pad is kept on Home (B leaves to the Library) and in Settings opened from Home (B goes back to Home, R5). Nothing visible changes by default, so no user decision; the Tester checks V126.

- **V126** Library, nothing open, Esc and B: the view stays the Library, no error, no window close, no focus loss (`backTarget('library')` is null, existing); the sidebar's "Home screen" row, the menu item and Cmd/Ctrl+Shift+H show Home (V71, R2).

### 16.6 What the Engineer must implement to (design view; the code is the Engineer's)

1. The first view is Home (R7): not a Library frame first; F0 shows from the first paint, with the brand scene and the flat tiles (V107, V122); `app.loaded` false never renders the Welcome (V115).
2. Initial input mode is not "mouse" at cold start (V109); focus goes to tile 0, or the first Welcome button, in the frame the content paints, and only if nothing else has the focus (V124).
3. Native window and `<html>` background dark before first paint, in light and dark OS appearance (V121); the TA/Engineer own the `src-tauri` part.
4. Welcome on Home left-aligned at safe x as drawn (V118), with Rescan and Try the demo only when they apply (Q9).
5. No change to the layout, tokens, `backTarget`, the Library or the sidebar; nothing stored (R8); the "Library" pill label stays (V113).
6. The `ui-shots` scenario `home:cold` (new, Engineer): delays the overview call 1500 ms on a library with games and on an empty one, records frames, checks V107, V115, V122-V125; the empty-profile run checks V116-V120. Saves `real/cold-f0-<size>.png`, `cold-f1-<size>.png`, `cold-f2-<size>.png` for section 8.

### 16.7 What was not verified

- No real window, no real cold start, no frame capture: every number above is a design statement; the reference pictures are the earlier mockups (headless Chrome), not new ones, and no screenshot of the real built page was taken.
- Whether a Library frame or a white window flash appears today (Q12, V107, V121): not run.
- Whether a script `focus()` at mount shows the ring before any key in WKWebView, WebView2 and WebKitGTK (V109); the `:focus-visible` rule differs by engine.
- Whether the Welcome block is centred or left-aligned in the real page: read from the CSS only (V118).
- Discoverability for a first-time user (Q8): judged from the picture and the rules, no one was observed.
- The update toast over Home (Q13, R82 d) was not looked at; it is designed in 16.8 (V127-V138).
- Light theme: the app has none; the OS light appearance was considered only for the window colour (V121).

Criteria added: V107-V126 (20). The Tester's set is now V1-V126.

### 16.8 The update toast (CD-009 B, CD-011 Q14a = A and Q14b = A, 2026-12-09; Designer)

Scope: one quiet, text-only toast when the start-up check finds a newer version, on whichever screen is current when the check finishes (Home, Library, Settings or another view). No new screen, no new layout, no change to the Toasts component's parts. Requirements: `docs/01-business-analysis/spec/ui-09-home.md` R83-R88 (BA's, not edited here). Facts read from the code, not run: `checkAtStart()` waits 4000 ms, then `checkForUpdate({quiet:true})` sets `update.status = 'available'` and `update.version`; the Sidebar pill "Update X available" is the only other signal and is not mounted on Home; `toast()` has kinds info and error, 4200 ms for info, 8000 ms for error, a `✕` and a progress bar; `Toasts` is mounted for the whole app; on Home `.stack.onhome .toast` has `pointer-events: none` (15.3 b); elsewhere the stack is fixed, right 20 px, bottom 20 px, width `min(380px, 100vw - 40px)`, z-index 120, `pointer-events: auto` on the toast. Product reference: none.

**Rulings**

1. **Copy (Q15, final):** one line, `Update {version} available`, the same words as the pill (one phrase for one thing). No second line, no "install" instruction, no "View": text only (CD-011 Q14b = A). Reason for not naming where to install: the visible line stays short enough for the narrowest slot (about 22 characters), and About is reached by the existing routes: native Help, About; Settings, Help, "About..."; the sidebar pill in the Library. The `title` and the live-region text carry the same line.
2. **Look:** the existing information toast, unchanged (check-mark icon, `--text` weight 500, `✕`, progress bar), because CD-011 asks for no change to the component. Known small mismatch: the check mark reads as "done", not "news"; a different icon (an up arrow) would be a cosmetic change of the Engineer's component, left to the PM as an optional follow-up, not required here. The words carry the meaning.
3. **Quiet:** it never receives focus on show, never moves `document.activeElement`, never calls `focus()`; no sound, no dialog, no window raised. The live region is `role="status"` / `aria-live="polite"`. Esc and B keep their meaning (on Home: leave to the Library, V114). The toast has no action. Its only controls are the ones the toast already has: `✕` and the hover pause of the bar; no keyboard or pad route is added or needed.
4. **Pointer:** on Home the toast keeps `pointer-events: none` (V105, DEF-09), so nothing under it is blocked (the existing `✕` is then reachable by Tab only, as today). On the Library and Settings the existing stack behaviour applies unchanged (the toast takes the pointer; `✕` works with the mouse; hover pauses the bar).
5. **Duration:** 4200 ms (+/- 300) visible, the `toast()` default for information, as R84 (c) says (plus the 240 ms entrance); removal is instant, as the existing toast. Designer note: with no action to read about, 4200 ms for a 22-character line is enough; a longer time was considered and not applied because it contradicts R84 (c).
6. **Reduced motion:** the entrance animation is off (the existing `.toast` rule); the progress bar is the existing linear indicator and is not changed; the duration is unchanged.
7. **Blur and contrast (computed from the tokens):** fill `color-mix(in srgb, var(--surface-2) 94%, transparent)` with `backdrop-filter: blur(14px)`; when the blur is off or the machine is weak (R29) the fill must be 100 % `--surface-2` and no backdrop filter. Text `--text` #e8eaf0 on the toast: 15.05:1 over a black backdrop, 12.71:1 over white (worst cases of the 6 % that shows through), 14.8:1 or better opaque. Icon `--ok` #9be36b on its 14 % chip: 8.61:1 / 7.08:1; against the toast fill 11.72:1 / 9.90:1. The `✕` in `--faint` #737b94: 4.30:1 / 3.63:1, a control glyph, so the 3:1 limit applies and holds. Everything text is at least 4.5:1 (V135). The outline `--border` is 1.11:1: decoration only.

#### 16.8.1 When it appears: one rule, three screens

The toast is a state with a condition, not a timer. It is created **once per session in total, on the screen that is current when the conditions first hold**; it is not created again on another screen (R87; the flag lives in memory, nothing stored, R8). It never needs a screen change to be seen: if the user is in the Library at 4.5 s, the toast shows there.

| # | Condition | Home | Library, Settings, other views |
|---|---|---|---|
| a | the start-up check set `update.status = 'available'` (a manual check in About or Settings never makes a toast; automatic check off: no toast) | yes | yes |
| b | `app.loaded` is true; on Home also the state is `shelf` or `empty-tab`, not `loading`, not the Welcome | yes | `app.loaded` only |
| c | at least 1500 ms (+/- 100) since the first F1 frame with the focus on tile 0 (V109) | yes | not needed (no first-tile ring) |
| d | no game running (`app.playing` empty) and no "..." menu, search box, rename field or dialog open | yes | not needed |
| e | no other toast on screen | yes (the slot holds one line) | not needed (the stack stacks them, newest on top) |

It waits while a Home condition is false and shows at the first moment they all hold. If the user leaves Home to the Library or Settings (or any other view) while it waits, it is not cancelled: it shows there at once, by the right-hand column (this replaces the earlier "cancelled when the Library is shown"). Once it has been shown on any screen, it is never shown again that session, including when it left by time or by `✕`.

Typical timeline: window shown 0 ms, check starts at 4000 ms, answer about 4500 ms or later, toast at the later of that answer and (F1 + 1500 ms) on Home, or the answer (with `app.loaded`) on the Library.

#### 16.8.2 Home: slot, banner, Welcome

- **Slot:** the existing Home toast slot (V105): left = safe x, bottom = Play top - 24u, right <= panel left - 24u, height <= 56u (about 46u for one line), one line, ellipsis. It lies over the open band, never on the shelf, title block, Play, "..." or the panel.
- **Playing banner:** no update toast while a game runs (condition d); it waits and shows when Home is shown again with the conditions true. Reason: the banner and its Stop button share the slot and an information line is not worth covering the Stop button, even though the toast is pointer-transparent. This is stricter than R88 (a) (which lets the toast take the banner's slot for its duration); the BA's text is not changed here; if the BA's text stays, V105-V106 already cover that case and condition d can be dropped without any other change.
- **Welcome (F2):** no toast while the Welcome shows. At 1280 x 800 and narrower the three buttons wrap onto two rows (V118); the first row then lies exactly in the slot (the slot bottom is 24u above the Play top and the first row's bottom is 88u above the last row's bottom), so the toast would cover the focused first button for its whole life. If the Welcome goes away on Home (first game added, R80), the toast follows 1500 ms after the shelf is first painted; if the user opens the Library or Settings first, it shows there. This is stricter than R88 (b) ("shows over the Welcome state"); see the table in 16.8.4.

#### 16.8.3 Library and Settings: nothing new, one check

They use the existing stack as it is today (fixed bottom-right, 20 px from the right and bottom, width up to 380 px, wrapping allowed, stacked above one another with a 10 px gap, newest on top). It cannot cover the sidebar or the rail (they are at the left edge), the Settings tab list (left) or the top bar; it covers the lower right corner of the content for 4.2 s and the `✕` stays clickable. On a window 640 px wide the 380 px toast spans 59 % of the width; accepted for 4.2 s. The Library's own bottom-right content (action buttons, scrollbar) was not looked at, so what is covered there is not verified (16.8.6).

#### 16.8.4 Decision table (one design choice that departs from the BA's R88)

| Case | Option | What it does | Recommendation |
|---|---|---|---|
| Welcome on Home | A. Wait until it is gone (ruled above) | Never hides the focused first button; the toast comes later, or on the Library | **yes** |
| | B. Show over it (R88 b as written) | Same slot at once; hides the first button row at 1280 x 800 and narrower for 4.2 s | no |
| Playing banner | A. Wait until the game ends (ruled above) | Stop is never covered | **yes** |
| | B. Take the banner's slot for its duration (R88 a as written) | Banner returns afterwards (V106); Stop is covered but clickable | acceptable, if the BA's wording stays |

Neither case changes what the user decides in CD-011; they are the Designer's ruling on collisions. The BA and PM settle R88 (a) and (b) one way or the other; the checks V138 follow the recommended option.

#### 16.8.5 Measurable checks (dark theme; windows 1920x1080, 1280x800, 1000x640, 640x400; `u`, safe x as in the section 16 header)

Fixture: a library with games, the update API mocked to answer `available` with version `9.9.9` at 4500 ms; a second run with the overview delayed 6000 ms; a third on an empty library.

- **V127** Copy and kind: exactly one toast node; its text is `Update 9.9.9 available` (one line, no second line, no button other than the existing `✕`); `role="status"`; `title` equals the text.
- **V128** Home slot: left = safe x (+/- 1); bottom = Play top - 24u (+/- 1); right <= panel left - 24u (+1); height <= 56u (+1); no intersection with the shelf, title block, caption, Play, "..." or the panel (the method of V105); the toast box has computed `pointer-events: none`.
- **V129** Timing on Home, not in F0: with the overview delayed 6000 ms the number of update toast nodes in every frame from window show to `app.loaded` is 0; insertion time minus the first F1 frame with focus on tile 0 is 1400..1900 ms; with a fast overview (100 ms) insertion is at the check's answer, 4500 ms (+ 200) after window show, never earlier.
- **V130** No competition with the first ring: from 100 ms before to 600 ms after insertion on Home, tile 0's ring box and scale (1.12 +/- 0.01) are unchanged (box +/- 0) and `document.activeElement` is the same node in every frame (0 changes); the toast box does not intersect the ring box.
- **V131** Quiet: during the toast's life `document.activeElement` never becomes a node in the toast on show (0 frames; the existing `✕` is reachable only by an explicit Tab); there is no element in the toast other than the icon, the text, the `✕` and the bar; Esc or B on Home with the toast shown still takes Home to the Library within 250 ms (V114); no `focus()` call from the toast code (read).
- **V132** Home pointer: `elementFromPoint` at the centre of the toast returns an element under the toast (not the toast); the Stop button, when the banner is up, is clickable (`elementFromPoint` at its centre returns the Stop button).
- **V133** Duration: from insertion to removal 4440 ms (+/- 300) = 240 ms entrance + 4200 ms, measured with no hover; with `prefers-reduced-motion: reduce` the entrance has no transform or opacity animation (computed `animation-name: none` on the toast, final position on the first frame) and the duration is the same.
- **V134** Library and Settings: with the Library (and with Settings) as the current view at the check's answer, one toast appears, right = window width - 20 (+/- 1), bottom = window height - 20 (+/- 1) when alone, width <= 380 (+/- 1) and <= window width - 40; its box does not intersect the sidebar or rail box, the Settings tab list or the top bar (0 px overlap); `document.activeElement` is unchanged; the `✕` click removes it within one frame.
- **V135** Contrast, by the V45 method (the real pixels behind the toast, worst-case scene, blur on and off, four windows on Home; the Library background as it is): text 4.5:1 or better (expected 12.71 or more), icon against the toast fill 3:1 or better (expected 9.90), `✕` 3:1 or better (expected 3.63); blur off: the fill is the opaque `--surface-2` (+/- 2 per channel).
- **V136** Once per session across screens: in one session the toast appears at most once in total; after it shows on any screen it adds 0 nodes on Home, Library, Settings (navigate Home, Library, Settings, Home for 10 s); a second `available` result with the same version, or a check the user starts in About, adds 0; automatic check off: 0 nodes on every screen (6 s observed).
- **V137** Home waiting and moving: with the Welcome shown, a game running, a menu or the search box open, or another toast on screen, the toast node count on Home is 0; the toast appears 1500 ms (+/- 100) after the last such condition ended if Home is still current; if the user opens the Library or Settings during the wait, it appears there within 300 ms of the view being shown (and `app.loaded`), and not again on Home afterwards (V136).
- **V138** Welcome and banner frames: F2 at all four windows has 0 update toast nodes (V118 button boxes unchanged); with the banner shown the Stop button box is intersected by 0 toast boxes (the toast is not shown); when the banner is gone and the toast shows, V128 holds.

#### 16.8.6 Mockup, and what was not verified

- **No new mockup**: no new layout; Home uses the V105 slot, the Library and Settings use the existing stack. The Engineer's `ui-shots` scenario `home:update-toast` (the three fixtures; also a Library and a Settings frame) saves `real/update-toast-<screen>-<size>.png`, and the Designer compares them with the numbers above for section 8 (generated, nothing drawn by hand).
- Not run: no real window, no real update check, no frame capture. Contrast is computed from the tokens, not measured on the real page. The 1500 ms is a design choice from the cold-start timings and was not tied to real load times; nobody was observed.
- The Welcome overlap (16.8.2) comes from the drawn picture and V118, not from the real page.
- What the toast covers in the Library's bottom-right corner, and how it sits with an open dialog (z-index 120 against the dialog layer), were not looked at.
- Whether `app.playing` is set during game launch and the name of the Home state flag are for the Engineer to confirm in code.
- Whether the existing toast already uses a flat fill when the blur is off was not checked; if not, it is a small defect of the existing toast and V135 covers it.
- Light theme: none.

Criteria added: V127-V138 (12). The Tester's set is now V1-V138.
