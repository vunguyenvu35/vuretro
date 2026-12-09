---
id: SPEC-UI-09
status: draft
date: 2026-12-08
author-role: ba
sources: CD-001 (the user's five decisions, 2026-12-08); the user's answers to Q1-Q7 and proposals P1-P6 (2026-12-08, "theo khuyến nghị của BA"); the user's description of a reference console home screen (no image in the repository); docs/04-wbs/backlog.md (UI-09); docs/00-overview/PLAN.md (M4); docs/03-design/UI.md; ui/src/App.svelte, components/Library.svelte, SaveSlots.svelte, Sidebar.svelte, lib/store.svelte.js, lib/library.js, lib/gamepadNav.js; crates/core/src/model.rs (GameInfo, SaveSlot); docs/01-business-analysis/spec/settings-layout.md (format)
links: UI-09 (docs/04-wbs/backlog.md), docs/06-governance/decisions/CD-001.md
---
# A console-style Home screen (UI-09)

> Revision 7 (2026-12-08): R42 is reworded so it agrees with R78 (first visit of a tab lands on its first tile, a revisit restores the remembered game); see the change note at the end of section 12. `status` stays `draft`.
> Revision 6 (2026-12-08): the Designer's and TA's decisions D15-D19 are applied (see the change note at the end of section 12). `status` stays `draft`.
>
> Status note (revision 4, 2026-12-08): `status` stays `draft`. The user accepted all decisions Q1-Q7 and proposals P1-P5 (P6 rejected) but has not yet read all requirements, so the spec is not `approved`; only the user approves it. The Designer may start now, on the understanding that the spec can still change after the user's reading. The design gate stays: the user must approve the screen design later, before the Engineer builds it.

Requirement ids are `UI-09-R<n>` (as the PM asked). "Look" = a person looks at the running app (Tester). "Unit" = a `node:test` test of a pure function in `ui/src/lib`. "Read" = a reviewer reads the code or diff. "Measure" = a number is read from the running app; the number itself is for the Technical Architect (TA) to set (section 9).

## 1. Problem and goal

Today vuretro has one way to browse: the Library (sidebar + cover grid/list, a "Continue playing" card, a details panel). It is dense and mouse-first. The user wants a second, couch-style way: one full-window screen where a row of big tiles, a large picture of the focused game and one big "Play Game" button are all you need, driven by a gamepad, keyboard or mouse. The Library stays (CD-001 Q1 = a). Only the layout idea of the reference is used (CD-001 Q4); nothing of its vendor.

Goal in one sentence: from a cold start of the Home you can see what you played last and start it with two inputs (for example "A" on the first tile, then "A" on Play), with no configuration.

## 2. What data exists today, and what is new (for the TA)

| Need | Exists today? | Where | Note |
|---|---|---|---|
| Game list, title, system | Yes | `overview.games` (`GameInfo`) | |
| Last played (time) | Yes | `GameInfo.last_played` (unix secs, 0 = never) | formatted by `formatAgo` |
| Play time | Yes | `GameInfo.play_secs` (secs, 0 = none) | formatted by `formatPlaytime` (libretro) or `formatPlaytimeApprox` (Windows and native, D17). libretro: measured in the runner, pauses excluded, Progress every 30 s. Windows and native: wall-clock process lifetime, approximate (DR-2). Added only when the game ends (DR-3) |
| Favourite | Yes | `GameInfo.favorite`, `toggleFavorite` | |
| Blocked / cannot play | Yes | `GameInfo.blocked` (a reason text) | `play()` refuses and toasts it |
| Cover picture | Yes | `covers[path]` (data URL, opt-in sources, own images, generated previews), `loadCovers` | box art first, then a screenshot; by default (art fetching off) a game screenshot, 160-640 px wide; Windows games usually have none (DR-8, DR-9, DR-10) |
| Save slots (count, time, has picture) | Yes, libretro only | `api.saveSlots(path)` -> `{slot, saved_at, has_thumb}` | one call per game, so only for the focused game. Windows, native and no-savestate cores: zero slots, not an error (DR-5, DR-6) |
| Save-state screenshot | Yes, libretro only | `api.slotThumbnail(path, slot)` (data URL) | unfiltered and low resolution; can be black or a fade (DR-7, DR-10); newest by `saved_at` |
| Plausibility check of an image | Exists in the backend (`cover.rs`), not exposed to the UI | | needed by R22 (DR-11): reuse the idea in the UI or expose a flag |
| Native games (the Road Rash port) | **Open point for the TA/Engineer** | | not confirmed that they appear as `GameInfo` rows; see R72 |
| Start a game, or from a slot | Yes | `play(game, slot)` | same function as Library |
| Game actions (favourite, rename, show in folder, patch, remove, Wine tools) | Yes | `gameMenu` in `Library.svelte` (a context menu of the Library) | not reusable as a module today: it lives inside the Library component |
| Gamepad focus | Yes | `startGamepadNav` / `pickNext` in `gamepadNav.js` (moves by geometry between buttons, links, inputs, `role=button`, `role=switch`; A = click, B = Escape; repeat 380 ms then 110 ms) | |
| "Reduce motion" | Partly | CSS `prefers-reduced-motion` is used in components; **no app-level setting or JS check exists** | |
| Slow-frame detection | **New** | | measured in the UI |
| Blurred, cached image per hero source | **New** | | derived in the UI; not stored in a backup |
| Generated gradient from cover colours | **New (derived)** | `colorOf(system)` exists (one colour per system); a gradient from the picture's own colours does not | derived once per image, cached |
| Setting "Home background blur" (Auto / On / Off) | **New** | | one preference, shown in a seventh Settings tab "Home" (D5); where it is stored is the TA's call |
| Setting for the start screen | Not in v1 (Q1 = A decided) | | |
| Date a game was added | **New / not verified**: the code may not store it (needed by R79 only) | | see section 9 |
| Shoulder buttons / PageUp-PageDown | **New**: `gamepadNav.js` maps only A, B and the D-pad today (needed by R78) | | see section 9 |
| Clock | **New** (no data, the system time of the machine) | | |

No new backend data (play time, last played, save slots, favourites) is needed. The TA should confirm that the save-slot screenshot is large enough for the hero and say what happens when it is not (R22).

## 3. Requirements

Priority: M = must for v1, S = should. Each row: ID, priority, requirement, source, criterion. Sources "CD-001 Qn" are the user's decisions; "BA" means derived from the code or good practice and open to the user's review.

### 3.1 Entry and exit

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R1 | M | The app has a Home mode next to the Library. The Library, its sidebar and all its features are unchanged and stay available. (Exception, D16, approved by the user 2026-12-08: the Windows system colour becomes `#6ea8fe` also on Library tiles, Library list rows and the sidebar rail; nothing else in the Library or the rail changes.) | CD-001 Q1 = a; D16 approved 2026-12-08 | Look: both modes can be opened and left; every Library function that worked before works. Read: no Library behaviour is removed from the diff. Look/Measure: the Windows colour is `#6ea8fe` on Library tiles, list rows and the rail, and no other system's colour, size, position or spacing changed (screen-spec V88-V95; V94 for "nothing else changes"). |
| UI-09-R2 | M | (Changed, D7, D8.) Home can be opened from the Library by a visible control in the sidebar, by a menu item and by the keyboard shortcut Cmd+Shift+H (macOS) / Ctrl+Shift+H (Windows and Linux). The sidebar control is the first row of the sidebar, above the Library group, and also shows in the folded rail. The control has a text name and a tooltip. | CD-001 Q1 = a ("toggle in the sidebar/menu"); D7, D8 approved 2026-12-08 | Look: the three ways each open Home; the sidebar row is first, above the Library group, in the full sidebar and in the rail. Look: the shortcut is listed in Settings > Shortcuts and does not clash with an existing one. |
| UI-09-R3 | M | Home fills the whole app window: the sidebar is not shown on Home. | the user's description ("full-screen home") | Look: on Home no sidebar column is visible and the hero reaches all four window edges. |
| UI-09-R4 | M | Leaving Home: the Escape key and the gamepad B button go back to the previous view (the Library, or Settings' origin per R5) when no menu, dialog or search is open; with one open, they close that first. (Changed, D4.) The visible way out of Home is a "‹ Library" button at the left of the top bar, reachable by keyboard and pad and clickable with the mouse; it goes to the Library. | BA; `gamepadNav.js` sends B as Escape; D4 approved 2026-12-08 | Look: from Home with nothing open, Esc and B land on the Library; with the "..." menu open, the first Esc closes only the menu. Look: the "‹ Library" button at the left of the top bar leaves Home with Enter, A and a click. |
| UI-09-R5 | M | The settings icon opens the existing Settings view. Leaving Settings returns to the screen it was opened from (Home when opened from Home). | CD-001 Q3 (settings icon); BA | Look: Home > settings > Esc/B or the way back returns to Home with the same game focused. |
| UI-09-R6 | M | A game started from Home does not hide or break the running-game feedback of the Library: the "now playing" banner and "Started <title>" toast appear as they do from the Library, and a second press of Play while a game runs behaves as in the Library. | `play()` sets `app.playing` | Look: start a game from Home and from the Library; compare the feedback. |
| UI-09-R7 | M | (Changed.) The app always starts on the Library, as today, whichever screen was open when it closed. Starting on Home is not part of v1. | Decided by the user 2026-12-08: Q1 = A | Look: open Home, quit, start: the Library shows. |
| UI-09-R8 | S | (Changed.) The app stores no "start screen" or "last screen" preference in v1. A later setting "Start in: Library / Home / Auto" is a separate future item. | Q1 = A | Read: no such preference in the diff. |

### 3.2 The shelf (which games, order, count)

The code has no rule that combines "continue playing", "recent" and "favourites". Its rules today: sort `recent` = newest `last_played` first, never played at the end, ties by title; filter `recent` = games with `last_played`; filter `favorites` = `favorite`. Games of a system the user switched off are hidden (`visibleGames`). The shelf order and the tabs are decided (Q2 = A, R10, R42).

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R9 | M | (Changed.) The shelf is one horizontal row of tiles of one fixed outer size (the user described them as square; the Library's own tile is 4:3, DR-9, so the shape is the Designer's within R70). A tile shows the game's picture (or the placeholder of R12) and no text except, for the focused tile, the title below it (R13). | the user's description; DR-9 | Look: all tiles have the same outer size, in one row. |
| UI-09-R10 | M | Which games the shelf lists is decided by one pure function in `ui/src/lib` that takes the overview and the active tab and returns the ordered list; it uses the same visibility rule as the Library (games of switched-off systems hidden) and puts the game played most recently (last started, DR-1) first. (Changed, Q2 = A.) Tabs: Games = all visible games, ordered by `last_played` descending, then never-played games A-Z; Recent = games with `last_played` > 0, newest first; Favorites = favourites in the same order as Games; plus the optional "Recently added" tab of R79. Ties by title. | CD-001 Q3; Q2 = A (decided 2026-12-08) | Unit: games with `last_played` 0 and >0, disabled system, favourites, ties by title give the expected order for each tab. |
| UI-09-R11 | M | Blocked games ("cannot play yet") are on the shelf like others but are marked with a text and an icon (not colour alone); their Play button is disabled and says why. | `play()` refuses blocked games | Look: a blocked game's tile and Play. Unit: the function lists them (on Games, Recent and Favorites like any game). |
| UI-09-R12 | M | (Changed: also DR-8.) A game with no cover shows a placeholder tile (system colour, system logo and the game title; the normal case for Windows games, DR-8); a game whose cover is still loading shows the same placeholder, then the picture without the shelf jumping. | Library does the same (`nocover`) | Look: a library with and without covers; no tile changes size when its cover arrives. |
| UI-09-R13 | M | The focused tile is larger than the others and its title is shown below it, on one line, cut with an ellipsis when long, with the full title available as its accessible name. Moving focus changes the enlarged tile; only one tile is enlarged at a time. | the user's description | Look: move focus along the shelf. Read: the accessible name holds the full title. |
| UI-09-R14 | M | The shelf stays usable with 1000+ games: opening Home and moving focus do not load or draw every cover at once; covers load for tiles near the focus only. (Changed, Q3 = A.) There is no cap: every visible game is on the shelf. | PLAN M4 (1000+ ROMs); Q3 = A | Measure: with a library of 1000 games the Home opens and the focus moves without a visible hitch (limit set by the TA); Read: covers requested lazily (see `lazyCovers.js`). |
| UI-09-R15 | M | When the shelf changes (a game was added, removed, favourited, or finished) while Home is open, the shelf updates and keeps the focus on the same game if it is still there; otherwise on its neighbour. | `refresh()` runs after `play()` | Look: favourite the focused game on the Favorites tab: focus moves to a neighbour, no error. Unit: a function maps (old list, new list, focused path) to the focused index. |

### 3.3 Focus behaviour

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R16 | M | (Changed, P4.) The first time Home is opened in a session the focus is on the first tile of the Games tab (the game to continue, per R10) and the hero shows that game. Later openings in the same session follow R78 (focus memory). | the goal in section 1; P4 accepted | Look: start the app, open Home: first tile focused. |
| UI-09-R17 | M | Left/Right move the focus one tile at a time along the shelf; at the first/last tile there is no wrap and no error (the focus stays; the pad may give a short "bump" feedback only if reduced motion is off). Home/End jump to the first/last tile; the 10-tile jump of R78 is in addition. | BA | Unit: a function maps (index, count, key) to the new index. Look: both ends. |
| UI-09-R18 | M | Down from the shelf goes to the Play button; Up from the Play button goes back to the tile last focused; Up from the shelf goes to the top bar. Left/Right in the bottom row moves between Play and "...", in the top bar between its items. | BA; `pickNext` moves by geometry | Unit: `pickNext` with the rectangles of the Home layout moves as stated in all four directions. Look: with a pad. |
| UI-09-R19 | M | The shelf is the main stop: after any other control is used and closed (menu, dialog, search), the focus returns to the control that opened it, or to the last focused tile. | BA | Look: open "...", close it with Esc/B: focus is on "...". |
| UI-09-R20 | M | A visible focus indicator (not only the enlargement) is on whatever has the focus, in all three inputs when the keyboard or the pad is used; with the mouse it follows the usual hover rules. | accessibility | Look: Tab and pad through every control; each shows a ring of at least 3:1 contrast to its surroundings. |
| UI-09-R21 | M | Focus is never lost: at any time something on Home has focus after a keyboard or pad key, including after the shelf is empty (R35) and after a dialog closes. (New, D19.) With an empty shelf (an empty tab), a direction key or other key press puts the focus on the selected tab (not on the "‹ Library" button); the tabs stay focusable, so Left/Right then moves between tabs. With an empty library (no tabs), the focus lands on the first button of the Welcome state. | BA; D19 | Look: after each of the above, a key press moves a visible focus; on an empty Favorites tab the first key press focuses the Favorites tab; with an empty library it focuses the first Welcome button (screen-spec V98, V63, V64). |

### 3.4 Hero background

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R22 | M | (Changed, Q4 = B.) The hero is a full-bleed background of the focused game, behind all other content, and changes when the focus moves to another game. Its source is the first plausible one of, in this order: the existing cover, the save-state screenshot of the slot with the newest `saved_at` (DR-7; libretro games with slots only, DR-5), a generated background (gradient with the system logo, R24). The literal reading is confirmed by the TA (tech-design 9d.4): only the slot with the newest `saved_at` is a candidate (ties go to the smallest slot number); if it is absent or implausible the next-newest slot is not tried. An image is used only if it is plausible (not black, not a fade, not near-uniform; DR-11), otherwise the next source is tried. Because these images are low resolution (DR-10) they are shown only blurred and dimmed, never sharp (R73). | CD-001 Q4 = a; Q4 = B (decided 2026-12-08); DR-5, DR-7, DR-10, DR-11 | Unit: a function maps (game, slots, covers, plausibility) to the source kind: a plausible cover wins over a thumbnail; with no usable cover the thumbnail of the newest `saved_at` (not slot number) is used; an implausible (black) image falls to the next source; none falls to the generated background; a Windows game with no cover gets the generated background; two slots with equal `saved_at` give the smaller slot number; an implausible newest thumbnail does not try an older slot. Look: one game of each case. |
| UI-09-R23 | M | The hero never uses a picture that vuretro did not already hold, and makes no network request of its own: covers come only from the opt-in sources the user already enabled; no wide artwork source is added. | CD-001 Q4 (b not in v1) | Read: no new URL or network call; with all cover sources off the hero uses the gradient. |
| UI-09-R24 | M | (Changed; D15 wording.) The generated background (a gradient with the system logo) is made from the colours of the cover when there is one (and else from the colour of the game's system), is the same every time for the same game, and has no text on it. It is the normal case for Windows games, which usually have no image (DR-8): their tile and hero show the generated background, the system logo and the title until the user sets a cover. | CD-001 Q4 = a; DR-8 | Unit: the same input gives the same colours; a game with neither cover nor screenshot gives the system colour; (Changed, D10) the system colour of the Windows system is `#6ea8fe`. Look: a Windows game with no cover has a complete, good-looking tile and hero. |
| UI-09-R25 | M | The hero is blurred and dimmed so that text and buttons on top of it keep a contrast of at least 4.5:1 (normal text) or 3:1 (large text, icons, focus ring) on any picture, including a pure white one. | accessibility; CD-001 Q5 | Look: a white and a very bright test picture as hero; read the title, times, buttons. Measure: contrast checked on the worst-case test picture. |
| UI-09-R26 | M | Moving the focus changes the hero without a flash of the previous or an empty background: the new picture appears by a cross-fade (instant when reduced motion applies). When focus moves quickly (key held), only the picture where it rests is loaded (the intermediate ones are skipped). | BA | Look: hold Right along 30 games: no flicker, no queue of old pictures after stopping. |
| UI-09-R27 | M | The blur of a picture is computed once per picture and kept (cached) for the session, not recomputed while the focus moves or the window repaints. | CD-001 Q5 = a | Read: the code keeps a cache by picture and size. Measure: moving focus to a game seen before makes no new blur work (counter or timing set by the TA). |
| UI-09-R28 | M | The blur is switched off automatically (the hero is shown dimmed but sharp, or a cheaper darkening) when the system asks for reduced motion, or when frames are slow (the user-visible symptom: the shelf or the hero stutters). The switch-off is silent. Once switched off for slow frames it stays off for the rest of the session (no flapping between sharp and blurred). | CD-001 Q5 = a | Look: turn on "Reduce motion" in the OS: no blur. Measure: with the GPU throttled / CPU slowed (by the TA's method), the blur is off after the slow period and does not come back that session. |
| UI-09-R29 | M | A setting "Home background blur" with three choices Auto (default), On, Off overrides R28: On keeps the blur even when R28 would drop it, Off never blurs. (Changed, D5.) The setting lives in a seventh Settings tab named "Home" (after the six tabs of SPEC-SET-13: Display, Gameplay, Sound, Data, Shortcuts, Help; the tab's position in the strip is the Designer's; the tab is an app-level tab: no scope bar, no "Applies to"), has a short explanation, and a changed value takes effect on Home without restarting. | CD-001 Q5 = a ("a setting to override"); D5 approved 2026-12-08 | Look: Settings shows seven tabs and the "Home" tab holds the choice, with no scope bar; each choice, reduced motion on and off. Read: the Settings tab list (`settingsTabs.js`) and its test are updated for the seventh tab. Unit: a function maps (setting, reduced motion, slow flag) to blur on/off. |
| UI-09-R30 | M | The per-game user-chosen image is not in v1. The hero source order is built so that a later override can come before all others without changing the rest. | CD-001 Q4 = c later | Read: the source order is one list in one function. |

### 3.5 Title, Play and the "..." button

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R31 | M | Bottom-left of the screen: a large primary button "Play Game" and, next to it, a round "..." button with the accessible name "More actions for <title>". Both act on the focused game. | the user's description | Look: positions; the names are read by a screen reader or seen in the accessibility tree. |
| UI-09-R32 | M | (Changed, P2 accepted.) The primary button starts the focused game with the same function as the Library (`play(game, slot)`). For a game with at least one save slot (libretro only, DR-5) it reads "Resume" and starts from the slot with the newest `saved_at` (DR-7); for any other game it reads "Play Game" and starts as the Library's Play does. This changes what Play does on Home only; the Library's Play is unchanged. The details of "Resume" are R76 (priority S); the primary button itself is M. "Play from the start" and the list of slots are in the "..." menu (R34). Disabled with the reason when the game is blocked (R11). Windows and native games always read "Play Game". | CD-001 Q3; `play()` | Look: a libretro game with and without a slot, a Windows game: label and result match this row. Unit: a function maps (game, slots) to (label, slot to start from; newest by `saved_at`, not by number). Look: a blocked game. |
| UI-09-R33 | M | Pressing Enter, Space or the pad's A on the focused tile does the same as "Play Game" (one press starts the game). | BA ("two inputs to play" goal) | Look: from Home start, Enter on the first tile starts the game. |
| UI-09-R34 | M | The "..." button opens a menu of the focused game's existing actions (Changed, P2/P3): for a game with save states (D6): "Play from the start" and, for each save slot, "Continue from slot N" (libretro games with slots only, DR-5); for a game without save states (Windows, native, cores without save states) neither entry is shown, because "Play from the start" would only duplicate Play; "Set a cover…" when the Library has that action for the game (R77), Add to / Remove from favorites, Rename…, Show in folder, Apply patch…, Remove from library…, and for Windows games the Wine tools the Library menu offers. No action exists on Home that does not exist in the Library, and each does the same as there. The menu works with the three inputs and returns focus per R19. A destructive entry (Remove) still asks for confirmation as in the Library. Mouse right-click on a tile opens the same menu. | CD-001 Q3; reuse of `gameMenu`; D6 approved 2026-12-08 | Look: compare the entries of both menus for the same game; run each; a Windows game's menu has no "Play from the start" and no slot entries, a game with a save state has both. Read: the entries come from one shared definition, not a copy (so the two menus cannot drift). |
| UI-09-R35 | M | Empty state, no games at all: the shelf and the two buttons are not shown; Home shows the same first-run help as the Library's Welcome (import ROMs, add a Windows game) with working buttons, over the gradient, and focus on its first button. A tab with no games (for example Favorites) shows a one-line message ("No favorites yet", (Changed, D11) the app's spelling "favorites", also "Favorites" for the tab) and keeps the tab strip focusable. | `Welcome.svelte`; BA; D11 approved 2026-12-08 | Look: an empty library; a library with no favorites; the spelling is "favorites" everywhere on Home. |

### 3.6 Info block and progress panel

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R36 | M | (Changed, Q6 = A.) The title block (the focused game's title and, with it, the info block under the shelf) shows system name and "Last played <relative time>" (same wording as the Library, via `formatAgo`; "Not played yet" per R38). This is the only place on the screen where last played appears. Wording of labels is the Designer's. | CD-001 Q3 = b; Q6 = A (decided 2026-12-08) | Look: a played game. Unit: the text builder for the info block. |
| UI-09-R37 | M | (Changed: DR-1, DR-2.) The progress panel shows for the focused game: play time ("Play time <text>": libretro games via the exact `formatPlaytime`; Windows and native games via `formatPlaytimeApprox`, D17), and number of save slots. `formatPlaytimeApprox(secs)`: under 1 minute "about <1m"; under 1 hour whole minutes, for example "about 47m"; from 1 hour whole hours, so 7200 s and 8400 s give "about 2h" and 9900 s gives "about 3h" (never "about 2h 0m"). `formatPlaytime` is unchanged. (Changed, Q6 = A: last played is not repeated here; it is in the title block, R36. "Last played" means last started, DR-1.) All from local data; no network, no account. | CD-001 Q3 = b; Q6 = A | Look: a game with play time and two slots shows both numbers that match the Library's details panel, and no last-played line. Unit (screen-spec V40, D17): `formatPlaytimeApprox` for 0, 59, 60, 3599, 3600, 7200, 8400, 9900 s; the Windows/native panel text uses it; the libretro panel text and the `formatPlaytime` tests are unchanged. |
| UI-09-R38 | M | (Changed.) Empty states, by these rules: "Not played yet" only when `last_played` is 0 AND `play_secs` is 0 (DR-4), never "0 min" or "1970". `play_secs` 0 with a non-zero `last_played` shows "No time recorded" (DR-3). A Windows or native game's time is shown as approximate by `formatPlaytimeApprox` (for example "about 2h"; DR-2; D17) and is never "-". (New, D18.) `last_played` 0 with `play_secs` > 0 (after "Clear recent"): the caption under the tile shows the system name only (no "Last played", no "never"); the panel shows "Play time <formatPlaytime, or formatPlaytimeApprox for Windows and native>" and has no "Last played" row; the Resume/Play label follows the save states as usual; "never", "1970" and "0 min" stay forbidden. A game with no save slots shows "No save states" for libretro games and "No save states (the game saves by itself)" for Windows and native games (DR-5, DR-6), never "No saves", no empty slot list, no "Continue from slot". | CD-001 Q3; DR-2..DR-6 | Unit: the text builder for (never played), (last played but no time), (Windows with time, approximate), (libretro with time), (libretro no slots), (Windows no slots), (slots and time), (`last_played` 0 with `play_secs` > 0: caption is the system name only, panel has play time and no "Last played" row; screen-spec V97). Look: one game of each. |
| UI-09-R39 | M | (Changed: "save-slot count" now says what zero means, see R38.) The save-slot count loads for the focused game only, after the focus rests (not on every key repeat), and a stale answer for a game the focus already left is ignored. While loading the panel shows its last known value or a neutral placeholder, never the previous game's numbers. Zero slots is a normal answer, not an error and not a toast. | `SaveSlots.svelte` already handles `stale`; BA | Look: hold Right: the panel does not show a wrong game's count. Unit: a function ignores out-of-date results (by path). |
| UI-09-R40 | M | (Changed: S to M.) No fact appears twice on the screen; in particular last played shows once, in the title block (R36). | "no redundant UI" (AGENT.md); Q6 = A | Look: no fact is shown twice. |

### 3.7 Top bar

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R41 | M | (Changed, D4.) The top bar holds exactly these items. Left: the "‹ Library" button (R4), then the tabs (R42); right: a search icon, a settings icon and the clock, in that order. No avatar, no news, no online content. | CD-001 Q3 = b; D4 approved 2026-12-08 | Look: the bar holds exactly these, in this order. Read: no avatar or news component, no feed request. |
| UI-09-R42 | M | The tabs are a proper tab list (`role=tablist`, `aria-selected`), chosen with Enter/A/click, moved with Left/Right; changing the tab changes the shelf (R10) and puts the focus on a tile: the first tile when the tab is visited for the first time in the session, and the game remembered for that tab when the tab is visited again (R78). (Changed, Q2 = A; rev 7 aligns it with R78.) The tab set is Games, Recent, Favorites, in that order, plus "Recently added" only as R79 says. | CD-001 Q3; accessibility; Q2 = A; Tester finding W3c | Look: with keyboard and pad: a tab opened for the first time focuses its first tile; move to the third tile, change tab and come back: the third tile is focused (if that game is gone, its neighbour). Read: the roles. |
| UI-09-R43 | M | Search filters the shelf by title as the user types (same case-insensitive "contains" rule as the Library). The result list is the shelf; an empty result says "No games match" and Esc/B clears the search first. (Changed, Q5 = A.) Typing on a keyboard filters the shelf. The search icon always does something: with a pad, A on the icon opens the Library's search (the Library view with its search field focused, so the system keyboard can be used); with the mouse or keyboard the icon focuses the filter field on Home. There is no on-screen keyboard in v1. | CD-001 Q3; `visibleGames`; Q5 = A | Unit: the shelf function with a query. Look: type, clear. |
| UI-09-R44 | M | The clock shows the local time of the machine in the machine's own 12/24 hour format, without seconds, updates once a minute on the minute, and is not focusable (it is not a control). Its text is available to a screen reader as a time. | CD-001 Q3 | Unit: a formatter takes a date and a locale and gives the text. Look: change the system clock format. |
| UI-09-R45 | S | The clock does not make the page repaint more than once a minute. | performance | Measure: no timer firing more often than once a minute for the clock. |

### 3.8 Input

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R46 | M | Home is built on `startGamepadNav` / `pickNext`; the pure functions of `gamepadNav.js` keep their behaviour (its tests still pass). If Home needs a different move (for example Left/Right along the shelf), it is added beside, not by changing how the other screens move. | CD-001 Q2 = a | Read: `gamepadNav.test.js` unchanged and green; diff of `gamepadNav.js` limited to additions. |
| UI-09-R47 | M | Keyboard: Left/Right/Up/Down as in R17-R18, Enter/Space presses, Esc back, Tab/Shift+Tab visits every control once in a sensible order (top bar, shelf, Play, "..."), "/" or the search shortcut focuses search. | CD-001 Q2 = a | Look: use Home with no mouse and no pad. |
| UI-09-R48 | M | Gamepad: D-pad and left stick move, A presses, B goes back. Holding a direction repeats (first after the existing delay, then at the existing rate); in the shelf one repeat step moves one tile, never skips tiles, and stops at the end. A held direction does not queue moves after release. | `REPEAT_FIRST 380 / REPEAT_EVERY 110` in `gamepadNav.js` | Look: hold Right for 2 s, release: the focus stops within one repeat interval. |
| UI-09-R49 | M | Mouse: hovering a tile does not move the focus away unexpectedly; clicking a tile focuses it (a click on the already focused tile plays it, or per the Designer: single or double click, one rule); the mouse wheel and horizontal swipe scroll the shelf; clicking Play, "...", tabs and icons works. When the mouse is used the pad's "pad mode" focus style turns off (existing `data-input`). | CD-001 Q2 = a | Look: each. |
| UI-09-R50 | M | The three inputs can be mixed at any moment without a mode switch: after mouse use a pad press continues from the focused item, and the reverse. | BA | Look: alternate. |
| UI-09-R51 | M | While a game runs or a dialog/menu is open, Home's keys and pad do not act on the shelf behind it (no unseen moves, no second launch). | BA; `startGamepadNav(paused)` | Look: with the menu open press Right: the shelf does not move. |
| UI-09-R52 | S | (Changed, Q7 = A.) The on-screen hints for pad users show while the pad is the last input, as the app's own neutral text labels "A Play" (or "A Resume" when R32 says so) and "B Back"; no vendor glyph shapes or colours. | BA; licence; Q7 = A | Look: hints appear after a pad press and are gone after a mouse move. Read: labels only, see R67. |

### 3.9 Reduced motion and performance (user-visible requirements; numbers by the TA)

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R53 | M | With "reduce motion" (the OS preference) all Home animation is removed or reduced to an instant change: no enlarge animation (the tile is just larger), no cross-fade, no sliding of the shelf, no parallax; the blur is off (R28). Information and focus remain fully visible. | accessibility; CD-001 Q5 | Look: turn the OS option on; move through Home. Read: the CSS and JS check the preference. |
| UI-09-R54 | M | Moving the focus feels immediate: from key/pad press to the new tile enlarged and the title shown within one frame budget (TA's number), also on the weakest machine in the supported list, without waiting for the hero. | the user's wish for a smooth console feel | Measure: time from input to the next paint, 95th percentile, with 1000 games (TA sets the number and the machine). |
| UI-09-R55 | M | The animation and the hero change keep a smooth frame rate; if they cannot, the app drops the costly part (blur first, then the cross-fade) on its own, without a dialog. | CD-001 Q5 | Measure: with the CPU slowed, frames per second after the fallback are at the TA's number or better. |
| UI-09-R56 | M | Home uses no continuous animation when idle: no moving background, no timers other than the clock minute tick; so a laptop on battery is not kept busy. | BA | Measure: idle CPU on Home stays at the TA's number (near zero). |
| UI-09-R57 | M | Opening Home from the Library shows the first usable frame (first tile and Play focused) within the TA's number, and covers/hero fill in after it. | BA | Measure: time from the open command to the first frame, with 1000 games. |
| UI-09-R58 | S | Memory: the cache of blurred pictures (R27) has an upper size and drops the oldest first; the app's memory after going through 200 games on Home grows by no more than the TA's number. | BA | Measure: memory before and after. |

### 3.10 Accessibility

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R59 | M | Every control has an accessible name in words (tiles: the game title and, if blocked, why; icons: "Search", "Settings"; "..." as in R31); the clock and decorative images are marked so a screen reader does not read noise (hero `alt=""`/hidden). | accessibility | Read: the accessibility tree of Home lists these names. Look: with VoiceOver on macOS, move through the screen (not run by the BA). |
| UI-09-R60 | M | Text contrast is at least 4.5:1, large text and icons 3:1, over the hero, for every combination of picture (R25). Information is never given by colour alone (blocked, favourite, focus). | WCAG 2.1 AA (BA's choice of level, open to the user) | Measure: contrast with test pictures. |
| UI-09-R61 | M | Text is at least the size the Designer sets for a 10-foot view and still readable at the smallest supported window size (the Home must not clip the title, the buttons or the panel at 1000 x 640 or smaller windows, with the content scaling or the panel stacking). | `docs/03-design/UI.md`; the app window can be narrowed | Look: at 1280 x 800 and at the smallest window size the app allows. |
| UI-09-R62 | M | Everything is reachable and usable with the keyboard alone and with the pad alone (R47, R48), with no step that needs a mouse. | CD-001 Q2 = a | Look: the whole flow of section 1 with each device alone. |
| UI-09-R63 | S | System text scaling / zoom up to 200 % does not hide the Play button or the title. | accessibility | Look: zoom the app to 200 %. |

### 3.11 Licence, non-negotiables, documents

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R64 | M | Nothing of the reference console vendor is used: no name, logo, icon, font, sound, artwork or wording of theirs; the text on Home uses the app's own words, fonts (Space Grotesk, Inter, as in `docs/03-design/UI.md`) and icons. | CD-001 Q4 ("in any case") | Read: no vendor term in the diff (searched by the Tester) and no new asset without a recorded origin. |
| UI-09-R65 | M | vuretro adds no ROM, BIOS file, game artwork, or Apple's Game Porting Toolkit with this item; the test data for Home uses made-up game names and generated pictures. | AGENT.md non-negotiable | Read: the diff adds no such file; test pictures are generated by script or hand-made. |
| UI-09-R66 | M | Any new icon, glyph, sound or font added for Home has a recorded source and a licence that allows use in vuretro (`vendor/` rule). Preferred: icons drawn for the app or from already vendored sets. | AGENT.md | Read: the origin of each new asset is written in the handoff report. |
| UI-09-R67 | M | (Changed, Q7 = A.) The pad hints (R52) use neutral text labels drawn for vuretro and do not use `PsGlyph.svelte` or any vendor-like button set. Pad-specific glyphs by detected pad are a possible later item. | CD-001 Q4; Q7 = A | Read: the Designer lists the labels; no `PsGlyph` import in the Home components. |
| UI-09-R68 | M | In the same change: `docs/03-design/UI.md` gets a Home section (modes, input, the hero rule and blur rule), `docs/09-user-guide/USAGE.md` describes how to open Home and what its buttons do, and the Shortcuts list (`controls.js`) gets the Home shortcut. | process: docs updated with the change | Read: diff of these files. |
| UI-09-R69 | M | The pure logic (shelf list R10, hero source R22, blur decision R29, info/progress text R36-R38, focus index R15/R17, clock text R44) lives in `ui/src/lib` with `node:test` tests listed in `package.json`. | repo convention | `npm test` runs and passes the new files. |

### 3.12 Added in revision 2 (domain rules)

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R70 | M | A tile never silently crops box art: the picture is shown whole inside a fixed-size tile (contained over a backdrop made from the same picture, or a per-system tile shape; the Designer chooses and states which). Box art ratios from 0.7 to 1.4, portrait arcade frames and tiny handheld frames all look intentional. Screenshots (not box art) may be scaled pixelated; box art is scaled smooth. | DR-9, DR-12 | Look: a tall box art (0.7), a wide one (1.4), a 4:3 screenshot, a portrait arcade frame and a tiny handheld frame as tiles: none is cut off or stretched. Read: pixelated rendering is chosen by image kind. |
| UI-09-R71 | M | Home's values (play time, last played, save slots, shelf order) come from the last refresh and change only after a game ends and the library refreshes (DR-1, DR-3). While a game runs, Home shows the old values and does not show a running timer or a made-up value. (Changed: last played is in the title block, R36.) Moving "Continue playing" to a just-started game happens at the next refresh. | DR-1, DR-3 | Look: start a game from Home, return to Home while it runs: values unchanged; after it ends they update. Read: no local counter of play time in the UI. |
| UI-09-R72 | M | (Changed, ADR-002 = option C.) Native games (the Road Rash port) will get `last_played` and `play_secs` through a separate additive item (its own backlog item, not part of UI-09). Native games appear on the shelf once that item lands; until then Home shows only the games it can list correctly and must not show a native game with a false "Not played yet" or an empty tile. When they appear they follow Windows-like rules: approximate time, zero save slots, usually no image (DR-2, DR-5). | BA gap; DR-2, DR-5; ADR-002 = C (user's decision, 2026-12-08) | Read: the Engineer's note says whether the separate item has landed; Look: the Road Rash port on Home matches that state, with no error, no false value and no empty tile. |
| UI-09-R73 | M | The hero from a low-resolution image (a screenshot 160-640 px wide, a slot thumbnail) is only ever blurred and dimmed, or contained and pixelated over a blurred copy; it is never shown as a sharp full-bleed picture. Portrait and tiny frames are contained, not stretched. This holds also when the blur is off (R28, R29 Off): then the hero is dimmed and contained, not enlarged sharp. | DR-10, DR-12 | Look: a 160 px screenshot and a portrait arcade frame as hero, blur on and off. |
| UI-09-R74 | M | Content (top bar, shelf, buttons, panels) keeps 3-5 % safe margins from the window edges; only the hero background reaches the edges (R3). Text size is the Designer's (guidance: about 24 px at 1080p). | DR-13 | Measure: distance from each edge to the nearest control at 1920 x 1080. |

### 3.13 Added in revision 4 (the user's accepted proposals P1-P5, 2026-12-08)

All are (New). Pri S = should, C = could. They are requirements of v1 at that priority; the TA decides how.

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R75 | S | (New, P1.) Launch feedback and focus return. After the primary button is pressed it shows "Starting..." and is disabled until the game's window is up or the start fails; a second press, or Enter/A on the tile, cannot start a second copy. When the game ends and Home is shown again, the focus is on the same game's tile on the same tab, and the values refresh (R71). If the game no longer exists after the refresh the focus goes to its neighbour (R15). | P1 accepted; R6, R15, R19, R71 | Look: start a slow Windows game: the button shows the state and ignores a second press; close the game: the same tile is focused, no jump to the first tile. Unit: reuse of the focus function of R15. |
| UI-09-R76 | S | (New, P2; behaviour also stated in R32.) Quick resume details: the "Resume" label and its slot are decided from the slot list of the focused game, loaded per R39; the slot is the newest `saved_at` (DR-7), never the highest number; until the list has loaded the button reads "Play Game" (never a wrong "Resume"); if the slot cannot be loaded the game starts as "Play Game" would and a toast says so; "Resume" never shows for a game with zero slots (Windows, native, cores without save states: DR-5, DR-6). | P2 accepted | Unit: (game, slots, loaded?) gives (label, slot). Look: a libretro game with two slots saved in reverse order resumes from the later `saved_at`; a Windows game never shows "Resume". |
| UI-09-R77 | S | (New, P3.) Loading and no-art states: while the overview or covers load the shelf shows placeholder tiles of the final size (no layout jump, see R12) and input works at once, with no blocking "Loading..." screen; a game with no cover (the normal case for Windows, DR-8) offers "Set a cover…" in its "..." menu, using the Library's existing cover action (`chooseCover`, PNG/JPEG up to 8 MB) and the same result; if the Library has no such entry point for the game, the entry is not shown. | P3 accepted; DR-8 | Look: first open with 1000 games and slow covers: placeholders first, covers fill in, keys work at once. Look: a Windows game with no image: the entry is in the menu and sets the cover, the tile and hero update. |
| UI-09-R78 | S | (New, P4.) Focus memory and fast jump. Within a session Home remembers the last focused game and tab: leaving to Settings or the Library and coming back, and switching tabs and back, restores them (if the game is gone, its neighbour); only the first opening of a session follows R16. A jump moves the focus 10 tiles along the shelf (stopping at the ends) with the pad's shoulder buttons and with PageUp/PageDown on the keyboard. | P4 accepted; R16, R17 | Unit: `shelfMove` covers the 10-tile jump and both ends; a function restores (tab, path) from the remembered pair. Look: Settings and back, tab and back: same game focused; with a 100-game shelf, one shoulder press moves 10. Data dependency: see section 9 (shoulder buttons). |
| UI-09-R79 | C | (New, P5.) Marking. The first tile of the Games tab carries a small text label "Continue" when its game has a last-played time (and is not blocked). Games added in the last 7 days carry a text marker "New" (not colour alone), and an optional tab "Recently added" lists them, newest added first. (Changed, ADR-001 = option B.) The "New" marker and the "Recently added" tab depend on the new `added_at` field, which is built as its own small item; R79 stays S/C until that item lands. Home feature-detects the field: when `added_at` is absent on the games it receives, the "New" marker and the "Recently added" tab are not shown and nothing else changes; the "Continue" label does not depend on it. | P5 accepted (user: both the marker and the optional tab); ADR-001 = B (user's decision, 2026-12-08) | Unit: a function maps (game, now) to marker; the tab list function orders by date added. Look: the labels appear only when true and not on a never-played first tile. Data dependency: date-added, see section 9. |

## 4. Pure functions for `node:test` (suggested)

| Function | Checks |
|---|---|
| `homeShelf(overview, tab, query)` | R10, R11, R15, R43 |
| `heroSource(game, slots, covers)` | R22, R24, R30 |
| `blurOn(setting, reducedMotion, slow)` | R28, R29 |
| `homeInfo(game, slots)` | R36-R38 |
| `shelfMove(index, count, key)`, `keepFocus(oldList, newList, path)` | R15, R17 |
| `pickNext` with Home's rectangles | R18, R46 |
| `clockText(date, locale)` | R44 |

Not testable by `node:test` (Look/Measure by the Tester): rendering, focus ring and contrast, animation, the blur and its cost, frame times, memory, the native menu item, the OS reduced-motion option, VoiceOver.

## 5. Domain rules

Rules from the Domain Expert (read from the code, not run). Requirements cite them as "DR-n".

| ID | Rule | Used by |
|---|---|---|
| DR-1 | `last_played` means last STARTED (saved at launch), not last finished. | R36, R37, R71 |
| DR-2 | `play_secs` for libretro games is measured in the runner (pauses excluded, a Progress event every 30 s). For Windows and native games it is the wall-clock lifetime of the process (pauses included, approximate, can be too short for launcher-style games). So Windows games DO report play time; it is shown as approximate. | R37, R38 |
| DR-3 | `play_secs` is added only when the game ends, so Home shows old values while a game runs, and the time of a session is lost if the app dies. "Clear recent" sets `last_played` to 0 but keeps `play_secs`. `play_secs` 0 with a non-zero `last_played` means "no time recorded". | R38, R71 |
| DR-4 | "Never played" means `last_played == 0` AND `play_secs == 0` (`library.js:129`). | R38 |
| DR-5 | Only libretro games saved through vuretro's runner have save slots and slot thumbnails. Windows and native games have zero slots (not an error). | R22, R34, R38 |
| DR-6 | Some libretro cores have no save states: zero slots too (not an error). | R38 |
| DR-7 | Slot thumbnails are unfiltered frames: they can be black or a fade. The "newest" slot is by `saved_at`, not by slot number. | R22 |
| DR-8 | Windows games usually have NO default image (no thumbnails folder, no ScreenScraper id): the fallback is gradient + system logo + title until the user sets a cover (`chooseCover`, PNG/JPEG, up to 8 MB). | R12, R22, R24 |
| DR-9 | The Library tile is 4:3, not square. `covers[path]` is box art first, then a screenshot; with art fetching off (the default) it is a game screenshot. Real box art ratios run from about 0.7 to 1.4: box art must not be silently cropped; use a fixed tile with the picture contained over a backdrop, or per-system shapes (the Designer chooses, R70). | R9, R70 |
| DR-10 | Screenshots are 160-640 px wide: usable only as a blurred, dimmed hero background (or contained and pixelated over a blurred copy), never as a sharp full-bleed picture. | R22, R73 |
| DR-11 | Plausibility is checked before an image becomes the hero (the `cover.rs` idea: not black, not a fade, not near-uniform); an implausible one falls back to the next source. | R22 |
| DR-12 | Pixelated (nearest-neighbour) scaling suits screenshots, not box art. No pixel-aspect correction exists. Vertical arcade frames are portrait; handheld frames are tiny. | R70, R73 |
| DR-13 | Keep 3-5 % safe margins around the screen edges for content (a TV may overscan). About 24 px text at 1080p is general guidance; the Designer decides the numbers. | R61, R74 |

Also relevant, from the code (unchanged): a Windows game runs in Wine as a separate process and window and the Dock shows "wine" (`app.playingNote`); a pad must be connected before a Windows game starts (`warnIfNoPad`) and Home must not hide that toast (R6). Not involved: Wine versions, renderers (DXVK/DXMT/D3DMetal), per-game fixes: Home changes what is shown, not how a game runs.

## 6. Why the architecture does not change

- UI only: a new view value (`app.view = 'home'`) next to the existing ones, Svelte components, pure modules in `ui/src/lib`. No Rust crate, Tauri command, `api.js` function or stored data format is needed: play time, last played, favourites, save slots and covers are read through calls that exist (section 2).
- The shell layout in `App.svelte` today always shows `Sidebar` next to `main`; showing Home without the sidebar is a change inside the UI shell, not an architectural one.
- New preferences (the blur setting; no start-screen preference, Q1 = A) are of the same kind as `vuretro.layout` and `vuretro.sidebar` in `localStorage`; whether the blur preference needs to be in the backup, or in the backend settings with the other game settings, is for the TA. If the TA decides it must be stored by the backend, that is a data-format change and needs an ADR.
- Caveat for the TA: if the save-state screenshot is too small (R22), making a larger hero image would need the runner or the core service to write a bigger image: that would leave "UI only" and need an ADR. Not assumed here.
- Hence no ADR is requested by the BA for this item (process step 2: the BA records why); the TA may overrule it for the two cases above.

## 7. Traceability to CD-001

| CD-001 decision | Requirements |
|---|---|
| Q1 = a: Home mode next to the Library; Library stays (and the spec's Q1 = A: Library is the start screen) | R1-R8 |
| Q2 = a: keyboard, gamepad, mouse in v1, on `gamepadNav.js` | R16-R21, R46-R52, R62, R78 |
| Q3 = b: shelf, hero, Play, "...", search, settings, clock, tabs, info block, progress panel; no avatar, no online news | R9-R15, R31-R44 (R41 for the exclusions) |
| Q4 = a now (existing covers, save-state screenshot, gradient); c later; b only after a terms check; no vendor assets | R22-R24, R30, R64-R67 |
| Q5 = a: blur once and cached; off on reduced motion or slow frames; override setting | R25-R29, R53-R58 |

## 8. Out of scope (v1)

- The avatar, accounts, friends, online status; online news or any feed; any network call by Home.
- ScreenScraper wide artwork or any new artwork source (needs its own terms check, CD-001 Q4 b).
- A per-game user image override (CD-001 Q4 c, later).
- RetroAchievements and trophies on the progress panel (M5).
- Making Home the start screen, or any "Start in" setting (decided Q1 = A; a separate future item).
- Changing the Library, its sort/filter, the sidebar, Cores, Controls, Macros, Settings (beyond one new setting and one sidebar/menu entry).
- An on-screen keyboard for the pad (decided Q5 = A).
- Pad-specific glyphs by detected pad (a possible later item, Q7 = A).
- Sounds and music on Home, including move/confirm sounds (P6, rejected by the user 2026-12-08); launching a game by voice; controller rumble on Home.
- Themes, a user-rearranged shelf, multiple shelves (rows) by system or genre, folders, a store.
- A separate "Big Picture" window or launch flag (CD-001 Q1 option c).
- Native OS full screen (the existing window options are unchanged).
- Any change to how games run, to Wine, renderers or per-game fixes.

## 9. For the Technical Architect (numbers and decisions left to you)

- Frame and latency budgets (R54-R58) and the machine they are measured on; the "slow frame" rule of R28 (how many frames over what time).
- Where the blur setting lives; how the blur is made once (offscreen canvas, pre-scaled image) and the cache bound.
- How the hero decides a slot thumbnail or cover is plausible (not black, not a fade, big enough; DR-7, DR-11): reuse the `cover.rs` idea in the UI or expose a flag from the backend (the latter would need an ADR).
- Sharing the game menu definition between Library and Home (R34) without copying it.
- Verify whether native games (the Road Rash port) appear as `GameInfo` rows and what Home shows for them (R72).
- Whether the cover cache can hold the image's real size and kind (box art vs screenshot), which R70, R73 and DR-12 need; today `covers[path]` is only a data URL.
- Date added (R79): decided by ADR-001 = option B: a new `added_at` field built as its own small item; Home feature-detects it and hides the "New" marker and the "Recently added" tab until it exists. Native games (R72): decided by ADR-002 = option C: `last_played` and `play_secs` for native games come from a separate additive item.
- Settings (R29): the `settingsTabs.js` tab list and its test gain a seventh tab "Home" (D5), an app-level tab without a scope bar; SPEC-SET-13 listed six tabs.
- Shoulder buttons (R78): `gamepadNav.js` maps only A, B and the D-pad (indices 0, 1, 12-15). Adding the shoulder buttons (standard mapping 4 and 5) is an addition beside the existing moves (R46); state whether it touches the existing function or sits beside it.

## 10. Open questions: all closed (Decided by the user 2026-12-08)

| # | Question | Decided by the user 2026-12-08 | Where it landed |
|---|---|---|---|
| Q1 | Start screen | Option A: the Library stays the default start screen in v1; a "Start in: Library / Home / Auto" setting is a separate future item | R7, R8 |
| Q2 | Shelf order and tabs | Option A: tabs Games, Recent, Favorites; Games = last started first, then never played A-Z | R10, R42 |
| Q3 | Shelf size | Option A: all games, loaded lazily, no cap | R14, R78 |
| Q4 | Hero source | Option B: cover first, then a plausible slot thumbnail, then the gradient | R22 |
| Q5 | Search on a pad | Option A: typing filters the shelf; the pad's search icon opens the Library search | R43 |
| Q6 | Duplicated "last played" | Option A: shown once, in the title block; play time and save states in the progress panel | R36, R37, R40 |
| Q7 | Pad hint glyphs | Option A: own neutral labels "A Play / B Back" | R52, R67 |
| P1-P5 | Proposed additions | Accepted as proposed (P2 changes what Play does; P5 adds a "New" marker and an optional "Recently added" tab) | R75-R79 |
| P6 | Sounds | Rejected: out of scope | section 8 |

Nothing is left for the user to decide in this spec. The user accepted these decisions; the user has not yet read all requirements, so the spec stays `draft`.

### 10b. The analysis behind the decisions (kept for the record; the table above rules)

The text below is the earlier question text and the BA's recommendations that the user accepted. Where it says "the user decides" or "open", read it as decided above.

See the table in the BA report: Q1 start screen; Q2 shelf order and tabs; Q3 shelf size for large libraries; Q4 hero order (revised: see below); Q5 text entry for search with a pad; Q6 where "last played" appears (once or twice); Q7 which pad glyphs.

Q4 (revised with DR-5, DR-7, DR-10, DR-11). Facts: slot thumbnails exist only for libretro games with save states, are unfiltered (black or fades possible) and low resolution; the cover is box art or, by default, a game screenshot, also low resolution; Windows games usually have neither. Both are only usable blurred. Options: A, the newest plausible slot thumbnail first (it shows where the player stopped), then the cover, then the gradient; B, the cover first, then the plausible slot thumbnail, then the gradient (steadier look, a box art hero is the same every time); C, always the cover then the gradient, never the slot thumbnail (simplest, but the data the user's decision named is unused). The earlier recommendation of A no longer holds as stated: the thumbnail is blurred anyway and may be implausible, so its extra value is small. The BA gives no recommendation between A and B on facts alone; if one is wanted for a default, B is the steadier look and A the more personal one. The user decides.

### BA recommendations (console-experience view, revision 3)

These are recommendations only. Anything that changes the default start screen, what is shown by default, or the scope of CD-001 is the user's call. Evidence is general launcher conventions and the code facts above; nothing was measured and no player was observed.

**Q1. Start screen. Recommendation: A, keep the Library as the start screen in v1.** Reason: on this app the main use is mouse and keyboard on a Mac with a big imported collection, and a person who opens it to import, sort or fix a game expects the Library. The couch screen is something you choose to enter. Risk if the user picks otherwise: B surprises every existing user with a screen without a sidebar and with sparse art; C (last used) makes the app start differently each time, so a user who left on Home with a game closed meets a screen they cannot predict. D (Home when a gamepad is connected, Library otherwise) is the best later idea, because a connected pad is a good sign of couch use, but a pad connected at a desk, or a pad that wakes late, would change the default without asking, and it hides the choice; if the user wants it, add it after v1 as an explicit setting "Start in: Library / Home / Auto (Home when a pad is connected)" with Library as the default. Watch after release: how often Home is opened, how long a Home session lasts, how often users go straight back to the Library within 10 s (a sign Home does not serve them), and whether anyone turns the start setting on.

**Q2. Shelf order and tabs. Recommendation: A, tabs Games, Recent, Favorites, with Games ordered by last started first, then never-played A-Z.** Reason: continue-playing-first is the norm: the first tile you land on is the game you were in, so "open, A, A" resumes it (the goal in section 1). Tabs match it, because Games already starts with the game to continue, so a separate "Continue" shelf would be a second row saying the same thing and would break the one-row idea of CD-001. Mark the first tile with a small text label "Continue" (a proposal, P5) when it has a last-played time. Risk if otherwise: B (sections in one row) makes the row long and confusing to move along; C (Recent only) leaves a new user with an empty screen. Watch: the share of launches from the first tile (if high, the order is right), and the share of launches from Favorites (if near zero, drop the tab later).

**Q3. Shelf size. Recommendation: A, all games, loaded lazily, no cap.** Reason: a cap makes players wonder where the rest went and forces a second place to browse; because the order is recent-first the games players want are within the first 20 tiles anyway, and the Library is one Esc away for big collections. A horizontal row of 1000 is slow to cross, so add a fast jump (P4: shoulder buttons or PageUp/PageDown move 10 tiles; Home/End already in R17). Risk if B: a hard cap hides games and the "All games" tile is a dead end on a pad. Watch: the number of games a user moves past before launching (if often over 50, add letter jump or send them to the Library).

**Q4. Hero source. Recommendation: B, the cover first, then a plausible slot thumbnail, then the gradient.** Reason: players recognise a game by a picture that is the same every time, and a hero that changes with the last save (a black frame, a fade, a menu, a spoiler) looks random and often bad once blurred. For most users of this app the library is mostly screenshots (the default cover is a screenshot, DR-9) or has no art at all (Windows, DR-8), so the "cover" is already a screenshot and a slot thumbnail adds change but little information; where there is no cover, a plausible thumbnail is better than a bare gradient, which is why it stays as the second source and keeps the user's CD-001 wording (cover or save-state screenshot). A (thumbnail first) is the choice if the user values "this is where I stopped" over stability. Risk if A: the hero flickers between unrelated frames from game to game and shows unplausible frames until checked (DR-11). Risk if C: the user's named save-state data is unused and games with no cover get only a gradient. For a library with no art at all the honest result is the gradient + logo + title (R12, R24); that is acceptable only if the empty state tells the user how to add a cover (P6 is a proposal for a hint, in the "..." menu: "Set a cover..." if it exists in the Library). Watch: how many games end on the gradient (a measure of how much art users have), and complaints of "ugly background".

**Q5. Search with a pad. Recommendation: A: typing on a keyboard filters the shelf; the pad's search icon opens the Library's search (which has a text field and the system's keyboard).** Reason: console players search rarely; they scroll or use tabs. An on-screen keyboard is a large feature for something used seldom, and the shelf is recent-first so the game wanted is usually near. Risk if C: a pad-only user sees a search icon that does nothing useful, which looks broken: so the icon must always do something (A). Risk if B: weeks of work on one icon. Watch: how often search is used on Home and whether pad users reach the Library search.

**Q6. Duplicated "last played". Recommendation: A, show it once.** Reason: the same fact twice on a screen of few things reads as clutter, and the user's rule is "no redundant UI". Put "Last played" with the title block (what you want to know before pressing Play), and put play time and save states in the progress panel. If the user wants the panel to carry it (as the reference), move it there; the point is one place. Risk if B: two lines saying the same, and two places to keep right when the value changes after a game ends (R71). Watch: nothing special; check in review that no fact appears twice.

**Q7. Pad hint glyphs. Recommendation: A, the app's own neutral glyphs (plain letters or shapes drawn for vuretro).** Reason: the hints must be right for the pad in the player's hands: players with different pads expect different symbols, and shapes copied from one vendor's set look wrong or hostile on another pad and carry a licence question. Neutral text labels such as "A Play, B Back" are understood on any pad. Risk if B: confusion on a pad with other labels, and a possible licence/design-identity question that CD-001 Q4 wants to avoid. Watch: whether users ask for pad-specific glyphs (then add them by detected pad as a setting).

**Q4 left open earlier: closed here with B.** The user still decides.

Also open for the Designer (not the user): clock/search placement details, the wording of labels, the look of the placeholder, the "Home blur" setting's place in Settings, the single/double click rule of R49.

## 11. Assumptions and gaps (see also section 14 for the roles)

- No image of the reference screen is in the repository; everything comes from the user's words in the task text and CD-001 section 1. The layout may differ from what the user has in mind in details (for example whether the info block is left or centre).
- R28 "stays off for the session once switched off for slow frames" is the BA's choice to avoid a flapping image; the user may change it.
- WCAG 2.1 AA (R60) is the BA's choice of level; the repository has no stated accessibility standard.
- The domain rules DR-1..DR-13 (section 5) come from the Domain Expert reading the code, not from running the app.
- Not verified: nothing was run. Still open: whether native games (the Road Rash port) appear as `GameInfo` rows (R72); the exact thumbnail and cover pixel sizes on a real library; whether the `cover.rs` plausibility check can be reused from the UI as it is (R22/DR-7/DR-11 need a UI-side equivalent or a backend flag); the exact keyboard shortcuts already taken; nothing on a real TV or a real gamepad.

## 13. Proposed additions: accepted by the user 2026-12-08 (kept for the record)

P1-P5 are now requirements R75-R79 (P1 = R75, P2 = R32 and R76, P3 = R77, P4 = R78, P5 = R79); P6 was rejected and is in section 8. The table below is the original proposal text; the requirement rows rule.

| ID | Pri | Proposal | Why a console player expects it | Scope vs CD-001 | Criterion if approved |
|---|---|---|---|---|---|
| UI-09-P1 | S | Launch feedback and focus return. After "Play Game" the button shows "Starting..." and is disabled until the game's window is up or the start fails (a Windows game under Wine can take many seconds), and a second press cannot start a second copy. When the game ends and the app is shown again, the focus is on the same game's tile (and the same tab) as before, and values refresh (R71). | Without it the player presses A again, or comes back to a screen that has jumped to the first tile. | Partly covered by R6 (feedback as Library) and R15/R19 (focus kept after a refresh); the "Starting..." state and focus return after a game ends are new wording. Clarification, small. | Look: start a slow Windows game: the button shows the state and ignores A; close the game: same tile focused. |
| UI-09-P2 | S | Quick resume. If the focused game has a save state (libretro, DR-5), the primary button reads "Resume" and starts from the newest slot by `saved_at`; the "..." menu keeps "Play from the start" and the list of slots. Without a slot it reads "Play Game". | The most common console action is "pick up where I left off" in one press. | Changes what Play does (R32 says Play behaves as the Library's), so it is a product decision, not a clarification. Needs the user. | Look: a game with and without a slot: label and result match; Windows games always "Play Game". |
| UI-09-P3 | S | Loading and empty-art states. While the overview or covers load the shelf shows placeholder tiles (no layout jump), and when the library is large a short "Loading..." never blocks input; a game that has no cover offers a one-line hint in its "..." menu to set one. | A blank or jumping screen on first open looks broken, and many users here have no art (DR-8). | Inside CD-001 (R12, R14); the hint touches the existing cover action only. | Look: first open with 1000 games and slow covers: tiles appear first, covers fill in, input works at once. |
| UI-09-P4 | S | Focus memory and fast jump. Home remembers the last focused game and tab for the session (leaving to Settings or the Library and back, and tab changes, restore it; the first open of a session is still R16); shoulder buttons or PageUp/PageDown move the shelf by 10 tiles. | Players expect to return to where they were; a long shelf needs a faster way than one tile at a time. | Inside CD-001 (focus is the main idea); R16 and R17 would need a small amendment, so a user's yes is needed. | Unit: a function for (index, count, jump); Look: Settings and back restores the focus. |
| UI-09-P5 | C | "Continue" label on the first tile when it has a last-played time, and a "New" marker on games added in the last 7 days, with an optional "Recently added" tab. | Consoles mark the thing to resume and what is new; with imported collections, "what did I just add" is a real question. | The label is small; the tab and marker add a data rule (a date added, which the code may not have: not verified) and expand the tabs of CD-001 Q3: user's call. | Look: labels appear only when true; the tab appears only if approved. |
| UI-09-P6 | C | Sounds: soft, optional move/confirm sounds, off by default. | Consoles give audible feedback. | Out of scope today (section 8 lists sounds); also needs new assets with a licence (R66). The BA does not recommend it for v1. | Not defined. |

Why these five matter most: P1 and P2 are what a player does every session; P3 is the first 30 seconds; P4 keeps a long list usable; P5 helps people with fresh imports. P6 is the least useful and the most costly.

## 12. Change note (revision 2, after the Domain Expert's answers)

IDs are kept. Changed: R9, R12, R22, R24, R36, R37, R38, R39, section 2 (rows Play time, Cover picture, Save slots, Save-state screenshot), section 5 (replaced by DR-1..DR-13), section 9, section 11. New: R70 (tile shape), R71 (values refresh only after a game ends), R72 (native games), R73 (hero for low-resolution and portrait images), R74 (safe margins). Q4 restated; Q1-Q3, Q5-Q7 unchanged.

Revision 3 (console-experience review): added the "BA recommendations" block in section 10 and section 13 "Proposed additions (not approved)" (UI-09-P1..P6). No requirement R1-R74 was changed.

Revision 4 (the user's decisions Q1-Q7 and P1-P6, 2026-12-08):
- Changed: R7, R8 (Library is always the start screen, no start preference), R10 (tabs and order), R11 (note only), R14 (no cap), R16 (first open only), R17 (note), R22 (cover before thumbnail), R32 (Resume), R34 (play from the start, slots, set a cover), R36 (last played once, in the title block), R37 (no last played), R40 (S to M), R42 (tab set), R43 (pad search icon opens the Library search), R52 and R67 (neutral labels, no `PsGlyph`), R71 (note).
- New: R75 (launch feedback and focus return, S), R76 (resume details, S), R77 (loading and no-art states, S), R78 (focus memory and 10-tile jump, S), R79 (Continue label, New marker, optional Recently added tab, C).
- Moved to out of scope: P6 sounds. Section 10 is closed; sections 2, 8, 9 and 11 updated; section 13 kept as a record; section 14 added.
- Count: 79 requirements (69 M, 9 S, 1 C). The earlier R40 was S and is now M, so S dropped by one there and rose by five with R75-R79 (R32 stays M although its Resume part is also R76, S).
- Note on CD-001: Q3 of CD-001 described the progress panel as play time, save slots and last played. The user's Q6 = A moves last played to the title block; this is the user's later decision.

Revision 5 (the user's approval of the Designer's decisions D1-D11 and of ADR-001 = B and ADR-002 = C, 2026-12-08). Status stays `draft` until the user reads the whole spec.
- Changed: R2 (first sidebar row above the Library group, also in the rail, D7; shortcut Cmd/Ctrl+Shift+H, D8), R4 ("‹ Library" button as the way out, D4), R24 (Windows system colour `#6ea8fe`, D10), R29 (blur setting in a seventh Settings tab "Home", D5), R34 ("Play from the start" and slot entries only for games with save states, D6; spelling "favorites"), R35 (spelling "Favorites", D11), R41 (the bar lists the "‹ Library" button first, D4), R72 (native games appear once the separate item lands, ADR-002 = C), R79 (depends on the new `added_at` field, own item, feature-detected, ADR-001 = B).
- Decisions recorded: ADR-001 = option B (`added_at` field), ADR-002 = option C (native games get `last_played` and `play_secs` through a separate additive item). Both are separate backlog items outside UI-09.
- Not changed in this revision: D1-D3, D9 do not touch requirements as worded here (the BA was told only D4-D8, D10, D11 do). The Settings tab count in SPEC-SET-13 (approved) is not edited; R29 adds a seventh tab on top of it and the PM should note that on that item. Counts unchanged: 79 requirements (69 M, 9 S, 1 C).

Revision 6 (D16-D19 and the TA's confirmations, 2026-12-08). Docs only; no new IDs. Status stays `draft`.
- Changed: R1 (wording exception D16: Windows colour `#6ea8fe` also on Library tiles, list rows and the rail; nothing else changes; V88-V95, V94), R22 ("generated background (gradient with the system logo)"; literal reading confirmed by the TA: newest `saved_at` only, ties to the smallest slot number, the next slot is not tried; criterion extended), R24 (same wording), R37 (`formatPlaytimeApprox` for Windows and native, exact `formatPlaytime` for libretro; V40), R38 (`formatPlaytimeApprox` example "about 2h"; D18 case `last_played` 0 with `play_secs` > 0, V97), R21 (D19: empty shelf focus lands on the selected tab, empty library on the first Welcome button; V98, V63, V64), section 2 (play-time row).
- Not changed: counts (79 requirements: 69 M, 9 S, 1 C); behaviour of R22 and R24.
- Note on the D16 wording: the user's approval of D16 is recorded in screen-spec section 9; R1's exception is the only edit to the Library statement.

Revision 7 (Tester finding, W3c, 2026-12-08). Docs only; no new IDs. Status stays `draft`.
- Changed: R42 (wording and acceptance column): R42 said a tab change always puts the focus on the first tile, R78 says switching tabs and back restores the remembered game; they conflicted. Now: first visit of a tab in the session = first tile; a revisit = the game remembered for that tab. R78 is unchanged (it already reads this way).
- Not changed: counts (79 requirements: 69 M, 9 S, 1 C). The built behaviour already matches this reading.
- Open for the Designer (notes only, not requirements, not decided by the BA): (1) whether Settings shows a visible Back control; (2) the copy of the empty Games tab; (3) the wording of the backdrop. They become requirements only after the Designer rules and the user approves.

## 14. Hand-off lists for the next roles

### For the Designer
- Screens and states: Home with games (first open, later open per R78), Home with no games (R35, Welcome content), an empty tab (R35), loading (R77), the "..." menu (R34), search active and "No games match" (R43), Starting... (R75), blocked game (R11), a game never played / no time recorded / no save states (R38), game running (R71).
- Focus order and paths: R16-R21, R47, R78 (top bar, tabs, shelf, primary button, "...", back to the last tile); the search icon on a pad opens the Library search (R43).
- Tile: fixed outer size, contain-with-backdrop or per-system shape for box art ratios 0.7-1.4, pixelated for screenshots only, no cropping (R9, R70, DR-9, DR-12); placeholder with system logo and title (R12, R24).
- Hero: cover, then plausible thumbnail, then gradient; always blurred and dimmed, contrast 4.5:1 (R22, R25, R73); cross-fade and its reduced-motion version (R26, R53).
- Title block: title, system, last played once (R36, R40); progress panel: play time (approximate for Windows and native) and save states only (R37, R38); the exact wordings "Not played yet", "No time recorded", "No save states", "No save states (the game saves by itself)".
- Copy and labels: "Play Game" / "Resume" / "Starting...", "Continue" and "New" markers (R79), pad hints "A Play" and "B Back" as neutral text labels (R52, R67); the "Home background blur" setting's place and wording (R29); the Home entry in the sidebar, menu and shortcut (R2); the click rule (R49).
- Margins and size: 3-5 % safe margins, about 24 px text at 1080p as guidance (R61, R74, DR-13); the smallest window size (R61).
- Design gate: the user must approve the design before the build.

### For the TA (Engineer)
- Data dependencies: date added (R79, may not exist, ADR if a new field); shoulder buttons in `gamepadNav.js` (R78); the plausibility check of `cover.rs` reused in the UI or exposed by the backend (R22, DR-11; backend is an ADR); image size and kind for each cover (R70, R73); native games as `GameInfo` rows (R72).
- Performance: budgets and the test machine (R54-R58), the slow-frame rule (R28), blur cache and its bound (R27, R58), lazy covers for 1000+ games with no cap (R14).
- Settings: where the "Home background blur" setting is stored and whether it goes into the backup (R29); no start-screen preference in v1 (R8).
- Shared "..." menu definition between the Library and Home (R34); `gamepadNav.js` changes only as additions (R46).
- Pure functions and tests listed in section 4 plus: the resume label and slot (R76), focus restore and 10-tile jump (R78), marker and Recently added list (R79).
- ADR candidates: backend storage of the blur setting; a new date-added field; a backend plausibility flag or a larger hero image written by the runner. None is required if the UI-only route holds.

### For the Domain Expert
- Nothing open from the BA beyond confirming, when the Engineer reports, whether native games (the Road Rash port) report play time and have slots as DR-2 and DR-5 assume, and whether slot thumbnails for a given core are usually plausible (DR-7, DR-11).
