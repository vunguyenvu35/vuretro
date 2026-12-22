---
id: REPORT-DESIGNER-2026-12-22-REVIEW-STEAM-1-SLICE1
status: final
date: 2026-12-22
author-role: designer
sources: >
  worktree .claude/worktrees/eng-steam1, branch feature/STEAM-1-slice1-setup, head a42c53a (code 896b038), read only:
  docs/03-design/STEAM-1/real/*.png (10 shots, 1280x800) and real/720x800/ (3 shots), made by the Engineer with node scripts/ui-shots.mjs;
  ui/src/components/SteamDialog.svelte, Sidebar.svelte, Storage.svelte, App.svelte, Icon.svelte; ui/src/lib/steam.js, steam.svelte.js, store.svelte.js (escapeBack), gamepadNav.js, Library.svelte (onkey), Modal.svelte, ConfirmDialog.svelte, Toasts.svelte;
  docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice1.md;
  main checkout: docs/03-design/STEAM-1/screen-spec.md (approved 2026-12-21, revision 2026-12-22 VST-3/3b), docs/03-design/STEAM-1/mockup/*.png.
  Re-run by the Designer (measurements only, output to the scratchpad, nothing written in the worktree): node scripts/ui-shots.mjs --item STEAM-1 library:menu:steam-setup steam:intro steam:failed settings:data:steam (all "ok").
links: STEAM-1 (docs/04-wbs/backlog.md); CD-029; screen spec sections cited per finding
---
Role: designer

# Review — STEAM-1 slice 1 (Setup + Open Steam), as built vs screen spec and mockups

Verdict for the PM: **no design must-fix blocks the merge of slice 1.** Two points need a decision or a backlog entry (F-1 for the PM/stakeholder, F-2/F-3 for the backlog). I do not declare PASS; the measurable checks (section 9.1) are the Tester's.

## 1. How it was reviewed
- Each real shot set side by side with its mockup: menu-setup, menu-open-steam, setup-intro, setup-working, setup-narrow (vs real `steam-engine` 1280 and 720), setup-signin, setup-ready, setup-failed (1280 and 720), data-steam, confirm-remove.
- Every shown string in `steam.js`, `SteamDialog.svelte`, `Storage.svelte` compared with section 7.
- Focus, Esc, pad and live-region behaviour read in the code against section 6.
- Re-ran four scenarios to read the page's own measurements: menu row 37 px (one line) with "Install a Windows game…" at 56 px (two lines, the known existing defect 12.5, as VST-3 now expects); intro box 480 x 356; failed box 480 x 515; Disk space group present, Remove Steam… hovered.
- Known deviation accepted: slice 1 has no signed-in probe, so setup always ends on "Sign in to Steam" and "Steam is ready" is never reached in use (spec 2.2 fallback paragraph; 12/10 request 2). The `ready` picture exists only through the mock.

## 2. State by state

| State | Real vs mockup | Result |
|---|---|---|
| Menu, not set up (`library-menu-steam-setup`) | Row 4, after "Install a Windows game…", store glyph, hover fill and accent text as 4.1/VST-4. The real menu shows the linked-folder block where the mockup shows "Link a folder…" (mock data has a linked folder; existing UI, not this item). | matches |
| Menu, set up (`library-menu-steam-open`) | "Open Steam", same place and anatomy. | matches |
| Intro | Same layout, same strings (SD1-SD6, fact 2 = SD4s "about 5 GB"), primary focused. Box 356 high vs 375 in the mockup: the mockup's fallback fonts (R-7). | matches |
| Working (`steam-working`) | Steps, glyphs, spinner, indeterminate bar, footnote, quiet "Stop setup" at the left, Close focused. Title and current label look lighter than in the mockup: the real `--font-head`/Inter at 600 vs the mockup's fallback font, code sets 600 (R-7). | matches |
| Working, engine 40 % (`steam-engine`, 1280 and 720) | Detail "Getting the Windows engine: 40 %", determinate bar at 0.40 of the track (455 to 615 of 455 to 855 px). 720: box 480 wide, centred. The mockup shows "Stop setup" hovered; the real shot has no hover (coverage only). | matches |
| Sign in (`steam-signin`) | Steps 1-4 done, step 5 current, accent callout SD14 + SD15, "Open Steam" secondary + Close focused (secondary, as the mockup). | matches |
| Ready (`steam-ready`) | SD17, SD18, Close primary focused. Not reachable in slice 1 (deviation above). | matches |
| Failed (`steam-failed`, 1280 and 720) | ✕ on step 4, notice with ⚠ and `--bad` border, Log + Show in folder + path, Close · Try again focused. The mock's kind is `noWindow` (SF5), the mockup's is `steamDidNotStart` (SF4); both strings are right for their kinds. The path breaks at its space rather than mid-word: `overflow-wrap: anywhere` prefers spaces, still never overflows (VST-27). | matches |
| Disk space (`data-steam`) | Group "Steam", hint SR2, row label SR3 for 0 games ("Steam"), "Remove Steam…" in Clean's place, same `.btn`; sorted by size between Windows games (6.6 GB) and Left behind (1.4 GB). The brighter border of the button is the scenario's hover (spec 6, `--faint`). The mockup's row label is heavier (600) than the real one (500): the real one follows 4.5 (existing anatomy); the mockup is the one that is off. | matches |
| Remove confirmation (`data-steam-confirm`) | RC1, RC2 with the size, RC4 note, RC5 buttons, danger tone; no warn block because the mock has 0 games (section 7 "n = 0: no warn block"). The blurred backdrop and the Cancel focus are the existing `ConfirmDialog`. | matches |

## 3. Strings (section 7)
All slice 1 strings match exactly, including curly apostrophes and quotes: SM1, SM1t, SM2, SM3, SM3t, SD1-SD3, SD4s, SD5-SD8, SD10-SD20, SS1-SS5, SF1-SF7 (with and without a log), SR1-SR4, RC1-RC5 (RC3/RC3b in `removeConfirm`), T1, T4-T11. No string contains a URL, a tool line, an exit code or a hash (`RAW_MARKERS` guard in `steam.js`). SD9 ("{percent} %" for the download) is wired and has no shot.

## 4. Findings

### Must-fix (blocks merge)
None from the design.

### For the PM (a stakeholder-visible choice; not a defect of the build)
**F-1. Slice 1 strings promise what slice 2 delivers.** Spec 2.1, 2.2, 2.4, section 7 (SD2, SD18, SM1t, SM3t, SR2) were written for the whole feature. On slice 1 alone, a person who installs a game in Steam will not see it in the library, cannot play it from vuretro, and has no "Uninstall in Steam…" row, yet the strings say:
- SD2 "…and they appear in your library by themselves."; SM3t "Installed games appear in your library by themselves."; SM1t "Play your Windows Steam games here."
- SR2 "To remove one game, use “Uninstall in Steam…” in the game’s menu."
- SD18 (only through the mock in slice 1).

| Option | What the user sees between slice 1 and slice 2 | Pros | Cons |
|---|---|---|---|
| **A (recommended)** | the approved strings; no release or version tag until the library slice is merged | no string churn; the strings are true at the first release; the user already knows slice 1 is a checkpoint (CD-029) | a build from `main` says games appear when they do not yet |
| B | slice 1 wording: drop the library clauses (SD2 ends at "…in Steam’s own window."; SM1t/SM3t without the library sentence; SR2 without its second sentence), restored by slice 2 | every string is true at every commit | two string changes and two test changes; needs the stakeholder's OK (user-visible wording) |

Recommendation: A, with the condition written in the backlog item: no release of `main` before the library slice. Choose B only if a release can come first.

### Later (not blocking; backlog proposals for the PM)
- **F-2. The pad can leave the dialog** (spec 6, "Pad: the app-wide spatial navigation moves between the dialog's buttons"). `gamepadNav.focusables()` takes every visible button not under `[inert]`; nothing behind the Steam dialog is inert outside Home, so pad Left/Right can move the focus to a Library tile or the sidebar behind the scrim, and A then presses it. Tab is trapped correctly (keyboard is fine). Same in the existing `Modal` and `ConfirmDialog`, so this is an existing app-wide gap, not new here. Proposed backlog text: "Pad focus leaves open dialogs (Modal, ConfirmDialog, Steam dialog): mark the page behind a dialog `inert` while it is open, as Home does (level 1, Engineer)."
- **F-3. Library keys act behind the dialog** (spec 6, "focus trapped inside"). `Library.svelte` `onkey` does not check for an open dialog: with the Steam dialog open, arrows move the Library selection, F toggles a favourite, Delete opens "Remove from library" over the dialog, and Esc closes the Library details in the same press that closes the dialog. Same for every existing dialog; the F-2 fix (`inert`) does not cover window key handlers, so the backlog item should also make `onkey` return when `steam.open`, `dlg.open` or `app.dialog` is set.
- **F-4. Hidden state words carry parentheses** (VST-21, SD21). The row's hidden text is " (done)", " (in progress)"… The word is right and the parentheses help the reading pause. Ruling for the Tester: VST-21 compares the word with spaces and parentheses removed. I will write this into the criterion at the next spec revision.
- **F-5. The live region reads the step label only** (spec 6: "the current step's label (and detail)"). The engine and Steam-update details are not announced. Acceptable for slice 1 (no percentage spam, which is the rule that matters); add the detail text (without the number) later.
- **F-6. The dialog chip draws its own bag** (2.1: one `store` glyph in `Icon.svelte`). `SteamDialog.svelte` inlines a second path on a 16 viewBox instead of `<Icon name="store">`. Visually the same at this size; later, use the one icon so the glyph has one source.
- **F-7. No click-outside close.** `Modal` closes on a scrim press; the Steam dialog does not. The spec does not say (my gap). Closing never stops setup, so a click outside = Close would be harmless and consistent; I will add it to section 6 at the next revision (not required for slice 1).
- **F-8. Spec arithmetic in 4.1.** The real menu is 199 px wide at the default sidebar, not 202 as my sum implies; VST-3 compares to the reference row, so no criterion changes. I will correct the sum.
- **F-9. The step 5 spinner never stops in slice 1.** With no probe, the sign-in row spins until the dialog closes, which suggests the app is watching for the sign-in. It is the approved fallback and the person closes the dialog anyway; when the probe arrives (later slice) the spinner becomes true. No change for slice 1.

## 5. Not covered by the real shots (for the Tester's run of section 9)
Rail (VST-6), 400x800 (VST-8, 360 px box), 1280x500 short window (VST-29), intro with SD2r (`incomplete`), confirmation with RC3/RC3b (1 and 2+ games), "Removing…" state, hover on Stop setup / secondary / card buttons (VST-31), keyboard focus ring (VST-30), Esc and focus return (VST-32, VST-33), reduced motion. Slice 2+ states (wait cards, message cards, Library/Home Steam text, game menus) are out of slice 1.

## 6. Not verified
- Measurements beyond the four re-run scenarios were not taken; the box sizes and spacings above are read from the shots and the CSS, not measured with `getBoundingClientRect` (the Tester's VST-8..33).
- Nothing was seen on a real Steam/Wine run; the screens are the mock's.
- No pad, screen reader or reduced-motion run; F-2, F-3 and F-5 come from reading the code.
- While I reviewed, the worktree showed uncommitted changes in `crates/library/src/adapters/` (not mine; the shots I reviewed are the committed ones at a42c53a). Any UI change after a42c53a is not covered by this review.
