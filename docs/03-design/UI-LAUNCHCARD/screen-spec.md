---
id: SCREEN-UI-LAUNCHCARD-TEXT
status: built (merged to main in 3b41d24 on 2026-12-14, Tester PASS headless, 2 minor defects); approval of this screen spec not recorded (level 1 item); the footnote row is superseded by BASE-RETRY; status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-14
author-role: designer
sources: stakeholder screenshot of the BlazBlue first launch (2026-12-14); Domain-expert findings passed in the task; ui/src/components/DownloadBanner.svelte; crates/library/src/adapters/wine_installer.rs log lines. No reference product.
links: UI-LAUNCHCARD-TEXT and UI-LAUNCHCARD-FEEDBACK (docs/04-wbs/backlog.md); no mockup (text and CSS rules only; no screenshots taken)
---
# Screen spec: launch / setup card text (UI-LAUNCHCARD-TEXT)

## 1. Purpose
While a Windows game is prepared the first time, the card tells the player, in plain English, that setup is running and roughly what it is doing. It never shows tool output. Only item TEXT is in scope; the "second launch says close it" wording is UI-LAUNCHCARD-FEEDBACK (not selected).

## 2. What the card shows (top to bottom)
| Row | Content | Rule |
|---|---|---|
| Title | `Setting the game up…` (unchanged) | bold, 1 line, wraps if narrow |
| Bar | indeterminate bar | see section 5 |
| Status line | one human string from the table in 4 | `aria-live="polite"`; replaced, never appended |
| Footnote | SUPERSEDED by BASE-RETRY (docs/03-design/BASE-RETRY/screen-spec.md section 4, draft): `The first time can take a few minutes.` Old text: `The first time takes a few minutes; after that it starts at once.` | static, no period joined to the status line (today `{app.preparing}. The first…` is one sentence; split into two elements) |

Nothing else: no percentage, no counter, no version, no path, no raw line.

## 3. Raw line
The raw `pc-preparing` line is not shown anywhere in the UI (there is no log view; only the store's `app.preparing` keeps it, and the card renders only the mapped string). For the stakeholder this is right: the line is tool output, not information they can act on. A diagnosis log (for support, when setup stalls) is a separate backlog suggestion for the TA to scope (for example, the backend writes `pc-preparing` lines to the existing log file); it is not specified here and not part of this item.

## 4. Mapping rule and exact strings
Case-insensitive substring match on the raw line, first match wins, in this order. No regex on versions or hashes is needed. The `Starting` plain string keeps hiding the card (unchanged).

| # | Raw line contains | Status string (exact) |
|---|---|---|
| 1 | `corefonts`, `fonts` | `Installing fonts` |
| 2 | `runtimes`, `vcrun`, `dotnet`, `d3dcompiler`, `xact`, `physx`, `directx` | `Installing Windows runtimes` |
| 3 | `winetricks` (incl. the banner `Using winetricks …`, and "Getting winetricks") | `Setting up Windows components for this game` |
| 4 | `Making the Windows of the game`, `Making a Windows to copy` | `Preparing a Windows for this game` |
| 5 | `renderer`, `DXMT`, `DXVK`, `D3DMetal`, `cnc-ddraw`, `Getting the` | `Getting the graphics parts` |
| 6 | `Running`, `Starting` (anything except the exact `Starting`) | `Starting the game` |
| 7 | anything else, empty, or a line over 200 chars | `Getting things ready` (generic) |

Order matters: rows 1 and 2 come before 3, because "Installing corefonts (winetricks)" contains "winetricks" but should read "Installing fonts". Hashes, "sha256sum", "WINEARCH", paths and version numbers can only reach row 3 or 7, so they are never echoed. Error lines ("Could not set up …") fall to row 7: the card shows the generic line; the error is the job of the failure path, not of this card.

Mapping home: the Engineer may implement it in the UI as a pure function (`stepText(line)`) with a unit test; see section 8 for the backend alternative.

## 5. Bar
Stays, because the wait is real and a fake percent would be dishonest.
- `role="progressbar"` with no `aria-valuenow`, `aria-valuemin` or `aria-valuemax` (indeterminate), `aria-label="Setting the game up"`.
- Track 6 px high, full card width (inside padding). The moving block is 35% of the track and slides across it (the existing `.busy` motion); it must stay inside the track (`overflow: hidden`).
- `prefers-reduced-motion: reduce`: no sliding; the block is replaced by a static, centred 35% block at 60% opacity (still visibly "not finished", not a full bar).
- The `role="status" aria-live="polite"` stays on the card wrapper; only the status line changes, so a screen reader hears the new step once, not the whole card.

## 6. Wrapping and clipping
- Width (ruled): keep today's compact card, outer width 350 px (the live CSS is `width: 320px` content-box + 2 x 14 px padding + 2 x 1 px border). The "about 640 px" in the backlog was an estimate from a retina screenshot and is wrong; the card is not widened. Reason: the other floating cards are the same size class (Playing banner `max-width: 360px`, toast `380px`, download-a-core card 350 px), and a 640 px card for a one-line status would be the largest thing on screen for the least information. The defect is the missing wrap, which wrapping fixes. On the setup card only: `width: min(350px, calc(100vw - 40px))` with `box-sizing: border-box` (left offset stays 20 px). Scope: `.banner.prep` only. The download-a-core card and the shared `.banner` rule are unchanged (the Engineer's `box-sizing` on shared `.banner`, which shrank that card from 350 to 320 px, is removed; no change to the other card). Consistent size is already given by both being 350 px.
- Every text element in the card: `min-width: 0; overflow-wrap: anywhere; word-break: normal`. No line cap on the status line or footnote (dropped: the strings are fixed and short, and wrapping is guaranteed, so a cap would only add an untested clip).
- No horizontal scrolling and no element wider than the card's content box.

## 7. Measurable criteria (Tester, headless viewport; VW = visual)
Card outer width 350 px; inner width W = 350 minus 2 × 14 px padding minus 2 × 1 px border = 320 px.

| ID | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| VW-LC-1 | status line, footnote, title | `scrollWidth - clientWidth` | 0 | 0 |
| VW-LC-2 | card at viewport 1280 px | `getBoundingClientRect().right` of every descendant minus card `right` (inner edge) | at most 0 | 0 |
| VW-LC-3 | setup card at viewport 1280 px, and at 300 px (narrow) | outer width (`getBoundingClientRect().width`) | 350 px at 1280; 260 px at 300 (300 - 2 × 20) | +/- 1 |
| VW-LC-3b | download-a-core card (unchanged) at 1280 px | outer width | 350 px (same as before this item) | +/- 1 |
| VW-LC-4 | same at 300 px | every descendant right edge | at most the card's inner right edge | 0 |
| VW-LC-5 | feed `pc-preparing` with the full banner `Using winetricks 20240105 - sha256sum: <64 hex> with wine-11.21 (Staging) and WINEARCH=win64.` | card text | equals `Setting up Windows components for this game`; contains no `sha256`, no 64-hex run, no `WINEARCH` | exact |
| VW-LC-6 | feed a 200-character unbreakable string (`"A" × 200`) | card text | equals `Getting things ready`; no overflow (VW-LC-1/2/4 hold) | exact |
| VW-LC-6b | force the status element to render a 200-char unbreakable string (component test with the mapped value overridden) | `overflow-wrap` computed | `anywhere`; the text wraps and stays inside (VW-LC-1/2/4) | exact |
| VW-LC-7 | feed `Installing corefonts (winetricks)` | status line | `Installing fonts` | exact |
| VW-LC-8 | feed `Adding the Windows runtimes the game needs` | status line | `Installing Windows runtimes` | exact |
| VW-LC-9 | feed `Starting` | card | not rendered (unchanged) | exact |
| VW-LC-10 | progressbar | attributes | `role=progressbar` present; `aria-valuenow` absent | exact |
| VW-LC-11 | wrapper | attributes | `role=status`, `aria-live=polite` | exact |
| VW-LC-12 | status line and footnote text colour (`--muted`) over `--surface`, light and dark | contrast ratio | at least 4.5:1 | computed, 0 below |
| VW-LC-13 | title (`--text`) over `--surface`, light and dark | contrast | at least 4.5:1 | 0 below |
| VW-LC-14 | bar block under `prefers-reduced-motion: reduce` | computed `animation-name` | `none` | exact |
| VW-LC-15 | bar block under normal motion | animation | present, duration 1.2 s | +/- 0.1 s |
| VW-LC-16 | gap card bottom to viewport bottom, card left to viewport left | px | 20 / 20 | +/- 1 |
| VW-LC-17 | footnote | text | exactly the sentence in section 2, as its own element, separate from the status line | exact |

Font sizes stay at the card's existing 13 px title and 12 px small text: this is a desktop window card, not a 10-foot screen (the 24 px rule applies to the TV mode). Not changed here.

## 8. For the TA and the Engineer (not an architecture decision)
The mapping above works on the raw English lines the installer already emits (`wine_installer.rs`: 2188 "Getting winetricks…", 2255 and 2269 "Installing … (winetricks)", 2266 "Adding the Windows runtimes the game needs", 1439/1420 "Making the Windows…", 753 "Getting the renderer…", 2075 "Running …"), plus the winetricks banner that the winetricks child process prints. It needs no backend change.

If the TA prefers the backend to own the text (more robust than substring matching, and the banner line could be dropped at the source), the backend should emit, per step, a stable key or exactly these strings on `pc-preparing`: `Setting up Windows components for this game`, `Installing fonts`, `Installing Windows runtimes`, `Preparing a Windows for this game`, `Getting the graphics parts`, `Starting the game`, and never forward winetricks stdout/stderr banner lines on this event (they go to the log only). The UI would then keep only the generic fallback and the wrapping rules. The raw lines stay in the log either way.

## 9. Open points and not verified
- Card width is settled in section 6 (350 px outer, not 640). Narrow case is a 300 px viewport.
- No screenshot or mockup was made; nothing was rendered; contrast values are not computed (the tokens are the existing ones). The "download a core" card (second block in the same file) is out of scope and must stay 350 px.
- Separate defect, not fixed here (for the PM to log as New): the "Playing ..." banner's second line ("Runs in wine (the Dock shows "wine"). ⌘⌥Q stops it from anywhere") is cut with an ellipsis at `max-width: 360px`; proposal: let that line wrap to two lines (no ellipsis, no clipping of the stop keys), because the stop shortcut is information the player needs.
- The 7 status strings and the order of the match table are the Designer's proposal; the stakeholder-visible wording is small and within the item's stated intent, so no decision request is raised. Tell the Designer if the PM disagrees.
