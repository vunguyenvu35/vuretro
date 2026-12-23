---
id: SCREEN-BASE-RETRY
status: built (merged to main in fb41290 on 2026-12-15, Tester PASS r2 on 9ea4864); behaviour decided in CD-024; approval of this screen spec not recorded; the item is not Done (real launch pending, backlog BASE-RETRY); status set under DOCREF-DSPEC-1, 2026-12-23
date: 2026-12-15
author-role: designer
sources: docs/03-design/BASE-RETRY/tech-design.md (TA; sections 3.1, 5.1, Linux note; follow-up of 2026-12-15); docs/01-business-analysis/spec/base-runtimes-retry.md (REQ-BASE-03, -04, -08, scenarios 1-9); docs/06-governance/decisions/CD-024.md (Q-02 menu item, Q-04 non-blocking notice); real components read: ui/src/lib/gameMenu.js, ui/src/components/ContextMenu.svelte, ui/src/components/DownloadBanner.svelte, ui/src/components/Toasts.svelte, ui/src/lib/launchcard.js (+ launchcard.test.js line 72), ui/src/lib/ui.svelte.js, ui/src/app.css tokens; docs/03-design/UI-LAUNCHCARD/screen-spec.md. No reference product used.
links: BASE-RETRY, BASE-CABEXTRACT (docs/04-wbs/backlog.md), SPEC-BASE-RETRY, CD-024; no mockup (text, one menu row and one card variant built only from existing components; no screenshots taken)
---
Role: designer

# Screen spec: BASE-RETRY the retry item, the failure notice and the setup text

No new screen. Three small changes to existing parts: one row in the game's menu, one variant of the setup card, one changed footnote. Dark theme only (the app has no light theme, UI.md). No mockup PNG: every part is an existing component with existing tokens, and the numbers are in sections 6 and 7. Nothing was rendered or measured; the Tester takes `real/` shots after the build.

## 1. Purpose
When the Windows components of a game (fonts, runtimes) could not be added, the person is told once, in plain words, why, and has one obvious, always-findable way to try again. The setup card never promises something that may not be true. Nothing to configure.

## 2. The menu item "Retry Windows components"

Where: `ui/src/lib/gameMenu.js`, function `wineTools(g, a)`, the group of a Windows game (system `windows`), directly after "Program and Windows settings…" and before the "Wine tools" flyout. Both menus share it (Library right-click and Home "…"), so one change serves both; the action is a new callback `a.pcRetryBase(g)` (name is the Engineer's).

| Property | Value |
|---|---|
| Label (exact) | `Retry Windows components` (no ellipsis: it asks for no further input and needs no confirmation) |
| Hint (`kbd`) | none |
| Visible | only for a Windows game whose base step has a recorded failure. Hidden (not greyed) otherwise: a greyed item that can never be used is clutter, and a game without a failure has nothing to retry |
| Disabled | while that game is being set up or is running (its wineserver would be stopped under it). Same `disabled` look as "Play (unavailable)": text `--faint`, no hover fill. Re-enabled when it ends |
| Danger style | none (it touches no files or saves) |
| Confirmation box | none |

What happens on choosing it (decided after the TA's design, D5): it runs at once. The menu closes and the UI calls `retry_pc_base(path)`. The backend sends the same `pc-preparing` / `pc-prepared` events as a launch, so the normal setup card appears with the footnote S4 (section 4) and the game is not started afterwards (the person asked to try again, not to play; Play stays as it was). No toast on success of the call. When it ends, the UI reads `pc_base_status(path)`: still failed gives the notice of section 3, nothing failed gives no notice and the menu item disappears. This replaces my earlier "next launch" choice: the TA's backend can run it at once, the card is the immediate feedback, and no "marked for retry" state exists. The command is refused while a game runs or is being prepared (`PC_BUSY`); the item is already disabled in those states, so the refusal is only a race. If it happens, one error toast (existing `toast(text, 'error')`): `Close the game first, then try again.` Any other error from the command shows `String(e)` as the app does elsewhere.

Not added: no button on the game card or the details panel, no badge on the tile, no Settings entry. One place, the game's menu, where its neighbours already live. Discoverability comes from the notice (section 3), which names the item.

## 3. The failure notice

A variant of the existing setup card (`DownloadBanner.svelte`, class `banner prep`), not a toast and not a new component. Reason: the BA and CD-024 Q-04 say "on the launch card"; the card is already the place the person looks during setup, has the right width (350 px, UI-LAUNCHCARD) and the same `role="status"`, and a toast stack on Home sits in the Playing-banner slot (UI.md V105) where it could collide. The card is not blocking (no scrim, no focus trap, nothing steals focus; the game starts).

Behaviour. The card shows during setup as today. When setup ends with a recorded base failure, the card does not vanish with `pc-prepared`; it changes in place to the notice and stays. The Engineer needs a store field (for example `app.baseNotice = { reason }`), set from an event the backend sends with a reason KEY (`tool-download`, `tool-checksum`, `component`), never a log line. The UI maps the key to the strings below; a key it does not know falls back to the `component` text. The notice never shows tool output, a hash, a path or "going on without it".

Layout (top to bottom, same card box: left 20 px, bottom 20 px, width `min(350px, calc(100vw - 40px))`, padding 12 / 14, gap 8, radius 12, `--surface`, 1 px `--border`, same shadow):

```
+--------------------------------------------+
| (!) Some Windows components were not added  X |   title row 13 px / 600, `--text`; icon 18 px; X 24 px
| A helper tool could not be downloaded.        |   reason, 12 px, `--muted`
| Check your connection.                        |
| The game starts without them. To try again,   |   how-to, 12 px, `--muted`
| use "Retry Windows components" in the game's  |
| menu.                                         |
+--------------------------------------------+
```

No progress bar in the notice. The (!) icon is the warning triangle already drawn in `Toasts.svelte` (inline SVG, 18 px), coloured `--accent` (existing token; amber means "attention", and the shape carries the meaning, so colour is never the only signal). X is the Toasts' `.x` button (24 x 24, `aria-label="Dismiss"`).

Reasons. The UI reads `pc_base_status(path)` -> `{ failed: [{ verb, cause }], log }` and maps each backend `cause` to a UI reason key, then to one reason line (the title and how-to are the same in all):
| Backend cause | UI key | Reason line (exact) | Platform |
|---|---|---|---|
| `tool-download` | `tool-download` | `A helper tool could not be downloaded. Check your connection.` | macOS only (only there is a tool fetched) |
| `tool-refused` | `tool-checksum` | `The helper tool we downloaded failed its safety check, so it was not used.` | macOS only |
| `timeout` | `timeout` | `A Windows component took too long and was stopped.` | all with a Wine step |
| `verb` | `component` | `A Windows component could not be added.` | all (this is the only cause on Linux) |
| unknown or missing | `component` | same as `verb` | |

Linux and Windows: no tool is pinned there, so the backend never sends `tool-download` or `tool-refused`, and a missing system cabextract on Linux arrives as `verb` and reads `A Windows component could not be added.` The words "downloaded", "helper tool" and "safety check" therefore never appear on Linux; Windows has no Wine step and no notice. The UI does not guess the platform: it only maps the cause, so the rule holds as long as the backend keeps that promise (criterion VW-BR-27 checks the mapping and VW-BR-28 the platform guard in a test with a Linux cause list). The detail for a Linux user is in the log on disk (the TA's log says why).

If several verbs failed with different causes, one reason line, by this priority: `tool-refused`, `tool-download`, `timeout`, `verb` (a tool problem explains the others).

When it goes away (any of): the person presses X (or Esc while focus is inside the card); 12 s after it appeared (the text is read, not acted on; longer than the 8 s error toast because it is three sentences); a new setup starts (the setup card replaces it); the person starts another game. It does not come back by itself for the same failure: the second launch after a failure shows no card (REQ-BASE-01, scenario 6). The lasting sign is the menu item of section 2, which stays while the failure is recorded. The timer pauses while the pointer is over the card or focus is inside it (same rule as the toasts' hover pause).

Several failures in one run (fonts and runtimes both): one notice, one reason line (priority above). When the notice is read: once after a setup run whose card was shown (launch or retry), never at app start and never on a launch that ran no base step, so the second launch after a failure shows nothing (scenario 6).

## 4. The setup progress text

Today (`DownloadBanner.svelte` line 15, test `launchcard.test.js` line 72, UI-LAUNCHCARD VW-LC-17): the footnote is always `The first time takes a few minutes; after that it starts at once.` It is shown before the outcome is known, so it can be false. The card cannot know the outcome in advance; so the rule is: the footnote never says anything about later starts. Later starts being quick is simply what happens and needs no sentence.

| Case | Footnote (exact) | Status line |
|---|---|---|
| Setup, no recorded failure (first launch or old game) | `The first time can take a few minutes.` | the mapped step (unchanged table, UI-LAUNCHCARD section 4) |
| Setup after "Retry Windows components", and the automatic try after an engine change (decided: both show S4; the sentence is true in both) | `Trying the Windows components again. This can take a few minutes.` | the mapped step (unchanged) |
| Failure | the notice of section 3 (no footnote) | none |

New status rows for `stepText` (`ui/src/lib/launchcard.js`), because the app now fetches the helper tool: inserted as the first row of `STEPS`, before `corefonts`:
| Raw line contains | Status string (exact) |
|---|---|
| `cabextract`, `helper tool` | `Getting a helper tool for Windows components` |

Reason for first position: the backend line may also contain "winetricks" or "fonts". The raw line is the backend's (the TA fixes it; it may be `Getting the helper tool (cabextract)`); the UI shows only the mapped string, so the word "cabextract" never reaches the person. The retry case from the menu is signalled by a `retrying` store flag set by the menu action and cleared on `pc-prepared` (the events are the same as a launch). The automatic engine-change try happens inside a launch, so the UI cannot see it from the events; the backend needs to tell the page (an extra field on the prepare event, or a raw line the UI maps), the TA/Engineer choose; until then that try shows S3, which is not false but is less informative.

The guide (TROUBLESHOOTING.md line 47) uses the same words as sections 2 and 3 (the item name, the three reasons); the BA owns that file's text.

## 5. Every new or changed string (English, exact)
| # | Where | String |
|---|---|---|
| S1 | menu label | `Retry Windows components` |
| S2 | error toast when the retry is refused because a game runs or is being prepared (race only) | `Close the game first, then try again.` |
| S3 | setup footnote, normal | `The first time can take a few minutes.` (replaces the old sentence) |
| S4 | setup footnote, retry | `Trying the Windows components again. This can take a few minutes.` |
| S5 | status line | `Getting a helper tool for Windows components` |
| S6 | notice title | `Some Windows components were not added` |
| S7 | notice reason, `tool-download` | `A helper tool could not be downloaded. Check your connection.` |
| S8 | notice reason, `tool-checksum` | `The helper tool we downloaded failed its safety check, so it was not used.` |
| S9 | notice reason, `component` | `A Windows component could not be added.` |
| S10 | notice how-to | `The game starts without them. To try again, use "Retry Windows components" in the game's menu.` |
| S11 | notice close button | `Dismiss` (aria-label; same as Toasts) |
| S12 | notice reason, `timeout` | `A Windows component took too long and was stopped.` |

Removed string: `The first time takes a few minutes; after that it starts at once.` (also in `launchcard.test.js` line 72 and UI-LAUNCHCARD section 2 / VW-LC-17, which this item supersedes; Designer updates that spec line, the Engineer the test).

## 6. Reused components and tokens (no new colour, no new token, no new component file)
| Part | Reused from |
|---|---|
| Menu row, hover, focus, disabled, separator rules | `ContextMenu.svelte` (`button`, `:disabled` = `--faint`; Home's 56u / 24u row for the Home menu) |
| Menu data | `gameMenu.js` `wineTools` |
| Card box, width, position, text styles, wrapping rules | `DownloadBanner.svelte` `.banner.prep` (UI-LAUNCHCARD section 6) |
| Warning icon, close button | `Toasts.svelte` (error triangle SVG, `.x`) |
| Toast S2 (race only) | `toast()` in `ui.svelte.js` |
| Colours | `--surface`, `--border`, `--text`, `--muted`, `--accent`, `--faint` |

## 7. Keyboard, focus, pointer
- Menu: unchanged (arrows, Enter, Esc; Home menu supports the pad; first enabled item takes the focus on open). The new row is a normal `menuitem` in the same order, so no focus-order change except one more stop.
- Notice: it does not take focus when it appears (non-blocking). It is reachable by Tab (the X is a normal button, focus ring as the Toasts' `.x`). Esc closes it only when focus is inside it. `role="status"`, `aria-live="polite"` (not `alert`: nothing is broken, the game starts).
- Pointer: hover on X as `.toast .x:hover`. The card itself has no click action.
- Gamepad: Home is the pad surface; its menu item works with A. The notice has no pad action; it times out (12 s). Not verified on a pad.
- Reduced motion: the notice has no animation of its own (no slide); it appears and disappears at once.

## 8. Empty, error and long-content cases
- No failure recorded: no menu item, no notice, footnote S3. Nothing else changes (REQ-BASE-05).
- Narrow window 300 px: card width 260 px, text wraps (rules of UI-LAUNCHCARD section 6), no horizontal scroll, X stays inside the card.
- A very long game title is never shown on the card (the notice does not name the game, to stay short); the menu title row keeps its own ellipsis.
- Several games: only the newest notice is shown (one card).
- Offline retry: the notice shows again with S7, the item stays visible.

## 9. Measurable criteria (Tester; VW-BR = visual, headless; viewport 1280 x 800 unless said)
Card outer width 350 px, inner 320 px (350 - 2 x 14 - 2 x 1).

| ID | Element | Property | Expected | Tolerance |
|---|---|---|---|---|
| VW-BR-1 | menu of a Windows game with a recorded failure | order of `menuitem` labels | `Retry Windows components` is directly after `Program and Windows settings…` and before `Wine tools` | exact |
| VW-BR-2 | menu of a Windows game with no failure | presence of the item | absent from the DOM | exact |
| VW-BR-3 | menu of a console game with a failure flag set (guard) | presence | absent | exact |
| VW-BR-4 | the row, Library menu | height, padding, font size | same as its neighbours: padding 7 / 10 px, font 13 px, row height equal to "Program and Windows settings…" | +/- 1 px |
| VW-BR-5 | the row, Home menu (viewport 1920 x 1080) | height, font | 56 px, 24 px (`--u` = 1) | +/- 1 px |
| VW-BR-6 | the row while the game is setting up or running | `disabled`, text colour | `disabled` true; colour `--faint` (#737b94); no hover fill on hover | exact |
| VW-BR-7 | the row, hover and keyboard focus | background | `--accent` at 16 % over the menu surface (same as neighbours) | computed, +/- 2 % |
| VW-BR-8 | choose the row (backend faked) | calls and UI | `retry_pc_base` called once with the game path; the menu is closed; no success toast; the setup card appears with footnote S4; the game is not started | exact |
| VW-BR-8b | `retry_pc_base` answers `PC_BUSY` (faked) | toast | error toast with exactly S2; no card | exact |
| VW-BR-9 | notice card, each cause `tool-download`, `tool-refused`, `timeout`, `verb` | text content | title S6, reason line S7 / S8 / S12 / S9 respectively, how-to S10, nothing else (no `sha`, no 64-hex run, no `cabextract`, no `going on without it`, no path) | exact |
| VW-BR-10 | notice card box | left, bottom gap to viewport | 20 / 20 px | +/- 1 |
| VW-BR-11 | notice card box | outer width at 1280 and at 300 px viewport | 350 px; 260 px | +/- 1 |
| VW-BR-12 | notice card, every text element | `scrollWidth - clientWidth`; descendant right edge minus card inner right edge | 0; at most 0 | 0 |
| VW-BR-13 | notice title row | icon box, X box | icon 18 x 18 px; X 24 x 24 px; X right edge at the card's inner right edge; icon left edge at the card's inner left edge; title text and X vertically centred to the title row | +/- 1 px |
| VW-BR-14 | notice | spacing | gap between title row, reason, how-to = 8 px | +/- 1 |
| VW-BR-15 | notice | attributes | `role=status`, `aria-live=polite`; X has `aria-label=Dismiss`; no `role=alert`, no `aria-modal`; `document.activeElement` unchanged when it appears | exact |
| VW-BR-16 | notice | contrast, `--muted` text and `--text` title over `--surface`; icon `--accent` over `--surface` | ratio | text at least 4.5:1; icon at least 3:1 (computed, 0 below) |
| VW-BR-17 | notice | dismissal | click X removes it; Esc with focus inside removes it; it is removed 12 s after appearing (fake clock); with the pointer over it the timer does not run out; a new setup removes it | 12 s, +/- 0.5 s |
| VW-BR-18 | notice | colour not alone | the warning triangle shape is present beside the title | exact |
| VW-BR-19 | notice | blocking | no scrim element, no `pointer-events` block on the page, a click on the Library behind it works | exact |
| VW-BR-20 | setup card, normal case | footnote | exactly S3, as its own element; the whole card contains no `at once` and no `after that` | exact |
| VW-BR-21 | setup card, retry case | footnote | exactly S4 | exact |
| VW-BR-22 | `stepText` | feed `Getting the helper tool (cabextract)` and `cabextract` with `winetricks` in the line | `Getting a helper tool for Windows components`; no `cabextract` in the card text | exact |
| VW-BR-23 | `stepText` | feed `Installing corefonts (winetricks)` (regression) | `Installing fonts` | exact |
| VW-BR-24 | setup card, normal and notice | card position and size at the moment of change (setup to notice) | the card box does not jump: left / bottom unchanged, width unchanged | 0 / 0 / +/- 1 |
| VW-BR-25 | reduced motion | notice | no animation or transition on the card; the bar is absent in the notice | exact |
| VW-BR-27 | cause mapping, pure function | input to output | `tool-download` gives S7; `tool-refused` gives S8; `timeout` gives S12; `verb` gives S9; unknown, empty or missing gives S9; mixed `[verb, tool-refused]` gives S8; `[verb, timeout]` gives S12 | exact |
| VW-BR-28 | notice fed only with `verb` causes (the Linux case) | text | contains none of `downloaded`, `helper tool`, `safety check` | exact |
| VW-BR-29 | menu item after a retry ends with an empty `failed` list | presence | the item is gone from the next menu; no notice shown | exact |
| VW-BR-30 | launch that ran no base step with a failure still recorded | notice | not shown | exact |
| VW-BR-31 | `stepText` (unit test in `launchcard.test.js`) | feed exactly `Skipping the Windows components` | `Getting things ready` (row 7, generic); I checked by hand that the lowercase line contains none of the keys of my new row, nor of rows 1 to 6 (`fonts`, `runtimes`, `vcrun`, `winetricks`, `making the windows of the game`, `getting the`, `running`, `starting`, ...) | exact |
| VW-BR-32 | setup card DOM, any feed of raw lines (the lines of the base step, `Skipping the Windows components`, a line with a path, a hash, `cabextract`, a 200-char line) | card text | contains only strings of the table in UI-LAUNCHCARD section 4, S5, S3, S4, or the notice strings S6 to S12; never the raw line | exact |
| VW-BR-26 | Home at 1920 x 1080 with the notice visible | overlap | the card does not cover the Play button or the progress panel hit-boxes (gap at least 8 px) OR the card is placed where UI-LAUNCHCARD puts the setup card today; any overlap is a defect to report, not a pass | measured |

Raw lines, confirmed: the only text the UI renders from the backend is (1) the output of `stepText`, whose result is always one of a fixed set of strings (the table of UI-LAUNCHCARD section 4, S5 and the generic `Getting things ready`), and (2) the notice, built from the `cause` code, never from a line. `app.preparing` keeps the raw line but nothing renders it. The line `Skipping the Windows components` carries no keyword, so it shows as `Getting things ready`; the person learns the outcome from the notice (section 3) when the run ends, not from this line. Mapping it to a dedicated status string was considered and rejected: the line only exists on the failure path, whose words belong to the notice. Pinned by VW-BR-31 and VW-BR-32. Caveat: the match is by substring, so a future backend line that happens to contain a key (for example "starting") would be mapped to that row; the TA must keep new base-step lines free of the keys, and VW-BR-31 fails if this line ever gains one.

## 10. Open points and not verified
- Not rendered, not measured; no screenshot. Contrast values are computed from the token hexes in `app.css` only on paper; `--accent` over `--surface` is about 9:1 by my estimate, not computed.
- Where the existing setup card sits on Home (it is `position: fixed; left: 20px; bottom: 20px`, while Home's Play button and "…" are at the bottom left at 5 % margins): I did not check whether they overlap today. VW-BR-26 makes the Tester measure it; if it overlaps, that is an existing UI-LAUNCHCARD defect for the PM to log.
- The notice appears while a Wine game window is opening in front of the app; the person may not see it. The menu item is the lasting trace. Unverified on a real launch of BlazBlue.
- The 12 s timeout, "stays until X" alternatives and the amber icon are my choices; small and within CD-024 Q-04, so no decision request. Tell me if the PM disagrees.
- Needs the TA/Engineer: (a) a backend event with the reason key; (b) a per-game flag saying a failure is recorded, to show or hide the menu item; (c) the retry flag for S4; (d) the automatic engine-change try shows S4 (decided with the PM's follow-up); the page needs a signal for it, see section 4; (e) a way to know that this run actually ran a base step (for VW-BR-30), since the notice must not repeat on later launches.
- Platforms: no run on Linux or Windows; the Linux mapping is from the TA's text only.
- Contradiction to settle: UI-LAUNCHCARD's footnote (and its test) is replaced by S3; I updated nothing there yet except by note here. I will mark UI-LAUNCHCARD section 2 and VW-LC-17 as superseded when the PM confirms.
