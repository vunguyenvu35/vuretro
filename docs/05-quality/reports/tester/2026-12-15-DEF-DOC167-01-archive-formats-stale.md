---
id: DEF-DOC167-01
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/INTERFACE-SPEC.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md
---
Role: tester

# DEF-DOC167-01 — INTERFACE-SPEC says archive_formats is [] on main and that nothing reads it; step 5a is on main
- Severity: major   Priority (PM): to set
- Commit: main 983efb8 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep, Chrome headless   Frequency: always
- Found in: r1, docs/02-architecture/INTERFACE-SPEC.md
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
1. Read INTERFACE-SPEC section 2.2 row `pc_options` (line 109) and section 9 row O-5 (line 465).
2. `grep -n ARCHIVE_FORMATS_VISIBLE crates/library/src/adapters/native_installer.rs` gives `const ARCHIVE_FORMATS_VISIBLE: bool = true;` (line 142); `pc_archive_formats()` returns `archive_formats(ARCHIVE_FORMATS_VISIBLE)` (line 389-391); `crates/core/src/service.rs:1785` copies it into `options.archive_formats`; `ui/src/components/PcWizard.svelte:34,142,145` reads it.
3. `git log --oneline -- crates/library/src/adapters/native_installer.rs` shows 457b348 "WIZ-ARCHIVE: the wizard now offers zip, 7z and rar archives" on main.
## 2. Expected result
The document is derived from main (its own claim). On main `pc_options` returns the archive formats (zip, 7z, rar); O-5 lists only Ask and archive_job_running as unused.
## 3. Actual result
Line 109 says "archive_formats is [] on main (the wizard switches it on in WIZ-ARCHIVE 5a)". Line 465 (O-5) says `PcOptions::archive_formats` exists but nothing on main produces or reads it. Both are false: 5a is merged, the field is produced and read. A reader would conclude the archive wizard is not offered. Also check section 10 and the Tester gate list for the same claim.
## 4. Failing test / test to add
Re-run the check named in step 1 after the fix; no code test (document defect).
