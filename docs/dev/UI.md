# UI

The app is built with Tauri v2 and Svelte (`ui/` for the frontend, `src-tauri/` for the Rust side). Start it with `make dev`.

> The screenshots below are the real UI rendered with **sample data** (made-up game names), so they can be regenerated without ROMs. Interactive design reference: https://claude.ai/artifact/TFnBEM1GyQF9oLw4edGJAn

## Style

- Dark background `#090B10`, surfaces `#0F121A` / `#131724`, border `#1C2130`
- Amber accent `#FFB347`, one color per system: Neo Geo amber, PlayStation cyan `#5AD1FF`, SNES purple `#B79CFF`, GBA green `#9BE36B`
- Brand: magenta `#FF4F8B` + amber play-button mark, see [docs/assets/brand](../assets/brand/README.md)
- Fonts (bundled, work offline): Space Grotesk (headings), Inter (body), JetBrains Mono (files, keys), Press Start 2P (cover titles)
- CRT effect: scanlines on covers and the hero preview
- **The rail (folded sidebar)**: icons only, one centre line (x 32), no number anywhere (counts and names live in the tooltip, not on the icon); groups are separated by a 1 px hairline, not by a blank heading row. Every rail item has an `aria-label` and a custom tooltip (name, and the count after " · ", e.g. "Nintendo 64 · 32 games") to the right of the rail: 400 ms after a pointer rests, at once on keyboard focus, hidden by Escape, never blocking clicks or shifting layout, clamped inside the window, no motion under `prefers-reduced-motion`. Criteria: `docs/work/design/UI-03/screen-spec.md`. Sidebar hover (rail and expanded): the fill is `--hover` (8% `--text` in `--surface`, 1.19:1), never the active row's `--surface-2`, so hover, active (accent text + 3 px bar) and focus (2 px accent ring) are three distinct states; criteria: `docs/work/design/UI-10/screen-spec.md` (UI-10, after UI-06).

## Screens

### Library

![Library screen](../assets/images/app-library.png)

Sidebar (Library: All / Recent / Favorites; Systems with game counts; ROM folder) · search (`⌘K` on macOS, `Ctrl+K` elsewhere) · "Continue playing" hero · cover grid sorted by Recent / A–Z / Size · details panel with core, file, BIOS state, play time and favorite. **Play** is locked with a reason when the BIOS or core is missing. Double-click a cover to play. The sidebar folds to an icon rail with the panel-and-chevron button (always visible, quiet: flush top right of the brand row; in the rail a row under the logo; ‹ folds, › opens) or with `Ctrl/⌘ B`. The sidebar list's scrollbar shows only while it scrolls and takes no width (design: `docs/work/design/DES-17/screen-spec.md`).

![Welcome screen](../assets/images/app-welcome.png)

First launch, before any ROM folder is chosen, shows a welcome screen with **Choose ROM folder** and, when the runner is built, **Try the demo** (the fake test core, no ROM needed).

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

The page is a strip of six tabs under the heading: **Display**, **Gameplay**, **Sound** (game settings), then **Data**, **Shortcuts**, **Help** (app). Only the open tab is rendered. The scope bar ("Applies to"), the "Saved" pill and "Reset <tab> to defaults" (All games only; it resets that tab's settings only) show on the three game tabs; Data, Shortcuts and Help need neither the game settings nor the scope. Disk space (`Storage.svelte`) measures when it is created, so only when the Data tab opens. Its group "Left behind by a removed game" (STO-18; item group `leftover`, Clean name `leftover:<id>`) lists the `native/pc/<id>` folders no library game uses, with a line of explanation; its Clean box is the confirmation box with a red warning block. The confirmation box (`ConfirmDialog.svelte`) has an optional `warn` block (red, `--bad`) above the green note: the Remove box of a Windows game and the Clean box of a leftover folder use it to say that the game's saves are deleted. The words of both boxes are in `ui/src/lib/removal.js` (tested). Design: `docs/work/design/STO-18/`.

The tab list, which settings belong to which tab, the stored-value parser and the arrow-key rule are in `ui/src/lib/settingsTabs.js` (tested in `settingsTabs.test.js`). The last tab is kept in `localStorage` under `vuretro.settingsTab` (`app.settingsTab`); `openSettings(tab)` in the store opens the page on a tab (used by "Data and backup…" in the sidebar's add-games menu). The strip is a WAI-ARIA tab list with manual activation: arrow keys, Home and End move the focus, Enter or Space (a press) chooses.

## Notes for development

- `npm run dev` in a plain browser (without Tauri) serves mock data, which is how the screenshots are produced. Deep links for screenshots: `#cores`, `#controls`, `#select`.
- Hotkey hints follow the OS (`⌘` vs `Ctrl`).
