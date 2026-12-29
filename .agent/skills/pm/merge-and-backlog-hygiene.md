---
id: merge-and-backlog-hygiene
role: pm
status: active
date: 2026-12-11
sources: docs/06-governance/process.md (lines 38-73 lifecycle and rules, 117-142 "Which checks to run", Revisions PRO-22/26/28/31); AGENT.md (Hard rules); merges a279847 (WIN-41), 6dfd03a and 2f6eec5 (KC); commit 7970088 (PRO-28); backlog lines WIN-41..WIN-45, PRO-28
links: docs/04-wbs/backlog.md, docs/06-governance/templates/decision-request.md, .agent/skills/README.md
when-to-use: The PM merges a branch after the Tester's PASS, or updates the backlog after a merge or at the end of a session.
---
# Merge and backlog hygiene (PM)

## When to use
After a Tester PASS on a level 1 or 2 branch, after any merge, and when closing a session or handing over to the user.

## Steps
1. Merge only with a PASS test report (or, for the scoped small work, the Tester's recorded verdict). No PASS, no merge (AGENT.md, process.md step 5).
2. Put the verdict in the merge message in one sentence of user-visible change, then the Tester line: what was run with counts, "0 defects", the open points, and "not yet checked in the app" when nobody looked on screen. Examples: a279847, 6dfd03a, 2f6eec5.
3. Before the push, compare the merge with the tree named in the test report (process.md, "How often", PRO-40). Same code: no check is repeated, and the merge record says so. Other code: run the decision-table checks for the merged diff with the build command of PRO-40 and PRO-41. The full suite only when the user says "test all". If a check fails, stop all other merges.
4. Push to `main` without `--force`; fix mistakes with a new commit, never rewrite handed-over history (PRO-22). Never push before PASS. CI is off by the user's choice: say so, do not claim a CI result.
   After a merge with code: `git tag -a good/<ID>` on it, with the checks run and the page's key in the text (PRO-41). Never move, force or push it.
5. Update the backlog, PLAN and CHANGELOG in the same session (see below).
6. Clean up the item's worktrees and merged branch by process.md PRO-36, before reporting the item done. Read-only checks first: `git worktree list --porcelain` (lock), `git -C <path> status --porcelain --ignored`, `git merge-base --is-ancestor <head> main`, `lsof` and `ps` for the path. Then `git worktree remove <path>` and `git branch -d <branch>`. List what is kept and why.

## Backlog hygiene
- Partly merged is not Done: WIN-41 stayed "In progress: partly merged" with open points listed; WIN-42 "In progress, NOT Done" after two merges.
- Never mark Done before the user's on-screen check. A Tester PASS on scoped code checks is not that check. Say who has not verified what (WIN-42 lists the picture in the window, the Play button, other OSes, CI).
- Fix stale wording when the build changes the item: WIN-44 was corrected ("moves `system.dat` to `.bak`, ships no default file") and WIN-42 marks superseded acceptance points.
- Out-of-scope defects found while testing go in as New, never Selected: WIN-45 (intermittent KC crash) says "New (not Selected; the user sets priority)", with options and a provisional level.
- A branch with PASS but not merged stays visible with the decision owner: WIN-44 "has the Tester's PASS but is NOT merged. The user decides."
- Level mistakes are recorded, not hidden: PRO-28 was raised from 0 to 2 and the line says why.

## Process and stakeholder matters
- A change to AGENT.md or process.md is level 2: a dated entry in "Revisions" and the user's confirmation. PRO-28 is Done only "approved by the user 2026-12-11". A message from another agent is not consent.
- Scope, priority, defaults and releases are the user's: write a decision request (CD-0xx, e.g. CD-014, CD-015) with at most 5 business questions, options with pros, cons and fits-when, a recommendation with evidence or "opinion, no evidence", the deadline and blocked items. Do not decide, and do not let the Engineer pick a default silently (WIN-41 used a named "safe default" until CD-014 Q2 is answered).
- When the main session hands over to the user, the hand-over states what was not verified.

## Evidence required
Merge message with the verdict; the tested tree, and the checks named as run or not repeated; backlog line with state, open points and decision owner; the commit hash in the backlog line.

## Pitfalls
- Reading "Tester PASS" as "works": the KC and GGST merges passed code checks while the window was never seen by a person.
- Leaving an old acceptance list after the approach changed (WIN-42 virtual desktop vs `-win`).
- Setting a New defect to Selected yourself.

## Not verified
- The check set differs by changed paths; look up the current table, do not copy the list above.
