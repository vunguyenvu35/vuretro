---
id: REPORT-DESIGNER-2026-12-21-REVIEW-PC-QUICKEXIT-1
status: final
date: 2026-12-21
author-role: designer
sources: >
  worktree .claude/worktrees/eng-quickexit, branch defect/PC-QUICKEXIT-1-quick-exit-message, head 70639ca (code d628d3f):
  docs/03-design/PC-QUICKEXIT-1/real/*.png (1280x800), real/1000x640/, real/720x800/ (30 shots, made by the Engineer with node scripts/ui-shots.mjs);
  docs/03-design/PC-QUICKEXIT-1/mockup/*.png; docs/03-design/PC-QUICKEXIT-1/screen-spec.md (approved 2026-12-21);
  ui/src/components/QuickExitCard.svelte, ui/src/lib/quickExit.js, ui/src/App.svelte, ui/src/lib/store.svelte.js, ui/src/lib/mock.js (read only);
  ui/src/components/Toasts.svelte (unchanged on the branch);
  docs/08-implementation/reports/engineer/2026-12-21-handoff-pc-quickexit-1.md
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); CD-025; CD-026; screen spec section 11 (to be filled after the merge)
---
Role: designer

# Screenshot review: PC-QUICKEXIT-1, the "closed right after it started" card

Verdict: **differences**. The card itself matches the mockups and the measured criteria at every size shown (place, width, paddings, column, gaps, Home slot, strings). One defect: the toast stack is not lifted above the card in non-Home views (section 2.3, VQ-13, VQ-14), found by reading the code because no real screenshot shows that state. Everything else that differs is acceptable, and the reasons are given below. I do not declare PASS; the Tester does.

## 1. How it was reviewed
- I compared the real shots with the mockups side by side, then measured pixel runs with ImageMagick (`magick ... txt:`): the card border `#1C2130` against the surface `#0F121A`, the chip fill, and the content bands of the text column.
- I read the component and the strings module to check the strings and the states that have no screenshot (hover, focus, toast).
- The worktree was not edited.

## 2. Measurements (real page)
| Check | Expected | Real (measured) | Result |
|---|---|---|---|
| VQ-1 corner, 1280x800 | right 20, bottom 20 | card x 880..1259, y 564..779: right gap 20, bottom gap 20 | matches |
| VQ-1/3 at 1000x640, 720x800 | right/bottom 20; width 380 | x 600..979 (1000), x 320..699 (720); bottom border at H-21 | matches |
| VQ-2 width | 380 | 380 | matches |
| VQ-6 chip offset | 15; 13 | chip x 895..924, y 577..606: 15; 13; 30x30 | matches |
| VQ-7 X | right inset 13, 24x24 | the text column's right edge (button "Show in folder", last pixel 1246, so edge 1247) = card right 1260 - 13; the X glyph is centred at 1235, the centre of a 24 px box 1223..1247 | matches |
| VQ-8 text column left | all equal (chip right + 12 = 937) | title 937, body 937, label 938 (glyph "L" side bearing), path 937 | matches |
| VQ-10 vertical rhythm | 6; 10; 4; 15 | 1 + 12 + 30 + 6 + 76 (4 body lines) + 10 + 28 + 4 + 34 (2 path lines) + 14 + 1 = 216 = measured height | matches |
| VQ-12 button | 28 high | y 699..726 = 28 | matches |
| Card height, OnlineFix 1280x800 | mockup 229 | 216 | acceptable, see D-A |
| VQ-15/16 Home 1280x800 | left 64, width 532, bottom = Play top - 16.8 | x 64..595 (532), y 459..653 (194.5 as in the spec) | matches |
| VQ-23 Home | chip inset 24u = 16.8; X/button right inset 16u = 11.2 | chip left 81 (17), button right 585 (11) | matches |
| VQ-24 Home | button 40u = 28 | 28 | matches |
| VQ-16 Home 1000x640 | 491.2 | x 50..540 | matches |
| VQ-19 Home 1000x640, long | card top >= frame bottom + 11.2 | ring bottom about 243, card top 255 (the Engineer's DOM value 254.8) | matches |

The Home card at 1280x800 is pixel-identical in geometry to `mockup/home.png` (same top 459, same chip, same button box 466..584 x 570..597); only the title text differs (fixture).

## 3. Strings (QX1..QX8), checked against `quickExit.js` and the shots
| # | Real | Result |
|---|---|---|
| QX1 | `${title} closed right after it started` | exact |
| QX1b | `The game closed right after it started` | exact |
| QX2 | `It ran for 4 seconds. No known cause was found; the log below may say more.` (shot `library-quick-exit-generic`) | exact |
| QX2b / QX2c | `It ran for 1 second. ...` / `It ran for less than a second. ...` | exact (code; no shot) |
| QX3 | `OnlineFix files were found next to the game (OnlineFix.dll, OnlineFix.ini). This copy needs the Windows Steam client running. A release with a built-in Steam emulator runs without it.` | exact |
| QX3b | same without ` ({files})` | exact (code) |
| QX4 | `It could not reach the Steam client. This copy needs the Windows Steam client running.` | exact |
| QX5 | `Log (the next launch replaces it)` | exact |
| QX6 | `logShown`, else `log` (`~/Library/Application Support/dev.vuvn.vuretro/logs/native.log`) | exact |
| QX7 | `Show in folder` | exact |
| QX8 | `aria-label="Dismiss"` | exact |
| unknown cause | QX2 | exact |

No shot contains raw tool output, a URL or `://` (VQ-43 judge in the scenario, and visually confirmed).

## 4. Differences
### Defect for the Engineer
**D-1. The toast stack does not move above the card in non-Home views (2.3, VQ-13, VQ-14).**
- Element: `ui/src/components/Toasts.svelte` `.stack` (not changed on the branch) while `.qx` is shown off Home.
- Property: the stack's bottom edge.
- Expected: the lowest toast's bottom edge is 10 px above the card's top edge (+/- 1), and the toast and the card share the same left and right edges (the 380 column), as drawn in `mockup/library-states.png`.
- Actual (from the code): the stack stays at `right: 20px; bottom: 20px; z-index: 120`, so a toast that arrives while the card is shown is drawn over the card's lower part (with the 216 px card, the about 60 px toast covers the path and "Show in folder"), above it, because its z-index is 120 and the card's is 40.
- Not seen in a real shot: no scenario shows a toast together with the card. The Engineer's handoff lists VQ-13/14 as not measured. Suggested proof for the fix round: a ui-shots variant with one toast shown over the card at 1280x800, measured against VQ-13 and VQ-14.

### Acceptable differences (with reason)
- **D-A. Corner card 216 px high, the mockup 229.** The mock's Windows game is "Mega Man X8", whose title fits on one line. The mockup's BBTAG title takes two lines (+13 = 43 - 30, since the title row is max(chip 30, 5 + 19 x lines)). The sum of the measured parts equals 216 exactly, so the layout is the one specified.
- **D-B. Fixture text differs from the mockups** (Mega Man X8 instead of BlazBlue Cross Tag Battle; the long case has a 95-character title, `onlinefix.DLL` as the third file, and a 109-character path under `~` instead of the mockup's `/Volumes/...` path). The geometry rules are the same. 720x800 long: 320 px vs the mockup's 303, because its path wraps on 4 lines instead of 3 and the body on 5 lines.
- **D-C. Glyph shapes and weights differ slightly** (the path looks lighter in the real page, and the button text is a little narrower). The real page loads the bundled `Inter Variable` and `JetBrains Mono Variable`, while the mockup fell back to the machine's fonts (spec section 10 warned of this). Sizes, line heights and weights match section 3: path 12/17 mono, button 500.
- **D-D. Home 1000x640 long case: the card reaches the limit line and scrolls, and its last path line is cut at the card's bottom edge.** This is the overflow behaviour that 3.2 allows: the top stays 11.8 px below the frame (>= 11.2), and the bottom stays at Play top - 24u. No scrollbar shows in the shot because headless Chrome hides scrollbars, so whether the scrollbar is visible was not verified. A design note for later, not a defect: a cut line with only an overlay scrollbar gives a weak hint that there is more. It only happens with extreme text at the smallest desktop size. If it shows up with real titles, a follow-up could add a bottom fade; that would be a new design decision, not a fix.
- **D-E. Home at 720x800 uses u 0.5 (text 10 px, below the 14 px reading floor of 3.2).** This is the app-wide Home rule below 1000x640 (UI.md "One scale number": floor 0.5 below, the 200 % zoom case), and every other Home element scales the same way. The size is not one of the spec's Home states, and the card follows the page.
- **D-F. `runSecs` that is not a number gives the body without the run sentence** ("No known cause was found; the log below may say more."). The spec says "any other value also gives QX2"; for a value with no number, QX2 cannot be formed without inventing one. The body is never empty, which was the rule's purpose, and the backend never sends such a value. Accepted; I will write this reading into section 11.
- **D-G. Grid column `minmax(0, 1fr)` instead of `1fr`.** It is equivalent for the layout and enforces the no-horizontal-overflow rule (VQ-26/27) more strictly.
- **D-H. `library-quick-exit-esc.png` and `library-quick-exit-x.png` are the same image** (the page after the card went). Expected, since both end states are identical.

## 5. Not reviewed (no real shot of the state); for the Tester's measurements
Hover and focus (VQ-30..33, and the Home ring as in `mockup/home-compact.png`), toast stacking off Home (VQ-13/14, the D-1 defect) and the Home toast hiding (VQ-25), sidebar rail vs expanded (VQ-4), 400 and 300 px widths (VQ-3), Home 1920x1080 and 640x400 (VQ-15/16/21), motion and reduced motion (VQ-40/41; the source has a 200 ms opacity keyframe and `animation: none` under reduce, which matches), contrast on screen (VQ-29). I read the code only for these states; nothing of them was seen rendered. Also not verified: a real app window (WKWebView fonts, overlay scrollbars), a pad, a screen reader.

## 6. After the merge
Section 11 of the screen spec gets D-A..D-F, and D-1's outcome after the fix round. UI.md gets one line for the card (placement, lifetime, no timer).

## Round 2 ruling (DEF-QEXIT-02, Tab order vs VQ-42)
Ruling: **(a)**. Section 5 stands as approved ("Show in folder", then X). The Engineer moves the X button after the path in the DOM, keeping it drawn in row 1, column 3 of the grid (explicit `grid-row`/`grid-column`), and VQ-42's expected text changes so that "✕" comes last.

Reasons:
- Keyboard: the useful action ("Show in folder") is the first Tab stop; dismissing is the fallback, and Esc already dismisses from inside the card.
- Screen reader: the card is `role="status"`, `aria-live="polite"`. With the X in the middle, readers that announce a live region's contents put "Dismiss, button" between the title and the cause. With the X last, the message reads title, cause, log, action, then the dismiss control.
- Consistency: `Toasts.svelte` already puts its X after the body, so its DOM and Tab order are content first, X last. `DownloadBanner.svelte` has its X in the head, but there it is the only control, so no Tab order is at stake.

The ✕ glyph: unchanged. The button keeps `aria-label="Dismiss"`, which replaces its text content as the accessible name, so the glyph is never read. It is not wrapped in an `aria-hidden` span. That keeps the VQ-35 check (`<button ... aria-label="Dismiss" ...>✕</button>`) valid as written. VQ-42 measures the drawn text with tags removed, so the ✕ stays in its expected strings, at the end.

New VQ-42 expected values (the `text()` helper of `QuickExitCard.render.test.js`, `SHOWN` as in the test):
- onlineFix: `BlazBlue Cross Tag Battle closed right after it started OnlineFix files were found next to the game (OnlineFix.dll, OnlineFix.ini). This copy needs the Windows Steam client running. A release with a built-in Steam emulator runs without it. Log (the next launch replaces it) Show in folder ${SHOWN} ✕`
- steamClient: `Sample Tycoon closed right after it started It could not reach the Steam client. This copy needs the Windows Steam client running. Log (the next launch replaces it) Show in folder ${SHOWN} ✕`
- unknown, 4 s: `Mega Man X8 closed right after it started It ran for 4 seconds. No known cause was found; the log below may say more. Log (the next launch replaces it) Show in folder ${SHOWN} ✕`
- unknown, 0 s, no title: matches `/^The game closed right after it started It ran for less than a second\./` and `/ ✕$/`

The VQ-42 row in the screen spec still holds ("QX1 + QX2/QX3/QX4 + QX5 + path + QX7", exact). That row lists the text strings, not the X. At the merge I will add this to section 11: "the X is last in the DOM and drawn in row 1, column 3". The section-5 todo test (Tab reaches "Show in folder", then the X, and the X keeps its cell) becomes a real test. Visual check: the shots must stay identical to round 1, with the X's box unchanged (VQ positions of the X, +/- 0.5 px).
