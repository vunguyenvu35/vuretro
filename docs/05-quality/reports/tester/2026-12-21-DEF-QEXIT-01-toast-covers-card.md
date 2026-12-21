---
id: DEF-QEXIT-01
status: draft
date: 2026-12-21
author-role: tester
sources: docs/03-design/PC-QUICKEXIT-1/screen-spec.md (2.3, VQ-13, VQ-14, mockup library-states); ui/src/components/Toasts.svelte; ui/src/components/QuickExitCard.svelte
links: PC-QUICKEXIT-1; TEST-PC-QUICKEXIT-1-r1 (docs/05-quality/reports/tester/2026-12-21-test-pc-quickexit-1.md)
---
Role: tester

# DEF-QEXIT-01 — Off Home, a toast covers the bottom of the quick-exit card (log path, part of "Show in folder") instead of stacking 10 px above it
- Severity: minor   Priority (PM): P3 (proposed)
- Commit: 70639ca (code d628d3f), clean `git archive` extract   Environment: macOS, headless Chrome through the CDP, built `ui/dist` with the mock backend, 1280x800
- Found in: r1, VQ-13 / VQ-14 (the Engineer listed them as not measured)   Owner: Engineer   Status: closed (verified in r2 on 90dee83)   Frequency: always (3/3)

## 1. Steps to reproduce
1. `npm run build` on the extract; serve `ui/dist`; open `/#library,quickexit=onlinefix` at 1280x800 (the mock sends a quick exit after 600 ms).
2. When the card is shown, open Cores & BIOS from the sidebar (the card stays: it is not Home) and press "Check for updates" (the mock answers "All cores are up to date", an info toast of 4.2 s).
3. Measure the boxes of `.toast` and `.qx` (`getBoundingClientRect`).

## 2. Expected result
Screen spec 2.3 and VQ-13/VQ-14: "the stack stays bottom right and sits above the card: the lowest toast's bottom edge is 10 px above the card's top edge"; same left and right edges. Mockup `mockup/library-states.png` shows the toast above the card.

## 3. Actual result
Card `{left 880, top 564, right 1260, bottom 780}`; toast `{left 880, top 720, right 1260, bottom 780}`. The toast's bottom is 216 px below the card's top (wanted -10 px, i.e. 554), so the toast (z-index 120) lies on the card's last 60 px: it hides the log path and the lower half of the log row. VQ-14 (same left and right edges) holds. Screenshot: `docs/05-quality/reports/tester/2026-12-21-DEF-QEXIT-01-toast-over-card.png`.

Cause (read): `Toasts.svelte` `.stack` is `position: fixed; right: 20px; bottom: 20px` whatever is shown; nothing moves it above `.qx`.

Why it matters in the main case: `play()` shows "Started <game>" (4.2 s) and, for a Windows game with no pad connected, a 9 s "No gamepad is connected…" toast; a game that quits in about 4-5 s (BBTAG) gets its card while that toast is still up, so the log path the card exists to give is hidden for its first seconds. Error toasts last 8 s. Nothing is lost for good (the toast goes; the card stays), hence minor.

## 4. Failing test / test to add
A ui-shots variant (for example `library:quick-exit:toast`) that raises a toast while the card is shown and judges VQ-13 (lowest toast bottom = card top - 10 +/- 1) and VQ-14; a render or source test that the stack is offset by the card's height when `app.quickExit` is set off Home.

## 5. Notes on cause
Possible fix (Engineer's choice, design's rule): when the card is shown off Home, give the toast stack a bottom of `20 px + card height + 10 px` (for example a CSS variable set from the card's measured height), as screen spec 2.3 describes.


## 6. Retest
r2 on 90dee83 (clean `git archive` extract, TEST-PC-QUICKEXIT-1 r2 section of 2026-12-21-test-pc-quickexit-1.md): fixed. toast 10.0 px above the card at 1280x800, 1000x640 (long card), 720x800, 400 and 300 px wide, one and two toasts; the stack returns to 20 px when the card goes; Home rule VQ-25 unchanged.
