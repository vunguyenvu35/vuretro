Role: tester
---
id: DEF-W3A-01
status: open
date: 2026-12-08
author-role: tester
severity: minor
sources: docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3a.md
links: docs/03-design/UI-09/real/w3a-before, docs/03-design/UI-09/real/w3a-after
---
# DEF-W3A-01: the committed-to-be before/after PNGs were shot in different ui-shots modes, so they differ in the details panel

- Severity: minor (evidence quality; no product effect). Owner: Engineer.
- Found: comparing `real/w3a-before/library-menu-*.png` with `real/w3a-after/library-menu-*.png` pixel by pixel: 51,869 pixels differ in `normal`, spread over the details panel (x 1008-1277, y 58-753, 8 px layout shift) and the scrollbar column, not only the Windows blue.
- Cause (reproduced): `before` is byte-identical to a targeted run (`--hide-scrollbars`, no scenario with a window height), `after` is byte-identical to a run that includes the `sidebar:*short*` scenarios (real scrollbars, `ui-shots.mjs` omits `--hide-scrollbars` when any scenario has `height`), so the details panel is 8 px narrower. The old UI (main) shows the same difference between the two modes (tester's own build of main: full-run vs targeted run = 28,318 px, identical region). The product code is not the cause.
- With equal modes the difference is only the Windows blue: old full run vs new full run, `normal` 23,551 px in x 22-961, y 293-493 (sidebar Windows icon and Windows tile); targeted old vs new with step 1 only, step 2 only: 0 px.
- Expected: before and after PNGs of one item are shot in the same mode so that "unchanged apart from the Windows blue" can be seen by anyone with a pixel diff. Suggested fix: regenerate `w3a-after` with the same targeted command used for `w3a-before` (and say the mode in the handoff). Also worth a backlog note: the same scenario gives different PNGs depending on the other scenarios in the run (pre-existing harness trait).
