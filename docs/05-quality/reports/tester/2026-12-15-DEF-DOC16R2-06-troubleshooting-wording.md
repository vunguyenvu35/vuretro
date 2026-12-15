---
id: DEF-DOC16R2-06
status: draft
date: 2026-12-15
author-role: tester
sources: docs/09-user-guide/TROUBLESHOOTING.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r2.md
---
Role: tester

# DEF-DOC16R2-06: TROUBLESHOOTING.md quotes a button label that does not exist and a dev command that DEVELOPMENT.md documents differently
- Severity: trivial   Priority (PM): to set
- Commit: HEAD 5f7ab4d plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r2 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read TROUBLESHOOTING.md row "Gamepad not detected or wrong player" ("**Swap players**") and sections 2 and 5 ("RUST_LOG=debug make dev"). Run `grep -n "Swap" ui/src/components/Controls.svelte` and read DEVELOPMENT.md line 145.
## 2. Expected result
A quoted UI label is the label in the code; a command is the one the developer guide gives.
## 3. Actual result
The button reads "Swap player 1 and 2" (Controls.svelte:285). DEVELOPMENT.md documents `RUST_LOG=debug make demo`; `make dev` was not run, so whether RUST_LOG reaches the runner through the Tauri app is not verified. Everything else checked in this file (about 30 quoted messages and paths, all make targets by make -n, 8 links) is correct.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
