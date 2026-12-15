---
id: DEF-DOC167-03
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/INTERFACE-SPEC.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md
---
Role: tester

# DEF-DOC167-03 — INTERFACE-SPEC O-3 says reset_mame_inputs is the only command with logic beyond glue; the doc's own tables list others
- Severity: minor   Priority (PM): to set
- Commit: main 983efb8 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep, Chrome headless   Frequency: always
- Found in: r1, docs/02-architecture/INTERFACE-SPEC.md
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
Read section 9 O-3 (line 463) and the 'Implemented by' column marked 'shell' (open_url with url_allowed, reveal_path, open_pc_folder, rename_pad, check_update, install_update). Section 10 also says handleMenu is in App.svelte: it is in ui/src/lib/store.svelte.js (imported at App.svelte line 3).
## 2. Expected result
O-3 either says 'one of the commands' or lists them; section 10 names the right file.
## 3. Actual result
'the only command with logic beyond glue' contradicts the shell rows; the handleMenu note names the wrong file (and the page's menu handling can be read, so that not-verified line can be closed).
## 4. Failing test / test to add
Re-run the check named in step 1 after the fix; no code test (document defect).
