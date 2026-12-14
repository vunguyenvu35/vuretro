---
id: HANDOFF-UI-40-r1
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/01-business-analysis/spec/ui-40-home-system-filter.md (REQ-UI40-01..29), docs/03-design/UI-40/screen-spec.md (VS1-VS18, section 11), docs/06-governance/decisions/CD-017.md, docs/03-design/UI-39/screen-spec.md (rev 7)
links: UI-40 (docs/04-wbs/backlog.md)
---
Role: engineer

# Handoff: UI-40 Home system filter (r1)
- Branch: `ui-40-home-system-filter` (worktree `.claude/worktrees/eng-ui40`, from main 5fe60ba), head = the last commit of `git log main..HEAD`. Not pushed, not merged. Red-test commit then code commit per step.
- Environment: macOS, Node of the repo, headless Google Chrome started by `scripts/ui-shots.mjs`. UI only: no Rust, no stored format, no IPC, no dependency, no backend call. No TA design for UI-40; technical choices are in section 1 and none touches the architecture.

## 1. Done
| Part | What | Where |
|---|---|---|
| Pure rules | `systemChoices` (enabled, `game_count > 0`, order of `overview.systems`), `systemMenuRows` (All with the total, then one per choice), `showSystemControl` (2 or more), `validSystem` (stale choice, off, no games, fewer than 2 systems: null), `systemButton` (visible text, accessible name), `homeEmptyMessage` (the strings of 11.1; with no system exactly today's), `menuMove` (no wrap), `indexAfterSystemChange` | `ui/src/lib/homeSystem.js` (+ `homeSystem.test.js`) |
| Shelf | `homeShelf(overview, tab, query, now, system = null)`: a 5th argument passed to `visibleGames({ system })`; null gives today's lists | `ui/src/lib/homeShelf.js` |
| State | `home.system` (id or null) and `home.systemOpen`, in memory only; not `app.system` | `homeState.svelte.js` |
| Button | `data-system` pill, first item of the right group (a sibling before `.right`), `aria-haspopup`, `aria-expanded`, `aria-label` "System: <value>", prefix dropped when a system is chosen, 2 px outline as `::before`, fill when chosen/open, chevron turns 180, label ellipsis with `title` only while cut, the only shrinking item (shrink weight 100000 against the tab strip's 1, min 96u, max 340u), 8u clear of the tabs | `home/TopBar.svelte` |
| Menu | `SystemMenu.svelte`: radio rows with icon, name, count, check slot; separator after All; veil from the bar bottom down, a transparent layer over the bar so a click on the button closes it; keys Up/Down/Home/End (no wrap), Left/Right nothing, Esc closes, Tab closes and moves to the next (Shift+Tab previous) bar item; pad Up/Down through `step`; 160 ms fade and 8 px rise (none under reduced motion) | `home/SystemMenu.svelte` |
| Wiring | `system` derived from `validSystem` (a stale choice is forgotten silently once loaded); `homeShelf` gets it everywhere (shelf, first-open lists, tab change); `chooseSystem`: current game stays if listed else first tile, per-tab memory reset, tab and search text kept, no strip slide (`still` prop on the shelf for one frame), focus back on the button; `home.systemOpen` counts as an overlay (root inert, shelf locked, no drag), and in `overlayOpen` so Esc/B never leaves Home with the menu open; pad hint "A Select" while open; empty messages from `homeEmptyMessage` | `Home.svelte`, `home/Shelf.svelte`, `shellNav.js`, `store.svelte.js` |
| Mock | `#home,onesys` (Neo Geo only); on `#home` each system's `game_count` is what its games say (was stale) | `ui/src/lib/mock.js` |
| ui-shots | scenario `home:system` (+ judges `homeSystemBarProblems`, `homeSystemMenuProblems` with unit tests); `home:open` expects the new bar items (R41 amended); `homeBarProblems` strip check tolerates 1 px of rounding; helpers of `ui-shots.home.mjs` exported | `scripts/ui-shots.system.mjs`, `ui-shots.lib.mjs`, `ui-shots.home.mjs`, `ui-shots.mjs`, `ui-shots.test.mjs` |

Technical choices (smallest sensible, none architectural): the menu is a new small component, not the "..." `ContextMenu` (it has no radio rows, counts, veil under the bar or anchor under a bar button); the choice is a field of the existing `home` state; the "show control" and "valid choice" functions are pure and in a new lib file.

## 2. Build, run, check
```
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-ui40    # node_modules is a git-ignored symlink to the main checkout's
npm test            # 519 tests
npm run build
node scripts/ui-shots.mjs --item UI-40 --out /tmp/ui40 --size 1280x800 home:system home:open home:keys home:states home:pad home:reduced home:many home:contrast home:shell home:shell:rail home:settings home:menu-bottom home:drag
UI_SHOTS_SYSTEM_SHOTS=/tmp/ui40/shots node scripts/ui-shots.mjs --item UI-40 --out /tmp/ui40 --size 1000x640 home:system   # also writes a picture of each state; sizes 1000x640, 1280x800, 1920x1080
```
Pictures of the real page, all three sizes (33 files, 14 MB, so not committed): `/private/tmp/claude-501/s/470997086627/scratchpad/ui40-final/` (closed, focus, open, filtered, filtered-open, empty, search-none, memory, worst, narrowest). Regenerate with the command above.

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| `npm test` | run: 519 pass, 0 fail (was 489 on main) |
| `npm run build` | run: ok; the only warnings are the old a11y ones of Sidebar, ContextMenu, Select, none from UI-40 files |
| `home:system` at 1280x800, 1000x640, 1920x1080 | run: ok at all three |
| `home:open` and `home:keys` at 1000x640 and 1920x1080 | run: ok |
| `home:open keys states pad reduced many contrast shell shell:rail settings menu-bottom drag` at 1280x800 | run: ok (home:open needed its expected bar items updated, see 4) |
| cargo fmt, clippy, cargo test | skipped: no Rust change (CD-006) |
| svelte-check | not run |

What `home:system` measures with the real page and real events: bar order and boxes (VS1, 2, 3, 5) with "System: All" at the three windows, rest outline and no fill (VS4), `aria-haspopup/expanded`; the open menu (VS6-VS9: width 400u, right edge, top, radius, padding, rows 56u, separator, counts and check in one column, names, counts and order against the mock, one checked row, veil from the bar bottom, focus on the current row), animation 0.16 s; keyboard only: Right x4 from Games reaches the button, Enter, Up/Down/Home/End/Left/Right in the menu, shelf behind does not move, Esc closes with the focus on the button, End + Enter chooses; chosen state (text, aria name, fill, tabs unchanged, 2 tiles, "Continue" on Sample Tycoon, focus on the button); the menu with the check on the chosen row; Favorites + PC, Recent + PC, Recently added + PC empty messages; search with a system (strings, button kept, Esc order menu, text, field); typed text kept when the system changes; PlayStation (never played: no Continue), Neo Geo (Continue = Sample Shooter); Library and back keeps the choice and `localStorage` keys are unchanged; no button with one system (and the old bar judge passes at three windows) or with an empty library; fake pad: D-pad to the button, A opens, Down, Right does nothing, B closes with no change, A chooses, A on All; pad hint "A Select B Back".

## 4. Spec gaps, contradictions (expected values not changed)
1. VS5 / spec 2 say that at 1000x640 with four tabs and "PC (Windows)" the label is cut to at most 150 px. In the real page (Inter font, tab padding 16u under 1280 px) it is not cut: 161.5 px wide, 26.5 px to spare. The judge therefore requires the cut and the `title` only when the text does not fit; the cut path is exercised at 640x400 (67 px, ellipsis "PC ...", title set). The Designer's arithmetic used system fonts. No value of the spec was changed.
2. VS5 asks the tab and Search boxes to be identical with and without the button. At 640x400 with "System: All" the tab strip is 298.6 px, as the natural width, and the button is 66.9 px (not at 96u = 48 px). `scrollWidth` 299 versus `clientWidth` 298 is a rounding of two API values, so the old `homeBarProblems` strip check (`!==`) failed at 640x400; it now accepts a difference of 1 px (documented in the judge). Below the app's minimum window (1000x640 in `tauri.conf.json`).
3. Tab key in the menu: the spec says "Tab closes with no change and moves on". Implemented as: closes, and the focus goes to the next bar item (Search); Shift+Tab to the previous (the tab). Looked at only through the code path; not in a scenario.
4. VS10 (focus on the button after a choice) and VS13 (focus on the selected tab on an empty result) overlap when the choice itself gives an empty list (a tab with no game for the system): I follow VS10, the button, which is a visible control (REQ-UI40-21). Arriving at an empty list by changing the tab still lands on the selected tab (existing rule).
5. REQ-UI40-02 / VS9: the "All" count is the sum of the listed systems' `game_count`, not `overview.games.length` (they differ only when a disabled system has games).
6. `docs/03-design/UI-39/screen-spec.md` drag rule for an open menu: the shelf is `locked` while the menu is open, so a press cannot start a drag; no scenario drags with the menu open.

## 5. Not done, not verified, risks
- Not verified: the real app (`tauri dev`) was not run; real Retina and non-Retina screens, Windows, Linux; a real gamepad (only a fake `navigator.getGamepads` in headless Chrome); VoiceOver or any screen reader (roles and names read from the DOM only); `forced-colors`; the 1000-game timing of REQ-UI40-28 (no number was measured; the code adds one filter to the existing pure function and no backend call).
- Not run in a scenario: the silent reset when the chosen system loses its last game or is switched off (REQ-UI40-14, 16, VS14 second half): covered by the unit test of `validSystem` and by reading the `$effect` in Home; the mock cannot remove a game. The Tester should do it by hand (import then remove, or switch the system off in Cores & BIOS).
- Not measured: contrast numbers of VS16 (no sampled PNG, no arithmetic redone); the hero cross-fade 200 ms and "no strip slide" timing (VS11: `still` removes the track transition for one frame; not timed); pressed state and hover colours (CSS read only); reduced-motion menu (`@media` rule read only).
- Behaviour to know: a click on the System button while its menu is open closes it (the transparent layer over the bar; from the code, not run in a scenario: no scenario clicks the layer or a row with the mouse, only the button); other bar controls are not clickable while it is open.
- Risks: the strip shrink weight (1 against 100000) means that below about 590 px of window width the strip is the next thing to shrink after the button reached 96u, as before; the strip can then scroll as in 15.1.
- Out of scope, logged for the PM: the `Library` search opened by the pad does not carry the Home system (accepted by REQ-UI40-26).
- Files I did not edit: the spec, the screen spec, the mockup, ADRs, the BA's `ui-09-home.md` (R41 already amended).
