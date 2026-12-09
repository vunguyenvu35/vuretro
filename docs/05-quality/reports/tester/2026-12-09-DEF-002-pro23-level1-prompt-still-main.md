---
id: DEF-002-PRO23
status: open
date: 2026-12-09
author-role: tester
sources: git diff in worktree process-v2 (PRO-23 delta)
links: docs/05-quality/reports/tester/2026-12-09-test-PRO-23.md, docs/06-governance/templates/delegation-prompts.md, docs/06-governance/process.md
---
Role: tester

# DEF-002 (PRO-23) - level 0/1 sample prompt still says the PM commits on main, contradicting the new level 1 branch rule

- Severity: major   Priority (PM): P1
- Evidence: `docs/06-governance/templates/delegation-prompts.md:13` ends "On PASS the PM commits on main after the Tester's confirmation" for "Level 0/1". The new rule `docs/06-governance/process.md:77` (CD-003 Q1 B): level 0 on `main`; level 1 and 2 on a branch (worktree), tests-first commits on it, merged by the PM after PASS. The file was not touched by the PRO-23 delta (git diff shows no change in docs/work/templates).
- Expected: split the prompt (level 0: on main after confirmation; level 1: branch, PM merges after PASS).
- Also check: `process.md:50` row "1 Small task ... PM merges" is compatible; `process.md:57` "branch or separate change" compatible.

# DEF-003 (PRO-23) - risks.md does not say the seeded risks are PM-proposed and need the user's confirmation

- Severity: minor
- Evidence: `docs/06-governance/risks.md` R-01, R-02 have no marker; front matter `status: draft` only. The user chose to have a register, not these entries. Expected: a line such as "R-01, R-02 proposed by the PM, awaiting the user's confirmation".

# DEF-004 (PRO-23) - extra rule adopted beyond CD-003 Q2 A

- Severity: minor
- Evidence: `docs/06-governance/process.md:78`: "A single-agent run is allowed only when the user orders it for one item in chat, and the ticket records the accepted risk." This is CD-003 Q2 option C, not the chosen A ("Not adopted").
- Expected: remove the sentence, or ask the user (it is harmless but was not chosen).
