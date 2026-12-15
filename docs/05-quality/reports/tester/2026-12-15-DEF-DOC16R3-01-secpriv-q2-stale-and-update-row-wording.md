---
id: DEF-DOC16R3-01
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/SECURITY-PRIVACY.md, docs/02-architecture/ARCHITECTURE.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-r3.md
---
Role: tester

# DEF-DOC16R3-01: SECURITY-PRIVACY Q2 still says ARCHITECTURE calls the update check "on request"; the SAD row quotes a setting name that is not in the UI
- Severity: minor   Priority (PM): to set
- Commit: HEAD c478bd9 plus uncommitted working tree   Environment: macOS, read-only checks (grep, python3, node, Chrome headless render of local SVG files)   Frequency: always
- Found in: r3 (DOC-16)   Owner: author of the document   Status: new
## 1. Steps to reproduce
Read SECURITY-PRIVACY.md line 153 (Q2) and ARCHITECTURE.md line 40 (row "App update"). Then `grep -n "Check for updates" ui/src/components/AboutDialog.svelte` and read `ui/src/lib/update.svelte.js` lines 7-13.
## 2. Expected result
After the round-2 fix of DEF-DOC16R2-02 the two documents agree and Q2 no longer reports a contradiction that was removed. A name in quotation marks is the label in the UI.
## 3. Actual result
ARCHITECTURE.md line 40 is now correct about timing (about 4 s after start, on request too, install on request) and points at backlog SEC-AUDIT-1.4. But (a) SECURITY-PRIVACY.md Q2 still says "ARCHITECTURE.md says the update check is on request. Which is intended" although ARCHITECTURE no longer says so; (b) the row calls it the "automatic check" setting, but the checkbox in About reads "Check for updates when Vuretro starts" (AboutDialog.svelte:46); (c) the row does not say that the check is on by default (the stored value is on unless it is "off"), which SECURITY-PRIVACY section 5 does say and which is the privacy-relevant fact.
## 4. Failing test / test to add
Docs only: re-run the same command after the fix.
