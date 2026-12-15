---
id: DEF-DOC16R2-01
status: draft
date: 2026-12-15
author-role: tester
sources: docs/01-business-analysis/USE-CASES.md, docs/01-business-analysis/SRS.md, docs/assets/diagrams/use-cases-setup-console.mjs, srs-product-perspective.mjs
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r2.md
---
Role: tester

# DEF-DOC16R2-01: UC-19 torrent download is catalogued as built (Hidden) and drawn in two diagrams, but no torrent code exists
- Severity: major   Priority (PM): to set
- Commit: HEAD 5f7ab4d plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r2 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Run `grep -rli torrent crates src-tauri/src ui/src` (no hit) and `grep -n torrent crates/*/Cargo.toml src-tauri/Cargo.toml Cargo.toml` (no hit). Then read USE-CASES.md line 55 (status legend), line 77 (UC-19), line 30 (actor "Torrent peers"), and look at the pictures `use-cases-setup-console.svg` (UC-19 "Download by torrent (hidden)", Torrent peers) and `srs-product-perspective.svg` (Internet box lists "torrent download").
## 2. Expected result
The BA documents say "checked against the code" and the status legend defines Hidden as "built but off by default". A feature that has no code must be Planned (as UC-20 Netplay is). It must agree with ARCHITECTURE.md line 44 ("No torrent code exists: ADR-003 (librqbit) is still Proposed") and with spec torrent-download.md (status: review, not approved).
## 3. Actual result
USE-CASES.md marks UC-19 "Hidden (off by default)", which by its own legend means built. The code has no torrent implementation at all. The same picture claim is drawn in use-cases-setup-console.svg (solid actor arrow to a normal use-case box, with an external "Torrent peers") and in srs-product-perspective.svg (Internet: "core buildbot, cover art, torrent download"). SRS section 3 and the SRS context line also list the torrent download as a network use without saying it is planned. A reader would believe the app can download by torrent. The SAD in the same set says the opposite.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
