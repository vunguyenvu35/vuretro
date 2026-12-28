---
id: HANDOFF-DOC-REBUILD-r1
status: draft
date: 2026-12-28
author-role: engineer
sources: the context note of DOCREF-RESHOOT-1 (deleted at clean-up; in git history at 0f13aaa)
links: docs/04-wbs/backlog.md (DOCREF-RESHOOT-1 criterion 4, DOC-EXPORT-1)
---
Role: engineer

# Handoff: DOCREF-RESHOOT-1 (criterion 4) and DOC-EXPORT-1, Word rebuild r1
- Branch: DOC-REBUILD (prefix "docs/"). Outputs: 0c5feec (reference file), 18de5b5 (export); this report and the context note follow in one commit. Environment: macOS, pandoc 3.15.
- `git status --porcelain` empty after the last commit. No `git archive` run: the export needs git history, and no code changed.
- Estimate 15 min, within the 45 min limit. No child agents. Context note updated: yes.
## 1. Done
- Reference file rebuilt: today's `home-open`, `rail-tip-hover` and `display` pictures, one caption date, valid order in the two caption styles.
- Baseline export rebuilt: 32 files (31 before; `macro-keys` is new), index of 32 rows at commit 0c5feec.
## 2. How to build and check
The commands are in the context note, "Commands and results" (deleted at clean-up; in git history at 0f13aaa).
## 3. Self-check results, not a PASS confirmation
- Both builds exit 0; `test_export.py` 11 of 11; every .docx passes `unzip -t`; link check 142 problems, as on main.
- 15 warnings under 6 pt, lowest 5.2 pt, all known. 66 figures, none larger than its text area (XML).
- `cdc92fc` is found in all five DOCREF-IFDD-2 documents. User names, home paths and addresses: the same documents and counts as in the last build.
- Seen as Quick Look thumbnails: the first page of the reference file, `macro-keys`, `ARCHITECTURE` and `DATA-DICTIONARY`; table or changed pages of these and of `steam-engine-patch`, `SECURITY-PRIVACY`, `INTERFACE-SPEC`, `ADRs` and `process`; the new pictures at full size. No broken table and no cut text.
## 4. Spec gaps
None.
## 5. Not verified
- Not opened in Word, WPS, Pages or LibreOffice: page breaks, contents page numbers and landscape pages were not seen.
- Not every page was looked at. The diagrams are byte-identical to the last build and were not looked at again.
- Known limits stay: DOCREF-FIG-STEAM-1, DOCS-HOMEPATH-1, small text (DOC-EXPORT-2 N4). A fix after the user's Steam round may need one more export.
