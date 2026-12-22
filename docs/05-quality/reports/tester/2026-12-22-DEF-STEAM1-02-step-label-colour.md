---
id: DEF-STEAM1-02
status: draft
date: 2026-12-22
author-role: tester
sources: docs/03-design/STEAM-1/screen-spec.md (section 5 "Steps list", VST-20, VST-25); ui/src/components/SteamDialog.svelte at a42c53a (style block)
links: STEAM-1 slice 1; TEST-STEAM-1-S1-r1 (docs/05-quality/reports/tester/2026-12-22-test-steam1-slice1.md)
---
Role: tester

# DEF-STEAM1-02 — The current and the failed step of the Steam dialog are drawn in `--muted`, not `--text`
- Severity: minor (visual; a measurable criterion fails)   Priority (PM): P3 (proposed)
- Commit: a42c53a   Environment: built `ui/dist` of the extract, mock backend, headless Chrome 1280x800   Frequency: always
- Found in: r1, VST-20 and VST-25 (probe `probe-s1c.mjs`)   Owner: Engineer   Status: new

## 1. Steps to reproduce (complete, with configuration and data)
1. `npm run build`; serve `ui/dist`; open `#library,steam=working`; Add games "…" → "Setting up Steam…".
2. Read `getComputedStyle(label).color` of the row `li.now` (its second child, the label `<span>`).
3. Open `#library,steam=failed-noWindow`, "Set up Steam…" → press "Set up Steam"; read the same for `li.fail`.

## 2. Expected result (per which requirement)
Screen spec section 5: "Current: ... label `--text` 600"; "Failed: ✕ 16 px `--bad`, label `--text` 600". VST-20 and VST-25 (exact). `--text` = rgb(232, 234, 240).

## 3. Actual result (logs, screenshots, no private data)
`li.now` label: colour rgb(139, 147, 167) (`--muted`), weight 600. `li.fail` label: colour rgb(139, 147, 167), weight 600; ✕ glyph rgb(255, 122, 122) = `--bad` (right). Visible in the Engineer's `docs/03-design/STEAM-1/real/steam-working.png` and `steam-failed.png` and in my shots: the current and failed labels are grey, the mockups `setup-working.png` / `setup-failed.png` show them white. Done and to-do rows are right.

## 4. Failing test / test to add
A ui-shots measure in `steamDialogProblems` (or a render test) of the label colour of `li.now` and `li.fail` against `--text`.

## 5. Notes on cause (optional)
Specificity: `.steps li { color: var(--muted) }` (class + element) beats `.now { color: var(--text) }` and `.fail { color: var(--text) }` (one class each); the weight survives because `.steps li` sets no weight.
