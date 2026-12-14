---
id: DEF-WIZA5A-01
status: draft
date: 2026-12-14
author-role: tester
sources: .claude/worktrees/eng-wizarchive-5a (branch wiz-archive-step5a, commit 1c4160f)
links: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step5a.md
---
Role: tester

# DEF-WIZA5A-01: five rendered strings use typographic apostrophes or quotes; the spec table has straight ones (and the handoff says otherwise)
- Severity: minor   Priority (PM): to set
- Commit: 1c4160f   Environment: macOS, node test runner, scratch scripts (headless, no browser)   Frequency: always
- Found in: r1, own check 1 (strings T01..T90)   Owner: Engineer (fix), Designer (ruling)   Status: fixed (re-tested r2, headless)
## 1. Steps to reproduce
`node /private/tmp/claude-501/s/470997086627/scratchpad/strings.mjs <worktree>` (compares the rendered strings with the rows of docs/03-design/WIZ-ARCHIVE/screen-spec.md section 6, character by character). Or: `grep -n "| T56 \|| T58 \|| T60 \|| T62 \|| T87 " docs/03-design/WIZ-ARCHIVE/screen-spec.md` and compare with `issueText` and `workingView` in ui/src/lib/pcarchive.js and the T62 line in ui/src/components/PcWizard.svelte.
## 2. Expected result
VW30 and VW47: title and body "equal the strings table". The table has a straight apostrophe in T56, T60, T62, T87 (`game's`) and straight double quotes in T58 (`"{name}"`); T03 is straight in the code and matches.
## 3. Actual result
| ID | spec | code |
|---|---|---|
| T56 | the game's folder | the game’s folder (U+2019) |
| T60 | The game's folder cannot be moved... | The game’s folder ... (U+2019) |
| T62 | the game's settings | the game’s settings (U+2019), PcWizard.svelte |
| T87 | the game's installer | the game’s installer (U+2019) |
| T58 | A game named "{name}" is there already | A game named “{name}” (U+201C/U+201D) |
The other 42 of 47 comparisons match exactly. The handoff says "T03 straight, the rest typographic, as the spec table has them": the spec table has no typographic character at all in T01..T90. The app has curly precedent (`Wine’s own` in the same component), so the Designer may prefer to change the spec to the curly form; either way spec and code must agree, and T03 (straight) is inconsistent with the rest if the curly form is chosen.
## 4. Failing test / test to add
pcarchive.test.js compares titles and bodies with F.ISSUES, which carries the same curly characters, so it cannot see this. Add a test that reads the T-table from screen-spec.md (or literal expected strings from it) and compares T56, T58, T60, T62, T87.
## 5. Notes on cause
The Engineer typed the characters from a rendering of the table, or chose them by taste, and the fixture copied the code. Not a decision for the Tester: Designer rules which form is the spec.

## Round 2 (head 7b87a66): FIXED
The Designer's ruling R1 made the table curly (T03 included). Script `/private/tmp/claude-501/s/470997086627/scratchpad/strings2.mjs` compares 50 rendered strings with the new table: 50 match, 0 differ (T03, T56, T58, T60, T62, T87 included). New tests hold the literals; the mutant "T56 straight apostrophe" makes 3 extra tests fail.
