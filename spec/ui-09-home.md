---
id: SPEC-UI-09
status: draft
date: 2026-12-08
author-role: ba
sources: CD-001 (the user's five decisions, 2026-12-08); the user's description of a reference console home screen (no image in the repository); docs/work/backlog.md (UI-09); docs/dev/PLAN.md (M4); docs/dev/UI.md; ui/src/App.svelte, components/Library.svelte, SaveSlots.svelte, Sidebar.svelte, lib/store.svelte.js, lib/library.js, lib/gamepadNav.js; crates/core/src/model.rs (GameInfo, SaveSlot); spec/settings-layout.md (format)
links: UI-09 (docs/work/backlog.md), docs/work/decisions/CD-001.md
---
# A console-style Home screen (UI-09)

Requirement ids are `UI-09-R<n>` (as the PM asked). "Look" = a person looks at the running app (Tester). "Unit" = a `node:test` test of a pure function in `ui/src/lib`. "Read" = a reviewer reads the code or diff. "Measure" = a number is read from the running app; the number itself is for the Technical Architect (TA) to set (section 9).

## 1. Problem and goal

Today vuretro has one way to browse: the Library (sidebar + cover grid/list, a "Continue playing" card, a details panel). It is dense and mouse-first. The user wants a second, couch-style way: one full-window screen where a row of big tiles, a large picture of the focused game and one big "Play Game" button are all you need, driven by a gamepad, keyboard or mouse. The Library stays (CD-001 Q1 = a). Only the layout idea of the reference is used (CD-001 Q4); nothing of its vendor.

Goal in one sentence: from a cold start of the Home you can see what you played last and start it with two inputs (for example "A" on the first tile, then "A" on Play), with no configuration.

## 2. What data exists today, and what is new (for the TA)

| Need | Exists today? | Where | Note |
|---|---|---|---|
| Game list, title, system | Yes | `overview.games` (`GameInfo`) | |
| Last played (time) | Yes | `GameInfo.last_played` (unix secs, 0 = never) | formatted by `formatAgo` |
| Play time | Yes | `GameInfo.play_secs` (secs, 0 = none) | formatted by `formatPlaytime`; accumulated from the runner's `progress` events, so it covers games run by the runner; **not verified** that Windows (Wine) games report it |
| Favourite | Yes | `GameInfo.favorite`, `toggleFavorite` | |
| Blocked / cannot play | Yes | `GameInfo.blocked` (a reason text) | `play()` refuses and toasts it |
| Cover picture | Yes | `covers[path]` (data URL, opt-in sources, own images, generated previews), `loadCovers` | which sources fill it by default and the pixel size: **not verified** |
| Save slots (count, time, has picture) | Yes | `api.saveSlots(path)` -> `{slot, saved_at, has_thumb}` | one call per game, so only for the focused game, never for the whole shelf |
| Save-state screenshot | Yes | `api.slotThumbnail(path, slot)` (data URL) | its pixel size is probably small; whether it is sharp enough as a full-bleed hero is for the TA to check |
| Start a game, or from a slot | Yes | `play(game, slot)` | same function as Library |
| Game actions (favourite, rename, show in folder, patch, remove, Wine tools) | Yes | `gameMenu` in `Library.svelte` (a context menu of the Library) | not reusable as a module today: it lives inside the Library component |
| Gamepad focus | Yes | `startGamepadNav` / `pickNext` in `gamepadNav.js` (moves by geometry between buttons, links, inputs, `role=button`, `role=switch`; A = click, B = Escape; repeat 380 ms then 110 ms) | |
| "Reduce motion" | Partly | CSS `prefers-reduced-motion` is used in components; **no app-level setting or JS check exists** | |
| Slow-frame detection | **New** | | measured in the UI |
| Blurred, cached image per hero source | **New** | | derived in the UI; not stored in a backup |
| Generated gradient from cover colours | **New (derived)** | `colorOf(system)` exists (one colour per system); a gradient from the picture's own colours does not | derived once per image, cached |
| Setting "Home background blur" (Auto / On / Off) | **New** | | one preference; where it is stored is the TA's call |
| Setting for the start screen | **New only if** open question Q1 is answered "Home" or "Last used" | | |
| Which view the app was on at last exit | **New only if** Q1 = "Last used" | | |
| Clock | **New** (no data, the system time of the machine) | | |

No new backend data (play time, last played, save slots, favourites) is needed. The TA should confirm that the save-slot screenshot is large enough for the hero and say what happens when it is not (R22).

## 3. Requirements

Priority: M = must for v1, S = should. Each row: ID, priority, requirement, source, criterion. Sources "CD-001 Qn" are the user's decisions; "BA" means derived from the code or good practice and open to the user's review.

### 3.1 Entry and exit

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R1 | M | The app has a Home mode next to the Library. The Library, its sidebar and all its features are unchanged and stay available. | CD-001 Q1 = a | Look: both modes can be opened and left; every Library function that worked before works. Read: no Library behaviour is removed from the diff. |
| UI-09-R2 | M | Home can be opened from the Library by a visible control in the sidebar (also when the sidebar is folded to the rail) and by a menu item and a keyboard shortcut. The control has a text name and a tooltip. | CD-001 Q1 = a ("toggle in the sidebar/menu") | Look: the three ways each open Home. Look: the shortcut is listed in Settings > Shortcuts. |
| UI-09-R3 | M | Home fills the whole app window: the sidebar is not shown on Home. | the user's description ("full-screen home") | Look: on Home no sidebar column is visible and the hero reaches all four window edges. |
| UI-09-R4 | M | Leaving Home: the Escape key and the gamepad B button go back to the previous view (the Library, or Settings' origin per R5) when no menu, dialog or search is open; with one open, they close that first. A visible way to leave with the mouse exists (a "Library" tab or button in the top bar). | BA; `gamepadNav.js` sends B as Escape | Look: from Home with nothing open, Esc and B land on the Library; with the "..." menu open, the first Esc closes only the menu. Look: the mouse route. |
| UI-09-R5 | M | The settings icon opens the existing Settings view. Leaving Settings returns to the screen it was opened from (Home when opened from Home). | CD-001 Q3 (settings icon); BA | Look: Home > settings > Esc/B or the way back returns to Home with the same game focused. |
| UI-09-R6 | M | A game started from Home does not hide or break the running-game feedback of the Library: the "now playing" banner and "Started <title>" toast appear as they do from the Library, and a second press of Play while a game runs behaves as in the Library. | `play()` sets `app.playing` | Look: start a game from Home and from the Library; compare the feedback. |
| UI-09-R7 | M | Which screen the app shows at start follows the answer to open question Q1. Until it is answered, v1 starts as today (Library). | changes what is shown by default, so the user decides | Look: restart the app; the first screen is the one chosen in Q1. |
| UI-09-R8 | S | If Home is the open mode when the app closes, the next start follows R7 only (no hidden "remember"), unless Q1 = "Last used". | BA | Look as R7. |

### 3.2 The shelf (which games, order, count)

The code has no rule that combines "continue playing", "recent" and "favourites". Its rules today: sort `recent` = newest `last_played` first, never played at the end, ties by title; filter `recent` = games with `last_played`; filter `favorites` = `favorite`. Games of a system the user switched off are hidden (`visibleGames`). The shelf order and the tabs are open question Q2; the requirements below hold in every option.

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R9 | M | The shelf is one horizontal row of square tiles. A tile shows the game's cover (or the placeholder of R12) and no text except, for the focused tile, the title below it (R13). | the user's description | Look: tiles are square, in one row. |
| UI-09-R10 | M | Which games the shelf lists is decided by one pure function in `ui/src/lib` that takes the overview and the active tab and returns the ordered list; it uses the same visibility rule as the Library (games of switched-off systems hidden) and puts the game played most recently first. The rest of the order and the tab set follow Q2. | CD-001 Q3; BA | Unit: games with `last_played` 0 and >0, disabled system, favourites, ties by title give the expected order for each tab. |
| UI-09-R11 | M | Blocked games ("cannot play yet") are on the shelf like others but are marked with a text and an icon (not colour alone); their Play button is disabled and says why. | `play()` refuses blocked games | Look: a blocked game's tile and Play. Unit: the function lists them (or not, as Q2 says). |
| UI-09-R12 | M | A game with no cover shows a placeholder tile (system colour and the game title); a game whose cover is still loading shows the same placeholder, then the picture without the shelf jumping. | Library does the same (`nocover`) | Look: a library with and without covers; no tile changes size when its cover arrives. |
| UI-09-R13 | M | The focused tile is larger than the others and its title is shown below it, on one line, cut with an ellipsis when long, with the full title available as its accessible name. Moving focus changes the enlarged tile; only one tile is enlarged at a time. | the user's description | Look: move focus along the shelf. Read: the accessible name holds the full title. |
| UI-09-R14 | M | The shelf stays usable with 1000+ games: opening Home and moving focus do not load or draw every cover at once; covers load for tiles near the focus only. A cap or a final "all games" tile (Q3) is allowed. | PLAN M4 (1000+ ROMs) | Measure: with a library of 1000 games the Home opens and the focus moves without a visible hitch (limit set by the TA); Read: covers requested lazily (see `lazyCovers.js`). |
| UI-09-R15 | M | When the shelf changes (a game was added, removed, favourited, or finished) while Home is open, the shelf updates and keeps the focus on the same game if it is still there; otherwise on its neighbour. | `refresh()` runs after `play()` | Look: favourite the focused game on the Favorites tab: focus moves to a neighbour, no error. Unit: a function maps (old list, new list, focused path) to the focused index. |

### 3.3 Focus behaviour

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R16 | M | On opening Home the focus is on the first tile of the shelf (the game to continue, per R10) and the hero shows that game. | the goal in section 1 | Look: open Home; first tile focused. |
| UI-09-R17 | M | Left/Right move the focus one tile at a time along the shelf; at the first/last tile there is no wrap and no error (the focus stays; the pad may give a short "bump" feedback only if reduced motion is off). Home/End jump to the first/last tile. | BA | Unit: a function maps (index, count, key) to the new index. Look: both ends. |
| UI-09-R18 | M | Down from the shelf goes to the Play button; Up from the Play button goes back to the tile last focused; Up from the shelf goes to the top bar. Left/Right in the bottom row moves between Play and "...", in the top bar between its items. | BA; `pickNext` moves by geometry | Unit: `pickNext` with the rectangles of the Home layout moves as stated in all four directions. Look: with a pad. |
| UI-09-R19 | M | The shelf is the main stop: after any other control is used and closed (menu, dialog, search), the focus returns to the control that opened it, or to the last focused tile. | BA | Look: open "...", close it with Esc/B: focus is on "...". |
| UI-09-R20 | M | A visible focus indicator (not only the enlargement) is on whatever has the focus, in all three inputs when the keyboard or the pad is used; with the mouse it follows the usual hover rules. | accessibility | Look: Tab and pad through every control; each shows a ring of at least 3:1 contrast to its surroundings. |
| UI-09-R21 | M | Focus is never lost: at any time something on Home has focus after a keyboard or pad key, including after the shelf is empty (R35) and after a dialog closes. | BA | Look: after each of the above, a key press moves a visible focus. |

### 3.4 Hero background

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R22 | M | The hero is a full-bleed picture of the focused game, behind all other content, and changes when the focus moves to another game. Its source, in order: (1) the game's save-state screenshot (the newest slot) if it has one; (2) otherwise its existing cover; (3) otherwise a generated gradient. Whether (1) is before (2) is open question Q4. If the screenshot is too small to look acceptable full-bleed, the TA says so and the order is decided again. | CD-001 Q4 = a | Unit: a function maps (game, slots, covers) to the source kind. Look: one game of each case. |
| UI-09-R23 | M | The hero never uses a picture that vuretro did not already hold, and makes no network request of its own: covers come only from the opt-in sources the user already enabled; no wide artwork source is added. | CD-001 Q4 (b not in v1) | Read: no new URL or network call; with all cover sources off the hero uses the gradient. |
| UI-09-R24 | M | The generated gradient is made from the colours of the cover when there is one (and else from the colour of the game's system), is the same every time for the same game, and has no text on it. | CD-001 Q4 = a | Unit: the same input gives the same colours; a game with neither cover nor screenshot gives the system colour. |
| UI-09-R25 | M | The hero is blurred and dimmed so that text and buttons on top of it keep a contrast of at least 4.5:1 (normal text) or 3:1 (large text, icons, focus ring) on any picture, including a pure white one. | accessibility; CD-001 Q5 | Look: a white and a very bright test picture as hero; read the title, times, buttons. Measure: contrast checked on the worst-case test picture. |
| UI-09-R26 | M | Moving the focus changes the hero without a flash of the previous or an empty background: the new picture appears by a cross-fade (instant when reduced motion applies). When focus moves quickly (key held), only the picture where it rests is loaded (the intermediate ones are skipped). | BA | Look: hold Right along 30 games: no flicker, no queue of old pictures after stopping. |
| UI-09-R27 | M | The blur of a picture is computed once per picture and kept (cached) for the session, not recomputed while the focus moves or the window repaints. | CD-001 Q5 = a | Read: the code keeps a cache by picture and size. Measure: moving focus to a game seen before makes no new blur work (counter or timing set by the TA). |
| UI-09-R28 | M | The blur is switched off automatically (the hero is shown dimmed but sharp, or a cheaper darkening) when the system asks for reduced motion, or when frames are slow (the user-visible symptom: the shelf or the hero stutters). The switch-off is silent. Once switched off for slow frames it stays off for the rest of the session (no flapping between sharp and blurred). | CD-001 Q5 = a | Look: turn on "Reduce motion" in the OS: no blur. Measure: with the GPU throttled / CPU slowed (by the TA's method), the blur is off after the slow period and does not come back that session. |
| UI-09-R29 | M | A setting "Home background blur" with three choices Auto (default), On, Off overrides R28: On keeps the blur even when R28 would drop it, Off never blurs. The setting is in Settings (placement for the Designer), has a short explanation, and a changed value takes effect on Home without restarting. | CD-001 Q5 = a ("a setting to override") | Look: each choice, reduced motion on and off. Unit: a function maps (setting, reduced motion, slow flag) to blur on/off. |
| UI-09-R30 | M | The per-game user-chosen image is not in v1. The hero source order is built so that a later override can come before all others without changing the rest. | CD-001 Q4 = c later | Read: the source order is one list in one function. |

### 3.5 Title, Play and the "..." button

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R31 | M | Bottom-left of the screen: a large primary button "Play Game" and, next to it, a round "..." button with the accessible name "More actions for <title>". Both act on the focused game. | the user's description | Look: positions; the names are read by a screen reader or seen in the accessibility tree. |
| UI-09-R32 | M | "Play Game" starts the focused game with the same function as the Library (`play(game)`); for a game with a save state it still starts as the Library's Play does (no change of that rule); starting from a particular slot is offered in the "..." menu (R34). Disabled with the reason when the game is blocked (R11). | CD-001 Q3; `play()` | Look: start games of two systems; compare with the Library. Look: a blocked game. |
| UI-09-R33 | M | Pressing Enter, Space or the pad's A on the focused tile does the same as "Play Game" (one press starts the game). | BA ("two inputs to play" goal) | Look: from Home start, Enter on the first tile starts the game. |
| UI-09-R34 | M | The "..." button opens a menu of the focused game's existing actions: Play (and "Continue from slot N" for each save slot), Add to / Remove from favourites, Rename…, Show in folder, Apply patch…, Remove from library…, and for Windows games the Wine tools the Library menu offers. No action exists on Home that does not exist in the Library, and each does the same as there. The menu works with the three inputs and returns focus per R19. A destructive entry (Remove) still asks for confirmation as in the Library. Mouse right-click on a tile opens the same menu. | CD-001 Q3; reuse of `gameMenu` | Look: compare the entries of both menus for the same game; run each. Read: the entries come from one shared definition, not a copy (so the two menus cannot drift). |
| UI-09-R35 | M | Empty state, no games at all: the shelf and the two buttons are not shown; Home shows the same first-run help as the Library's Welcome (import ROMs, add a Windows game) with working buttons, over the gradient, and focus on its first button. A tab with no games (for example Favorites) shows a one-line message ("No favourites yet") and keeps the tab strip focusable. | `Welcome.svelte`; BA | Look: an empty library; a library with no favourites. |

### 3.6 Info block and progress panel

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R36 | M | Under the shelf, an info block shows for the focused game: system name, and "Last played <relative time>" (same wording as the Library, via `formatAgo`), and the game title if not already shown. Wording of labels is the Designer's. | CD-001 Q3 = b | Look: a played game. Unit: the text builder for the info block. |
| UI-09-R37 | M | The progress panel shows for the focused game: play time (via `formatPlaytime`), number of save slots, and last played. All from local data; no network, no account. | CD-001 Q3 = b | Look: a game with play time and two slots shows both numbers that match the Library's details panel. |
| UI-09-R38 | M | Empty states: a game never played shows "Not played yet" (no "0 min", no "1970"); a game with no save state shows "No saves" (no empty slot list); a game with play time 0 but a last played shows only what is known; a game of a kind that cannot report play time shows "-" and not a false 0. | CD-001 Q3; BA | Unit: the text builder for (never played), (played, no slots), (slots, no time), (all). Look: one game of each. |
| UI-09-R39 | M | The save-slot count loads for the focused game only, after the focus rests (not on every key repeat), and a stale answer for a game the focus already left is ignored. While loading the panel shows its last known value or a neutral placeholder, never the previous game's numbers. | `SaveSlots.svelte` already handles `stale`; BA | Look: hold Right: the panel does not show a wrong game's count. Unit: a function ignores out-of-date results (by path). |
| UI-09-R40 | S | The panel does not repeat what the info block says; each fact (last played) appears once on screen. | "no redundant UI" (AGENT.md) | Look: no fact is shown twice. (Note: the user asked for last played in both parts; the Designer decides where it sits, see question Q6.) |

### 3.7 Top bar

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R41 | M | Left of the top bar: tabs; right: a search icon, a settings icon and the clock, in that order. No avatar, no news, no online content. | CD-001 Q3 = b | Look: the bar holds exactly these. Read: no avatar or news component, no feed request. |
| UI-09-R42 | M | The tabs are a proper tab list (`role=tablist`, `aria-selected`), chosen with Enter/A/click, moved with Left/Right; changing the tab changes the shelf (R10) and puts the focus on the first tile. The tab set follows Q2. | CD-001 Q3; accessibility | Look: with keyboard and pad. Read: the roles. |
| UI-09-R43 | M | Search filters the shelf by title as the user types (same case-insensitive "contains" rule as the Library). The result list is the shelf; an empty result says "No games match" and Esc/B clears the search first. How a pad user enters text is open question Q5. | CD-001 Q3; `visibleGames` | Unit: the shelf function with a query. Look: type, clear. |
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
| UI-09-R52 | S | The on-screen hints for pad users (for example A = Play, B = Back) show while the pad is the last input, and use the app's own glyphs, not the console vendor's. | BA; licence | Look: hints appear after a pad press and are gone after a mouse move. Read: glyphs from `PsGlyph.svelte`/own assets only (see R67 about their origin). |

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
| UI-09-R61 | M | Text is at least the size the Designer sets for a 10-foot view and still readable at the smallest supported window size (the Home must not clip the title, the buttons or the panel at 1000 x 640 or smaller windows, with the content scaling or the panel stacking). | `docs/dev/UI.md`; the app window can be narrowed | Look: at 1280 x 800 and at the smallest window size the app allows. |
| UI-09-R62 | M | Everything is reachable and usable with the keyboard alone and with the pad alone (R47, R48), with no step that needs a mouse. | CD-001 Q2 = a | Look: the whole flow of section 1 with each device alone. |
| UI-09-R63 | S | System text scaling / zoom up to 200 % does not hide the Play button or the title. | accessibility | Look: zoom the app to 200 %. |

### 3.11 Licence, non-negotiables, documents

| ID | Pri | Requirement | Source | Criterion |
|---|---|---|---|---|
| UI-09-R64 | M | Nothing of the reference console vendor is used: no name, logo, icon, font, sound, artwork or wording of theirs; the text on Home uses the app's own words, fonts (Space Grotesk, Inter, as in `docs/dev/UI.md`) and icons. | CD-001 Q4 ("in any case") | Read: no vendor term in the diff (searched by the Tester) and no new asset without a recorded origin. |
| UI-09-R65 | M | vuretro adds no ROM, BIOS file, game artwork, or Apple's Game Porting Toolkit with this item; the test data for Home uses made-up game names and generated pictures. | AGENT.md non-negotiable | Read: the diff adds no such file; test pictures are generated by script or hand-made. |
| UI-09-R66 | M | Any new icon, glyph, sound or font added for Home has a recorded source and a licence that allows use in vuretro (`vendor/` rule). Preferred: icons drawn for the app or from already vendored sets. | AGENT.md | Read: the origin of each new asset is written in the handoff report. |
| UI-09-R67 | M | The pad hint glyphs (R52) do not copy the shapes and colours of a console vendor's button set beyond what `PsGlyph.svelte` already carries; any use of those is the user's call (see Q7). | CD-001 Q4 | Read: the Designer says in the spec which glyphs are used. |
| UI-09-R68 | M | In the same change: `docs/dev/UI.md` gets a Home section (modes, input, the hero rule and blur rule), `docs/guide/USAGE.md` describes how to open Home and what its buttons do, and the Shortcuts list (`controls.js`) gets the Home shortcut. | process: docs updated with the change | Read: diff of these files. |
| UI-09-R69 | M | The pure logic (shelf list R10, hero source R22, blur decision R29, info/progress text R36-R38, focus index R15/R17, clock text R44) lives in `ui/src/lib` with `node:test` tests listed in `package.json`. | repo convention | `npm test` runs and passes the new files. |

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

Asked of the domain expert: none obtained. The domain expert agent could not be started from this BA session (no way to start another agent here), so no DR-ids are recorded and this is a gap, not a finding. The rules the BA believes are relevant, for the domain expert and the Designer to confirm or correct:

- Candidate DR-A (TV use): a console-style home is typically used at 10 feet, so text and focus targets need to be much larger than the desktop Library. The numbers are the Designer's (the PM's starting defaults in the Designer's definition), not the BA's.
- Candidate DR-B (play from Home on macOS): a Windows game runs in Wine as a separate process and window, and the Dock shows "wine" (`app.playingNote`); a game started from Home behaves the same as from the Library. A pad must be connected before a Windows game starts (`warnIfNoPad`); Home must not hide that toast.
- Candidate DR-C (save states): save slots belong to libretro cores; Windows (Wine) games have no save slots, so the progress panel must show "No saves" for them and not offer "Continue from slot" (this is the BA's reading of the code and is not verified).
- Not involved: Wine versions, renderers (DXVK/DXMT/D3DMetal), per-game fixes. Home changes what is shown, not how a game runs.

## 6. Why the architecture does not change

- UI only: a new view value (`app.view = 'home'`) next to the existing ones, Svelte components, pure modules in `ui/src/lib`. No Rust crate, Tauri command, `api.js` function or stored data format is needed: play time, last played, favourites, save slots and covers are read through calls that exist (section 2).
- The shell layout in `App.svelte` today always shows `Sidebar` next to `main`; showing Home without the sidebar is a change inside the UI shell, not an architectural one.
- New preferences (blur setting; start screen if Q1 asks) are of the same kind as `vuretro.layout` and `vuretro.sidebar` in `localStorage`; whether the blur preference needs to be in the backup, or in the backend settings with the other game settings, is for the TA. If the TA decides it must be stored by the backend, that is a data-format change and needs an ADR.
- Caveat for the TA: if the save-state screenshot is too small (R22), making a larger hero image would need the runner or the core service to write a bigger image: that would leave "UI only" and need an ADR. Not assumed here.
- Hence no ADR is requested by the BA for this item (process step 2: the BA records why); the TA may overrule it for the two cases above.

## 7. Traceability to CD-001

| CD-001 decision | Requirements |
|---|---|
| Q1 = a: Home mode next to the Library; Library stays | R1-R8 |
| Q2 = a: keyboard, gamepad, mouse in v1, on `gamepadNav.js` | R16-R21, R46-R52, R62 |
| Q3 = b: shelf, hero, Play, "...", search, settings, clock, tabs, info block, progress panel; no avatar, no online news | R9-R15, R31-R44 (R41 for the exclusions) |
| Q4 = a now (existing covers, save-state screenshot, gradient); c later; b only after a terms check; no vendor assets | R22-R24, R30, R64-R67 |
| Q5 = a: blur once and cached; off on reduced motion or slow frames; override setting | R25-R29, R53-R58 |

## 8. Out of scope (v1)

- The avatar, accounts, friends, online status; online news or any feed; any network call by Home.
- ScreenScraper wide artwork or any new artwork source (needs its own terms check, CD-001 Q4 b).
- A per-game user image override (CD-001 Q4 c, later).
- RetroAchievements and trophies on the progress panel (M5).
- Making Home the start screen by default (open question Q1).
- Changing the Library, its sort/filter, the sidebar, Cores, Controls, Macros, Settings (beyond one new setting and one sidebar/menu entry).
- A way for a pad user to type text beyond what Q5 decides; an on-screen keyboard unless Q5 asks for it.
- Sounds and music on Home; launching a game by voice; controller rumble on Home.
- Themes, a user-rearranged shelf, multiple shelves (rows) by system or genre, folders, a store.
- A separate "Big Picture" window or launch flag (CD-001 Q1 option c).
- Native OS full screen (the existing window options are unchanged).
- Any change to how games run, to Wine, renderers or per-game fixes.

## 9. For the Technical Architect (numbers and decisions left to you)

- Frame and latency budgets (R54-R58) and the machine they are measured on; the "slow frame" rule of R28 (how many frames over what time).
- Where the blur setting lives; how the blur is made once (offscreen canvas, pre-scaled image) and the cache bound.
- Whether the save-state screenshot is sharp enough for a hero (R22), and the size of covers.
- Sharing the game menu definition between Library and Home (R34) without copying it.
- Whether Windows (Wine) games report play time and have save slots (section 2, DR-C).

## 10. Open questions for the user (the PM raises them; the BA decides none)

See the table in the BA report: Q1 start screen; Q2 shelf order and tabs; Q3 shelf size for large libraries; Q4 hero order (screenshot before cover, or cover before screenshot); Q5 text entry for search with a pad; Q6 where "last played" appears (once or twice); Q7 which pad glyphs.

Also open for the Designer (not the user): clock/search placement details, the wording of labels, the look of the placeholder, the "Home blur" setting's place in Settings, the single/double click rule of R49.

## 11. Assumptions and gaps

- No image of the reference screen is in the repository; everything comes from the user's words in the task text and CD-001 section 1. The layout may differ from what the user has in mind in details (for example whether the info block is left or centre).
- R28 "stays off for the session once switched off for slow frames" is the BA's choice to avoid a flapping image; the user may change it.
- WCAG 2.1 AA (R60) is the BA's choice of level; the repository has no stated accessibility standard.
- The domain expert was not consulted (section 5).
- Not verified: nothing was run. Read from source and docs only: whether covers hold screenshots or box art by default, the thumbnail size, play-time accounting for Wine games, the exact keyboard shortcuts already taken.
- The git worktree `.claude/worktrees/ui-09` was not created by the BA (no shell in this session); the file is at the scratchpad path given in the report.
