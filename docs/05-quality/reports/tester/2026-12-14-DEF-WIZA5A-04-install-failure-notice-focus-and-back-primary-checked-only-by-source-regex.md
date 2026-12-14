---
id: DEF-WIZA5A-04
status: draft
date: 2026-12-14
author-role: tester
sources: .claude/worktrees/eng-wizarchive-5a (branch wiz-archive-step5a, commit 7b87a66)
links: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step5a.md
---
Role: tester

# DEF-WIZA5A-04: round-2 behaviours (R6 notice on install failure, R9 focus on stop, Back primary, ring on the archive buttons) are guarded only by regexes on the Svelte source
- Severity: minor (test gap, no wrong behaviour seen)   Priority (PM): to set
- Commit: 7b87a66   Environment: macOS, node test runner, scratch copy of ui/src   Frequency: always
- Found in: r2, own check (mutants on PcWizard.svelte)   Owner: Engineer   Status: new
## 1. Steps to reproduce
Copy ui/src to a scratch folder (with node_modules linked), apply one edit to PcWizard.svelte, run `node --test pcarchive.test.js pcwizard.render.test.js`.
## 2. Expected result
Removing R9 (`else if (phase === 'stopping') cardEl?.focus();`), turning the install-failure block off (`{#if w.archiveError}` to `{#if false}`), dropping `class:primary={!!w.archiveError}` on Back, or removing `class:ring={archives}` from all buttons should fail a test.
## 3. Actual result
All four mutants pass (same counts as the unmutated copy). The only round-2 render test asserts that the text `archiveError`, `tabindex="-1"` and the CSS selector exist, which stay true under these edits. The scoped-ring mutant (`button:focus-visible` back) is caught.
## 4. Failing test / test to add
Either a state-level test (extract the decision of "where does the focus go per phase" and "which footer button is primary after an archive install failure" into pcarchive.js and test it), or a render test with `w.archiveError` set that asserts the notice and the primary Back.
## 5. Notes on cause
The component has no pure function for these rules; only SSR text tests exist. Behaviour was read in the diff and looks right.
