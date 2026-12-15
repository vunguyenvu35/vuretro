---
id: UI-GUIDE
status: current
date: 2026-12-11
author-role: designer
sources: ui/src/app.css (tokens), docs/03-design/*/screen-spec.md, scripts/ui-shots.mjs
links: docs/03-design/UI-09/screen-spec.md, docs/assets/brand/README.md, docs/02-architecture/ARCHITECTURE.md
---
# UI

The app is built with Tauri v2 and Svelte (`ui/` for the frontend, `src-tauri/` for the Rust side). Start it with `make dev`.

> The screenshots below are the real UI rendered with **sample data** (made-up game names), so they can be regenerated without ROMs. Interactive design reference: https://claude.ai/artifact/TFnBEM1GyQF9oLw4edGJAn

## Style

- Dark background `#090B10`, surfaces `#0F121A` / `#131724`, border `#1C2130`
- Amber accent `#FFB347`, one color per system: Neo Geo amber, PlayStation cyan `#5AD1FF`, SNES purple `#B79CFF`, GBA green `#9BE36B`, Windows blue `#6ea8fe` (D16, 2026-12-08: the same colour on Home, Library tiles and the sidebar rail; `systems.js` `windows: '#6ea8fe'`; contrast 5.25:1 on the tile, 7.75:1 on `--surface`, spec UI-09 V88-V95)
- Brand: magenta `#FF4F8B` + amber play-button mark, see [docs/assets/brand](../assets/brand/README.md)
- Fonts (bundled, work offline): Space Grotesk (headings), Inter (body), JetBrains Mono (files, keys), Press Start 2P (cover titles)
- CRT effect: scanlines on covers and the hero preview
- **`--text-2` `#c4cad8`** (proposed with UI-09, not in `app.css` yet): secondary text over artwork or a hero (4.5:1 on the darkest allowed scrim; `--muted` is for text on `--bg` and the surfaces only)
- **The rail (folded sidebar)**: icons only, one centre line (x 32), no number anywhere (counts and names live in the tooltip, not on the icon); groups are separated by a 1 px hairline, not by a blank heading row. Every rail item has an `aria-label` and a custom tooltip (name, and the count after " · ", e.g. "Nintendo 64 · 32 games") to the right of the rail: 400 ms after a pointer rests, at once on keyboard focus, hidden by Escape, never blocking clicks or shifting layout, clamped inside the window, no motion under `prefers-reduced-motion`. Criteria: `docs/03-design/UI-03/screen-spec.md`. Hover in the rail shows only the fill: no 2 px nudge, the icon stays on x 32 (the expanded sidebar keeps the nudge); criteria: `docs/03-design/UI-06/screen-spec.md`. Sidebar hover (rail and expanded): the fill is `--hover` (8% `--text` in `--surface`, 1.19:1), never the active row's `--surface-2`, so hover, active (accent text + 3 px bar) and focus (2 px accent ring) are three distinct states; criteria: `docs/03-design/UI-10/screen-spec.md` (UI-10, after UI-06).

## Screens

The full list of screens, panels, dialogs and overlays with entry points, exits, states and use cases, plus the flow maps, is in [SCREEN-INVENTORY](SCREEN-INVENTORY.md).

### Library

![Library screen](../assets/images/app-library.png)

Sidebar (Library: All / Recent / Favorites; Systems with game counts; ROM folder) · search (`⌘K` on macOS, `Ctrl+K` elsewhere) · "Continue playing" hero · cover grid sorted by Recent / A–Z / Size · details panel with core, file, BIOS state, play time and favorite. **Play** is locked with a reason when the BIOS or core is missing. Double-click a cover to play. The sidebar folds to an icon rail with the panel-and-chevron button (always visible, quiet: flush top right of the brand row; in the rail a row under the logo; ‹ folds, › opens) or with `Ctrl/⌘ B`. The sidebar list's scrollbar shows only while it scrolls and takes no width (design: `docs/03-design/DES-17/screen-spec.md`).

![Welcome screen](../assets/images/app-welcome.png)

First launch, before any ROM folder is chosen, shows a welcome screen with **Choose ROM folder** and, when the runner is built, **Try the demo** (the fake test core, no ROM needed).

### PC install wizard: archives (WIZ-ARCHIVE, design approved-for-build 2026-12-14, not built)

The wizard (`PcWizard.svelte`) also takes `.zip`, `.7z` and `.rar` on its **Requirements** step: no new step. While an archive is read and unpacked the step shows one working card (spinner, clock, an 8 px bar and "X GB of N GB" only from real byte counts, never a percentage the app does not know), the footer Cancel reads "Cancel unpacking" (Esc and B do the same; at 2 GB or more it asks first), and a sentence "This can take a long time for a big game..." appears from 2 GB. Outcomes: a result card ("Installer found", "Installed game found", "Disc image found"), one inline radio list when the content is ambiguous (at most 5 rows, the likeliest pre-selected, "None of these" last), or a notice block (`--bad` border, a leading "⚠", a title line and one line saying what happens next and that nothing was changed). New wizard parts reuse `.card`, `.warn`, `.working`, `ConfirmDialog`; no new colour. Leftovers removed at the next start are silent (log only). Strings, 44 measurable checks (VW1-VW44) and the mockups: `docs/03-design/WIZ-ARCHIVE/screen-spec.md`. Known gap: the wizard's text is fixed px (14 / 12), below the reading rule above, and `--faint` hints are 4.45:1.

### Home (couch screen) — built (UI-09; scale and selection frame changed by UI-39, system filter UI-40)

Status: the design is a draft that the user has not approved (design gate). Full spec (numbers recomputed for UI-39 on 2026-12-11), mockup PNGs (drawn before UI-39) and the 138 measurable checks (V107-V126: the first screen, UI-31; V127-V138: the update toast, CD-009 B and CD-011): `docs/03-design/UI-09/screen-spec.md`; requirements `docs/01-business-analysis/spec/ui-09-home.md`. When it is built, this section gets the real screenshot.

A second mode next to the Library, and the screen vuretro opens on (UI-31, CD-007: at every start the app opens on Home, with the Welcome state when the library is empty; the last screen is not remembered, nothing is stored, and there is no "Start in" setting; Esc / pad B on Home still goes to the Library, so the Library and sidebar are one key or the "‹ Library" button away; this replaces the earlier rule "the Library stays the start screen"). One full-window screen, no sidebar: a full-bleed hero (the focused game's cover, else a plausible save-state picture, else a generated gradient; always blurred and dimmed), top to bottom: a top bar (‹ Library, tabs Games / Recent / Favorites, search, settings, clock), **one row of square tiles right under the bar** (the current tile enlarged at the left edge), the title block (title, system, last played) right under the shelf, an open band where only the hero shows, then at the bottom a big **Play Game / Resume** button with a round **…** menu on the left, and a progress panel (play time, save states) with the pad hints on the right (`A Play`, `B Back`, neutral text labels). Opened from a "Home screen" row at the top of the sidebar (also in the rail), from a menu item and with `⌘/Ctrl + ⇧ + H`.

Design rules that Home introduces (apply them to any 10-foot screen):

- **One scale number.** Sizes are written in design px at 1080p and multiplied by `--u = clamp(floor, min(h / 1080, w / 1920), 2)`; floor **0.70** (UI-39, CD-016, 2026-12-11; was 0.85) for a window of at least 1000 x 640 (desktop distance), 0.5 below (200 % zoom). Body 24 px at 1080p (16.8 px at 1280 x 800, 18.9 at 1512 x 982), titles 40, nothing under 20 x `--u`. **Reading rule (amended, CD-016 Q3):** at 1920 x 1080 and above body text is at least 24 px at 1080p (the TV rule); in a smaller window body text is at least 16 px and the smallest text at least 14 px (computed CSS px). Contrast rules are unchanged (4.5:1 over artwork with a scrim, ring at least 3 px at 3:1).
- **Safe margins 5 %** (`5vw` / `5vh`) for every control; only the hero bleeds to the edges.
- **Tiles are a fixed 184 x 184 square (UI-39; was 216); the picture is contained, never cropped**, over a blurred copy of itself; screenshots scale pixelated, box art smooth; a missing cover is a gradient with the system icon and the title. Focused tile x1.12 (clearance to the neighbour at least 8 px), the shelf is focus-anchored (the current tile stays at the left edge), the other tiles are 78 % bright.
- **Windows game tiles (UI-PCART, approved direction 2026-12-14, spec `docs/03-design/UI-PCART/screen-spec.md`; built and merged, steps 1-6, main 61526d7, NOT yet accepted: the stakeholder has not looked at it on a real screen, backlog item not Done):** with no manual cover a Windows tile shows the game's own exe icon, else a generated monogram, in one 96u rounded plate (left/top 44u, radius 22u) over the unchanged system-blue tile, with one 22u title line at top 146u; icons of 96 px and up are smooth and contained, 32-95 px are pixelated at an integer factor, under 32 px or near-empty icons fall back to the monogram (hue pair from an FNV hash of the title, white text, at least 4.5:1); a 150 ms crossfade when the icon arrives (none under reduced motion); consoles, manual covers, the hero and focus states are unchanged; Library screens await the stakeholder (options A/B/C in the spec). Checks VW-PCART-1..24.
- **One focus ring for everything (the shelf selection is one fixed frame at the slot, always shown, any input, see below):** a dark gap of `max(2px, 3u)` (`--bg`) then `max(3px, 4u)` of `--accent`; the focused tile and Play also grow (never the ring alone). The mouse shows hover only on controls; the selected tile is always marked by the frame.
- **Hero:** picture blurred `32u` (the real page draws it on a small canvas, not a CSS filter), dimmed `.32`, with a top scrim `.64` over the bar, shelf and title block (down to 46 % of the height) and a bottom scrim `.90` over the buttons, panel and hints (up to 26 %); the open middle band holds no text and shows the artwork; text over it must reach 4.5:1 even over a pure white picture, which is why secondary text uses the new token **`--text-2` `#c4cad8`** (`--muted` is not enough over artwork). Blur off (slow frames, reduced motion, setting Off): no filter at all, a dim, contained, pixelated picture over the same scrims.
- **Windows components retry (BASE-RETRY, draft, awaiting approval; spec `docs/03-design/BASE-RETRY/screen-spec.md`):** a game's menu gets "Retry Windows components" (after "Program and Windows settings…"; shown only while a base-step failure is recorded; disabled while the game is being set up or running); a failed base step shows a non-blocking notice in the setup card (warning icon, one plain reason line, how to retry, X, gone after 12 s); the setup footnote no longer promises "after that it starts at once" (now "The first time can take a few minutes."). Retry runs at once with the setup card (footnote "Trying the Windows components again…"). Checks VW-BR-1..30.
- **Brand background (no picture):** a static scene drawn from the logo (`docs/assets/brand/logo-mark.svg`): night gradient `#1B1530` to `#0B0916`, a three-glow aurora in magenta `#FF4F8B` / amber `#FFB93B`, the mark oversized and cropped at 15 % opacity, a corner vignette. Used for games with no usable picture (tinted by `colorOf(system)`, so a Windows game is blue `#6ea8fe`), the empty library and loading; behind real artwork only a faint bottom-corner glow. Pure SVG/CSS (at most 12 KB, no raster, no filter), no ambient motion. Variants B (horizon grid) and C (pixel dust) are in the spec for the user's choice.
- **Motion:** 150-250 ms (tile 200, shelf 220, hero cross-fade 200, press 150), only `transform` and `opacity` animate (the focus ring appears at once), never blocks or queues input, none under `prefers-reduced-motion`; nothing animates while idle (loading tiles are flat, "Starting…" is text).
- **Selected-tile cue, pin during a drag, and shelf size (UI-39, approved 2026-12-11, CD-016; built and merged, NOT yet accepted: the stakeholder has not looked at it on a real screen, backlog item not Done):** one fixed selection frame (the ring, 206u box) at the left slot, outside the moving strip, always visible with any input (mouse, keyboard, pad); the tile inside it is lit (100 %, 1.12 at rest), every other tile is 78 % (an overlay, not a filter); during a drag every tile is 1.00, tiles pass through the frame, the caption shows the game inside the frame (plain text swap), hero, Play and panel update on release; the tile is 184u, the pitch 212u, the shelf band 224u, the caption top at `sy` + 320u. Spec and checks VF1-VF19: `docs/03-design/UI-39/screen-spec.md` (it also lists the UI-09 and UI-32 numbers to recompute).
- **System filter (UI-40, approved 2026-12-11, CD-017; built and merged, NOT yet accepted: the stakeholder has not looked at it on a real screen, backlog item not Done):** a pill button "System: All" first in the top bar's right group (before Search); a menu of the systems that have games, named and ordered as in the sidebar, with counts; one system or All, session only; it narrows tabs, search and the Continue game together; hidden when fewer than two systems have games; the chosen state is the name plus a fill plus a menu check mark, never colour alone. Spec and checks VS1-VS18: `docs/03-design/UI-40/screen-spec.md`.
- **Dragging the shelf (UI-32, built; changed by UI-39):** the Home shelf strip (224u band only) can be dragged with the mouse: threshold 6 CSS px (not u), the track follows 1:1, every tile is 1.00 and passes through the fixed frame, the caption shows the game inside the frame, hero, Play and panel do not change until release; on release it snaps to the nearest tile (tie toward the start) with the existing 220 ms slide, 200 ms scale and 200 ms cross-fade, no momentum; rubber-band beyond the ends (max 106u, half a pitch of 212u); wheel and keys are ignored during a drag; cursor `grab` over the whole shelf (also tiles), `grabbing` while dragging; no hint is drawn; reduced motion = instant snap. Spec and checks VD1-VD43: `docs/03-design/UI-32/screen-spec-drag.md`.
- **States by shape or text, never colour alone** (blocked = lock icon + "Unavailable"; selected tab = bold + fill + underline).
- **The first screen is Home, and its first second is designed (UI-31).** Home is the first frame at every start (no Library frame, no sidebar, no white window flash; the window colour is dark before the first paint, in light and dark OS appearance). Until the library list arrives it shows the brand scene and eight flat tiles; the Welcome state is shown only once the list has arrived and is really empty, never while loading. When the data arrives nothing moves (the bar, the tile boxes, the title block and Play keep their boxes) and the focus goes to the first tile (or the first Welcome button) only if the user has not moved it. The way to the Library and its sidebar is the labelled "‹ Library" pill, Esc and pad B, with no extra tip; Esc / B in the Library does nothing, so the two screens never loop. Home's Welcome offers "Try the demo" and "Rescan" under the same conditions as the Library's. Checks: V107-V126.
- **No fact twice:** the title and "Last played" appear once; "Play from the start" is in the … menu only when the game has save states.

Blur is automatic (flat dim fallback on slow frames or reduced motion); there is no Settings control for it: the seventh Settings tab "Home" (Auto / On / Off) that was planned is not built, and Settings keeps its six tabs. Pending Engineer notes from the design: add `windows: '#6ea8fe'` to `SYSTEM_COLORS`; Home entries in the sidebar, the menu and the Shortcuts list.

### Cores & BIOS

![Cores & BIOS screen](../assets/images/app-cores.png)

One card per system (core, extensions, game count, BIOS) with a status (Ready / BIOS missing / Core missing / Off) and a switch. Drop BIOS files on the window, or click the drop zone to browse: vuretro verifies the MD5 (a renamed dump still works) and copies it into `<data dir>/system/`.

### Controls

![Controls screen](../assets/images/app-controls.png)

Everything about input in one place, saved instantly to `<data dir>/config/controls.json` and applied the next time a game starts:

- **Players**: pick the device for Player 1 and Player 2 (Auto, keyboard only, a specific gamepad by name, or disabled) and **Swap** them with one click. Auto means keyboard + first gamepad for P1 and the next free gamepad for P2. A pad chosen by name keeps its player even if the connection order changes.
- **Connected gamepads**: live list; press a button on a pad and its row lights up, so you know which one is which.
- **Button mapping**: per player, every RetroPad button can have several keys and several gamepad buttons. Click **+ Set** / **+ Add**, then press the key or pad button. A key or button belongs to one action per player. Esc cancels. Reset restores the defaults.
- **Stick**: dead zone slider and a switch for using the left stick as the D-pad.
- Reserved keys (Esc, Tab, F2, F5, F6, F7) are runner hotkeys and cannot be bound.

### Settings

The page is a strip of six tabs under the heading: **Display**, **Gameplay**, **Sound** (game settings), then **Data**, **Shortcuts**, **Help** (app). Only the open tab is rendered. The scope bar ("Applies to"), the "Saved" pill and "Reset <tab> to defaults" (All games only; it resets that tab's settings only) show on the three game tabs; Data, Shortcuts and Help need neither the game settings nor the scope. Disk space (`Storage.svelte`) measures when it is created, so only when the Data tab opens. Its group "Left behind by a removed game" (STO-18; item group `leftover`, Clean name `leftover:<id>`) lists the `native/pc/<id>` folders no library game uses, with a line of explanation; its Clean box is the confirmation box with a red warning block. The confirmation box (`ConfirmDialog.svelte`) has an optional `warn` block (red, `--bad`) above the green note: the Remove box of a Windows game and the Clean box of a leftover folder use it to say that the game's saves are deleted. The words of both boxes are in `ui/src/lib/removal.js` (tested). Design: `docs/03-design/STO-18/`.

The tab list, which settings belong to which tab, the stored-value parser and the arrow-key rule are in `ui/src/lib/settingsTabs.js` (tested in `settingsTabs.test.js`). The last tab is kept in `localStorage` under `vuretro.settingsTab` (`app.settingsTab`); `openSettings(tab)` in the store opens the page on a tab (used by "Data and backup…" in the sidebar's add-games menu). The strip is a WAI-ARIA tab list with manual activation: arrow keys, Home and End move the focus, Enter or Space (a press) chooses.

## Notes for development

- `npm run dev` in a plain browser (without Tauri) serves mock data, which is how the screenshots are produced. Deep links for screenshots: `#cores`, `#controls`, `#select`.
- Hotkey hints follow the OS (`⌘` vs `Ctrl`).
