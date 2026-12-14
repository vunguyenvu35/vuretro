---
id: DEF-WIZA5A-03
status: draft
date: 2026-12-14
author-role: tester
sources: .claude/worktrees/eng-wizarchive-5a (branch wiz-archive-step5a, commit 1c4160f)
links: docs/05-quality/reports/tester/2026-12-14-test-wiz-archive-step5a.md
---
Role: tester

# DEF-WIZA5A-03: a new global `button:focus-visible` outline in PcWizard.svelte also changes the old wizard (switch off)
- Severity: minor   Priority (PM): to set
- Commit: 1c4160f   Environment: macOS, node test runner, scratch scripts (headless, no browser)   Frequency: always
- Found in: r1, own check 2 (switch off = as before)   Owner: Engineer (fix), Designer (ruling)   Status: fixed (re-tested r2, headless)
## 1. Steps to reproduce
Read `git diff main -- ui/src/components/PcWizard.svelte`: the added style `button:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }` is scoped to the whole component, not to the archive blocks. Not seen on screen (no browser run).
## 2. Expected result
With `archive_formats` empty the wizard "behaves exactly as before" (task check 2). Screen spec section 5 asks for the 2px accent ring on the new radio rows and dialog buttons only; "the wizard's controls use the browser/.btn focus".
## 3. Actual result
Every button of every step (also in settings mode and with the switch off) gets the 2px accent ring with 2px offset on keyboard focus, replacing the browser/.btn focus look. Behaviour and texts are unchanged; only the keyboard focus look of the old wizard changes.
## 4. Failing test / test to add
Not testable without a browser; the VW25 style check in ui-shots, or scope the rule to the new elements (and Designer says whether a wizard-wide ring is wanted).
## 5. Notes on cause
Probably a shortcut: the Engineer needed the ring on the footer Cancel and file button that receive focus by script.

## Round 2 (head 7b87a66): FIXED (read in code; not seen on screen)
The rule is now `.btn.ring:focus-visible`, and `class:ring={archives}` is set only on the file button, footer Cancel and Next, so with the switch off the old look stays. The global `button:focus-visible` is gone (a test asserts it). Mutant "rule back to `button:focus-visible`" is killed. The mutant that removes `class:ring` from the buttons is NOT caught (see DEF-WIZA5A-04). Look not verified (no browser).
