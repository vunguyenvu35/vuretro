---
id: SCREEN-PC-QUICKEXIT-1
status: approved-for-build (see `approved`); built, merged to main in 8cb013c on 2026-12-21 (Tester PASS r2); not yet seen on a real quick exit; status updated under DOCREF-DSPEC-1, 2026-12-23
approved: 2026-12-21 by the stakeholder (vuvn): "theo khuyến nghị, duyệt hết" (spec approved; D-5 = A; ADR-007 option A; T = 15 s)
date: 2026-12-21
author-role: designer
sources: >
  docs/01-business-analysis/spec/pc-quickexit.md (approved 2026-12-21; REQ-QEXIT-05, -07, -08, -10, -11, -12, -13, -15; Q-09 given to the Designer);
  docs/06-governance/decisions/CD-025.md (Q-01 = A, Q-02 = A);
  real components read at head 077a178 (not changed): ui/src/components/Toasts.svelte, DownloadBanner.svelte (setup card and BASE-RETRY notice), PlayingBanner.svelte, ui/src/lib/ui.svelte.js (toast), ui/src/lib/api.js (`reveal` -> `reveal_path`, `onGameExited`), ui/src/lib/gameMenu.js ("Show in folder"), ui/src/lib/homeLayout.js (`homeSlotWidth`), ui/src/App.svelte (game-exited listener), src-tauri/src/platform.rs (`reveal`: macOS `open -R`, Windows `explorer /select`, Linux opens the parent folder), ui/src/app.css tokens;
  design rules: docs/03-design/UI.md, docs/03-design/UI-09/screen-spec.md (V67, V104-V106 the Home banner/toast slot, V102b menu limits), docs/03-design/UI-LAUNCHCARD/screen-spec.md (no raw tool output, 350 px card), docs/03-design/BASE-RETRY/screen-spec.md (notice anatomy).
  No reference product was used.
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); spec docs/01-business-analysis/spec/pc-quickexit.md; tech design docs/03-design/PC-QUICKEXIT-1/tech-design.md (TA, written in parallel); mockup.html + mockup/*.png; before/*.png (real UI today)
---
Role: designer

# Screen spec — PC-QUICKEXIT-1 the "closed right after it started" message

**Approved for build, 2026-12-21.** The stakeholder (vuvn): "theo khuyến nghị, duyệt hết". Recorded with it: D-5 = A (on Home, while the card is shown, the first Esc/B closes it and the next goes up to the Library; section 5); ADR-007 option A accepted, so section 9's mapping to the TA's payload names is the contract; T = 15 s, so `runSecs` is 0..14 and section 6 covers every value.

Saved in `docs/03-design/PC-QUICKEXIT-1/`: this spec, `mockup.html` (hand-written), `mockup/<state>.png` (rendered from it by `render-mockup.sh`: Chrome headless; change the HTML and re-run, never edit a PNG), `before/` (the real UI today, made with `node scripts/ui-shots.mjs`, mock data; the mockups draw the new card over these). The real-page screenshots go to `real/` once built (section 8).

## 1. Purpose
When a Windows game started with Play ends by itself within seconds (a quick exit, REQ-QEXIT-01), the person sees one plain message that says so, names the cause when the app knows it (OnlineFix files next to the game, or the Steam-client marker in the log), and shows where the log of that launch is. It is information only: no choice, no setting, Play works at once.

Not a new screen: a message card over the current view, in places floating cards already use (the Playing banner's corner in the Library, the banner/toast slot on Home).

## 2. Q-09 decision: placement, lifetime, dismissal (Designer)

### 2.1 Placement: where the "Playing" banner was
| View | Place | Reason |
|---|---|---|
| Library, Settings, Cores, Controls, Macros, every non-Home view | bottom right: right 20 px, bottom 20 px, width `min(380px, 100vw - 40px)` | It replaces the Playing banner in the same corner, so the eye that just saw "Playing BlazBlue… Stop" finds the explanation in the same place. The corner is over scrollable content only; the bottom left (the setup card's place) would cover the sidebar's Add games, Cores, Controls, Macros and Settings for as long as the message stays. 380 px is the toast stack's width, so a toast that arrives stacks above it in one clean column. |
| Home | the Playing banner / toast slot (UI-09 V67, V104, V105): left = safe x (5vw), bottom = Play top - 24u, width = `--home-slot` (`min(760u, panel left - 24u - safe x)`); it grows upward | Same continuity (the banner was there); never over Play, "…" or the panel, so Play stays visible and usable (REQ-QEXIT-11). On small windows it may cover the title block (as the "…" menu already may, V102b), never the shelf. |

Rejected: (a) a toast: the toast is 4.2 s, and on Home it is one line with an ellipsis and takes no pointer (V105), so the cause, the path and "Show in folder" could not be read or used; (b) a line on the game's detail panel or tile: it would only be seen if that game is selected, it adds a permanent element to every Windows game's view, and Home has no detail panel; (c) a dialog: it blocks, and the spec forbids asking anything; (d) the setup card's place (bottom left): see the table.

### 2.2 Lifetime: stays until the person moves on (no timer)
The message stays until one of these happens, whichever is first:
1. the person presses its X (or Esc / pad B, section 5);
2. any game is started (Play, Resume, double-click, a launch from a menu, of any game and any system): the message goes at the moment the launch is asked for, before the setup card or the Playing banner appears. Reason: the log it points to is replaced by the next launch, so the message is true exactly as long as it is shown;
3. a new quick exit happens: its message replaces this one in place (one message at a time, never two);
4. the app quits (nothing is stored; it is not shown again at the next start, REQ-QEXIT-02).

Why no timer: the OnlineFix message is three sentences plus a path (about 45 words, 15 to 20 s of reading) and offers "Show in folder"; a timer would remove it while it is being read, and there is no notification history to get it back. It costs nothing to keep: it covers no control (2.1) and does not take focus.

### 2.3 One message at a time, and its neighbours
- Two quick-exit messages never show together (2.2 item 3).
- The BASE-RETRY notice (setup card, bottom left), if still visible when the quick-exit message appears, is closed at that moment. Its lasting sign is the game-menu item "Retry Windows components", so nothing is lost.
- Toasts in non-Home views: the stack stays bottom right and sits above the card: the lowest toast's bottom edge is 10 px above the card's top edge (the stack's own gap). Toasts keep their own timers.
- Toasts on Home: they use the same slot (V105). While a toast is on Home the card is hidden (`visibility: hidden`, its box kept) and it is shown again, unchanged, when the toast goes (the same rule as the Playing banner, V106).
- The Playing banner: cannot be on screen at the same time (the banner goes on `game-exited`; the card goes when a game starts).
- Menus, dialogs, the PC wizard: drawn above the card (card z-index 40, as the banners; toasts 120; dialogs above).

### 2.4 Does not block
No scrim, no focus trap, nothing receives focus when it appears (the focus stays where it was, for example on Play, so Enter / pad A starts the game again at once). Play, the shelf, the menus and all other controls work while it is shown (REQ-QEXIT-11; the PLAY-LOCK lock lifts on `game-exited` as today).

## 3. Layout (px)
Designed for 1280x800; also drawn at 720x800 (Library narrow) and 1000x640 (Home compact). Measured in the mockup (Chrome).

### 3.1 Non-Home views (desktop px, not scaled)
```
 +-- 380 ---------------------------------------------+   right 20, bottom 20
 | [!]  BlazBlue Cross Tag Battle closed right    [X] |   chip 30x30, title 13/19 600 --text, X 24x24
 |      after it started                              |
 |      OnlineFix files were found next to the game   |   body 13/19 --text-2 (spans under the X)
 |      (OnlineFix.dll, OnlineFix.ini). This copy ... |
 |      Log (the next launch replaces it) [Show in folder] |  label 12/17 --muted; button 28 high
 |      ~/Library/Application                         |   path 12/17 mono --text, wraps
 |      Support/dev.vuvn.vuretro/logs/native.log      |
 +----------------------------------------------------+
```
- Box: `position: fixed; right: 20px; bottom: 20px; width: min(380px, calc(100vw - 40px)); max-height: calc(100vh - 40px); overflow-y: auto` (only scrolls in a window too short for it), `box-sizing: border-box`, `background: var(--surface)` (opaque; no backdrop blur), `border: 1px solid var(--border)`, `border-radius: 12px`, `padding: 12px 12px 14px 14px`, `box-shadow: 0 8px 28px rgba(0,0,0,.35)` (the banners' shadow), z-index 40.
- Grid: columns `30px | 1fr | 24px`, column gap 12 px. Row 1: icon chip, title, X. Rows 2-4 span columns 2-3 (the text column is the title's left edge to the X's right edge: 310 px at 380).
- Icon chip: 30 x 30, radius 9, fill `color-mix(in srgb, var(--accent) 15%, transparent)`, the warning triangle of `Toasts.svelte` (18 px, stroke 1.6) in `--accent`. The shape plus the title carry the meaning; colour is not the only signal.
- Title: 13 px / 19 px, weight 600, `--text`, `padding-top: 5px` (centred on the chip for one line), wraps, never an ellipsis.
- X: 24 x 24, `margin-top: 3px`, radius 7, `--muted`, glyph "✕" 11 px (the toast's X); hover fill `--text` at 8 %, text `--text`.
- Body: 13 px / 19 px, `--text-2`, 6 px under the title row.
- Log row: 10 px under the body; flex, space-between, gap 8. Label 12 px / 17 px `--muted`. Button "Show in folder": 28 px high, padding 0 12, radius 8, 1 px `--border`, fill `--text` at 8 % (the Stop button of the Playing banner), text 12 px weight 500 `--text`; hover fill 16 %.
- Path: 4 px under the log row, `--font-mono` 12 px / 17 px, `--text`, `overflow-wrap: anywhere`, `user-select: text` (it can be selected and copied).
- Every text element: `min-width: 0; overflow-wrap: anywhere`. No horizontal scroll, no ellipsis anywhere in the card.
- Measured heights: OnlineFix with BBTAG 229 px; generic 178 px; narrow sheet with a 120-character title and a 110-character path 303 px.

### 3.2 Home (scaled by `--u` = `--home-u`, as the Playing banner)
- Box: `left: 5vw; bottom: calc(5vh + 152 * var(--u))` (= Play top - 24u, the banner's rule), `width: var(--home-slot)`, radius 20u, padding 16u 16u 20u 24u, `--surface`, border as `inset 0 0 0 1px var(--border)` (no outer px, as the banner), same shadow, z-index 4 (the banner's Home value).
- Grid: columns `36u | 1fr | 40u`, column gap 12u, row gap 8u.
- Icon chip 36u (radius 10u, triangle 24u). Title 24u / 30u weight 600 `--text`, `padding-top: 3u`, wraps. X 40u square, radius 10u, glyph 18u, `margin-top: -2u`.
- Body 20u / 28u `--text-2`. Log row `margin-top: 4u`: label 20u / 28u `--muted`; button 40u high, padding 0 16u, radius 10u, inset 1 px `--border`, fill `--text` 8 %, text 20u weight 600. Path `--font-mono` 20u / 28u `--text`, `margin-top: -4u`.
- Upper limit: the card's top is at least the bottom of the shelf's selection frame (the fixed 206u ring box of UI-39) + 16u. Its `max-height` is therefore `(Play top - 24u) - (frame bottom + 16u)`; when the content is taller (only at 640x400, 200 % zoom), the card keeps its bottom, the box stops at the limit and `overflow-y: auto` scrolls it.
- Measured: 1280x800 (u 0.70): 532 x 194.5 px, top at 459, so the title block (bottom about 320) is not covered. 1000x640 (u 0.70), 95-character title: 491.2 x 233 px, top at 268.6, which covers the title block (as allowed) and stays 12 px below the limit line (frame bottom about 245 + 11.2).
- Smallest text: 20u = 14 px at u 0.70 (the reading rule's floor, UI.md "One scale number"); body 14 px, title 16.8 px.

## 4. Colours and tokens
Only existing tokens of `ui/src/app.css`; no new colour, no new token. Contrast computed from the token values (WCAG formula), opaque card:

| Use | Token | On `--surface` #0f121a |
|---|---|---|
| title, path, button text | `--text` #e8eaf0 | 15.56:1 |
| body | `--text-2` #c4cad8 (chosen over `--muted` for a five-line text) | 11.40:1 |
| log label, X glyph | `--muted` #8b93a7 | 6.09:1 |
| icon, focus ring | `--accent` #ffb347 | 10.51:1 (ring vs `--bg` 11.05:1) |
| button text on its 8 % fill (#20232b) | `--text` | 13.06:1 |
| card edge | `--border` #1c2130 | 1.17:1, decoration only (the shadow and the fill separate the card) |

Light theme: the app has none (`app.css` `color-scheme: dark`); there is no light state to draw or check. Because the card uses tokens only, a future light theme follows without a change here.

Blur: none. The card is opaque `--surface`, so no blur fallback is needed and weak GPUs pay nothing.

## 5. Keyboard, focus, pointer, pad, screen reader, motion
- Appearing: no focus move (`document.activeElement` unchanged), no sound, no window raised.
- Tab order: the card is in the DOM with the other floating cards (after the page); Tab reaches "Show in folder", then X.
- Focus ring: non-Home views the app's 2 px `--accent` outline (button offset 2 px, X offset 1 px, as the toast's X); Home the Home ring (gap `max(2px, 3u)` `--bg`, then `max(3px, 4u)` `--accent`).
- Esc and pad B: when the card is shown and no menu, dialog, wizard, search field, rename field or the Controls capture is open, Esc or B closes the card and does nothing else. On Home this means the first Esc/B closes the card and the next goes to the Library as today (the card is a layer, B goes up one level; decision D-5 = A, approved 2026-12-21). Esc also closes it when the focus is inside it.
- Pad: the card adds no pad focus stop; A keeps meaning Play. "Show in folder" is a desktop action (it opens Finder); it is reached by pointer and Tab, not by the pad.
- Pointer: X closes. "Show in folder" calls the existing `api.reveal(log)` (`reveal_path`: on macOS it opens Finder with the file selected), and nothing else (REQ-QEXIT-08); the card stays. The card body has no click action; its text can be selected.
- Screen reader: the card is `role="status"` with `aria-live="polite"` (not `alert`: informational), `aria-labelledby` the title; the title and body are read once when it appears. The X has `aria-label="Dismiss"` (the toasts' word). The button's accessible name is its visible text.
- Motion: appears with an opacity fade 0 to 1 in 200 ms ease-out (no slide); goes at once. Under `prefers-reduced-motion: reduce` it appears at once. Input is never blocked or queued by it.

## 6. Final strings (English, exact)
Placeholders: `{title}` the game's library title; `{n}` the run time; `{files}` the file names found.

| # | Where | String |
|---|---|---|
| QX1 | title, every cause | `{title} closed right after it started` (`{title}`: the library title of the game whose path is `game`) |
| QX1b | title when no library game has that path | `The game closed right after it started` |
| QX2 | body, `cause` = `unknown` | `It ran for {n} seconds. No known cause was found; the log below may say more.` |
| QX2b | body, no known cause, `{n}` = 1 | `It ran for 1 second. No known cause was found; the log below may say more.` |
| QX2c | body, no known cause, `runSecs` = 0 | `It ran for less than a second. No known cause was found; the log below may say more.` |
| QX3 | body, `cause` = `onlineFix` | `OnlineFix files were found next to the game ({files}). This copy needs the Windows Steam client running. A release with a built-in Steam emulator runs without it.` |
| QX3b | body, OnlineFix, `files` empty | `OnlineFix files were found next to the game. This copy needs the Windows Steam client running. A release with a built-in Steam emulator runs without it.` |
| QX4 | body, `cause` = `steamClient` (REQ-QEXIT-05) | `It could not reach the Steam client. This copy needs the Windows Steam client running.` |
| QX5 | log label | `Log (the next launch replaces it)` |
| QX6 | log path | `logShown` (home folder as `~`), else `log` |
| QX7 | button | `Show in folder` (the game menu's words for the same command) |
| QX8 | X | `Dismiss` (`aria-label`) |

Rules:
- `{n}`: `runSecs` as sent (whole seconds, rounded down by the backend; 0..14 with the approved T = 15 s): 0 gives QX2c, 1 gives QX2b, 2..14 give QX2 with the number as digits. Any other value (not expected) also gives QX2, so no value leaves the body empty.
- `{files}`: every name the backend sends (exactly as found on disk, sorted; the backend sends at most 4), joined with ", ".
- QX2 does not guess a cause; it says that none was found (REQ-QEXIT-07). QX3 states the files as a fact about the folder (Q-02 = A). No string has a URL, a site, a release group or advice on where to get a copy (REQ-QEXIT-12). QX4 has no emulator sentence: without OnlineFix files the copy may be a bought Steam game that only needs Steam, and suggesting another release would go beyond REQ-QEXIT-12's limit (see section 10).
- No raw tool output ever appears: no Wine or MoltenVK line, no `[S_API FAIL]`, no `c0000409`, no exit code, no hash (REQ-QEXIT-10). The only technical text is the log path.
- `cause` `unknown`, or any value the UI does not know, gives QX2.

## 7. Empty, error and long-content cases
- `quickExit` is `null`, or the payload is `null` or missing: no card (today's behaviour). Native macOS programs, libretro games and the demo never show it (REQ-QEXIT-13; the backend decides, the UI shows only what it is told).
- A launch rejected before the game ran: unchanged error path, no card (REQ-QEXIT-14).
- Long game title: wraps on as many lines as needed, no ellipsis (mockup `library-narrow`: 4 lines). Long or unbreakable path: wraps anywhere (mockup `library-narrow`: 3 lines).
- Narrow window: non-Home width `min(380px, 100vw - 40px)` (380 at 720, 360 at 400, 260 at 300). Home follows `--home-slot` (491.2 at 1000x640).
- Short window: the card scrolls inside (non-Home `max-height: 100vh - 40px`; Home the limit of 3.2).
- "Show in folder" when the file is gone (the person deleted it): `reveal_path` is the existing command, which does nothing visible for a missing file on macOS; no new error text is designed (the file exists while the card shows, REQ-QEXIT-08).

## 8. How it is checked
States with a mockup PNG (`mockup/<file>.png`):

| State (file) | Window | What differs |
|---|---|---|
| library-onlinefix | 1280x800 | OnlineFix cause, BBTAG title (2-line title) |
| library-generic | 1280x800 | no known cause, 4 s |
| library-steam | 1280x800 | Steam-client marker only |
| library-states | 1280x800 | hover on "Show in folder", keyboard focus on X, one toast stacked above |
| library-narrow | 720x800 | long title, long path, three file names (a wrapping test; the backend knows two names today) |
| home | 1280x800, u 0.70 | Home slot, OnlineFix |
| home-compact | 1000x640, u 0.70 | long title; the card covers the title block, stays under the limit line; keyboard focus on "Show in folder" (Home ring) |

Real-page screenshots: the Engineer adds ui-shots scenarios that feed the mock a quick-exit `game-exited` payload (for example `library:quick-exit`, `library:quick-exit-generic`, `home:quick-exit`, run at 1280x800, 1000x640 and 720x800) and saves them under `real/`. Without such a scenario the Look checks below are "unrun" (BASE-RETRY-OBS-3 is the same gap for the BASE-RETRY notice).

### 8.1 Measurable criteria (VQ = visual, quick exit). Tester; headless viewport, `getBoundingClientRect`, `getComputedStyle`. Dark theme only (section 4).
Non-Home (`.qx` = the card):

| ID | State / window | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VQ-1 | Library 1280x800, sidebar expanded and rail | card | window width - `right`; window height - `bottom` | 20; 20 | +/- 1 |
| VQ-2 | Library 1280x800 | card | `width` | 380 | +/- 1 |
| VQ-3 | Library 720x800; 400x800; 300x800 | card | `width` | 380; 360; 260 | +/- 1 |
| VQ-4 | sidebar expanded vs rail, 1280x800 | card | box (left, top, width, height) | identical in both | +/- 1 |
| VQ-5 | Library | card | `border-radius`; `border` width; `background-color`; `backdrop-filter` | 12 px; 1 px `--border`; `--surface` opaque (alpha 1); `none` | exact |
| VQ-6 | Library | icon chip left - card left; chip top - card top | px | 15; 13 (border 1 + padding 14 / 12) | +/- 1 |
| VQ-7 | Library | X right edge to card right edge; X size | px | 13 (1 + 12); 24 x 24 | +/- 1 |
| VQ-8 | Library | title left, body left, log-row left, path left | x | all equal (the text column, chip right + 12) | +/- 1 |
| VQ-9 | Library | body right, log-row right, path right vs X right | x | all equal | +/- 1 |
| VQ-10 | Library | gaps: title row bottom to body top; body bottom to log row top; log row bottom to path top; path bottom to card bottom | px | 6; 10; 4; 15 | +/- 1 |
| VQ-11 | Library | title; body; label; path; button text | font-size / line-height / weight | 13/19/600; 13/19/400; 12/17/400; 12/17 mono; 12/-/500 | exact |
| VQ-12 | Library | "Show in folder" | height; vertical centre vs label's centre | 28; equal | +/- 1 |
| VQ-13 | Library, one toast shown | lowest toast bottom to card top | px | 10 | +/- 1 |
| VQ-14 | Library, one toast | toast and card | left and right edges | equal (same 380 column) | +/- 1 |

Home (`.qh` = the card, `u` = `--home-u`):

| ID | State / window | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VQ-15 | Home 1920x1080, 1280x800, 1000x640 | card | left; bottom | safe x (5 % of width); Play top - 24u | +/- 1 |
| VQ-16 | same | card | width | `--home-slot`: 760 at 1920x1080, 532 at 1280x800, 491.2 at 1000x640 | +/- 1 |
| VQ-17 | same | card | right edge vs panel left | at most panel left - 24u | +1 |
| VQ-18 | same | card | intersection with Play, "…", the panel, the shelf's selection frame, the top bar | none | 0 px |
| VQ-19 | Home 1000x640, 95-character title, OnlineFix | card top | y | at least frame bottom + 16u (11.2) | -1 |
| VQ-20 | Home 1280x800, BBTAG, OnlineFix | card top vs title block (info line) bottom | y | card top > info line bottom (the title block is not covered at this size) | 0 |
| VQ-21 | Home 640x400 (u 0.5), OnlineFix | card | top; `overflow-y`; `scrollHeight > clientHeight` | at least frame bottom + 16u; `auto`; true | -1 |
| VQ-22 | Home 1280x800 | title; body; label; path; button | font-size px | 16.8; 14; 14; 14 mono; 14 (24u, 20u, 20u, 20u, 20u) | +/- 0.1 |
| VQ-23 | Home | icon left - card left; X right - card right | px | 24u; 16u | +/- 1 |
| VQ-24 | Home | "Show in folder"; X | height | 40u; 40u | +/- 1 |
| VQ-25 | Home, a toast shown | card | computed `visibility` while the toast is shown; after it goes | `hidden`; `visible`, box equal to before | exact; +/- 1 |

Both:

| ID | State | Element | Property | Expected | Tolerance |
|---|---|---|---|---|---|
| VQ-26 | every state, 1280x800, 720x800, 1000x640 | title, body, path, label | `scrollWidth - clientWidth` | 0 | 0 |
| VQ-27 | same | every descendant of the card | right edge vs card content-box right | at most equal | 0 |
| VQ-28 | 200-character unbreakable title and path (component test) | title, path | wraps inside (VQ-26, VQ-27 hold); `text-overflow` | not `ellipsis` | exact |
| VQ-29 | all | title/path, body, label/X, icon on `--surface` | contrast ratio | at least 15.5, 11.4, 6.0, 10.5 (section 4) | never below 4.5 (text), 3.0 (icon) |
| VQ-30 | hover | "Show in folder" | background: alpha of `--text` | 0.16 (rest 0.08) | +/- 0.01 |
| VQ-31 | hover, non-Home | X | background; colour | `--text` at alpha 0.08; `--text` | +/- 0.01 |
| VQ-32 | keyboard focus, non-Home | "Show in folder", X | outline | 2 px solid `--accent`; offset 2 px (button), 1 px (X) | exact |
| VQ-33 | keyboard focus, Home | "Show in folder", X | box-shadow ring | gap `max(2px, 3u)` `--bg`, then `max(3px, 4u)` `--accent` | +/- 0.5 |
| VQ-34 | card appears | page | `document.activeElement` | the same element as just before `game-exited` | exact |
| VQ-35 | card shown | the card element | `role`; `aria-live`; X `aria-label` | `status`; `polite`; `Dismiss` | exact |
| VQ-36 | card shown, Play pressed (any game) | card | presence | removed from the DOM before the setup card or Playing banner is rendered | exact |
| VQ-37 | card shown, a second quick-exit payload | cards in the DOM | count; text | exactly one, with the second message's text | exact |
| VQ-38 | card shown, Esc (or pad B) with nothing else open | card; view | presence; current view | card removed; the view unchanged (on Home, still Home; a second Esc goes to the Library) | exact |
| VQ-39 | card shown, 30 s with no input | card | presence | still shown | exact |
| VQ-40 | normal motion | card | appearance | opacity 0 to 1, 200 ms, no transform | +/- 20 ms |
| VQ-41 | `prefers-reduced-motion: reduce` | card | appearance | no animation (`animation-name: none` or no transition) | exact |
| VQ-42 | payload per cause | card | text | QX1 + QX2 / QX3 / QX4 + QX5 + path + QX7 exactly as section 6 | exact |
| VQ-43 | REQ-QEXIT-10 raw-line fixture | card | text | contains none of `[mvk-info]`, `warn:seh`, `err:seh`, `c0000409`, `[S_API FAIL]`, `SteamAPI_Init`; no `http`, no `://` | exact |
| VQ-44 | "Show in folder" pressed | API calls; card | `reveal_path` calls; presence | exactly one `reveal_path` with the payload's `log`; card still shown | exact |
| VQ-45 | BASE-RETRY notice visible when the quick-exit card appears | notice | presence | removed | exact |
| VQ-46 | Play while the card is shown | Play button | enabled; hit test | enabled, not covered (`document.elementFromPoint` at Play's centre is Play or its child) | exact |

## 9. What the page needs from the backend (checked against the TA's contract)
I designed first to an assumed payload `{quick_exit: bool, cause: "onlinefix" | null, files: [names], log_path}` plus three requested fields (run seconds, the game, a `~` path) and a third cause for REQ-QEXIT-05. The TA's tech design (`tech-design.md` section 4, ADR-007 Accepted 2026-12-21) gives all of it under other names; I adopted the TA's names, so this section is now a mapping, not an assumption:

| What the card needs | TA field | Used for | Match |
|---|---|---|---|
| quick exit or not | `quickExit` object or `null` (always present) | card or no card | yes (object instead of a bool) |
| the cause | `cause`: `onlineFix`, `steamClient`, `unknown` | QX3 / QX4 / QX2 | yes (`unknown` instead of `null`) |
| the names found | `files` (as on disk, sorted, at most 4, empty unless `onlineFix`) | `{files}` | yes |
| the log, to reveal | `log` (absolute, exists) | `api.reveal(log)` | yes |
| the log, to show | `logShown` (home as `~`; equal to `log` on Windows or outside home) | QX6 | yes |
| the run time | `runSecs` (integer 0..14, rounded down) | QX2 / QX2b / QX2c | yes; 0 is possible, hence QX2c |
| which game | `game` (the library path given to `launch_game`) | `{title}` by lookup in the library | yes |

Consequences for this spec: the threshold is T = 15 s (D-1, approved by the stakeholder 2026-12-21; nothing in this design depends on the number beyond the `runSecs` range 0..14 that section 6 covers). ADR-007 option A was accepted on 2026-12-21 with these names, so section 6 and VQ-42 stand as written. The UI reads no log and lists no folder itself; the existing listener keeps working (REQ-QEXIT-15).

## 10. Open points
- QX4 (Steam marker only) leaves out the emulator sentence on purpose (section 6). The spec says "same intent, without naming a crack"; I read the intent as "it needs the Steam client". If the BA reads it as requiring the emulator sentence too, the BA tells me and QX4 gets it; no other change.
- Esc / B close the card first on Home (section 5): decided, D-5 = A (stakeholder, 2026-12-21). It changes Home's Esc only while the card is shown (UI-09 V114 otherwise unchanged).
- Not verified: nothing of the real page was rendered with the card (no scenario exists yet); the mockup's fonts are the machine's fallbacks for Inter and JetBrains Mono where those are not installed, so line breaks in the real page may differ by a word; heights in section 3 are from the mockup. Contrast values are computed from the tokens, not measured on screen. No pad or screen reader was tried.

## 11. Known differences (mockup vs real page)
Filled after the merge (2026-12-21, merge 8cb013c, Tester PASS r2 on 90dee83). Sources: the Designer's review `docs/03-design/reports/designer/2026-12-21-review-pc-quickexit-1.md` (real shots in `real/`, `real/1000x640/`, `real/720x800/`), the Tester's report `docs/05-quality/reports/tester/2026-12-21-test-pc-quickexit-1.md` (r1 and r2) and DEF-QEXIT-01 / DEF-QEXIT-02. Before the build, the `before/` shots show what the app did: no message at all after a quick exit (the Playing banner went and nothing replaced it).

Accepted differences (the layout is the one specified; the reason is given for each):

| # | Difference | Reason it is accepted |
|---|---|---|
| D-A | Corner card 216 px high at 1280x800 (OnlineFix), the mockup 229 | The fixture's title ("Mega Man X8") fits on one line; the mockup's BBTAG title takes two (title row = max(chip 30, 5 + 19 x lines), so +13). The measured parts add up to exactly 216. |
| D-B | Fixture text differs from the mockups (title, third file `onlinefix.DLL`, a 109-character path under `~` instead of `/Volumes/...`) | Same geometry rules. At 720x800 the long card is 320 px vs the mockup's 303 because its path wraps on 4 lines and the body on 5. |
| D-C | Glyph shapes and weights differ slightly (path looks lighter, button text a little narrower) | The real page uses the bundled Inter Variable and JetBrains Mono Variable; the mockup fell back to the machine's fonts (section 10). Sizes, line heights and weights match section 3. |
| D-D | Home 1000x640, long case: the card reaches the limit line and scrolls; its last path line is cut at the card's bottom edge | The overflow behaviour 3.2 allows: top 11.8 px below the frame (>= 11.2), bottom at Play top - 24u. Scrollbar visibility not verified (headless Chrome hides scrollbars). Design note, not a defect: if real titles reach this, a bottom fade would be a new design decision. |
| D-E | Home at 720x800 uses u 0.5 (text 10 px, below the 14 px reading floor of 3.2) | The app-wide Home rule below 1000x640 (UI.md "One scale number"); the card follows the page. Not one of this spec's Home states. |
| D-F | A `runSecs` that is not a number gives the body without the run sentence ("No known cause was found; the log below may say more.") | Reading of section 6 "any other value also gives QX2": QX2 cannot be formed without a number, and inventing one would be false. The body is never empty, which was the rule's purpose; the backend never sends such a value. |

Defects found and their outcome:

- **DEF-QEXIT-01 (toasts over the card off Home; the review's D-1): fixed in r2.** When the card is shown off Home, the toast stack is lifted above it (`--qx-lift`), as 2.3 specifies. Measured by the Tester on 90dee83: the lowest toast's bottom is 10.0 px above the card's top at 1280x800, 1000x640 (long card), 720x800, 400 and 300 px wide, with one and with two toasts (the second 10 px above the first); toast and card share the 380 px column (VQ-13, VQ-14). When the card goes, the stack returns to bottom 20 px. On Home the rule of VQ-25 is unchanged (the toast takes the banner slot and the card is hidden with its box kept). New ui-shots scenario: `library:quick-exit:toast`.
- **DEF-QEXIT-02 (Tab order): Designer ruling (a), fixed in r2.** Section 5 stands: Tab reaches "Show in folder", then the X. The X button is the card's last element in the DOM and is drawn in row 1, column 3 of the grid (explicit `grid-row` / `grid-column`), so a screen reader hears title, cause, log, action, then "Dismiss". VQ-42's drawn text therefore ends with "✕". The X's box is unchanged from r1 in all 24 measured cases (Library 24 x 24 at 13 px from the card's right; Home 28 x 28 at u 0.7, 20 x 20 at u 0.5).

Minor, not listed as differences: the text column uses `minmax(0, 1fr)` instead of `1fr` (equivalent, stricter on horizontal overflow, VQ-26/27); `library-quick-exit-esc.png` and `-x.png` are the same image (both end states are the page without the card).

Not yet seen: the card on a real quick exit of a real game in the app window (WKWebView fonts, overlay scrollbars), with a pad or with a screen reader; three or more toasts over a tall card at 1000x640 (generic stack behaviour, not a criterion).
