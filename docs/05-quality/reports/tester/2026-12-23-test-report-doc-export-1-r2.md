---
id: TEST-DOC-EXPORT-1-r2
status: final
date: 2026-12-23
author-role: tester
sources: docs/04-wbs/backlog.md (DOC-EXPORT-1); docs/08-implementation/reports/engineer/2026-12-23-handoff-docs-export.md; scripts/docs-export/; scripts/docs-reference/
links: DOC-EXPORT-1, DOCREF-RESHOOT-1, DOCS-HOMEPATH-1, TEST-DOC-EXPORT-1-r1
---
Role: tester

# Test report: DOC-EXPORT-1 r2
- Build tested: b3c5dd84a9530d4bbf6ee357764587ea2ba1b8c2. The worktree is clean and its HEAD is this commit. It includes `main` at a68ea88, which was still the head of `main` at my last check.
- Date: 2026-12-23. Environment: macOS, pandoc 3.15, rsvg-convert, python3.
- Everything ran in scratch clones under `/private/tmp/claude-501/s/837890841234/scratchpad/dx`. I edited no project file and launched no app.
- r1 was FAIL at f4c8c00.

## 1. Verdict: PASS (r2)
Both r1 defects are fixed, there are 0 open defects, and every check in the r2 scope passed. The "files open in Word" criterion is met by stakeholder decision, on evidence from WPS Office.

**Limit to keep on record: no exported file has been opened in Microsoft Word.**

## 2. "The files open in Word"
- **Evidence:** the user opened `pc-quickexit`, `steam-engine-patch` and `ARCHITECTURE` (r2 files at b3c5dd8) in WPS Office and answered "Mở bình thường".
- **Decision:** "Chấp nhận WPS", stakeholder, 2026-12-23. Both answers reached me through the coordinator.
- **What it shows:** the three files open normally in WPS. The user did not comment separately on repair messages, table margins, page numbers or pictures, so I do not record those as confirmed one by one.
- **What it does not show:** how Word behaves. WPS may accept things Word does not, so without the decision this would not have been enough. The known order errors that made Word a specific risk in r1 are gone from all 31 files.
- The other 28 files were not opened by anyone; they were checked by script.

## 3. Checks
Scope from `git diff --name-only main...b3c5dd8`: `scripts/docs-export/`, `scripts/docs-reference/`, generated files and the handoff, limited to the r1 recommendations.

| Check | Result |
|---|---|
| Rebuild from a clean clone | run: exit 0, 31 documents, 13.7 MB |
| Committed files against the rebuild | run: all 31 differ only in commit hash and creation time. They were built from 47f039e; only the handoff and the generated files changed after it |
| Reproducibility | run: byte-identical from a second clone with another path and `TMPDIR` |
| My own structure check, committed and rebuilt files | run: 31 of 31 valid, no order error, 114 document links and 574 internal links resolve, no temp path |
| Images | run: 44 references, 44 figures, 60 pictures, all within their page's text area |
| Content of all 31 documents against Markdown | run: 670 headings, 308 tables, 9,851 cells and 404 Vietnamese words match. Only the `Role:` lines are dropped, by design |
| New tests | run: 11 of 11 pass |
| Tests seen failing first | run at d8e9c2b: the 10 tests there fail (4 only because `ooxml_check` did not exist yet). The 11th test came later; I did not see it fail |
| Mutations of the fixes | run: 4 of 5 caught (N1) |
| New build check, `ooxml_check.py` | run (section 4) |
| Reference build, a764b4a scripts against r2, same input and fixed time | run: 25 of 26 parts identical. `styles.xml` is identical once `jc` and `spacing` are swapped in 2 styles, as expected |
| Failure messages (F5) | run (section 5) |
| Re-cut runner/play figure, viewed at printed size | run (section 4) |
| Other figures, viewed again | skipped: their size, page and cut are the same as in r1, where I viewed them all |
| Trial merge with `main` | skipped: `main` at a68ea88 is already merged in |
| cargo, npm | skipped: no Rust or UI file changed |
| Microsoft Word, Pages, LibreOffice | not run: not installed; see section 2 |

## 4. Defects from r1

**DEF-DOCEXP-01 (tables in lists): fixed, closed.**
- The three tables now have the valid order `tblW, jc, tblInd, tblBorders, tblLayout, tblLook`.
- Width 8918 plus indent 720 equals the text width of 9638. The column grid and every row also add up to 8918.
- An extra case also built valid: a table in a quote and one three list levels deep.
- The new check names exactly these 3 tables and the 2 styles on the r1 files, and finds 0 problems in the r2 files.
- With the old style code, or the old table width, put back, the build stops and names the fault.

**DEF-DOCEXP-02 (figure at 4.5 pt): fixed, closed.**
- `c4-components-runner-play` is now two landscape parts at 6.8 pt.
- I viewed both at 96 dpi. All text is readable, no box or arrow is cut, and the group frames continue from part 1 to part 2.
- The captions say "part 1 of 2" and "part 2 of 2". The legend is only on part 2.
- It is the only figure whose layout changed since the r1 trial merge.

New defects: none.

## 5. Findings from r1

| Finding | Result |
|---|---|
| F1, style order | fixed in every exported file |
| F3, 44 or 43 references | corrected in the handoff; 44 is right now that `main` is merged |
| F5, blank last log line | fixed. Missing SVG, `![foo]`, alt text over two lines and a landscape figure in a list each exit 1, leave the outputs unchanged and end with an error line |
| F5, `~~~` blocks | fixed: image text inside one no longer stops the build |

## 6. New findings (none blocks)
- **N1:** no test covers the call from `post.py` to the build check. With `if bad:` disabled, all 11 tests still pass. The check itself is tested and works in a real build. Suggested backlog item: one test that `post.py` exits with an error on a bad document.
- **N2:** a code block indented 4 or more spaces inside a list is not recognised, so image text in it stops the build. It fails safely, with document and line.
- **N3:** when pandoc's filter stops the build, the message names the document and the reason, but not the line.
- **N4:** 15 figures print between 5.2 and 5.8 pt, and the build now warns about each. `srs-product-perspective` is 5.96 pt and is not warned about because it rounds to 6.0. In r1 I found all of them small but readable at 100 %, and no written criterion is broken. A minimum print size is for the Designer or the stakeholder to set.
- **Still open from r1:**
  - F4: the last `seq-steam` page holds only the participant row and legend.
  - F6: `process.docx` repeats the home folder path (DOCS-HOMEPATH-1).
  - F7: the committed Vietnamese reference `.docx` was not rebuilt, so it keeps the old order in 2 styles.

## 7. Not verified
- Microsoft Word: opening, repair prompts, layout and field updates.
- Page breaks, page numbers and contents page numbers. I did not see them, and the user did not comment on them.
- Whether caption and note stay on the same page as the tallest landscape figures.
- Printing on paper, Linux, Windows, and other pandoc or rsvg versions.

## 8. Traceability

| Acceptance criterion | Result |
|---|---|
| A committed script builds one `.docx` per baseline document from Markdown, in English | met |
| Images included | met |
| The files open in Word | met by stakeholder decision, on WPS Office evidence; not tried in Microsoft Word |
| How to re-run it is documented | met |

## 9. For the merge
- If `main` changes a source document or diagram before the merge, rebuild from `main` and commit `docs/presentation/baseline/`.
- Checks to repeat on the merged tree: `python3 -B scripts/docs-export/test_export.py` and one run of `scripts/docs-export/build.sh`.
- Record in the backlog that the files were opened in WPS Office only. If someone later opens one in Word and sees a repair message, reopen DEF-DOCEXP-01 or log a new defect.
