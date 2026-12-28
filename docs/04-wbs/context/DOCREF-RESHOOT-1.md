---
id: CONTEXT-DOCREF-RESHOOT-1
status: draft
date: 2026-12-28
author-role: pm
sources: scripts/docs-reference/build.sh; scripts/docs-export/build.sh and export.py; docs/08-implementation/reports/engineer/2026-12-23-handoff-docs-export.md; docs/05-quality/reports/tester/2026-12-23-test-report-doc-export-1-r2.md
links: docs/04-wbs/backlog.md (DOCREF-RESHOOT-1 criterion 4, DOC-EXPORT-1)
---
Context note of DOCREF-RESHOOT-1 (criterion 4) and DOC-EXPORT-1 (process.md, PRO-37): one rebuild of the Word files. Facts with their place, no conclusions about PASS. Branch DOC-REBUILD (prefix "docs/"), worktree `.claude/worktrees/eng-docrebuild`, cut from main 1acfbd9.

## Read, and what it says
- `scripts/docs-reference/build.sh`: builds `docs/presentation/vuretro-reference-2026-12-23.docx` (Vietnamese, 10 Markdown inputs, list in `prep.py:16-25`). Needs pandoc, python3, zip. The cover names commit 68672eb, from which the chapters were compiled: leave `REF_COMMIT` alone.
- Its chapters are fixed texts of 2026-12-23. Since the committed file (fea5816) only one line of chapter 5 changed; the pictures it embeds may be newer. The rebuild does not bring its facts up to date.
- `scripts/docs-export/build.sh`: builds one English .docx per baseline document and `docs/presentation/baseline/README.md`. Needs pandoc 3.x, rsvg-convert, python3, git. It replaces the outputs only when every document was built, and removes stale exports.
- The specs are taken by `*.md` (`export.py:89`): 16 today, 15 at the last build (`macro-keys.md` is new). So **32 files are expected**, 31 before.
- The index names the HEAD commit of the build. Commit first, then build, then commit the outputs; no source document may change on this branch.
## Findings and decisions
- pandoc 3.15 and rsvg-convert are installed (PM, 2026-12-28). Install nothing.
- "Opens in Word" is accepted on WPS Office evidence (the user, 2026-12-23). Do not start Word, WPS or another app.
- No new screenshots: `app-controls.png` was retaken with DEF-019 (5892815), and later changes of `Controls.svelte` and `ScopeBar.svelte` are logic and comments (PM, diff read).
- Docs only: no Tester, no cargo, no npm.
## Commands and results
Run in the worktree; all of it was run on 2026-12-28 (results under "Learned in the rebuild").
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-docrebuild
git status --porcelain                              # must be empty
scripts/docs-reference/build.sh                     # part 1
python3 -B scripts/docs-export/test_export.py       # part 2: 11 tests at the last handoff
BUILD_DATE=2026-12-28 scripts/docs-export/build.sh  # part 2
git status --short                                  # only docs/presentation/ may be listed
find docs/presentation -name '*.docx' -exec unzip -tq {} \;
node scripts/docs-linkcheck.mjs                     # 142 problems on main, exit 1 is normal
```
## What to look at
- Reference file: the build check in `post.py` reports nothing; the styles `Caption` and `CaptionedFigure` have `spacing` before `jc` in `word/styles.xml` (F7 of the Tester's report); the pictures inside are today's (`display.png`, `rail-tip-hover.png`, `home-open.png`: compare SHA-256 with the sources).
- Export: 32 files and 32 rows in the index; a `macro-keys.docx` is among the specs; ARCHITECTURE, DATA-DICTIONARY, INTERFACE-SPEC, SECURITY-PRIVACY and the ADR file hold the text of DOCREF-IFDD-2 (search for `cdc92fc`).
- Look at the first page and one table page of the reference file, `macro-keys`, `ARCHITECTURE` and `DATA-DICTIONARY` as pictures, by a way that opens no app, and say which way.
## Known limits, not to be fixed here
- About 15 warnings "smallest text prints at 5.2 to 5.8 pt" (DOC-EXPORT-2 N4), and the last `seq-steam` page with only the participant row and legend (F4). A new warning, or a figure under 5 pt, is reported.
- `seq-steam`, `c4-components-library` and `deployment` do not show Steam's engine copy (DOCREF-FIG-STEAM-1).
- `process.docx` repeats a home folder path (DOCS-HOMEPATH-1).
- Page breaks and page numbers of the contents are filled in by Word and cannot be seen here.
- The user's Steam round is open; a fix after it may need one more export.
## Do not read again
- The r1 report of DOC-EXPORT-1, the scripts beyond the lines named here, the exported Markdown: the build reads them.
## Learned in the rebuild (engineer, 2026-12-28)
- Both parts are built and committed: reference file 0c5feec, export 18de5b5 (its index names 0c5feec). The builds take 2 s and 32 s; the whole run fits in 20 min.
- Reference file against the last build: 3 pictures, one caption date (2026-12-15 to 2026-12-23) and the style order; no other text.
- Export: 32 files, 32 index rows, 15 known warnings, lowest 5.2 pt. New: `macro-keys`. Text changed in `steam-engine-patch`, the five DOCREF-IFDD-2 documents, `SCREEN-INVENTORY`, `UI` and `process`; elsewhere only the cover's build lines. New pictures only in `UI` (4) and `DEVELOPMENT` (1); all diagrams are byte-identical.
- `/opt/homebrew/bin/soffice` exists since 2026-12-24, but it is a wrapper that starts LibreOffice.app, so it was not used ("start no app"). With permission, `soffice --headless --convert-to pdf` could show real page breaks.
- Pages were seen with `qlmanage -t` (Quick Look, first page only, no window). For a later page, make a scratch copy whose body starts at that block. Quick Look clips landscape figures and draws page breaks as a small box; both come from the viewer. The figure sizes were checked in the XML instead: 66 figures, none larger than its text area.
## Left to do
- Then the PM: review, merge, close both rows, delete this note, remove the worktree (10 min).
