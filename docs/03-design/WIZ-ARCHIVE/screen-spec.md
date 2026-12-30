---
id: SCREEN-WIZ-ARCHIVE
status: approved-for-build (the stakeholder, 2026-12-14, section 0); partly built, the wizard UI of step 5a merged in a51f417 and shown since the flag merge 9eec646 (both 2026-12-14); step 5b (the ask rows), 3b, 4b and step 2 not merged (backlog WIZ-ARCHIVE, git main 2026-12-23); status updated under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-14
author-role: designer
sources: docs/01-business-analysis/spec/wiz-archive.md (SPEC-WIZA revision 3, REQ-WIZA-NN; approved by the stakeholder 2026-12-14, all Q-01..Q-14 closed); docs/01-business-analysis/reports/domain-expert/2026-12-14-wiz-archive-domain-rules.md (draft); ui/src/components/PcWizard.svelte, ui/src/components/ConfirmDialog.svelte, ui/src/lib/pcwizard.js, ui/src/lib/gamepadNav.js, ui/src/app.css (tokens); docs/03-design/UI.md. No reference product was used.
links: WIZ-ARCHIVE (docs/04-wbs/backlog.md), docs/01-business-analysis/spec/wiz-archive.md, mockup.html, mockup/requirements-states.png, mockup/other-states.png
---
Role: designer

# Screen spec: WIZ-ARCHIVE, archives in the PC install wizard

`status: approved-for-build` (2026-12-14). The stakeholder answered in his own words "theo khuyến nghị A, duyệt hết": Q-D1 = A (cancel of an unpack of 2 GB or more asks first; leftovers removed at the next start are silent) and the two new layouts (the unpack card with progress bar, the inline ask-once list) are approved at the design gate. The BA spec (revision 3) is approved. Nothing here was built or run.

## 1. Purpose
A person adding a Windows game picks a `.zip`, `.7z` or `.rar` in the existing wizard. This design says what the Requirements and Install steps show while vuretro checks space, unpacks (possibly 17 GB), decides, asks at most once, and what each failure says. No new step, no new screen: the work happens on the **Requirements** step (Q-12 A) and the **Install and configure** step; every message is in the same panel, with the same footer.

Design rules applied: reuse before invent (wizard `.card`, `.warn`, `.working`, `.spinner`, `.check` rows, `.log`, `ConfirmDialog`); automatic first, one question only when a guess would be a coin toss; no percentage the app does not know; every failure says what happened, what was changed ("Nothing was changed"), and the next action.

## 2. States
Mockups: `mockup/requirements-states.png` (A1..A8, frames A1 to A8 top to bottom), `mockup/other-states.png` (B1..B6). Source `mockup.html` is hand-written (not generated); open `#display` and `#gameplay`. Frames are the wizard at 860 x 589 (its size in a 1000 x 640 window). Only the layouts that are new are drawn; the text-only outcomes share A6/A7's layout.

| State | File / frame | When | What differs |
|---|---|---|---|
| S1 idle | A1 | Requirements, nothing chosen | New sentence (section 6), button "Choose a file…" |
| S2 working | A2 | archive chosen: reading the list, then unpacking | Working card with clock, bar, bytes; footer Cancel becomes "Cancel unpacking"; Back/Next disabled |
| S3 stopping | (A2 without the bar moving) | cancel accepted, stop in progress (up to 5 s) | Card text "Stopping and deleting the partial files…", footer disabled |
| S4 cancel asked | B2 | cancel on a 2 GB or bigger archive | ConfirmDialog "Stop unpacking?" |
| S5 result installed game | A3 | outcome (b) | Result card, Next enabled |
| S6 result installer | A5 (card only) | outcome (a) | Result card; plus the warning block when space is tight |
| S7 result disc image | B6 | disc image inside the archive (REQ-WIZA-19, confirmed) | Result card |
| S8 ask once | A4 | outcome (c) | Inline radio list, one pre-selected |
| S9 blocked | A6, A7, B5 | any failure before or after unpacking | Notice block, step stays on Requirements, nothing written |
| S10 cancelled | A8 | after a cancel | Neutral note |
| S11 install, big | B1 | Install step, archive installer or unpack for 2 GB or bigger | Long-wait text |
| S12 copy failure | B3 | REQ-WIZA-70/71 | Notice block (the S9 block, title and body) in the Install step on the archive path, Back is primary, "Try again" not shown (R6) |
| S13 summary | B4 | success | One extra muted line about the archive |
| S14 close while unpacking | not drawn (ConfirmDialog, text in section 5) | window closed during unpack | ConfirmDialog |
| S15 runtimes | not drawn (a log line and a `.warn` block) | installed game (case b): base runtimes added automatically (REQ-WIZA-58) | Install step progress line; on failure one `.warn` block on the Summary |

Light theme: the app has no light theme (`app.css` defines one dark palette), so "light" criteria are not applicable. All criteria are for dark.

## 3. Layout (px)
Window sizes: 1000 x 640 (minimum supported), 1280 x 800, and the narrow case 720 x 600 (below the wizard's own 720 px rule: the left step list hides). The wizard is `min(860px, 94vw)` by `min(620px, 92vh)`, so at 1000 x 640 it is 860 x 588.8 and at 1280 x 800 it is 860 x 620. Panel: left step list 210, panel padding 22 / 24 / 18, so the content column is **602 px wide at 1000 x 640 and 1280 x 800**, about 625 at 720 x 600. Content blocks are 12 px apart (the existing `.content` gap).

New or changed pieces, all inside the content column:
- **Working card** (S2, S3): the wizard's `.card` (border 1 `--border`, radius 10, padding 10 / 12), content gap 8: row 1 = `.spinner` (18) + two text lines; row 2 = the bar; row 3 = the long-wait sentence (only at 2 GB or more).
  - Bar: height 8, radius 4, full card inner width (578 at 602 column), track `--bg` with a 1 px `--border`, fill `--accent`. Shown only when the app has real byte counts (REQ-WIZA-23); with no counts there is no bar and no percentage.
  - Line 1 (14 px): "Unpacking **<file name>**…" + clock in `--muted`; the file name is one line with an ellipsis, never wrapping. Line 2 (12 px, `--muted`): "6.1 GB of 17.6 GB · 7,204 of 18,773 files".
- **Result card** (S5..S7): `.card`; line 1 bold lead ("Installer found" / "Installed game found" / "Disc image found") in `--ok`, line 2 the path inside the archive in the mono `.file` style (wraps by character, max 2 lines then ellipsis with the full path in `title`), line 3 `--muted` text.
- **Notice block** (S9, S10, S12): padding 10 / 12, radius 10, border 1; title line (bold) + one body line. Error: border `--bad`, fill 7 % `--bad` on `--surface`, title begins with the glyph "⚠" (text, so state is not colour alone). Info (S10): border `--border`, fill `--surface-2`, no title, `role="status"`. Error blocks are `role="alert"`. It sits between the explanation paragraph and the button row, so the button never moves between the idle and the failed state (see VW6).
- **Ask-once list** (S8): a `fieldset` of the wizard (border 1 `--border`, radius 10, padding 8 / 14 / 14, gap 6). Legend 12 px `--muted`. Each row: radio dot 14 px + two lines (path in mono 12 px; kind and size in 12 px `--muted`), row min height 44, padding 4 / 10, radius 8, 1 px transparent border. Selected row: border `--accent`, fill `--surface-2`, filled radio dot. At most 5 candidate rows plus "None of these" last (one line, same row height). The explanation (T03) is hidden while the question shows; "Choose another file…" (T36, not primary) stands 12 px under the list, as under a result card. A long path stays on one line and loses the **start** of its folders: `…Complete Edition/Binaries/x64/Game.exe`. The file name is never cut unless it alone is wider than the row (then its end); the full path is in `title`.
- **Footer**: unchanged (Cancel, Back, Next; hint on the left when Next is disabled).

Sizes follow the wizard's own fixed px (14 body, 12 small, 13 buttons): the wizard is not yet on the `--u` scale of UI.md (see 9, O-1).

## 4. Colours and tokens
Only existing variables. `--ok` for the result lead, `--bad` for error notices, `--accent` for the bar fill, the selected row and the focus ring, `--muted` for secondary lines, `--surface-2` for selected rows and info notice, `--border` for hairlines. No new colour. Contrast measured by the Designer from the hex values: `--text` on `--surface` 15.6:1, `--muted` on `--surface` 6.1:1 (on `--surface-2` 5.8:1), `--bad` on `--surface` 7.4:1, `--ok` on `--surface` 12.1:1, `--accent` on `--surface` 10.5:1, text on the warning fill (`--accent` 8 % over `--surface`) 13.6:1. **Do not use `--faint` for any new text**: it is 4.45:1 on `--surface` and 4.24:1 on `--surface-2` (below 4.5).

## 5. Keyboard, focus, pointer, gamepad
- **Focus ring**: the wizard's controls use the browser/`.btn` focus; for the new radio rows and for the dialog buttons use `outline: 2px solid var(--accent); outline-offset: 2px` (the ConfirmDialog ring), at least 3:1 against the surrounding fill (10:1 measured).
- **Order on Requirements**: explanation (not focusable) > "Choose a file…" (S8: the radio list, one tab stop, arrows move inside it > "Choose another file…") > footer Cancel > Back > Next. When the working card appears, focus moves to the footer's "Cancel unpacking" (the only live control); when the result or the list appears, focus moves to the pre-selected row (S8) or to Next (S5..S7); after a failure, and after a stop or cancel is accepted and the S10 note shows (R9), focus returns to "Choose a file…" (the footer buttons are disabled during the stop, so focus is held on the card until it ends, then moved).
- **Ask once**: Up/Down/Left/Right move the selection (native radio group), Space selects, Enter anywhere in the list presses Next. The likeliest row is pre-selected, so one press of Next accepts the default. "None of these" + Next: nothing is added, the unpacked files are deleted, the step shows the S10-style note "Nothing was added. The unpacked files were deleted." and returns to idle.
- **Gamepad** (as the wizard already works through `gamepadNav`: D-pad and stick move focus to the nearest control, A presses, B goes back): every row is a full-width focus target of 44 px so the geometric move lands on one row per press; A selects a row; D-pad down to the footer; A on Next continues. B = Escape = "up one level".
- **Esc / B while the archive stage runs**: asks the S4 box for 2 GB or more; below 2 GB it cancels without asking (cheap to redo). Esc during the existing installer run stays ignored (as today: a stray key must not kill a running installer); that run has the footer "Cancel".
- **S4 box (ConfirmDialog)**: title "Stop unpacking?", message "The files unpacked so far are deleted. Your library does not change and the archive stays where it is.", cancel label "Keep unpacking" (it has the focus, the safe choice), confirm label "Stop and delete". Not the red/danger variant: nothing of the person's is lost.
- **S14 close during unpack** (Should, REQ-WIZA-44): ConfirmDialog, title "Quit while unpacking?", message "An archive is still being unpacked. Quit and discard the partial files?", cancel label "Keep working", confirm label "Quit".
- **Pointer**: hover on a radio row shows the `--surface-2` fill (the selected row's border is the difference, so hover and selected stay distinct); the bar and notices are not interactive.
- Reduced motion: the spinner uses the wizard's slower rule; the bar's width is not animated (set at each report). Transitions: none added.

## 6. Exact strings
Voice: plain, "vuretro" as subject, no blame, no jargon (no "entries", "Zip64", "zstd"). `{fmt}` = zip, 7z or rar. `{file}` = the file name. GB figures use one decimal ("17.6 GB"); the unpack headline rounds as REQ-WIZA-20.

| ID | Where | String |
|---|---|---|
| T01 | picker title | Choose an installer, disc image or archive |
| T02 | picker filter name | Installer, disc image or archive (extensions exe, msi, iso, zip, 7z, rar) |
| T03 | Requirements sentence (replaces the WIZ-PICKER-TEXT one; contains "zip", "7z", "rar", "unpack") | Choose the game’s installer (a `setup.exe` or a `.msi`, with the files that come beside it), its disc image (an `.iso`), or an archive (a `.zip`, `.7z` or `.rar`). vuretro unpacks an archive first and sets up what is inside. A big game needs free disk space of about its unpacked size. |
| T04 | button | Choose a file… (was "Choose the installer…") |
| T05 | footer hint, nothing chosen | Choose the installer of the game (unchanged; the hint is kept: it is still true for an archive) |
| T10 | working, reading | Looking inside {file}… |
| T11 | working, unpacking | Unpacking **{file}**… {clock} |
| T12 | bytes line (REQ-WIZA-24) | {X} GB of {N} GB · {a} of {b} files (without byte counts: "{a} files unpacked") |
| T13 | long wait, at 2 GB or more (REQ-WIZA-21, exact) | This can take a long time for a big game. Do not close the app. You can cancel. |
| T14 | wait below 2 GB | none (no sentence: the bar and clock are enough) |
| T15 | unknown size (REQ-WIZA-32), muted line in the working card | The size could not be read; about {N} GB is assumed |
| T16 | footer Cancel while the archive stage runs | Cancel unpacking |
| T17 | stopping | Stopping and deleting the partial files… |
| T18 | after a cancel (info) | Unpacking was cancelled. The partial files were deleted. |
| T20 | not enough space, title | Not enough free space |
| T21 | not enough space, body (REQ-WIZA-30 wording, then the action) | About {N} GB are needed, {M} GB are free on {volume}. Free up some space and choose the file again. |
| T22 | tight space warning in case (a), `.warn` block (REQ-WIZA-35) | **Not much free space.** The unpacked game takes {N} GB and {M} GB are free. The installer needs room for the installed copy too, so it may fail. You can go on or stop. (REQ-WIZA-35: the primary button reads **Continue** instead of Next while this block shows; Cancel is the footer's. Nothing blocks.) |
| T23 | disk full while unpacking (REQ-WIZA-34) title / body | The disk is full / Unpacking stopped and the partial files were deleted. Free up some space and choose the file again. |
| T24 | bigger than it says (REQ-WIZA-33) title / body | The archive is larger than it says / It holds more data than its list shows, so unpacking was stopped and the partial files were deleted. |
| T30 | result lead, installer | Installer found |
| T31 | result line 3, installer | {size} unpacked · {installer kind text of `installerText`} |
| T32 | result lead, installed game | Installed game found |
| T33 | result line 3, installed game | {size} unpacked · vuretro adds this folder as a game. No installer is run. |
| T34 | result lead, disc image (REQ-WIZA-19) | Disc image found |
| T35 | result line 3, disc image (REQ-WIZA-19) | {size} unpacked · It is added like a disc image you choose yourself. |
| T36 | link under a result | button "Choose another file…" (the same button as T04, relabelled while a result shows) |
| T40 | ask once, legend | vuretro found more than one thing it could use. Which one is the game? |
| T41 | row line 2 | Installer · {size}, or Game program · {size}, or Disc image · {size}. `{size}`: GB with one decimal from 1 GB, whole MB from 1 MB, below that whole KB ("340 KB"); the same in T31, T33 and T35 |
| T42 | last row | None of these |
| T43 | after "None of these" (info) | Nothing was added. The unpacked files were deleted. |
| T50 | unreadable, title / body (REQ-WIZA-04) | This file cannot be read as a {fmt} archive / It may be damaged or not finished downloading. Nothing was changed. |
| T51 | no Windows program (REQ-WIZA-11) | No Windows program was found inside this archive / There is no `.exe` or `.msi` in it, so there is nothing to add. |
| T52 | same, console game | No Windows program was found inside this archive / It looks like a console game: add it with Add games in the library. |
| T53 | protected (REQ-WIZA-51) | This {fmt} archive is protected with a password / vuretro cannot unpack it yet. Nothing was changed. |
| T54 | nested (REQ-WIZA-52) | This archive holds another archive / Unpack the inner one first (not supported yet). Nothing was changed. |
| T55 | several parts (REQ-WIZA-53) | This archive is in several parts / Join them first (not supported yet). Nothing was changed. |
| T56 | unsafe names (REQ-WIZA-54) | This archive has file names that are not safe / Some files would be written outside the game’s folder, so nothing was unpacked. First one: “{name}”. Use it only if you trust where it came from. |
| T57 | nothing usable after unpacking (REQ-WIZA-16) | The archive unpacked, but it holds no game program: only setup helpers / Nothing was added and the unpacked files were deleted. (If it held no program at all: "...but it holds no game program" without "only setup helpers".) |
| T58 | name already used (REQ-WIZA-17) | A game named “{name}” is there already / Nothing was changed. Rename or remove that game in the library, then choose the file again. (Notice before any unpacking. See 10, O-2.) |
| T59 | two files differ only in letter case, case-insensitive disk (REQ-WIZA-56) | The archive has two files that differ only in letter case / This disk cannot keep both, so nothing was added. |
| T60 | different disks (REQ-WIZA-57), muted line in the working card, shown before unpacking starts | The game’s folder cannot be moved to the library from here, so vuretro unpacks beside the library instead. |
| T61 | runtimes, progress line and log line (REQ-WIZA-58, exact) | Adding the Windows runtimes the game needs |
| T62 | runtimes failed, `.warn` block on the Summary, one line | The Windows runtimes could not be added. The game is added anyway; you can try again from the game’s settings. |
| T70 | Install step, size 2 GB or more (REQ-WIZA-21) | This can take a long time for a big game. Do not close the app. You can cancel. The installer works in the background, so the window can look still. |
| T71 | Install step, below 2 GB (replaces "This takes a few minutes") | This can take a while, and the window can look still for a while: the installer works in the background. Do not close the app. |
| T72 | log line below 2 GB / at 2 GB or more (REQ-WIZA-20, exact) | Unpacking the game’s files / Unpacking the game’s files (about {N} GB). This can take a long time. |
| T73 | log line, installed game | Moving the game’s files into place |
| T80 | copy branch, nothing to copy (REQ-WIZA-70) | No game program (.exe) was found in this folder / There is nothing to add. Choose the folder that holds the game's own .exe, or the game's installer. |
| T81 | copy branch, nothing after copy (REQ-WIZA-71) | The folder was copied, but no game program was found in it / Nothing was added. |
| T82 | summary line after an archive (REQ-WIZA-46) | The archive is still at `{path}`. You can delete it now to free the space. (No size, R8.) |
| T83 | close while unpacking | see section 5 (S14) |
| T84 | stopping a rar (REQ-WIZA-41 amended; stakeholder accepted 2026-12-14), replaces T17 in the working card for rar only, same place (line 1 of the card, spinner and clock keep running) | Stopping… a rar archive can take a moment to stop. The partial files are then deleted. |
| T85 | too many entries (REQ-WIZA-59), notice block, shown at the list step before anything is written | This archive holds too many files / It has more than 500,000 files, which vuretro does not unpack. Nothing was changed. |
| T86 | `unsupported_disc{ext, hint}` (REQ-WIZA-19, RULE-WIZA-22, Q-16 = A), notice block of three lines at most, at every phase (plan and after unpacking). `{ext}` is exactly one of: `.mdf`, `.mds`, `.bin and .cue`, `.cue`, `.chd` | This archive holds a disc image ({ext}) / Only .iso disc images can be added for now. Convert it to an .iso and choose that file. Nothing was changed. / (line 3, only when `hint` is set, which is `.bin and .cue`, `.cue` and `.chd`, never `.mdf` or `.mds`) If it is a console game, add it with Add games in the library. |
| T87 | `unsupported_format{format}`: the build has no support for this format (rar switched off); the file is fine | {fmt} archives are not supported in this version of vuretro / The file itself is fine. Unpack it with another program and choose the game’s installer. Nothing was changed. |
| T88 | `cannot_move` (staging to the library failed, no copy is made) | The unpacked files could not be moved into the library / Nothing was added and the unpacked files were deleted. Free up some space or check the disk, then choose the file again. |
| T89 | `io{reason}` (any other disk error), two lines: title, body. The system reason is **not shown** (log only, see R3) | A disk problem stopped the work / Nothing was added and the partial files were deleted. Check the disk, then choose the file again. |
| T90 | `busy` (another job holds the slot; a backstop, see note) | Another install is still running / Wait for it to finish, then choose the file again. In S8, when an answer meets it: the title only, over the list; the list stays, and Next tries again |
| T91 | fallback: any `kind` not in this table, or an error object without a `kind` (R4) | This archive could not be added / Nothing was added. Choose the file again, or try another one. |

**Quotes and apostrophes (R1):** every string shown to the person uses typographic characters: ’ (U+2019) for the apostrophe and “ ” (U+201C, U+201D) for double quotes, as the rest of the app does (`Wine’s own`, `the disc’s installer`, `a game’s own Windows`). Code (`setup.exe`), file names and paths are shown as they are. The table above is written in this form; a string with a straight ' or " in it is a defect. Backend log lines (T61, T72, T73) follow the same rule because the install log shows them.

Notes: title and body are two lines of one block; where the BA's sentence is one piece it is split at its first full stop, nothing else changed. The BA's wording was kept, except two additions (the next action in T21, T23, and "Nothing was changed" in T50, T53..T55) that the BA's sentences lacked. The T80 text is the BA's, kept as is: it already speaks in the app's voice. Errors never use the word "failed" or "error" in the title.

`corrupt` (a damaged archive found while unpacking, after the list was read) uses T50: confirmed, its body "It may be damaged or not finished downloading. Nothing was changed." is true because the staging folder is removed first. `cancelled` shows T18 (T84 for rar), never an error block. `busy`: the wizard itself cannot start a second job (VW48: the file button is disabled while a job runs and the modal blocks the rest), so T90 is only a backstop for a job started elsewhere (the library import). T60 no longer has a copy clause: the design never copies.

**Silent (no UI)**: loose root files (`.url`, `.txt`, `.nfo`, `.diz`, `.bat`) are ignored and not copied, and vuretro never opens or runs a `.bat`, `.cmd`, `.url`, `.lnk` (domain report RULE-WINE-AR-02/03); no line is shown about them (it would be noise for the usual case). The installer with `.bin` data beside it shows the normal installer card. Leftovers discarded at the next start (REQ-WIZA-43..46, Q-06): **silent**; one log line "Removed {N} GB of half-unpacked files" and no toast, because the person already chose to quit and nothing is asked of them; a toast on start would raise a question they cannot act on. Q-14 (decided, option A, REQ-WIZA-58): the runtimes are added automatically with the progress line T61 on the Install step (no question, no checkbox); a failure never blocks the game: T62 on the Summary, in the `.warn` block style (border `--accent`), above the muted notes.

## 7. Empty, error and long-content cases
- Long archive file name (200 characters): working card shows one line with an ellipsis, full name in `title`; the result path wraps over 2 lines max.
- Many programs: the ask-once list shows 5 rows plus "None of these"; the rest are not mentioned.
- Narrow (720 x 600): left step list hidden (the wizard's own rule), content column about 625; no horizontal scroll; the bytes line wraps under the clock rather than overflowing; the ask-once list keeps 44 px rows.
- Tall content at 1000 x 640: the content column scrolls inside itself (the footer stays visible, as today); the longest state (S8 with 5 rows plus "None of these") is about 330 px of the 440 px available and does not scroll.
- Size unknown: no bar, no "X of N", T15 shown.
- Windows host: unchanged ("run the installer yourself"); none of this appears.

## 8. Measurable criteria (VW)
Method: render the real page with the mock backend through `scripts/ui-shots.mjs` at 1000 x 640, 1280 x 800 and 720 x 600, read `getBoundingClientRect()` and `getComputedStyle()`. Tolerance is +/- 1 px unless stated; colours are exact hex or exact variable. Dark only.

| ID | State | Element | Property | Expected | Tol. |
|---|---|---|---|---|---|
| VW1 | S1 | content column | width at 1000x640 and 1280x800 | 602 px | 1 |
| VW2 | S1 | explanation paragraph | text contains "zip", "7z", "rar", "unpack"; contains neither "Add games in the library" nor "minute" | exact | n/a |
| VW3 | S1 | button "Choose a file…" | gap to paragraph above | 12 px | 1 |
| VW4 | S2 | working card | border, radius, padding | 1 px `--border`, 10, 10 / 12 | 0 |
| VW5 | S2 | spinner | size, left padding to card edge | 18 px; 12 px (+1 border) | 1 |
| VW6 | S1, S9, S10 | "Choose a file…" button | top edge of the button when the notice (S9/S10) shows vs S1 | the button is below the notice; the paragraph keeps the same top (y of paragraph equal in S1 and S9) | 1 |
| VW7 | S2 | bar | height / radius / width | 8 / 4 / card inner width (578 at 602 column) | 1 |
| VW8 | S2 | bar fill width | fill width / track width vs the reported bytes / total | equal | 2 % |
| VW9 | S2 | bar | not present when no byte counts; no `%` and no "almost" anywhere in the card | exact | n/a |
| VW10 | S2 | bytes line | font-size, colour | 12 px, `--muted` | 0 |
| VW11 | S2 | file name in line 1 | wraps? | single line, ellipsis when long | n/a |
| VW12 | S2 | long-wait sentence | present at 2.0 GB or more, absent below; text equals T13 | exact | n/a |
| VW13 | S2 | footer buttons | Cancel label "Cancel unpacking" and enabled; Back and Next disabled | exact | n/a |
| VW14 | S2 | clock | advances: text differs after 61 s of fake clock by 1:01 | exact | n/a |
| VW15 | S3 | card text | equals T17; footer buttons all disabled; returns to S10 within 5 s of the press for zip and 7z (rar: see VW45 and T84) | exact | 5 s |
| VW16 | S4 | dialog | width 400 px (ConfirmDialog), focus on "Keep unpacking" (document.activeElement), Esc answers "keep"; shown only at 2 GB or more | exact | 1 |
| VW17 | S5..S7 | result card | lead is one of T30/T32/T34 in `--ok`, bold, line 1; path in mono 12 px | exact | n/a |
| VW18 | S5..S7 | result card | padding 10 / 12; gap between lines 4 px | exact | 1 |
| VW19 | S6 | warning block | shown only when free space after unpacking is below the unpacked size; text equals T22; border 1 px `--accent`; gap to the card above 12 px | exact | 1 |
| VW20 | S8 | list | rows count at most 5 plus the last row "None of these"; none after it | exact | n/a |
| VW21 | S8 | each row | height | at least 44 px | 1 |
| VW22 | S8 | rows | gap between rows | 6 px | 1 |
| VW23 | S8 | pre-selected row | exactly one `checked` radio on open, it is the first row; Next is enabled | exact | n/a |
| VW24 | S8 | selected row | border 1 px `--accent`, fill `--surface-2`, radio dot filled (not colour alone) | exact | n/a |
| VW25 | S8 | focused row | outline 2 px `--accent`, offset 2 px | exact | 0 |
| VW26 | S8 | list vs content column | list left and right edges equal the content column's | 0 | 1 |
| VW27 | S8 | keyboard | ArrowDown moves the selection to the next row, ArrowUp to the previous, wraps at the ends; Enter = Next | exact | n/a |
| VW28 | S8 | gamepad | with the mock pad: D-pad down moves focus one row per press; A selects; B closes as Escape | exact | n/a |
| VW28b | S8 | "Choose another file…" | top edge under the bottom edge of the list; T03 is not on the page | 12 px | 1 |
| VW28c | S8 | long path | two rows that differ only in the last folder (`…/x64/Game.exe`, `…/x86/Game.exe`, folders longer than the row): the last folder, the "/" and the whole file name are in view in both; the "…" is at the left end; one line; row height as VW21 | exact | n/a |
| VW28d | S8 | `busy` on an answer | one notice with "⚠ Another install is still running" and no second line; the list and the chosen row stay; Next is enabled | exact | n/a |
| VW29 | S9 | notice | border 1 px `--bad`, radius 10, padding 10 / 12, role `alert`; title starts with "⚠"; title bold | exact | 1 |
| VW30 | S9 | notice text | for each of T20..T24, T50..T59 and T91: title and body equal the strings table character by character, including ’ and “ ” (R1); T58 shows the name inside “ ”; T56 shows the name as plain text inside “ ” | exact | n/a |
| VW31 | S9 | text contrast | title and body over the notice fill | at least 4.5:1 (13:1 expected) | n/a |
| VW32 | S9 | no folder created | the data folder listing before and after equal (the Tester's file check, not a pixel) | equal | n/a |
| VW33 | S10 | info note | role `status`, border `--border`, no ⚠ | exact | n/a |
| VW34 | S11 | install text | equals T70 for a 17.6 GB archive and T71 for 100 MB; neither contains "minute" | exact | n/a |
| VW35 | S12 | install failure on the archive path | shown as the S9 notice block (border 1 px `--bad`, role `alert`, title starts with ⚠; not the plain red `.bad` line); footer "Try again" not shown; Back enabled and primary; Summary disabled; Back returns to Requirements idle (archive reset, S1) | exact | n/a |
| VW36 | S13 | archive line | equals T82: contains the archive's path, no size; no button or handler that deletes | exact | n/a |
| VW37 | all | footer | height and top border position do not change between states | 0 | 1 |
| VW38 | all | content column | at 1000 x 640 no horizontal scroll; at 720 x 600 `scrollWidth` equals `clientWidth` | exact | 0 |
| VW39 | all | every text in the new blocks | computed size at least 12 px; body (not small) 14 px | exact | 0 |
| VW40 | all | wizard size | 860 x 588.8 at 1000 x 640; 860 x 620 at 1280 x 800 | exact | 1 |
| VW41 | all | animation | under `prefers-reduced-motion`, the spinner runs 2.4 s and the bar has no transition | exact | n/a |
| VW43 | S15 | install log shows T61 for case (b) only and none for case (a); on failure the Summary shows T62 in a block with border 1 px `--accent` and the game is in the library | exact | n/a |
| VW44 | S6 | primary button label is "Continue" while the warning shows, "Next" otherwise | exact | n/a |
| VW45 | S3 | after Cancel unpacking on a rar archive, the card line shows T84 (not T17) within 1 s of the press, footer buttons disabled, the clock keeps advancing; the text is not removed until the stop ends. zip and 7z show T17 and return to S10 within 5 s (VW15); rar has no time limit in the check, only that T84 stays visible while it works | exact | 1 s |
| VW46 | S9 | for an archive with more than 500,000 entries the notice equals T85, no staging folder exists, the step stays on Requirements | exact | n/a |
| VW47 | S9 | for each of T86..T90 the title and body equal the table (T86 for each of the five `{ext}` values; "a disc image ({ext})" has no article before the extension, so no "a/an" grammar varies); T89 has no reason line and the system text appears nowhere in the DOM (log only); an unknown kind and an object without `kind` show T91; none shows "[object Object]" (the page reads the issue with `issueText`) | exact | n/a |
| VW48 | S2, S9 | while an archive job runs (S2, S3, install) the button "Choose a file…" is not shown or is disabled, so `busy` cannot come from this wizard | exact | n/a |
| VW42 | S14 | dialog | strings equal section 5; "Keep working" has the focus | exact | n/a |
| VW49 | S9 | `unsupported_disc` line 3 (hint): for `.bin and .cue`, `.cue` and `.chd`, in the plan phase and after unpacking, the notice has exactly three text lines, line 3 equals “If it is a console game, add it with Add games in the library.” (R1 characters, none needed beyond the plain text); for `.mdf` and `.mds` the notice has exactly two lines and the string “Add games” appears nowhere in it. Line 3 uses the same block, font size, colour and line gap as line 2 (computed style equal), no icon, no link, no button; gap line 2 to line 3 equals the gap between the title and line 2 | exact; gap +/- 1 px | n/a |

Not measurable without the app: "feels long" and the 5 s cancel on the real 17 GB file (hand check by the Tester on a real Mac, REQ-WIZA-41).

## 8b. Rulings from the step 5a review (2026-12-14)
Designer rulings on the open points of the Engineer's handoff and the Tester's report. All are inside the approved layouts and the BA spec; none changes scope or what is shown by default beyond removing one line (R3), so none goes to the stakeholder. The strings are in section 6; the criteria in section 8 are updated to match.

| Ref | Point | Ruling |
|---|---|---|
| R1 | Apostrophes and quotes (DEF-WIZA5A-01) | One rule: typographic ’ and “ ” in every visible string, because the app already does so (`PcWizard.svelte`: `Wine’s own`, `game’s own`; `Library.svelte`: `disc’s installer`). The table is now written that way, T03 included (the Engineer's T03 straight apostrophe becomes ’). The Engineer's fixture must be re-derived from the table; add a test that reads literals from the table (Tester's DEF-01 point 4). |
| R2 | T58 `name_in_use` | Title: A game named “{name}” is there already. Body: Nothing was changed. Rename or remove that game in the library, then choose the file again. (The name is edited on Destination; the body therefore points at the library, see O-2.) |
| R3 | T89 `io` reason line | Not shown. A system sentence is untranslated, may hold a path, and the person cannot act on it; this agrees with tech-design 3.10 (detail in the log only). T89 is two lines, body now adds "Check the disk, then choose the file again." No TA decision needed: the spec moves to the TA's rule. VW47 updated. |
| R4 | Unknown error kind | T91: title "This archive could not be added", body "Nothing was added. Choose the file again, or try another one." Used for any `kind` not in the table and for an object without `kind`. A plain string error from the old installer path keeps its text as the body under the same title. The Engineer's fallback title is accepted as it was. |
| R5 | T56 name; T61, T72, T73 | T56 name: plain text in “ ”, no code style (the notice body is one text line; the quotes mark the edges). T61, T72, T73 are backend log lines shown in the install log, not page strings; the page adds none, and VW30 does not test them (the Tester checks them in the backend log). They follow R1. |
| R6 | S12 / VW35 | The archive path shows an install failure as the S9 notice block (same look as every other failure of this feature), not the red `.bad` line; the plain-installer path keeps its `.bad` line (outside this item). "Try again" hidden is accepted: the staging folder is gone after any install, so a retry cannot work; Back (primary) returns to Requirements idle with the archive reset. If the notice block is not built in 5a it must be in 5b; until then the `.bad` line with the title and body text is tolerated and logged as a gap, not a pass of VW35. |
| R7 | "Archive chosen. Unpacked and looked at:" | Removed. It repeats what the result card's lead (T30/T32/T34) says and adds a line of noise. Nothing is added to the T table; the card is the first thing under the paragraph. |
| R8 | T82 size | The size is dropped. The person sees the size in Finder, and the sentence's action (delete it to free the space) does not need it. `ArchivePlan` needs no new field. T82 and VW36 updated. |
| R9 | Focus after an accepted stop | To "Choose a file…" when the S10 note (T18/T84/T43) shows, the same as after a failure. While the stop runs (S3) all footer buttons are disabled; focus stays on the card (`tabindex="-1"`) and moves to "Choose a file…" when the note appears. The note has `role="status"`, so it is read out. |
| R10 | T86 hint, grammar, wording | Grammar: the title is “a disc image ({ext})”, so no “a .mdf / an .mdf” choice arises. Wording: the hint is the confirmed line of the spec (clarification table, RULE-WIZA-22), conditional “If it is a console game”, not T52’s assertive “It looks like a console game”, because the names cannot tell a PC disc from a console disc; the tail “add it with Add games in the library” is T52’s. T52 stays as is for no_windows_program. The body “Convert it to an .iso” is kept for all formats (PC reading); for a console player line 3 is the way out. Treatment: line 3 in the same notice block, same style as the body, no extra icon or button. |

**Rulings on the built question (step 5b, picture at 1000 x 640, 2026-12-30):** the explanation is hidden; the button goes under the list (mockup A4 had none, section 5 had it above); a long path loses the start of its folders, because the start is the same in every row and the last folder can be the only difference; `busy` shows its title only; sizes under 1 MB in KB everywhere.

Not ruled here: DEF-WIZA5A-03 (the focus-ring rule changing every wizard button also with the switch off) and DEF-02 (a test gap) belong to the Engineer and the PM.

## 9. Open points and mockup shortcuts (not stakeholder questions)
- O-1 (existing, out of scope, to log in the backlog by the PM): the wizard's text is 14 px body and 12 px small in fixed px, not on the `--u` scale, so it is below the UI.md reading rule (16 px body in a window under 1080p; 14 px smallest). The new blocks follow the wizard's sizes for consistency. The existing hint `.why` uses `--faint` at 12 px (4.45:1, below 4.5).
- O-3: the mockup draws the cancel confirm and notices statically, with the system font stack (Inter may not render); real fonts differ by a pixel or two in line wraps.

## 10. Pending points (what depends on what)
| Ref | State / string | Depends on | Owner |
|---|---|---|---|
| P-1 | (closed) S7, T34, T35: REQ-WIZA-19 confirmed by the stakeholder 2026-12-14 | none | none |
| P-2 | S8 trigger and row order, which kinds appear | RULE-WIZA-01/03/05 and Q-04 (ranking, launcher demotion): the list structure is fixed, the rule that fills it is not | BA, domain expert |
| P-3 | S5/S6 choice between installer and installed game | RULE-WIZA-03 corrected (detect plus guard, unins000 means installed game): the UI shows the outcome, whichever rule picks it | domain expert |
| P-4 | T59, T60 | now REQ-WIZA-56 and 57 (firm); wording is mine, the case test (hypothesis, RULE-WIZA-21) needs a case-insensitive test volume | TA, Tester |
| P-5 | (closed) Q-14 decided option A, REQ-WIZA-58 | none | none |
| P-6 | T10 reading phase length | TA design of inspect (long call with events, section 5 of SPEC-WIZA): if reading is instant, T10 never shows | TA |
| O-2 | T58 | REQ-WIZA-17 puts the "already there" message on Requirements, before unpacking, but the name is edited on Destination, so the person cannot fix it where the message is. Proposal for the BA: instead of blocking, propose "{name} (2)" automatically and show nothing; Destination still checks. Designed per the spec as written (a notice that blocks). BA decides; not a stakeholder choice. | BA |
| O-4 | S2 | the 2 GB rule (Q-09) uses the unpacked size from the list, T13 shown at that size | none |

**Q-D1 (closed 2026-12-14): A.** Words of the stakeholder: "theo khuyến nghị A, duyệt hết". (1) Cancel of an unpack of 2 GB or more asks first (S4), below 2 GB it does not. (2) Leftovers removed at the next start are silent (log line only). Layouts approved: unpack card with bar, inline ask-once list. O-2 (auto-name "{name} (2)") was not put to the stakeholder and is **out of the build scope**; the BA decides. Build REQ-WIZA-17 as written.

## 11. Screenshot review (before / after against the mockup)
Update 2026-12-23 (DOCREF-DSPEC-1): the sentence that follows dates from before the build; the wizard UI of step 5a is built (a51f417, shown since 9eec646, both 2026-12-14; the Designer's rulings on its review are in section 8b), but `real/` in this folder is still empty and no before/after review is recorded here.

Not done: nothing is built, so there are no real screenshots yet (`real/` is empty). The Tester or the Designer will compare `real/*.png` made by `node scripts/ui-shots.mjs --item WIZ-ARCHIVE` with the mockup and record differences here. The mockup was checked by eye for frames A4 to A6 only.

## 12. How it is checked
Each VW row above is one check, referenced as `VW<n> <state>`. States S1, S9 and S12 are reachable in the mock backend only if the Engineer adds mock archive fixtures (a mock `inspectArchive` that returns each outcome); the real-file checks (space, cancel in 5 s, no folder left) are the Tester's with fixtures per SPEC-WIZA section 8.
