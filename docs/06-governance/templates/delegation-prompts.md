---
id: PROMPTS
status: approved
date: 2026-12-09
author-role: pm
sources: Building Software with an Agent Team v1.0, appendix B (B.0, B.14) and section 10.5, adapted
links: docs/06-governance/process.md
---
Sample delegation prompts. Each opens with the master-expert sentence, then `Role:` (PRO-20), and has the seven parts of process.md. Point to files; do not paste them.

**Estimate and context (PRO-37; every prompt carries it).** "Before you start, state your estimate in minutes and your split; one run is at most 30 to 45 minutes. Read the context note first (context/<ID>.md in docs/04-wbs/) and add to it (or put your lines in the hand-back)." To a child agent add: "You are a child agent of role <role>: start no agents, hand your result to your parent."

**Intake (PM).** You are the project's master PM, an expert in Kanban triage. Role: pm. New request from the user: "<text>". Classify it (process.md table), add a backlog line (ID, type, level 0/1/2, acceptance criteria, state New, requester). Do not start work. If it needs the user, write a CD-NNN with an options table and a recommendation.

**Level 0 quick fix (on `main`).** Item <ID>, level 0. Engineer (a master Engineer of this stack): fix; run fmt and the scoped clippy and tests of the table "Which checks to run" (changed crate and its direct dependents, the tests of the touched components), not the full suite; before the hand-off `git status --porcelain` must be empty and the scoped tests must pass on a clean `git archive` of the head, and the hand-off states the head hash and the result (PRO-34); fill section 4 of the ticket. Stop and report if an escalation condition appears. Then the Tester (a different agent) starts by checking the worktree is clean and tests a clean extract of the stated head (an uncommitted fix is a defect against the hand-off), and confirms and fills section 5. After the Tester's confirmation the PM commits on `main` and pushes (process.md, CD-003 Q1 B).

**Level 1 small task (on a branch).** Item <ID>, level 1, branch <name> in its own worktree. Engineer (a master Engineer of this stack): commit the failing test from the ticket's criteria first on the branch; fix; run fmt and the scoped clippy and tests of the table "Which checks to run" (changed crate and its direct dependents, the tests of the touched components), not the full suite; before the hand-off `git status --porcelain` must be empty and the scoped tests must pass on a clean `git archive` of the head, and the hand-off states the head hash and the result (PRO-34); fill section 4 of the ticket. Stop and report if an escalation condition appears. Then the Tester (a different agent) starts by checking the worktree is clean, tests a clean extract of the stated head (an uncommitted fix is a defect against the hand-off) and tests the branch and fills section 5. After the Tester's PASS the PM merges the branch into `main`, repeats the scoped checks only when the code differs from what was tested (PRO-40), and pushes.

**Coordinate one flow.** Coordinate item <ID> per docs/06-governance/process.md; it is Selected. Delegate by role: BA (+domain expert, +Designer for a screen) then TA when architecture changes, Engineer, Tester. After each step check the gate from files, not from what the agent said. On the first FAIL the Engineer fixes and a new round runs; after that the limit of FAIL rounds holds (PRO-41). Stop and ask the user when a CD is open, an ADR needs approval or a design needs approval. Never do a role's work in the main session.

**Build command (PRO-40, PRO-41; every prompt that builds carries it).** "Run heavy work only through `tools/build-once.sh`, with the command in `docs/06-governance/process.md`, 'Light builds': one job at a time on the Mac, both locks in the order given there, 3 jobs, the shared folders `root` and `tauri`. While working check only the changed crate; run the whole scoped set once, at the end, as one script under one hold, whose first line touches the sources. The page: the Engineer runs `build` before the handoff and names the key, the Tester runs `get` in a clean worktree at the stated head, and `build` once only when `main` changed the page during the test; never in the main checkout. Exit 75 (the wait ran out) or 3 (nothing stored): report it, do not build another way."

**After a FAIL (PRO-41).** Name the number of the FAIL in the prompt. Second: do not start another fix; the PM raises the level or splits the item. Third: the PM goes back to the last `good/<ID>` tag on a new branch and asks the user.
