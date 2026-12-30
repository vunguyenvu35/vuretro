---
id: PROCESS
status: approved
date: 2026-12-11
author-role: pm
sources: Building Software with an Agent Team v1.0, December 2026, and Agentic Software Delivery v1.1.0, 2026-12-10 (gap table in this file; v1.0: all chapters; gap analysis docs/06-governance/reports/pm/2026-12-09-process-gap-analysis-handbook-v1.md)
links: AGENT.md, docs/00-overview/context.md, docs/06-governance/decisions/CD-003.md, docs/06-governance/decisions/CD-004.md
---
# Delegation process

Every agent reads `AGENT.md`, then this file. A request moves through steps; each step has one role and a gate. A gate is a condition anyone can check by looking at a file or running a command.

## Intake and the life of a backlog item (PRO-22)
The PM classifies every new request before it enters the backlog:

| Type | Path |
|---|---|
| New feature, behaviour change | backlog "New" (the BA may analyse early); waits for the user's priority |
| Blocker or major bug in a released build | backlog with high priority; the user decides when it is inserted |
| Minor or trivial bug, small tweak | backlog, normal priority; usually level 0 or 1 |
| Technical debt | backlog, type `debt`, with its cost of leaving it and the condition for paying it back |
| Question, clarification | answered directly; if it leads to a change, it becomes a backlog item |
| Needs the user's decision | decision request `docs/06-governance/decisions/CD-NNN.md`, with a deadline; the blocked item says which CD |

States: New → Triaged (type, level, requester recorded) → Ready (Definition of Ready met) → Selected (the user's choice) → In progress → Awaiting test → Done; side states Blocked (with the reason, often a CD), Deferred (weekly ceiling, PRO-44: the reset time and what is left) and Cancelled (with the reason, never deleted). An agent never starts an item that is not Selected, however small or urgent it looks.

**Definition of Ready:** requirements or criteria with IDs; acceptance criteria written; the tests planned; no unfinished dependency; no open CD. **Definition of Done:** spec updated; tests green; checked by another role (the Tester); no licence or non-negotiable rule broken; documents (guide, UI.md, ARCHITECTURE, CHANGELOG when the user sees it) updated; and the affected document of the standard set (SRS, SAD, data dictionary, interface spec, test plan, RTM, glossary; PRO-33) is updated and the Tester checks it, or the item says why none is affected.

**One flow, one item.** A flow carries one backlog ID everywhere (at level 2, or where a branch is already used, branch `<type>/<ID>-<short-name>`; reports `<date>-<type>-<ID>-r<N>.md`, in `docs/<NN>/reports/<role>/` of the role that writes them). Anything else found goes to a new item, not into the running flow. An item bigger than about five days is split by the BA/PM into items that can be delivered and tested alone. A flow closes when the user has accepted it, the documents are updated and every follow-up has its own backlog item.

## Seven steps (level 2 with the full team; when: PRO-43)

| # | Role | Receives | Produces | Gate to the next step |
|---|---|---|---|---|
| 0 | Stakeholder (user) | An idea | Change Request `docs/01-business-analysis/templates/change-request.md` (or the user's message, recorded by the PM) | Clear enough for the BA |
| 1 | BA (+ domain expert, + designer for UI) | CR | Requirements with IDs and acceptance criteria in `docs/01-business-analysis/spec/` | Spec `status: approved`; every requirement has a verifiable criterion |
| 2 | TA (after the Designer's design, when there is a screen) | Spec | Technical design `docs/03-design/<ITEM>/tech-design.md`; an ADR proposal in `docs/02-architecture/adr/` when the architecture, a data format, an API or a dependency changes (else the TA records why not) | Design saved; ADR Accepted by the user |
| 3 | Engineer | Spec + TA design + tests (+ designer's spec and measurable criteria, when there is a screen) | Implementation plan (level 2, reviewed by the TA for conformance), tests first (red), then code, on a branch; handoff report | Tests green locally, the scoped checks of the table "Which checks to run" green, handoff report complete; for a screen: the Designer's spec exists and the screenshots of the real page are saved (see "Design gate") |
| 4 | Tester | Handoff report | Test report; one defect report per defect | PASS: all cases green, 0 blocker/major. FAIL: back to 3 |
| 5 | PM | PASS report | Backlog, PLAN, CHANGELOG updated; merge | CI green (while CI is on); the merge is covered by green checks of the table ("How often", below; the full suite only on "test all") |
| 6 | PM → user | The result | Short report: done, test results, open items, decisions needed | – |

There are no shortcuts except: no architecture change skips step 2 (the TA records why); small work uses a lower level. Never skip the Tester; never let the author merge or declare PASS.

## Levels (PM assigns at intake, records in the backlog; nobody lowers a level alone)

| Level | Examples | Conditions | Flow | Documents |
|---|---|---|---|---|
| 0 Quick fix | typo, wording, a data entry in a JSON file, a library patch bump | under ~30 min; no behaviour change the user sees; no security/data/API impact | Engineer fixes, existing tests green → Tester confirms (runs tests, reads the diff) → PM merges | small-work ticket in the commit/PR text + one backlog line |
| 1 Small task | minor bug, small tweak | half a day at most; behaviour fits in 1–3 sentences; no escalation condition | PM writes criteria → Engineer writes a failing test, then fixes → Tester tests → PM merges | small-work ticket `docs/06-governance/templates/small-work-ticket.md` |
| 2 Feature | everything else | size M/L or any escalation condition | the default path (PRO-43, below); the seven steps when a condition of "When the full team is needed" holds | default path: decision request, short spec, handoff and test reports; full team: the full set |

**TA involvement.** The TA enters at level 2 with the full team and at any item that changes a data format, an API, a dependency, a performance-sensitive path or cross-platform behaviour: design and ADR proposal after the BA spec and the Designer's design, before the Engineer's plan. At level 0/1 the TA is involved only on escalation.

**Escalation conditions (straight to level 2):** touches authentication, secrets, personal data; changes a stored data format, an API or a profile/recipe format; changes what the user sees by default or needs the stakeholder to decide; criteria cannot be written in 1–3 sentences; the estimate exceeds the level; or it FAILs twice (then see "Limit of FAIL rounds"). If a role finds one midway, it stops and asks the PM.

**Default path for level 2 (PRO-43; handbook 4.8, 4.9).** One agent writes, another checks with a clean context, and every decision is in a file.
1. The item has its ID and is Selected.
2. The Engineer writes a short spec with IDs and verifiable criteria in `docs/01-business-analysis/spec/`; the PM checks that the criteria can be verified before code starts, and the user's answers in the decision request are the approval. Business questions go through the PM into a decision request before any code, and the work waits for the answers. What could not be asked is marked as an assumption and listed for confirmation.
3. An item with a screen keeps the Design gate: the Designer's spec and mockup come first.
4. The Engineer writes the failing tests, then the code, on a branch, and the handoff report.
5. The Tester checks with a clean context, then the PM merges. All gates, the scoped checks and the limit of FAIL rounds stay as they are.

**When the full team is needed (PRO-43).** The seven steps apply when any of these holds; the PM writes which one in the backlog line:
- it touches authentication, permissions, payment, secrets or personal data;
- it changes a stored data format (also a profile or recipe format), a migration, an API or an ABI;
- it needs evidence for an audit: a trace from requirement to test and approver;
- its domain rules are too many for one agent to hold (for example Wine and game compatibility rules that need the domain expert);
- the score of handbook 4.12 is 9 or more, or it had its second FAIL on the default path.

Items already in progress finish on the path they started on.

**Never skipped, even at level 0:** a backlog item with an ID; work on a branch or in a separate change that the author does not merge alone; all existing tests green; a different agent (the Tester) confirms; a trail (ticket, or a commit that names the item).

## Rules that go with it
- Behaviour change: spec → tests → code, in the same change. Tests written first live on the feature branch.
- `main` is kept green. A merge is pushed only when green checks cover its code (section "Which checks to run", "How often"); if one fails, other merges stop.
- Parallel work: one worktree per role (`git worktree`).
- **Worktree cleanup (PRO-36).** After the merge and its checks, the PM removes every worktree of the item (role worktrees and temporary build or detached ones) and deletes its merged branch. The item is not reported as done until this is finished, or the report names each worktree kept and why.
  - Remove only when all hold: `git status --porcelain` is empty; its commits are contained in `main`; it is not locked; no running agent or process uses it; it is not work in progress; its ignored files (`git status --porcelain --ignored`) are only reproducible build output, because removal deletes them too.
  - Only `git worktree remove <path>` without `--force`, and `git branch -d` (never `-D`). Whatever fails a condition is not removed; it is listed for the stakeholder.
- Defects outside the scope go to the backlog, not into the change.
- Handoff report: "self-check results — not a PASS confirmation"; spec gaps are reported, expected values in tests are never edited to turn them green.
- Design gate (UI): an item that has a screen (any change a person sees) must have a design before step 3: a screen spec (`docs/03-design/templates/screen-spec.md`) and a mockup image (PNG), both in `docs/03-design/<ITEM>/`. The Designer writes them (since 2026-12-08; the Engineer no longer authors the screen spec), with the visual checks as measurable criteria (element, property, value, tolerance; states expanded/narrow/rail/hover/focus, light/dark); for a UI item at level 1/2 the Designer works before the tests are written, and the Engineer implements to that spec; for a new screen the user approves the design before it is built. The Engineer makes screenshots of the real page with `node scripts/ui-shots.mjs` (after `npm run build`; no app and no user data are touched) and saves them next to the mockup. The Designer reviews them against the mockup and lists differences; the Tester verifies the measurable criteria on them and records the comparison in the test report; a `Look` case is "unrun" only if the screenshot could not be made.
- Defect rounds are numbered r1, r2…; severities: blocker, major, minor, trivial.
- **Limit of FAIL rounds (PRO-41).** Only the Tester's FAIL counts, per item, from 2026-12-29 on; earlier ones do not count.
  - **First:** the Engineer fixes, a new round.
  - **Second:** the fixing stops. Level 0 or 1 is raised to level 2; a level 2 item is split by the PM with the BA into 2 or 3 smaller ones. Each has its own ID, criteria and test, and stays Selected. Every criterion of the parent is in at least one part, and the parent closes only when all parts have a PASS.
  - **Third, also in a part:** back to the last good state, and the PM asks the user: another way, less scope, or stop.
  - **Good state:** after a merge with code that green scoped checks cover (CD-006; not the full suite), the PM sets the annotated tag `good/<ID>` on it. Its text names the checks that were run and the page's key. These tags stay on this Mac and are never pushed. Before the first such tag, the last merge on `main` counts.
  - **Going back rewrites nothing:** a new branch from the tag; the failed branch and its reports stay. What is already on `main` is taken back with `git revert`. No force-push, and no tag is moved.
- Batching (PRO-22): several level-0 items of the same kind (five typos, three patch bumps) may share one change, each keeping its own ID in the ticket; never batch different kinds, because one FAIL holds the whole batch.
- History (PRO-22): never rewrite history that has been handed over or merged (no `--force`, no rebase or amend after handover); fix with a new commit. Amend or rebase only on your own unshared branch.
- Environment (PRO-22): installing or upgrading tools (toolchain versions, system libraries, global packages) is done only by the PM, with the commands logged in the report; other roles ask for it. Installing the project's own locked dependencies (`npm ci`, `cargo fetch`) is part of building and is allowed to every role.
- Minimal context (PRO-22): each agent reads `AGENT.md`, `docs/06-governance/process.md`, `docs/00-overview/context.md` (one page) and exactly the files its instruction points to, not the whole of `docs/`. Hand-off reports stay short: results and commands, never a copy of the spec.
- Stakeholder questions (PRO-22): a decision request asks business questions only (at most 5; split by topic); technical choices go to the TA as an ADR. A recommendation needs evidence; a recommendation from judgement alone is marked "opinion, no evidence", because the user may answer "as recommended". Say what is blocked and the deadline.
- Spikes (PRO-22): a spike's result is written into the ADR as environment, an item → result table, a one-sentence conclusion and the remaining work. What an agent could not run is listed in an "Honesty note" with the manual checks still needed.
- Process changes (PRO-22): `AGENT.md` and this file change only through a dated entry in "Revisions" below, approved by the user.

### Recorded exceptions (this is a one-person project)
- The stakeholder's answers to decision requests and the PM's updates of the backlog may be committed to `main` directly.
- Branch rule (CD-003 Q1 B, the user, 2026-12-09, "theo gợi ý đi"): level 0 is committed on `main` and pushed by the PM after the Tester's confirmation; level 1 and level 2 go through a branch (worktree), with the tests-first commits on it, and are merged by the PM after the Tester's PASS and pushed. In every case the PM pushes by itself without asking the user again (standing instruction of the user, 2026-12-07, kept); before the PASS nothing is committed to `main`, a push is never forced, and CI is watched until it is done (while the user keeps CI off, local checks only).
- Fast lane for level 0 is not adopted (CD-003 Q2 A: small fixes still use two agents, the author and the Tester); revisit when CI is back on.
- Tokens (CD-003 Q3 B): no backlog column; a report carries a "Tokens" note when the main session has the figure.
- Clean-room (CD-004 Q3 B): only when the user names a reference source as restricted, only the BA and the domain expert may read it, only to write plain-language rules in `docs/01-business-analysis/spec/`, and each reading is logged in `docs/01-business-analysis/spec/CLEANROOM-LOG.md` (date, source, what was read, which requirement it fed); the Engineer does not read that source.
- Commit messages keep the repository's style (one sentence about what changed for the user), not Conventional Commits.

## Aids from the handbook v1.1 (reference for the PM; they add no gate)
**Golden rules (handbook E.2).** The fourteen rules are already in `AGENT.md` and this file; two are read as this project decided: rule 13 ("the PM runs the full suite after every merge") is the scoped check of the decision table (CD-006), and rule 14 (fast lane) is not adopted (CD-003 Q2 A).

**Token economy (handbook 4.11, rules 1-8).** Already in force: levels by the condition table (1), minimal context pack (2), machine checks first, the Tester reads the local check results and the diff (4), short reports (5), batching (7), a limit of FAIL rounds (8, PRO-41). Not in force and not required: "do not call a second agent" (3; this project keeps the author and the Tester apart, CD-003 Q2 A) and a budget per level (no tokens column, CD-003 Q3 B). Rule 6, a smaller model for level 0-1 work and test reruns and a stronger one for level 2 analysis and design, is a choice of whoever launches the agent; the PM may suggest it in a delegation.

**Scoring (handbook 4.12; the handbook marks it as reference, not mandatory).** An aid at intake when the level is unclear, never a replacement for the level table or the escalation conditions, which stay a veto above any score. Score 0, 1 or 2 for size (up to 30 lines and 3 files / about half a day / larger), behaviour the user sees (none / one sentence / new or changed flow), clarity of the request (criteria exist / writable in 1-3 sentences / not yet), test coverage of the changed area (full / partial / none), blast radius (1 module / 2-3 / many or external) and reversibility (revert is enough / data or config to clean / hard). Total 0-2: level 0; 3-5: level 1 (one agent works, one checks); 6-8: level 1-2 with the BA, Engineer and Tester; 9-12: level 2, all steps; too big for one item: the BA splits it. The PM may note the score in the backlog line. No anchors yet: pick them at the next retro from past items, and adjust after about 20 items.

## Delegation instruction (seven parts)
Role · Task and ID · Read first (point to files, do not paste) · Outputs (file and template) · Limits (what it must not do) · Done criteria (checkable by someone else) · When to stop and report. It also names the context note and asks for the estimate and split (PRO-37). One instruction, one role, one task; a business choice goes first into a decision request. A prompt that builds Rust also carries the command of PRO-40 (below).

**Role guarantee (PRO-19).** Every delegation sets `subagent_type` to the role of the task: pm, ba, designer, ta, engineer, tester or domain-expert (only exception: the two helpers of PRO-42); the general-purpose agent is never used for a role's work. The first line of every handoff, test, design and defect report and of every subagent hand-back is `Role: <role name>`. A report without that line is treated as run with the wrong role: the PM or main session re-delegates the task to the right role.

**Two small helpers (PRO-42).** `scribe` and `test-runner` run on a small model (haiku) and take over writing and running, never deciding.

| Helper | Called by | Does | Who decides and checks |
|---|---|---|---|
| `scribe` | the PM only | writes the exact words it is given into the backlog, a progress line or the CHANGELOG, in the PM's worktree | the PM decides state, level and words, reads the whole `git diff` before the commit, and commits |
| `test-runner` | the Tester only | runs the exact commands it is given and reports exit codes, printed counts and failures | the Tester chooses the commands, reads the output file and not only the report, and alone says PASS or FAIL |

- **The call:** one complete sentence of task with all paths, words or commands, no background story; a new agent each time, never continued. No estimate, no context note.
- **They are helpers, not roles.** They own no step, no gate and no document. The caller answers for the result, and the step still belongs to the caller's role (PRO-19): a role's work is never given to them. `subagent_type` is the helper's name, the report starts with `Role: scribe` or `Role: test-runner`, and the caller's report names what a helper did.
- **One level deep:** the caller is the role's own agent, not a child of it. They count among the 3 agents at a time and start none. A test-runner's heavy commands take the lock of PRO-41.
- **When not:** if writing the call takes as long as the work, do it yourself. A wrong result is done again by the caller, not by a second call.
- **Tally**, one line per use, kept by the PM from the callers' reports. After about five uses the PM tells the coordinator the numbers.

| Date | Helper | Task | Right first time, or done again (why) |
|---|---|---|---|

**Master-expert framing (PRO-20).** Every delegation prompt opens with one sentence that states the role as a master expert in its field (for the Designer, in the domain of the screen being asked for), and then gives the `Role: <role>` first-line instruction. The role definitions in `.claude/agents/` (canonical) and their tool-neutral copy in `.agent/roles/` carry the same framing.

**Short runs, child agents, shared context (PRO-37).**
- **Estimate first.** Before starting, each agent states an estimate in minutes and its split. One run lasts at most 30 to 45 minutes, and so does a single long command (a build, a soak); anything larger is split before it starts. A run that overruns stops at a clean point and hands back what is done, the evidence and what is left. This is an estimate of one run, not of the plan (CD-004 Q1 B stays).
- **Child agents.** A role may start child agents of its own role only (the PM also a `scribe`, the Tester also a `test-runner`, PRO-42), one level deep (the prompt tells the child that it is one, and a child starts none), at most 3 at a time. Parallel only for independent parts; one writer per set of files, each writer in its own worktree; Rust builds take turns (PRO-40). The parent checks and joins the results, signs the one report and names the parts; its children's worktrees fall under PRO-36.
- **No gate is skipped.** One parent Tester gives the single verdict and rechecks the evidence of the parts. Only the PM merges, and only one PM writes to `main` at a time.
- **Shared context.** Each item has one context note, `context/<ID>.md` beside the backlog in `docs/04-wbs/`, on the item's branch (template `templates/context-note.md`, at most 80 lines): what was read and what it says (`file:line`), findings, decisions, commands with results, what not to read again. Every agent of the cycle reads it first. One writer at a time: a child, or a role without write access, puts its lines in its hand-back and the parent or the next writer adds them. At level 0 the ticket or the backlog row serves. The PM deletes the note at the clean-up of PRO-36, once what must last is in the spec, the ADR or the reports.
- **Continue or start fresh.** An agent that already knows the item is continued by message while its context is not too full; otherwise a fresh one starts with the note.
- **Independence, clean context (PRO-43; handbook 4.4).** The Tester reads the spec, the diff, the handoff report and the check results, not the Engineer's conversation, drafts or reasoning. From the context note the Tester takes only facts (where things are, how to run them), never a conclusion as proof. The first test round of an item is a new Tester agent. For an item that needs the full team, use another model for the Tester when the tool allows it, and name the model in the test report.
- What enforces it: the `Agent` tool in the role files only makes it possible. "Same role only" and "one level" are written rules, because Claude Code ignores a type limit such as `Agent(engineer)` inside a subagent and has no time limit setting (its documentation, read 2026-12-24, not tried here). A hook could enforce the role; none is added.

**Weekly ceiling of the account (PRO-44; handbook 4.14).** All projects share one weekly limit; the ceiling is 90 % (the user, 2026-12-30; before: 80 %). A hook on this Mac (`~/.claude/usage-guard/`, outside this repository) measures it and acts:

| Weekly use | Handing out work | What the team does |
|---|---|---|
| up to 85 % | allowed; a warning when use is ahead of an even pace | ahead of the pace: priority items only |
| from 85 % | blocked, except to finish an item in progress: put `[finish <ID>]` in the instruction or message | bring running work to a safe stop |
| from 90 % | all blocked; a running agent has 15 more tool calls to commit and hand off, then stops | only the user can reopen |

- A blocked hand-out is not tried again in another way. The PM records the item as **Deferred** with the reset time and what is left to do.
- After the reset the PM proposes one order for the Deferred items; they go on when the user has approved it, not all at once.
- `~/.claude/usage-guard/usage-guard.py status` shows the figure. Only the user runs `allow-until`.

**Heavy work off this Mac (PRO-45; handbook 4.15).** Work that needs neither interaction nor this Mac may move to CI or a cloud session. Scoped checks while working, macOS app builds, signing, real games and Wine, and any private data (saves, ROMs, BIOS files) stay here. CI is off: before it is switched on again, the user sets a monthly spending limit. Green CI replaces a run by hand, never the Tester's PASS or the PM's merge.

**Light builds: one heavy job on the whole Mac, shared builds (PRO-40, PRO-41, with PRO-32).** The Mac must not overheat. Every role runs heavy work only through `tools/build-once.sh` (macOS; elsewhere plain `cargo` and `npm`). Rust, from the root of the worktree or extract:

```
export BUILD_ROLE=engineer        # or tester, pm
C=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target
tools/build-once.sh run taskpolicy -c utility env CARGO_BUILD_JOBS=3 \
  CARGO_TARGET_DIR=$C/root CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo ...
```

- **One lock,** the script's own; the old one (`.one-build`) is gone since 2026-12-29. A branch without the script calls that of the main checkout by its full path; `run` works from any folder.
- **Heavy** is: every `cargo` command except `cargo fmt`, `scripts/smoke.sh`, an app build, the whole `npm test`, a long set of page pictures. Single `node --test` files are not.
- **One at a time,** for all projects of this user account, low priority, 3 jobs. A second one waits by itself and names the holder. After 30 minutes it gives up with exit 75: report it, never build outside the script. A long wait belongs in the background. A script that builds runs under one hold as a whole. The stakeholder's `make dev` does not take the lock.
- **Two shared folders:** `root` for the workspace, `tauri` for `src-tauri` (its own workspace). None per item or per extract. They are git-ignored and apart from `target/`, which belongs to the stakeholder's `make dev`.
- **Old builds:** cargo takes a source file with an older time for built, also when another checkout built it. So a set of checks that decides (handoff, test, merge) runs as one script under one hold of the lock, and **the first line of that script** touches the sources of its checkout or extract (`find crates src-tauri/src -name '*.rs' -exec touch {} +`). Not before the lock: while waiting for it another checkout's build can come between (seen 2026-12-29). While working, touch and repeat when a result looks strange.
- **A test that fails only because it is slow** is repeated alone without `taskpolicy`, still under the lock, and the report names it.
- **App builds are collected:** one for several items, never one per handoff.

**One built page for three roles (PRO-41).** `ui/dist` is built once and reused; `build-once.conf` says what belongs to it. The key comes from the content of the page's sources, so a commit of documents or Rust keeps it.

| Role | Command | When |
|---|---|---|
| Engineer | `tools/build-once.sh build` | before the handoff, after the last commit and with `main` merged in; the handoff names the key |
| Tester | `tools/build-once.sh get` | before the page pictures. The Tester still runs every test and judges alone |
| Tester, one exception | `tools/build-once.sh build`, once | only when `main` changed the page during the test: merge `main` in a detached worktree and build there; the report says so |
| PM | `tools/build-once.sh build` | only when a page is needed after the merge |

- **No private files in `ui/dist` of a worktree:** our version of the script deletes what others added there (BUILD-ONCE-UPDATE-1).
- **`get` finds nothing (exit 3)** in any other case: the handoff goes back to the Engineer.
- **Where the Tester works:** the page in a clean worktree at the stated head (`get` needs a git checkout, and one under `.claude/worktrees/`, where the page finds `node_modules`), Rust in the clean extract of PRO-34.
- **Never `build` or `get` in the main checkout:** its `ui/dist` belongs to the stakeholder's `make dev`. The script refuses it (exit 5); leave it there.
- **An older `ui/dist` in your own worktree** is refused once in the same way. Look at it, then move it to `target/` of that worktree (git-ignored); do not delete it.
- **Not seen by the key:** packages changed by hand in `node_modules` (their list is seen). For Rust nothing is stored; cores (`cores/`) and downloads are outside too.
- **Handling the script:** do not pipe its output into `head` (it then says wrongly that nothing is stored). Set another `HOME` behind `run`, not before it, or the lock is another one. If only the script is ended, its command goes on and keeps the lock until it is done; the holder then shows as `?`. End the whole group, and only your own.

A prompt that builds carries the command (`templates/delegation-prompts.md`); the PM corrects one without it.

## Who owns which file
| File / folder | Owner |
|---|---|
| `AGENT.md`, `docs/06-governance/process.md` | the user + PM |
| `docs/00-overview/PLAN.md`, `docs/04-wbs/backlog.md`, `docs/06-governance/decisions/` | PM |
| `docs/01-business-analysis/spec/` (requirements) | BA; domain rules: domain expert; `docs/01-business-analysis/spec/tests/` and test plans: Tester |
| `docs/03-design/<ITEM>/` (screen spec, mockups, shot review), `docs/03-design/UI.md` | Designer |
| `docs/02-architecture/ARCHITECTURE.md`, `docs/02-architecture/adr/`, `docs/03-design/<ITEM>/tech-design.md` | TA; an ADR is decided by the user |
| `crates/`, `src-tauri/`, `ui/`, `crates/library/data/` | Engineer |
| `.claude/agents/` (canonical role definitions), `.agent/` (generated copy and guide for other tools; regenerate with the command in `.agent/README.md`) | PM, changed only through "Revisions" |
| `.agent/skills/<role>/` (verified procedures of that role; index and rules in `.agent/skills/README.md`) | the role named by the folder (one owner per skill); the README: PM |
| `docs/01-business-analysis/reports/{ba,domain-expert}/`, `docs/02-architecture/reports/ta/`, `docs/03-design/reports/designer/`, `docs/05-quality/reports/tester/`, `docs/06-governance/reports/{pm,main}/`, `docs/08-implementation/reports/engineer/` | the role named by the folder (a report is placed by its front matter `author-role`, else its `Role:` line, else the file-name type) |

## Roles in use
PM, BA, Designer (added 2026-12-08 by the stakeholder: screens, mockups, measurable visual criteria; no code, no PASS), TA (added 2026-12-08 by the stakeholder: technical design, SAD and ADRs, conformance review of the Engineer's plan; no code, no tests, no PASS), Engineer, Tester, domain expert (Wine / macOS / Windows-game compatibility). To add a role (PRO-22): it must own documents no role owns, block a gate, and need different permissions (answer all three, else it is an item on an existing role's checklist). Then four steps: define it with `docs/06-governance/templates/role-definition.md` in `.claude/agents/`; attach it (which step it joins, which gate it approves, file ownership, escalation conditions); record the decision as a dated entry in "Revisions" or an ADR, approved by the user; trial it on one real item and review it at the next retro. Handbook roles for services at scale (Reviewer, Security, SRE/DevOps, Data/DBA, Tech Writer) are not in use: see the gap analysis.

## Quality gates (checklist)
1. BA → Engineer: spec approved; IDs; verifiable criteria. 2. TA → Engineer: technical design saved; any ADR Accepted by the user. 3. Engineer → Tester: branch; tests green; the clean handoff of PRO-34 done (see "Clean handoff" below); the scoped checks of the table "Which checks to run" green; handoff report complete. 4. Tester: PASS = all green, 0 blocker/major, report saved. 5. PM → `main`: docs, backlog, PLAN and CHANGELOG updated; CI green. 6. PM → user: report. Design gate (items with a screen): Designer's screen spec + mockup + measurable criteria in `docs/03-design/<ITEM>/` before step 3 (user approves a new screen); screenshots of the real page for the Tester.
Before any push: the checks of the table "Which checks to run" below, scoped to the files in the push and the feature in work; when unsure, widen to the nearest covering scope and say what was not run; the full suite only when the user asks "test all".

## Which checks to run (decision table; PRO-25, PRO-26, PRO-40, CD-005, CD-006)
**Default: scoped testing.** Run only the checks and tests that cover the changed files and the feature in work; parts not touched are not run. The PM or the Tester weighs how much testing is appropriate (the Engineer does the same for the handoff). The **full suite** (`cargo test --workspace`, the `src-tauri` tests, the whole `npm test`, all ui-shots scenarios) runs **only when the user asks "test all"**; it is never an automatic requirement (not for a Cargo.toml change, not for a level 2 merge, not for a push).

Terms. "Crate checks" for a changed crate `X` = `cargo fmt --all --check` (cheap, always with a `.rs` change), `cargo clippy -p X --all-targets -- -D warnings`, and `cargo test -p X` (or the module/test filter that covers the change). "Dependents" = the crates that list `X` as a path dependency in their Cargo.toml (direct dependents only); run their clippy and the tests that exercise the changed API, by judgement. "Tauri checks" = the same commands with `--manifest-path src-tauri/Cargo.toml` (a separate workspace). Take the union of the rows that match `git diff --name-only`.

| Changed path | Checks (scoped) |
|---|---|
| `docs/**`, `docs/01-business-analysis/spec/**`, `*.md`, `AGENT.md`, `CLAUDE.md`, `.claude/agents/**`, `.agent/**` (including `.agent/skills/**`), `LICENSE` | none (re-read the diff) |
| `crates/**/*.rs` | Crate checks of each changed crate, plus clippy and the relevant tests of its direct dependents; for core, library, controls, settings, play or procon also `cargo check` in src-tauri (it depends on them by path) and the src-tauri tests that touch the changed API. A leaf crate (`runner`, `test-core`) has no dependents |
| `src-tauri/src/**`, `src-tauri/build.rs`, `src-tauri/capabilities/**`, `src-tauri/tauri*.conf.json` | Tauri checks for the changed module (its clippy; its tests that cover it) |
| `crates/core/data/*.json` | `cargo test -p vuretro-core` (the registry tests); the tests of a dependent only if it reads the changed entries; no fmt or clippy |
| `crates/library/data/*.json` | `cargo test -p vuretro-library` with the filter of the changed file (`pc_recipes`, `game_fixes`); no fmt or clippy |
| `src-tauri/icons/128x128@2x.png` | `cargo check -p vuretro-runner -p vuretro-library`, `cargo check` in src-tauri, and the src-tauri test that decodes the icon, if there is one |
| `crates/*/Cargo.toml` | `cargo test -p vuretro-core --test architecture` (it reads the Cargo.toml of the crates; the Tester names this test, not the suite), `cargo check` of the crate and its dependents, and of src-tauri when it is one of its path dependencies |
| `Cargo.lock` (root), `Cargo.toml` (root), `vendor/**` | `cargo check --workspace`, and clippy and tests of the crates that use the changed dependency; say that the others were not run |
| `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` | `cargo check` in src-tauri and its clippy; tests of the code that uses the changed dependency |
| `rust-toolchain.toml` | `cargo clippy --all-targets -- -D warnings` at the root and in src-tauri (the lints change; this is a lint run, not the test suite); tests only on "test all" |
| `ui/src/**`, `ui/index.html`, `vite.config.js`, `svelte.config.js`, `package*.json` | `node --test` on the test files of the touched components, and `npm run build`; no cargo (`ui/dist` is git-ignored and only embedded when the app is built) |
| a change a person sees | the UI row plus the ui-shots scenarios of the touched screen (Design gate), not all of them |
| `scripts/*.mjs` | `node --test scripts/ui-shots.test.mjs` |
| `tools/build-once.sh`, `build-once.conf` | `bash -n`; `build` in one worktree, `get` in another, `status`, and a second command that waits |
| `scripts/*.sh`, `Makefile`, `cores/*.sh` | `make smoke` when smoke or the Makefile changed; otherwise `bash -n` and a safe offline run |
| `.github/workflows/**` | cannot run locally: read the diff, check the YAML, report "workflow not run"; run locally only the commands of ci.yml that changed |
| `.githooks/**` | run the hook on a staged `.rs` and on a staged non-`.rs` change |
| a path not in this table, a rename or move, a generated file, or you are unsure | widen to the nearest covering scope (the crate, then its direct dependents; for the UI, the component, then the screen) and say what was not run |

Who decides: the Engineer runs the scoped checks for the handoff and names them. The Tester derives the scope from `git diff --name-only` and the feature, judges how much testing the change deserves, and lists in the test report every check as `run: result` or `skipped: reason`; where a row says to name a narrow test, the report names it. A skip without a reason is a gap and the report is returned. Nothing is pushed claiming a check that was not run, and the report to the user says what was not verified (for example: "workspace tests not run; scoped to vuretro-library"). Evidence for the rows: `docs/06-governance/reports/pm/2026-12-09-analysis-when-to-run-cargo.md`.

**How often (PRO-40).**
- While working: only the changed crate and the tests needed.
- The whole scoped set runs once at the end by the Engineer, and once by the Tester on the branch with the current `main` merged in (`git merge-tree --write-tree <branch> origin/main` gives the tree, `git archive <tree>` the files). The test report names that tree.
- The PM does not repeat it when the merge holds the same code: `git diff --quiet <tested tree> <merge> -- . ':!docs' ':!*.md'` finds no difference. If it finds one, the PM runs the scoped set. The Tester's PASS is needed before every merge.
- Breaking code on purpose and long random runs: only for the rules that matter most (lost data, a wrong process ended, security). Pictures: once, on the final head.

**Clean handoff (PRO-34).** Before a handoff the Engineer runs `git status --porcelain` in the worktree (the output must be empty: every fix is committed) and runs the scoped tests on a clean `git archive` extract of the handoff head commit (extract into an empty directory, not into the worktree), and states the head hash and the result in the handoff. The Tester starts by checking that `git status` of the worktree is clean and tests a clean extract of the stated head; the page is tested in a clean worktree at that head (PRO-41). A fix found uncommitted at intake, or a head that differs from the stated one, is reported as a defect against the handoff and is not tested; the handoff goes back to the Engineer. Reason: WIZ-ARCHIVE 3b r1 (DEF-WIZA3B-01) and r2 (DEF-WIZA3B-03) were tested without a fix that lived only in the worktree.

## Cadence (PRO-22)
- **Session start:** read `AGENT.md`, this file, `docs/00-overview/context.md`, the backlog and the latest reports in the `reports/<role>/` folders of `docs/`.
- **Session end:** the PM updates the backlog (states, new items, Blocked reasons) and, when the user has to know something, writes a short report (`docs/06-governance/templates/status-report.md`).
- **Milestone (M1..M5 in `docs/00-overview/PLAN.md`):** the PM writes a retrospective (`docs/06-governance/templates/retro.md`: FAIL rounds per item, spec gaps found at the Engineer step, defects found after PASS, slips), runs the self-assessment below, and proposes process changes for the user's approval.
- Risk register (CD-003 Q4 B): `docs/06-governance/risks.md`, reviewed by the PM at each milestone; no weekly status report.
- Test-first author stays as it is (CD-004 Q2 A: the Engineer writes the failing tests first, the Tester adds independent cases and mutation checks). The Reviewer role is not adopted (CD-004 Q4 A).

## Gaps against the standard (PRO-22; the PM reviews this at each milestone)
| Standard document | Current file | State |
|---|---|---|
| Master plan | `docs/00-overview/PLAN.md` (roadmap; MoSCoW and cut points for M1-M5 to be drafted by the PM for the user's approval, PRO-24; no estimates: CD-004 Q1 B) | partial |
| Requirements (SRS) | `docs/01-business-analysis/spec/<topic>.md` per item, IDs `REQ-<topic>-NN` | present, one file per topic |
| Traceability matrix | refs inside each spec and test report; no consolidated matrix | partial, not adopted (one file per topic is enough at this size) |
| Domain rules | `docs/01-business-analysis/spec/domain-wine.md` (RULE-WINE-NN) | present |
| SAD, ADRs | `docs/02-architecture/ARCHITECTURE.md`, `docs/02-architecture/adr/` with `README.md` summary table | present |
| Screen specs, mockups | `docs/03-design/<ITEM>/`, `docs/03-design/UI.md` | present |
| Implementation plan, handoff, test and defect reports | the `templates/` folders (`docs/01-business-analysis`, `03-design`, `05-quality`, `06-governance`, `08-implementation`) and the `reports/<role>/` folders | present |
| Test plan | per item in the spec and the test report | not adopted |
| Status report, retrospective | templates added; first retro at the next milestone | new |
| Risk register | `docs/06-governance/risks.md` | new (CD-003 Q4 B) |
| Release notes | `CHANGELOG.md` | present |
| Fast lane, tokens column, weekly status report | not adopted (CD-003 Q2 A, Q3 B, Q4 B) | decided |
| Day-one checklist (Appendix D) | PM's claim, not verified by the Tester: all items done before 2026-12-11 except the analysis plan and the fast-lane CI script; nothing to do for a running project | n/a |
| Reference structure (handbook 3.8) | see the layout table below | partial by choice |

**Layout against handbook 3.8** (the handbook says it is a reference, not a requirement; what counts is that each kind of document has one fixed place, recorded here). Same: `docs/00-overview` to `09-user-guide`, `06-governance` holds decisions, retros and templates, `reports/<role>/` in each role's home, 07 unused, `docs/assets/`. Different, kept for now: the root file is `AGENT.md` (the handbook says `AGENTS.md`, tool-dependent); the planning folder is `docs/04-wbs/` (the handbook: `04-planning/`, and it allows keeping another name when recorded here: this is that record) and holds the backlog while the master plan is `docs/00-overview/PLAN.md`, the risk register `docs/06-governance/risks.md`; plain-language specs live in `docs/01-business-analysis/spec/` (the handbook: root `spec/`, DOC-14 Q1 B); there is no shared templates folder and no exports folder (templates sit in each numbered folder; nothing is exported); no `10-operations` (a desktop app has no service to run); the role copy for other tools is `.agent/roles/`. Renaming the root file or folders touches many links and every agent's paths; not done (CD-015 answered 2026-12-14: Q1 B, a 3-line `AGENTS.md` at the root points to `AGENT.md`, which stays canonical; Q2 A, `docs/04-wbs/` stays).

## Revisions
| Date | Change | Approved by |
|---|---|---|
| 2026-12-08 | Designer (PRO-18), role guarantee (PRO-19), master-expert framing (PRO-20), TA (PRO-21) | the user |
| 2026-12-09 | PRO-22: the user's handbook "Building Software with an Agent Team" v1.0 adopted as the method; intake table, lifecycle, DoR/DoD, one-flow rule, batching, history, environment, minimal context, stakeholder-question rules, spike format, cadence, gap table, role-adding procedure; new templates; items that needed the user were put in CD-003 and CD-004 | approved by the user 2026-12-09 ("I approve per the suggestions of you, the expert": the new mandatory rules, with the `main`-green wording of CD-006; Tester PASS r2 recorded 2026-12-09; CD-003/CD-004 answered) |
| 2026-12-09 | PRO-23: the user's answers to CD-003 (Q1 B, Q2 A, Q3 B, Q4 B) and CD-004 (Q1 B, Q2 A, Q3 B, Q4 A) applied: level 1 on a branch, fast lane and tokens column not adopted, risk register, MoSCoW draft, clean-room rule | the user ("theo gợi ý đi", 2026-12-09); Tester check of this delta pending |
| 2026-12-09 | DOC-14: `docs/` reorganised into the numbered layout (00-overview ... 09-user-guide); this file moved to `docs/06-governance/`; reports are kept by author role under each role's numbered home; paths in this file follow, no rule changed | the user (2026-12-09, "theo khuyến nghị": the layout given by the user, Q1 B (specs under `01-business-analysis`), Q2 A (reports by type, refined to by role), Q3 (this file moves out of `work/`), Q4 A (`docs/bios`, `docs/rooms` stay); Q5 A delegated by the user to the PM ("You are the project-organisation expert, recommend and do it"); Tester PASS r2 in `docs/05-quality/reports/tester/2026-12-09-test-DOC-14-r2.md`) |
| 2026-12-09 | PRO-25: the checks before a push depend on the changed paths (decision table "Which checks to run"); the Tester lists each check as run or skipped with the row; tester.md and the test-report template follow | the user ("theo khuyến nghị", CD-005) |
| 2026-12-09 | PRO-26: testing is scoped to the changed files and the feature in work; the full suite only when the user asks "test all"; "when unsure run everything" becomes "widen to the nearest covering scope and say what was not run"; the table, the merge step, tester.md, pm.md, the report template and the level 1 prompt follow | the user (CD-006) |
| 2026-12-11 | PRO-28: the user's handbook is now v1.1.0 (2026-12-10: tool-neutral wording, reference structure 3.8, ownership table, scoring, fast-lane and token rules). Applied: this "Revisions" entry; the section "Aids from the handbook v1.1" (golden rules, token economy, scoring, as reference with the project's decisions noted); the gap table with the layout table against 3.8; the ownership table (`.claude/agents/`, `.agent/`); `.agent/` added at the root (README and `roles/`, a generated tool-neutral copy of `.claude/agents/`, canonical stays `.claude/agents/`); `AGENT.md` points to `.agent/`. No rule, decision (CD-003 to CD-006, PRO-xx) or hard rule changed; `AGENT.md` not renamed, no folder renamed | the user's request 2026-12-11 ("apply this process, add .agent", relayed by the main session); approved by the user (vuvn) on 2026-12-11, answer "đồng ý" to the question whether to commit and push this process change after the Tester's PASS; Tester PASS for the docs checks recorded (the Tester did not read the handbook, so the "Aids from the handbook v1.1" section is not verified against the book). The approval covers committing and pushing PRO-28 only; it does not answer CD-015 |
| 2026-12-11 | PRO-31: per-role skills (vuretro extension: handbook v1.1.0 has no skills section, grep found none). New document type: `.agent/skills/README.md` (what a skill is, format, rules, how a delegation uses it, index) and one folder per role; each owner role writes its first skill from this session's verified lessons (status proposed until written). Ownership table and decision-table docs row updated (`.agent/skills/**` is docs only: no cargo, no npm); `.agent/README.md` and `AGENT.md` point to it. No hard rule changed; no `skills` folder is created under `.claude`, `.claude/agents` untouched | the user's question where per-role skill management is; approved by the user (vuvn) on 2026-12-11, answer "đồng ý A", for this scope only (it does not answer CD-015); Tester PASS recorded (round r2, docs scope, 0 defects), 2026-12-11 |
| 2026-12-14 | PRO-30: a short `AGENTS.md` at the root (3 lines) points to `AGENT.md` so tools that look for that name find the instructions; `.agent/README.md` mentions it. `AGENT.md` stays the canonical file and is not changed; no folder renamed; no rule changed | the user (vuvn), CD-015: Q1 B, Q2 A, "theo khuyến nghị", 2026-12-14; Tester PASS, 0 defects, `docs/05-quality/reports/tester/2026-12-14-test-docs-pro-30.md` |
| 2026-12-14 | PRO-32: all agents share one dedicated cargo target directory (`.claude/cargo-target/root` and `.../tauri`, absolute paths, git-ignored) combined with the `CXXFLAGS` fix in one prefix that every delegation prompt running cargo carries; cargo's lock makes concurrent runs wait (accepted); per-worktree `target/` folders not deleted; sccache not adopted. Section "Delegation instruction" and `templates/delegation-prompts.md` follow; role files not changed (they list no cargo commands) | the user (vuvn), "theo khuyến nghị A, áp dụng luôn", 2026-12-14; docs-only, no Tester run |
| 2026-12-15 | PRO-33: documentation rule from CD-020 Q5: the definition of done of every item includes updating the affected document of the standard set, checked by the Tester; documents tailored to ISO 29148 / 42010 + C4 / 29119-3, English, Mermaid for structure | the user ("theo khuyến nghị, duyệt hết", CD-020, 2026-12-15) |
| 2026-12-15 | PRO-34: clean handoff (proposal PRO-33P): the Engineer checks `git status --porcelain` is empty and runs the scoped tests on a clean `git archive` of the head, naming head hash and result in the handoff; the Tester checks a clean worktree and tests a clean extract of the stated head; an uncommitted fix at intake is a defect against the handoff. Triggered by two incidents: WIZ-ARCHIVE 3b r1 (DEF-WIZA3B-01) and r2 (DEF-WIZA3B-03) | the user ("duyệt PRO-33P", 2026-12-15) |
| 2026-12-22 | PRO-35 (proposal PRO-35P): a check on a clean `git archive` extract (PRO-34) uses its own cargo target folder (`<extract>/target` or `.claude/cargo-target/extract-<name>`), never the shared PRO-32 target; the PRO-32 paragraph carries it. Triggered by doc-tests in the shared `root` target linking a stale `vuretro_core` built from another checkout. `templates/delegation-prompts.md` and the role files' clean-extract steps not yet updated (backlog PRO-35P) | the user (vuvn), "theo khuyến nghị, chọn A cho PRO-35P", 2026-12-22 (CD-031); docs-only, no Tester run |
| 2026-12-23 | PRO-36: worktree cleanup after every merged item, with its safe conditions (section "Rules that go with it"); `AGENT.md`, `pm.md` with its `.agent/` copy, and the PM skill point to it | the user (vuvn), "Ghi chú vào, sau mỗi tính năng làm xong phải dọn worktree tránh để rác", 2026-12-23; docs-only, no Tester run |
| 2026-12-24 | PRO-37: estimate and split before starting, one run at most 30 to 45 minutes; child agents of the same role, one level, at most 3 at a time; one context note per item, shared by its agents (section "Delegation instruction"); new template `context-note.md`, `delegation-prompts.md` and the handoff template follow. The number 3, the place and the 80 lines are the PM's proposals. `AGENT.md`, the seven role files (the `Agent` tool) and their `.agent/` copy follow | the user (vuvn), 2026-12-24, as relayed by the main session: "1 process chạy tối đa 30 phút tới 45 phút. Tất cả task của mỗi agent trước khi làm phải estimation trước để slipt ra [...] đảm bảo context được share với nhau giữa các agent"; "tôi cập nhật lại agent được phép chia agent con để thực hiện nhưng cùng vai trò"; the role files and `AGENT.md`, after a summary of the patch: "Áp dụng"; docs-only, no Tester run |
| 2026-12-29 | PRO-40: light builds, so that the Mac does not overheat: one Rust build at a time under a lock, low priority, 3 jobs; the shared folders `root` and `tauri` only (replaces the folders per extract of PRO-35 and settles the proposal PRO-39 the other way); the whole scoped set once by the Engineer and once by the Tester on the merged tree, not again by the PM when the code is the same; breaking on purpose, random runs and pictures limited; app builds collected. The PM added from PRO-39's evidence: a deciding set touches its sources and holds the lock as a whole. `AGENT.md`, the role files of engineer, tester and pm with their `.agent/` copies, two skills and `templates/delegation-prompts.md` follow | the user (vuvn), 2026-12-29, relayed by the main session: "Việc làm và build liên tục làm máy khá nóng tìm giải pháp để đảm bào hoàn thành dự án nhưng tránh build liên tục làm máy qua tải", then "Áp dụng" to the proposal; docs-only, no Tester run |
| 2026-12-29 | PRO-41: one heavy job at a time on the whole Mac through `tools/build-once.sh` (from the user's handbook, section 4.13, after commit 2a6c0b6, with its safety fix of 2026-12-29, unchanged), with both locks during the changeover; the built page `ui/dist` is built once and reused by the Tester and the PM; a limit of FAIL rounds with `good/<ID>` tags (section 4.5). PRO-40 stays: low priority, 3 jobs, shared folders, touched sources, scoped checks. Not taken over: the full suite after every merge, blocking builds by a hook, the fast lane. `AGENT.md`, the role files of engineer, tester and pm with their `.agent/` copies, two skills, `templates/delegation-prompts.md` and the handoff template follow. Five points settled as the PM recommended: the tag after the scoped checks, which it names; the Tester builds the page once only when `main` changed it during the test; the page in a clean worktree, Rust in the extract; FAILs count from this day; `good/` tags stay on this Mac. | the user (vuvn), 2026-12-29, relayed by the coordinator: "Áp dụng trọn", and after the trial and the five recommendations "Merge và đẩy"; tried by the PM, no Tester run |
| 2026-12-29 | PRO-41, two corrections: the sources are touched inside the lock, as the first line of the script, not before it; no private files in `ui/dist` of a worktree until the newer script is taken over (BUILD-ONCE-UPDATE-1) | the coordinator, from use the same day: another checkout's build came between the touch and the lock |
| 2026-12-29 | PRO-41, the changeover is over: the old lock `.one-build` is out of the command, the script's own lock stays | the coordinator: all agents that knew only the old lock have handed back |
| 2026-12-29 | PRO-42: two helpers on a small model, `scribe` (for the PM) and `test-runner` (for the Tester), as an exception to "child agents of its own role only"; with a tally. From the user's handbook (`templates/en/agents/`), made narrower: scribe has no Bash and does not commit, test-runner does not run the full suite by itself. `AGENT.md`, the role files of pm and tester and the `.agent` copy follow | the user (vuvn), 2026-12-29, relayed by the coordinator: "Thêm ngay", and, told what the two may do and that neither has run yet, "Merge và đẩy". The first real use comes in a session started after this merge |
| 2026-12-29 | PRO-43: level 2 takes the default path (one agent writes, one checks with a clean context); the seven steps only on the listed conditions. PRO-44: the weekly ceiling and the state Deferred. PRO-45: heavy work that does not need this Mac may leave it. From the user's handbook, commit 675d41a, sections 4.4, 4.8, 4.9, 4.14, 4.15. Kept as decided here: Design gate, scoped checks (CD-006), two agents at level 0 (CD-003 Q2 A), no tokens column (CD-003 Q3 B), so the handbook's "review minutes" column is not taken over either. Not in this change: the newer build script (BUILD-ONCE-UPDATE-1, deferred) | the user (vuvn), 2026-12-29, in chat: "pull source mới nhất về và apply cho alphodos và vuretro" |
| 2026-12-30 | PRO-44: the weekly ceiling is 90 % instead of 80 %; from 85 % instead of 75 % only an item in progress is finished. The hook on this Mac has both figures already. Nothing else in PRO-44 changes | the user (vuvn), 2026-12-30, in chat, relayed by the coordinator: "tôi nâng mức trần lên 90"; docs-only, no Tester run |
