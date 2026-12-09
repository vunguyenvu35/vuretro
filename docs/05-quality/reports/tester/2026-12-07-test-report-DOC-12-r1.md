---
id: TEST-DOC-12-r1
status: draft
date: 2026-12-07
author-role: tester
sources: AGENT.md, docs/06-governance/process.md, docs/04-wbs/backlog.md
links: DEF-008
---
# Test report — DOC-12 r1
- Build tested (commit): working tree on b18b02f (uncommitted)   Date: 2026-12-07   Environment: macOS, docs only
## 1. Verdict: FAIL (one minor contradiction: AGENT.md line 41 still says push to `main` is the user's decision "when asked", DEF-008)
## 2. Figures
Checks run 5 / passed 4 / failed 1. `cargo fmt --check`: pass. Clippy and tests not run: no code changed (git status shows only 3 markdown files).
## 3. Defects
Open: DEF-008 (minor). Blocker/major: none.
## 4. Beyond the suite
1. Diff: exactly 3 files (AGENT.md, docs/04-wbs/backlog.md, docs/06-governance/process.md); one line changed in each of AGENT.md and process.md, one row added to backlog. Pass.
2. Consistency: AGENT.md line 27 and process.md line 49 agree (after PASS; user's standing instruction 2026-12-07; never before PASS; AGENT.md adds no `--force` and CI watch; process.md does not repeat them, but does not conflict). Searched AGENT.md, process.md, .claude/agents/*.md, docs/README.md, CLAUDE.md for "when the user asks"/commit/push: no remaining "commit only when asked" sentence. FAIL: AGENT.md line 41 (DEF-008). Note: process.md line 49 omits "no force push" and "watch CI", while backlog criterion says both files say it "in the same words about PASS first and no force push"; process.md has no force-push wording (minor, include in the fix). Also pm.md and the quality gate 5 ("CI green") do not conflict. Level-0/1 only is stated in process.md but AGENT.md says commit by itself without that limit; level 2 still goes through a branch, so say so in one place.
3. Safety limits: no commit before PASS (both), no `--force` (AGENT.md only), CI watched (AGENT.md only).
4. Rendering: bullets and table intact; backlog table rows all have 8 pipe fields (16 lines, identical count).
5. `cargo fmt --check`: pass.
## 5. Not run
Clippy, cargo test, UI tests (no code change). Whether Claude Code agents obey the new rule in a live session was not run.
## 6. Traceability
DOC-12 criteria: "both files say it" met; "same words about PASS first and no force push" not met for process.md (no force push); "no other change" met.
## 7. Residual risks and recommendations
Fix line 41 of AGENT.md; add "never `--force`; watch CI" to process.md line 49 (or reference AGENT.md); decide REL-07. Then r2 by grep only.
