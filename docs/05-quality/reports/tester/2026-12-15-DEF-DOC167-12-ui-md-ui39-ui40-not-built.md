---
id: DEF-DOC167-12
status: draft
date: 2026-12-15
author-role: tester
sources: docs/03-design/UI.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12-r2.md
---
Role: tester

# DEF-DOC167-12 — UI.md lines 59-60 still say UI-39 and UI-40 are "not built yet"; both are on main
- Severity: minor   Priority (PM): to set
- Commit: main 61526d7 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep   Frequency: always
- Found in: r2 (main moved from 983efb8, the head of r1, to 61526d7 when UI-PCART step 6 was merged at 08:50; the documents were written against 983efb8)
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
1. Read UI.md line 59 (selected-tile cue, UI-39: "not built yet") and line 60 (system filter, UI-40: "not built yet"); the heading at line 43 now says "built".
2. Code: `ui/src/lib/homeLayout.js` has TILE 184, PITCH 212, floor 0.70; `Shelf.svelte` line ~220 draws "the one selection frame" (UI-39); `components/home/SystemMenu.svelte`, `TopBar.svelte` ("UI-40: the System button"), `lib/homeSystem.js` and `SystemFilter.render.test.js` exist; backlog rows UI-39 and UI-40 say merged to main (UI-39 8e5dfb6; UI-40 with the all-count test merged c1dcf81).
## 2. Expected result
The two bullets say built (and what was not verified on a real screen, as the backlog says), consistent with line 43 and line 61.
## 3. Actual result
Stale, and the page now contradicts itself: heading built, two bullets not built. SCREEN-INVENTORY section 7 passes this open to the PM or Tester: answered here.
## 4. Failing test / test to add
Re-read the two lines after the fix; no code test.
