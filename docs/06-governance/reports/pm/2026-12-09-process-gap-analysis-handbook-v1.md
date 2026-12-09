---
id: GAP-HANDBOOK-V1
status: review
date: 2026-12-09
author-role: pm
sources: "Building Software with an Agent Team" v1.0, December 2026 (text from the author's .docx, cross-checked with the PDF text); docs/06-governance/process.md, AGENT.md, .claude/agents/*, docs/work/templates/* as of 2026-12-08
links: docs/06-governance/process.md, docs/06-governance/decisions/CD-003.md, docs/06-governance/decisions/CD-004.md, docs/04-wbs/backlog.md (PRO-22, PRO-23)
---
Role: pm

# Gap analysis: handbook v1.0 against the repository

State: present / partial / missing / conflicting. "Adopted" means changed in PRO-22; "CD" means left for the user; "n/a" means not adopted, reason given.

## Part I-II (method)
| Ch. | Handbook rule | Repo before | State | Action |
|---|---|---|---|---|
| 1.2 | Decision-rights table in the root file | AGENT.md table | present | none |
| 1.3 | Main session coordinates; Tester only PASS; PM only merges; Engineer never done; stakeholder matters asked | AGENT.md hard rules | present | none |
| 1.4 | Repository is memory; every step makes a file | reports, backlog, CD | present | none |
| 1.5 | Five principles (spec first, worktree per role, ask, honest, spec-test-code) | AGENT.md; worktree rule only in process.md | partial | worktree rule moved into AGENT.md |
| 2.1 | Seven roles with must-not | 7 roles in `.claude/agents` | present | none |
| 2.2 | RACI matrix | file-ownership table only | partial | n/a: ownership table is enough for 7 roles |
| 2.3 | Agent definition in 5 parts incl. allowed tools | present (tools in front matter). Note: tester has no Write/Edit tool, reports are written through Bash; not changed | present | observation only |
| 2.4-2.5 | Start small; 3 checks + 4 steps to add a role; template A.29 | 3 checks only | partial | adopted: 4 steps, `role-definition.md` |
| 3.1 | Root file contents | AGENT.md | present | none |
| 3.2 | Operating model written down; request classification; lifecycle New..Done, Ready, Blocked, Cancelled; only Selected | model + states in backlog/AGENT.md; no Ready definition, no classification table | partial | adopted: intake table, lifecycle, DoR |
| 3.3-3.4 | Analysis plan, "must understand" table | project already past analysis | n/a | one-off for a new project |
| 3.5 | Spec with IDs, source, hypothesis status, Q-IDs | REQ-topic-NN, source; hypothesis mark in domain-expert only | partial | adopted in `ba.md` |
| 3.6 | Clean-room role separation and log | licence line in AGENT.md only | partial | CD-004 Q3 |
| 3.7 | Structured behaviour observation | domain expert practice | n/a | no rule needed |
| 3.8 | Repository structure | different names (`docs/work`, `docs/dev`) | conflicting in names only | kept; the repo's names stay |
| 4.1 | Seven steps and gates | process.md | present | none |
| 4.2 | Shortcuts only the legal ones | process.md | present | none |
| 4.3-4.4 | Gates checkable; handoff "not a PASS" and "spec gaps" | present | present | none |
| 4.5 | Defect rounds r1.., 4 severities | present | present | none |
| 4.6 | Supporting roles order | Designer/TA steps | present | none |
| 4.7 | Spec-test-code in one change; every change on a branch; tests-first on the branch; main always green; worktree per role; out-of-scope defects; diagrams in files | level 0/1 on `main` (user's standing instruction 2026-12-07); main-green only in process.md | conflicting (branch) / partial | main-green and worktree now in AGENT.md; branch rule CD-003 Q1 |
| 4.8 | Levels, escalation conditions, five never-skipped, nobody lowers a level, batching | present except batching; "never skipped" says "branch or separate change" | partial | adopted: batching; branch wording CD-003 Q1 |
| 4.9 | Lean variant, one agent that records decisions | none | missing | CD-003 Q2 option C |
| 4.10 | Seven-part delegation, six principles | process.md (7 parts) | present | sample prompts added |
| 4.11 | Fast lane with CI script; 8 token rules; Tokens column and budgets | none; CI is off | conflicting (Tester confirms level 0; PASS hard rule) | rule 2 (context pack), 4 short reports, 7 batching, 8 cap rounds adopted; fast lane and Tokens: CD-003 Q2, Q3; model-per-level (rule 6) is a tool setting, n/a |
| 4.12 | Scoring table to Fibonacci | none | missing | n/a: reference only; the book says optional; level conditions suffice |
| 5.1 | Standards per document | not named | partial | n/a: low value |
| 5.2 | Documents by role | ownership table | present | none |
| 5.3 | Short templates | templates 6-40 lines | present | none |
| 5.4 | Front matter 5 fields, status gates | AGENT.md says it; four templates lacked it | partial | adopted: front matter added to decision, small-work, ADR, defect templates |
| 5.5 | IDs and traceability, coverage script | REQ/RULE/CD/DEF IDs; no coverage script, no RTM | partial | n/a now (gap table row) |
| 5.6 | Report naming | AGENT.md | present | none |
| 5.7 | "Gaps against the standard" section, PM reviews each milestone | none | missing | adopted in process.md |
| 5.8 | Language, diagrams in files | present | present | none |
| 6.1-6.3 | ADR 6 parts; summary table with "conditions for changing our mind" | ADR template present; no `README.md` table | partial | adopted: `docs/02-architecture/adr/README.md`, template Honesty note |
| 6.4-6.5 | Spike result format; honesty note | none | missing | adopted in process.md, `ta.md` |
| 6.6 | Foundational ADRs Accepted before source opens | project is past this | n/a | |
| 7.1-7.2 | Golden tests, test levels by role | tests exist; who writes first differs | partial / conflicting | CD-004 Q2 |
| 7.3 | Tests before code, on the branch; coding task depends on test task | process.md | partial | CD-003 Q1 |
| 7.4 | DoR / DoD | none written | missing | adopted |
| 7.5-7.6 | Measurable NFRs; release gate | UI items have measurable criteria; no release gate | partial | release is the user's; n/a |
| 8.1-8.4 | Master plan: MoSCoW, estimates, cut points, change log | PLAN.md roadmap | partial | CD-004 Q1 (scope is the user's) |
| 8.5 | Backlog by epic with REQ, size, depends-on, coverage table, CD list | simpler table, "Decisions waiting" list | partial | kept; no schema change |
| 8.6 | Risk register | none | missing | CD-003 Q4 |
| 8.7 | Options table, evidence or "opinion", business questions only, max 5 | template had "at most 5" and evidence | partial | adopted in template, process.md, `pm.md` |
| 9 | Designer: script-generated mockups, tokens, terminology, do not copy | tokens in UI.md; mockups PNG; no copy rule | partial | adopted: do-not-copy and script rule in `designer.md`; terminology table not verified in UI.md |
| 10.1-10.5 | One flow one item; branch/report naming; tracking table; flow-closing checklist; coordination prompt | not written | partial | adopted: one-flow rule, naming, prompt sample; tracking table n/a (backlog State column) |

## Part III
| Ch. | Rule | State | Action |
|---|---|---|---|
| 11.1-11.4 | Stakeholder matters, honesty, secrets, out-of-scope defects | present except secrets | adopted: secrets line in AGENT.md |
| 12.1-12.4 | Session start/end, weekly status and risk review, milestone retro, parallel safety | none written | adopted: session and milestone cadence; weekly parts CD-003 Q4 |
| 13 | Common mistakes (16) | covered by the rules above | none |

## Part IV (SaaS and large systems)
| Ch. | Item | Decision |
|---|---|---|
| 14 | Reviewer, Security, SRE/DevOps, Data/DBA, Tech Writer roles | not adopted: the handbook scopes them to services with real customers and data; none owns a document or blocks a gate here. Reviewer asked in CD-004 Q4. The security and data cases are already escalation conditions at level 2 (stored format, untrusted archives) |
| 14.3 | Several people, CODEOWNERS | n/a: one person |
| 15 | Observability, SLO, alerts, incidents, runbooks | not adopted: no service; desktop app |
| 16 | Threat model, OWASP, supply chain | partial: `audit.yml` exists; no threat model template; not adopted (no auth or personal data); revisit if netplay or accounts arrive |
| 17 | Migrations, expand-contract, backups | n/a as written; stored-format changes already go to the TA and an ADR; no Data role |
| 18 | SaaS ADRs, resilience, load tests | n/a; 18.4 technical debt adopted as backlog type `debt`; the 15-20% share is scope: CD-004 Q1 |
| 19 | Environments, canary, flags, SemVer, Conventional Commits | not adopted: releases are the user's; commit style is a recorded user choice (process.md); SemVer/versions untouched |
| 20.1 | Least privilege; human approval for push to main | partial / conflicting: push to `main` after PASS is the user's standing instruction (kept); history rule and environment owner adopted |
| 20.2 | External content is data | present | |
| 20.3-20.5 | Context management, cost tracking, verify agent output | partial: minimal context adopted; cost CD-003 Q3 |
| 21 | DORA, agent-team metrics, retro through ADR or dated entry | adopted: retro figures, "Revisions" table; DORA n/a (no deployments) |

## Appendices
| App. | Item | Action |
|---|---|---|
| A.2-A.10, A.13-A.15, A.18-A.21, A.23, A.26 | CR, SRS, user story, RTM, domain rule, SAD, interface contract, review, test plan/case, threat model, migration, runbook, postmortem, risk register, release notes | CR, ADR, screen spec, test report, defect report exist; others n/a or CD (risk register); CHANGELOG plays release notes |
| A.11, A.25, A.27, A.29 | Implementation plan, status report, retro, role definition | added as templates |
| A.12, A.16, A.17, A.22, A.24, A.28 | Handoff, test report, defect, backlog item, decision request, small-work ticket | present; front matter and wording aligned |
| B.0, B.14, 10.5 | Sample prompts | added `delegation-prompts.md`; B.15 fast lane n/a (CD-003 Q2) |
| C.1-C.2 | Root file and agent templates | AGENT.md matches; additions listed above |
| D | Day-one checklist | n/a (project already running) |
| E | Gates, 14 rules, ownership | covered above |
| H | Validation: the experiment found the gates caught no extra defect on small work, 5 times the tokens | used as evidence in CD-003 and CD-004; limits of the validation (one small problem, one run) are the book's own |

## What could not be verified
- Extraction fidelity: the docx text was used as the main source (cleaner tables); the PDF text was read first. Numbers and rules re-checked agree (levels, escalation conditions, five never-skipped, token rules, 30 lines/3 files, 15 lines, 5 questions, 15-20%, DoD/DoR, E.1 gates); layout differs (the PDF text has page numbers and broken table cells). Only the PDF text was read for the whole of Part IV and the appendices in full; the docx text was spot-checked there.
- Whether `docs/03-design/UI.md` has a terminology table was not checked; whether the Tester's tool list is enough was not tried.
- The new text was not run through the Tester yet; no product code or test was touched.
