---
id: DEF-QEXIT-02
status: draft
date: 2026-12-21
author-role: tester
sources: docs/03-design/PC-QUICKEXIT-1/screen-spec.md (section 5, "Tab order"); ui/src/components/QuickExitCard.svelte
links: PC-QUICKEXIT-1; TEST-PC-QUICKEXIT-1-r1 (docs/05-quality/reports/tester/2026-12-21-test-pc-quickexit-1.md)
---
Role: tester

# DEF-QEXIT-02 — Tab reaches the card's X before "Show in folder" (the screen spec says "Show in folder", then X)
- Severity: trivial   Priority (PM): P4 (proposed)
- Commit: 70639ca (code d628d3f), clean extract   Environment: macOS, headless Chrome (CDP key events), `ui/dist` with the mock, 1280x800
- Found in: r1, extra keyboard case (screen spec 5)   Owner: Engineer (or the Designer, if the spec should follow the build)   Status: closed (verified in r2 on 90dee83)   Frequency: always (2/2: Library and Home)

## 1. Steps to reproduce
Open `/#library,quickexit=onlinefix` (and `/#home,quickexit=onlinefix`); when the card is shown press Tab repeatedly (real `Input.dispatchKeyEvent`), noting which card element gets the focus first.

## 2. Expected result
Screen spec 5: "Tab reaches 'Show in folder', then X."

## 3. Actual result
Library: Tab 39 focuses the X (`.qx .x`), Tab 40 "Show in folder". Home: Tab 2 the X, Tab 3 "Show in folder". The X precedes the button in the DOM (row 1 of the grid). Focus rings themselves are right (VQ-32, VQ-33 measured).

## 4. Failing test / test to add
A render test that the card's focusable elements in document order are "Show in folder", then the X (or the Designer changes the spec sentence).

## 5. Notes on cause
DOM order in `QuickExitCard.svelte`. Moving the X after the log row in the DOM while keeping its grid cell (row 1, column 3) would satisfy the spec without a visual change; the Designer may instead accept X-first (it is also the order the screen reader meets them).


## 6. Retest
r2 on 90dee83 (clean `git archive` extract, TEST-PC-QUICKEXIT-1 r2 section of 2026-12-21-test-pc-quickexit-1.md): fixed. real Tab presses: "Show in folder" then the X on Library and Home; Shift+Tab back; X drawn in row 1, column 3 with its box identical to r1 (24 cases); VQ-42 strings per the Designer ruling (a).
