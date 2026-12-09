---
id: DEF-001-DOC14
status: open
date: 2026-12-09
author-role: tester
sources: simulation on a throwaway worktree of feature/UI-31-home-default merged with feature/DOC-14-docs-restructure
links: docs/05-quality/reports/tester/2026-12-09-test-DOC-14.md, docs/08-implementation/reports/engineer/2026-12-09-handoff-DOC-14.md, scripts/docs-restructure.mjs
---
Role: tester

# DEF-001 (DOC-14) - the re-run recipe leaves new BA and Designer reports in the tester folder, silently

- Severity: major   Priority (PM): P1 (UI-31 is the next branch to use the recipe)
- Steps: `git worktree add --detach <scratch> feature/UI-31-home-default`; `git merge feature/DOC-14-docs-restructure`; `node scripts/docs-restructure.mjs --dry-run`; `node scripts/docs-restructure.mjs`; `node scripts/docs-linkcheck.mjs --before <merge-base>`.
- Actual: the merge reported "CONFLICT (file location)" for the four UI-31 reports (`docs/01-business-analysis/reports/ba/2026-12-09-ba-UI-31.md`, `...-ba-UI-31-update-toast.md`, `...-designer-UI-31.md`, `...-designer-UI-31-update-toast.md`) and Git's directory-rename detection put all four into `docs/05-quality/reports/tester/`. The script then printed `moves: 1` (only `docs/03-design/UI-31/technical-design.md`), did not touch the four reports (they are no longer in the old layout), and the link check did not complain (they are "inside a role folder"). End state: two BA reports and two Designer reports sit in the tester folder.
- Expected: the rule (process.md "Who owns which file", handoff) places a report by its `author-role`, so they belong in `docs/01-business-analysis/reports/ba/` and `docs/03-design/reports/designer/`; the recipe as written in the handoff ("expect a conflict only if a branch edited a moved file's lines") does not mention this case.
- Suggested fix (Engineer, not tried by me): make the script also move a report that sits in a role folder not matching its `author-role` / `Role:`, and make the link check report that mismatch; or document the recipe with `git merge -X no-renames` (not tested).
- Also seen (not a defect): the same merge conflicts in content in `docs/01-business-analysis/spec/ui-09-home.md`, `docs/03-design/UI-09/screen-spec.md`, `docs/03-design/UI.md`, `package.json` (test list), as the handoff predicts; links in the conflicted files were still rewritten by the script.
