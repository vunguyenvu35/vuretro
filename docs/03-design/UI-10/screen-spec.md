---
id: SCREEN-UI-10
status: built (merged to main in a4139ad on 2026-12-08, Tester PASS r2); the value was approved by the user (option B at 8 %, 2026-12-08, backlog UI-10); approval of this screen spec as a document not recorded; status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-08
author-role: designer
sources: Designer's comparison page and screenshot (scratchpad, 2026-12-08: hover-fill/compare.png, index.html); UI-06 section 8; ui/src/components/Sidebar.svelte; ui/src/app.css; the user's approval of option B at 8% (2026-12-08)
links: UI-10 (docs/04-wbs/backlog.md), docs/03-design/UI-06/screen-spec.md (C6, C4), docs/03-design/DES-17/screen-spec.md, docs/03-design/UI.md
---
Role: designer

Revision note (2026-12-08): C5 and C8 corrected to the existing product, not new design: the rail never had a left bar, an active system row uses its own `--c` colours, and `.seek:hover` is translateX(2px). Count contrast verified by script: 4.45 rest, 4.24 active, 3.73 on hover fill (no C10), 5.11 with C10 `--muted`; no '4.30'/'4.8' count claims remain (the 4.80 in the fill table is the 10% option's own value).

# Screen spec — UI-10 Sidebar hover fill (1.05:1 to 1.19:1)

Level 1, no new screen, no mockup (a colour value; the comparison page and its PNG are the evidence, kept in the Designer's scratchpad and summarised below). Real-page shots by the Tester with `node scripts/ui-shots.mjs`.

**Dependency: UI-06 is merged (main 53aa661), so UI-10 can be built now** (both edit `ui/src/components/Sidebar.svelte`; UI-06 kept the fill unchanged, UI-10 changes it). `RAIL_FILL_REF` in `scripts/ui-shots.lib.mjs` is UI-06's C4 reference colour (the old hover fill): the Engineer updates it to the new `--hover` fill. UI-06 C4 ('hover fill unchanged') is superseded by UI-10 C1/C2: the Engineer updates the UI-06 judge to the new fill and does not weaken it (it still asserts the exact fill, now the new one).

## 1. Purpose
The hover fill of the sidebar rows is `--surface-2` rgb(19,23,36) on the sidebar rgb(15,18,26): 1.05:1, nearly invisible, and in the rail (icons only, and from UI-06 on without the 2 px nudge) the only hover cue is the icon brightening. Key finding: **hover and the active row use the same fill (`--surface-2`)**, so a hovered plain row looks almost like the selected one. Decision (user, 2026-12-08): a hover fill of 8% `--text` mixed into `--surface`.

## 2. Evidence (dark theme only; the app has no light theme)
| Value | Fill vs sidebar | Fill vs active fill | Muted text on fill | `--text` on fill | Accent on fill |
|---|---|---|---|---|---|
| today, `--surface-2` rgb(19,23,36) | 1.05 | 1.00 | 5.81 | 14.85 | 10.03 |
| 6%, rgb(28,31,39) | 1.14 | 1.08 | 5.36 | 13.70 | 9.25 |
| **8%, rgb(32,35,43) (chosen)** | **1.19** | **1.14** | 5.11 | 13.06 | 8.82 |
| 10%, rgb(37,40,47) | 1.27 | 1.21 | 4.80 | 12.27 | 8.28 |
| 14%, rgb(45,48,56) | 1.42 | 1.35 | 4.29 | 10.97 | 7.41 |
By eye on a monitor: today invisible, 6% faint, 8% clear and calm, 10% and 14% heavy (14% reads as selected). At TV distance 8% is faint but readable next to the icon brightening; a TV or gamepad mode (not in scope) would justify 10%.
Faint count note (corrected 2026-12-08, WCAG formula by script; the first draft's 4.30 and 'it was 4.8 before' were wrong): the count (`small`, `--faint` #737b94, 13 px) is 4.45:1 on the plain sidebar rgb(15,18,26), 4.24 on the active fill rgb(19,23,36) and 3.73 on the 8% hover fill rgb(32,35,43); `--muted` on the hover fill is 5.11. So the count was already under 4.5 at rest, but hover made it worse (3.73), so on hover the count takes `--muted` (5.11, above 4.5), like the name goes to `--text` and the icon to full opacity. Rest and active looks are unchanged. Do not go above 8%.

## 3. Change (the only one)
New token in `ui/src/app.css`: `--hover: color-mix(in srgb, var(--text) 8%, var(--surface));`. Do NOT change `--surface-2` (used elsewhere). Selectors that use `--hover` instead of `--surface-2` for the background, in `Sidebar.svelte` only:
- `nav button:hover` (expanded rows and rail rows)
- `.fold:hover`
- `aside.rail .fold:hover`
Left alone: `nav button.active` (stays `--surface-2`), `nav .seek:hover`, `.find button:hover`, `.tile` and `.tile:hover`, `.addbtn`, `.menu > button:hover`, `.upill`, `.more`.

**Engineer: before editing, grep `ui/src` for every `:hover` rule that uses `--surface-2` and LIST them in the handoff; change none outside the three above.** Known on the main tip (not to be changed): `Library.svelte .closebtn:hover`, `Controls.svelte .iconbtn:hover`, `Settings.svelte .keys li:hover`, `GameTitle.svelte .iconbtn:hover`, `Sidebar.svelte nav .seek:hover`, and `ConfirmDialog.svelte .cancel:hover` (a mix). If the new grep finds more, list them; they are a separate question.

## 4. States
Rail and expanded, each row type: rest, hover, focus-visible, active, active + hover. Window 1280x800 and 1280x400.

## 5. Keyboard, focus, pointer
Focus ring unchanged (2 px `--accent`, offset 2 px). Tooltip, fold, nudge (expanded only) unchanged.

## 6. How it is checked (measurable; every rail and expanded row type, both window sizes)
- C1 Hover fill: the computed `background-color` of a hovered non-active row and of the hovered fold button (rail and expanded) = rgb(32,35,43), +/- 2 per channel.
- C2 Contrast of that fill against the sidebar background (rgb(15,18,26)) = 1.19, +/- 0.03 (WCAG relative luminance); in the rail the fill spans the whole row (51 px +/- 1).
- C3 Distinct from active: hover fill vs the active row's fill (`--surface-2`) contrast >= 1.10.
- C4 Hover text and icon colour = `--text` rgb(232,234,240); SVG icon opacity 1.
- C5 Active + hover: an active system row keeps its own `--c` colours (name/icon colour, fill) and hover changes nothing on it: computed colour, background and border equal with and without hover. Rail rows have no left bar (`border-left-width: 0`, as before UI-10), so only the accent text colour is judged there; no bar is asked for.
- C6 Focus: the focus-visible outline is 2 px solid `--accent` (offset 2 px) on a focused row, and does not depend on hover.
- C7 Expanded nudge unchanged: a hovered expanded row moves 2 px right (x = rest + 2, +/- 0.5), and (UI-06 C1 to C3) a hovered rail row does not move.
- C8 Untouched hovers: `nav .seek:hover` keeps `transform: translateX(2px)` (not a scale), and `.find button`, `.tile`, `.addbtn`, `.menu > button` keep their computed hover values (equal before and after); `.seek` x = rest + 2, +/- 0.5.
- C10 Count on hover: the computed `color` of the `small` count inside a hovered row (plain row, and active row) = `--muted` rgb(139,147,167), +/- 2 per channel; contrast of it against the hover fill >= 4.5 (expected 5.11, +/- 0.05). Active SYSTEM row (decision, option a without a code change): its count is already `--muted` at rest by `nav button[style*="--c"].active small` (higher specificity than `nav button:hover small`), so hover changes nothing there and C5 holds; the count sits at the right end of the row's gradient (fill ~ sidebar background), contrast of `--muted` there ~6.0 (worst case at the left edge, 18% of the lightest `--c` #ffd24d, is 4.00 but no count is there). Judge: active system row count `color` with and without hover are equal (= `--muted`, +/- 2); the Engineer changes no selector. At rest the count stays `--faint` rgb(115,123,148) (unchanged, 4.45 on the sidebar). Rail: counts are hidden (`display:none`), not judged.
- C9 Hover, active and focus are three distinct states on one row: report the colours; the three must differ (fill, text colour or bar, ring).
UI-06 C4 (hover fill unchanged) is superseded by C1/C2 once UI-10 is merged; the UI-10 Engineer updates `RAIL_FILL_REF` in `scripts/ui-shots.lib.mjs` and the UI-06 judge to the new fill, without weakening the check.

## 7. Known differences (mockup vs real page)
No mockup. To be filled after the Tester's before/after shots (rail and expanded, one row hovered).
