---
id: DEF-UI32-01
status: open
date: 2026-12-09
author-role: tester
sources: 4 runs of `node scripts/ui-shots.mjs --item UI-32 home:drag` at 1280x800 on the clean tree (HEAD 608b847 plus the TA/Designer's uncommitted edits); my own CDP probe of the same drag
links: docs/05-quality/reports/tester/2026-12-09-test-UI-32.md, scripts/ui-shots.home.mjs (line 959-989, `layouts()`), scripts/ui-shots.lib.mjs (`homeDragProblems`)
---
Role: tester

# DEF-UI32-01 - `home:drag` fails intermittently on "3 layouts over a short drag, wanted at most 2"

- Severity: minor (test instability; the behaviour it guards measured fine)   Priority (PM): P3
- Evidence: four runs of `home:drag` at 1280x800 on the clean build: run 1 FAIL ("3 layouts over a short drag, wanted at most 2 (the strip moves by transform only) (at: ---- page 4)"), runs 2, 3 and 4 ok ("2 layouts"; once "1 layouts" in a mutant run). The same line also appeared in the output of one mutant run next to real failures.
- My own measurement of the guarded behaviour: 12 fresh runs of a 48 px drag with `Performance.getMetrics` LayoutCount (same counter, same page): 0 layouts each time (0 0 0 0 0 0 0 0 0 0 0 0). So the strip does not lay out during a short drag; the extra layout the scenario sometimes sees comes from something else in its window (a cover or image decoding, a timer, the previous step of the scenario), not from the drag.
- Expected: the scenario is deterministic (the Engineer's handoff reports it green every time); a gate that fails 1 run in 4 will teach people to rerun it.
- Suggested (Engineer): count layouts over a window that starts after covers and the previous step are settled (wait for network/decoding idle or two quiet frames), or allow the budget the TA gave plus a margin, or take the minimum over a few repeats.
- Not fixed by me.
