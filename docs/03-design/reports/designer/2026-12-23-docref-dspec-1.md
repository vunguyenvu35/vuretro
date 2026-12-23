---
id: REPORT-DESIGNER-2026-12-23-DOCREF-DSPEC-1
status: final
date: 2026-12-23
author-role: designer
sources: docs/04-wbs/backlog.md (DOCREF-DSPEC-1 and the row of each item below); docs/03-design/reports/designer/2026-12-23-reference-ch5-design.md (#3, #12, #13, #15, #16, #17 criteria part, #20); docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md (X-08, X-11); docs/06-governance/decisions/ (CD-002, CD-008, CD-010, CD-016, CD-017, CD-024, CD-028); the Tester reports of each item; git log of main; ui/src/app.css; ui/src/components/Settings.svelte, ScopeBar.svelte, Select.svelte, Backup.svelte, Storage.svelte, ConfirmDialog.svelte; ui/src/lib/settingsTabs.js, motion.svelte.js; committed shots in SET-13/real and STO-18/real
links: DOCREF-DSPEC-1, DOCREF-IMAGES-1, DOCREF-REDRAW-1, DOCREF-DEC-SET04-1
---
Role: designer

# DOCREF-DSPEC-1: screen specs brought in line with the build

Text of screen specs and three reports only. No design decision, requirement, image, caption or image link was changed. The work was started by one Designer session and finished by a second, which reviewed every edit and corrected some (section 4).

## 1. Changes per finding

| Finding | Result | Evidence |
|---|---|---|
| #3, #12, X-08 status behind the build | Fixed in the eight listed specs and eight more (table 2) | every commit in table 2 is an ancestor of `main` (`git merge-base --is-ancestor`); PASS from the backlog and the Tester reports |
| #13, X-08 specs written by the Engineer | Fixed: DES-17, SET-13 and STO-18 adopted (section 3) | front matter and adoption note in each file |
| #15 seventh Settings tab "Home" | Fixed in the UI-09 spec: status line, status note, 5.6 and V72 say it is not built; D5 unchanged | `ui/src/lib/settingsTabs.js` lists six tabs, `settingsTabs.test.js` pins them; `setBlurSetting` in `motion.svelte.js` has no caller |
| #16 stale mockups (text only) | Fixed: marked superseded in the UI-09 and UI-32 specs, and UI-32 check L1 says which part UI-39 replaces | UI-39 spec 2.3 and VF14; the redraw is DOCREF-REDRAW-1 |
| #17 criteria part | Fixed as a proposal: section 7b in SET-13 (36 criteria) and STO-18 (25 criteria), "awaiting stakeholder approval" | section 4 |
| #17 REQ-SET-04 part | Not touched, out of scope | DOCREF-DEC-SET04-1 |
| #20, X-11 (the three Designer reports) | Fixed: front matter first, `Role: designer` after it; the two slice reviews set to `final`; the play-button review already had `answered` | the three files |

## 2. Status of each spec

"Not recorded" means no approval of the screen spec as a document was found in the CD files, the backlog or the spec. It is a statement about the record, not a request for approval.

| Spec | Built (on `main`) | Approval found |
|---|---|---|
| BASE-RETRY | fb41290, 2026-12-15; not Done | behaviour in CD-024; spec: not recorded |
| DES-17 | 0bc201f, 2026-12-08 | placement and scrollbar by the user; spec: not recorded |
| SET-13 | 2ea5b59, 2026-12-07 | not recorded |
| STO-18 | 06702f0, 2026-12-07 | behaviour by the user (spec Q1, Q2); spec: not recorded |
| UI-03 | f4c3269, 2026-12-08 | not recorded (was `reviewed`) |
| UI-06 | 53aa661, 2026-12-08 | option A by the user; spec: not recorded |
| UI-10 | a4139ad, 2026-12-08 | option B at 8 % by the user; spec: not recorded |
| UI-32 (drag) | f33a13f, 2026-12-09 | choices in CD-008, CD-010; spec: not recorded |
| UI-LAUNCHCARD | 3b41d24, 2026-12-14 | not recorded |
| UI-PCART | e34f434, 2026-12-15; not Done | direction approved 2026-12-14; the section 9 choice stays open (DOCREF-DEC-PCART-LIB-1) |
| UI-09 | a56c41a, 2026-12-09, and 8e5dfb6 | approved, CD-002 |
| UI-39 | 8e5dfb6, 2026-12-11 | approved, CD-016 |
| UI-40 | 55d0f22, 2026-12-14 | approved, CD-017 |
| PC-QUICKEXIT-1 | 8cb013c, 2026-12-21 | approved 2026-12-21 (its `approved` field) |
| STEAM-1 | slices 1-3: 8ceb5d5, 5e3f3fc, 35150c3; slice 4 not merged | approved, CD-028 |
| WIZ-ARCHIVE | partly: a51f417, 9eec646, 2026-12-14 | approved 2026-12-14 (section 0) |

PLAY-LOCK-01 was checked and left alone: "approved, ready for build" is right, no build is on `main`.

## 3. Adoption

All three have the template's front matter, sections 1 to 8, mockups and real shots, so all three are adopted (`author-role: designer`, dated note).

- **DES-17:** section 7 already had measured checks with tolerances. Open: no shot of the pressed and focus-visible states.
- **SET-13:** lacked measurable criteria; added as 7b. Built values that differ from section 3 are listed in 8.8.
- **STO-18:** lacked measurable criteria; added as 7b.

## 4. Proposed criteria

The values come from the CSS. The second session recomputed the contrast ratios and read pixels on three committed shots of 2026-12-07 (`display.png`, `data-leftover.png`, `data-confirm-clean.png`). This corrected the first draft:

- C-SET-8, tab height: 39 px, not 42 (the `font` shorthand resets the line height).
- C-SET-11, chosen tab bar: 1 px is visible, not 2.
- C-SET-2: the app's own 8 px scrollbar takes room, so the scrolling column sits 4 px left when a tab overflows (code reading; the shots hide scrollbars).
- C-STO-1: 33 px was right, its explanation was not.

Candidate defects for the PM to log (none fixed or logged here):

| Where | What |
|---|---|
| SET-13 8.10 | the chosen tab's bar is clipped to 1 px; section 3 asks for 2 px |
| SET-13 8.9, STO-18 8.8 | the switch, segment thumb, preview width and confirmation box ignore reduced motion; the preview's 300 ms is over the 250 ms ceiling |
| STO-18 8.7 | white label on the red button is 2.77:1 to 3.81:1, under 4.5:1 (every red confirmation) |
| STO-18 8.9 | long folder names have no ellipsis rule, though section 6 asks for one |
| SET-13 7b | the scope hint is 4.45:1 (known `--faint` gap) |

## 5. Superseded mockups

- `docs/03-design/UI-09/mockup/`: every PNG that shows a tile, the shelf or a Home size (superseded by section 7 of the spec and UI-39); `settings-1280.png` shows the unbuilt tab.
- `docs/03-design/UI-32/mockup/drag-frames-1280.png` (superseded by UI-39 2.3).
- `docs/03-design/DES-17/mockup/fold-button.png`: the early study, superseded by r5 to r7; kept as history.

This agrees with the "Redraw pending" notes that DOCREF-IMAGES-1 added to the UI-09 and UI-32 specs on `main` (e92f6c6).

## 6. Link check

`node scripts/docs-linkcheck.mjs`: 133 problems before, 133 after, the same list. No cargo, npm or Tester run: docs only.

## 7. Not verified

- The app was not run and no new shot was made. Most criteria are CSS readings; hover, focus, disabled, rail, 720 px, long names, motion and the scrollbar shift were not seen on a render.
- The shots used for the pixel readings are from 2026-12-07; Storage changed since (896b038, the Steam row).
- "Not recorded" rests on a search of the CD files, the backlog and the specs, not on the chat history.
- PASS results are quoted from the records, not repeated.
