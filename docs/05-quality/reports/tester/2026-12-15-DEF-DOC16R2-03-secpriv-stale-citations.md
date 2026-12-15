---
id: DEF-DOC16R2-03
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/SECURITY-PRIVACY.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r2.md
---
Role: tester

# DEF-DOC16R2-03: SECURITY-PRIVACY.md cites ARCHITECTURE.md and gptk.rs at lines that moved
- Severity: minor   Priority (PM): to set
- Commit: HEAD 5f7ab4d plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r2 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
In SECURITY-PRIVACY.md section 5 read "ARCHITECTURE.md:45-53" and "ARCHITECTURE.md:55"; section 2 point 3 and section 10 cite "lib/adapters/gptk.rs:12" for "Nothing from the image is ever run". Run `sed -n 45,53p docs/02-architecture/ARCHITECTURE.md`, `grep -n "Network use\|No torrent code" docs/02-architecture/ARCHITECTURE.md`, `sed -n 12,14p crates/library/src/adapters/gptk.rs`.
## 2. Expected result
Each file:line citation points at the text it is cited for (the document says "evidence is file:line in the tree of 2026-12-15").
## 3. Actual result
ARCHITECTURE.md:45-53 is the start of section 3 (containers); the network table is at lines 34-43 and the "No torrent code" sentence is line 44 (cited as :55). gptk.rs line 12 is a blank doc-comment line; "Nothing from the image is ever run" is line 14 (the range 1-12 cited in section 10 stops two lines short). All other citations checked (about 100, listed in the test report) resolve correctly. The ARCHITECTURE.md citations went stale because the SAD was edited after the engineer wrote this page.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
