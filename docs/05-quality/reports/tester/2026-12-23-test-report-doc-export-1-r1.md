---
id: TEST-DOC-EXPORT-1-r1
status: final
date: 2026-12-23
author-role: tester
sources: docs/04-wbs/backlog.md (DOC-EXPORT-1); docs/08-implementation/reports/engineer/2026-12-23-handoff-docs-export.md; scripts/docs-export/; scripts/docs-reference/
links: DOC-EXPORT-1, DOCREF-RESHOOT-1, DOCS-HOMEPATH-1
---
Role: tester

# Test report: DOC-EXPORT-1 r1
- Build tested: f4c8c00a5e4e2fbff9795a757c30bedb4de7b4ae (worktree clean, HEAD equals the handed-over commit). Base: a764b4a.
- Date: 2026-12-23. Environment: macOS, pandoc 3.15, rsvg-convert, python3.
- Everything ran in scratch clones under `/private/tmp/claude-501/s/837890841234/scratchpad/dx`. No project file was edited.

## 1. Verdict: FAIL (r1)
**Why:** the acceptance criterion "the files open in Word" is unrun, and my role rules forbid a PASS with a case unrun. There is also evidence against it: three tables in two documents break the OOXML element order, and the same tables are too wide for the page (DEF-DOCEXP-01).

There are 0 blocker and 0 major defects. The build, content, reproducibility, image-loss guard, picture-size fix, reference build and merge all passed.

**To reach PASS in r2:**
1. Fix DEF-DOCEXP-01.
2. Have a person open at least `pc-quickexit.docx`, `steam-engine-patch.docx` and `ARCHITECTURE.docx` in Word, or the stakeholder waives or changes that criterion.
3. Fix DEF-DOCEXP-02, or the PM accepts it in the backlog.

**WPS Office is installed** (`/Applications/wpsoffice.app`); the handoff does not mention it. I did not launch it, because the user does not want other apps driven without being asked. The user could open the three files there. That is useful evidence, but it is not Word.

## 2. Checks
Scope from `git diff --name-only main...f4c8c00`: `scripts/docs-export/`, `scripts/docs-reference/`, generated `.docx` files, one README and the handoff.

| Check | Result |
|---|---|
| `bash -n` on `build.sh` | run, ok |
| Full build | run, exit 0, 31 documents, 11.8 MB |
| Document set, from my own list | run, 31 of 31, none missing or extra |
| Archives, XML, relationships, content types, picture ids | run, all 31 valid |
| Links | run: 114 links between documents and 572 internal links all resolve |
| Element order inside table, cell, paragraph and run properties | run, **3 tables wrong** (DEF-DOCEXP-01); 2 style entries wrong in every file (finding F1) |
| Images | run: 43 references, 43 figures, 56 pictures. All have alt text, correct proportions and fit their page's text area |
| Committed files against a rebuild | run: all 31 differ only in commit hash and creation time |
| Reproducibility | run: byte-identical twice in one clone, and from a second clone with another path and `TMPDIR` |
| Temp path leak | run, none. The `/Users/` text in `INTERFACE-SPEC` (1) and `process` (3) comes from the Markdown |
| Content of all 31 documents against Markdown | run, ok (section 3) |
| Missing image and size mismatch | run, ok (section 4) |
| Reference build, a764b4a scripts against new ones, same input and fixed time | run: all 26 parts identical |
| Trial merge with `main` at dea80e0, then at 538b644 | run: clean merge, exit 0, 31 documents, 13.7 MB, 44 references, 59 pictures. **One figure at 4.5 pt** (DEF-DOCEXP-02) |
| Figures looked at by eye at printed size | run (section 5) |
| cargo, npm | skipped: no Rust or UI file changed |
| Opening in Word, Pages or LibreOffice | **not run**: not installed |
| Opening in WPS Office | **not run**: needs the user |

## 3. Content
I compared every document with its Markdown source, not only a sample.
- **Headings:** 668, same text, level and order. The first heading becomes the cover title.
- **Tables:** 307 tables and 9,724 cells match. My first pass showed table-count differences; the cause was my own parser, which missed tables placed directly under a paragraph.
- **Pipes in code:** the one unescaped case, `CORE=fbneo|pcsx|snes|gba` in DEVELOPMENT, is kept whole in one cell.
- **Metadata:** every front matter key is present.
- **Vietnamese:** all 399 words with Vietnamese letters are intact.
- **Dropped text:** only the `Role:` lines, by design.

## 4. Missing images and the landscape fix
Every failing build exited 1 and left the existing outputs unchanged (checksum before and after).

| Case | Result |
|---|---|
| Missing SVG (SAD); missing PNG (DEVELOPMENT) | stops, naming document, line and image |
| Missing image inside a list; inside a table | stops, same message |
| Reference-style image | stops with a clear message |
| `![foo]` shortcut; alt text over two lines; landscape figure inside a list | stops, but the last log line is blank (F5) |
| Image text inside a `~~~` code block | stops although it is not an image (F5) |
| Sizes missing for one figure | stops: "23 pictures embedded, 20 expected" |
| Width and height swapped | stops: "picture shape ... does not match the size" |
| `--picture-sizes` removed | the SRS figure falls to 6.68 in; with the fix it is 10.12 in, so the fix is real and needed |

## 5. Figures at printed size
I looked at every figure of the merged tree at 96 dpi (100 % on a standard screen), and the two smallest also at 192 dpi (Retina). Nothing is clipped or overlapping, and no sequence message is separated from its arrow by a cut.

Smallest text under 6 pt:

| Document | Figure (pt) | Readable at 100 % |
|---|---|---|
| ARCHITECTURE | `c4-components-runner-play`: 5.56 at f4c8c00, **4.47 after the merge** | after the merge: marginal at 96 dpi, clear at 192 dpi |
| ARCHITECTURE | `c4-components-library` 5.25 | yes, small |
| ARCHITECTURE | `rom-detection` 5.48 (after the merge only) | yes, small |
| ARCHITECTURE | `c4-components-core` 5.56, `seq-launch-wine` 5.71, `seq-steam` 5.71, `c4-containers` 5.74, `seq-launch-console` 5.78 | yes, small |
| TEST-PLAN | `test-levels` 5.57 | yes, small |
| INTERFACE-SPEC | `interface-command-event-map` 5.60 | yes, small |
| DATA-DICTIONARY | `er-data-dictionary-library` 5.64, `er-data-dictionary-windows` 5.67 | yes, small |
| USE-CASES | `use-cases-setup-console` 5.70 | yes, small |
| GLOSSARY | `glossary-console-play` 5.71, `er-domain-console` 5.85, `er-domain-windows` 5.85 | yes, small |
| SRS | `srs-product-perspective` 5.96 | yes, small |

That is 16 figures at f4c8c00 and 17 after the merge.

**Does this break a written criterion?** No.
- DIAGRAM-STYLE D5 sets 13 px at the SVG's natural width, and it is not about print.
- "Readable at 100 %" is a criterion of DOCREF-IMAGES-1, not of this item.
- The only number is `MIN_PT = 6.0` in `export.py`, described there as an aim.

So 5.2 to 6 pt is a finding. The 4.47 pt figure is a minor defect, because it is outside the range the handoff states. A minimum print size is a decision for the Designer or the stakeholder.

## 6. Defects

### DEF-DOCEXP-01: tables inside a list have invalid property order and run past the right margin
- Severity: minor for now. It becomes a blocker if Word refuses or repairs the files. Frequency: always. Commit: f4c8c00.
- Affected: `spec/pc-quickexit.docx` (2 tables) and `spec/steam-engine-patch.docx` (1 table).
- Steps: run the build, unzip either file and read `<w:tblPr>` of the indented tables in `word/document.xml`.
- Expected: the OOXML order `tblW, jc, tblInd, tblBorders, tblLayout, tblLook`, and indent plus width within the text width.
- Actual: `tblW, tblBorders, jc, tblInd, tblLayout, tblLook`. Indent 720 plus width 9638 exceeds the text width of 9638 by 720 twips (0.5 in).
- Cause: `fix_table` in `scripts/docs-reference/post.py` inserts the borders right after `tblW` and always sets the full width. The code is older than this item, but the reference document has no indented table, so the export is the first to show it.
- Test to add: check property order, and indent plus width, for every table.
- Not known: how Word reacts.

### DEF-DOCEXP-02: after merging with `main`, one SAD figure prints at 4.5 pt with no warning
- Severity: minor. Frequency: always. Commit: f4c8c00 merged with dea80e0 or 538b644.
- Steps: merge, run the build and read the log line for `c4-components-runner-play.svg`: "1400x1220 svg -> portrait, 1 part(s), 6.69 in wide, smallest text 4.5 pt".
- Expected: about 6 pt (`MIN_PT`), or at least a warning.
- Actual: 4.47 pt on a portrait page, exit 0, no warning.
- Cause: the figure was redrawn taller on `main` (db2a1c2). Height limits it, so landscape would give only about 4.6 pt. The cut rule needs height above 0.9 of the width (1260) and the figure is 1220.
- Fix options: re-lay out the figure (the right half is mostly empty), or change the cut rule. A log warning below a chosen limit would catch the next one.

## 7. Findings (no defect raised)
- **F1:** two styles in every file have `jc` before `spacing`, which is also the wrong order. It comes from `make_ref.py`; the committed Vietnamese reference document has it too, and pandoc's stock file does not. Worth fixing with DEF-DOCEXP-01.
- **F2:** the committed `.docx` files show a764b4a, and `main` has changed since. After the merge, rebuild from `main` and commit the result, as the handoff says.
- **F3:** the handoff says 44 image references at a764b4a; the correct number is 43. 44 is the count after the merge.
- **F4:** the last part of `seq-steam` (4 of 4) is a landscape page with only the participant row and the legend.
- **F5:** some failures end with a blank log line, and `~~~` code blocks are not recognised. Both fail safely.
- **F6:** `process.docx` repeats the home folder path, already logged as DOCS-HOMEPATH-1. Rebuild after that fix.
- **F7:** the committed reference `.docx` differs from what the a764b4a scripts produce. I confirmed that `document.xml` differs, and that it predates this item. I did not trace the cause.

## 8. Not verified
- Opening, repair prompts and layout in Word, Pages, LibreOffice or WPS.
- Page breaks, page numbers, table of contents page numbers, and headers and footers as displayed.
- Whether caption and note stay on the same page as the tallest landscape figures (6.0 in of about 6.6 in is used, so it is tight).
- Paper printing: sizes are calculated and viewed on screen.
- Quick Look: I saw only the first page of the SAD and `pc-quickexit`. Both look clean and professional, with correct Vietnamese.
- Linux and Windows. Rebuilds were compared on this machine only; other pandoc or rsvg versions may give different bytes.

## 9. Traceability
| Acceptance criterion | Result |
|---|---|
| A committed script builds one `.docx` per baseline document from Markdown, in English | met |
| Images included | met; DEF-DOCEXP-02 after the merge |
| The files open in Word | **not verified**; DEF-DOCEXP-01 counts against it |
| How to re-run it is documented | met (script header, generated README, handoff) |

## 10. Recommendation
Return to the Engineer for DEF-DOCEXP-01, F1 and DEF-DOCEXP-02. Ask the user to open the three named files, best done on the r2 build. The r2 check can be limited to those fixes, a rebuild and the reference comparison. That comparison will show a difference in the styles if F1 is fixed, which would be expected.
