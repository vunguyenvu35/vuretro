---
id: DEF-W3C-09
status: new
date: 2026-12-09
author-role: tester
sources: docs/03-design/UI-09/screen-spec.md (15.3 rulings a, b, c; V105, V106)
links: docs/05-quality/reports/tester/2026-12-09-test-UI-09-W3c-r2.md
---
Role: tester

# DEF-W3C-09 — A toast on Home takes the pointer and covers the Stop button, half of the banner text shows above it, and the toast and banner have no `title`
- Severity: minor   Priority (PM): P3 (proposed)
- Commit: branch ui-09-w3c (uncommitted, r2)   Environment: macOS, Chrome 158 headless, mock (`#home,slow`)   Frequency: always
- Found in: W3 step 5 retest r2, 15.3 (r2 text written by the Designer during the retest): (a) toast full text also in a `title`; (b) the toast has `pointer-events: none` so the Stop button under it stays clickable; (c) the banner's second line has its full text in `title`/`aria-label`  Owner: Engineer   Status: new
## 1. Steps to reproduce
Open `/#home,slow`, press Enter twice (start the game), wait 1.2 s; read `document.elementFromPoint` at the centre of `.banner .stop` (script `r2/banner.mjs`), look at the picture.
## 2. Expected result
(b) The element at the Stop centre is the Stop button even while the toast is up. (a), (c) `title` on the toast and the banner lines.
## 3. Actual result
At all four windows, for the short and the long title, the element at the Stop centre while the toast is up is the toast body (`in toast: true`); after the toast leaves (about 4 s) it is the Stop button. `.stack` is `pointer-events: none` but `.toast` is `pointer-events: auto`. No `title` attribute on `.toast` or `.banner` (grep of `Toasts.svelte`, `PlayingBanner.svelte`).
Visual, 1000x640 (`r2/banner-1000x640.png`): the toast is 44.5 px high over the 68 px banner, so the top 23 px of the banner stay visible and cut its first line ("Playing Sample Shooter") in half above the toast. It looks like a drawing glitch for 4 s. The same at 640x400 (`banner-640x400-long.png`). The numbers of V104/V105/V106 (positions, sizes, no overlaps with other things, banner returns to the same box) all pass.
## 4. Failing test / test to add
`home:states` step 0: elementFromPoint at the Stop centre is the button while the toast is up; the toast and banner carry a `title`; add a check that no part of the banner's text is visible above the toast, or hide the banner while the toast is up (Designer's choice).
## 5. Notes on cause
`Toasts.svelte` `.toast { pointer-events: auto }` inside `.stack.onhome`; set `pointer-events: none` on `.stack.onhome .toast` (the dismiss "x" then cannot be clicked on Home; the Designer's text accepts this: Tab/pad still reach it, or leave the x clickable and only the rest transparent). The half-visible banner line is a design question for the Designer (toast the same height as the banner, or the banner `visibility` while a toast shows).
