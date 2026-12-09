---
id: DEF-001-PRO22
status: open
date: 2026-12-09
author-role: tester
sources: git diff main in worktree process-v2; docs/06-governance/decisions/CD-003.md Q1
links: docs/05-quality/reports/tester/2026-12-09-test-PRO-22.md, docs/06-governance/templates/delegation-prompts.md, docs/06-governance/process.md
---
Role: tester

# DEF-001 (PRO-22) - the level 0/1 sample prompt prescribes a branch, which CD-003 Q1 leaves to the user

- Severity: major   Priority (PM): P1
- Evidence: `docs/06-governance/templates/delegation-prompts.md:13` says "Item <ID>, level <0|1>, branch <fix/ID-name> ... On PASS the PM merges." Today's rule (`docs/06-governance/process.md:77`, kept, user instruction 2026-12-07) is that level 0/1 is committed on `main` after the Tester's confirmation; level 2 uses a branch. CD-003 Q1 asks the user whether level 0/1 should use a branch, status open, "today's rules stay" until answered. The sample prompt will be copied by the PM and so adopts option B/C silently.
- Related, lower weight: `docs/06-governance/process.md:29` ("One flow, one item") gives the branch pattern `<type>/<ID>-<short-name>` for "a flow" without saying it applies only where a branch is already used (level 2). Read literally it covers level 0/1 as well.
- Expected: the level 0/1 prompt has no branch (or "branch only at level 2, until CD-003 Q1 is answered"); process.md:29 says "(at level 2, or wherever a branch is used)".
- Fix owner: PM (docs). No source code affected.

## r2 (2026-12-09)
Fixed and verified: delegation-prompts.md:13, process.md:29, tester.md:16. Status: closed.
