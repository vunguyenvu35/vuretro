---
id: SPEC-UI-40
status: approved (2026-12-11, by the stakeholder vuvn, in his own words: "duyệt theo gợi ý của bạn là chuyên gia trong lĩnh vực này" (approve per your expert recommendation), in answer to "do you approve the UI-40 spec (BA spec and Designer screen spec)?"; content is revision 2, unchanged; built: merged to main 55d0f22 on 2026-12-14 per the backlog row UI-40, not Done until the user looks at it on a real screen)
date: 2026-12-23
author-role: ba
sources: DOCREF-SPECFIX-1 of 2026-12-23 (BA: status note and proposed priorities only; no requirement changed); docs/03-design/UI-40/screen-spec.md (rev 2, approved-for-build, section 11: Designer's decisions delegated by the stakeholder 2026-12-11); CD-017 (answered by the user on 2026-12-11, recorded in the file: Q1 = B, Q2 = A, Q3 = C, Q4 = A, Q5 = A); the user's delegation of this spec's Q-01 and Q-02 to the team's recommendation (2026-12-11); docs/04-wbs/backlog.md (UI-40); ui/src/lib/homeShelf.js, ui/src/lib/library.js (visibleGames, heroFor), ui/src/lib/layout.js (filterSystems), ui/src/components/Home.svelte, ui/src/components/Sidebar.svelte, ui/src/lib/store.svelte.js; docs/01-business-analysis/spec/ui-09-home.md (R10, R15, R21, R41-R43, R47-R51, R62, R78, R79)
links: UI-40 and UI-39 (docs/04-wbs/backlog.md), docs/06-governance/decisions/CD-017.md, docs/06-governance/decisions/CD-016.md, docs/01-business-analysis/spec/ui-09-home.md, docs/01-business-analysis/spec/ui-09-home-shelf-drag.md
---
# Home: filter the shelf by system (UI-40)

Requirement ids are `REQ-UI40-NN`. "Unit" = a `node:test` test of a pure function in `ui/src/lib`. "Look" = a person looks at the running app (Tester). "Read" = a reviewer reads the diff. Items not confirmed would be marked `hypothesis` with a question id (Q-NN, section 5) and how they were sourced; at revision 2 (2026-12-11) all questions are closed and there are none.

**Where this spec lives.** It is a new file, not an extension of `ui-09-home.md`. Reason (observation of the repo): that file is already at revision 10 and 486 lines, and the repo's practice for a later change to Home is a separate spec that points back (`ui-09-home-shelf-drag.md` for UI-32). Two rows of the UI-09 spec are touched by this item: R10 (the shelf function gets one more input) and R41 (the top bar "holds exactly these items", see REQ-UI40-20). The BA owns `spec/` (process.md, file ownership) and added a pointer to R10 and the full amendment of R41 on 2026-12-11 (placement settled by the Designer).

## 1. Problem and goal

The user wants to narrow Home to one kind of game, for example only PC (Windows) or only Neo Geo (request of 2026-12-11). The Library can already do this through its sidebar; Home cannot. Goal: from Home, with mouse, keyboard or gamepad alone, choose one system and see only its games on every tab, in the search and in the Continue entry; go back to all systems in one choice.

## 2. What the code does today (observation, read 2026-12-11)

- The Library filters by one system: `app.system` (a system id or null), set in `Sidebar.svelte` (`go(filter, system)`), applied by `visibleGames(overview, { system })` (`library.js:146-147`).
- `visibleGames` already hides games of systems with `enabled === false`. The Library's hero ("Continue playing") is `heroFor`, the most recently played game within the view, so it follows the system.
- Home has no system input: `homeShelf(overview, tab, query, now)` calls `visibleGames(overview, { filter, query })`. Tabs: Games, Recent, Favorites, plus Recently added only when some game has `added_at` (`homeTabs`).
- Home's "Continue" is the marker on the first tile of the Games tab (`markerFor`: only when that game has `last_played > 0` and is not blocked), plus the Play / Resume button for the focused game. The Games order is last played first, so the first tile is the most recently played game of the list shown.
- Home keeps session memory (`home.tab`, `home.query`, `home.memory`) in `homeState.svelte.js`; the query is cleared each time Home opens. Nothing of Home is stored (UI-09-R8 rule for the start screen).
- The sidebar lists systems from `overview.systems` in their given order, by default including systems with 0 games (an optional "only with games" switch, off by default) and including disabled systems (dimmed). Home has no sidebar (UI-09-R3).
- A game's `system` is an id; for Windows games it is `windows`, shown as "PC (Windows)". `overview.systems[]` = `{id, name, enabled, game_count, ...}`.

## 3. Requirements

Source "CD-017 Qn" = the user's decision as relayed by the PM; "BA" = derived from the code or good practice and open to review.

### 3.1 The control and the list

| ID | Requirement | Source | Criterion |
|---|---|---|---|
| REQ-UI40-01 | Home has one control, a menu button. Its visible text is "System: All" when no system is chosen, and only the system's name (for example "PC (Windows)") when one is; the prefix is dropped then. Its accessible name is always "System: <value>" ("System: All", "System: Neo Geo"), never shortened. When the name does not fit, the visible value ends with an ellipsis and a `title` with the full name is set only while truncated. | CD-017 Q1 = B; Designer screen spec 11.2 | Look: no choice: "System: All"; after choosing PC (Windows) the button reads "PC (Windows)". Read: the accessible name is "System: PC (Windows)". Look at 1000x640 with four tabs and "PC (Windows)": the value is cut with an ellipsis, tabs and right group are not. |
| REQ-UI40-02 | The menu offers "All" first (with the total number of games), a separator, then one row per system that has games, named exactly as the sidebar names them (`overview.systems[].name`, for example "PC (Windows)", "Neo Geo"), in the order of `overview.systems` (the order the sidebar uses). A system is listed only if it is enabled (`enabled !== false`) and `game_count > 0`. A system with no games or switched off is not listed. Each row shows the system's `game_count` (the number of games of that system in the library, not of the tab or the search), equal to the sidebar's count. | CD-017 Q5 = A; observation of `Sidebar.svelte`, `visibleGames`; Designer screen spec 4, 5 (Q-08) | Unit: a pure function of the overview returns the list; cases: system with 0 games, disabled system with games, two enabled systems with games, order equal to `overview.systems`. Look: names equal the sidebar's names for the same overview. |
| REQ-UI40-03 | One system at a time. Choosing an entry replaces the previous choice; choosing "All" clears it; choosing the entry already chosen closes the menu and changes nothing. No multi-select. | CD-017 Q2 = A | Look: choose PC, then Neo Geo: only Neo Geo is active. Unit: the state holds a single id or null. |
| REQ-UI40-04 | The current choice is marked in the menu by more than colour (text or a check mark). | BA (UI-09-R60: information never by colour alone) | Look: the chosen entry carries a non-colour mark. |

### 3.2 What the filter does

| ID | Requirement | Source | Criterion |
|---|---|---|---|
| REQ-UI40-05 | With a system chosen, every list Home builds contains only games whose `system` equals it: the shelf on each tab (Games, Recent, Favorites, Recently added), the search results, and the Continue entry (REQ-UI40-08). The visibility rule is the Library's (`visibleGames`), so games of disabled systems stay hidden. | CD-017 Q4 = A; observation | Unit: `homeShelf` with a `system` argument returns, for each of the four tabs, exactly the games of the unfiltered result whose `system` matches, in the same relative order. |
| REQ-UI40-06 | Combination with the tabs: tab and system are two independent narrowings applied together (a game must satisfy both). The order inside a tab is the existing one (UI-09-R10, R79); the system does not change it. | CD-017 Q4 = A; BA | Unit: for the pairs (tab x system) the result equals the tab's result filtered by system. Look: Favorites + Neo Geo shows only favourite Neo Geo games. |
| REQ-UI40-07 | Combination with search: both apply together (a game must match the typed text and the system). Changing the system keeps the typed text; clearing the text keeps the system. | CD-017 Q4 = A; BA | Unit: `homeShelf` with query and system returns the intersection. Look: type "mar", choose a system, the text stays and the list narrows; clear the text, the system stays. |
| REQ-UI40-08 | Continue: with a system chosen, the game that carries the "Continue" marker (first tile of Games) and is shown first is the most recently played game of that system. If no game of the system has ever been played, no tile carries "Continue"; the Play button for the focused game behaves as in UI-09-R32. A game of another system is never offered as Continue while a system is chosen. | CD-017 Q4 = A; observation of `markerFor` and the Games order | Unit: with games played in two systems, filtering by each gives that system's latest game first; with none played in the system, `markerFor(first, true)` is null for the first tile. Look: same on the running app. |
| REQ-UI40-09 | With no system chosen ("System: All"), every list Home builds is identical to today's, for every tab and query (non-regression). | BA | Unit: the existing `homeShelf` tests pass unchanged; a new test compares `homeShelf(ov, tab, q)` with and without a null `system` for all tabs. |
| REQ-UI40-10 | The hero, title block, info block, progress panel and "..." menu follow the focused game of the filtered list, with no change to how they work (UI-09 R22-R40). Nothing of the system filter appears in them. | BA | Look: with a system chosen, focus moves along the filtered shelf; hero, title and panel always show the focused game. |
| REQ-UI40-11 | Decided (Designer, delegated by the stakeholder, 2026-12-11; former Q-03): the set of tabs does not depend on the system. The "Recently added" tab shows whenever it would without a system, and a tab with no games for the system shows its empty message (REQ-UI40-17). | Designer screen spec 5, 11.1 | Unit: `homeTabs` is unchanged by the system. Look: with a system chosen the same tabs are present. |

### 3.3 Memory and reset

| ID | Requirement | Source | Criterion |
|---|---|---|---|
| REQ-UI40-12 | The choice is kept for the session: leaving Home (Library, Settings, a game) and coming back, in the same run of the app, shows the same choice. It is reset to "All" at every launch. | CD-017 Q3 = C | Look: choose a system, go to Library, return to Home: same system. Quit and start: "System: All". |
| REQ-UI40-13 | The choice is stored nowhere: not in `localStorage`, not in backend settings, not in a backup; no new preference key. | CD-017 Q3 = C; UI-09-R8 (same rule for the start screen) | Read: the diff has no storage or `api` call for it; the choice lives in the in-memory Home state only. |

### 3.4 When the data changes

| ID | Requirement | Source | Criterion |
|---|---|---|---|
| REQ-UI40-14 | Decided (stakeholder, 2026-12-11, delegated to the team's recommendation; former Q-02): if the chosen system stops being a valid choice (it has no games left, or it is switched off), Home treats the choice as "All": the shelf shows all games, the label reads "System: All", and the old choice is forgotten (it does not come back if the system gets games or is switched on again). Home is never left showing a blank shelf because of a stale choice. The reset is silent (no toast, no dialog). | stakeholder, 2026-12-11, delegated to the team's recommendation | Unit: a pure function (overview, chosen id) returns the chosen id if it is in the REQ-UI40-02 list, else null. Look: with PC chosen, remove its last game (or switch it off in Cores & BIOS), return to Home: all games shown, label "System: All". |
| REQ-UI40-15 | A game added to the chosen system appears on the shelf as the shelf already updates (UI-09-R15); a game added to another system does not. If the added game is the first of a system, that system appears in the menu. | BA | Unit: `homeShelf` and the REQ-UI40-02 function on an overview before and after. Look: import a game of the chosen system while on Home or after returning. |
| REQ-UI40-16 | A game removed from the chosen system leaves the shelf and the focus follows UI-09-R15 (same game if present, else its neighbour). When it was the last game of the system, REQ-UI40-14 applies. A system with no games left disappears from the menu. | BA | Look: remove a game from the chosen system with others left: neighbour focused, no error. Unit: as REQ-UI40-14. |

### 3.5 Empty states

| ID | Requirement | Source | Criterion |
|---|---|---|---|
| REQ-UI40-17 | With a system chosen, an empty result is never a blank shelf. The existing empty message is kept in its place, with the chosen system's name `<S>` (as on the button) in the title; the second line is the existing one. Expected wording (Designer screen spec 11.1; text only, the BA may reword it without changing a layout): Favorites: "No favorites in `<S>`" / "Open the “…” menu on a game and choose Add to favorites."; Recent: "Nothing played in `<S>` yet" / "Games you start show up here."; Recently added: "Nothing new in `<S>` in the last 7 days" (no second line); Games (a safety net, reachable only when the system has no games, REQ-UI40-14): "No games in `<S>`" / "Choose All in the System menu to see every game."; search on any tab: "No games match" / "Nothing in `<tab>` for `<S>` has “`<text>`” in its name. Esc clears the search." With "All" every string is exactly today's. The button stays, and the focus is on the selected tab (UI-09-R21, D19). | backlog UI-40 criterion 5; UI-09-R35, R43; Designer screen spec 5, 11.1 (former Q-05) | Look: each of the five cases with a system chosen shows these strings; with All the strings are unchanged. A key press puts the focus on a visible control; no blank band. |
| REQ-UI40-18 | The Welcome state (no games at all, UI-09-R35/R80) is unchanged; the system control is not shown there (REQ-UI40-19). | BA | Look: an empty library shows Welcome and no system control. |
| REQ-UI40-19 | Decided (Designer, delegated by the stakeholder, 2026-12-11; former Q-04; reverses the BA's earlier "keep shown"): the control is not drawn when fewer than two systems have games (empty library, Welcome state, or a single system); the top bar is then exactly the bar without this item. If the chosen system loses its last game, or the library falls to fewer than two systems, the filter returns to All at once (REQ-UI40-14). | Designer screen spec 2, VS14 | Look: a library with one system, and an empty one: no button, bar boxes equal the bar without the item. With two systems the button is shown. Unit: a pure function (overview) returns whether the control is shown (two or more entries in the REQ-UI40-02 list). |

### 3.6 Placement, focus and input

| ID | Requirement | Source | Criterion |
|---|---|---|---|
| REQ-UI40-20 | Decided (Designer, delegated by the stakeholder, 2026-12-11; former Q-07): the control is the first item of the top bar's right group, before Search. Top bar order, left to right: Back, separator, tabs (or the search field), System button, Search, Settings, clock. When the search field replaces the tabs the button stays visible. The tabs and the right group never shrink; only the button's label shortens (REQ-UI40-01). It adds no other control and no network request. UI-09-R41 is amended accordingly (done in `ui-09-home.md`). Size, colours and states are in `docs/03-design/UI-40/screen-spec.md` (VS1-VS5). | Designer screen spec 2, 3, VS1, VS5; UI-09-R41 | Look: the order above at 1000x640, 1280x800 and 1920x1080; the button never overlaps or clips the tabs, Search, Settings or the clock; with the search open the button is still there with its state. |
| REQ-UI40-21 | Focus stays valid. When the system changes, the focused tile is a game that is in the new list; if the list is empty, the focus is on a visible control (UI-09-R21). The remembered game per tab (UI-09-R78) is never a game outside the filtered list: a remembered game that is not in the list falls back by the rule of `keepFocus` (neighbour). Decided (Designer, delegated by the stakeholder, 2026-12-11; former Q-06): after a system change the current game stays when it is in the new list (by path, `keepFocus`); otherwise the first tile of the new list; the per-tab remembered tile (UI-09-R78) is reset by a system change; the tab and the search text stay. The "pinned selection" of UI-39 is not redesigned here: this item only requires that the filtered list feeds the same focus logic and breaks no UI-39 rule. | UI-09-R15, R21, R78; Designer screen spec 5, VS11; CD-016 (UI-39, in progress, not read in detail) | Unit: `keepFocus` and `restoreFocus` with a filtered list never return an index outside it, and -1 only for an empty list; after a system change the index is the current game's if listed, else 0, and the per-tab memory is empty. Look: change the system with focus on the shelf, on a tab, and in the search; each leaves a visible focus. |
| REQ-UI40-22 | Keyboard alone: the control is reachable by Tab and by the arrow moves of the existing focus map, opens with Enter or Space, the arrows move in the menu, Enter chooses, Esc closes and returns the focus to the control (UI-09-R19). While the menu is open the shelf behind does not act on keys (UI-09-R51). The exact keys are the Designer's. | UI-09-R47, R62; BA | Look: do the whole flow (open, choose a system, go back to All) with no mouse and no pad. |
| REQ-UI40-23 | Gamepad alone: the control is reachable by the D-pad or stick, A opens and chooses, B closes the menu (and with the menu closed behaves as UI-09-R4). The existing moves of `gamepadNav.js` are not changed (UI-09-R46). The exact controls are the Designer's. | UI-09-R46, R48, R62 | Look: the same flow with a pad alone. Read: `gamepadNav.test.js` unchanged and green. |
| REQ-UI40-24 | Mouse: click opens the menu, click on an entry chooses, click outside or Esc closes. | UI-09-R49; BA | Look: with the mouse. |
| REQ-UI40-25 | The button has `aria-haspopup="menu"`, `aria-expanded` and the accessible name "System: <value>" (REQ-UI40-01, also when the visible prefix is dropped). The menu has role `menu`; each row has role `menuitemradio` with `aria-checked` (true for the current one), its name is the system name (or "All"). Focus is held in the menu while it is open and returns to the button on close. The chosen state is never colour alone. | UI-09-R59; Designer screen spec 9, 11.2 | Read: the accessibility tree lists these names and roles. VoiceOver not run by the BA. |

### 3.7 Relation to the Library's sidebar filter

| ID | Requirement | Source | Criterion |
|---|---|---|---|
| REQ-UI40-26 | Decided (stakeholder, 2026-12-11, delegated to the team's recommendation; former Q-01): the Home choice and the Library's `app.system` are independent. Choosing on Home does not change `app.system`, choosing in the sidebar does not change Home's choice, and each screen keeps its own. This is what the code does today, because Home does not read `app.system`. The pad's search icon opens the Library's search (UI-09-R43), which does not carry Home's system; this is accepted. | stakeholder, 2026-12-11, delegated to the team's recommendation; observation of the code | Look: choose Neo Geo on the sidebar, open Home: "System: All"; choose PC on Home, go to the Library: the Library still shows Neo Geo. Read: Home's state is not `app.system`. |

### 3.8 Non-regression, performance, tests

| ID | Requirement | Source | Criterion |
|---|---|---|---|
| REQ-UI40-27 | The Library is unchanged: `visibleGames` returns the same lists for the same arguments, `heroFor` and the sidebar's system filter behave as before. Home's other behaviour (tabs, search, drag, focus memory, Play, UI-39) is unchanged when no system is chosen. | BA | Unit: the existing `library.test.js`, `homeShelf` tests and sidebar/layout tests pass unchanged. Read: the diff of `library.js` only adds, if anything. |
| REQ-UI40-28 | Choosing a system causes no backend call and no network request, and with 1000 games the shelf updates without a visible hitch (same bar as UI-09-R54/R57; the number is the TA's). | UI-09-R23, R54 | Read: no new `api` call. Measure: with 1000 games, choose a system, input to next paint within the TA's number. |
| REQ-UI40-29 | Tests expected (spec, tests and code land together): (a) Unit, extend `homeShelf.test.js`: system x tab x query, null system equals today, Continue after filter (REQ-UI40-05..09); (b) Unit, the menu-list function and the validity function (REQ-UI40-02, 14, 15, 16); (c) Unit, `keepFocus` / `restoreFocus` on filtered lists (REQ-UI40-21); (d) component or Look tests of the control with mouse, keyboard and gamepad (REQ-UI40-22..24); (e) Look at 1000x640 (the tight case), 1280x800 and 1920x1080 (REQ-UI40-01, 19, 20), with the strings of REQ-UI40-17; (f) `npm run build`. Per CD-006 only the UI checks of the touched files run. | process.md (CD-006) | The Tester lists each as run (result) or skipped (reason). |

### 3.9 Proposed priority (awaiting stakeholder)
Added 2026-12-23 (DOCREF-SPECFIX-1). This spec had no M/S/C priority. The BA's proposal only; not decided, and the approval of 2026-12-11 is not changed by it.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-UI40-01..26 | M | The user's request and CD-017's answers: one control, one system, filter on every tab, search and Continue, empty states, focus, mouse, keyboard and gamepad, top-bar placement |
| REQ-UI40-27 | M | No regression of the Library or of Home with no system chosen |
| REQ-UI40-28 | M | No backend call; same performance bar as UI-09 |
| REQ-UI40-29 | M | Tests land with the change (process) |

## 4. Why the architecture does not change

The item adds one input (`system`) to a pure function that already exists, one more value in the in-memory Home state, one control in `ui/`, and uses data that already comes from the backend (`GameInfo.system`, `overview.systems`). No new backend command, no stored setting, no new module boundary, no new dependency, nothing about Wine, renderers or games is read or written. The SAD (`ARCHITECTURE.md`) therefore needs no change and no ADR; the TA confirms this in the tech design. The domain expert was not consulted: no rule about Wine, macOS or games is involved; the only game-domain fact used (Windows games are the system `windows`, shown as "PC (Windows)") comes from `mock.js` and `crates/core` `SystemView` and is not changed.

## 5. Open questions

| ID | Question | For | Why it matters | Recommendation (opinion) |
|---|---|---|---|---|
| Q-01 | CLOSED 2026-12-11 (stakeholder, delegated to the team's recommendation): independent from the Library's sidebar filter, as today (REQ-UI40-26). | | | |
| Q-02 | CLOSED 2026-12-11 (stakeholder, delegated to the team's recommendation): reset to "All" silently when the chosen system has no games or is switched off (REQ-UI40-14). | | | |
| Q-03 | CLOSED 2026-12-11 (decided by the Designer, delegated by the stakeholder): the tab set does not depend on the system (REQ-UI40-11). | | | |
| Q-04 | CLOSED 2026-12-11 (same): the control is hidden when fewer than two systems have games (REQ-UI40-19). | | | |
| Q-05 | CLOSED 2026-12-11 (same): existing empty messages are kept with the system name in the title (REQ-UI40-17). | | | |
| Q-06 | CLOSED 2026-12-11 (same): the current game stays if listed, else the first tile; per-tab tile memory reset (REQ-UI40-21). | | | |
| Q-07 | CLOSED 2026-12-11 (same): first item of the top bar's right group, before Search; UI-09-R41 amended (REQ-UI40-20). | | | |
| Q-08 | CLOSED 2026-12-11 (same): menu rows show the game count (REQ-UI40-02). | | | |

No question is open. Nothing in this spec is marked `hypothesis` any more.

## 6. What was not verified

- CD-017's answers were re-read on disk on 2026-12-11 (section 4, "Answer", recorded by the PM; Q1 = B, Q2 = A, Q3 = C, Q4 = A, Q5 = A) and agree with this spec. The file's header `status` still says `draft (open)`; that is the PM's to update. The user's delegation of Q-01 and Q-02 is known from the coordinator's message and is not recorded in a decision file; the PM may want to add it to CD-017.
- UI-39 (CD-016) design files are new and uncommitted; they were not read, so REQ-UI40-21 states a requirement only.
- No behaviour was run in the app: all of section 2 is from reading the code. How `game_count` treats games of a disabled system was not checked in `crates/core`; REQ-UI40-02 relies on `enabled` and `game_count > 0` together, so it holds either way.
- No licence-restricted reference source was used; nothing was copied or translated (CD-004 not triggered).
