Role: tester

---
id: TEST-DES-17-on-main
status: final
date: 2026-12-23
author-role: tester
sources: docs/04-wbs/backlog.md (DES-17 row), docs/03-design/DES-17/screen-spec.md, docs/05-quality/reports/tester/2026-12-08-test-DES-17-r6.md and -r7.md, git history of main (2ff8205) and of branch worktree-agent-ab89465dde5fddb3a (38b609e), handoffs DES-17 r7 as stored in 590fb04 and in 38b609e
links: DES-17 (docs/04-wbs/backlog.md)
---
# Check: is DES-17's PASS r7 on main? Verdict: r7 on main (backlog correct; the branch is a leftover)

Asked by the stakeholder (2026-12-23) through the PM. Read-only check; main at 2ff8205.

## Verdict
**r7 on main (backlog correct; branch is leftover, safe to remove).** The r7 that the Tester passed is on main as 590fb04 (with its squash twin 0bc201f). The five commits on `worktree-agent-ab89465dde5fddb3a` are a *different*, earlier-abandoned r6/r7 line of the Engineer (an edge-straddling handle) that was never tested and whose design the user rejected. Removing the branch is the PM's call; nothing on it is wanted on main.

## Evidence
- Two parallel "r6/r7" lines exist, both forked after r5 (merge base 3248d0d, "DES-17: test report r5 (PASS)", 2026-12-08 00:08):
  - Branch line (00:09-00:15): cc50c66 (test, logo-centred), 580ad8d (`.fold` top `calc(var(--strip)/2 - 12px)`, right 6px, 24x24), 2a6b347 and 519dbdd (tests for edge-straddling and width sweep), 38b609e (`.fold` `right: -14px`, 32x28, opaque `--surface` with `--border`, sits on the sidebar's edge line, glyph widened to a 24x20 viewBox, the 175px container rule removed). Its r7 handoff (in 38b609e) says "Branch: worktree-agent-ab89465dde5fddb3a (main 3248d0d + r6 + r7)", sources "bigger and longer, overlapping the edge line".
  - Main line (00:25-00:36): 6a40671 (r6: flush `right: 4px`, rail column), r6 tests (fef0cf8, cfa5125, 96a61a2, 81ceb1c), 590fb04 "(DES-17 r7, Tester PASS)" and 0bc201f. Its r7 handoff (in 590fb04) says "Branch: feat/des-17-r6", sources "Tester FAIL of r6 ... DEF-001": overlay scroll thumb.
- The r7 test report (2026-12-08-test-DES-17-r7.md) passed R1 "button flush, 4 px, never overlapping", R3 rail column at x 31.5, R4 hidden scrollbar / overlay thumb; links the handoff whose text is the main one. So r7 tested the main line, not the branch. The r6 report (FAIL, DEF-001) likewise measures `right: 10 to 4`, i.e. the main line.
- No Tester report covers the branch's edge handle (grep of tester reports for DES-17: r1, r2, r3, r5, r6, r7, DEF-013, DEF-001; none mentions the 32x28 edge handle or `right: -14px`).
- The screen spec on main (line 26) records: "Rejected by the user (twice, r4 and again at r6): the edge tab ... and the alternative 'tab centred in the brand row on the edge'". The branch's 38b609e is that rejected edge placement.
- `git cherry -v main <branch>`: all five `+` (not patch-equivalent), expected, since main took another design. Per commit:
  - cc50c66, 580ad8d (logo-centred 24x24 button): not on main, superseded by 6a40671 (28x28, top 8, right 4).
  - 2a6b347, 519dbdd (tests for edge handle and width sweep): not on main; the main tests are `foldProblems` r3/r6, `railAlignProblems`, `scrollbarProblems`.
  - 38b609e (edge-straddling handle): not on main; rejected design.
- Main code today (ui/src/components/Sidebar.svelte): `.fold { position: absolute; top: 8px; right: 4px; ... width: 28px; height: 28px; ... background: none; color: var(--faint) }` (line 535-537), same rule as in 590fb04; `.navwrap`, `nav::-webkit-scrollbar { display: none }`, `.navthumb` with 0.3s fade and reduced-motion rule (lines 466-475, 237, 320), same as 590fb04. Later commits (f4c3269, 573443a, c30e63f, 711a21f, 896b038) changed hover colours (`--hover`) and other sidebar parts, not the fold placement or the thumb.

## What a user sees today on main (from the code, not run)
Expanded: a quiet 28x28 panel-and-chevron button inside the sidebar at the top right of the brand row, 4 px clear of the sidebar's right border, always visible, filled and bordered on hover. Rail: a full-width row under the logo, centred on the icon column. The list has no native scrollbar; a thin 4 px thumb appears only while scrolling and fades about 1 s later. This is what r7 passed and what the backlog row describes. What the user does not see (branch only): a larger 32x28 handle straddling the sidebar's edge line at logo height.

## Checks
- run: `node --test scripts/ui-shots.test.mjs` in a clean `git archive` extract of main 2ff8205 (scratchpad): 112 pass, 0 fail, including the seven DES-17 tests (r3 foldProblems, r6 gap and rail column, r7 short-window scenarios and scrollbarProblems). These are pure-function tests of the measurement checks, not of the page.
- run: git comparisons (`git log main..branch`, `git cherry -v`, `git log --grep=DES-17 main`, `git show` of the branch commits and of 590fb04).
- skipped: `node scripts/ui-shots.mjs` real-page shots and measurements: the task is read-only, no app or browser to be driven; the code rules on main are identical to the tested 590fb04, so the r7 measurements stand.
- skipped: `npm run build`, cargo: no code changed; this is a history check (CD-006).

## Not verified
- The page was not rendered: what the user sees is read from the CSS, not seen. The real Tauri/WebKit window was never verified for DES-17 (already so in r7; the backlog row says the user is to check it).
- Whether later hover-colour changes (c30e63f, 573443a) alter the look of the fold button's hover beyond the colour token was not measured.
- The worktree directory itself was not inspected or touched.
