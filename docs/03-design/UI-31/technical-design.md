---
id: TD-UI-31
status: draft
date: 2026-12-09
author-role: ta
sources: docs/01-business-analysis/spec/ui-09-home.md (R7, R8, R16, R80-R82, sections 14-15, commit 3a20675); docs/01-business-analysis/reports/ba/2026-12-09-ba-UI-31.md; docs/06-governance/decisions/CD-007.md; docs/03-design/UI-09/tech-design.md; docs/03-design/UI-09/screen-spec.md section 16.8 (V127-V138); spec R83-R88 (as the BA has them now; CD-009 and CD-011 are not in this worktree, cited through the screen-spec); ui/src/App.svelte; ui/src/lib/store.svelte.js; ui/src/lib/shellNav.js; ui/src/lib/update.svelte.js; ui/src/lib/mock.js; ui/src/components/Home.svelte, home/HomeEmpty.svelte, Sidebar.svelte; scripts/ui-shots*.mjs; src-tauri/tauri.conf.json
links: UI-31, CD-007, CD-009, CD-011, SPEC-UI-09, TD-UI-09
---
Role: ta

# UI-31 Home is the screen vuretro opens on: technical design

## 0. Summary

- The start-view change is one value (`app.view` initial value). **No ADR needed**: no stored format, API, IPC contract or dependency changes; nothing new is stored (R8); the start view is an in-memory initial value of the Svelte store, and the only new input, a `#library` development hash, is not a contract (R82 a: no deep links, the packaged app has no hash). I read the code to confirm this (section 2).
- Reading the code found **two things the spec does not know**, one of them a real defect for R16/R80 that the one-line change would expose:
  1. **Focus at cold start is wrong today** (section 4): Home takes its first focus in `onMount`, but at cold start Home mounts while `app.loaded` is still false, so the focus lands on the tab strip, not on the first tile (R16) and not on the first Welcome button (R80). It was never reachable before because Home was only opened after load. A small fix in `Home.svelte` is part of this item.
  2. **There was no update toast** (section 3.1): the start-up check only set `update.status`, and the sidebar pill is not mounted on Home. The user decided (CD-009 B, CD-011): one quiet text-only toast on the current screen. Section 3.1 is its technical design (memory, pure helper, one reactive effect, tests).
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

### 3.1 The update toast (CD-009 B, CD-011 Q14a = A and Q14b = A; R83-R88; screen-spec 16.8)

Code facts (read, not run): `checkAtStart()` runs `checkForUpdate({quiet:true})` 4 s after start when `update.auto` is true; it sets `update.status = 'available'` and `update.version` and never called `toast()`. The only other signal is the sidebar pill, not mounted on Home. The user decided: one quiet, text-only toast, `Update {version} available`, on whichever screen is current when the conditions first hold; no action control (so the "Open About" question, R85/Q14b, is closed: About stays reachable by the menu, Settings and the pill). This replaces my earlier options A/B/C. No ADR: it uses the existing `toast()` and `Toasts.svelte` and stores nothing.

**Where the "announced this session" memory lives (Q17).** In memory, at module level, beside `update` in `ui/src/lib/update.svelte.js`:

```js
export const notice = $state({ pending: null, announced: null }); // version found by the START-UP check / version already shown; never stored
```

A module is evaluated once per page load, so the memory survives the unmount of Home, Library and Settings (components) and is lost at restart (R87: accepted, the toast shows again after a restart). No `localStorage`, file or setting is added (the allowlist of 2.2 is unchanged). `checkAtStart` becomes `setTimeout(async () => { await checkForUpdate({ quiet: true }); if (update.status === 'available') notice.pending = update.version; }, 4000)` and is still only scheduled when `update.auto` is true (R86). `pending` is set from this path only: a check the user starts in About or Settings calls `checkForUpdate()` without touching `notice`, so it can never toast (R83); an error or "current" leaves `pending` null. If a manual check is running when the 4 s timer fires, `checkForUpdate` returns early with status `checking`, nothing is pending, no toast: accepted edge case.

**The pure helper** (new file `ui/src/lib/updateNotice.js`, no Svelte, so `node --test` covers R83, R84, R86, R87 and the Designer's conditions):

```js
// -> { announce: boolean, waitMs: number | null }   waitMs: when to ask again (only the Home 1500 ms rule is time-based)
export function shouldAnnounce({
  pending,          // version string found by the start-up check, or null
  announced,        // version string already announced this session, or null
  checkUpdates,     // update.auto
  loaded,           // app.loaded
  view,             // app.view
  homeState,        // 'loading' | 'empty' (Welcome) | 'shelf' | 'empty-tab' | null (Home not mounted)
  firstFocusAgeMs,  // ms since Home's first-tile frame (section 4), or -1 when not yet
  playing,          // !!(app.playing || home.starting): a game is running or starting
  overlayOpen,      // the shellNav.overlayOpen(...) result (menu, confirm, dialog, wizard, capturing, Home search, Home rename)
  otherToast,       // toasts.length > 0
})
export const ANNOUNCE_AFTER_MS = 1500;
export const announceText = (version) => `Update ${version} available`;
```

Rules, in this order: `pending` null, `checkUpdates` false, or `pending === announced` gives `{announce:false, waitMs:null}`; not `loaded` gives false; `view !== 'home'` gives `announce:true` (the Library, Settings and other views need only `loaded`, screen-spec 16.8.1); on Home it needs `homeState` in `shelf` or `empty-tab` (never `loading` or the Welcome `empty`), `!playing`, `!overlayOpen`, `!otherToast`, and `firstFocusAgeMs >= 1500`; when only the age is short it returns `{announce:false, waitMs: 1500 - age}`. Not a "once only" flag but a version compare: the start-up check runs once, so "once per session" and "once per version" are the same in practice; the version compare satisfies the R87 unit case "a different version later is announced again".

The Designer's conditions d and e and the Welcome rule are stricter than R88 (a), (b); they are plain boolean inputs, so if the BA/PM keep R88 as written the Engineer drops those inputs (one line each) with no other change. The helper follows the Designer's recommended option (16.8.4).

**Trigger points: one reactive effect, not four hooks.** All inputs are Svelte state, so a single `$effect` re-evaluates `shouldAnnounce` whenever one changes; this covers every trigger without per-case code: the start-up result (`notice.pending` set), leaving Home early (`app.view` changes, the Home-only conditions no longer apply, so it announces at once on the Library/Settings), the Home conditions becoming true later (`homeStatus.state`, `ctx.open`, `dlg.open`, `home.searchOpen`, `home.renaming`, `toasts.length`), and the game ending (`app.playing` set to null in `App.svelte:38` by `onGameExited`; `home.starting` cleared by Home). It lives in a new non-visual module `ui/src/lib/updateNotice.svelte.js`: `export function startUpdateNotice()` creates an `$effect.root`, returns its stop function; `App.svelte` calls it in `onMount` and calls the stop function in its cleanup (same place as `stopNav`). The effect does: compute the inputs; `const r = shouldAnnounce(...)`; if `r.announce`: `notice.announced = notice.pending; toast(announceText(notice.pending), 'info', 4200)` (explicit kind `info` and 4200 ms = the default, R84 c; never `focus()`); else if `r.waitMs != null`: `const t = setTimeout(() => (recheck += 1), r.waitMs)` and `return () => clearTimeout(t)`. The 1500 ms timer therefore lives in that effect, is cancelled by the effect's cleanup every time any input changes (so it never fires for a stale decision), and is cancelled by `stop()`. `recheck` is a local `$state(0)` the effect reads so the timer's firing re-runs it. No `requestAnimationFrame` and no interval: at idle nothing runs. `announced` is set before `toast()` is called so a re-run cannot double-announce.

**What Home publishes** (nothing here existed): in `ui/src/lib/homeState.svelte.js` add `export const homeStatus = $state({ state: null, firstFocusAt: 0 })`. `Home.svelte` sets `homeStatus.state` from the same expression it already uses for `data-state` (the derived flag in `Home.svelte`, the attribute at its `<section>`: `loading ? 'loading' : noGames ? 'empty' : list.length ? 'shelf' : 'empty-tab'`), sets `homeStatus.firstFocusAt = performance.now()` when the first tile of the shelf gets its first focus after load (the same place as the first-focus fix of section 4; this is the "F1 frame" of V109), and in its `onMount` cleanup resets `state` to null and `firstFocusAt` to 0 (so a Home that is mounted again restarts the 1500 ms wait). The effect computes `firstFocusAgeMs = firstFocusAt ? performance.now() - firstFocusAt : -1`. Home's `overlay` derived (ctx.open || dlg.open || renaming || pcWizard || app.dialog) is not exported; the effect rebuilds the same facts with the existing pure `overlayOpen({ menu: ctx.open, confirm: dlg.open, dialog: !!app.dialog, wizard: !!app.pcWizard, capturing: app.capturing, view: app.view, homeSearch: home.searchOpen, homeRename: !!home.renaming })` from `shellNav.js`, which `escapeBack` already calls, so the two never drift.

**Names the Designer asked to be confirmed** (found in the code):
- When `app.playing` is set: `play()` in `store.svelte.js` sets `app.playing = game.title` (and `app.playingNote`) **after** `await api.launchGame(...)` resolves, i.e. when the process was started, not when its window is up; before that, Home's `home.starting` (a game path; the "Starting" state of R75) is set. It is cleared to `null` by `api.onGameExited` in `App.svelte` (lines 36-40). So "a game is running or starting" is `!!(app.playing || home.starting)`; `app.playing` alone would leave a gap between Play and the process start.
- The Home state flag: there is none as a variable; it is the `data-state` attribute on `<section class="home">` (`loading | empty | shelf | empty-tab`, computed inline in `Home.svelte`). Hence `homeStatus.state` above. `empty` is the Welcome.
- The toast helper: `toast(text, kind = 'info', ms = kind === 'error' ? 8000 : 4200)` in `ui.svelte.js` (keeps at most 4, evicts the oldest); `Toasts.svelte` has `.stack.onhome` (no pointer) and no focus code.
- Other toast on screen: `toasts.length > 0` (`toasts` from `ui.svelte.js`).

Open point, not mine to decide: the Designer's rule "once per session in total" and the BA's R87 "once per found version" are equivalent as built (one start-up check per run), see above.

### 3.2 `view-home` menu event (R82 b)

`handleMenu('view-home')` calls `openHome()`, which assigns `app.view = 'home'`. When Home is already shown this is a same-value write: no re-render, no remount (so R78 focus memory is untouched), no error. `view-library`, `view-recent`, `view-favorites` call the local `library()` helper (sets the view and filter) and work from Home. `find` on Home calls `homeInput.find`, set in Home's `onMount`; Home mounts before `App.svelte`'s `onMount` registers the menu listener (children mount first), so a `find` event at cold start has a target. The native side (`src-tauri/src/menu.rs`) is unchanged; the Rust test that pins `view-home` with `CmdOrCtrl+Shift+H` is not touched and needs no run.

### 3.3 Shortcuts list (spec section 14)

The Shortcuts tab is a static list (`APP_SHORTCUTS` in `controls.js`) inside Settings; it does not depend on the current view and is not drawn "over Home". Its rows stay true when Home is the start screen: "Home screen" (modifier+Shift+H) still returns to Home and "Library" (modifier+1) reaches the Library. Nothing to change. Esc/B (Home to Library, R81 b) is not in the list today (the list is keyboard shortcuts of the menu); adding a row is a Designer/BA wording question, optional, not required by R81. Reaching Settings from Home at start works through the top bar's settings button (`onsettings={() => openSettings()}`, Settings then returns to Home when opened from it, R5).

## 4. Home Welcome (R80) and the first focus (R16, V124)

What the code does. `HomeEmpty.svelte` already is the Welcome state: import ROMs, import folder, add a Windows game, Rescan (when a ROM folder exists) and **"Try the demo" when `demo_available`**, which answers the BA's Q9: it is already offered, as in the Library's Welcome (the Designer decides if it stays).

**Correction (2026-12-09, after the Engineer's report; I misread the old code).** At cold start Home mounts with `app.loaded === false`. The old mount-time `tick()` block did focus the tab strip, but the old `hadGames` effect ran once at mount, evaluated `has = !noGames && !loading = false` and set `hadGames = has = false`; so when the data arrived, `has && !hadGames` fired and `focusTile()` focused tile 0 (R16). With no games `HomeEmpty` focuses its first button in its own `onMount` (R80). So R16 and R80 were **not** broken: my claim that the focus stayed on the tab strip was wrong. What is wrong in the old code is V124: `focusTile()` is unconditional, so a key the user pressed during loading (focus moved into the bar, V66) was taken away when the data arrived. The table below is therefore withdrawn; the contract that follows stays valid and is what the Engineer built.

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
| `shouldAnnounce` (R83, R84, R86, R87, screen-spec 16.8.1): no pending; pending with every Home condition true gives announce; `pending === announced` gives no; a different version gives announce; `checkUpdates` false gives no; not loaded gives no; Home with `homeState` `loading` or `empty` (Welcome) gives no; with `playing`, `overlayOpen` or `otherToast` gives no; with `firstFocusAgeMs` -1 or 1499 gives no and `waitMs` = the remainder (1500 at -1 is not a wait: no timer until the first tile exists, so `waitMs` is null there); at 1500 gives announce; on Library or Settings with `loaded` it announces whatever `homeState`, age, `playing` or `otherToast` say; `announceText('9.9.9') === 'Update 9.9.9 available'` | new file `ui/src/lib/updateNotice.test.js`, added to the `test` script in `package.json` | new |
| the state memory (`notice`), `checkAtStart` setting `pending`, the effect and its timer | none | they need runes; checked by the ui-shots scenario below and by `Read` (the diff has no `localStorage`; `notice.pending` is set only in `checkAtStart`; no `focus()` in the new files) |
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

### 6.3b The update toast: mock backend and scenario `home:update-toast`

- Mock: in `ui/src/lib/mock.js` the handler `check_update` (line 188, returns `null`) answers `{ version: '9.9.9', notes: '' }` when the hash includes `update` (a new dev switch like `empty` or `slow`; the string `update` is in no other switch). Combinable: `#update`, `#update,empty`, `#library,update`, `#settings,update`. `#update` alone has `hash[0] = 'update'`, so `viewFromHash` gives null and the app starts on Home.
- New scenario `home:update-toast` (registered in `scripts/ui-shots.lib.mjs` `listScenarios`, with its case in `scripts/ui-shots.test.mjs`): runs on a fresh page per variant, waits about 7 s because the check starts 4 s after start. Variants and what they assert (screen-spec V127-V138): (1) `/#update` on Home: one node with the text `Update 9.9.9 available`, role `status`, insertion at the check's answer (4000-4800 ms after start) and at least 1400 ms after the first-tile frame (with a fast mock list the two bounds of V129 cannot both be a 1400..1900 window; that window applies to the `lateload6000` variant), slot box (V128), `pointer-events: none`, `document.activeElement` unchanged (V130, V131), gone after 4440 ms +/- 300; (2) navigate Home, Library, Settings, Home for 10 s: no second node (V136); (3) a delayed overview (the mock switch `lateload[ms]`, for example `#lateload6000`; not `slowload`, which contains `slow` and would switch the launch delay, or a CDP network-free `setTimeout` wrapper on the mock `get_overview`): 0 toast nodes while `data-state="loading"` (V129); (4) `/#update,empty`: 0 nodes while the Welcome shows (V138); (5) `/#library,update` and `/#settings,update`: one node, right and bottom 20 px, focus unchanged (V134); (6) automatic check off (`localStorage vuretro.checkUpdates = off` in the boot script): 0 nodes in 6 s on every screen (V136); (7) Esc on Home while the toast shows goes to the Library (V131). The contrast checks V135 and the banner frame V138 are the Designer's/Tester's `Look` on screenshots, not asserted in code. SSR render tests are not needed: `Toasts.svelte` does not change.
- Boot scripts of the scenarios clear `localStorage`, so `update.auto` is true by default there, as in the packaged app.

### 6.4 What needs a real machine (not run)

- The first frame in WKWebView (macOS), WebView2 (Windows) and WebKitGTK (Ubuntu): "no Library frame" is proven in headless Chrome only.
- A real empty profile (R80) and a real import dialog followed by the shelf appearing.
- The update toast on a real build with a real update (the mock answers instantly; the real check can finish late or fail), and whether the toast is seen when vuretro is in the background (Q16); B/A pad at start on a real pad.
- Cold-start timings (section 5) on a real window and a large library.

## 7. Scoped checks for the Tester (process.md: scoped testing, no cargo, no full suite)

1. `node --test ui/src/lib/shellNav.test.js ui/src/lib/homeNav.test.js ui/src/lib/homeFocus.test.js` (plus any test file the Engineer adds for `firstFocus`).
1b. `node --test ui/src/lib/updateNotice.test.js` (new, also in `npm test`'s list).
2. `node --test scripts/ui-shots.test.mjs` only if a file in `scripts/` changed (it will have: the boot URLs).
3. `npm run build` (Svelte compile of `App.svelte`, `Home.svelte`, the store).
4. The touched ui-shots scenarios, after the build: `sidebar:expanded` and `sidebar:rail` (rest states), one `*-hover` and one `*-tip-*` state, `sidebar:*-hover-column` (the `#library,collections` boot), `library:menu` and one other `library:*` kind (Remove), two `settings:*` scenarios (for example `settings:display`, `settings:data`), `home:shell`, `home:states` (Welcome/empty), `home:keys` and the new `home:update-toast` (all variants of 6.3b; about 7 s each because of the 4 s start-up delay). The Home scenarios that re-navigate (`open`, `pad`, `many`, `reduced`, `contrast`, `settings`) are not run: they only touch the line-192 boot, which they replace.
5. Read the diff: `view: START_VIEW`, no new `localStorage` or `setItem` (the `notice` memory is module state), `notice.pending` set only in `checkAtStart`, no `focus()` and no new `fetch`/IPC in the update code (R84 a, R86), the toast raised only through `toast(..., 'info', 4200)`, no deep-link handler or start argument (R82 a), `HASH_VIEWS` gains only `library`.
6. Not run by default: `cargo`, `src-tauri`, the whole `npm test`, all ui-shots scenarios (full suite only if the user asks "test all").

## 8. Risks

| # | Risk | P / impact | Handling |
|---|---|---|---|
| 1 | The data arriving steals a focus the user already moved (V124); R16/R80 themselves already worked (section 4 correction) | certain in the old code / low | `firstFocus` with `movedByUser`; ui-shots checks 1 and 2 |
| 2 | The toast is missed (shown while a game window has the focus, covered by the stack-of-4 eviction, or the user is away) and is never shown again that session (R87, Q16, R88 c) | low-medium / low | accepted by the BA; the pill in the Library and About remain; the toast is not re-raised |
| 2b | Effect re-runs are mistaken for new announcements | low / low (a second toast) | `notice.announced` is set before `toast()`; the helper returns false when `pending === announced`; unit test |
| 2c | Home's first-tile mark (`firstFocusAt`) depends on the cold-start focus fix of section 4; without it the 1500 ms wait never starts on Home (the toast would wait until the user leaves Home) | medium without the fix / low | same Engineer step; ui-shots variant (1) catches it |
| 3 | A Library frame flashes in a real webview | low (code path says no) / high (R7 is M) | MutationObserver check in headless Chrome; the Tester looks at a real build; reported as not verified on three webviews |
| 4 | Many ui-shots scenarios time out after the change | certain if the boot URL is not updated / low (loud, easy) | section 6.2; run the touched scenarios |
| 5 | A future change reads a remembered view (for example UI-11 "Start in") | low / medium | UI-11 stays New; it would need its own spec and probably an ADR (a stored key) |
| 6 | First-time users cannot find the sidebar (Q8) | hypothesis / medium | Designer's look; not a TA matter; routes already exist (button, Esc, B, menu, shortcut) |
| 7 | Hero decode at boot costs a frame when a large cover decodes | low / low | budget in section 5; it is off the input path and the gradient is shown first |

## 9. ADR check

No ADR needed, reason: the item changes an in-memory initial value and a development-only URL hash. It adds no stored key (R8, confirmed in 2.2), no backend call, no IPC or file format, no dependency, no platform-specific code. The update toast (3.1) needs none either: it uses the existing `toast()` and `Toasts.svelte`, the memory is module state that is never stored, no IPC or network call is added (the check already existed), and no setting is added.

## 10. Honesty note

The mock switch `update`, the scenario `home:update-toast` and the timings (1500 ms, 4440 ms) are designed, not run; the claim that a manual check never toasts, that `play()` sets `app.playing` only after `launchGame` resolves, and the circular-import safety of `updateNotice.svelte.js` (it imports `store.svelte.js`, `ui.svelte.js`, `homeState.svelte.js`, `shellNav.js` and `update.svelte.js`; none of them imports it) come from reading the code. `CD-011` is not in this worktree; its content is taken from the Designer's section 16.8 and the coordinator's message. Nothing was run: no `node --test`, no `npm run build`, no ui-shots, no browser, and above all no real Tauri window (WKWebView, WebView2, WebKitGTK). The findings in sections 2, 3 and 4 come from reading the code; the focus defect in section 4 is derived from the order of `onMount`, `refresh()` and the `hadGames` effect and should be reproduced by the Engineer's check 1/2 before it is fixed (if the reproduction shows the focus already lands correctly, the fix reduces to the unit test). Timings in section 5 are budgets, not measurements.
