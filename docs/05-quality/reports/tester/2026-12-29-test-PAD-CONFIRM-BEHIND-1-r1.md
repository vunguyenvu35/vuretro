---
id: TEST-PAD-CONFIRM-BEHIND-1-R1
status: final
date: 2026-12-29
author-role: tester
sources: the Tester's hand-back of 2026-12-29, filed word for word by the PM
links: docs/04-wbs/backlog.md (PAD-CONFIRM-BEHIND-1)
---
Role: tester
Model: claude-sonnet-5-6

# Test report: PAD-CONFIRM-BEHIND-1, round 1

**Verdict: PASS.** 0 blocker, 0 major, 1 minor. No FAIL so far.
**Tree:** head c3139d42 (code 001b79d3), page key 7197c1167b841c44 taken with `get` (reused). Merge with main 52468869 is clean (tree a027526b); main changed only docs since 101d380c, so the key stands.

## Criteria
1. PASS. `backup-pad`: D-pad and stick stay in the question and A clicks only in it. On a danger question (Remove from library), every D-pad direction from both buttons stayed inside and first focus was Cancel.
2. PASS. `backup-pad` and `backup-long` ok: Left/Right reach both buttons and the long message scrolls by key and pad.
3. PASS. `backup-pad` and `home:pad` ok; after B closed About, Support, Steam, Core options, Rename, the wizard and the danger question, the pad moved on the page.
4. PASS with DEF below. On the real page, About, Support, Steam (intro, sign-in), Rename, Core options and the wizard (first two steps) showed no lasting way out. Two dialogs: the unit test covers a question over a dialog; About over the wizard kept the pad in the wizard.

## Defect (minor; for the PM to number and log)
**Steam dialog over Home: the pad leaves it.** Steps: Library, Add games, Set up Steam, then the menu "Home" (view-home, Cmd+Shift+H), then use the pad. Seen: focus is on a Home tile, every direction moves behind the dialog and none returns to it, and A does nothing. B closes the dialog, so nobody is stuck. Expected: the pad stays in the dialog.
Cause (read): `overlay` in `ui/src/components/Home.svelte:232` lacks `steam.open`, and Home takes directions before the dialog limit applies. The gap predates this change, and A no longer presses what is behind. The ticket's "All are covered" is not true for this case.

## Observations, not defects of this change
- Wizard and Core options open with focus on the body; the first direction enters the dialog.
- About: the "Check for updates" button is replaced while a check runs, and focus can drop to the body; the next direction returns.
- About opened by menu over the wizard sits under it, and one B closed both.
- Corner messages not closable by pad while a dialog is open: acceptable. It is what a modal dialog means, error toasts expire after 8 s (`ui.svelte.js:66`), and the pad reaches what remains after closing.
- Dialog with no focusable control (read only): directions and A do nothing, B still sends Escape.

## Checks
- run: `git status` clean; `git merge-tree`, no conflict; no `.rs` or Cargo file changed.
- run: `build-once.sh get`, reused.
- run: `node --test` gamepadNav, gamepadNav.hooks, ui-shots.backup, shellNav: 46 pass, 0 fail.
- run at 1000x640: `backup-pad` (first; no SecurityAgent before or after), `backup-long`, `backup-question`, `backup-fits`: ok, once each.
- run: `home:pad` alone: ok 3 of 3.
- run: own probe on the real page, in an extract of the head, with the built page edited there to expose the mock's menu events.
- skipped: cargo (no Rust changed); `npm run build` (stored page used); full `npm test` and the Engineer's other page test files (not asked "test all"; only App and ConfirmDialog import the changed module).

## Deliberate breaks (extract; base 28 pass)
- Dialog filter removed: 7 fail.
- A guard removed: 6 fail.
- Question priority removed: 1 fail.

## Not verified
- A real pad, the real app (WebKit), another OS. Pictures were written but not looked at (no visual change in the diff).
- The wizard past its second step, in settings mode or while running; a question opened by a dialog (wizard stop); Rename over About. Selects and text areas are not pad targets (read, unchanged).
- `home:pad` at the second size.
- One probe run stalled ("browser did not answer in 30 s", wizard step two) and did not end by itself. The same steps passed on a rerun; cause unknown, not compared with the old page.

## State left
- Worktree clean at c3139d42; nothing changed or committed; the real app data was not touched and the app was not started.
- I ended my own stalled Chrome (pid 59539) and its node (59538). No ui-shots or headless Chrome process is left.
- Scratch files are under /private/tmp/claude-501/s/837890841234/scratchpad.
- The run went past the 20-minute limit.
