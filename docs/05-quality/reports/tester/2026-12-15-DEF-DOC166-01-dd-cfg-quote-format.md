---
id: DEF-DOC166-01
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/DATA-DICTIONARY.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-3-to-16-6.md
---
Role: tester

# DEF-DOC166-01 — DATA-DICTIONARY.md section 8 says core options are written as key = "value"; the code writes key = value
- Severity: minor   Priority (PM): to set
- Commit: HEAD 80401de plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node scripts/docs-linkcheck.mjs)   Frequency: always
- Found in: r1, docs/02-architecture/DATA-DICTIONARY.md   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read DATA-DICTIONARY.md section 8, first bullet. Read `render_config` in `crates/settings/src/core_options.rs` (lines 23-31).
## 2. Expected result
The written format is described as the code writes it.
## 3. Actual result
`render_config` writes `format!("{k} = {v}\n")`, no quotes. The parser accepts quoted values (its test reads `snes9x_region= "pal"`), so the file is readable both ways, but the dictionary states the written form wrongly.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
