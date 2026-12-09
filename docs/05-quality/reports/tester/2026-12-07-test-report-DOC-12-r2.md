---
id: TEST-DOC-12-r2
status: draft
date: 2026-12-07
author-role: tester
sources: AGENT.md, docs/06-governance/process.md, docs/04-wbs/backlog.md
links: DEF-008, TEST-DOC-12-r1
---
# Test report — DOC-12 r2
- Build tested (commit): uncommitted working tree on b18b02f   Date: 2026-12-07   Environment: docs only, macOS
## 1. Verdict: PASS (DEF-008 is fixed; AGENT.md, process.md and the backlog agree; no rule left that says to push only when asked)
Verdict: PASS
## 2. Figures
Docs only. `cargo fmt --check`: exit 0. Checks 1-5 below: 5 run, 5 passed, 0 failed. clippy and tests not run (no code changed; diff touches only 3 markdown files).
1. DEF-008: AGENT.md line 41 now "Production/release (version tags, packages, publishing) | the user, when asked. Pushing a change that has the Tester's PASS to `main` is the PM's (see Hard rules)". The only remaining "when asked" is that row, about tags/packages/publishing; consistent with line 27 and with DEVELOPMENT.md (tag push is a release step). Pass.
2. process.md line 49: PM commits and pushes after the Tester's confirmation without asking again; nothing committed before; push never forced; CI watched until done; level 2 via a branch, merged by the PM after PASS and pushed the same way. Matches AGENT.md line 27. Pass.
3. Backlog: REL-07 "Cancelled: covered by the standing instruction (DOC-12)", criterion changed to "Pushed; CI green"; DOC-12 row criterion matches both files (PASS first, no force, CI watched, no push-only-when-asked rule). DOC-11, DOC-12, REL-07 rows all have the same column count (8 fields by `|` split). Pass.
4. Grep of AGENT.md, CLAUDE.md, .claude/agents, docs (reports excluded), README for "when asked", "user asks", "ask before", "wait for the user", "on request", "if asked", "user's decision": no remaining sentence that says to commit/push only when asked. Pass. (process.md line 48 allows the PM's backlog commits to main, which agrees.)
5. Diff: only AGENT.md, docs/04-wbs/backlog.md, docs/06-governance/process.md (+ two untracked earlier reports, and this report). Pass.
## 3. New, closed and open defects
Closed: DEF-008 (minor), closed (r2). New: none. Open: none.
## 4. Beyond the suite
Grepped also for "push|commit" across guide, dev, templates, agents: no contradiction. Note: `.claude/agents/pm.md` says "after the Tester's PASS ... merge" and does not mention push or CI; not a contradiction, optional follow-up.
## 5. Not run, and why
clippy and cargo test (no code in the diff). Whether the PM agent in a fresh session really follows the new rule was not observed.
## 6. Traceability
DOC-12 criterion: all parts covered.
## 7. Residual risks and recommendations
Optionally add "push to main, watch CI" to .claude/agents/pm.md so the role file matches AGENT.md. Push stays blocked until the PM reads this PASS.
