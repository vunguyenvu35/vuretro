---
id: PAD-CONFIRM-BEHIND-1
status: draft
date: 2026-12-29
author-role: engineer
sources: the user, 2026-12-29, "Sửa luôn", relayed by the coordinator; handoff of BACKUP-SAVES-SKIPPED-1, section 4, point 2
links: docs/08-implementation/reports/engineer/2026-12-29-handoff-BACKUP-SAVES-SKIPPED-1.md
---
Role: engineer

# PAD-CONFIRM-BEHIND-1: while a question is open, the pad stays inside it   (level 1)
## 1. Request
With a question open, the pad could move to a button of the page behind it, and A pressed that button.
## 2. Acceptance criteria
1. With a ConfirmDialog open, on any page, no pad direction (D-pad or stick) moves the focus outside it, and A presses only a control of the dialog; the first focus stays where it is.
2. Left/Right and Up/Down still reach both buttons; a long message still scrolls (VBK-21b).
3. After it closes, the pad works on the page as before.
4. Other dialogs over a page: the same line covers them, with a test each, or they are only reported.
## 3. Escalation check
Security, data, API, stored format, defaults, user decision needed: no.
## 4. Done (Engineer; not a PASS confirmation)
- Branch `defect/PAD-CONFIRM-BEHIND-1`, from `101d380c` (merge after BACKUP-SAVES-SKIPPED-1). Tested head `001b79d3`; after it only this ticket. Page key `7197c1167b841c44`.
- Change: `ui/src/lib/gamepadNav.js` (`frontDialog`, `focusables`, `click`); CHANGELOG.
- Criterion 4: the same fault was in all dialogs with `aria-modal`: About and Support (`Modal`), Steam, core options, the Windows game window, rename on Home. All are covered. A question over another dialog has the pad.
- Tests, red first: seven in `gamepadNav.hooks.test.js`, one per dialog and one for two dialogs. Scenario `settings:data:backup-pad`: on the old page the focus went to "Gameplay", "Programs 0" and "Display".
- Results: 13 test files of the touched and neighbouring parts pass; `backup-pad` and `backup-long` ok five times in a row, `backup-question` and `backup-fits` ok, `home:pad` ok alone at both sizes. No cargo (no Rust changed); the whole `npm test` skipped.
```sh
tools/build-once.sh get
node --test ui/src/lib/gamepadNav.test.js ui/src/lib/gamepadNav.hooks.test.js scripts/ui-shots.backup.test.mjs
node scripts/ui-shots.mjs --out <folder> --size 1000x640 settings:data:backup-pad settings:data:backup-long
node scripts/ui-shots.mjs --out <folder> --size 1000x640 home:pad
```
- **Criterion 2, Up and Down:** the two buttons stand side by side, so Up and Down stay where they are; Left and Right reach both. Before, Up and Down only led out of the question.
- **Picture tool:** `home:pad` straight after another scenario fails now and then, on the page before this change too (2 of 4 after `backup-made`): it holds a button 60 ms, and a slow page misses that. Run it alone. The scenarios of this file now hold 180 ms.
- Not covered, only reported: the right-click menu and the Sort box are no modal dialogs; the pad can still leave them. Messages in the corner cannot be closed with the pad while a dialog is open; before, they could.
- Not verified: a real pad; the real app (WebKit); the other dialogs in a real page (unit tests only).
## 5. Confirmation (Tester)
