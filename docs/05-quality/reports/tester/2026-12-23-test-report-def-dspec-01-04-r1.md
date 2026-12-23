---
id: TEST-DEF-DSPEC-01-04-r1
status: draft
date: 2026-12-23
author-role: tester
sources: docs/03-design/SET-13/screen-spec.md (7c), docs/03-design/STO-18/screen-spec.md (7c), docs/04-wbs/backlog.md (DEF-DSPEC-01 to 04)
links: docs/08-implementation/reports/engineer/2026-12-23-handoff-def-dspec-01-04.md, docs/06-governance/decisions/CD-042.md
---
Role: tester

# Test report — DEF-DSPEC-01, 02, 04 r1
- **Build tested:** 87cac63, clean `git archive` extract. The worktree was clean at the start (PRO-34 ok).
- **Compared with:** 961d700 (merge base).
- **Date:** 2026-12-23
- **Environment:** macOS, Node 23.0.0, headless Google Chrome, mock backend, device scale 1 unless stated.
- **Measuring builds:** the product code of each commit. Only `mock.js` was changed, so it could take a list of test names.

## 1. Verdict: PASS
Every 7c target that applies to DEF-DSPEC-01, 02 and 04 holds on a render, and the change has 0 defects. DEF-DSPEC-03 is closed by CD-042, and its button is unchanged.

## 2. Figures and checks
| Check | Result |
|---|---|
| `node --test` on `uiDefects.style`, `settingsTabs`, `removal`, `steam`, `appImports` | run, 37 of 37 pass |
| `npm run build` | run, ok |
| Each component put back to 961d700, 6 new tests | run, they fail: Settings 3, ConfirmDialog 2, Storage 2, ScopedSettingsEditor 1 |
| Eight single-part removals of the fix | run, 8 of 8 caught |
| Render measurements before and after | run, tables below |
| ui-shots on 87cac63: `settings:display`, `gameplay`, `sound`, `data:leftover`, `data:confirm-clean`, `data:steam`, `library:confirm-remove`, SET-13 mockup | run, all ok |
| `docs-linkcheck` | run, exits 1 with 142 problems on `main` and the same list on the trial merge; 87cac63 has the same list as 961d700; none added |
| Trial merge, `main` a68ea88 + 8717446, in a scratch clone | run, no conflict; 37 of 37 pass; build ok; 9 files change |
| cargo | skipped, no Rust change |
| Full `npm test`, other ui-shots scenarios | skipped, scoped testing (CD-006) |

### DEF-DSPEC-01
All six tabs at each width: 18 renders per build.

| Target | Before | After | Result |
|---|---|---|---|
| T-SET-1, 7 amber rows at the tab's centre | 1 (y 170) | 2 touching (y 170 and 171); 171 is the line's row | pass |
| T-SET-2 bar ends | 10 px inside | computed 10 px each side; first solid amber pixel 10.5 to 11.5 px in, after one softened pixel from the 2 px rounding | pass |
| T-SET-3 line | 1 row #1c2130, y 171 | same row, colour and full width (860, 712 and 432 px) | pass |
| T-SET-4 height; gap to the scope bar | 40; 26 px | 40; 26 px (22 px on the tabs with no scope bar, before and after) | pass |
| T-SET-5 vertical scroll range | 1 | 0 | pass |
| T-SET-6 at 720 px | scrollWidth 514, clientWidth 432 | same; no visible scrollbar (run without hiding scrollbars); Help scrolled into view has 2 rows | pass |

- At 720 px the header is taller on four tabs, so the rows there are y 189 and 190.
- At 1000 px the strip fits without scrolling.
- At device scale 2 (Retina) the bar goes from 2 to 4 device rows, as it should.

### DEF-DSPEC-02
"Settled" is the time from the click until the value stops changing.

| Target | Normal, before | Normal, after | Reduced, before | Reduced, after |
|---|---|---|---|---|
| T-SET-8 preview width | 300 ms, settled 309 to 315 | 250 ms, settled 261 to 265 | still moved | final width in frame 1 |
| T-SET-9 switch knob and track | 220 and 200 ms | same | still moved | final in frame 1 |
| T-SET-10 thumb and label | 250 and 200 ms | same | still moved | both final in frame 1 |
| T-SET-11 scoped switch | 150 ms | same | still moved | final in frame 1 |
| T-STO-1 scrim | fade 150 ms | same | still faded | `animation-name: none` |
| T-STO-2 box | rise 200 ms | same | still rose | `none`; frame 1 at its final place, 400 px wide, opacity 1 |

- **T-SET-12:** pass. End states are equal with and without reduced motion and before and after: preview 68.33 px (1x) and 310 px (6x), knob at 4 and 26 px, scoped knob at 3 and 21 px, same colours.
- **T-SET-11:** measured on the Settings page with a system chosen. The Library details panel shows no switch at all, before or after (section 3).
- **Still animated under reduced motion:** the "Saved" pill and the Sound icon's colour fade, both left on purpose by 7c.

### DEF-DSPEC-04
Names of 80 and 120 characters: English with and without spaces, English with hyphens, Vietnamese with and without spaces.

| Target | Before | After | Result |
|---|---|---|---|
| T-STO-9 one line with "…" (80 at 720, 120 at 1280) | with spaces 2 to 3 lines; without spaces the text ran up to 380 px past its column, under the size and the button | 1 line, cut with "…" wherever the name is wider than its column | pass |
| T-STO-10 name box | ends at the bar, 18 px from the size | same; no text outside it | pass |
| T-STO-11 row; size and button x | row up to 91.5 px | 61.8 px with a button, 53.8 without, as a short row; same x | pass |
| T-STO-12 names that fit | no ellipsis | no ellipsis, including 80 characters at 1280 | pass |
| T-STO-13 `title` | none | the full label on every row, including "Steam" | pass |
| T-STO-14 Clean box | without spaces: title up to 1399 px wide, box up to 162 px off centre at 720 | full name inside 346 px, 0 px off centre, no sideways overflow, inside the window | pass |
| T-STO-15 at 720 px | wrapped | "Engine copies…" and "Windows templates…" 2 lines, "Logs" 1; never cut; row 72.7 against 61.8 px | pass |
| T-STO-15 at 1000 and 1280 px | 1 line | 1 line; size and button keep their x, 0.5 px from the row's centre | pass |

At the app's minimum width of 1000 px the name column is 493 px (576 without a button). 120-character names are cut there, and so are some of 80. The fixed labels fit on one line.

### DEF-DSPEC-03 (CD-042)
- The source lines and built rules of the button equal `main`.
- Rest, keyboard focus and hover: 0 pixels differ from 961d700.
- Pressed was not rendered; its rule is unchanged. Contrast is not reported, by decision.

## 3. Defects
- **In this change:** none.
- **Already there before it:** one, "Settings for this game" in the Library is empty. See the separate defect report.

## 4. Beyond the suite
- **Keyboard in the strip, 1280 and 720 px:** Tab reaches the chosen tab. The arrows, Home and End move the focus and wrap round. Enter and Space choose. Tab then goes on to "Applies to". The 2 px ring is whole and visible, and the focused tab is scrolled fully into view at 720 px. Same as before the change.
- **Other confirm boxes:**

| Box | Result |
|---|---|
| Remove one game; Turn on Nintendo 64 (each with normal and reduced motion) | 0 pixels differ |
| Remove 3 games | 0 pixels differ |
| Remove Steam; Clean on "Engine copies…" | only the blurred tab strip behind the box differs, by at most 8 of 255 levels |

- **Rest of the Settings page:** 0 pixels differ outside the strip on Display, Gameplay, Data and Shortcuts at 1280 and 1000 px. On Sound and Help there are repeatable differences of at most 16 of 255 levels. That is too small for anything to have moved, and I could not see it. I did not find the cause.
- **Design gate:** I looked at the real page beside the SET-13 mockup. The bar is 2 px and covers the line in both. I also looked at the long names, the wrapped labels and the Clean box, before and after.
- **Page errors:** none.

Findings, not defects of this change:
1. **Very long names.** At 1000 x 640 a 255-character name makes the Clean box 706 to 735 px tall, so its buttons fall below the window. With hyphens this was the same before; without a break the box used to be off-screen sideways. Names of 120 characters fit (at most 590 px tall).
2. **Tab leaves an open confirm box.** From the last button, Tab goes to the page behind. Same before.
3. **`docs/03-design/SET-13/real/` pictures** need new shots after the merge; the handoff says so too.
4. **Handoff, spec gap 3** is out of date: SET-13 7c now lists the Sound icon's fade as left on purpose.
5. **The new tests read style rules, not pixels.** They catch the fix being removed, not a visual fault with another cause.

## 5. Not run, and why
- The real app window (WKWebView), real folders, a gamepad, a screen reader: only headless Chrome with sample data was used.
- The native tooltip as drawn: headless Chrome does not show it; the `title` text was checked.
- The Restore backup, Delete macro profile, Remove native game, Stop unpacking, Reset MAME key changes and Make previews again boxes. Restore did not open with the sample data; I did not try the others. All use the same component.
- The scoped switch inside the Library details panel: the panel shows none.

## 6. Traceability
- **Covered:** T-SET-1 to 12; T-STO-1, 2, 3, 4 and 9 to 15.
- **By unchanged rule only:** T-STO-5, 7 and 8.
- **Nothing to check:** T-STO-6.

## 7. Residual risks and recommendations
- Look once at the tab bar and one long folder name in the real app.
- The merge can go ahead. If `main` moves past a68ea88 in `ui/`, rerun the five test files and the build.
