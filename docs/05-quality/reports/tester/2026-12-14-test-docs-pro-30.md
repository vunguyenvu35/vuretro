Role: tester

---
id: TEST-DOCS-PRO-30
status: final
date: 2026-12-14
author-role: tester
sources: git status, git diff, docs/04-wbs/backlog.md (PRO-30, PRO-31), CD-015, process.md
links: docs/06-governance/decisions/CD-015.md, AGENTS.md
---
# Test report: PRO-30 (AGENTS.md pointer), docs only, round r1

Scope (CD-006): docs only, no cargo, no npm. Not committed.

## Checks
- run: changed paths. `git status --short` / `git diff --name-only`: modified .agent/README.md, docs/04-wbs/backlog.md, docs/06-governance/decisions/CD-015.md, docs/06-governance/process.md; new AGENTS.md; untracked .claude/worktrees/ (not part of the change). Nothing else. PASS.
- run: AGENT.md and CLAUDE.md unchanged (`git diff --stat HEAD` empty). PASS.
- run: (1) AGENTS.md: 3 lines (`wc -l`); links AGENT.md, CLAUDE.md, .agent/README.md all exist at the paths used; no secret-like words (grep key/token/password/secret: none); it points and does not copy rules. PASS.
- run: (2) PRO-30 row vs CD-015: CD-015 section 4 says answered 2026-12-14, "theo khuyến nghị", Q1 = B, Q2 = A; the row says Q1 B, Q2 A, 2026-12-14, `04-wbs` kept; process.md Revisions row (2026-12-14) and the layout paragraph say the same (3-line AGENTS.md, AGENT.md canonical, `docs/04-wbs/` stays, nothing renamed). Consistent. CD-015 front matter: status answered, date 2026-12-14. PASS.
- run: PRO-31 note: says A/B was answered "giữ A, không làm gì" on 2026-12-11 and that CD-015 is a separate question answered 2026-12-14. Correct. PASS.
- run: (3) .agent/README.md diff: `--numstat` 2 added, 0 deleted = one sentence line plus one blank separator line. One added line of content. PASS.
- run: (4) role sync: ran the regeneration snippet from .agent/README.md into a scratch dir, `diff -r` against .agent/roles: identical (7 and 7 files). PASS.
- run: (5) `node scripts/docs-linkcheck.mjs`: 13 problems now. Baseline: `git archive HEAD` exported to a scratch dir, `git init` + `git add -A`, same script: 13 problems, identical list. Delta 0. All 13 are pre-existing (TOR-39, .claude/skills, 04-planning mentioned in text, etc.). Caveat: the script reads git ls-files, so the untracked AGENTS.md was not scanned; its 3 links were checked by hand (check above). The CD-015 "docs/04-planning/" hit is old text, in the baseline too. PASS (no new problem).
- skipped: cargo fmt/clippy/test, npm build: no code changed (CD-006).

## Defects
None (0 blocker, 0 major, 0 minor). Observation only: the 13 pre-existing link problems are outside this change.

## Not verified
- Whether any non-Claude tool reads AGENTS.md (not tried).
- Process.md Revisions row says "Tester docs check pending": this report closes it; the PM updates that wording and the PRO-30 backlog state after PASS.

## Result
PASS (docs only), 0 defects, no case left unrun.
