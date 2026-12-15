---
id: DEF-DOC167-09
status: draft
date: 2026-12-15
author-role: tester
sources: docs/02-architecture/INTERFACE-SPEC.md, ui/src/App.svelte, ui/src/lib/store.svelte.js
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12-r2.md
---
Role: tester

# DEF-DOC167-09 — INTERFACE-SPEC says nothing in the page uses the PC icons; UI-PCART step 6 is on main
- Severity: major   Priority (PM): to set
- Commit: main 61526d7 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep   Frequency: always
- Found in: r2 (main moved from 983efb8, the head of r1, to 61526d7 when UI-PCART step 6 was merged at 08:50; the documents were written against 983efb8)
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
1. Read INTERFACE-SPEC line 184 (`generate_pc_icons`: "no caller in the page yet"), line 228 (`icons-updated`, page listener **no** (UI-PCART step 6 pending)), line 462 (O-2: no caller or listener in `ui/src`).
2. `grep -rn 'pcIcons\|generatePcIcons\|onIconsUpdated' ui/src`: `App.svelte:47` listens to `icons-updated` and calls `loadIcons`; `store.svelte.js:178` calls `api.pcIcons`, `:253` calls `api.generatePcIcons`. `git log`: e34f434 "Merge ui-pcart-ui" is on main (HEAD 61526d7).
## 2. Expected result
The document says what main does (its own claim: "derived from the code of main"). `get_pc_icons` and `generate_pc_icons` are called by the page; `icons-updated` has a listener; only `icons-done` has a wrapper (`onIconsDone`) that nothing subscribes to outside a test. O-2 is closed or reduced to `icons-done`.
## 3. Actual result
Lines 184, 228 and O-2 (462) are false at HEAD. Also line 21 (alt text of figure 1, equal to its desc) says the page "listens to 18 events": `api.js` has 18 wrappers but the page subscribes to 17 (no subscriber of `icons-done`, none before this merge for `icons-updated`); reword to what the page does. The statements were true at 983efb8, the head the author and r1 used, so this is a timing defect: refresh the document against HEAD before commit.
## 4. Failing test / test to add
Re-run the greps of step 2 after the fix; no code test (document defect).
