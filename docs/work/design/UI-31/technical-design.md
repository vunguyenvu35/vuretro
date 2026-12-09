---
id: TD-UI-31
status: draft
date: 2026-12-09
author-role: ta
sources: spec/ui-09-home.md (R7, R8, R16, R80-R82, sections 14-15, commit 3a20675); docs/work/reports/2026-12-09-ba-UI-31.md; docs/work/decisions/CD-007.md; docs/work/design/UI-09/tech-design.md; ui/src/App.svelte; ui/src/lib/store.svelte.js; ui/src/lib/shellNav.js; ui/src/lib/update.svelte.js; ui/src/lib/mock.js; ui/src/components/Home.svelte, home/HomeEmpty.svelte, Sidebar.svelte; scripts/ui-shots*.mjs; src-tauri/tauri.conf.json
links: UI-31, CD-007, SPEC-UI-09, TD-UI-09
---
Role: ta

# UI-31 Home is the screen vuretro opens on: technical design

## 0. Summary

- The start-view change is one value (`app.view` initial value). **No ADR needed**: no stored format, API, IPC contract or dependency changes; nothing new is stored (R8); the start view is an in-memory initial value of the Svelte store, and the only new input, a `#library` development hash, is not a contract (R82 a: no deep links, the packaged app has no hash). I read the code to confirm this (section 2).
- Reading the code found **two things the spec does not know**, one of them a real defect for R16/R80 that the one-line change would expose:
  1. **Focus at cold start is wrong today** (section 4): Home takes its first focus in `onMount`, but at cold start Home mounts while `app.loaded` is still false, so the focus lands on the tab strip, not on the first tile (R16) and not on the first Welcome button (R80). It was never reachable before because Home was only opened after load. A small fix in `Home.svelte` is part of this item.
  2. **There is no update toast** (section 3.1): the start-up check only sets `update.status`; the only visible signal is the pill in the sidebar (`Sidebar.svelte:375`), and the sidebar is not mounted on Home. R82 (d) assumes a toast that does not exist. This needs a decision (options in 3.1); it is not mine to take.
- Test and scenario work is mostly the ui-shots scenarios that boot at `/` and expect the Library (section 6).

## 1. The minimal change

| File | Change |
|---|---|
| `ui/src/lib/shellNav.js` | add `export const START_VIEW = 'home';` (pure, so `node:test` can pin it; `store.svelte.js` uses runes and cannot be imported by `node --test`). Add `'library'` to `HASH_VIEWS` (dev only). |
| `ui/src/lib/store.svelte.js:53` | `view: START_VIEW,` and replace the comment `(never remembered: the app starts on the Library)` with `(never remembered: the app always starts on Home, UI-31)`. Import `START_VIEW` on line 7. |
| `ui/src/lib/store.svelte.js:92-93` | no change in logic: `viewFromHash` still overrides the start view for development. |
| `ui/src/App.svelte` | no change (see 2.1). |
| `ui/src/components/Home.svelte` | the first-focus fix of section 4. |
| `scripts/ui-shots*.mjs`, tests | section 6. |

Why a `#library` hash. The ui-shots scenarios boot the real page at `/` and then wait for the sidebar (`aside .fold`, `.tile[title^="Settings"]`, `.card`). After this change `/` is Home, so every one of them would time out. Alternatives: (a) click "‹ Library" in each scenario: more code in each, an extra navigation step that changes what is measured (a Library reached from Home, not a boot), slower; (b) `#library`: one array entry, same mechanism as `#settings`, `#cores`, `#home`. Choose (b). It is dev-only and not a user feature (R82 a). Check: `mock.js` reads the hash with `includes("home" | "empty" | "collections" | "slow" | "many" | "select" ...)`; the string `library` contains none of them, so `#library` does not switch mock data. Combined hashes use the comma form already in use: `#library,collections` (view is `hash[0]`; the mock `includes` still sees `collections`).

Note on the current `#collections` boot of `sidebar:*-hover-column` (`ui-shots.mjs:136`): `collections` is not in `HASH_VIEWS`, so it used to mean "no view override, Library by default"; after the change it would mean Home. It must become `#library,collections`.

## 2. Guarantees

### 2.1 No Library frame before Home (R7, Q12)

Reasoning from the code (not run in a real window):
- `app.view` is initialised when the `store.svelte.js` module is evaluated, which happens at import time in `main.js`, before `mount(App)`. The dev-hash override is synchronous in the same module. So the first render already sees `'home'`.
- `App.svelte` renders `{#if app.view === 'home'}<Home />` **before** the `!app.loaded` "Loading…" branch, and mounts `<Sidebar />` only when `app.view !== 'home'`. So at cold start neither the Sidebar nor `Library` nor "Loading…" is ever created. Home draws its own loading state (`data-state="loading"`, flat tiles).
- Nothing assigns `app.view` during boot: `refresh()` sets `overview`/`loaded` only; `onMount` in `App.svelte` registers listeners; the only other writers are user actions, menu events (`handleMenu`), Esc and `openSettings`/`openHome`. A menu event arriving before the first paint is not expected (the menu is user-driven).
- The window opens with `backgroundColor #090B10` (`tauri.conf.json`), so before the webview paints there is a dark window, not a Library frame. This is as it was.

How to check, cheap, in ui-shots (new check in the `home:shell` scenario, part "start"): inject with `Page.addScriptToEvaluateOnNewDocument` a `MutationObserver` on `document` that sets `window.__sawLibrary = true` if an `aside` or `.card` node is ever added before `section.home` exists. Boot at `/` (no hash), wait for `section.home`, assert `__sawLibrary` is false and `document.querySelector('aside')` is null. This proves "no Library frame in the DOM" in a browser; it does not prove it in WKWebView/WebView2/WebKitGTK (not run).

### 2.2 Nothing stored restores a view (R8)

I listed every storage use in `ui/src`. `localStorage` keys: `vuretro.layout` (grid/list), `vuretro.sidebar` (width), `vuretro.sidebarFolded`, `vuretro.sections` (folded sidebar groups), `vuretro.settingsTab` (the tab of Settings, a tab name, not a view; it is only read into `app.settingsTab`), the Macros names key, the Home blur setting (`motion.svelte.js`), `vuretro.checkUpdates`. None is read into `app.view`. In Rust (`crates`, `src-tauri/src`) there is no setting named view, screen or start (grep: no match). `sessionStorage` is not used. Result: no stored value restores a view today, so none has to be removed.

Guard to keep it true: a unit-testable allowlist is overkill; use (a) the Tester's `Read` of the diff (no new `localStorage`/`setItem` in the diff), and (b) in `home:shell` a ui-shots check that after visiting Library, Settings and Home, every `localStorage` key is in the allowlist above (the scenario clears storage at boot, so the check reads the keys in the same document, not across a restart; a restart is simulated by navigating to `about:blank` and then `/` with the boot script that clears removed for that step, then asserting `section.home`).

## 3. Start-up behaviours (R82, spec section 14)

### 3.1 Update check and "toast" (R82 d, Q13): needs a decision

Code facts: `checkAtStart()` runs `checkForUpdate({quiet:true})` 4 s after start (if the user did not switch it off). It never calls `toast()`. It sets `update.status = 'available'`; the visible signals are the sidebar pill "Update X available" (`Sidebar.svelte:375`, opens About) and the About dialog. On Home the sidebar is unmounted, so **with Home as the start screen an available update is invisible until the user opens the Library or About**. R82 (d) ("the toast shows over Home with the same text, place and timing as over the Library") describes a toast that is not in the code; the BA's Q13 is based on that assumption.

| Option | What the user sees | Cost | Risk |
|---|---|---|---|
| A. Keep as is (no toast; pill in the Library sidebar only) | Update news appears only after leaving Home; users who stay on Home or play from it never see it | nothing; R82 d is reworded by the BA to say there is no toast | Update adoption drops for the majority who now start on Home; a security fix could go unseen |
| B. Add one quiet toast when the start-up check finds an update (once per session; text "Update X available", action opens About) | A toast over Home, then the pill in the Library | small: one `toast()` call in `checkForUpdate` when `quiet` and found; text, slot and timing are the Designer's; Toasts already has an `onhome` layout and does not take focus (its Dismiss button is only focusable by Tab) | New visible string and behaviour: a Designer and BA matter; Q13 then becomes testable |
| C. Add a small "Update available" entry to Home's top bar | A persistent signal on Home | Designer work, more UI on a screen the Designer has kept lean | Larger change |

Recommendation: B, sized as a follow-up or part of this item, only if the user wants updates visible from the start screen; A is acceptable for this item if the BA rewords R82 (d). This is a PM/BA question, not decided here. Engineer: do not add a toast without it.

### 3.2 `view-home` menu event (R82 b)

`handleMenu('view-home')` calls `openHome()`, which assigns `app.view = 'home'`. When Home is already shown this is a same-value write: no re-render, no remount (so R78 focus memory is untouched), no error. `view-library`, `view-recent`, `view-favorites` call the local `library()` helper (sets the view and filter) and work from Home. `find` on Home calls `homeInput.find`, set in Home's `onMount`; Home mounts before `App.svelte`'s `onMount` registers the menu listener (children mount first), so a `find` event at cold start has a target. The native side (`src-tauri/src/menu.rs`) is unchanged; the Rust test that pins `view-home` with `CmdOrCtrl+Shift+H` is not touched and needs no run.

### 3.3 Shortcuts list (spec section 14)

The Shortcuts tab is a static list (`APP_SHORTCUTS` in `controls.js`) inside Settings; it does not depend on the current view and is not drawn "over Home". Its rows stay true when Home is the start screen: "Home screen" (modifier+Shift+H) still returns to Home and "Library" (modifier+1) reaches the Library. Nothing to change. Esc/B (Home to Library, R81 b) is not in the list today (the list is keyboard shortcuts of the menu); adding a row is a Designer/BA wording question, optional, not required by R81. Reaching Settings from Home at start works through the top bar's settings button (`onsettings={() => openSettings()}`, Settings then returns to Home when opened from it, R5).

## 4. Home Welcome (R80) and the first focus (R16): a defect to fix

What the code does. `HomeEmpty.svelte` already is the Welcome state: import ROMs, import folder, add a Windows game, Rescan (when a ROM folder exists) and **"Try the demo" when `demo_available`**, which answers the BA's Q9: it is already offered, as in the Library's Welcome (the Designer decides if it stays).

At cold start Home mounts with `app.loaded === false`, so `loading` is true and `noGames` is false (`noGames = loaded && !games.length`). Home's `onMount` runs `tick().then(...)`: `noGames` is false, `currentTile()` is null, so it calls `landOnShelf()`, which focuses the selected tab (or the first Welcome control). Then `refresh()` completes and the shelf or the Welcome appears, but nothing moves the focus again: the effect that handles "first game arrived" starts with `hadGames = !noGames`, which is `true` at a loading mount, so it never fires. Result at cold start:

| Case | Spec | What would happen |
|---|---|---|
| Library with games (R16) | focus on the first tile | focus stays on the Games tab |
| Empty library (R80) | focus on the first Welcome button | focus stays on the tab strip, a keypress then moves it ("any key lands on" the first Welcome button via `move()`), but the first frame has no ring on the button |

Required behaviour (contract for the Engineer): when `loading` turns false for the first time since Home mounted, and the user has not yet moved the focus on Home (the focus is on `body` or on the element Home itself placed it on at mount), Home focuses: the first Welcome button if `noGames`, else the current tile (the first tile on a cold start, R16) , else (empty tab) the selected tab. If the user already moved the focus (a key, the pad, a click), it is left alone. Opening Home from the Library (already loaded) keeps today's path. Put the decision in a pure function (for example `firstFocus({ loading, noGames, hasTile, movedByUser })` returning `'none' | 'welcome' | 'tile' | 'tab'` in `homeFocus.js`) so it is unit-tested, and call it from `onMount` and from one `$effect` that watches `loading`.

After the first import without restart (R80): `refresh()` sets `overview`; `noGames` turns false; the existing effect `has && !hadGames` then calls `focusTile()` provided `hadGames` was true only when games existed at the time. With the fix above `hadGames` must be initialised from the loaded state (`!loading && !noGames`, false while loading), so the cold-start sequence "loading, then empty, then first import" lands on the first tile. Add this sequence to the pure function's tests or to a ui-shots check (empty mock, press the first button is not possible with a file dialog; use the mock's import via `window.__`-free route: in the `#empty` mock, call the store's `refresh` after the mock adds a game, or accept `Look` for this step by the Tester on a real profile).

Empty profile as a stored-state case: `refresh()` failing (backend error) sets `loaded = true` with `overview = null`, so `noGames` is true and Home shows the Welcome beside the error toast; the Library did the same with its Welcome, so it is not a regression.

## 5. Performance budget (cold start must not regress)

Facts: all screens are statically imported in `App.svelte`, so the bundle size and parse cost do not change. At boot Home mounts instead of the Library; the Sidebar is not mounted (a small saving). No new IPC: the same `refresh()`, `loadNative()`, `scheduleCovers()`. Home's pictures come through the existing cover path: first the tile window (`pinCovers`, 200 ms debounce already in `scheduleCovers`), then the hero decode of one cover into a 160x90 canvas and a small box blur once per image (TD-UI-09 section 3: about 5-10 ms off the input path; about 1 ms blur); until then Home shows its generated gradient/scene, so no blocking wait.

| Measure | Budget | How measured |
|---|---|---|
| Module start to first Home DOM (`section.home`, loading state) | not later than the first Library DOM ("Loading…") was before the change; at most +16 ms (one frame) | `performance.now()` at `mount()` and at the first `requestAnimationFrame` after `section.home` exists, headless Chrome through ui-shots, before and after on the same machine; mock backend |
| Overview received to first tile focused (R57) | <= 150 ms dev Mac, <= 400 ms at 4x CPU throttle, same as TD-UI-09 | `performance.mark` at the end of `refresh()` and at the focus of the first tile |
| Longest main-thread task from the hero (decode + blur) at boot | <= 16 ms (one frame) | CDP `PerformanceObserver` `longtask` is too coarse (50 ms); measure with `performance.measure` around `analyze()`/`slotPicture` in the page |
| Heap after boot | not above the TD-UI-09 budget (cache <= 8 MB) | CDP heap after forced GC |

Not measurable here: the real time from process start to window show on WKWebView/WebView2/WebKitGTK and a real 1000-game library (not run). The Tester reports the browser numbers and says so.

## 6. Test strategy

### 6.1 Unit (`node --test`, no DOM)

| Test | File | Change |
|---|---|---|
| `START_VIEW === 'home'` and it is a name the shell knows | `shellNav.test.js` | new |
| `viewFromHash('library') === 'library'` (dev hash); the existing loop that expects `'library'` to be `null` | `shellNav.test.js:10` | **changes**: remove `'library'` from the `null` list, add it to the view list on line 9 |
| `escapeTarget(free)` is `'library'` on Home (R81 b) | `shellNav.test.js:14` | **unchanged**, stays green (the back target did not change) |
| `backTarget('home', null)` and `backTarget('home','home')` are `'library'` | `homeNav.test.js:6-7` | **unchanged**, stays green; they are the guard of R81 |
| `firstFocus` cases: loading, no games, games with tile, empty tab, user already moved | `homeFocus.test.js` (or a new pure file) | new |
| R8: no new storage key | none | by `Read` of the diff |

`store.svelte.js` itself is not importable by `node --test` (runes), so the default view is pinned through `START_VIEW`; the line `view: START_VIEW` is a `Read` check for the Tester.

### 6.2 ui-shots scenarios that boot at `/` and expect the Library

All of them break loudly (timeout on `aside .fold`, `.tile[title^="Settings"]` or `.card`), none silently. How each opens the Library explicitly:

| Scenario (code) | Boot today | Change |
|---|---|---|
| `sidebar:*` (every state, incl. `*-hover`, `*-tip-*`, `*-hover-column`; `ui-shots.mjs:136`; hover and tip checks live in `ui-shots.hover.mjs`, `ui-shots.tip.mjs` and run on this page) | `${base}/` or `/#collections` | `${base}/#library` or `${base}/#library,collections` |
| `library:*` kind incl. the Remove confirm and `runLibraryMenu` (`tab: 'menu'`) (`ui-shots.mjs:192`) | `${base}/` | `${base}/#library` |
| `settings:*` kinds (`openSettings` clicks the sidebar tile; `ui-shots.mjs:111`, `:192`) | `${base}/` | `${base}/#library` (or start with `#settings,...` as the real hash already allows; `#library` keeps the real path "Settings from the sidebar") |
| `home:*` other than `shell` | each `runHome*` re-navigates itself to `/#home...` | none (but they share line 192's first `Page.navigate`; with `#library` there it is harmless since they navigate again) |
| `home:shell` (`ui-shots.home.mjs`) | part 1-6 start with the page from line 192 (sidebar + `.card`); part 7 (`:99-101`) boots `/` and waits for `.card` ("the app did not start on the Library") | parts 1-6: the line-192 boot with `#library` gives the sidebar-row part its Library; part 7 is **inverted**: `/` must give `section.home`, no `aside`, no `.card` ever (2.1), and `#library` must give `.card` and `aside`; keep the `#home` check |

One change at `ui-shots.mjs:192` (`#library` for every real-page scenario) and one at `:136` (sidebar) cover the first four rows; the Engineer keeps `scripts/ui-shots.test.mjs` green (`node --test scripts/ui-shots.test.mjs`) if any scenario-list or URL helper is touched.

### 6.3 New ui-shots checks (in `home:shell` or `home:states`)

1. R7 cold start at `/` with the mock library: Home shown, no sidebar, no `.card` ever (the MutationObserver of 2.1), the first tile is the `document.activeElement` and has the focus ring, the hero shows its title, the Play button is enabled.
2. R80: `/#empty`: Home in its Welcome state (`data-state="empty"`), the first button has the focus, no sidebar.
3. R81: at cold start Esc goes to the Library and shows the sidebar; with the "..." menu open the first Esc closes only the menu (existing checks for Esc/B/Enter/click stay; they now start from a cold Home).
4. R8: after Library, Settings and Home, the `localStorage` keys are in the allowlist of 2.2; no key or value holds a view name.

### 6.4 What needs a real machine (not run)

- The first frame in WKWebView (macOS), WebView2 (Windows) and WebKitGTK (Ubuntu): "no Library frame" is proven in headless Chrome only.
- A real empty profile (R80) and a real import dialog followed by the shelf appearing.
- The update pill/toast question (3.1) on a real build; B/A pad at start on a real pad.
- Cold-start timings (section 5) on a real window and a large library.

## 7. Scoped checks for the Tester (process.md: scoped testing, no cargo, no full suite)

1. `node --test ui/src/lib/shellNav.test.js ui/src/lib/homeNav.test.js ui/src/lib/homeFocus.test.js` (plus any test file the Engineer adds for `firstFocus`).
2. `node --test scripts/ui-shots.test.mjs` only if a file in `scripts/` changed (it will have: the boot URLs).
3. `npm run build` (Svelte compile of `App.svelte`, `Home.svelte`, the store).
4. The touched ui-shots scenarios, after the build: `sidebar:expanded` and `sidebar:rail` (rest states), one `*-hover` and one `*-tip-*` state, `sidebar:*-hover-column` (the `#library,collections` boot), `library:menu` and one other `library:*` kind (Remove), two `settings:*` scenarios (for example `settings:display`, `settings:data`), `home:shell`, `home:states` (Welcome/empty) and `home:keys`. The Home scenarios that re-navigate (`open`, `pad`, `many`, `reduced`, `contrast`, `settings`) are not run: they only touch the line-192 boot, which they replace.
5. Read the diff: `view: START_VIEW`, no new `localStorage` or `setItem`, no deep-link handler or start argument (R82 a), `HASH_VIEWS` gains only `library`.
6. Not run by default: `cargo`, `src-tauri`, the whole `npm test`, all ui-shots scenarios (full suite only if the user asks "test all").

## 8. Risks

| # | Risk | P / impact | Handling |
|---|---|---|---|
| 1 | Cold-start focus is on the tab strip, not on the tile or Welcome button (section 4) | certain without the fix / medium (R16, R80 fail; pad users see no ring on a game) | fix in `Home.svelte` + pure `firstFocus`; ui-shots check 1 and 2 |
| 2 | No visible signal for an update available while the user stays on Home (3.1) | certain / medium (adoption, security fixes) | decision A/B/C by the user through the PM |
| 3 | A Library frame flashes in a real webview | low (code path says no) / high (R7 is M) | MutationObserver check in headless Chrome; the Tester looks at a real build; reported as not verified on three webviews |
| 4 | Many ui-shots scenarios time out after the change | certain if the boot URL is not updated / low (loud, easy) | section 6.2; run the touched scenarios |
| 5 | A future change reads a remembered view (for example UI-11 "Start in") | low / medium | UI-11 stays New; it would need its own spec and probably an ADR (a stored key) |
| 6 | First-time users cannot find the sidebar (Q8) | hypothesis / medium | Designer's look; not a TA matter; routes already exist (button, Esc, B, menu, shortcut) |
| 7 | Hero decode at boot costs a frame when a large cover decodes | low / low | budget in section 5; it is off the input path and the gradient is shown first |

## 9. ADR check

No ADR needed, reason: the item changes an in-memory initial value and a development-only URL hash. It adds no stored key (R8, confirmed in 2.2), no backend call, no IPC or file format, no dependency, no platform-specific code. The update-visibility question (3.1) would also need no ADR if the choice is B (a toast uses the existing `toast()` and Toasts component); it would need none for C either unless a setting is stored.

## 10. Honesty note

Nothing was run: no `node --test`, no `npm run build`, no ui-shots, no browser, and above all no real Tauri window (WKWebView, WebView2, WebKitGTK). The findings in sections 2, 3 and 4 come from reading the code; the focus defect in section 4 is derived from the order of `onMount`, `refresh()` and the `hadGames` effect and should be reproduced by the Engineer's check 1/2 before it is fixed (if the reproduction shows the focus already lands correctly, the fix reduces to the unit test). Timings in section 5 are budgets, not measurements.
