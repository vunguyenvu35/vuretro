---
id: HANDOFF-DOC-EXPORT-1-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: scripts/docs-export/, scripts/docs-reference/, the brief of DOC-EXPORT-1
links: docs/presentation/baseline/README.md, docs/04-wbs/backlog.md
---
Role: engineer

# Handoff: DOC-EXPORT-1 r1 (baseline documents to Word)

Branch `worktree-agent-a6995cf00a613d06f`, built from source commit a764b4a on macOS. The head hash is in the hand-back to the PM. These are self-check results, not a PASS confirmation.

## 1. Done
- `scripts/docs-export/build.sh` exports 31 `.docx` files (15 single documents, 15 specs, all ADRs in one file) and an index to `docs/presentation/baseline/`, 11.8 MB in total.
- Each file has a cover (title, source, commits, build date, status), a front matter table, a table of contents and the house style of the reference document.
- SVGs are rendered at 2x. Wide diagrams go on landscape pages; tall sequence diagrams are cut into parts that repeat the participant row.
- Links to exported documents point to their `.docx`; links to other repo files become text with the path.
- `scripts/docs-reference/` (`make_ref.py`, `post.py`, `prep.py`, `refdoc.lua`) gained options and shared functions. Its defaults still give the Vietnamese reference document.

## 2. How to run
```sh
scripts/docs-export/build.sh                          # build date = today
BUILD_DATE=2026-12-23 scripts/docs-export/build.sh    # fixed build date
```
Needs pandoc 3.x, rsvg-convert, python3 and git. After merging, run it from `main` and commit `docs/presentation/baseline/`: the committed files show the documents and diagrams of a764b4a, and `main` has changed several since.

## 3. Self-check results
| Check | Result |
|---|---|
| Expected documents | 31 of 31, none extra |
| `unzip -t`, XML well-formed, internal links have a target | all 31 |
| Images | 44 references = 44 figures, 56 pictures (tall diagrams in parts); equal per document |
| Every picture fits the text area of its own page | 56 of 56 |
| Missing image | exit 1, last log line names the document, line and image; existing outputs untouched (tried with 2 images) |
| Temp paths in any part | none; the `/Users/` and `/tmp/` strings found are text of INTERFACE-SPEC, the ADRs and process.md |
| Rebuild, same commit and build date | byte-identical |
| Trial export of `main` at 00dce47 with these scripts (scratch clone) | exit 0, 31 documents, 12.7 MB, 58 pictures, same checks clean |
| Reference build, a764b4a scripts against these, same input and fixed `SOURCE_DATE_EPOCH` | all 26 parts identical; without the fixed time only the creation time in `docProps/core.xml` differs |

Fixed in this round: pandoc capped every picture at the portrait text width (6.68 in), so landscape diagrams were printed too small although the log said 10.12 in. `post.py --picture-sizes` restores the intended sizes and stops the build on a mismatch.

## 4. Spec gaps
- The committed `vuretro-reference-2026-12-23.docx` is not exactly what its own committed scripts produce: the column widths of one table (chapter 2, spec status) differ, with the same text. The unmodified scripts show the same difference, so it is older than this work. The cause was not traced. The file was not overwritten.

## 5. Not verified, limits
- Not opened in Word, Pages or LibreOffice (none on this machine). Page breaks, page numbers and the page numbers in the table of contents were not seen; Word fills them in when it updates fields, and may ask first.
- Seen through Quick Look: the first page of the SAD, SRS, INTERFACE-SPEC and the steam spec, and the upper part of their bodies through its HTML preview. Three SAD diagrams were viewed as embedded PNG files. The other 27 documents were checked by script only.
- Quick Look ignores landscape pages, so it clips wide diagrams on the right, and it hides list bullets. Both are present in the file.
- The smallest text in the densest diagrams prints at 5.2 to 6 pt.
- `process.docx` repeats an absolute home path that is in `process.md`.
- No cargo or npm was run: no product code changed.
