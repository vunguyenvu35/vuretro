---
id: DEF-DOC165-02
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/ARCHITECTURE.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-3-to-16-6.md
---
Role: tester

# DEF-DOC165-02 — ARCHITECTURE.md section 10 says cnc-ddraw and winetricks are not SHA-256 pinned; the code pins both
- Severity: minor   Priority (PM): to set
- Commit: HEAD 80401de plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node scripts/docs-linkcheck.mjs)   Frequency: always
- Found in: r1, docs/02-architecture/ARCHITECTURE.md   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read ARCHITECTURE.md section 10, row "Downloads of Wine, DXVK, DXMT and engines ...". Then `grep -n "DDRAW_SHA256\|WINETRICKS_SHA256" crates/library/src/adapters/wine_installer.rs`.
## 2. Expected result
The row names only what is really unpinned.
## 3. Actual result
The row says "pinned by SHA-256, except the cnc-ddraw zip and the winetricks script, not checked here". The code has `DDRAW_SHA256` (line 40, used by `download_checked` at line 948) and `WINETRICKS_SHA256` (line 2185, checked at 2208). The risk is overstated and a debt item would be raised for nothing. Not verified by the Tester: whether DXVK and DXMT entries carry a hash (the Wine, Sikarugir and frameworks constants do).
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
