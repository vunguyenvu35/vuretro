---
id: DEF-001-PRO25
status: closed
date: 2026-12-09
author-role: tester
sources: git grep of "before a push" in worktree process-v3
links: docs/05-quality/reports/tester/2026-12-09-test-PRO-25.md, docs/00-overview/context.md
---
Role: tester

# DEF-001 (PRO-25) - docs/00-overview/context.md still states the old "before a push, always run everything" rule

- Severity: minor   Priority (PM): P2
- Evidence: `docs/00-overview/context.md:14`: "before a push `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (also in `src-tauri`), `cargo test --workspace`". `context.md` is read by every agent (AGENT.md read order, process.md "Minimal context"), so it contradicts `AGENT.md:31` and process.md "Which checks to run". Not in the PRO-25 diff.
- Expected: one clause pointing to the decision table, e.g. "before a push the checks of process.md 'Which checks to run'".
- Fix owner: PM (docs).

- Closure (PM, 2026-12-09): `docs/00-overview/context.md:14` now points to the decision table in process.md and to AGENT.md. A one-line wording alignment, closed by the PM without a re-test; the Tester's PASS stands for the rest.
