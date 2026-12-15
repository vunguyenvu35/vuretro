---
id: SCREEN-INVENTORY
status: draft
date: 2026-12-15
author-role: designer
sources: ui/src/App.svelte, ui/src/components/*.svelte and home/*.svelte, ui/src/lib/shellNav.js, homeNav.js, settingsTabs.js, pcwizard.js, store.svelte.js (read, not run); docs/03-design/UI.md; docs/03-design/*/screen-spec*.md; docs/01-business-analysis/USE-CASES.md; docs/03-design/DIAGRAM-STYLE.md; scripts/ui-shots.mjs (headless, mock UI). No reference product.
links: docs/README.md, docs/03-design/UI.md, docs/01-business-analysis/USE-CASES.md, docs/04-wbs/backlog.md (DOC-16.8), docs/06-governance/decisions/CD-020.md
---

# Screen inventory and navigation map

Facts of the code come from main at 61526d7 (UI-PCART step 6, merge e34f434, included): 44 `.svelte` files under `ui/src` (43 before step 6; the new one is `components/ArtPlate.svelte`), every one named in this document (recounted with a script on 2026-12-15). No screen was added: 37 screens, panels, dialogs and overlays, unchanged.

Status: draft (DOC-16.8, CD-020). Only the stakeholder approves it. It lists every screen, panel, dialog and overlay that the code mounts today, how the player gets in and out, and which use case each serves. It was made by reading the source and the design documents; **the app was not run and no window was driven**. What could not be checked is in section 7.

How to read the ids: `SC-` full screen (the `app.view` values and their empty states), `PN-` panel inside a screen, `DL-` dialog (modal, takes focus), `OV-` overlay (menu, banner, toast, tooltip). Use case ids are those of [USE-CASES](../01-business-analysis/USE-CASES.md). Spec = the document that defines the look; "none" means no screen spec exists (the screen is described only in [UI.md](UI.md) or not at all).

## 1. Count

| Kind | Count | Ids |
|---|---|---|
| Full screens (views, with their empty state) | 9 | SC-01 to SC-09 (SC-02 and SC-04 are the "no games yet" states of Home and Library; Settings has 6 tabs, SC-09.1 to SC-09.6) |
| Panels | 11 | PN-01 to PN-11 |
| Dialogs | 7 | DL-01 to DL-07 |
| Overlays | 10 | OV-01 to OV-10 |
| Total | 37 | |

The Windows install wizard (DL-06) is the biggest dialog: seven steps (`intro`, `agreement` (asked once), `advanced`, `requirements`, `destination`, `install`, `summary`, from `STEP_IDS` in `pcwizard.js`); its states are in the WIZ-ARCHIVE spec. Not counted: the base widgets `Modal`, `Select`, `Icon`, `PsGlyph`, `GameTitle` (parts, not places).

## 2. Inventory

### 2.1 Full screens

| Id | Name | Purpose | Entry points | Exits | States (empty / loading / error) | Use cases | Source | Spec |
|---|---|---|---|---|---|---|---|---|
| SC-01 | Home | The couch screen the app opens on: shelf of tiles, hero picture, big Play | App start (every start, CD-007); "Home screen" row in the sidebar; `Ctrl/Cmd+Shift+H`; Esc from Settings opened from Home | Esc or B or "‹ Library" to the Library; settings icon to Settings; Play to the game window | Loading: brand scene and 8 flat tiles, no text. Empty: SC-02. Empty tab or filter: a message in place of the shelf. Error: a toast | UC-05, 12, 15 (UC-01 as Welcome) | `ui/src/components/Home.svelte`, `home/Shelf`, `Tile` (art branch), `ArtPlate`, `Hero`, `HomeScene`, `InfoBlock`, `Actions`, `TopBar` | UI-09, UI-31 (in the UI-09 spec V107-V126), UI-39, UI-40, UI-32, UI-PCART |
| SC-02 | Home, no games (Welcome state) | First run: tell the player what to do | Home when the library list arrived and is empty | The buttons (import ROMs, import a folder, add a Windows game, Rescan, Try the demo); Esc to the Library | Never shown while loading | UC-01, 02, 09 | `home/HomeEmpty.svelte`, words in `lib/welcome.js` | UI-09 (R35, V63) |
| SC-03 | Library | The desktop list of all games: sidebar, search, filters, grid or list, details | Esc or "‹ Library" from Home; sidebar rows (All, Recent, Favorites, a system) | Sidebar to another screen; Home screen row to Home; Play to the game window | Loading: "Loading..." text. Empty: SC-04. No result of a search or filter: not read in the code (see 7). Error: toasts | UC-02, 05, 06, 14, 15, 16, 21, 23 | `Library.svelte` (grid card, list thumb, detail picture and Continue card draw `ArtPlate` for a Windows game), `ArtPlate`, `SortMenu`, `GameTitle`, `GameCore`, `Cheats`, `SaveSlots`, `MacroProfile` | UI.md "Library" only (no screen spec); UI-03, 06, 10, DES-17 for the sidebar; UI-PCART (`docs/03-design/UI-PCART/screen-spec.md`, option B) |
| SC-04 | Library, no games (Welcome) | Same first-run message on the desktop | Library when the list is empty | Same buttons as SC-02 | Words say "linked folder found no games" when a folder is linked | UC-01, 02 | `Welcome.svelte`, `lib/welcome.js` | UI.md ("Welcome screen" picture); UI-09 R35 |
| SC-05 | Programs (native games) | List a program of its own, for example the Road Rash port, and start it | Sidebar row "Programs" | Sidebar | Sidebar shows the count (0 when empty). Inline choice "Which one starts the game?" when a folder holds several programs. Setup log lines while Road Rash builds | UC-22 | `NativeGames.svelte` | none |
| SC-06 | Cores & BIOS | Per system: core, BIOS state, a switch; drop BIOS files | Sidebar tile "Cores" | Sidebar; core options (DL-05) | Status per card: Ready, BIOS missing, Core missing, Off. Core download progress per card | UC-03, 04 | `Cores.svelte`, `CoreOptions.svelte` | UI.md "Cores & BIOS" (no screen spec) |
| SC-07 | Controls | Players, connected pads, button mapping, stick, hotkeys | Sidebar tile "Controls" | Sidebar | No pad connected: not read (see 7). Capturing a key or button blocks the pad navigation and Esc cancels | UC-07 | `Controls.svelte`, `ScopeBar`, `PsGlyph`, `lib/controls.js` | UI.md "Controls" (no screen spec) |
| SC-08 | Macros | Make a key do a combo, turbo or sequence | Sidebar tile "Macros"; "Macros for this game..." in the Library details | Sidebar | Empty: cards only appear for macros that exist; the details say "No macros for this game yet" | UC-08 | `Macros.svelte`, `MacroProfile.svelte`, `lib/macros.js` | none |
| SC-09 | Settings | Game settings per scope and the app's own settings, in six tabs | Sidebar tile "Settings"; settings icon on Home; "Data and backup..." in the add menu; `openSettings(tab)` | Sidebar; Esc back to Home when opened from Home; About and Support from Help | Game tabs wait for the settings to load; Data, Shortcuts and Help do not wait (REQ-SET-16). Saved pill; per-tab reset | UC-17, 18, 13 (renderer through the wizard) | `Settings.svelte`, `ScopeBar`, `ScopedSettingsEditor`, `Storage`, `Backup`; tabs in `lib/settingsTabs.js` | SET-13, UI-10, STO-18 (Data tab) |
| SC-09.1 to .6 | Tabs Display, Gameplay, Sound (game), Data, Shortcuts, Help (app) | See `SETTINGS_TABS`; Data holds Disk space (PN-10) and Backup (PN-11) | The tab strip (arrow keys, Home, End, Enter or Space) | Another tab | Last tab kept in `localStorage` (`vuretro.settingsTab`) | UC-17, 18 | `Settings.svelte` | SET-13 |

### 2.2 Panels

| Id | Name | Purpose | Lives in | Entry and exit | States | Use cases | Source | Spec |
|---|---|---|---|---|---|---|---|---|
| PN-01 | Sidebar (expanded and rail) | Navigation: Home row, Library views, Programs, Systems with counts, Cores, Controls, Macros, Settings, Add games, update pill | SC-03 and every screen except Home | Fold with the panel button or `Ctrl/Cmd+B`; hidden (not mounted) on Home | Expanded, rail (icons only, tooltips), narrow width, short height; system list scrollbar shows while scrolling | UC-15 and entry to all | `Sidebar.svelte`, `lib/layout.js`, `lib/railtip.js` | UI-03, UI-06, UI-10, DES-17 |
| PN-02 | Game details panel | One game: cover, name (rename), core, file, BIOS, play time, favourite, collections, cheats, macros, save slots, per-game settings | SC-03 | Select a game; the close button | Hidden when no game is selected; shows a game only if it is in the current list | UC-05, 06, 08, 14, 16, 23 | `Library.svelte` (big picture uses `ArtPlate` for a Windows game with no cover), `ArtPlate`, `GameTitle`, `GameCore`, `Cheats`, `MacroProfile`, `SaveSlots`, `ScopedSettingsEditor` | UI.md "Library"; UI-PCART |
| PN-03 | Library toolbar and Continue-playing card | Continue card, search (`Ctrl/Cmd+K`), status filter, "+ Windows game", Select, Sort, grid or list | SC-03 | Always on SC-03; the Continue card only with a recent game | Select mode (checkboxes); the Continue card appears only when it has content; the Continue card picture of a Windows game is the `ArtPlate` (icon, else monogram) | UC-05, 15 | `Library.svelte`, `ArtPlate` | UI.md "Library"; UI-PCART |
| PN-04 | Home top bar | "‹ Library", tabs Games, Recent, Favorites, Recently added, System filter, search, settings, clock | SC-01 | Always on Home | System filter hidden with fewer than two systems | UC-15 | `home/TopBar.svelte` | UI-09, UI-40 |
| PN-05 | Home shelf | One row of square tiles with the selection frame at the left slot | SC-01 | Left and right, drag with the mouse | Loading flat tiles; badges Continue, New; "Unavailable" lock for a blocked game; missing cover = gradient with system icon; a Windows game with no cover = `ArtPlate` art tile in three states: icon (the exe icon in the plate), null (no icon: generated monogram), absent/undefined (icon not known yet: monogram, crossfades to the icon when it arrives); consoles and manual covers unchanged | UC-14, 15 | `home/Shelf.svelte`, `home/Tile.svelte` (art branch), `ArtPlate.svelte`, `lib/tileArt.js`, `lib/pcIcons.js`, `lib/homeShelf.js`, `homeDrag.js` | UI-09, UI-39, UI-32, UI-PCART |
| PN-06 | Home hero | Full-bleed blurred picture of the focused game, or the brand scene | SC-01 | Follows the focused tile | Blur is automatic (no Settings control); flat dim fallback on slow frames or reduced motion | UC-14 | `home/Hero.svelte`, `home/HomeScene.svelte`, `lib/heroCanvas.js` | UI-09 |
| PN-07 | Home title block and progress panel | Title, system, last played; play time and save states | SC-01 | Follows the focused tile | Save states line says "No save states" when none | UC-06 | `home/InfoBlock.svelte` | UI-09 |
| PN-08 | Home actions | Play Game or Resume, and the round "..." button | SC-01 | Focus or click | Blocked game: Play locked with a reason | UC-05, 12 | `home/Actions.svelte` | UI-09 |
| PN-09 | Scope bar and scoped settings editor | "Applies to": All games, a system or a game; the overridable settings | SC-09 (game tabs), SC-07, PN-02 | The scope selector | A scoped value can follow the general setting again | UC-17, 07 | `ScopeBar.svelte`, `ScopedSettingsEditor.svelte` | SET-13 |
| PN-10 | Disk space | What takes room on disk; group "Left behind by a removed game" with Clean | SC-09.4 (Data) | Measures when the Data tab opens | Leftover group only when folders exist | UC-16, 18 | `Storage.svelte` | STO-18 |
| PN-11 | Backup and export | Back up and restore settings and saves; export the game list | SC-09.4 (Data) | Buttons in the tab | Errors of a damaged zip are not documented (USE-CASES Q-UC-09) | UC-18 | `Backup.svelte` | SET-13 (behaviour unchanged) |

### 2.3 Dialogs

| Id | Name | Purpose | Entry | Exit | States | Use cases | Source | Spec |
|---|---|---|---|---|---|---|---|---|
| DL-01 | About | Version, update check, auto-check switch, links | Settings > Help "About..."; sidebar update pill; app menu `help-about` | Close, Esc, click outside | Update: checking, up to date, available, installing, error (from `update.svelte.js`; not each one seen) | none (the update flow has no use case) | `AboutDialog.svelte` on `Modal.svelte` | none |
| DL-02 | Support | Ways to support the project | Settings > Help "Support..."; app menu `help-support` | Close, Esc | none | none | `SupportDialog.svelte` | none |
| DL-03 | Confirm | Yes or no with an optional red warning and green note: remove a game, clean a leftover | Remove in the game menu or details; Clean in Data | Confirm, Cancel, Esc, B | Danger style; `warn` block for the deleted saves of a Windows game | UC-16 | `ConfirmDialog.svelte`, words in `lib/removal.js` | STO-18; WIZ-ARCHIVE (reused for "Cancel unpacking") |
| DL-04 | Rename (Home) | Change a game's name on Home | Game menu "Rename..." on Home | Esc cancels (Enter to keep: not read) | Empty name resets to the file name (`renameGame(g, null)`) | UC-23 | `home/RenameDialog.svelte` | UI-09 |
| DL-05 | Core options | Options of one core | A card in Cores & BIOS | Close, Esc | Not read in detail | UC-04 | `CoreOptions.svelte` | none |
| DL-06 | Windows install wizard | Install a Windows game from an installer, archive or disc image; pick the renderer and engine | "Install a Windows game..." (add menu), "+ Windows game" (Library), Welcome button | Cancel (asks first for a big unpack), finish on the summary, Esc, B | Seven steps; archive unpacking card with real byte counts; result cards; notice block on failure; a window that cannot draw closes with a toast | UC-09, 10, 11, 13 | `PcWizard.svelte`, `lib/pcwizard.js`, `lib/pcarchive.js` | WIZ-ARCHIVE (UI-PCART for the tile) |
| DL-07 | Game settings (wizard, settings mode) | Change the choices of a Windows game already in the library: one step, "Advanced" | Game menu "Program and Windows settings..." | Its footer buttons, Esc (labels not read) | One step only | UC-13 | `PcWizard.svelte` (`mode: 'settings'`) | WIZ-ARCHIVE (Advanced step) |

### 2.4 Overlays

| Id | Name | Purpose | Entry | Exit | States | Use cases | Source | Spec |
|---|---|---|---|---|---|---|---|---|
| OV-01 | Game menu (context menu with flyouts) | Play, favourite, rename, show in folder, patch, set a cover, select, remove; Windows games add settings, Wine tools, Open folder | Right-click, or the "..." button on Home | Choose an item, Esc, click outside | Items disabled when blocked or not imported; items differ for console, Windows, Wine, native games | UC-05, 12, 13, 14, 16, 21 | `ContextMenu.svelte`, `lib/gameMenu.js`, `lib/menuAnchor.js` | UI-09 (Home placement) |
| OV-02 | Add games menu | Import ROM files, import a folder, install a Windows game, link a folder, Data and backup | "Add games" button and "..." in the sidebar | Choose, Esc | Linked folder row (change, remove) only when a folder is linked | UC-02, 09, 18 | `Sidebar.svelte` | none |
| OV-03 | Home system menu | Filter Home by system, with counts | "System: All" pill on Home | Choose, Esc, B | Hidden with fewer than two systems | UC-15 | `home/SystemMenu.svelte`, `lib/homeSystem.js` | UI-40 |
| OV-04 | Sort panel | Order the games by recent, A-Z, system, size, played; the first is the main sort | "Sort" button in the Library toolbar | Esc closes only the panel | Reverse per key | UC-15 | `SortMenu.svelte` | none |
| OV-05 | Toasts | "3 games added", errors, results | Any action | Auto-dismiss, close | Kinds: ok, error | all | `Toasts.svelte`, `lib/ui.svelte.js` | UI-09 (V104, V105 for the Home slot) |
| OV-06 | Core download banner | Shows how far a core download is while Play waits | Play of a game whose core is missing | Ends by itself | Percent | UC-04, 05 | `DownloadBanner.svelte` | UI-LAUNCHCARD |
| OV-07 | Playing banner | Which game runs, the stop keys, where a Windows game runs | A game is started | The game exits | Status line of preparing a Windows game | UC-05, 12 | `PlayingBanner.svelte` | UI-LAUNCHCARD (text), UI-09 (Home slot) |
| OV-08 | Update notice (pill and Home toast) | Tell that a new version exists: a pill in the sidebar and a toast on Home | Update check finds a version | Dismiss, or open About | Never while Home is loading or showing Welcome | none | `Sidebar.svelte` (pill), `lib/updateNotice.svelte.js` raises it through `toast()`, started from `App.svelte` (line 36; `Home.svelte` only passes state) | UI-09 (V127-V138) |
| OV-09 | Rail tooltip | Name and count of a rail item | Pointer rests 400 ms, or keyboard focus | Esc, pointer leaves | Clamped inside the window; none under reduced motion | UC-15 | `Sidebar.svelte`, `lib/railtip.js` | UI-03 |
| OV-10 | Drop overlay | "Drop ROMs to add them to the library" dashed frame | Dragging files over the Library | Drop or leave | Cores & BIOS has its own drop zone (inline) | UC-02, 03 | `Library.svelte`, `Cores.svelte` | none |

Use cases with no screen yet: UC-19 (torrent) and UC-20 (netplay) are planned, so nothing is listed. UC-04 (install a core) and UC-18 have no spec of their own.

## 3. Navigation and flow map

Five pictures, one per area, each with at most 12 nodes (style: [DIAGRAM-STYLE](DIAGRAM-STYLE.md); source `.mjs` beside each `.svg` in `docs/assets/diagrams/`). Esc and the gamepad B go up one level (`shellNav.js`, `homeNav.js`): Home to Library, Settings to Home (only when it was opened from Home); on the other screens Esc does nothing, so the Home and Library never loop. An open menu, dialog, wizard, key recording or Home search takes Esc first.

![The app opens on Home. Home and the Library lead to each other. From the Library the sidebar leads to Programs, Cores and BIOS, Controls, Macros and Settings. Settings opened from Home returns to Home. Play from Home or the Library opens a game window that is not a vuretro screen.](../assets/diagrams/screen-map-app.svg)

*Map 1 of 5: the full screens and how they connect (SC-01 to SC-09).*

![Home leads to the Library, to Settings (Esc returns to Home), to the game window when Play is pressed, to the system menu, the game menu, the rename box and the remove confirmation. With no games Home shows its Welcome state, which starts the Windows install wizard. An update notice may appear as a toast.](../assets/diagrams/screen-map-home.svg)

*Map 2 of 5: what opens from Home.*

![The Library shows its Welcome state when it has no games. From the Library the player opens the add games menu, the game menu, the sort panel, the details panel, the remove confirmation, the Windows install wizard and the game settings box of a Windows game, the Macros screen, and the game window with the core download banner.](../assets/diagrams/screen-map-library.svg)

*Map 3 of 5: what opens from the Library.*

![Settings is one screen with six tabs: Display, Gameplay and Sound for game settings, then Data, Shortcuts and Help for the app. Data opens a confirmation before it cleans a leftover folder. Help opens the About box and the Support box.](../assets/diagrams/screen-map-settings.svg)

*Map 4 of 5: Settings and its six tabs.*

![Cores and BIOS opens the core options box and takes BIOS files dropped on it. Controls records a key or pad button in place. Programs asks which program starts the game when the folder holds several. Macros opens from the sidebar and from a game in the Library details panel.](../assets/diagrams/screen-map-setup.svg)

*Map 5 of 5: the setup screens.*

Keyboard and pad: the Library's tab order and Home's one-path focus model (left and right along the shelf, up and down between zones, memory of the last tile) are in the UI-09 spec; this inventory does not repeat them.

## 4. Visuals: pictures made now

Made with the repository's own `node scripts/ui-shots.mjs --item SCREEN-INVENTORY <scenarios>` on 2026-12-15. It starts its own headless Chrome (a throwaway profile, ended by its own pid), serves the already built `ui/dist` and talks to the **mock backend** with made-up game names. **Not the real window**: no vuretro window was opened or driven, and the pictures show the page at the script's default size (1280 x 800). The `ui/dist` build is from 2026-12-14 22:28; no `.svelte` file is newer than it, but the build was not repeated.

| Id shown | State | Picture (folder `docs/03-design/SCREEN-INVENTORY/real/`) |
|---|---|---|
| SC-03, PN-01, PN-02, OV-01 | Library with the game menu open | [library-menu-normal.png](SCREEN-INVENTORY/real/library-menu-normal.png) |
| SC-01 | Home with a loaded shelf (mock data) | [home-cold.png](SCREEN-INVENTORY/real/home-cold.png) |
| SC-01 | Home shell | [home-shell.png](SCREEN-INVENTORY/real/home-shell.png) |
| SC-01, PN-04 to PN-08 | Home open | [home-open.png](SCREEN-INVENTORY/real/home-open.png) |
| SC-01, OV-03 | Home system menu | [home-system.png](SCREEN-INVENTORY/real/home-system.png) |
| PN-01 | Sidebar expanded | [sidebar-expanded.png](SCREEN-INVENTORY/real/sidebar-expanded.png) |
| PN-01 | Sidebar rail | [sidebar-rail.png](SCREEN-INVENTORY/real/sidebar-rail.png) |
| SC-09.1 | Settings, Display | [display.png](SCREEN-INVENTORY/real/display.png) |
| SC-09.4, PN-10, PN-11 | Settings, Data | [data.png](SCREEN-INVENTORY/real/data.png) |
| SC-09.5 | Settings, Shortcuts | [shortcuts.png](SCREEN-INVENTORY/real/shortcuts.png) |
| DL-03 | Confirm remove (a Windows game) | [library-confirm-remove.png](SCREEN-INVENTORY/real/library-confirm-remove.png) |

Existing pictures in the repository (not remade): [Library](../assets/images/app-library.png), [Welcome](../assets/images/app-welcome.png), [Cores & BIOS](../assets/images/app-cores.png), [Controls](../assets/images/app-controls.png); per-item mockups and real-page shots in `docs/03-design/UI-09/` (Home states, empty library, search with no result, menus at several sizes), `UI-40/mockup/` (system filter states), `UI-32/mockup/` (drag), `WIZ-ARCHIVE/mockup/` (wizard states), `SET-13/` and `UI-10/real/` (all six Settings tabs), `STO-18/` (clean and remove boxes), `UI-03/mockup/` (rail tooltip), `DES-17/` (sidebar and fold button). Several of those mockups are drawings of a design, not of built code: check the status of the item.

## 5. Screenshots wanted from the stakeholder

Real-window pictures that the Designer may not take (no window driving). Please take them in the real app on your machine, with your own library or the demo, at the sizes shown; name the file `<id>-<state>-<size>.png` and put it in `docs/03-design/SCREEN-INVENTORY/real-window/`. Light and dark OS appearance only where the row says so.

| Screen id | State | Size |
|---|---|---|
| SC-01 | Home with games, one tile focused | 1920x1080 and 1280x800 |
| SC-01 | Home loading (first second) | 1280x800 |
| SC-02 | Home Welcome (empty library) | 1280x800 |
| SC-03 | Library, grid, one game selected (details open) | 1280x800 |
| SC-03 | Library, list view, rail sidebar | 1000x640 |
| SC-04 | Library Welcome (first run) | 1280x800 |
| SC-05 | Programs with Road Rash and the "Which one starts the game?" choice | 1280x800 |
| SC-06 | Cores & BIOS with one BIOS missing | 1280x800 |
| SC-07 | Controls while a key is being recorded | 1280x800 |
| SC-08 | Macros with at least one macro | 1280x800 |
| SC-09 | Settings Display, Gameplay, Sound, Data (with a leftover), Shortcuts, Help | 1280x800 |
| DL-01, DL-02 | About (update available) and Support | 1280x800 |
| DL-06 | Wizard: intro, requirements (archive unpacking), summary, failure notice | 1280x800 |
| DL-07 | Game settings of a Windows game | 1280x800 |
| OV-01 | Game menu of a Windows game (Wine tools flyout) | 1280x800 |
| OV-05 to OV-08 | A toast, the core download banner, the Playing banner, the update pill and Home update toast | 1280x800 |
| PN-01 | Sidebar rail with a tooltip | 1280x800, dark and light OS |

## 6. How this stays current

When a screen, dialog or overlay is added or removed, the Designer updates section 2 and the one picture it appears in; the source is the `.mjs` (never edit the `.svg`). The Engineer's change that mounts a new component is the trigger (check `ui/src/App.svelte` and `Home.svelte`). Regenerate pictures with `node docs/assets/diagrams/screen-map-<area>.mjs`.

## 7. Not verified, and findings

- Nothing was run except the headless screenshots; flows are read from the code and documents. No click-through.
- Empty, loading and error states are listed from the code where named (`app.loaded`, the Welcome text, Home's `data-state`); the Library's "no result" state, Controls without a pad, the Macros empty text and Core options were not read in detail.
- The Home update toast is raised through `toast()` by `lib/updateNotice.svelte.js`, started from `App.svelte`; the sidebar pill is in `Sidebar.svelte`.
- Drop overlays: the Library draws one; Cores & BIOS has an inline drop zone; other screens were not checked.
- **UI.md Home section (fixed 2026-12-15):** the heading, the shelf-drag line and the blur line now say Home and the drag are built and the seventh "Home" Settings tab is not. The UI-39 and UI-40 lines still say "not built yet"; their status is for the PM or Tester to confirm.
- Screens with no screen spec: Library, Cores & BIOS, Controls, Macros, Programs, About, Support, Add games menu, Sort panel, Core options, Drop overlay (OV-10). Listed so the PM can decide whether any needs a spec (backlog item; the stakeholder decides).
- UI-31 has only a technical design, no screen spec; its criteria are in the UI-09 spec (V107-V126).
