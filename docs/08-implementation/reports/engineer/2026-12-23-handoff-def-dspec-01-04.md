---
id: HANDOFF-DEF-DSPEC-01-04-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/03-design/SET-13/screen-spec.md (7c), docs/03-design/STO-18/screen-spec.md (7c), docs/04-wbs/backlog.md (DEF-DSPEC-01 to 04)
links: ui/src/components/uiDefects.style.test.js
---
Role: engineer

# Handoff — DEF-DSPEC-01, 02, 04 r1 (03 not done, by stakeholder decision)
- Branch: `defect/DEF-DSPEC-01-04`. Code head: `1ce6ce0` (tests first: `39fa497`); this report is the commit after it. Environment: macOS, Node 23, headless Chrome, mock backend, device scale 1.
- Clean handoff (PRO-34): everything committed; scoped tests on a clean `git archive` extract of `1ce6ce0`: 36 of 36 pass, `npm run build` ok. The hand-back message gives the same check for the final head.

## 1. Done
Each defect was reproduced on the built UI before the change, and measured again after it.

| Defect | Before | After |
|---|---|---|
| 01 bar of the chosen tab (T-SET-1..7) | 1 amber row on all six tabs, at 1280 and 720 px; the strip could scroll 1 px vertically | 2 touching rows, the lower one on the line's row, on all six tabs at both widths; ends 9.5 to 10.5 px inside the tab; strip 40 px high; gap to the scope bar 26 px; vertical scroll range 0; line on the same y, full width. At 720: scrollWidth 514 > clientWidth 432, scrollbar height 0 (run without `--hide-scrollbars`), Help reached with End + Enter |
| 02 reduced motion (T-SET-8..12, T-STO-1, 2) | every listed part still moved; preview 300 ms | reduce: transition or animation `none` on all of them; the "All games" controls and the box are at their end state two animation frames after the click. Normal: preview 250 ms, the rest unchanged. End positions, widths and colours equal in both modes |
| 04 long names (T-STO-9..14) | 80 characters at 720 px: with spaces 3 lines, row 92 px instead of 62; without spaces the text ran 365 px past its block, under the size and the button. Without spaces the box title ran out of the box and pushed it 150 px off centre at 720 | one line with an ellipsis; name ends at the bar, 18 px left of the size; size, button and row height as in a short row; `title` is the full label on every row; the box title wraps inside 346 px, the box is centred and inside the window |
| 03 red button label | | **Not done: the stakeholder decided on 2026-12-23 "Giữ chữ trắng" (CD-042 on `main`).** No code or test for it here. The `.danger .go`, `.go` and `.go:hover` rules equal `main` (diff empty), and the computed colour, gradient and glow at rest are the same before and after |

## 2. How to run and check
```
npm ci
node --test ui/src/components/uiDefects.style.test.js ui/src/lib/settingsTabs.test.js ui/src/lib/removal.test.js ui/src/lib/steam.test.js ui/src/lib/appImports.test.js
npm run build
node scripts/ui-shots.mjs --out /tmp/shots settings:display settings:data:leftover settings:data:confirm-clean library:confirm-remove
node scripts/ui-shots.mjs --size 720x800 --out /tmp/shots-720 settings:display settings:data:leftover
git diff main -- ui/src/components/ConfirmDialog.svelte
```

## 3. Self-check results — not a PASS confirmation
- The 5 new tests failed before the code and pass after it. They read the style rules, not pixels; the pixels were measured with a throwaway script that is not in the repository.
- The five test files above: 36 of 36 pass. `npm run build`: ok. The five ui-shots scenarios used, at both widths: ok.
- `node scripts/docs-linkcheck.mjs`: exits 1 with 142 problems that were there before this report; this report adds none.
- Skipped: cargo (no Rust change), the full `npm test` and the other ui-shots scenarios (not this scope).

## 4. Spec gaps (nothing in the spec was edited)
1. T-STO-9 cannot be seen at 1280 x 800 with these 80-character names: the name column is 649 px (732 without a button) and they fit, so T-STO-12 (no ellipsis) applies. Checked there with 120 characters instead: ellipsis, places kept.
2. STO-18 7c T-STO-3 to T-STO-8, section 4 and C-STO-22 still describe the dark label; the Designer corrects them.
3. The `.tile.pink` colour fade (200 ms, the sound icon in Settings) is in neither list of SET-13 7c; by code reading it still plays with reduced motion. Left as is.

## 5. Not verified, for the PM
- Not tried in the real app (WKWebView), with real folders, a gamepad, a screen reader or another device scale. The native tooltip was not seen (headless Chrome does not draw it): only the `title` text was checked. The Library details panel, which shares the switch of `ScopedSettingsEditor.svelte`, was not opened.
- "Engine copies (made again when a game needs them)" is now cut at 720 px, where it wrapped onto 2 lines before; this follows from "every item row" in 7c.
- `docs/03-design/SET-13/real/display.png` needs another shot after the merge: the one from DOCREF-RESHOOT-1 shows the 1 px bar. The other `real/` pictures of the Settings tabs are older and predate the fix too.
