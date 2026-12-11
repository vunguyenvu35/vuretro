---
id: TD-UI-09
status: draft
date: 2026-12-08
author-role: ta
sources: docs/01-business-analysis/spec/ui-09-home.md (rev 4, 79 requirements, sections 2, 9, 14), docs/06-governance/decisions/CD-001.md, ui/src (App.svelte, lib/gamepadNav.js, lib/store.svelte.js, lib/library.js, lib/lazyCovers.js, lib/ui.svelte.js, components/Library.svelte, SaveSlots.svelte, ContextMenu.svelte), src-tauri/src/commands (library.rs, covers.rs, launch.rs), crates/core (model.rs, service.rs), crates/library/src/adapters/store.rs, crates/play (cover.rs, session.rs), docs/02-architecture/ARCHITECTURE.md
links: UI-09 (docs/04-wbs/backlog.md), docs/01-business-analysis/spec/ui-09-home.md, docs/02-architecture/adr/ADR-001-date-added-field.md, docs/02-architecture/adr/ADR-002-native-games-on-home.md
---
Role: ta

# UI-09 Home: technical design

Status: draft. The Designer's `screen-spec.md` is written in parallel and is not read here; section 13 lists the technical constraints the Designer must respect. Nothing was run: every statement is from reading the code (file:line given) unless marked "not verified".

## 0. Summary

- Home is a UI-only feature: a new `app.view = 'home'`, Svelte components, and pure modules in `ui/src/lib` tested with `node:test`. No Rust crate, Tauri command or stored format has to change for the v1 core. Two optional pieces do change the contract and have an ADR each, Proposed: a date-added field (ADR-001, only for the "New" marker and "Recently added" tab, R79) and native games on the shelf (ADR-002, R72).
- The type the spec calls `GameInfo` is `GameView` in the code (`crates/core/src/model.rs:447`). Same thing, different name; the BA may fix the wording.
- The hero blur is **not a CSS `filter`**. Each hero picture is decoded once, drawn into a 160x90 canvas, checked for plausibility, blurred by a small pure-JS box blur, and kept in an LRU cache as raw pixels. The screen shows that tiny picture stretched by the compositor (two stacked canvases, cross-faded by opacity). Per-frame GPU cost is one textured quad and an opacity change; the cost is paid once per picture, in a few milliseconds.
- Plausibility (R22, DR-11) is a UI function on the same 160x90 pixels, a port of the ideas in `crates/play/src/cover.rs` with its own fixtures. No backend flag, no ADR.
- The "Home background blur" setting (Auto/On/Off) goes in `localStorage` (`vuretro.homeBlur`), like `vuretro.checkUpdates` and `vuretro.layout`. No backend change, no ADR. It is a per-machine rendering preference and must not travel in a backup to a different GPU.
- Focus is owned by Home through an index-based model (zones: top bar, shelf, actions), not by geometry. `gamepadNav.js` gets additions only: an optional hook `onCommand`, the shoulder buttons LB/RB read in a separate loop, and one filter clause so that `inert` subtrees are skipped. `pickNext` and `readPad` are untouched.
- Native games (the Road Rash port) are **not** `GameView` rows. They are a separate list (`Settings.native_games`) and the UI cannot read their play time today. Home v1 as specified will not show them (R72 allows that); ADR-002 offers the way to show them.

## 1. Components and where they live

### 1.1 Shell change (`ui/src/App.svelte`)

Today `.shell` is a two-column grid `[sidebar | main]` (App.svelte:63-79). For Home:

- `{#if app.view !== 'home'}<Sidebar />{/if}` and `grid-template-columns: 1fr` on Home. The sidebar is **unmounted**, not hidden: its window listeners (Cmd+B at `Sidebar.svelte:190`, blur/pointerdown at :403) and its rail tooltips must not run behind Home. What is lost on unmount is cosmetic local state (find-a-system field, open add-games menu); `app.sidebarFolded`, `app.sidebarW`, `app.folded` live in the store and survive.
- `main` gets `<Home />` as one more branch of the `{#if app.view ...}` chain. The toasts, `PlayingBanner`, `DownloadBanner`, `ContextMenu`, `ConfirmDialog` stay outside `main` and keep working on Home (R6).
- `app.view` is never persisted (it is not today), so R7/R8 hold by construction. The dev hash (`store.svelte.js:87-89`, `["cores", ... ].includes(hash[0])`) gets `'home'` so `ui-shots` can open Home; the packaged app has no hash.

### 1.2 New files

Pure modules (`ui/src/lib`, no Svelte, each with a `*.test.js` listed in `package.json` `scripts.test`, R69):

| File | Exports (all pure) | Requirements |
|---|---|---|
| `homeShelf.js` | `HOME_TABS`, `homeShelf(overview, tab, query, now)`, `shelfMove(index, count, key)`, `keepFocus(oldList, newList, path, oldIndex)`, `restoreFocus(memory, lists)`, `markerFor(game, isFirst, now)` | R10, R11, R15, R17, R43, R78, R79 |
| `homeFocus.js` | `homeMove(state, cmd)` over zones `topbar / shelf / actions`, remembering the last tile | R18, R19, R21, R48 |
| `homeInfo.js` | `homeInfo(game, slots, loaded)` (all texts of R36-R38), `playAction(game, slots, loaded)` -> `{label, slot, disabled, reason}` (R32, R76), `clockText(date, locale)`, `msToNextMinute(now)` | R32, R36-R38, R44, R76 |
| `homeHero.js` | `heroSource(game, {cover, slots, thumb, plausible})`, `plausible(rgba, w, h)`, `boxBlur(rgba, w, h, radius)`, `gradientFor(rgba, w, h)`, `systemGradient(color)`, `imageKind(w, h)`, `fingerprint(dataUrl)`, `LruCache`, `contrastRatio`, `HERO_OVERLAY` | R22, R24, R25, R27, R30, R58, R70, R73 |
| `motion.js` | `parseBlurSetting`, `blurOn(setting, reducedMotion, slowLevel)`, `fadeOn(reducedMotion, slowLevel)`, `class SlowFrames` (fed with timestamps) | R28, R29, R53, R55 |
| `gameMenu.js` | `gameMenuItems(game, actions, {home})`: one definition of the "..." menu entries, shared by Library and Home | R34 |
| `homeNav.js` | `backTarget(view, origin)` (Esc/B and Settings return), `settingsOrigin` rule | R4, R5 |

Components (`ui/src/components`): `Home.svelte` (root: keyboard, focus, overlay state), `home/TopBar.svelte`, `home/Shelf.svelte` (virtualised), `home/Hero.svelte` (two canvases, cross-fade), `home/InfoBlock.svelte`, `home/Actions.svelte` (Play/Resume/Starting, "..."), plus reuse of `Welcome.svelte` for the empty state (R35). Reactive state, not pure: `lib/homeState.svelte.js` (session focus memory R78, current tab, Home's own filter text, `starting` flag R75) and `lib/motion.svelte.js` (reduced-motion media query, slow-frame level, the blur setting).

Existing files that change (additions unless noted): `store.svelte.js` (`openHome`, `leaveHome`, `settingsOrigin`, `handleMenu('view-home')`, `handleMenu('find')` aware of Home), `ui.svelte.js` (`openMenuAt(rect, items, title)`, see 6.3), `Library.svelte` (menu definition moved into `gameMenu.js`; **behaviour unchanged**), `Sidebar.svelte` (Home entry, also in the rail), `controls.js` (`APP_SHORTCUTS` row), `src-tauri/src/menu.rs` (View > Home item), `mock.js` (a 1000-game variant, made-up names), `package.json` (test list), `docs/03-design/UI.md`, `docs/09-user-guide/USAGE.md` (R68).

### 1.3 Data flow

```
overview (refresh) ──► homeShelf(tab, query) ──► shelf list ──► Shelf (window of ~40 tiles)
                                                     │ focus index (synchronous, 1 frame)
                                                     ▼
                                             InfoBlock (title, system, last played)   <- from the list row, no IPC
                                                     │ "rest" 150 ms
                    ┌────────────────────────────────┼───────────────────────────────┐
                    ▼                                ▼                               ▼
          api.saveSlots(path)            covers[path] (store,            Hero pipeline: decode -> 160x90 ->
          (one stat x10, latest token     filled by pinCovers)           plausible? -> gradient/blur -> LRU
          wins)                                                          -> cross-fade
                    │                                                              ▲
                    ├─► playAction() -> "Resume" + slot / "Play Game"              │ api.slotThumbnail only when the
                    └─► homeInfo() -> save-slot count, "No save states"            │ cover is missing or implausible
```

Rules: (1) everything the first frame needs is on the list row already (title, system, last played, play time, blocked, favourite), so a key press changes tile and title in one frame with no IPC (R54); (2) anything that needs IPC waits for the 150 ms rest and carries a token so a stale answer is dropped (R26, R39); (3) values change only on `refresh()` (R71): there is no local timer or counter of play time.

## 2. Interfaces

### 2.1 Reused as they are (no change)

| Need | Existing | Evidence |
|---|---|---|
| Games, last played, play time, favourite, blocked | `api.overview()` -> `Overview.games: GameView[]` | `model.rs:447-474`, `library.rs:7` |
| Start / resume | `play(game, slot)` -> `api.launchGame(path, slot)` -> `launch_game(path, slot: Option<u8>)` -> `App::launch_game(path, slot)` | `store.svelte.js:405`, `launch.rs:35-75`, `service.rs:1457` |
| Save slots | `api.saveSlots(path)` -> `{slot, saved_at, has_thumb}` | `library.rs:75-79`, `service.rs:790`, `store.rs:185-200` |
| Slot picture | `api.slotThumbnail(path, slot)` -> data URL | `library.rs:81-90` |
| Covers | shared store `covers[path]`, `loadCovers`, `pinCovers`, `scheduleCovers` | `store.svelte.js:123-198` |
| Favourite, rename, reveal, patch, remove, Wine tools, cover | `toggleFavorite`, `renameGame`, `api.reveal`, `applyPatch`, `removeRom` + `removeCopy`, `pcTool`/`openPcFolder`/`openPcSettings`, `chooseCover`/`resetCover` | `store.svelte.js:322-374, 589-605`; `Library.svelte:130-134, 202-227` |
| Game ended | `game-exited` event -> `refresh()` | `App.svelte:30`, `launch.rs:~28` |
| Welcome / first-run help | `Welcome.svelte` | R35 |

### 2.2 New, UI side only

`openHome()`, `leaveHome()`, `settingsOrigin` (store); `openMenuAt(rect, items, title)` (see 6.3); `gameMenuItems` (shared); the hook parameter of `startGamepadNav` (section 5).

### 2.3 New or changed on the backend: none for the core of v1

Optional, recorded, not required:

- `get_covers` is a plain (non-async) Tauri command (`covers.rs:7`), so it runs on the main thread: it reads and base64-encodes every file asked for. `get_overview` already wraps its work in `blocking(...)` (`library.rs:7-10`). Recommendation to the Engineer: wrap `get_covers` the same way (same signature and result, so no contract change, no ADR) **if** the measurement in section 8 shows a main-thread stall above 8 ms for a batch of 8 covers. Same for `get_save_slots` and `get_slot_thumbnail` (`library.rs:77, 83`); they are cheap (ten `stat` calls; one PNG read) so this is lower priority.
- ADR-001 (date added) and ADR-002 (native games) if the user wants those parts.

## 3. Answers to the open technical points

### (1) Date added for "New" and "Recently added" (R79)

**The code does not store it.** `GameMeta` is `{last_played, play_secs, favorite, name, tags, core, custom_name}` (`model.rs:80-98`); `GameView` has no such field (`model.rs:447-474`); `GameEntry` is `{system, title, path, size}` (`model.rs:100-106`); imports (`service.rs:1278-1331`) copy the file and write nothing to the meta. `library.json` is a flat `HashMap<String, GameMeta>` (`store.rs:45-50`) with no version number, so an additive `#[serde(default)]` field is backward and forward compatible (no `deny_unknown_fields` on `GameMeta`).

| Option | What | Cost | Risk |
|---|---|---|---|
| A | Do not build "New" and "Recently added" (R79 allows it explicitly) | 0 | The user accepted P5 with both; they would be dropped |
| B | `added_at` (unix secs) in `GameMeta`, written when a game is imported, exposed on `GameView` | about 1 day: core field + service write at the import paths (ROM import, patch copy, PC install/wizard) + `game_views` + fakes-based tests in `crates/core/tests/service.rs` + `mock.js` | Games imported before the change have no date (never "New": correct, unknown); games read in place from a linked folder have no import event, so they are never "New" |
| C | Use the file's modified time from the scan | small, but `GameEntry`/`GameView` still change | Wrong: a copied file may keep its original, old date (not verified per OS); not a "date added" |

Needs an ADR: yes for B (a stored data format and an API field): **ADR-001**. Recommendation: B, done as its own small item, and Home **feature-detects** the field (`added_at` present on any game): with no field the tab and the marker are not built, which is exactly the fallback the spec states. So Home v1 can ship before the field exists and nothing is reworked when it arrives.

### (2) The plausibility check of `cover.rs`: UI or backend flag?

`cover.rs` works on `&[u32]` frame buffers inside the runner (`richness`, `cover.rs:16-48`: at least 16 distinct colours in a sample, top-2 colours under 88 %, neighbour-difference noise under 92 %), and it only ever gates the *generated* previews (`Best::offer`, `cover.rs:~72-97`). Box art, custom covers and slot thumbnails are never checked (`session.rs:392-399` writes the slot PNG from `frames.current()` unfiltered: DR-7).

Decision: **reuse the idea in the UI, no backend flag, no ADR.**

- A backend flag would change the shape of `get_slot_thumbnail` / `get_covers` (or add a command): an API change. It would also have to run on every image on every call, in Rust, for a decision only Home needs.
- In the UI the check costs almost nothing because Home already needs the pixels: the image is decoded and drawn once into the 160x90 hero canvas, and `plausible(rgba, w, h)` reads that buffer (about 14 400 pixels, well under 1 ms).
- `plausible` is a pure function (typed array in, `{ok, reason}` out), unit-tested with synthetic fixtures: black, a single fade (gradient), two-colour stripes with a patch of noise (the exact case `cover.rs` documents), noise, and a normal scene. Quantise each channel to 4 bits before counting colours, because the canvas has already smoothed the image (a raw count of distinct colours would not be comparable). Start from `cover.rs` thresholds (16 colours, 0.88, 0.92), add a luminance floor (mean below about 8/255 = black) and a luminance spread floor (a near-uniform fill, which also catches a fade to one colour). **The thresholds are not calibrated**: the Engineer and Domain Expert must run them on a set of real slot thumbnails and covers and record the result in the handoff (what I could not verify).
- Drift risk (two copies of an idea) is accepted and written in a comment in both files (`cover.rs` and `homeHero.js` point to each other); there are no shared fixtures because the languages differ.
- Scope of the check: it gates **only the hero** (R22). A tile always shows the game's own cover even if the hero rejects it. A deliberately flat custom cover is therefore not used as the hero and the next source is tried; this is what R22 says, but the BA should confirm it is the intent for covers the user chose themselves (see section 13, note for the BA).

### (3) The cached blur

**Where it is made: a pre-blurred tiny image, not a live filter.** Options:

| Option | Per-frame cost | Weak-GPU / software-compositor risk | Verdict |
|---|---|---|---|
| CSS `filter: blur()` on a full-bleed element | GPU blur pass over the full window area whenever that layer is re-rastered (cross-fade, resize) | High: on WebKitGTK without GPU compositing and on integrated GPUs a full-window blur is CPU/GPU heavy; this is exactly what R28 fears | Rejected |
| `backdrop-filter` | Same, plus a second layer | Same; the existing uses are small menus and toasts only (`ContextMenu.svelte:121`, `Toasts.svelte:39`) | Rejected for the hero |
| Canvas `ctx.filter = 'blur()'` on a small canvas | Once per image | `CanvasRenderingContext2D.filter` is not available in WebKit/Safari (not verified for the macOS versions we support) | Rejected |
| **Small canvas + pure-JS box blur, stretched by the compositor** | **Once per image, about 5-10 ms off the input path; afterwards one textured quad** | None: plain 2D canvas works in WKWebView, WebView2, WebKitGTK | **Chosen** |
| Backend-resized and blurred image (Rust) | Once per image, plus IPC | Needs the `image` crate (a dependency: ADR) and a new command | Not needed |

Pipeline for one hero picture (`homeHero.js` + `Hero.svelte`):

1. Source chosen by `heroSource` (one ordered list, R30: today `[cover, newest plausible slot thumbnail, gradient]`; a later per-game override is one more element at the front).
2. `Image.decode()` of the data URL (async, off the main thread in WebKit and Chromium). For an image wider than 1024 px the draw below uses the browser's own downscale, so the 160x90 canvas is the only large-to-small step. No `fetch('data:...')` (a Tester grep for `fetch(` must stay clean, R23).
3. `drawImage` into a detached 160x90 canvas with `willReadFrequently: true` (CPU canvas, cheap read-back), "cover" fit.
4. `getImageData` (57.6 KB) -> `plausible()` -> if not ok, drop to the next source.
5. `gradientFor()` (two colours from the top and bottom halves: deterministic, R24) and `boxBlur()` (3 passes, radius a fraction of the width, so the look is resolution independent; about 0.26 M simple operations, about 1 ms) on a copy.
6. Store the blurred `Uint8ClampedArray` plus the two gradient colours, the natural size and `imageKind` in the cache; `putImageData` into the hidden of the two stacked 160x90 canvases and cross-fade by `opacity`. Both canvases are CSS-scaled to the window (`width/height: 100%`), the browser's bilinear upscale is the second half of the blur.
7. A dim overlay and a bottom scrim (constants in `HERO_OVERLAY`) sit above. Constants are checked by a unit test with `contrastRatio` against a pure-white picture (R25): white text on the dimmed white must reach 4.5:1, so the overlay opacity over the text area is at least about 0.55 (sRGB, black overlay); the Designer chooses the exact values, the test enforces the floor.

**Blur off (R28, R29 Off) or reduced motion:** no step 3-6 for the blur; the hero is the CSS gradient (system colour or the image's two colours when the picture was already analysed) with the source **contained** (not enlarged sharp, R73) and dimmed. Low-resolution images (`imageKind` = screenshot, DR-10, DR-12) use `image-rendering: pixelated` only when they are upscaled by 1.5 or more; box art is smooth. `imageKind(w, h)` is a heuristic (see risks): the cover cache is a bare data URL (`store.svelte.js:123`) and does not say whether it is box art or a screenshot. Wrongly choosing smooth for a screenshot is cosmetic; no backend "kind" is added.

**Cache key.** `${fingerprint(dataUrl)}|${variant}` for covers (a cheap hash: length plus a sampled FNV over every ~997th character, so the same picture under two paths is one entry and a changed cover is a new entry), and `${path}|slot${n}|${saved_at}` for slot pictures. `variant` carries the blur parameters version, so changing the constants invalidates everything.

**Where kept, and eviction.** In memory in the webview, one module-level `LruCache` in `homeHero.js` (`Map` insertion order). Session only, not persisted, never in a backup (R27: "for the session"; a disk cache would add a stored format for a 5 ms computation). Bound: 96 entries **and** 8 MB of pixel data, whichever first; the oldest unused goes first. Entry size is 57.6 KB pixels plus a few hundred bytes, so the 96-entry cap binds first (about 5.4 MB) and the 8 MB bound is a safety net for larger entries; a unit test asserts the bound and the order. The cache never holds the original data URLs (those stay in `covers`, see 7).

**Memory budget (R58).** Blur cache <= 8 MB. Tile images: only about 40 tiles exist in the DOM. Heap growth after going through 200 games on Home: budget <= 12 MB (cache 8 MB, small churn); measured with the heap size read through CDP in `ui-shots` after a forced GC.

**The existing `covers` store is unbounded** (`covers` is filled and never emptied except on regenerate, `store.svelte.js:123-130, 626-630`). One thousand data URLs of 100-140 KB is on the order of 100 MB of strings in the page, in the Library today as well. Home must not make it worse: Home pins only a window around the focus (about 15 tiles each side, R14) and, as a should, drops covers farther than about 100 tiles from the focus with `delete covers[path]` (the Library re-requests what it needs; `requestCovers` only asks for paths not in the store, `store.svelte.js:195-196`). The general unbounded growth is out of scope for this item: **backlog entry for the PM** (section 12).

**Slow-frame detection and the app-level reduced-motion check (R28, R53, R55).**

- `motion.svelte.js` owns `reducedMotion` (a single `matchMedia('(prefers-reduced-motion: reduce)')` with a `change` listener; today only `Sidebar.svelte:176` reads it, once, with no listener) and the session `slowLevel` (0, 1, 2).
- `SlowFrames` (pure, `motion.js`) is fed requestAnimationFrame timestamps and returns the level. Rule: a frame whose delta is over **40 ms** (under 25 fps) is slow; **6 slow frames within 1.5 s** raises the level by one; the level only goes up, for the rest of the session (no flapping, R28). Ignored: the first 800 ms after Home opens (first paint, decode), any delta over 400 ms (hidden or blocked page), and any time the window has no focus. Level 1 = blur off; level 2 = cross-fade off too (the order R55 gives: blur first, then the cross-fade). Level 2 needs a second run of 6 slow frames at least 1 s after level 1.
- The sampler runs a rAF loop **only during a motion window**: from an input that changes focus or tab until 600 ms after the last such input and the end of the fade. Idle Home has no rAF and no timer except the clock's (R56). Because the loop is not running at idle, a stuttering page that nobody touches costs nothing.
- `blurOn(setting, reducedMotion, slowLevel)`: `on` -> true; `off` -> false; `auto` -> `!reducedMotion && slowLevel < 1`. `fadeOn(reducedMotion, slowLevel)` -> `!reducedMotion && slowLevel < 2`. Reduced motion forces the enlarge animation, the shelf slide and the fade off whatever the setting (R53); On overrides only the blur (R29).

**The setting.** `localStorage['vuretro.homeBlur']` = `auto | on | off`, parsed by `parseBlurSetting` (anything else gives `auto`, like `parseTab`, `settingsTabs.js:55`). Read at start into `motion.svelte.js`, written on change; takes effect at once because `blurOn` is derived. If `localStorage` throws (a private window) it keeps the value for the session, as `update.svelte.js:16-22` does. Why not the backend: (a) the preference depends on this machine's GPU, so it should not be restored from a backup on another machine (`settings.json` is in every backup: `backup.rs:14, 45`); (b) the existing app-level UI preferences are all `localStorage` (`vuretro.layout`, `.sidebar`, `.settingsTab`, `.checkUpdates`); (c) a backend home needs a field in `Settings`, a command, an `Overview` field and an `api.js` entry: a format and API change for no gain. **No ADR.** Where it appears (Designer D5): a seventh Settings tab `Home`, of kind `app` like Data, Shortcuts and Help (`settingsTabs.js:28-32`): `{id:'home', label:'Home', kind:'app', saved:false, fields:[]}`, so no scope bar, no reset, no "Saved" pill. The control reads and writes `vuretro.homeBlur` through `motion.svelte.js`, not the game settings. `settingsTabs.test.js` asserts the tab list, so its expected list changes with this tab (the Engineer updates that test in the same change); `parseTab` still maps unknown stored ids to the default.

### (4) Hero image size

- Slot thumbnail: `session.rs:392-399` writes `frames.current()` at the core's own frame size (for example 256x224, 320x240, 640x480; hardware cores read back the framebuffer, `ARCHITECTURE.md`). Not resized anywhere (`write_png` is a plain encode, `files.rs`: not read in full, so not verified).
- Generated preview ("cover" for libretro games): the best frame of a 1500-frame headless run, written at the frame size by `--cover` (`launcher.rs:223-242`), no scaling code on the path I read. The spec's "160-640 px wide" is consistent but I did not measure real files.
- Box art from the opt-in source: the server's own size (typically a few hundred px to about 1000; not verified). Custom cover: any size up to 8 MB (`model.rs:190`, `store.rs` `import_art`), so a very large image is possible.
- Adequate as a blurred background? **Yes, all of them.** The hero canvas is 160x90, so every source above 160 px on its short side is downscaled, not enlarged; the stretching to the window is done on already-blurred data. No resize pipeline in Rust and no new dependency. The only size problem is the opposite one: a huge custom cover decoded for its tile (a 4000x4000 image is about 64 MB decoded). Rule: tile and hero both go through the browser's downscale in `drawImage`; for a tile wider than 1024 px source, Home draws it once into a 480 px canvas and caches that instead of keeping the decode (a should; the Library has the same latent issue).
- Sharp use is excluded by design (R73): even blur-off shows the image contained and dimmed.

### (5) Shoulder buttons and focus memory in `gamepadNav.js`

What it does today (`gamepadNav.js`): `BTN = {a:0, b:1, up:12, down:13, left:14, right:15}` (line 35), `readPad` returns those six commands, `startGamepadNav(paused)` polls `navigator.getGamepads()` once per rAF, takes the first non-null pad (`:95`), A calls `document.activeElement.click()` (`:86`), B dispatches a synthetic Escape `keydown` on `document` (`:87`), every other command goes to `move(dir)` (`:70-84`), a geometric `pickNext` over `focusables()` (`:11-33, 56-62`). Repeat: first at 380 ms, then every 110 ms, not for A and B (`:37-38, 104`).

**Latent trap.** If LB/RB were simply added to `BTN` and `readPad`, `press(cmd)` would call `move('lb')`, and `pickNext` treats any unknown direction as `'right'` (the final branch of the `along/across` ternary, `:23`), so a shoulder press would move the focus right on every screen. So the new commands must not travel through `move`.

Design (additions only; `pickNext` and `readPad` and the existing lines of `press` are untouched, so `gamepadNav.test.js` stays unchanged and green, R46):

1. New export `readShoulders(pad)` -> `{lb: buttons[4], rb: buttons[5]}` (standard mapping), pure, with its own test.
2. `startGamepadNav(paused, hooks = {})`: the second parameter is optional, so the one existing call (`App.svelte:51`) is unchanged. `hooks.onCommand(cmd)` returns `true` when it consumed the command.
3. A separate small loop inside `tick` for `lb`/`rb` (own `was`/`held`), edge-triggered with **no repeat** (a jump of 10 repeated at 110 ms would cross 90 tiles a second): calls `hooks.onCommand` only; nobody else reacts to them.
4. One added line at the top of `press`: `if (hooks.onCommand?.(cmd)) { held[cmd] = now; return; }`. This is the only line added inside an existing function, and it is how Home takes Left/Right/Up/Down in its own zones (reason below). It changes nothing for screens that pass no hook.
5. One added clause in `focusables()`: skip elements inside `[inert]` (`!el.closest('[inert]')`). No screen uses `inert` today (grep of `ui/src` finds none), so no existing screen changes. Needed so that while a menu or dialog is open, the shelf behind it is not a candidate: with `pickNext` alone, a Down press inside the "..." menu could pick a tile behind the scrim (R51).

Why Home takes its own directions instead of using `pickNext` (this deviates from the Unit criterion of R18, see section 13): (a) the track slides and the focused tile scales, so `getBoundingClientRect` is mid-transition at a 110 ms repeat and geometry picks the wrong neighbour; (b) "Up from Play goes back to the last tile" (R18) is memory, not geometry; (c) "Down from a far-right tile goes to Play" fails by geometry when "..." is nearer. `homeMove(state, cmd)` is pure and unit-tested with all four directions in all three zones and both ends. `pickNext` keeps serving everything else (Settings, menus, dialogs, Welcome); the static top bar and the Play/"..." pair are also covered by a regression test of `pickNext` on Home-like rectangles.

**Conflicts with existing shortcuts.** Pad: LB/RB (4, 5) are used nowhere in the UI nav; in a game the pad belongs to the runner, which reads it itself (and the webview is not focused then, so the Gamepad API reports nothing: not verified per platform). The Controls and Macros screens pause navigation with `app.capturing` (`App.svelte` call `startGamepadNav(() => app.capturing)`), so a press being recorded is not read twice. Keyboard: PageUp/PageDown and Home/End are free in the app; `APP_SHORTCUTS` (`controls.js:107-123`) uses Cmd/Ctrl + F, K, O, Shift+O, B, R, 1-5, comma, and plain arrows, Enter, F, Esc inside the Library only (its handler is mounted only with the Library, `Library.svelte:289`). Home's handler is mounted only with Home. Home shortcut, decided (Designer D8 = A): `CmdOrCtrl+Shift+H` as a native View menu item, not a webview key handler, like the other view shortcuts. Conflict check by reading: `menu.rs` uses no H accelerator; the macOS app menu has Hide = Cmd+H and Hide Others = Cmd+Opt+H (`menu.rs:25-26`), neither is Cmd+Shift+H; no `ui/src` key handler uses H with a modifier. Not verified at run time: Windows (WebView2 browser accelerators; Edge has no Ctrl+Shift+H that I know of, and the shortcut is a Tauri menu accelerator) and Linux (WebKitGTK has none that I know of); the Tester presses it on each machine. Add a row to `APP_SHORTCUTS` (`controls.js`).

**Keys that Home must treat specially.** `handleMenu('find')` (`store.svelte.js:581`, Cmd+F) today switches to the Library and focuses its search: on Home it must focus Home's own filter field instead (R43). Home keeps its own `home.query`, not `app.query`, so leaving Home never leaves a hidden filter in the Library. R43's pad rule (A on the search icon) calls `app.view = 'library'` and focuses `input[aria-label="Search games"]`, the same trick `handleMenu('find')` uses.

**Repeat rate (R48).** Existing constants stay (380 ms, 110 ms). One repeat = one tile; the shelf track transition must be shorter than 110 ms (or retargeting: a CSS transition restarts from the current value, so it does not queue). After release nothing is queued: `was` is cleared on release (`:99-100`) and `onCommand` runs synchronously, so the focus stops within one repeat interval (R48).

**Escape and B (R4, R19, R51).** B is a synthetic Escape; the ContextMenu closes itself and calls `preventDefault` on that key (`ContextMenu.svelte:54-55`). Home reads overlay state (`ctx.open`, `dlg.open`, `app.pcWizard`, `app.dialog`, search focus) in a **capture-phase** `keydown` so it sees the state before any other listener mutates it; otherwise one Escape could close the menu and also leave Home. With an overlay open Home does nothing for arrows and Enter (`paused`, R51) and its root is `inert`.

**Focus memory (R78).** Session-only, in `homeState.svelte.js`: `{tab, path}` per tab and the last tab. Restored by `restoreFocus(memory, list)` (by path; if gone, the neighbour by old index). Because Svelte keyed lists move DOM nodes on reorder (and a moved node loses focus), Home sets the focus **by index after every list change** with `tick().then(() => tile.focus())` instead of trusting the browser (R21, R75).

### (6) Native games (R72)

**Not `GameView` rows.** Evidence:

- `Overview.games` comes from `game_views(scanned, ...)` over `scan_all`, which scans the app's ROM folder and the linked folder (`service.rs:597-607`, `model.rs:495-533`). Native games are `Settings.native_games: Vec<NativeGame>` (`model.rs:44-49`), added by `add_native_game` (`service.rs:1791-1801`), served by `list_native_games` (`launch.rs:156-158`), and shown only in the "Programs" view (`NativeGames.svelte`, `Sidebar.svelte:241-245`; `app.native`, `store.svelte.js:~77`). Their pictures are separate (`native_covers` keyed by id, `launch.rs:236-248`; `app.nativeCovers`).
- The data does exist but is never returned: `launch_native` tracks under the key `native:<id>` (`service.rs:1971`), `begin` writes `last_played = now()` for it (`service.rs:2093-2100`), `finish` adds `play_secs` (`service.rs:2166-2172`), measured as wall-clock because a native program reports nothing (`running.played_secs.unwrap_or_else(|| elapsed)`, `service.rs:2169-2171`). Nothing puts `meta["native:<id>"]` into `GameView` or into `list_native_games` (which returns the bare `NativeGame`), so the UI cannot read it. DR-2 holds for them (wall-clock, approximate); DR-5 holds (no slots).
- Also note: `playNative` (`store.svelte.js:532`) does not set `app.playing`, so the "now playing" banner and the second-press guard of R6/R75 do not cover native games in the Library either.

Consequence for v1 as specified: **the Road Rash port will not be on Home** (R72's allowed branch). That may surprise the user, because it is the project's own flagship native game and the goal is "what you played last". **ADR-002** gives the options (exclude, UI-only merge without times, additive fields on `list_native_games`). Recommendation: the additive-fields option. Home code treats native entries as one more source in `homeShelf` (a row with `kind: 'native'`, `path: 'native:<id>'`, `system: 'native'`), so the shelf function and its tests do not depend on which option is chosen.

### (7) Resume from the newest slot (R32, R76)

API chain: `api.saveSlots(path)` (`api.js` `saveSlots`) -> `get_save_slots` (`library.rs:75-79`) -> `App::save_slots` (`service.rs:790`) -> `Store::list_slots` (`store.rs:185-200`), which `stat`s `state_file(rom, slot)` for `1..=SAVE_SLOTS` and returns `{slot, saved_at, has_thumb}`. Start: `play(game, slot)` -> `launch_game(path, slot)` -> the runner's `load_slot` (`service.rs:1457-1500`). **Notes the BA and Engineer need:**

- `saved_at` is the **modified time of the state file** (`store.rs:187-194`), not a value stored in a record. It is right for states the runner saved. After a backup restore or a file copy that does not preserve times, "newest" can be wrong. Accepted; cosmetic.
- `SAVE_SLOTS` is **10** (`model.rs:178`); `ARCHITECTURE.md` says `.state1 ... .state4`, which is stale. I correct the SAD line (see section 12).
- `playAction(game, slots, loaded)`: label "Resume" and `slot = argmax(saved_at)` only if `loaded && slots.length && !blocked`; ties on `saved_at` (same second) go to the **lowest slot number** (deterministic; BA may overrule); until loaded or on error: "Play Game", `slot = null` (R76). Pure and unit-tested including the reverse-order case of R76.
- The list is requested per focused game after the rest (R39), never per row. The call is cheap but runs on the main thread (a plain command); it is requested at most once per rest.

### (8) Performance budget for 1000+ games

Reference environment, since the spec asks for a "weakest supported machine" and the repository names none: (a) the headless Chrome of `ui-shots` with CDP CPU throttling 4x (`Emulation.setCPUThrottlingRate`) as the repeatable proxy; (b) the dev Mac in the real app; (c) one real older integrated-GPU laptop (Mac Intel or Windows) **if the user has one**: not verified, PM to ask. Numbers below are my proposals and must be confirmed by the first measurement; if a number is missed, I review the design, not the number.

| Req | Budget | How it is met | How measured |
|---|---|---|---|
| R54 key/pad press -> new tile enlarged and title shown | p95 <= 32 ms on the dev Mac; <= 50 ms at 4x throttle; 1000 games | synchronous index change; no IPC; transform/opacity-only animation; hero waits for rest | Event Timing API (`PerformanceObserver` type `event`, `durationThreshold` 16) in headless Chrome with a fake pad and synthetic keys; Safari Web Inspector timeline by hand on the real app |
| R57 open Home -> first usable frame | <= 150 ms dev Mac; <= 400 ms at 4x; 1000 games | derive shelf (sort of 1000 rows: about 1-3 ms), render about 40 tiles, no cover or hero wait, no IPC | `performance.mark` at the open command and at the first `requestAnimationFrame` after the tile has focus |
| R14 DOM size | <= 60 tiles in the DOM whatever the library size; Home DOM < 800 nodes | windowed shelf (below) | node count read through CDP |
| R55 after fallback | p95 frame <= 33 ms (>= 30 fps) at 4x while holding Right across 30 games | slow-frame ladder | rAF deltas collected in the page |
| R56 idle | 0 rAF callbacks and 0 timers except one clock timer per minute; CPU near 0 | motion-window sampler only | instrument `requestAnimationFrame`/`setTimeout`/`setInterval` before page load (`Page.addScriptToEvaluateOnNewDocument`), count over 5 s idle |
| R27 repeat visit | 0 blur computations when returning to a seen game | LRU hit | counter `homeStats.blurs` exposed only under the dev hash `#home,stats` |
| R58 memory | cache <= 8 MB; heap growth <= 12 MB after 200 games | LRU by bytes | CDP `Runtime.getHeapUsage` after `HeapProfiler.collectGarbage`; coarse check of the WebContent process on a real Mac |
| R45 clock | one timer per minute, aligned to the minute | `setTimeout(msToNextMinute)` re-armed | same instrumentation |

**Windowed shelf (R14, no cap).** Tile pitch is constant, so the x of tile `i` is `i * pitch (+ extra for tiles after the focused one)`: index to position is arithmetic. `Shelf.svelte` renders only the indices within the viewport plus a buffer (focus +-20 since UI-39, `SHELF_BUFFER` in `homeLayout.js`; it was +-15 until then; never more than 60) and moves a single track with `transform: translateX()` so that the focused tile stays at the anchor position; there is no native horizontal scroll and no `IntersectionObserver` per tile (the Library's `lazyCover` action, `lazyCovers.js:5-42`, is not used on Home). Wheel and horizontal swipe step the focus by one tile per notch/threshold (a decision for the Designer, section 13: it keeps one source of truth, the focus index). Covers: `pinCovers(windowPaths)` (`store.svelte.js:182`) with the visible tiles plus a few, requested after the 200 ms debounce already in `scheduleCovers` (`:188-191`).

**Animation cost rules (weak GPUs).** Only `transform` and `opacity` animate; never width, height, left, margin, filter or box-shadow blur radius on the shelf or hero. The focused tile enlarges by `transform: scale()` and its neighbours shift by `translateX` (a width change per key press would re-layout the row). `will-change: transform` only on the track and the focused tile, not on 40 tiles. No `backdrop-filter` and no `filter` on any full-width element. Tiles use `contain: layout paint`. Under reduced motion or `fadeOn` false the same properties change with `transition: none`.

**Background work that competes for the CPU.** `requestCovers` also calls `api.generateCovers(missingCovers(...))` (`store.svelte.js:198`), and each generated preview runs the core headlessly for 1500 frames (`launcher.rs:223-242`). The backend already keeps one worker and replaces the waiting queue on each request (`service.rs:1384-1399`), but Home's window must not ask for 30 games at once: the generation window is the **visible tiles only** (the read window can be larger). Risk logged in section 10.

### (9) Cross-platform

| Topic | macOS (WKWebView) | Windows (WebView2) | Ubuntu (WebKitGTK) |
|---|---|---|---|
| Canvas 2D, `drawImage`, `getImageData`, `Image.decode()` | supported | supported | supported |
| `ctx.filter`, `OffscreenCanvas`, `requestIdleCallback`, `backdrop-filter` | not relied on (Safari gaps) | not relied on | not relied on (software compositing possible) |
| Gamepad API | works while the page is focused; standard mapping for known pads. The app already reads pads itself because a Pro Controller gives no buttons through gilrs on macOS (`gamepad.rs:49-52`); the same pad may give none through the web API (not verified) | Chromium Gamepad API, polled while the window is focused | depends on how the distribution built WebKitGTK (libmanette); believed enabled on Ubuntu, **not verified** |
| `prefers-reduced-motion` | follows the system setting | follows "Show animations in Windows" | follows GTK animation setting, **not verified** |
| Compositing | GPU | GPU | may be CPU-only (VMs, `WEBKIT_DISABLE_COMPOSITING_MODE`): the slow-frame ladder exists for this |
| Clock format (R44) | `Intl.DateTimeFormat(undefined, {hour:'numeric', minute:'2-digit'})` follows the webview's locale; whether it follows the system "24-hour time" switch is **not verified** on each webview | same caveat | same caveat |
| Fullscreen / TV | the window's own full screen is unchanged and out of scope (spec section 8). Home draws its hero at 160x90 independent of device pixel ratio, so a 4K display costs fill rate only during a fade | same | same |
| Fonts | bundled (`@fontsource-variable/*`), offline | same | same |
| Paths | no new file access | | |

Contingency, not v1: if the web Gamepad API proves unreliable on a platform, the Rust watcher (`gamepad.rs`, gilrs, already emits `pad-button` events) can feed `startGamepadNav` as a second source. That is a new event contract: it would need its own ADR.

### (10) Security and licence

- No network from Home. All pictures are `data:` URLs from existing commands; no `fetch`, `XMLHttpRequest`, remote `<img>` or font from a URL (R23). The Tauri CSP is `null` (`tauri.conf.json`), so nothing blocks a mistake: the Tester greps the diff for `http`, `fetch(`, `new URL(`, `import(` of remote code.
- Pictures are untrusted data (a downloaded box art, a user file): only PNG and JPEG are accepted by the backend (`image_mime`, `model.rs:192-203`), decoded by the browser's decoder, never as SVG, never `{@html}`. Canvas reads are same-origin (data URLs do not taint).
- Titles come from file names and DAT files: rendered as text only (Svelte escapes), also in `aria-label`.
- No vendor asset (R64-R67): hero, tile placeholder and gradient are CSS and canvas; the pad hints are text; icons come from `Icon.svelte` or are drawn for the app and their origin goes in the handoff. `PsGlyph.svelte` is not imported by Home. Test pictures are generated in the page (canvas) by the mock; no binary fixture is added (R65).
- `localStorage` holds only the blur setting; no game data.

## 4. Home behaviour that has technical consequences

- **Launch feedback (R75).** `Home` sets `starting = path` before `await play(game, slot)` and clears it in `finally`; `play()` swallows its errors and toasts them (`store.svelte.js:405-421`), so the promise always resolves. While `starting` or `app.playing` is set, Play, Enter, Space and A on a tile do nothing (the backend also refuses a second copy, `service.rs:2033-2040`, but a toast would be noise). `play()` resolves when the game is up or has failed (the backend returns after `ready` or its grace period, `service.rs:2074-2092`), which is the "window is up" of R75.
- **After a game ends.** `game-exited` -> `refresh()` replaces `app.overview`; `last_played` changes the Games order, so the played game moves to the first position. Focus goes to that game by path (R75): `keepFocus` on the new list. The same function serves R15 (favourite on the Favorites tab).
- **R71.** No local counters. Home reads values only from the list row.
- **Settings and back (R5).** `openSettings` records `app.settingsOrigin = app.view` when called from Home; the Settings page needs a visible Back control and Esc/B only when that origin is Home (Designer). `backTarget(view, origin)` is pure.
- **"..." menu (R34).** The Library's menu is built inline in `Library.svelte:202-227` and calls local functions (`remove`, `pick`, `wineTools`, `addDriveEntries`). The shared definition is `gameMenuItems(game, actions, {home})` in `gameMenu.js`, where `actions` carries the callbacks; Library passes its own, Home passes the store ones; the entries and their order are tested once. Two corrections to the spec's list: (a) **"Set a cover..." is not in the Library's context menu**; it is a button of the details panel (`Library.svelte:498-499`: "Set cover image..." and "Reset cover") that calls `chooseCover`/`resetCover`. It exists for every game, so Home may offer it (R77), but the Library's menu must **not** gain it (R1: Library unchanged), so the option `{home: true}` adds the cover entries on Home only. (b) "Select..." (multi-select) is Library-only and is left out on Home. "Rename..." in the Library opens an inline editor in the details panel (`app.renaming`, `GameTitle.svelte`); Home has no such panel, so it needs a small text-input dialog (a technical constraint for the Designer, section 13).
- **Menu placement and focus return (R19).** `openMenu(e, ...)` positions at `e.clientX/clientY` (`ui.svelte.js:25-29`), which is (0, 0) for a click made by Enter or the pad's A. Add `openMenuAt(rect, items, title)` (anchor to the "..." button's rectangle, clamped) and let Home restore the focus to the element that opened the menu when `ctx.open` turns false (the ContextMenu does not).

## 5. Pure functions and their contracts (for the Engineer's tests)

| Function | Contract (key cases) |
|---|---|
| `homeShelf(overview, tab, query, now)` | Same visibility rule as `visibleGames` (games of a switched-off system are hidden: reuse that code path, do not copy it). `games`: `last_played` desc, then never-played A-Z; `recent`: `last_played > 0`; `favorites`: favourites in the `games` order; `added` only when `added_at` exists; ties by title (`localeCompare`); blocked games included; query is case-insensitive "contains" on the title. 1000 rows in a test must finish in well under 10 ms. |
| `shelfMove(index, count, key)` | Left/Right +-1, Home/End 0/count-1, PageUp/PageDown +-10, all clamped, `count = 0` -> -1, never wraps. |
| `keepFocus(oldList, newList, path, oldIndex)` | same path -> its new index; gone -> the neighbour (same index clamped, previous if last); empty -> -1. |
| `homeMove(state, cmd)` | zones and last-tile memory as R18; a press from an empty shelf lands on the first focusable thing (R21). |
| `playAction(game, slots, loaded)` | section 3(7). |
| `homeInfo(game, slots, loaded)` | the seven texts of R38 as named in the spec; "approximate" only for `system === 'windows'` or native; "Not played yet" only for `last_played === 0 && play_secs === 0`. |
| `heroSource` | cover wins if plausible; else the slot thumbnail of newest `saved_at`; else gradient; implausible falls through; Windows with no cover -> gradient. |
| `plausible(rgba, w, h)` | fixtures: black, fade, stripes with garbage, noise, normal scene, tiny image. |
| `boxBlur` | preserves mean colour within 1; constant image stays constant; deterministic. |
| `LruCache` | count and byte bounds, oldest unused out, `get` refreshes. |
| `SlowFrames` | synthetic timestamps: 5 slow frames -> level 0; 6 within 1.5 s -> 1; ignores start-up, hidden gaps, unfocused; level never drops. |
| `blurOn`, `fadeOn`, `parseBlurSetting` | the truth table of R29 including On with reduced motion. |
| `contrastRatio` + `HERO_OVERLAY` | white picture under the overlay gives >= 4.5:1 for white text, >= 3:1 for the focus ring colour. |
| `gameMenuItems` | the Library entry set is exactly today's (regression), Home adds the cover entries and play-from-start / slot entries only for libretro games with slots. |
| `clockText(date, locale)`, `msToNextMinute(now)` | formats without seconds; the delay lands on :00. |
| `readShoulders(pad)` | buttons 4 and 5. |

## 6. Test strategy

Unit (`node:test`, in CI on all three OSes, no DOM): everything in section 5. Fakes: plain objects for `overview`, `slots`, pad states, and synthetic RGBA arrays; no mocks of Tauri. The Rust side has no change in the core, so no Rust test is required; if ADR-001/002 are accepted, the Engineer adds `crates/core/tests/service.rs` cases with the in-memory `Store` fake (field written at import, old `library.json` without the field still loads, native entries carry their meta).

`ui-shots` scenarios (headless Chrome through CDP, mock backend, `scripts/ui-shots.mjs`; the page logic of measurements goes into pure helpers in `scripts/ui-shots.lib.mjs` with tests in `scripts/ui-shots.test.mjs`, the existing pattern from `ui-shots.tip.mjs`):

| Scenario | What it checks | Needs |
|---|---|---|
| `home:open` | no sidebar, hero reaches the 4 edges, first tile and Play focus, margins 3-5 % (R3, R16, R74) | `#home` hash, mock with 12 games |
| `home:1000` | 1000 generated games: DOM tile count, first-frame time, Event Timing p95 for 60 Right presses, at 1x and 4x CPU throttle (R14, R54, R57) | mock variant with made-up names |
| `home:pad` | a fake pad injected with `Page.addScriptToEvaluateOnNewDocument` (overrides `navigator.getGamepads`) drives the real `startGamepadNav` loop: D-pad, repeat timing (hold 2 s, release, stops within 110 ms), LB/RB jump of 10, B closes the menu first then leaves (R17, R18, R48, R51, R78) | fake pad script |
| `home:reduced` | `Emulation.setEmulatedMedia(prefers-reduced-motion: reduce)`: no transitions, no blur work (counter 0), info still complete (R28, R53) | CDP |
| `home:blur-off` | setting Off, white / very bright / 160 px / portrait generated pictures as hero: contrast of text samples >= 4.5:1, never sharp (R25, R60, R73) | pictures drawn in the page by the mock |
| `home:idle` | 5 s idle: 0 rAF, 0 timers but the clock's (R45, R56) | instrumentation script |
| `home:memory` | 200 games traversed: cache bytes <= 8 MB, heap growth <= 12 MB (R58) | CDP heap usage |
| `home:states` | empty library, empty tab, loading, blocked, never played, no time recorded, no save states, Windows approximate time, Starting... (R11, R35, R38, R75) | mock variants |

What cannot be tested headless and needs a real machine (the Tester, on macOS first; the others are CI-less): WKWebView, WebView2 and WebKitGTK rendering and their `prefers-reduced-motion` and Gamepad behaviour; a real pad (including a Switch Pro Controller on macOS, and a PS/Xbox pad); real GPU stutter and the slow-frame ladder on an actually weak GPU; the OS 12/24-hour format; VoiceOver; a real TV and overscan; whether the OS menu accelerator opens Home.

## 7. Risks

| # | Risk | Likelihood / impact | Mitigation |
|---|---|---|---|
| 1 | `get_covers`, `get_save_slots`, `get_slot_thumbnail` are plain (main-thread) commands; a batch of covers can stall a frame | medium / medium | measure; wrap in `blocking` (same signature); load covers in chunks of 8, nearest to the focus first |
| 2 | Web Gamepad API missing or partial on WebKitGTK or for some pads on macOS | medium / high on that platform | feature-detect (`navigator.getGamepads`); keyboard and mouse always work; contingency via gilrs events (ADR) |
| 3 | Plausibility thresholds are uncalibrated; false negatives hide good images, false positives show a black hero | high / low-medium | calibration set run by Engineer and Domain Expert before the Tester; the fallback is the gradient, which always looks intentional |
| 4 | Bilinear upscale of a 160x90 blur may band on large windows | medium / low (cosmetic) | add dither noise of 1 level, or raise the working size to 240x135 (cost: 2.25x pixels, still under 3 ms) |
| 5 | Key repeat at 110 ms against a transition longer than that looks laggy | medium / medium | transition <= 100 ms or none; Designer constraint |
| 6 | Focus lost when a keyed list reorders after `refresh()` | high if unhandled / high | focus by index after every list change (R21, R75) |
| 7 | The shared `covers` store is unbounded; Home increases the number of images touched | medium / medium | Home drops far covers; backlog entry for the general fix |
| 8 | Preview generation (headless core runs) competes with the UI on weak machines | medium / medium | generation window = visible tiles only; measure at 4x throttle |
| 9 | Clock format may not follow the system 12/24 switch in WebKit | medium / low | document; if confirmed wrong, a small backend command for the system's hour format would be an API change (ADR) |
| 10 | `localStorage` unavailable | low / low | defaults to Auto; setting lasts for the session |
| 11 | `imageKind` heuristic misjudges box art vs screenshot | medium / cosmetic | only affects pixelated vs smooth when upscaled |
| 12 | A second TA or Engineer writes ADRs on another branch and the numbers collide | low / low | ADR-001 and ADR-002 are the next free numbers in every worktree today; PM reserves numbers when merging |
| 13 | Spec criterion R18 names `pickNext` for its unit test; the design uses `homeMove` | certain / low | section 13, BA adjusts the criterion text |

## 8. What would make me change the design

- First measurement at 4x CPU throttle misses R54 or R57 with 1000 games: reduce the DOM window, then consider drawing the shelf covers in one canvas.
- The Gamepad API is unreliable on a supported platform: feed navigation from the gilrs watcher (new event contract, ADR).
- The Designer rejects the look of the canvas blur (banding or a "dirty" look): raise the working size, add dither, or as a last step a CSS blur on the small canvas (still cheap, because the source is tiny; the full-window blur pass is the cost to avoid).
- Calibration shows the UI plausibility check cannot separate real thumbnails: move the check to the runner at save time as a flag next to the PNG (a data format change, ADR).
- Huge custom covers hurt memory on Home: a backend resize at import time (the `image` crate: a dependency, ADR).
- The user wants Home to be the start screen, or a TV-first full-screen mode: then focus, window handling and the start preference are a different design.
- Many users have thousands of games and "all games, no cap" proves unusable: letter jump or a virtual alphabet (a new feature).

## 9. Cross-checks against the SAD

- Layers: no new crate or dependency direction; `src-tauri` changes only a menu item. `crates/core/tests/architecture.rs` is not affected.
- `api.js` stays the only door to the backend; Home calls existing `api` functions only, until ADR-001/002 are accepted.
- `lib/library.js` holds the library screen's pure rules; the Home rules live beside it in their own files so that module does not grow into a second concern.
- SAD currency: after the user decides the ADRs I will add "Home" to the UI paragraph of `ARCHITECTURE.md`; no SAD text is changed for a Proposed ADR.

## 9b. Decisions of 2026-12-08 and order of work

- ADR-001 (option B, `added_at`) and ADR-002 (option C, native fields on `list_native_games`) are **Accepted**; each is its own small item. Neither blocks Home: Home feature-detects `added_at` on any game (no field: no "New", no tab) and treats native rows as an optional extra source (`list_native_games` rows without `last_played` are listed as never played only until the item lands; with option C the fields are simply present). So the three items can land in any order. Recommended order: Home core first, then the two small items, because they add data to a screen that already works.
- Work-breakdown for the Engineer (sizes are my estimates, not measured):

| # | Item | Size | Depends on | Tests it needs |
|---|---|---|---|---|
| W1 | Pure modules: `homeShelf`, `homeFocus`, `homeInfo`, `motion`, `homeNav`, `readShoulders`, `gameMenu` extraction (Library menu unchanged) | 2 days | none | `node:test` for every function in section 5; Library menu regression test |
| W2 | `gamepadNav.js` additions (hook, LB/RB loop, `[inert]` clause) and `ui.svelte.js` `openMenuAt` | 0.5 day | none | existing `gamepadNav.test.js` unchanged and green; `readShoulders` test; fake-pad `ui-shots` later |
| W3 | Shell and Home components: `App.svelte` branch, `Home`, `TopBar`, `Shelf` (windowed), `InfoBlock`, `Actions`, Sidebar entry, menu item `CmdOrCtrl+Shift+H` in `menu.rs`, `controls.js` row, Settings tab `Home`, `settingsTabs.test.js` update, docs (R68) | 4 days | W1, W2, the Designer's approved spec | `ui-shots` scenarios `home:open`, `home:states`, `home:pad`, `home:reduced`, `home:idle`; Look checks |
| W4 | Hero pipeline: `homeHero.js` (`plausible`, `boxBlur`, `gradientFor`, `LruCache`, `contrastRatio`), `Hero.svelte`, `SlowFrames` wiring | 2 days | W1 | unit tests with synthetic pixels; calibration on real thumbnails (Engineer + Domain Expert); `home:blur-off`, `home:memory` |
| W5 | Performance pass: 1000-game mock, measurements in section 8, `get_covers` into `blocking` only if measured | 1 day | W3, W4 | `home:1000` with 1x and 4x throttle |
| W6 | ADR-001 item: `added_at` in `GameMeta`, written at import (ROM and folder import, patched copy, Windows game install), `GameView.added_at`, `mock.js`, Home marker and tab turned on | 1 day | none (Home waits for the field only to show the tab) | core tests with the `Store` fake: written once, old `library.json` loads, `game_views` copies it; `homeShelf` with and without it |
| W7 | ADR-002 item: `NativeGameView` with `last_played`, `play_secs` from `meta["native:<id>"]`, `App::native_games_view`, Home merges native rows, "Programs" view still renders | 1 day | none | core test with fakes (launch, exit, then fields set; never launched gives zeros); `homeShelf` with native rows |

Total about 11.5 days. Critical path: W1 and W2, then W3 and W4 (parallel after W1), then W5.

## 9c. Consequences of the Designer's revision (shelf at the top, logo-based backgrounds), foreseen before seeing the spec

- **Shelf at the top.** `homeMove` zones stay but their order and the Up/Down mapping change (top bar, shelf, then actions, with Down from the shelf to the content below). That is data in `homeFocus.js`, not a new design. Transform-only animation, one track, windowed shelf and `openMenuAt` are unaffected. The hero's text scrim moves with the layout; the contrast test (`HERO_OVERLAY`) must be re-run for the new text positions.
- **Logo-based backgrounds (no cover, or a Windows game).** If the fallback background is a **static asset** (a logo on a gradient) it is not a decoded user picture, so it needs no blur, no plausibility and no cache entry: it is a CSS background (or one shared pre-built small canvas). Technical rules: (a) the asset must have a recorded origin and licence (R64-R66; no vendor logo of a console maker; the system logos already in the app are the safe set: `logo-mark.svg`, `systems.js`); (b) ship it as an SVG or a tiny optimised image in `ui/src/assets`, imported through Vite so it is hashed and offline; (c) it needs no network; (d) `heroSource` gains a fourth kind `logo` (or the gradient kind carries the logo), still one ordered list (R30), and its result is a constant key, so it never enters the LRU; (e) if the logo is drawn **over** a blurred image, the logo is a separate DOM layer, not baked into the cached pixels, so cache keys stay `fingerprint|variant`; baking it in would multiply entries by the number of logos and must be avoided; (f) if the logo layer is large and animated with the cross-fade it adds a second full-bleed layer: keep it static (it changes only with the game, instantly or with the same fade), no extra blur.
- **Cache keys.** Unchanged for covers and slot pictures. If the Designer wants per-system tinting, the tint is a CSS colour over the cached blur (not part of the key). If the blurred background must differ with the window aspect (a wide hero vs the shelf at the top leaving a different visible region), the canvas keeps 160x90 "cover" fit and the browser crops; the key does not change unless the crop is moved into the canvas, which I advise against.
- **Open for the Designer through the PM:** is the logo background per system or per game, and is it static?

## 9d. Decisions of 2026-12-08 after the W4 handoff

1. `SlowFrames` lives in `ui/src/lib/slowFrames.js`: accepted; `motion.js` imports and re-exports it (`export { SlowFrames } from './slowFrames.js'`) so the contract in section 5 holds; its test stays in `slowFrames.test.js`.
2. Cache bound: corrected above; the 96-entry cap binds first (about 5.4 MB), the 8 MB limit stays as a safety net; the test asserts both.
3. Fourth hero kind is `logo` and carries the system colour: confirmed. With no game (empty library or empty tab) the shell shows the default magenta/amber scene, a static CSS background, no cache entry. BA note: R22 says "gradient" for the last source; wording should read "a generated background (gradient with the system logo)"; R24 likewise. Behaviour is unchanged.
4. R22 literal confirmed: only the slot with the newest `saved_at` is a thumbnail candidate (ties to the lowest slot); if it is absent or implausible the next-newest is not tried. Reason: at most one `slotThumbnail` read and one decode per hero, a stable and predictable hero, and the user's decision Q4 = B names "a plausible slot thumbnail", not a search. Recommendation: keep it; revisit only if real libraries show newest thumbnails are often black (then try at most the next two, a small change in `heroSource`).
5. `imageKind(w, h)` (R73: portrait, low-res and tiny frames never shown sharp full-bleed; pixelated only for upscaled screenshots) is not in W4: it is a W3 task, in `homeHero.js` or its own file with a unit test (tall 0.7, wide 1.4, 4:3 screenshot, portrait arcade frame, tiny handheld) and the Hero/tile CSS that uses it. W3 in 9b is read as including it.
6. `systems.js` has no `windows` colour: W3 step 3 adds `windows: '#6ea8fe'` to `systems.js`, used by `colorOf` everywhere. This also changes the Library tiles and rail colour for Windows games (`colorOf` is shared), a visual change to the Library that R1 would otherwise forbid. Decided: on 2026-12-08 the user decided (D16) that the Windows colour `#6ea8fe` applies to Home, the Library tiles and the rail alike. No further approval is needed, and the Home-only fallback (`homeColorOf`) is not needed and is not built.
7. Calibration of `plausible()` (uncalibrated; the repository has no real covers or slot thumbnails). Small task C1 (about 0.5 day, Engineer, then the Domain Expert reads the table): the user provides a folder of 20-40 real images they already own: slot thumbnails from `<data dir>/saves/*.state*.png` (any, including black or faded ones) and covers from the art and preview folders (`<data dir>` covers), copied to a scratch folder outside the repository (the images stay local, never committed, R65). A throwaway script runs `plausible()` on each through a canvas in headless Chrome and prints file, verdict and reason; the Engineer and user mark the expected verdict by eye on a contact sheet, and the thresholds are adjusted until at most 1 in 20 is wrong. Alternative if the user has no saves: run `vuretro-runner --headless-frames 1500 --cover out.png` (the existing capture in `launcher.rs:223-242`) on 3-5 ROMs the user already has, plus a few `--headless-frames 5` for early black frames; the user only chooses the ROMs. The user must provide: the folder or the list of ROMs, and a yes/no on a handful of images. Results (counts, not images) go in the handoff.

   **Calibrated 2026-12-08 (UI-15, C1 done; ruling by the TA).** Values now in `homeHero.js`: `MIN_COLOURS` 16 -> **32**, `MIN_MEAN_LUMA` 8 -> **11**; unchanged: `MAX_TOP2_SHARE` 0.88, `MAX_NOISE` 0.92, `MIN_LUMA_SPREAD` 8, `MIN_DETAIL_SHARE` 0.03 at `DETAIL_STEP` 8, `MIN_PIXELS` 256. Evidence (counts only, no user image, file name or game name; Chrome pixels at 160x90, 4 bits per channel): 172 images (124 saved covers + 48 headless captures, 5 games on 3 libretro systems: Neo Geo, arcade, PlayStation). 110 valid screens have 89 to 1215 colours and mean luma 13.0 to 207; 29 emulator "missing files" text pages have 21 colours (all) and luma 216 to 227, all accepted before, all rejected now; 7 near-black frames with a warning box have luma 6.6 to 9.4, 1 accepted before, 0 now. Wrong verdicts before 30, after 0 of 172 (8 ambiguous images not counted); the set is duplicate-heavy and one platform family, so this is not a production error rate. `MAX_TOP2_SHARE` cannot separate text pages (0.70-0.88) from valid screens (up to 0.87). Weak points: luma 11 sits 2.0 under the darkest valid scene (13.0); 3 dim sparse intro cards stay rejected.
   **Not covered (open):** 8-bit and handheld screens (Game Boy 4 shades, NES, Master System: at 32 colours they may be rejected as `flat`, falling to thumbnail or gradient, never an error); box art and scraped art, JPEG, portrait and tiny images (`imageKind` numbers untested); soft low-contrast art (DEF-W4-02, still a documented `fade`/`flat` rejection); other cores and Windows (Wine) games; WKWebView, WebView2 and WebKitGTK scaling (only Chrome headless on macOS arm64); the draw settings of `Hero.svelte` (smoothing, contain against stretch), which do not exist until W5: re-check there.
   **First re-measurement (M1, when W5 lands, 0.5 day):** rerun the UI-15 scripts on the pixels `Hero.svelte` really draws (same 172 images, expect 0 wrong; any verdict change is a defect in the draw settings or the thresholds). Then M2 below.
   **Rulings on the Engineer's open choices (2026-12-08):** (1) `cover.rs` is aligned: new backlog item, level 1, Rust only: `MIN_COLOURS` 16 -> 32 in `crates/play/src/cover.rs`, same drift note; tests first: a synthetic text-page fixture (light page, grey lines, about 20 colours) is rejected, a dark scene (mean 14, over 1000 colours) is accepted, the old stripes-with-garbage and two-colour tests still pass; the saved-cover store is not purged (existing bad covers are caught at display by `plausible()`); do it after M2 so the number is the same in both. (2) Keep the plain rule for now (32 colours for every image). Switch to "reject only light pages (mean luma over 200 and under 32 colours)" only if M2 shows 8-bit screens being rejected; it is a one-line change in `plausible()` and `cover.rs`, and reject-too-much costs only a gradient hero while accept-too-much shows an error page. **M2 plan:** capture with `--headless-frames` 5, 60, 600 and a `--cover` run on at least 2 ROMs each of Game Boy, NES and Master System (6+ ROMs, ones the user already owns, user only picks them), plus 1 Game Boy Color; record per image the colour count, mean luma and verdict; decision rule: if more than 1 in 10 real game screens of these systems is rejected as `flat`, adopt the light-page-only rule and re-measure; counts only go in the handoff.

## 9e. UI-17 (a) and (e): decisions of 2026-12-08

**(a) Wire `gameMenu.js` into `Library.svelte`: decided, inside W3, as its first step (own commit, before any Home component).** Reason: it is a 25-line swap with no new file, and Home's "..." (W3) needs the shared list anyway; an earlier separate item adds a gate for no gain. The Library keeps `addDriveEntries`, the multi-select menu (`Library.svelte:272`) and the `app.selected`/`app.renaming` side effects, passing them in `actions`; the inline `gameMenu(e, g)` and `wineTools(g)` are deleted.
- Regression control, in this order: (1) a new test that builds the menu from the real `actions` object shape and compares labels, hints, disabled, separators and children, in order, with a frozen snapshot of today's entries taken from `git show main:` of the pre-swap `Library.svelte` (the snapshot is data in the test, not the old code); the existing label drift guard in `gameMenu.test.js` stays until the swap, then is replaced by "no label literal left in `Library.svelte`". (2) A `ui-shots` scenario `library:menu` (right-click a normal game, a blocked game, a Windows game; the menu open, plus one Wine-tools flyout), shot BEFORE the swap and AFTER, compared by eye by the Tester (pixel diff is not available; say so). (3) The Library keyboard path (context key / Shift+F10 if present, `F`, Enter) checked in the same scenario. (4) `npm test` count unchanged except the new tests; all 24 existing scenarios still `ok`.
- Order inside W3: 1 Library swap (a); 2 `ContextMenu` anchor (e); 3 `systems.js` `windows` colour decision (9d.6) and `imageKind`; 4 shell: `App.svelte` branch, `controls.js` row, `menu.rs` item, Sidebar entry; 5 `Shelf`/`TopBar`/`InfoBlock`/`Actions`, `Hero` wiring; 6 Settings tab `Home` and `settingsTabs.test.js`; 7 docs (R68) and `home:*` scenarios. Steps 1 and 2 touch shared components, so they land first, each green on its own.

**(e) `ContextMenu` uses `ctx.anchor`.** Add a pure `placeMenu({anchor, x, y}, {width, height}, {width: W, height: H}, pad = 20)` to `menuAnchor.js` returning `{x, y, above}`, and make the placement effect in `ContextMenu.svelte` call it (the effect keeps measuring again on `ctx.items.length`, so the Library's late drive entries still re-place the menu).
- Rules: no anchor: today's clamp, byte-for-byte (the Library is unaffected). With an anchor: open below (`y = anchor.bottom + 4`, `x = anchor.x`) when `height` fits under it within `H - pad`; otherwise above (`y = anchor.top - 4 - height`); never overlap the button's rectangle `[top, bottom]`. If it fits neither side, take the side with more room and cap the height with `max-height` plus `overflow-y: auto` (arrow keys already move focus, so scrolling follows focus). x is clamped to `[pad, W - width - pad]`. Flyouts (`subPos`) are unchanged: they hang off the menu, not the button.
- Tests (`menuAnchor.test.js`, `node:test`): button near the top (opens below), mid-window, near the bottom (opens above, bottom edge at or above `anchor.top`), tall menu that fits neither side (capped, no overlap), right edge (x clamped), no anchor (equals the old clamp, a table of 6 points), menu grows after first placement (re-run keeps the side). Plus one `ui-shots` scenario `home:menu-bottom` (short window, "..." near the bottom, menu above, button visible and focus returns to it on close). Focus return to the opener belongs to the same step: `closeMenu` restores focus to the element that held it when the menu opened (also lands the backlog point 10.1(c) for pad users).
- Place in W3: step 2, before Home exists, so it is testable with a synthetic rect and Home inherits it.

**Sequencing dependencies now (main has W1, W2, W4; UI-12/13 awaits its Tester; UI-10 awaits its Engineer).**
1. W3 can start now; it needs nothing from UI-12/13 (`homeShelf` feature-detects `added_at`; native rows are optional, 9b).
2. UI-12 (`added_at`, mock.js, `GameView`) and UI-13 (native fields) touch `mock.js` and `store.svelte.js`; W3 steps 4 to 6 must rebase on them if they merge mid-W3. Merge UI-12/13 first if their PASS arrives before step 4; otherwise W3 does not wait.
3. UI-10: I have not read it; if it edits `App.svelte`, `Sidebar` or `controls.js`, W3 step 4 conflicts with it, so W3 step 4 waits for UI-10 to merge (steps 1 to 3 do not). Confirm its file list with the PM.
4. W3 step 3 needs the user's yes/no on the Windows colour in the Library (9d.6) and the Designer's answers to UI-17 b, c, d; the `plausible()` calibration C1 (9d.7) is not a W3 prerequisite but blocks W5.

## 9f. Rulings on the W3a handoff (steps 1-3), 2026-12-08

1. **Focus return: accepted as built.** `closeMenu` returns focus only for menus opened with `openMenuAt`. Right-click menus keep today's behaviour (no Library change; R1). Backlog 10.1(c) is met for pad users, who open menus from Home's "..." (step 5). A Library key-handler change (Enter on a tile button) is out of UI-09; the PM logs it as a backlog item if wanted. Owner of the check: the Tester (Enter plays the selected game after a right-click menu closes).
2. **`placeMenu` fifth argument `prevAbove`: accepted.** It implements the 9e rule "a re-run keeps the side", and is pure and tested. SAD/section 5 contract: `placeMenu(anchor, size, win, pad = 20, prevAbove)`.
3. **`window.__vuretroUi` seam: accepted with conditions.** Only when `__TAURI_INTERNALS__` is absent, never in a Tauri build. In W3 step 5 (Home's "..." exists) the `home:menu-bottom` scenario is re-pointed to the real button and the seam and the injected button are deleted; step 7 checks `grep __vuretroUi ui/ scripts/` is empty. Owner: the Engineer; checked by the Tester.
4. **`colorOf` reaching Cores, hero and details panel: within D16.** D16 says Windows blue applies "everywhere" `colorOf` is used (9d.6), and V88 forbids the grey fallback anywhere. No Designer ruling needed; the Tester's V89-V93 contrast check must include those three places.
5. **`homeHero.js` workaround: remove in step 5**, when `homeHero.js` is next edited: delete `WINDOWS_COLOR`/`systemColor`, call `colorOf`, keep its test assertion (the value). Not before, to keep steps 1-3 green on their own.
6. **`imageKind` thresholds: confirmed as the working numbers** (tiny: longest side < 200; box art: longest side > 640 or unusable size; portrait: w/h < 0.9; else screenshot). They are not calibrated on real art; they are re-checked together with `plausible()` in C1 (9d.7) before W5, and then fixed in the test. The Designer owns any change of the look they drive.
7. **D17-D19 code consequences (Designer, screen-spec section D17-D19):** D17 `formatPlaytimeApprox(secs)` goes in `systems.js` beside `formatPlaytime`, with V96 strings in its test: step 5 (before `InfoBlock`). D18 caption (system name only) and no "Last played" row when `last_played` is 0 and `play_secs` > 0: `homeInfo.js` plus its test, step 5 (V97). D19 empty shelf: `homeMove` in `homeFocus.js` lands on the selected tab: step 5 with the `Shelf` wiring (V98). Each with its test first.

## 10. Open issues for the PM

1. Backlog candidates (out of scope here, logged by the PM): (a) the `covers` store never evicts (`store.svelte.js:123`); (b) `playNative` does not set `app.playing` (`store.svelte.js:532`), so no banner and no double-start guard for native games; (c) `ContextMenu` opens at pointer coordinates only and does not return focus; (d) Library pad navigation can pick cards behind an open menu (no `inert`).
2. Decisions the user must make: ADR-001, ADR-002 (see the ADR files and the report).
3. Ask the user whether an older, weaker machine is available for one real measurement (section 8, reference environment).

## 11. Not verified

Nothing was run, built or measured. Image dimensions in real libraries, real thumbnails' plausibility, behaviour of WKWebView, WebView2 and WebKitGTK (Gamepad API, reduced-motion, canvas read-back speed), the system hour format in `Intl`, the cost of `get_covers` on the main thread, `fs::copy` timestamp behaviour per OS (option C of point 1), and `files.rs` `write_png` (not read in full) are all from reading code or from general knowledge of the platforms.

## 12. Edits made outside this file

`docs/02-architecture/ARCHITECTURE.md`: the `saves/` line corrected from `.state1 ... .state4` to the real count of 10 slots (`SAVE_SLOTS`, `model.rs:178`), a factual fix to a document the TA owns; no decision is recorded there yet.

## 13. Technical constraints for the Designer and notes for the BA (through the PM)

For the Designer:
1. The enlarge, the shelf slide and the hero cross-fade must be expressible with `transform` and `opacity` only (no width/height/margin/filter animation); shelf transition at most 100 ms, or none.
2. The shelf has one track that moves by focus; wheel and swipe step the focus (one tile per notch). A free-scroll shelf independent of focus is not part of this design (it would need a second source of truth).
3. The hero is a blurred image of fixed low detail by design; "sharp" is never available, even with blur off (R73). The blur strength is given as a fraction of the window width; the overlay opacity must satisfy the contrast floor (about 0.55 black over the text area for a pure-white picture; the unit test will hold the final numbers).
4. Tiles, tabs, Play, "..." and the top-bar icons must be real `button` elements (the pad navigation finds `button`, `a[href]`, `input`, `role=button`, `role=switch`, `gamepadNav.js:54`); `role=tab` on a `div` would not be reachable by the pad.
5. A text-input dialog is needed for "Rename..." on Home (the Library renames inline in its details panel); and a way back from Settings when it was opened from Home (R5).
6. The "..." menu opens anchored to the button (not at the pointer); a Home entry in the sidebar and its rail.
7. The settings control "Home background blur" is on the seventh Settings tab `Home` (kind `app`), decided D5; it is not one of the fields of `SETTINGS_TABS`.

For the BA (spec wording; I change nothing in the spec):
- `GameInfo` in the spec is `GameView` in the code.
- R18 unit criterion: test `homeMove` (index/zone based), plus a regression test of `pickNext`; the geometry approach cannot meet R18's "back to the last tile".
- R34/R77: "Set a cover..." is in the Library's details panel, not in its context menu; Home offers it, the Library menu is left as it is. "Select..." is not offered on Home. "Rename..." needs a dialog on Home.
- R22: confirm that the plausibility gate applies also to covers the user chose themselves.
- R72: confirmed from code: native games are not rows; see ADR-002.
- R79: needs ADR-001; Home will hide the tab and marker when no game has `added_at`.
