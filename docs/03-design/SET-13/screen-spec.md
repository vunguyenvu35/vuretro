---
id: SCREEN-SET-13
status: built (merged to main in 2ea5b59 on 2026-12-07, Tester PASS r1, static); the screen spec was written after the build; approval of this screen spec not recorded; the REQ-SET-04 gap of 8.1 is open (DOCREF-DEC-SET04-1); status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-07
author-role: designer
sources: docs/01-business-analysis/spec/settings-layout.md (SPEC-SET-13, approved); ui/src/components/Settings.svelte, ScopeBar.svelte, Backup.svelte, Storage.svelte; ui/src/app.css; the real page rendered by scripts/ui-shots.mjs
links: SET-13, DES-16 (docs/04-wbs/backlog.md); mockup.html; mockup/*.png; real/*.png
---
Role: designer

# Screen spec — SET-13 Settings in six tabs

> **Adopted by the Designer, 2026-12-23 (DOCREF-DSPEC-1).** Written by the Engineer on 2026-12-07 under DES-16, before the Designer role owned screen specs (front matter was `author-role: engineer`). Reviewed against `docs/03-design/templates/screen-spec.md`: front matter, sections 1 to 8, the mockup (`mockup.html`, `mockup/<tab>.png`) and the real shots (`real/<tab>.png`) are present. Added on adoption: the `Role:` line, this note and section 7b (measurable criteria, proposed, awaiting stakeholder approval), plus 8.8 (where section 3 and the built CSS differ). Not changed: REQ-SET-04 and its open decision (8.1, DOCREF-DEC-SET04-1).

Written after SET-13 was built (the first use of the design gate, DES-16), so it describes the page the spec asks for and records where the built page differs (section 8). Mockup: `mockup.html` rendered to `mockup/<tab>.png`; real page: `real/<tab>.png`, both 1280 x 800, regenerate with the commands in section 7.

## 1. Purpose
The Settings page is where a person sets how games look, play and sound (Display, Gameplay, Sound: with an "Applies to" scope), manages the data of vuretro (Data: backup, restore, export, disk space), reads the shortcuts (Shortcuts) and finds About and Support (Help). Each kind of thing has one tab; none is long without need.

## 2. States
| State (file) | When | What differs |
|---|---|---|
| `display` | the default and the first tab | scope bar, 320 px preview, 8 rows (window size 1x-6x, smooth motion, full screen, whole-number scaling, smooth when enlarged, CRT, LCD, Scale2x), "Reset Display to defaults" |
| `gameplay` | tab 2 | scope bar, 7 rows (pause on blur, rewind, fast-forward speed, sound while fast-forwarding, carry on, insert a coin, vibration), reset |
| `sound` | tab 3 | scope bar, 2 rows (game sound, volume), reset |
| `data` | tab 4 | no scope bar, no Saved pill, no reset; blocks "Backup and export" and "Disk space" |
| `shortcuts` | tab 5 | three read-only lists, no scope bar |
| `help` | tab 6 | two rows: About, Support |
| `data-system-scope` (real only) | a system is chosen in "Applies to" on Gameplay, then Data is opened | must look exactly like `data` (REQ-SET-16) |

Not drawn (the Tester checks them on the real page): a system or game chosen in the scope bar (the editor replaces the rows), Saved pill visible for 1.8 s after a change, the disk list while measuring, the 720 px window.

## 3. Layout (px), window 1280 x 800
- Sidebar 224 wide (unchanged). Page = the rest (1056). Page padding 32 left and right; content column max 860, centred (x 322 to 1182 at this size).
- Top block (does not scroll): padding-top 40; heading "Settings" 28 px / weight 600 (Space Grotesk); subtitle 14 px muted, 8 below the heading; "Saved" pill top right of the column (13 px, radius 999, padding 6 x 12).
- Tab strip: 22 below the subtitle; 1 px bottom border `--border`; each tab padding 10 16 12, 14 px weight 600; gap 2; **a 22 px extra gap before Data** separates game tabs (left) from app tabs (right). Chosen tab: accent text and a 2 px accent bar (inset 10 each side, on the border line). Strip height about 40.
- Scroller (scrolls; the strip stays): padding 0 32 64; panel area starts 22 below the strip.
- Scope bar: 10 14 padding, radius 12, `--surface` with 1 px `--border`, label "APPLIES TO" 12 px uppercase, select min 230 wide, 36 high, hint 12 px `--faint`; 20 below.
- Card: `--surface`, 1 px `--border`, radius 16, shadow 0 12 32 rgba(0,0,0,.25). Row: padding 18 22, gap 16, 1 px divider; icon tile 36 x 36 radius 10; title 14 px 600; description 13 px muted, line height 1.45; control on the right (switch 52 x 28; segmented control: 6 padding, radius 12; buttons 36 high, radius 8).
- Display preview: 320 high, monitor with 10 px bezel, size label pill under it.
- Group heading (Data, Shortcuts): 12 px uppercase, letter spacing .1em, muted, 36 above (0 for the first), 10 below.
- Reset link: right aligned under the card, 16 above, 13 px muted, dashed underline.
- Height budget at 1280 x 800: scroller viewport = 628 (800 - 172 top block).

```
 Settings                                                  [v Saved]
 Choose how games look. Applies the next time you start a game.
 (Display)  Gameplay  Sound   |  Data  Shortcuts  Help      <- strip, fixed
 ------------------------------------------------------------
 APPLIES TO [ All games v ]  hint                            <- scroller
 +----------------------------------------------------------+
 |  preview 320 px                                          |
 |  [icon] Window size ........................ [1x..6x]    |
 |  [icon] Smooth motion ............................ (o)   |
 +----------------------------------------------------------+
                                  Reset Display to defaults
```

## 4. Colours and tokens
`--bg` page, `--surface` cards and scope bar, `--surface-2` buttons and tracks, `--border` dividers and outlines, `--text` titles, `--muted` descriptions, inactive tabs and group headings, `--faint` the scope hint, `--accent` chosen tab, primary buttons, switches on, chosen segment, focus ring, `--ok` the Saved pill, `--brand-magenta` the picture-look tiles. No new colour. Fonts: `--font-body` (Inter), `--font-head` (Space Grotesk) for the heading, `--font-mono` for sizes and keys.

## 5. Keyboard, focus, pointer
- The strip is a `tablist`; only the chosen tab is in the Tab order. Left/Right move the focus with wrap-around, Home/End to the ends; the focus alone does not open a tab; Enter or Space chooses it. Focus ring: 2 px accent, inset.
- Choosing a tab: the content goes to its top, the focus stays on the tab.
- Shortcuts panel is focusable (it holds no controls) so the keyboard can scroll it.
- Gamepad: D-pad left/right along the strip, down into the tab, A presses.
- Opening Settings (tile or Cmd/Ctrl+,) shows the remembered tab (`vuretro.settingsTab`).

## 6. Empty, error and long-content cases
- Game tabs wait for the settings to load; Data, Shortcuts and Help do not wait (REQ-SET-16).
- Data: the disk list grows with the user's data and is the only content allowed to grow; a failed measurement shows the Storage block's own message (unchanged).
- Long game or system names in the scope select are cut with an ellipsis inside the 230+ px control (Select component).
- 720 px wide window: the strip scrolls sideways without a scrollbar and the focused tab scrolls into view; the content column shrinks (REQ-SET-06). Not drawn; to be checked with `--size 720x800`.

## 7. How it is checked
Make the screenshots (`npm run build` first): `node scripts/ui-shots.mjs --item SET-13` and `node scripts/ui-shots.mjs --item SET-13 mockup:docs/03-design/SET-13/mockup.html`. The script prints, per tab, whether the content scrolls at the window size. Compare `real/<tab>.png` with `mockup/<tab>.png`:
- L1 display: strip with six tabs, a visible gap before Data, Display chosen (accent text and bar); scope bar; 320 px preview; Window size row; reset link at the end.
- L2 gameplay / sound: same header and strip with the chosen tab moved; scope bar; rows as listed in section 2; reset link named after the tab.
- L3 data: no scope bar, no Saved pill, no reset; "Backup and export" with three rows; "Disk space" with the total and the list.
- L4 shortcuts: no scope bar; three lists in two columns; list titles as headings.
- L5 help: two rows; About is a normal button, Support is the accent button.
- L6 data-system-scope: identical to L3 (nothing of the chosen system shows).
- L7 fit at 1280 x 800 (REQ-SET-04): Sound, Help and the Backup block of Data fit; Gameplay fits (see 8.1); Display and Shortcuts at most two screens (see 8.1). Use the "scrolls" line the script prints.
- L8 no clipping, no overlap, text readable, spacing as in section 3.
- Still needs a person on the running app: sticky strip while scrolling (REQ-SET-05), 720 px (REQ-SET-06), focus after choosing (REQ-SET-21), the menu entries (REQ-SET-14/15).

## 7b. Proposed criteria (awaiting stakeholder approval)

Added 2026-12-23 (DOCREF-DSPEC-1). **Proposed, not approved**: the Tester may measure them, but a failure is a finding for the PM, not a FAIL of SET-13, until the stakeholder approves them. Rows marked "target of DEF-DSPEC-NN" give the approved fix (7c), not yet on `main` on 2026-12-23. The others describe what is built: every value is read from the CSS on `main` (`ui/src/components/Settings.svelte`, `ScopeBar.svelte`, `Select.svelte`, `Backup.svelte`, `Storage.svelte`, `ui/src/app.css`); a few were then checked by pixel reading on the committed shots of 2026-12-07 in `real/` (`display.png`: column edges, strip line, scope bar top, select, preview height, visible part of the tab bar). The rest was not measured on a render, and no new shot was made. Where section 3 and the built CSS differ, the criterion uses the built value and 8.8 lists the difference. Fit at 1280 x 800 (REQ-SET-04, L7) is not part of these criteria: it waits for DOCREF-DEC-SET04-1.

Conditions: window 1280 x 800, sidebar expanded at 224 px, the mock backend, scroller at its top, dark theme. Light theme: not applicable (the app has only a dark theme, `color-scheme: dark` in `app.css`; DOCREF-DEC-STYLE-1 asks whether one is planned). Rail: the page only gets wider (sidebar 64 px); C-SET-1 and C-SET-2 are re-measured there. Measure with `node scripts/ui-shots.mjs --item SET-13` (boxes from `getBoundingClientRect`, colours from `getComputedStyle`). "px" is a CSS pixel.

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| C-SET-1 | content column (`.col`, top block and scroller) | left and right edge | x 322 and x 1182 (width 860) at 1280 wide, expanded; centred in the page: (left + right) / 2 = (224 + 1280) / 2 = 752; rail: centre (64 + 1280) / 2 = 672 | +/- 1 px |
| C-SET-2 | heading block, tab strip, scope bar, first card, Reset link | left edge (heading, strip, scope bar, card) and right edge (strip, scope bar, card, Reset link box) | all on the column edges of C-SET-1 | +/- 1 px (with `--hide-scrollbars`, as `ui-shots.mjs` runs by default. In the real app a tab that overflows shows the 8 px scrollbar styled in `app.css`, which takes room from the scroller, so by code reading its column sits 4 px left of the strip's: subtract 4 px there) |
| C-SET-3 | top block (`.top`) | gap from the page top to the heading box top | 40 px | +/- 1 px |
| C-SET-4 | heading "Settings" (`h1`) | font size, family | 30 px, `--font-head` | exact size |
| C-SET-5 | subtitle (`.sub`) | gap from the heading box bottom to the subtitle box top; size; colour | 8 px; 13 px; `--muted` #8b93a7 | +/- 1 px; exact; exact |
| C-SET-6 | tab strip (`.tabs`) | gap from the header bottom to the strip top | 22 px | +/- 1 px |
| C-SET-7 | tab strip | tab count and order | 6: Display, Gameplay, Sound, Data, Shortcuts, Help | exact |
| C-SET-8 | tab buttons | height; horizontal padding; text | 39 px (10 + 12 padding, about 17 px line: the `font` shorthand resets the line height to `normal`); 16 px left and right; 14 px weight 600 | +/- 1 px; +/- 0.5 px; exact |
| C-SET-9 | gap between adjacent tab boxes | gap Sound to Data; any other adjacent pair | 24 px (2 px strip gap + 22 px margin of Data); 2 px | +/- 1 px; +/- 0.5 px |
| C-SET-10 | strip bottom line | drawn line (a border or an inset shadow) | 1 px `--border` #1c2130, full column width | exact width; +/- 1 px length |
| C-SET-11 | chosen tab bar (`::after`) | height; inset from the tab box left and right; bottom; colour | 2 px, both visible (target of DEF-DSPEC-01, T-SET-1; 1 px visible before the fix, 8.10); 10 px each side; the lower pixel covers the strip line; `--accent` #ffb347 | exact; +/- 1 px; exact; exact |
| C-SET-12 | tab states | text colour rest / hover / chosen; hover fill | `--muted` / `--text` / `--accent`; `--text` at 5 % over the page | exact |
| C-SET-13 | tab focus ring (keyboard) | outline width, colour, offset; tab order | 2 px `--accent`, offset -2 px (inside the tab); only the chosen tab has `tabindex` 0, the other five -1 | exact |
| C-SET-14 | first block of a game tab (scope bar) | gap from the strip bottom to the scope bar top | 26 px (22 panel padding + 4 bar margin) | +/- 1 px |
| C-SET-15 | scope bar (`.scope`) | padding; radius; border; fill; gap to the next block | 10 px top/bottom, 14 px left/right; 12 px; 1 px `--border`; `--surface`; 20 px | +/- 1 px; exact; exact; exact; +/- 1 px |
| C-SET-16 | scope bar label "APPLIES TO" and hint | size, case; colours | 12 px uppercase; label `--muted`, hint `--faint` | exact |
| C-SET-17 | "Applies to" select (`.trigger`) | height; radius | 37 px (8 + 8 padding, 13 px x 1.45 line, 2 px border); 10 px | +/- 1 px; exact |
| C-SET-18 | settings card (`.panel`, game tabs) | radius; border; fill | 16 px; 1 px `--border`; `--surface` | exact |
| C-SET-19 | setting row (`.row`) | padding; gap icon to text; divider between rows | 18 px top/bottom, 22 px left/right; 16 px; 1 px `--border` | +/- 1 px; +/- 1 px; exact |
| C-SET-20 | row icon tile (`.tile`) | size; radius; vertical centre | 36 x 36 px; 10 px; equal to the row's centre | exact; exact; +/- 1 px |
| C-SET-21 | row title and description | sizes; description colour and line height | title 14 px weight 600; description 13 px `--muted`, 18.85 px (1.45) | exact; +/- 0.5 px |
| C-SET-22 | switch (`.switch`) | size; knob; on state | 52 x 30 px; 22 px knob, 3 px inset; on: fill `--accent`, knob moved 22 px | exact; exact; +/- 0.5 px |
| C-SET-23 | segmented control (`.seg`) | width; padding; radius; chosen segment | 300 px; 3 px; 12 px; exactly one segment has the accent thumb under it, the thumb box inside that segment's box, and it is the stored value (covers 8.2: on Gameplay "Fast-forward speed" the default 4x shows the thumb) | +/- 1 px; exact; exact; +/- 1 px |
| C-SET-24 | Display preview (`.preview`) | height | 320 px | +/- 1 px |
| C-SET-25 | Reset link (`.link`) | right edge; gap from the card bottom to the link box top; text | column right (C-SET-1); 20 px; 13 px `--muted`, 1 px dashed `--border` underline; hover: `--accent` text and underline | +/- 1 px; +/- 1 px; exact |
| C-SET-26 | Data, Shortcuts, Help | presence of the scope bar, the Saved pill and the Reset link | none of the three in the DOM | exact (count 0) |
| C-SET-27 | group heading (`.group`, Data and Shortcuts) | size, case, spacing; colour; margins | 12 px weight 600 uppercase, letter spacing 0.1 em (1.2 px); `--muted`; 36 px above (0 for the first block of the tab), 10 px below; indented 4 px from the column left | exact; exact; +/- 1 px |
| C-SET-28 | Data cards (`Backup.svelte`, `Storage.svelte` `.panel`) | radius | 14 px (both Data cards agree; game-tab cards are 16 px, C-SET-18) | exact |
| C-SET-29 | `data-system-scope` vs `data` | every box of the tab panel | identical (a system chosen on a game tab changes nothing on Data) | +/- 0 px, same element count |
| C-SET-30 | "Saved" pill (game tabs) | rest and after a change | opacity 0 at rest; opacity 1 after a change; padding 6 x 12 px, radius 999 px, 13 px weight 500 `--ok` | exact |
| C-SET-31 | sticky strip (REQ-SET-05) | strip top after scrolling the scroller by 400 px (Display) | unchanged | +/- 0 px |
| C-SET-32 | 720 x 800 window | strip | scrolls sideways (`scrollWidth` > `clientWidth`) with no visible scrollbar (strip box height unchanged from C-SET-8 + 1 px line); after Right/Left to a hidden tab, that tab's box lies inside the strip's visible box | +/- 1 px |
| C-SET-33 | 720 x 800 window (page below 820 px) | rows and controls | rows wrap; the segmented control and the volume slider take the full row content width | +/- 1 px |
| C-SET-34 | text contrast (computed, WCAG) | inactive tab `--muted` on `--bg`; chosen tab `--accent` on `--bg`; description `--muted` on `--surface`; title `--text` on `--surface` | 6.40:1; 11.05:1; 6.09:1; 15.56:1 (each at least 4.5:1) | +/- 0.05 |
| C-SET-35 | focus ring contrast | `--accent` against `--bg` | 11.05:1 (at least 3:1) | +/- 0.05 |
| C-SET-36 | motion | tab colour, switch knob, segment thumb, preview monitor width; under `prefers-reduced-motion: reduce` | 150 ms, 220 ms, 250 ms, 250 ms; none for all four (targets of DEF-DSPEC-02, T-SET-8 to T-SET-12; before the fix see 8.9) | exact |

Known shortfall found while writing these, not a criterion: the scope hint (`--faint` on `--surface`, 12 px) is 4.45:1, under 4.5:1; it is the same `--faint` gap that `docs/03-design/UI.md` lists as known. For the PM to log or accept.

## 7c. Targets for DEF-DSPEC-01 and DEF-DSPEC-02 (Settings part)

Added 2026-12-23. The stakeholder approved fixing these defects on 2026-12-23 ("Sửa cả bốn"), so unlike 7b **a failure here is a FAIL of the defect**. Conditions as in 7b (1280 x 800, expanded sidebar, dark theme, device scale 1) unless a row says otherwise. The confirmation box part of DEF-DSPEC-02 is in `docs/03-design/STO-18/screen-spec.md` 7c. The "how" lines are a suggestion; the values are the target.

**DEF-DSPEC-01, the chosen tab's bar** (`Settings.svelte`, `.tabs` and `.tabs button[aria-selected='true']::after`)

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-SET-1 | chosen tab bar, on the rendered picture, at the tab's centre x | rows painted `--accent` #ffb347 | 2 rows, touching: the row directly above the strip line, and the strip line's own row (the bar covers the line, as section 3 and the mockup draw it) | exact count at device scale 1 |
| T-SET-2 | chosen tab bar | left and right end | 10 px inside the tab box on each side | +/- 1 px |
| T-SET-3 | strip line outside the bar | rows and colour | 1 row, `--border` #1c2130, full column width, same y as before the fix | exact; +/- 1 px length |
| T-SET-4 | strip (`.tabs`) | total height; gap to the scope bar | 40 px; 26 px: nothing below the strip moves | +/- 0.5 px; +/- 1 px |
| T-SET-5 | strip | vertical scroll range (`scrollHeight - clientHeight`) | 0 | exact |
| T-SET-6 | strip at 720 x 800 | sideways scroll; scrollbar | `scrollWidth` > `clientWidth`; none visible; T-SET-1 also holds for the last tab (Help) scrolled into view | exact |
| T-SET-7 | T-SET-1 | on each of the six tabs | holds | exact |

How: draw the line inside the strip's padding box, where `overflow-x: auto` does not clip: on `.tabs` replace the bottom border with 1 px bottom padding and `box-shadow: inset 0 -1px var(--border)`; the bar stays 2 px high at `bottom: -1px`. What the person sees: the amber bar is twice as thick; nothing moves.

**DEF-DSPEC-02, motion on the Settings page**

| # | Element | Normal motion | Under `prefers-reduced-motion: reduce` | Tolerance |
|---|---|---|---|---|
| T-SET-8 | Display preview monitor (`Settings.svelte` `.monitor`), width | 250 ms (was 300), same curve | no transition: the new width is there at once | exact |
| T-SET-9 | switch knob and track (`Settings.svelte` `.switch span`, `.switch`) | unchanged (knob 220 ms, colours 200 ms) | no transition | exact |
| T-SET-10 | segment thumb and segment label (`Settings.svelte` `.thumb`, `.seg button`) | unchanged (250 ms, colour 200 ms) | no transition, both together, so the dark label never waits on the amber thumb | exact |
| T-SET-11 | switch knob of a chosen system or game (`ScopedSettingsEditor.svelte` `.switch span`; the same control on this page when "Applies to" is not "All games", also in the Library details panel) | unchanged (150 ms) | no transition | exact |
| T-SET-12 | end states | the same position, width and colour with and without reduced motion | the same | +/- 0.5 px; exact colour |

"No transition" = the computed `transition-duration` is 0s or `transition-property` is `none`. What the person sees: with normal motion only the preview settles 50 ms sooner; with reduced motion the parts jump to their end state. Left as they are on purpose (not in the defect): the "Saved" pill's fade with a 3 px rise, the slider thumb's press scale, the select menu's 120 ms opening, the Macros page switch, the 200 ms colour fade of the Sound row's icon tile (a colour change, nothing moves).

## 7d. Targets for DEF-RESHOOT-03 (preview glow) and DEF-RESHOOT-04 ("Applies to" card on Controls)

Added 2026-12-23. The stakeholder approved fixing these defects on 2026-12-23 ("Sửa luôn"), so **a failure here is a FAIL of the defect**. Conditions as in 7b. The "how" lines are a suggestion; the values are the target.

**DEF-RESHOOT-03, the pink glow of the Display preview** (`Settings.svelte`, `.glow`)

The glow is brightest at the top edge of its own box, so it starts with a straight line 223 px under the top of the preview. That line crosses the size pill at "2x". Rows (y) are counted from the preview's top edge. "Column A" is 200 px right of the preview's centre, clear of the pill and the monitor at every size.

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-SET-13 | column A, y 180 to 318, at each "Window size" from 1x to 6x | largest colour step between two neighbouring rows, per RGB channel (0 to 255) | at most 4 (23 before the fix) | exact limit |
| T-SET-14 | column A at 1x and 2x, y 222 to 226 | colour | the preview's own background, no pink (#0d101a) | +/- 2 per channel |
| T-SET-15 | glow at 1x, centre column | brightest row; its colour | y 270; about #50223a (the same 28 % `--brand-magenta` as before) | +/- 4 px; +/- 4 per channel |
| T-SET-16 | glow at 1x | left and right end of the visible pink; bottom end | as before the fix, about 287 px each side of the centre at 1280 wide; gone by y 318 | +/- 4 px; +/- 2 per channel |
| T-SET-17 | preview, monitor, pill | boxes, colours, texts | unchanged | +/- 0 px; exact |

How: change only the gradient of `.glow`, from `radial-gradient(50% 60% at 50% 0%, ...)` to `radial-gradient(50% 30% at 50% 21%, ...)`; its colour stops and its box stay. What the person sees: the same pink light in the same place under the game picture, now a soft oval that fades on every side, with no line through the pill. At large sizes the pill and the monitor lie over the soft glow; that is intended. Considered and not taken: a light rising from the bottom edge, as the layout mockup sketches it, because it ends in a straight edge on the row below.

**DEF-RESHOOT-04, the scope bar on the Controls page** (`Controls.svelte`; Controls has no screen spec, and this spec owns the scope bar)

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-CTL-1 | Controls, scope bar (`.scope`) | gap from the bottom of the intro text's box (`.sub`) to the top of the card, at 1280 x 800 and 720 x 800, for "All games" and for one system | 26 px (4 before the fix), the gap the card has under the Settings tab strip (C-SET-14) | +/- 1 px |
| T-CTL-2 | Controls, everything under the card's top | sizes and gaps between the parts | unchanged; the whole content only starts 22 px lower | +/- 1 px |
| T-CTL-3 | Settings, scope bar | gap under the strip; gap to the next block (C-SET-14, C-SET-15) | 26 px; 20 px, unchanged | +/- 1 px |

How: a bottom margin of 26 px on the header of `Controls.svelte` (it collapses with the card's own 4 px). Do not change the margin in `ScopeBar.svelte`, which Settings shares. What the person sees: the "Applies to" card no longer touches the intro; 22 px less of the page shows before scrolling.

## 8. Known differences (mockup vs real page)
Read from the PNGs on 2026-12-07 (Chrome headless, mock backend, 1280 x 800). The real page is the standard for wording and the mockup is a layout mock, so wording shortcuts are not listed.

Differences that matter (candidates for a SET-13 follow-up; not fixed here):
1. **REQ-SET-04 is not met on Gameplay, Display and Shortcuts at 1280 x 800.** Measured content height in a 628 px scroller: Display 1504 (2.4 screens, the spec allows at most 2), Gameplay 966 (1.5 screens, the spec says it fits), Shortcuts 1440 (2.3 screens, at most 2). Sound (628) and Help (628) fit; the Backup block of Data fits (it ends at y 540), the whole Data tab is 799 and grows with the list. The mockup shows the same row sizes, so it does not meet REQ-SET-04 either: with 7 rows of about 98 px plus the 118 px scope bar, Gameplay cannot fit 628 px without making rows denser. This is a gap between the spec's criterion and its own design: it needs the PM or user (denser rows, or relax REQ-SET-04 for Gameplay).
2. **Fast-forward speed: the chosen "4x" does not look chosen.** On the real Gameplay tab the 4x segment (the default) is drawn dim with no accent pill, while the chosen "2x" of Window size on Display has one. Not diagnosed (it could be a transient state or a missing style); the Tester should check it on the running app. The mockup draws it chosen.
3. **"Applies to" select is full width in the real page** (about 830 px) with the hint on its own line below; the mockup has it at 230 px with the hint under. Real looks fine; the mockup is the one to correct.

Differences that are mockup shortcuts:
4. The mockup sidebar is simplified (no icons, fewer systems, no search, no footer hint); it is unchanged by SET-13.
5. The mockup shows the "Saved" pill on the game tabs; the real pill is invisible until a change is saved (the right behaviour; the mockup shows the visible state).
6. The preview picture is a gradient in the mockup and a mock game picture in the real page; the real heading sits about 6 px lower (line height).
7. The mockup holds fewer and shorter descriptions and shorter shortcut lists; the real rows wrap to two or three lines, which makes them taller (this is what drives item 1).

Not compared (below the first screen, the screenshots are the viewport only): the lower rows of Display, Gameplay, Shortcuts and the disk list.

8.8. **Section 3 vs the built CSS (found 2026-12-23 while writing 7b; the built value is used in 7b, section 3 is kept as written):** heading 30 px (section 3: 28 px); subtitle 13 px (14 px); segmented control padding 3 px (6 px); switch 52 x 30 px (52 x 28); the scope bar starts 26 px under the strip (22 px: the panel padding 22 plus the bar's own 4 px margin); the Reset link is 20 px under the card (16 px); the select is about 37 px high (36). None changes what the person sees in a way that matters; the stakeholder can approve either set.

8.9. **Reduced motion (found 2026-12-23, code reading):** only the tab colour transition is switched off under `prefers-reduced-motion`; the switch knob (220 ms), the segment thumb (250 ms) and the Display preview's monitor width (300 ms, also over the 250 ms ceiling of the design rules) still move. Logged as DEF-DSPEC-02; targets in 7c.

8.10. **The chosen tab's bar shows 1 px, not 2 (found 2026-12-23, pixel reading of `real/display.png`):** at x 360 the accent is on y 170 only and the strip line below it (y 171) stays `--border`. The bar is 2 px high at `bottom: -1px`, and `overflow-x: auto` on `.tabs` clips the part over the border. Section 3 asks for a 2 px bar on the border line. Logged as DEF-DSPEC-01; targets in 7c; the design intent of section 3 stays.

## 9. Settings for one game or system: the Library details panel, and Windows games (DEF-015, branch DEF-GAME-SETTINGS)

9.1 is the details panel; 9.2 is the Settings page; 9.3 is key bindings and macros (DEF-019: Controls, the details panel, Macros); 9.4 is a chosen game that is no longer in the library (DEF-021).

### 9.1 "Settings for this game" in the Library details panel

Added 2026-12-23. The stakeholder asked for the fix the same day ("Sửa luôn"), so **a failure here is a FAIL of the defect**.

**What is wrong.** The section shows only "Nothing on this tab can differ for <game>." and no control. The panel uses the same editor as the Settings page (`ScopedSettingsEditor.svelte`) but has no tabs and passes no `tab`; since the six tabs came (088506b, 2026-12-07) the editor then lists no field.

**What was intended.** `docs/09-user-guide/USAGE.md` ("Settings per game"): the settings that can be set for a system can be set for that one game, in its details. Until 088506b the panel listed all of them in one card. REQ-SET-09 splits the rows by tab on the Settings page only and says nothing about the panel; REQ-SET-03 says nothing is dropped. So the full list comes back. Nothing is redesigned: rows, wording and styles are those of the editor today.

Conditions: windows 1000 x 800 and 1280 x 800, dark theme, one game selected, the section opened. The panel is 290 px wide at both sizes, so the values are the same at both.

**Console game** (every system except PC (Windows))

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-GSET-1 | rows of the section | which, in this order | 1 Window size, 2 Fast-forward speed, 3 Sound, 4 Whole-number scaling, 5 Smooth when enlarged (bilinear), 6 CRT scanlines, 7 LCD pixel grid, 8 Smooth pixels (Scale2x), 9 Rewind, 10 Carry on where I left off, 11 Insert a coin when Start is pressed | exact |
| T-GSET-2 | row 11 | presence | only for a coin-operated system (`coin_op`: Neo Geo and Arcade): 11 rows there, 10 rows elsewhere | exact |
| T-GSET-3 | grouping | cards, headings | one card, no headings, no tabs, no "Recommended look" card (that is for a system) | exact |
| T-GSET-4 | controls | kind | rows 1 and 2: segmented control (1x to 6x; 2x, 3x, 4x, 8x) with exactly one segment chosen; the others: one switch each | exact |
| T-GSET-5 | changing any one row | effect | the control moves; "customised" and "Inherit" appear on that row only; the choice is still there after another game is selected and this one again; "Inherit" takes it back | exact |
| T-GSET-6 | "Follow its system's settings again" | presence; effect | only when at least one row is customised; clears every row of the list, then goes away | exact |
| T-GSET-7 | the text "Nothing on this tab can differ" | presence in the panel | never, for any game (a Windows game has no section at all, T-GSET-13) | exact (count 0) |

**Fit in the panel**

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-GSET-8 | card | left edge from the panel body's left edge; width | 16 px; 257 px (249 px when the 8 px scrollbar takes room) | +/- 1 px |
| T-GSET-9 | every row | layout | text on top at full width, the control under it, left edge 14 px inside the card's border | +/- 1 px |
| T-GSET-10 | everything in the card, with every row customised | sideways overflow; cut text | none: each control, tag and link ends inside the card, at least 14 px from its inner right edge; the panel does not scroll sideways | +/- 1 px |
| T-GSET-11 | Window size control | width; lines | about 212 px, on one line, all six choices visible | +/- 6 px; exact |
| T-GSET-12 | section closed | the panel | as today: closed when the panel opens (T-GSET-13c and T-GSET-13d say what happens on a change of game), only the line "Settings for this game" | exact |

No style change is needed: the editor already stacks its rows in a narrow panel. The open section is long (about 1,540 px with 11 rows); it is closed by default and the panel scrolls, as before 088506b.

**Windows game** (system PC (Windows): games from a disc, a folder or an archive, and Steam games)

**The section is not shown.** Decided by the stakeholder on 2026-12-23: "Ẩn mục này" (hide this section), option A. Reason: none of the 11 settings has any effect, because a Windows game is started by Wine or through Steam, and only the console runner reads them. The settings a Windows game does have are in its menu, "Program and Windows settings…" (Steam games have no such entry).

Not chosen: B, the line stays and opens to one sentence saying the settings are for console games; C, all rows as before 088506b, which did nothing for these games.

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-GSET-13 | panel of a Windows game that is not from Steam | "Settings for this game" line and its content | not in the DOM; no text in its place | exact (count 0) |
| T-GSET-13a | panel of a Steam game | the same | the same | exact (count 0) |
| T-GSET-13b | the same panels | the parts above and below the section | same order, wording and sizes as before; the space between them is the panel's normal 8 px gap plus their own margins, with no empty block | +/- 1 px |
| T-GSET-13c | section open on a console game, then a Windows game is selected, then the console game again | the section | gone on the Windows game; back on the console game, closed, and when opened it shows that game's own values | exact |
| T-GSET-13d | section open on a console game, then another console game is selected | the section | stays open, as today, with the new game's values | exact |

The closed state in T-GSET-13c is accepted on purpose: nothing has to be remembered for it.

**Settings page, console systems and games unchanged** (T-GSET-14, exact): with a console system or a console game under "Applies to", Display, Gameplay and Sound show the same rows as before this fix (REQ-SET-09).

For the Engineer: the sample data (`mock.js`, `get_game_override`) applies only window size, CRT and rewind, so T-GSET-5 cannot be seen on the other rows until it applies all of them.

Left alone on purpose: the intro sentence "Sound and the other habits stay general", which contradicts the Sound row. It is logged as DEF-011 (backlog SET-15).

### 9.2 The Settings page: "Applies to" does not offer Windows games

Decided by the stakeholder on 2026-12-23: "Sửa luôn cả trang Settings cho game Windows" (fix the Settings page for Windows games too), with the choice of 9.1 as the guide: what has no effect is hidden.

**Checked field by field in the code (reading, 2026-12-23).** The three tabs with the card offer 11 fields for a system or a game. Each is read only by the console runner, which never starts a Windows game (`launch_game` hands these to `launch_pc`, which starts Wine with the values of the game's own recipe; Steam games go through Steam).

| Tab | Fields | Where they take effect | Windows game |
|---|---|---|---|
| Display | window size, whole-number scaling, smooth when enlarged | `crates/runner/src/real.rs` | none |
| Display | CRT scanlines, LCD pixel grid, Scale2x | `crates/play/src/session.rs` | none |
| Gameplay | rewind, fast-forward speed, carry on | `crates/play/src/session.rs` | none |
| Gameplay | insert a coin | `crates/runner/src/real.rs`; coin-operated systems only | none |
| Sound | sound | `crates/play/src/session.rs` | none |

No field reaches a Windows game, so nothing useful is lost.

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-SCP-1 | "Applies to" list on Display, Gameplay and Sound | entries | "All games", then every system as today, in the same order, except PC (Windows); then the game being edited, as today, only if it is a console game | exact |
| T-SCP-2 | the same list | PC (Windows), a Windows game or a Steam game | none, whatever was chosen before | exact (count 0) |
| T-SCP-3 | search in the list | "windows" typed; the count line | "No match", and "0 of N"; N counts only the entries of T-SCP-1 (since DEF-019 the same N as on Controls) | exact |
| T-SCP-4 | Settings opened while PC (Windows), a Windows game or a Steam game is the current choice (since DEF-019 no control sets such a choice, so a test sets it) | the card and the rows | the card reads "All games" and the tab shows the All games rows with its Reset link; no "customised" tag, no message, no empty card | exact |
| T-SCP-5 | the same, then Controls is opened without choosing anything on Settings | the choice; Controls | the stored choice is not rewritten: opening a page changes nothing by itself (REQ-SET-08). Controls shows "All games" too (T-CWN-3; changed by DEF-019, it showed the Windows choice before) | exact |
| T-SCP-6 | the same, then a system is chosen on Settings | Settings and Controls | both on that system, as today | exact |
| T-SCP-7 | a row changed in the state of T-SCP-4 | what is saved | the setting for All games, as the card says; nothing for PC (Windows) or the game | exact |
| T-SCP-8 | values already saved for PC (Windows) or a Windows game | `config/overrides.json` | kept as they are: not deleted, not moved, not shown. They had no effect before and have none now. Changing or resetting All games does not touch them | exact |
| T-SCP-9 | a library with only Windows games | the card | still there, with "All games" and the console systems: the list shows systems, not games, so it does not depend on what is in the library | exact |
| T-SCP-10 | card, hint line, gaps | sizes and wording | unchanged (C-SET-14 to C-SET-17) | +/- 1 px |
| T-SCP-11 | Controls page | "Applies to" list | the same entries as T-SCP-1 (T-CWN-1; changed by DEF-019: PC (Windows) and a Windows game stayed in it before) | exact |

What the person sees: PC (Windows) is gone from the list on the Settings page. The current choice is not remembered after the app restarts (it starts on "All games"), so there is no old choice to repair.

How: give the shared `ScopeBar.svelte` a way for its page to leave entries out, and let the page treat a Windows choice as "All games" for what it shows and saves, without writing `app.scope`.

Key bindings and macros have the same fault; 9.3 covers them.

### 9.3 Key bindings and macros are not offered for Windows games (DEF-019)

Asked by the stakeholder on 2026-12-23: "sửa luôn cả trang Controls cho game Windows" (fix the Controls page for Windows games too). Read by the team as in 9.1 and 9.2, hide what has no effect, not as "make it work". "Windows game" below means every game of PC (Windows), Steam games included (they have the same system id).

**Checked field by field in the code (reading, 2026-12-23; not tried on a game).** A Windows game is started by Wine or through Steam, never by the console runner.

| Where | What | Read by | Windows game | Decision |
|---|---|---|---|---|
| Controls, scoped by "Applies to" | per player: device, stick dead zone, left stick as D-pad, keyboard keys, gamepad buttons, diagonal keys (with Swap, Arcade keys and Reset, which only write these) | `crates/runner/src/main.rs` picks the file, the runner applies it | none | not offered for PC (Windows) or a Windows game |
| Macros | combo, turbo, sequence, move; per game, per system, for every game; profiles and the one in use | `crates/runner/src/main.rs` (`macros::load`, `for_game`) | none | not offered for PC (Windows) or a Windows game; "Every game" stays, for console games |
| Library details, "Cheats" | cheat codes of one game | `crates/runner/src/main.rs` | none | not offered for a Windows game |
| Controls, "Hotkeys in a game", "Gamepad shortcuts in a game" (Esc and Select + Start to quit, and the rest) | fixed lists, nothing to set, not scoped | the console runner | none | stay: general help for console games |
| Controls, connected gamepads and their names | general, not scoped | the app itself | not a game setting | stay |
| Controls, "Windows games: read gamepads as Xbox-style pads" | general, not scoped | `prepare_pc` in `crates/core/src/service.rs`, then `apply_gamepad` in `wine_installer.rs` | **works** for games from a disc, a folder or an archive under Wine; not for Steam games (see "Found") | stays |
| Ctrl+Alt+Q (Cmd+Option+Q on macOS), stop the open game | fixed, not on Controls or Macros | `src-tauri/src/commands/launch.rs` | works | untouched |

Nothing that is hidden reaches a Windows game.

**Controls page**

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-CWN-1 | "Applies to" list | entries | those of T-SCP-1: "All games", every system in today's order except PC (Windows), then the game being edited if it is a console game | exact |
| T-CWN-2 | search in the list | "windows" typed; the count line | "No match"; "0 of N", N as in T-SCP-3 | exact |
| T-CWN-3 | Controls opened while the stored choice is PC (Windows), a Windows game or a Steam game (set by a test) | card, note under it, bindings | card "All games"; no "has its own key bindings" or "uses … key bindings" note; the general bindings are shown; the stored choice is not rewritten | exact |
| T-CWN-4 | a button changed in the state of T-CWN-3 | what is saved | the general `config/controls.json`; no file for `windows` or for the game is made or changed | exact |
| T-CWN-5 | bindings already saved for PC (Windows) or a Windows game | `config/controls/windows.json`, `config/controls/games/<game>.json` | kept byte for byte: not deleted, moved or shown | exact |
| T-CWN-6 | a console system or a console game chosen | the page | unchanged: note, bindings, Reset, PlayStation names | exact |
| T-CWN-7 | "Windows games: read gamepads as Xbox-style pads" | presence; place | exactly once for every choice in "Applies to", with or without a gamepad connected; after "Connected gamepads", before "Button mapping" | exact |
| T-CWN-8 | the same checkbox | wording, default, effect of a press | unchanged: ticked by default; a press changes the general setting only, never a binding | exact |
| T-CWN-9 | card, hint line, gaps | sizes and wording | unchanged when a system or a console game is chosen; with "All games", T-CWN-24 to T-CWN-28 | +/- 1 px |

The checkbox makes sense where it stands: it is about the gamepads listed right above it, it names Windows games itself, and it never depended on the list.

**Library details panel of a Windows game**

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-CWN-10 | "Key bindings for this game…" | presence | not in the DOM, for a Windows game and for a Steam game | exact (count 0) |
| T-CWN-11 | macros part: label "Macros", "Profile in use", its note, "Macros for this game…" | presence | not in the DOM, for both, also when macros or profiles are saved for that game | exact (count 0) |
| T-CWN-12 | the parts above and below | order, wording, sizes; space between them | as before; the panel's 8 px gap plus their own margins, no empty block | +/- 1 px |
| T-CWN-13 | a console game selected, before and after a Windows game | both parts | present once each, as today, with that game's own values | exact |

| T-CWN-21 | "Cheats" (line, text box, "Save cheats", its note) | presence | not in the DOM, for a Windows game and for a Steam game, also when cheats are saved for it. The details panel is the only way in | exact (count 0) |
| T-CWN-22 | cheats already saved for a Windows game | `config/cheats/<game>.cht` | kept byte for byte: not deleted, moved or shown | exact |
| T-CWN-23 | "Cheats" of a console game, before and after a Windows game is selected | presence; text | present once, as today, with that game's own codes | exact |

**Macros page**

It has its own list, "Macros for", which does not follow "Applies to". Today it offers "All PC (Windows) games" and every Windows game, and it opens on the game selected in the Library, a Windows game too.

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-CWN-14 | "Macros for" list | entries | "Every game", then "All <system> games" for each system with games except PC (Windows), then every console game; today's order | exact |
| T-CWN-15 | the same list | "All PC (Windows) games", a Windows game, a Steam game | none | exact (count 0) |
| T-CWN-16 | the page opened from the sidebar while a Windows or Steam game is selected in the Library | the list; the parts below | "Every game"; its macros; no Profile row | exact |
| T-CWN-17 | the page opened while a console game is selected | the list | on that game, as today | exact |
| T-CWN-18 | a console game and a Windows game with the same file name without extension (macros are stored under that name) | the list; the button names | one entry, with the console game's title and its system's button names; selecting the Windows game in the Library still opens "Every game" | exact |
| T-CWN-19 | macros, profiles and the profile in use already saved for PC (Windows) or a Windows game | `config/macros.json` after another macro is added, changed or deleted | those entries keep their values (the page saves the whole file, so they must stay in what it sends) | exact |
| T-CWN-20 | a library with only Windows games | the list; the page | only "Every game"; the page works as today | exact |

**Other ways in, checked: none.** The game menus (Library cards and rows, Home), Home itself, the sidebar and the app menu open no bindings or macros for one game; the sidebar and the app menu open the pages without a game.

How: one rule for "this system is played by the console runner" (today `hasGameSettings` in `settingsTabs.js`), used by the panel, Settings, Controls and Macros. Tests that state the old behaviour change with it: T-SCP-11 in `scope.test.js`, and T-SCP-5 / T-SCP-11 in `gameSettings.render.test.js`. `docs/09-user-guide/USAGE.md` needs the same note for controls and macros as it has for settings.

**The sentence about Windows games, on Controls and Macros**

Decided by the stakeholder on 2026-12-23: "Làm cả hai" (do both): hide "Cheats" for Windows games (T-CWN-21 to 23), and add this sentence. Not chosen: leaving "Cheats", and leaving the wording as it was.

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-CWN-24 | Controls, hint in the "Applies to" card, with "All games" (also when a Windows choice reads as "All games", T-CWN-3) | text | "Each system can have its own buttons: a NES pad and a PlayStation pad are not alike. Windows games use the controls set inside the game." | exact |
| T-CWN-25 | Macros, text after the "Macros for" list, with "Every game" | text | "Available in all console games. Windows games use the controls set inside the game." (the first sentence was "Available in all games."; "console" added so that the two do not contradict each other) | exact |
| T-CWN-26 | the sentence | place; when | last, in the same text element as the present hint, after one space; same size and colour, no icon, no link. Once on each page; not there when a system or a console game is chosen, and never on Settings | exact |
| T-CWN-27 | the hint | lines | see the table below; nothing cut, no sideways scroll | exact |
| T-CWN-28 | the card | height, text position | see the table below | +/- 2 px |

It shows only with "All games" / "Every game" because only that choice could be taken to include Windows games.

Expected wrap. On Controls the list takes the full row, as on Settings, so the hint is already on a row of its own under it, from the card's left padding; only its length changes. On Macros the longer text no longer fits beside the list, so the card's own wrapping puts it on a row under it. No style change is needed.

| Page | Window, sidebar | Hint | Card height, before and after |
|---|---|---|---|
| Controls | 1000 px, open (224 px) | under the list, 2 lines (it was 1) | 117.6 to 135.0 px |
| Controls | 1000 px, rail; 1280 px, open or rail | under the list, 1 line, as before | 117.6 px, no change |
| Macros | 1000 px, open (224 px) | under the list, 1 line; the "Buttons" choice on a third row, at the right | 104 to 135 px |
| Macros | 1000 px, rail; 1280 px, open or rail | under the list, 1 line; the "Buttons" choice on that same row, at the right | 63 to 104 px |

Controls: measured on the built page of a5af7a3 in headless Chrome (corrected 2026-12-23: the first figures, 88 to 106 and 59 to 88 px, came from a scratch page that left out the list's full width). Macros: measured on that scratch page (real font, styles copied from `Macros.svelte` and `Select.svelte`, 8 px scrollbar); the Engineer's measures on the built page match.

**Found, not changed here.** The gamepad checkbox says "Windows games", but it is applied only when a game is prepared from a disc, a folder or an archive; no code applies it to Steam's Windows, and on a Windows computer there is no Wine for it to set. Its wording is a matter for the backlog.

### 9.4 The chosen game is no longer in the library (DEF-021)

Selected by the stakeholder on 2026-12-23: "Sửa luôn DEF-021". Today the removed game stays the choice: "Applies to" shows "Choose…", the rows are those of its file path, and a change is saved for it.

**Rule.** A chosen game counts only while the library lists it. When it does not, the page reads and saves "All games" (Macros: "Every game"). The stored choice is not rewritten, as in T-SCP-5.

**Why not "removed" as such.** The app cannot tell a removed game from one on a drive that is not connected: the scan (`scan_all`, `scan.rs`) skips a folder it cannot read, so both are just missing from `overview.games`. With this rule it does not have to: nothing is deleted or forgotten, and when the drive is back and the library is refreshed, the choice is back too. A library that is loading is different and can be told apart: until the new list arrives, or when reading it fails, the page keeps the old list (`refresh` in `store.svelte.js`); before the first list there is no choice yet, because the choice is not kept between runs.

"Gone" below means not in the library list, for a console game, a Windows game or a Steam game.

| # | Element | Property | Expected value | Tolerance |
|---|---|---|---|---|
| T-GONE-1 | Settings (Display, Gameplay, Sound), the chosen game gone | card; rows | "All games"; the All games rows with their Reset link; no "customised" tag, no message | exact |
| T-GONE-2 | Controls, the same | card; note; bindings | "All games"; no note about own bindings; the general bindings; the hint of T-CWN-24 | exact |
| T-GONE-3 | both pages, card and list | "Choose…"; a file path or `steam:` key; the gone game | none, at any moment | exact (count 0) |
| T-GONE-4 | a row or a button changed in that state | what is saved | the value for All games, as the card says; nothing for the gone game: no new or changed entry in `config/overrides.json`, no file in `config/controls/games/` | exact |
| T-GONE-5 | the game goes while Settings or Controls is open | the page | changes to T-GONE-1 or T-GONE-2 when the new list arrives, without leaving the page; an answer for the gone game that comes later does not replace the All games values | exact |
| T-GONE-6 | the same, while Controls or Macros waits for a key or button, or Macros records a sequence | the waiting or recording | ends; nothing is saved from it | exact |
| T-GONE-7 | several games removed at once | the choice | the chosen game among them: as T-GONE-1 and 2; not among them, or its removal failed: unchanged | exact |
| T-GONE-8 | library being refreshed, or the refresh fails | the choice, card and rows | unchanged; no flash of "All games" | exact |
| T-GONE-9 | the game is listed again in the same run (drive connected again, or the same file imported again) and nothing else was chosen meanwhile | the choice | that game again, with its own values | exact |
| T-GONE-10 | the same, but the person chose an entry meanwhile, "All games" included | the choice | what the person chose | exact |
| T-GONE-11 | a chosen system; a chosen game that is only renamed | the choice | unchanged; the card shows the new name | exact |
| T-GONE-12 | Macros, "Macros for": the chosen game gone, or a chosen "All <system> games" whose last game is gone | list; parts below; a macro added | "Every game", its macros, no Profile row; the macro is saved for every game. No "Choose…", no file name | exact |
| T-GONE-13 | Macros, the chosen game gone but another console game with the same file name is still listed | the list | stays on that entry, with the remaining game's title (macros are stored under the file name) | exact |
| T-GONE-14 | saved data of the gone game | `overrides.json`, `controls/games/<game>.json`, `macros.json`, `cheats/<game>.cht` | kept as they are, as today | exact |

**Saved data today (code reading, `remove_one` in `service.rs`).** Removing a game deletes its library file, play history, preview and, for a Windows game, its Windows. It does not delete its settings, key bindings, macros or cheats. They are stored under the file name, so they apply again if the game is imported again. This stays.

**Macros has the same fault** when the game goes while the page is open: it keeps its own choice and shows "Choose…" and the file name. Opened afterwards it is already right ("Every game").

How: let `editedScope` in `scope.js` give "" for a game that is not in the list, and give Macros the same kind of derived choice, checked against its own list. No layout or wording change.
