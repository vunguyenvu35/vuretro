---
id: HANDOFF-STO-18-r1-merge
status: draft
date: 2026-12-07
author-role: engineer
sources: git merge of main (2713d31, DES-17) into worktree-agent-a5c5a9c492607c3cf
links: STO-18, DES-17, TST-08 (docs/04-wbs/backlog.md); docs/08-implementation/reports/engineer/2026-12-07-handoff-STO-18-r1.md
---
# STO-18 r1: merge of main

**Conflicted:** `scripts/ui-shots.lib.mjs` (`listScenarios`) and `scripts/ui-shots.test.mjs` (both sides added a test at the same place). `docs/03-design/UI.md` and `docs/04-wbs/backlog.md` merged by themselves (checked: DES-17, UI-03 and STO-18 rows and both UI.md additions are present, no markers).

**Resolved, keeping both sides:**
- `listScenarios` now returns the six tabs, `settings:data:system-scope`, the three STO-18 scenarios (`settings:data:leftover`, `settings:data:confirm-clean`, `library:confirm-remove`), then the DES-17 `sidebar:*` states. `SIDEBAR_STATES`, `boxesOverlap`, the `sidebar` branch of `expandScenarios` and `MOCKUP_EXTRA_STATES` are all kept.
- The test file keeps the STO-18 test and the two DES-17/DEF-013 tests unchanged.

**One small change added at the request of the coordinator:** the Disk space head line now says "(its Windows, files and saves go with it)" (`Storage.svelte`, one line; consistent with REQ-RM-05 and the Remove box). `real/data-leftover.png` and `real/data-confirm-clean.png` were regenerated; they differ from the PASSed ones only by that wording (the head text wraps at a different word). `real/library-confirm-remove.png` is byte-identical.

**Checks after the merge (macOS):** `cargo fmt --check` clean; clippy `-D warnings` clean (workspace and `src-tauri`); `cargo test --workspace`: green. On the first run `frontend::env_tests::other_threads_do_not_count_as_nested` failed once (the known flaky TST-08, in the runner crate, not touched by this item) and passed on `cargo test --workspace --no-fail-fast`. `npm test` 91 of 91; `npm run build` ok.

**Not verified:** the DES-17 sidebar scenarios were not re-run by me (only unit-tested through `npm test`).
