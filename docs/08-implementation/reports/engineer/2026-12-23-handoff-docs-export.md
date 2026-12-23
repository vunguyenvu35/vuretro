---
id: HANDOFF-DOC-EXPORT-1-r2
status: draft
date: 2026-12-23
author-role: engineer
sources: scripts/docs-export/, scripts/docs-reference/, the brief of DOC-EXPORT-1, the Tester's r1 report (FAIL at f4c8c00)
links: docs/presentation/baseline/README.md, docs/04-wbs/backlog.md
---
Role: engineer

# Handoff: DOC-EXPORT-1 r2 (baseline documents to Word)

Branch `worktree-agent-a6995cf00a613d06f`, with `main` at a68ea88 merged in. The `.docx` files are built from commit 47f039e. The head hash is in the hand-back to the PM. These are self-check results, not a PASS confirmation.

## 1. Done
- `scripts/docs-export/build.sh` exports 31 `.docx` files (15 single documents, 15 specs, all ADRs in one file) and an index to `docs/presentation/baseline/`, 13.7 MB in total.
- Each file has a cover, a front matter table, a table of contents and the house style of the reference document. SVGs are rendered at 2x; wide diagrams go on landscape pages and tall ones are cut into parts.
- `scripts/docs-reference/` holds the shared parts. Its defaults still build the Vietnamese reference document.

## 2. How to run
```sh
scripts/docs-export/build.sh                          # build date = today
BUILD_DATE=2026-12-23 scripts/docs-export/build.sh    # fixed build date
python3 -B scripts/docs-export/test_export.py         # 11 tests
```
Needs pandoc 3.x, rsvg-convert, python3 and git. If `main` changes a source document or diagram before the merge, rebuild from `main` and commit `docs/presentation/baseline/`.

## 3. Fix round r2
| Item | Fix | Evidence |
|---|---|---|
| DEF-DOCEXP-01 | `post.py` puts the borders at their schema place and makes an indented table narrower by its indent | the 3 tables now read `tblW jc tblInd tblBorders tblLayout tblLook`, width 8918 plus indent 720 = 9638 |
| Build check | new `ooxml_check.py`, run by `post.py` on every document: order of table, cell, paragraph and run properties, and indent plus width of every table | on the r1 files it names exactly the 3 tables and the 2 styles, and stops the unfixed build; 0 problems in the 31 files now |
| F1 | `Caption` and `CaptionedFigure` have `spacing` before `jc` | see the reference comparison below |
| DEF-DOCEXP-02 | a diagram limited by its height whose text would print under 5 pt is cut once, in a blank gap, over two landscape pages | `c4-components-runner-play` prints at 6.8 pt (was 4.5); both parts viewed, no box cut; the figure was not redrawn |
| Small text warning | `WARN <file>: smallest text prints at N pt, below the 6 pt aim` | 15 figures are reported, 5.2 to 5.8 pt; none is below 5 pt |
| F5 | `~~~` blocks are recognised; the last log line of a failed build gives the reason | tried: missing SVG, `![foo]`, alt text over two lines, landscape figure in a list, image text in `~~~` |
| F3 | the r1 handoff said 44 image references; the right number at a764b4a was 43 | 44 is the count now, with `main` merged |

The tests were committed failing (d8e9c2b), before the fixes (47f039e). The test for the pandoc failure message was added later and was seen failing before its fix.

## 4. Self-check results
| Check | Result |
|---|---|
| Expected documents, `unzip -t`, XML well-formed, internal links | 31 of 31 |
| Images | 44 references = 44 figures, 60 pictures; equal per document; all fit their page's text area |
| Temp paths | none; the `/Users/` and `/tmp/` strings found are text of INTERFACE-SPEC, the ADRs and process.md |
| Rebuild, same commit and build date | byte-identical |
| Effect of the r2 scripts on content, same sources | only pc-quickexit, steam-engine-patch and ARCHITECTURE change, apart from `styles.xml`, the commit hash and the creation time |
| Reference build, a764b4a scripts against these, same input and fixed time | 25 of 26 parts identical; `styles.xml` is identical once `jc` and `spacing` are swapped in the 2 styles |
| cargo, npm | not run: this branch changes no product code |

The committed reference `.docx` was not rebuilt or overwritten, so it still has the old order in the 2 styles.

## 5. Not verified, limits
- Not opened in Word, WPS Office, Pages or LibreOffice. WPS Office is on this machine and was not launched; the user is to open three files.
- Page breaks, page numbers and the page numbers in the table of contents were not seen. Word fills them in when it updates fields, and may ask first.
- Quick Look ignores table indents, landscape pages and list bullets, so it cannot confirm the DEF-DOCEXP-01 fix; that rests on the XML.
- In part 2 of `c4-components-runner-play` the right half of the page is empty, because the figure is empty there.
- The last part of `seq-steam` still holds only the participant row and the legend (F4, not changed).
- `process.docx` repeats the home path in `process.md` (DOCS-HOMEPATH-1).
- Linux, Windows and other pandoc or rsvg-convert versions were not tried.
