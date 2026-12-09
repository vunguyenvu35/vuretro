---
id: DEF-UI10-01
status: open
date: 2026-12-08
author-role: tester
sources: docs/03-design/UI-10/screen-spec.md (C10), scripts/ui-shots.hover.mjs line 196
links: docs/05-quality/reports/tester/2026-12-08-test-UI-10-r2.md
---
Role: tester

# DEF-UI10-01 (minor) The harness does not judge C10 for an active system row

- Severity: minor (the product is right; the regression guard is missing).
- Found in: UI-10 r2, uncommitted worktree ui-10.
- Spec: C10 last clause: "active system row count `color` with and without hover are equal (= `--muted`, +/- 2)".
- Seen: `scripts/ui-shots.hover.mjs` calls `countHoverProblems` only when `!(hs.active && hs.sys)`. Nothing else reads the `small` colour of an active system row. `activeSystemHoverProblems` (lib) compares only the row text colour and the bar.
- Proof (scratch copy, mutation, `sidebar:rail-hover-column`): removing `nav button[style*="--c"].active small { color: var(--muted) }` (Sidebar.svelte line 467) = scenario `ok`; changing it to `--faint` = scenario `ok`. In both, the count of the open system row is no longer `--muted` and the Designer's clause is broken, unseen.
- Measured by hand on the real product (own script): count of an active system row (Neo Geo) is rgb(139,147,167) at rest and on hover, so the product meets the clause today.
- Missing: in the expanded hover scenario, for an active system row, assert `rest.count` and `hover.count` are equal and within 2 per channel of `--muted` rgb(139,147,167) (a small lib function plus a unit test with a red case).
- Not fixed by the Tester.
