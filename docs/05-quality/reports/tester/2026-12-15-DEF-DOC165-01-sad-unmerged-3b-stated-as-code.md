---
id: DEF-DOC165-01
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/ARCHITECTURE.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-3-to-16-6.md
---
Role: tester

# DEF-DOC165-01 — ARCHITECTURE.md describes unmerged WIZ-ARCHIVE step 3b as existing code
- Severity: major   Priority (PM): to set
- Commit: HEAD 80401de plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node scripts/docs-linkcheck.mjs)   Frequency: always
- Found in: r1, docs/02-architecture/ARCHITECTURE.md   Owner: author of the document   Status: new
## 1. Steps to reproduce
Run `grep -rn "try_lock\|staging.lock\|resolve_pc_archive\|pc_archive_status" crates src-tauri/src ui/src/lib/api.js` in the main checkout, and `grep -rn "fn sweep" crates src-tauri/src`. Then read ARCHITECTURE.md sections 5.3 (last paragraph and `resolve_pc_archive` in the diagram) and 12 "Archives in the PC wizard" (Commands, Staging).
## 2. Expected result
The SAD says it was "checked against the code on 2026-12-15" (line 13), so every present-tense statement must be true of `main`, or be marked as designed and not built (as DATA-DICTIONARY.md sections 13.2 and Q-14 do).
## 3. Actual result
Not in `main`: the `.staging.lock` file with `File::try_lock`, the start-up background sweep of `.arc-*`/`.iso-*`/`.del-*`, the commands `resolve_pc_archive` and `pc_archive_status`. The grep finds them only in the unmerged worktrees `.claude/worktrees/eng-wizarchive-3b` and `eng-pcart-core`. ARCHITECTURE states them as facts ("At start-up a background sweep removes leftover folders under the lock", "A lock file ... is held with File::try_lock for the life of the process", command list includes the two). Also section 7 "Staging and atomic moves" says leftovers "are swept at start-up under a process-lifetime lock". The DATA-DICTIONARY (same TA, same day) says the opposite: "not yet in the code". The two documents contradict each other and the SAD is the wrong one.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
