---
id: SCREEN-UI-40
status: approved-for-build (rev 2, 2026-12-11; stakeholder decision CD-017: Q1 B, Q2 A, Q3 C, Q4 A, Q5 A, all as the PM recommended; the three open points of rev 1 are decided by the Designer, delegated by the stakeholder 2026-12-11, section 11; stakeholder approval of the BA spec and this screen spec recorded 2026-12-11, in his words: "duyệt theo gợi ý của bạn là chuyên gia trong lĩnh vực này" (approve per your expert recommendation)); built, merged to main in 55d0f22 (Tester PASS, headless only; follow-up c1dcf81); status updated under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-11
author-role: designer
sources: the user's request 2026-12-11; docs/06-governance/decisions/CD-017.md; docs/03-design/UI-39/screen-spec.md (scale 0.70, tile 184, selection frame); docs/03-design/UI-09/screen-spec.md (3.2 top bar, the "..." menu rules, R19, R51, V50, V54, D19); ui/src/components/home/TopBar.svelte, ui/src/lib/homeFocus.js, homeShelf.js (read). No reference product is used. Not seen running (mockup only).
links: UI-40 (docs/04-wbs/backlog.md), CD-017, docs/03-design/UI-39/screen-spec.md, docs/03-design/UI-40/mockup.html, docs/03-design/UI-40/mockup/*.png
---
Role: designer

# Screen spec: UI-40 filter Home by system ("System: All" menu button)

Depends on UI-39 (build UI-39 first: all numbers below are at its scale, `u` = 0.70 at 1280x800 and 1000x640).

## 1. What it is (decisions of CD-017)

One button in Home's top bar, "System: All", that opens a menu of the systems that have games. One system or All; remembered for the session only; the system narrows tabs, search and the Continue game together. Nothing else is added to Home.

## 2. Where it sits, and what it costs

Top bar order, left to right: Back, separator, tabs (or the search field), **System button**, Search, Settings, clock. The button is the first item of the right group, 8u from the Search button. Reason: it is a tool that narrows the list, next to search; the tabs stay a plain row of lists; and when the search field replaces the tabs the button stays visible (the user must always see the active filter).

Room (arithmetic from measured boxes of the mockup at `u` 0.70; the mockup uses system fonts, so widths are +/- 3 px): the bar is 900 px wide at 1000x640 and 1152 px at 1280x800. Without the button the fixed items take 745 px at 1000x640 with four tabs, leaving 155 px; "System: All" is 134 px, so it fits with 21 px to spare (8u = 5.6 px needed between items). At 1280x800 about 400 px are free: every case fits. Nothing is removed, shrunk or moved: the button takes only free space between the tabs and Search.

Worst case, stated honestly: 1000x640, four tabs (the "Recently added" tab is present whenever a game has an added date, so this is the usual case) and the chosen system "PC (Windows)": the button needs 159 px and 150 px are free, so its label is shortened by about 9 px with an ellipsis (the end of "PC (Windows)" is cut). The full name is in the accessible name, in the menu and in the info line under the title. The tabs and the right group never shrink; only the button does (minimum width 96u = 67 px).

Not shown: when fewer than two systems have games (empty library, Welcome state, or a single system) the button is not drawn, because a filter with one choice is clutter. The bar is then exactly today's bar. If the chosen system loses its last game, the filter returns to All by itself.

## 3. The button

| Property | Value |
|---|---|
| Box | height 56u (39.2 px), pill radius 28u, padding left 20u right 12u, gap 8u between the label and the chevron, chevron 24u; vertically centred in the bar; width follows the label, at most 340u (238 px, then ellipsis on the value), at least 96u |
| Label when All | "System: All": "System:" weight 500 colour `--text-2`, "All" weight 700 `--text`; font 24u (16.8 px at the desktop windows) |
| Label when a system is chosen | the system's name only, weight 700 `--text` (decided, 11.2: the prefix is dropped; name exactly as in the sidebar: "PC (Windows)", "Neo Geo"). The accessible name is always "System: <value>" (11.2) |
| Rest | transparent, a 2 px inset outline `rgba(232,234,240,.46)` (`max(2px, 2u)`) so it reads as a button and not as a tab; label colours above |
| Chosen (filter on) | the same outline plus fill `rgba(232,234,240,.14)`, so a filtered Home is visible at a glance and not only by text |
| Hover | fill `rgba(232,234,240,.14)`, text `--text` |
| Pressed | scale 0.96, fill `.24` (the pill rule of the top bar) |
| Focus (keyboard, pad) | the standard ring: dark gap `max(2px, 3u)` then `max(3px, 4u)` `#ffb347` (V50), 7u outside the box |
| Open | fill `rgba(232,234,240,.24)`, chevron rotated 180 degrees, `aria-expanded` true |

The chosen state is carried by text (the name), fill and outline, never colour alone. The tab strip's own selected style (bold, fill, accent underline) is not reused, so a chosen system cannot be mistaken for a selected tab.

## 4. The menu

| Property | Value |
|---|---|
| Position | a drop-down under the button: top = bar bottom + 8u, right edge = the button's right edge, kept inside the safe margins (left edge at least `sx`); the bar stays at full brightness, a veil `rgba(9,11,16,.55)` covers the window from the bar bottom down |
| Box | width 400u (280 px), padding 8u, radius 20u, `--surface-2` with the 1 px `--border` and the same shadow as the "..." menu; maximum height = from its top to the window bottom minus `sy`; longer lists scroll with the thin scrollbar of the "..." menu |
| Rows | height 56u (39.2 px), padding 0 16u, gap 12u, radius 12u. Content: system icon 24u (its system colour, decoration only), name 24u, count 20u `--text-2` right aligned (`game_count`; cheap, it is already in the overview), then a 24u check mark slot at the far right |
| Content | row "All" (count = the total) then a 1 px separator (margin 6u 12u), then one row per system that is enabled and has at least one game, named as in the sidebar's Systems group and in its order (the mockup sorts A-Z only to illustrate). No empty or switched-off systems (CD-017 Q5 A) |
| Selected row | check mark and weight 700 and fill `rgba(232,234,240,.14)`: three cues, not colour |
| Hover row | fill `rgba(232,234,240,.14)` |
| Focus row | ring with a `--surface-2` gap (same ring as the "..." menu rows) |
| Appear / close | 160 ms fade and 8 px rise, closes instantly (as the "..." menu, V54); none under reduced motion |

## 5. Behaviour

| Topic | Rule |
|---|---|
| Combination (Q4 A) | the list on the shelf is games of the chosen system, in the chosen tab, matching the search text: all three together. Continue: the first Games tile ("Continue" chip, Resume) is the most recently played game of the chosen system; the hero, info and panel follow the current game as always |
| Tab set | does not depend on the system: the tabs, including "Recently added", are the same with any system, so nothing in the bar moves when the system changes; a tab with no games for the system shows its empty message (11.1) |
| Memory (Q3 C) | kept while the app runs (leaving Home for the Library and coming back keeps it); a restart shows All; nothing is stored |
| Choosing | A / Enter / click on a row: the menu closes, the shelf list is replaced at once (no slide of the strip, 0 ms), the hero cross-fades 200 ms as for any game change; the tab and the search text stay |
| Current game after a change | the current game stays when it is in the new list (`keepFocus` by path); otherwise the first tile of the new list; the per-tab tile memory is reset by a system change. The UI-39 selection frame does not move or change (it is fixed at the slot) |
| Empty result | the shelf is replaced by the app's existing empty message in the same place (top = bar bottom + 40u), with the chosen system's name (as on the button) added to the title; the second line is the existing one. Exact strings in 11.1. The button stays. Focus rule (one, no jumps): focus stays on the control the user just used. After choosing a row in the menu the focus is on the button (also when the list is empty, so the user can reopen the menu and undo with no extra move; the message is not interactive); after a tab change it is on the selected tab (D19) |
| Search | the field replaces the tabs as today; the button stays in the bar and keeps its state; Esc closes the menu first, then the search |
| Counts | a count is the number of games of that system in the library, not of the tab or the search |

## 6. Keyboard, mouse and gamepad

- Focus order in the top bar, one step per Left/Right, no wrap: Back, tabs, **System**, Search, Settings. The button follows the tabs, so the tab positions the focus code remembers (`tabIndex`) do not change; the top bar zone gets one more stop when the button is shown. Down from the button goes to the shelf as from any top-bar item, Up from the shelf returns to the selected tab (existing rule), so the button is reached by Right from the last tab.
- A / Enter / Space / click on the button opens the menu; focus goes to the row of the current value (All when All). Up / Down move one row, no wrap; Home / End first and last row; Left and Right do nothing inside the menu. A / Enter chooses. B / Esc closes with no change and the focus is on the button (R19). Tab closes with no change and the focus goes to the next bar item (Search); Shift+Tab to the previous bar item (the last tab), as if the menu had not been open. A click on the veil closes it and is swallowed (it does not also press what is under it).
- While the menu is open the shelf does not move (R51), a drag cannot start (the UI-39 drag cancel rule for an open menu applies), wheel and shelf keys are ignored.
- B / Esc with the menu closed keeps the existing meaning (search closes first, else the Library).
- Mouse: hover as in 3, one click opens, a click on a row chooses.
- Pad hints at the bottom show "A Select" while the menu is open (as the "..." menu).

## 7. Mockup

`docs/03-design/UI-40/mockup.html` (derived from the UI-09 mockup, at the UI-39 scale: floor 0.70, tile 184, dimmed neighbours, the fixed frame; made-up games only) and `mockup/*.png`. Built the way the UI-09 PNGs are (HTML rendered by headless Chrome). `scripts/ui-shots.mjs` only accepts a fixed list of state names for mockups, so the PNGs were rendered by running headless Chrome directly on `mockup.html#<state>` at the size in the file name; the page was not changed by hand after rendering. The mockup sorts the systems A-Z; the real list follows the sidebar. Window 1280x800 unless the name says 1000x640:

| PNG | State |
|---|---|
| sys-closed-1280, sys-closed-1000x640 | rest, "System: All", focus on the shelf |
| sys-focus-1280 | pad focus on the button |
| sys-hover-1280 | pointer on the button |
| sys-open-1280, sys-open-hover-1280 | menu open on All; a hovered row |
| sys-filtered-1280, sys-filtered-focus-1280 | Neo Geo chosen (filled button, two games) and focused |
| sys-filtered-open-1280, -1000x640 | menu open, Neo Geo checked and focused |
| sys-worst-1000x640, sys-worst-open-1000x640 | 1000x640, four tabs, "PC (Windows)" chosen (the tight case; the mockup does not yet shrink the label, the real button must) |
| sys-empty-1280 | Favorites + Neo Geo, no result |
| sys-search-1280, sys-search-none-1280 | search with a system chosen; no match |

## 8. Measurable criteria (dark only; windows 1280x800 and 1000x640, `u` 0.70, +/- 1 px unless stated; widths +/- 3 px because of fonts)

- **VS1** DOM and visual order in the top bar: Back, tabs (or field), System button, Search, Settings, clock. The button's right edge is 8u (5.6) left of the Search button's left edge; the Search field state: the button's box is the same as with the tabs.
- **VS2** Button box: height 39.2, vertically centred on the bar centre, radius 28u, padding 14 left and 8.4 right, label to chevron gap 5.6, chevron 16.8; font 16.8 (+/- 0.3). Width: "System: All" 134, "Neo Geo" 113, "PC (Windows)" 159 (+/- 3); never over 238 or under 67.
- **VS3** Text by state (rule 11.2): All gives "System: All" (prefix 500 `--text-2`, "All" 700 `--text`); a system gives only its name (700). The accessible name is "System: <value>" in both.
- **VS4** States: rest has a 2 px outline at `rgba(232,234,240,.46)` and no fill; chosen adds fill `rgba(232,234,240,.14)`; hover fill .14; open fill .24 and chevron rotated 180 degrees; focus ring gap `max(2px,3u)` and ring `max(3px,4u)` `#ffb347` (V50). The tab strip's accent underline never appears on the button.
- **VS5** No collision at every window of at least 1000x640 and every case: last tab right edge to button left edge at least 8u (5.6); the tab and Search boxes are identical with and without the button except for the tabs' position (unchanged) and the Search group being 8u further from the tabs. Cut rule, conditional: when the full text fits next to the tabs the label is not cut and has no `title` (real page, Inter font: "PC (Windows)" is 161.5 px at 1000x640 with four tabs, 26.5 px to spare, so no cut and no `title`); when it does not fit the value is cut with "…" down to the minimum width 67 px and the button has a `title` with the full value. The cut path is exercised at 640x400 ("PC …", `title` set, button about 67 px; below the app minimum window, a stress case); the Tester also checks that at 1000x640 there is no `title` and no ellipsis.
- **VS6** Safe margins: the button, menu and veil edge obey V2 and V4 (menu left edge at least `sx` - 1, menu right edge at most the window width - `sx` + 1).
- **VS7** Menu box: width 280, right edge = the button's right edge, top = bar bottom + 5.6, radius 14, padding 5.6; bottom at most `H` - `sy`; veil from the bar bottom to the window bottom, bar unveiled (brightness of the bar background samples equal open and closed).
- **VS8** Rows: height 39.2 and pitch 39.2; the separator is 1 px with 4.2 px above and below, between "All" and the first system; the count is 14 px `--text-2` and right aligned at the same x in every row; the check mark is in the same column in every row.
- **VS9** Content: first row "All" with the total = the sum of the other rows' counts (not the library's raw game count; they differ only when a switched-off system has games); then exactly the systems with at least one game and enabled, named exactly as in the sidebar's Systems group and in its order; counts equal the sidebar's counts; no switched-off or empty system; the selected row has a check mark, weight 700 and fill .14.
- **VS10** Open focus: the ring is on the selected row; Down moves one row, no wrap; End goes to the last row; B closes with no change and the ring is on the button; A on a row changes the filter, closes and puts the ring on the button, whether the new list is empty or not (`document.activeElement` is the System button); Tab / Shift+Tab close the menu and move the focus to the next / previous bar item.
- **VS11** After a change: the tab is the same; the search text is the same; the shelf list is the intersection (check with three games of two systems in the Favorites tab); the strip has no slide transition for the replacement and the hero cross-fade lasts 200 ms (+/- 20); the UI-39 frame box and position are unchanged (VF12); the caption equals the current game, which is the previous one when still listed, else the first tile.
- **VS12** Continue: with a system chosen, the "Continue" chip is on the most recently played game of that system (first Games tile); with All it is the global one.
- **VS13** Empty result: the existing message sits in its place (top = bar bottom + 28 px), the button is shown and keeps its state, no shelf tiles; the focus is on the System button when the empty list came from choosing a system (VS10), and on the selected tab when it came from a tab change; never on the message or lost to the body, no blank band.
- **VS14** Hidden: with fewer than two systems having games, there is no button and the bar boxes equal the UI-39 bar. If the chosen system loses its last game, the label returns to "System: All" at once.
- **VS15** Memory: Home to Library to Home keeps the system; after an app restart it is All; no file or `localStorage` key is written for it.
- **VS16** Contrast (a PNG sample, or arithmetic where stated): label `--text-2` on the top scrim at least 4.5:1; the value `--text` at least 4.5:1; the outline against the pixels next to it at least 3:1 (arithmetic: 4.1:1 on `--bg`, 3.4:1 on the lightest allowed scrimmed artwork); row text and count on `--surface-2` at least 4.5:1 (arithmetic about 10:1); system icons at least 3:1 on `--surface-2`.
- **VS17** Motion: menu fade 160 ms (+/- 20) and 8 px rise; none under `prefers-reduced-motion`; the chevron rotation is instant under reduced motion; only `transform` and `opacity` animate.
- **VS18** Both a keyboard-only run (Tab, arrows, Enter, Esc) and a pad run (D-pad, A, B) can open the menu, choose a system and return to All without the mouse.

Sizes: values in px above are at `u` 0.70 (1280x800 and 1000x640). At any other window multiply the design values by `u` (VF17): at 1920x1080 (`u` 1.000) the button is 56 high, "System: All" about 191 wide, "Neo Geo" 161, "PC (Windows)" 227, the menu 400 wide, rows 56 high. The Tester checks the three sizes 1000x640, 1280x800, 1920x1080 (11.3).

States to check per window: closed (All), closed (chosen), hover, focus, pressed, open (focused on All, on a chosen system, hovered row), empty result, search open, tight case (1000x640, four tabs, "PC (Windows)").

## 9. Accessibility

Button: `aria-haspopup="menu"`, `aria-expanded`, accessible name "System: <value>". Menu: `role="menu"`, rows `role="menuitemradio"` with `aria-checked`. The chosen state is text plus fill plus outline plus check mark in the menu, never colour alone. Focus is trapped in the menu while open and returns to the button on close. Contrast values in VS16.

## 11. Decided by the Designer, delegated by the stakeholder 2026-12-11

### 11.1 Empty-result wording (checked against `emptyMessage` in `ui/src/components/Home.svelte`)
Existing strings: Favorites "No favorites yet" / "Open the “…” menu on a game and choose Add to favorites."; Recent "Nothing played yet" / "Games you start show up here."; Recently added "Nothing new in the last 7 days" (no second line); search "No games match" / "Nothing in <tab> has “<text>” in its name. Esc clears the search."; fallback "No games to show". With a system chosen (`<S>` = the button's value, as in the sidebar) the title says where it is empty; the second line is the existing one, so no new sentence except for the Games tab and search:

| Case | Title | Second line |
|---|---|---|
| Favorites | No favorites in `<S>` | Open the “…” menu on a game and choose Add to favorites. (unchanged) |
| Recent | Nothing played in `<S>` yet | Games you start show up here. (unchanged) |
| Recently added | Nothing new in `<S>` in the last 7 days | none (unchanged) |
| Games (reachable only when the system has no games left, then the filter returns to All; kept as a safety net) | No games in `<S>` | Choose All in the System menu to see every game. |
| Search, any tab | No games match (unchanged) | Nothing in `<tab>` for `<S>` has “`<text>`” in its name. Esc clears the search. |

With All, every string is exactly today's. The first four titles are one line at 40u up to about 40 characters; a longer title ends with an ellipsis (the full text is the message's accessible name).

### 11.2 Label rule (prefix, truncation, accessible name)
- All: visible text "System: All". A system chosen: visible text is only its name (decided: yes, the prefix is dropped). Reason: width at 1000x640 (section 2), and the filled button, the chevron and the menu already say it is a system control.
- Accessible name (the button's `aria-label`) is always "System: " plus the full value ("System: All", "System: Neo Geo"), so a screen reader says the same words as the sighted label shows when All, and says the missing prefix when a system is chosen. It is never shortened.
- Truncation: the button is the only flexible item of the bar (flex-shrink 1, minimum width 96u, maximum 340u); when the label does not fit, the value is cut at the end with an ellipsis; the "System:" prefix of the All state is never cut (All needs 134 px and always fits). A `title` with the full name is set only while the value is truncated. The tabs and the right group never shrink.

### 11.3 Window sizes
The window size is unknown and will not be given, so the design covers the whole range 1000x640 to 1920x1080 and above by the one scale rule of UI-39 (`u`, 0.70 floor). Criteria values are given at 1280x800 and 1000x640 (`u` 0.70), and as the multiple of `u` for any other size; the Tester checks 1000x640 (the tight case), 1280x800 and 1920x1080. Sizes in between follow the same formula; below 1000x640 (640x400, the 200 % zoom case) the layout order is unchanged and the button obeys the same rules (VS5, and the label may be truncated further to its minimum width).

## 10. Not verified

Not seen running in the app (mockup only); text widths measured with system fonts, not Inter; the shortened label in the tight case is not drawn in the mockup; the real list order and names come from `overview.systems` and are not shown by the mockup data; the strings in 11.1 are the Designer's, delegated by the stakeholder; they are text only and the BA may reword them without changing a layout.
