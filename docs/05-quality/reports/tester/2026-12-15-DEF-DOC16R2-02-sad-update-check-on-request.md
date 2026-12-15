---
id: DEF-DOC16R2-02
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/ARCHITECTURE.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r2.md
---
Role: tester

# DEF-DOC16R2-02: ARCHITECTURE.md says the app update is checked on request; the code checks a few seconds after start by default
- Severity: minor   Priority (PM): to set
- Commit: HEAD 5f7ab4d plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r2 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read ARCHITECTURE.md line 40 (row "App update", When column: "check and install on request in the UI"). Then read `ui/src/lib/update.svelte.js` lines 7-13 (`read()` is true unless the stored value is `off`) and 66-74 (`checkAtStart`, 4000 ms), and `ui/src/App.svelte:35` (it is called at start).
## 2. Expected result
The SAD says all claims were checked against the code of main on 2026-12-15, so the table matches the code. SECURITY-PRIVACY.md section 5 states the true behaviour.
## 3. Actual result
The update check runs about 4 seconds after start unless the user switched it off in About (default on); only the install is on request. SECURITY-PRIVACY.md Q2 already notes the contradiction, but the SAD was not corrected, so the two documents of the same set disagree. Privacy-relevant: it is a network request the user did not ask for.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
