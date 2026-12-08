---
id: PROCESS
status: approved
date: 2026-12-08
author-role: pm
sources: Building Software with an Agent Team (chapters 4, 11, 12; appendices C, D, E)
links: AGENT.md
---
# Delegation process

Every agent reads `AGENT.md`, then this file. A request moves through steps; each step has one role and a gate. A gate is a condition anyone can check by looking at a file or running a command.

## Seven steps (level 2: a feature)

| # | Role | Receives | Produces | Gate to the next step |
|---|---|---|---|---|
| 0 | Stakeholder (user) | An idea | Change Request `docs/work/templates/change-request.md` (or the user's message, recorded by the PM) | Clear enough for the BA |
| 1 | BA (+ domain expert, + designer for UI) | CR | Requirements with IDs and acceptance criteria in `spec/` | Spec `status: approved`; every requirement has a verifiable criterion |
| 2 | TA (after the Designer's design, when there is a screen) | Spec | Technical design `docs/work/design/<ITEM>/tech-design.md`; an ADR proposal in `docs/work/adr/` when the architecture, a data format, an API or a dependency changes (else the TA records why not) | Design saved; ADR Accepted by the user |
| 3 | Engineer | Spec + TA design + tests (+ designer's spec and measurable criteria, when there is a screen) | Implementation plan (level 2, reviewed by the TA for conformance), tests first (red), then code, on a branch; handoff report | Tests green locally, fmt/clippy clean, handoff report complete; for a screen: the Designer's spec exists and the screenshots of the real page are saved (see "Design gate") |
| 4 | Tester | Handoff report | Test report; one defect report per defect | PASS: all cases green, 0 blocker/major. FAIL: back to 3 |
| 5 | PM | PASS report | Backlog, PLAN, CHANGELOG updated; merge | CI green; full suite green on `main` after the merge |
| 6 | PM → user | The result | Short report: done, test results, open items, decisions needed | – |

There are no shortcuts except: no architecture change skips step 2 (the TA records why); small work uses a lower level. Never skip the Tester; never let the author merge or declare PASS.

## Levels (PM assigns at intake, records in the backlog; nobody lowers a level alone)

| Level | Examples | Conditions | Flow | Documents |
|---|---|---|---|---|
| 0 Quick fix | typo, wording, a data entry in a JSON file, a library patch bump | under ~30 min; no behaviour change the user sees; no security/data/API impact | Engineer fixes, existing tests green → Tester confirms (runs tests, reads the diff) → PM merges | small-work ticket in the commit/PR text + one backlog line |
| 1 Small task | minor bug, small tweak | half a day at most; behaviour fits in 1–3 sentences; no escalation condition | PM writes criteria → Engineer writes a failing test, then fixes → Tester tests → PM merges | small-work ticket `docs/work/templates/small-work-ticket.md` |
| 2 Feature | everything else | size M/L or any escalation condition | the seven steps | the full set |

**TA involvement.** The TA enters at level 2 and at any item that changes a data format, an API, a dependency, a performance-sensitive path or cross-platform behaviour: design and ADR proposal after the BA spec and the Designer's design, before the Engineer's plan. At level 0/1 the TA is involved only on escalation.

**Escalation conditions (straight to level 2):** touches authentication, secrets, personal data; changes a stored data format, an API or a profile/recipe format; changes what the user sees by default or needs the stakeholder to decide; criteria cannot be written in 1–3 sentences; the estimate exceeds the level; or it FAILs twice. If a role finds one midway, it stops and asks the PM.

**Never skipped, even at level 0:** a backlog item with an ID; work on a branch or in a separate change that the author does not merge alone; all existing tests green; a different agent (the Tester) confirms; a trail (ticket, or a commit that names the item).

## Rules that go with it
- Behaviour change: spec → tests → code, in the same change. Tests written first live on the feature branch.
- `main` is always green. After a merge the PM runs the full suite; if it is red, other merges stop.
- Parallel work: one worktree per role (`git worktree`).
- Defects outside the scope go to the backlog, not into the change.
- Handoff report: "self-check results — not a PASS confirmation"; spec gaps are reported, expected values in tests are never edited to turn them green.
- Design gate (UI): an item that has a screen (any change a person sees) must have a design before step 3: a screen spec (`docs/work/templates/screen-spec.md`) and a mockup image (PNG), both in `docs/work/design/<ITEM>/`. The Designer writes them (since 2026-12-08; the Engineer no longer authors the screen spec), with the visual checks as measurable criteria (element, property, value, tolerance; states expanded/narrow/rail/hover/focus, light/dark); for a UI item at level 1/2 the Designer works before the tests are written, and the Engineer implements to that spec; for a new screen the user approves the design before it is built. The Engineer makes screenshots of the real page with `node scripts/ui-shots.mjs` (after `npm run build`; no app and no user data are touched) and saves them next to the mockup. The Designer reviews them against the mockup and lists differences; the Tester verifies the measurable criteria on them and records the comparison in the test report; a `Look` case is "unrun" only if the screenshot could not be made.
- Defect rounds are numbered r1, r2…; severities: blocker, major, minor, trivial.

### Recorded exceptions (this is a one-person project)
- The stakeholder's answers to decision requests and the PM's updates of the backlog may be committed to `main` directly.
- Level 0/1 changes are committed on `main` and pushed by the PM after the Tester's confirmation, without asking the user again (standing instruction of the user, 2026-12-07); before that confirmation nothing is committed, a push is never forced, and CI is watched until it is done. Level 2 goes through a branch, is merged by the PM after the Tester's PASS and pushed the same way.
- Commit messages keep the repository's style (one sentence about what changed for the user), not Conventional Commits.

## Delegation instruction (seven parts)
Role · Task and ID · Read first (point to files, do not paste) · Outputs (file and template) · Limits (what it must not do) · Done criteria (checkable by someone else) · When to stop and report. One instruction, one role, one task; a business choice goes first into a decision request.

**Role guarantee (PRO-19).** Every delegation sets `subagent_type` to the role of the task: pm, ba, designer, ta, engineer, tester or domain-expert; the general-purpose agent is never used for a role's work. The first line of every handoff, test, design and defect report and of every subagent hand-back is `Role: <role name>`. A report without that line is treated as run with the wrong role: the PM or main session re-delegates the task to the right role.

**Master-expert framing (PRO-20).** Every delegation prompt opens with one sentence that states the role as a master expert in its field (for the Designer, in the domain of the screen being asked for), and then gives the `Role: <role>` first-line instruction. The role definitions in `.claude/agents/` carry the same framing.

## Who owns which file
| File / folder | Owner |
|---|---|
| `AGENT.md`, `docs/work/process.md` | the user + PM |
| `docs/dev/PLAN.md`, `docs/work/backlog.md`, `docs/work/decisions/` | PM |
| `spec/` (requirements) | BA; domain rules: domain expert; `spec/tests/` and test plans: Tester |
| `docs/work/design/<ITEM>/` (screen spec, mockups, shot review), `docs/dev/UI.md` | Designer |
| `docs/dev/ARCHITECTURE.md`, `docs/work/adr/`, `docs/work/design/<ITEM>/tech-design.md` | TA; an ADR is decided by the user |
| `crates/`, `src-tauri/`, `ui/`, `crates/library/data/` | Engineer |
| `docs/work/reports/` | the role that writes the report |

## Roles in use
PM, BA, Designer (added 2026-12-08 by the stakeholder: screens, mockups, measurable visual criteria; no code, no PASS), TA (added 2026-12-08 by the stakeholder: technical design, SAD and ADRs, conformance review of the Engineer's plan; no code, no tests, no PASS), Engineer, Tester, domain expert (Wine / macOS / Windows-game compatibility). To add a role: it must own documents no role owns, block a gate, and need different permissions; define it in `.claude/agents/` and note the date here.

## Quality gates (checklist)
1. BA → Engineer: spec approved; IDs; verifiable criteria. 2. TA → Engineer: technical design saved; any ADR Accepted by the user. 3. Engineer → Tester: branch; tests green; fmt/clippy clean; handoff report complete. 4. Tester: PASS = all green, 0 blocker/major, report saved. 5. PM → `main`: docs, backlog, PLAN and CHANGELOG updated; CI green. 6. PM → user: report. Design gate (items with a screen): Designer's screen spec + mockup + measurable criteria in `docs/work/design/<ITEM>/` before step 3 (user approves a new screen); screenshots of the real page for the Tester.
Before any push: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (and the same in `src-tauri`; `ui` tests when the UI changed).
