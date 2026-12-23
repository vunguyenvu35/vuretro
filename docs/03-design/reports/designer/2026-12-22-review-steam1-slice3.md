---
id: REVIEW-STEAM-1-slice3-r1
status: final (review complete; its must-fix F-1 went into the slice 3 r2 round, slice 3 passed (Tester r10) and merged to main in 35150c3 on 2026-12-23; status set from draft under DOCREF-DSPEC-1, 2026-12-23)
date: 2026-12-22
author-role: designer
sources: >
  docs/03-design/STEAM-1/screen-spec.md (main checkout; 2.7-2.9, 4.3, 4.4, 6, 7, 9.1); docs/03-design/STEAM-1/mockup/library-wait-signin.png, wait-cards.png,
  home-wait-signin.png, library-failed-signin.png, library-quickexit-steam.png;
  worktree .claude/worktrees/eng-steam3 at 6f8e497 (read only): handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice3.md,
  docs/03-design/STEAM-1/real/*.png (6 scenarios, 1280x800); ui/src/lib/steamPlay.js, quickExit.js, store.svelte.js (play, steamFailed, openSteamFromCard);
  ui/src/components/SteamWaitCard.svelte, QuickExitCard.svelte, DownloadBanner.svelte, App.svelte, Library.svelte (Continue card Resume);
  crates/core/src/service/steam_play.rs (busy paths); src-tauri/src/commands/steam_play.rs;
  docs/03-design/PLAY-LOCK-01/screen-spec.md; docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice2.md (rows 2, 4, 5);
  docs/05-quality/reports/tester/2026-12-22-testplan-steam1.md (D6).
  Re-made by the Designer from a `git archive 6f8e497` copy in the scratchpad (`npm run build`; `node scripts/ui-shots.mjs --item STEAM-1 --size <WxH> --out <scratchpad>`):
  library:steam-wait:w2, home:steam-wait, library:steam-failed, library:quick-exit:steam-game at 1280x800, 720x800, 1000x640; home:steam-wait at 1920x1080. All `ok`. Not kept in the repo.
links: STEAM-1; branch feature/STEAM-1-slice3-play; CD-029, CD-030
---
Role: designer

# Design review: STEAM-1 slice 3 (Play through Steam), r1

Not a PASS (only the Tester declares one). Verdict from the design side: **the wait card (W1-W3, Library and Home), the Play failure cards (PF1-PF5) and the Steam quick exit (QXS1/1b/1c with the Open Steam row) match the screen spec and the mockups.** One must-fix (a behaviour the pictures cannot show), four later findings, and one spec gap that I closed in the screen spec (`busy` strings, section 2 below).

## 1. Screenshot review (real vs mockup)
| # | Element | Mockup | Real (measured by ui-shots) | Verdict |
|---|---|---|---|---|
| R-1 | W1 card, Library | 350 wide, left 20 / bottom 20, title `Starting Steam…`, muted small text, only `Stop waiting` | the same; height about 137 (mockup 139) | matches |
| R-2 | W2 card, Library | 350 x 181, body in `--text-2`, `Open Steam` · `Stop waiting` right-aligned, 8 apart, 28 high | 350.0 x 181.0 at (20, 599) at 1280x800; the same at 720x800 and (20, 439) at 1000x640; shown 1010-1022 ms after Play | matches (VST-34, 35, 38, 41) |
| R-3 | W3 card, Library | title `Starting {title}…`, muted text, both buttons | the same | matches |
| R-4 | W2 on Home | 532 x 163.7 in the banner slot, Play `Starting…` | 532.0 x 163.7 at (64, 489.9) at 1280x800; 760 x 234 at 1920x1080; 532 x 163.7 at 1000x640; 380 x 117 at 720x800 (u 0.5). No overlap with Play, "…", the panel or the frame; Play `Starting…` disabled | matches. At 1000x640 the width is 532, not the mockup's 491.2, because the mock's progress panel has no thumbnail, so `--home-slot` is larger: correct; VST-42 restated to read `--home-slot` |
| R-5 | PF1 message card | 380 wide, bottom right, ⚠, title, body, Open Steam 10 under the body, no log row | 380.0 x 140.0; Open Steam 10 px under, 28 high; no log row | matches (VST-50, 52) |
| R-6 | Steam quick exit | QXS1 body, Open Steam, log row 10 under, path | identical anatomy; 380 x 248 (the title "Sample Steam Game closed right after it started" wraps to two lines; mockup 235 with a one-line title) | matches (VST-50, 51, 54) |
| R-7 | Library tile sub-line and details File row in the shots | `PC (Windows) · Steam`; no File row | `PC (Windows)`; File `steam:1245620` | not a slice 3 difference: the branch is cut at c0e7190, before slice 2, which brings both (SL1, F-1 of the slice 2 review) |
| R-8 | Continue card during the wait | not the waiting game | the waiting Steam game, with an enabled-looking `▶ Resume` | see F-1 (behaviour); the locked look itself is PLAY-LOCK-01's (Selected, not built) |
| R-9 | Motion | fade in 200 ms (section 6) | the wait card appears at once (the quick-exit card has its `qx-in` fade) | F-3 |
| R-10 | Home at 720x800 | not drawn | smallest text 10 px (20u at u 0.5) | the Home scale's existing floor, shared with the quick-exit card and Playing banner; not new here |

Code read against section 7: W1-W5, PF1-PF5, QXS1/1b/1c, T12, T13, L1-L3 equal the spec, curly apostrophes included. PF2's "The log below may say more." appears only with a log; PF4 keeps its log row without that sentence (as written). `noWindow` -> PF2, unknown kinds -> PF5, `cancelled` -> nothing. `DownloadBanner` leaves L1-L3 to the wait card (no "Starting the game" from `stepText`, VST-62c). Reduced motion: the bar is still, centred, 60 % (VST-49). The card takes no focus (`role="status"`, no `focus()` call).

## 2. Spec gap closed: `busy` (the Engineer's handoff 4, TA slice 2 row 2)
`play_steam_game` answers `busy` for three causes (setup claim, `playable` false, the playing slot taken), and `steam_uninstall_game` (slice 2) will answer `busy` for the game holding the slot. The spec had only T14 (setup). Written in the main checkout's screen spec (revision note 2026-12-22, sections 2.6, 2.8, 7, 9.1; no contract change, the page words it from its own state in the backend's order of checks):

| Id | When | String | Kind |
|---|---|---|---|
| T14 (unchanged) | Play `busy`, page Steam state `settingUp` | `Steam is being set up. Play {title} when the setup has finished.` | info |
| T14u (new) | Play `busy`, the game's `steam.playable` false in the page's list; also the fallback when no other cause is known (then the page reloads the library) | `Steam is updating {title}. Play it when the update has finished.` | info |
| T14b (new) | Play `busy`, another game open (`app.playing`) or another Play waiting for its answer | `Another game is open or starting. Close it, then play {title}.` | info |
| T5c (widened) | Uninstall `busy`, setup not running | `Close {title} first, then uninstall it in Steam.` | info |
| T5d (new) | Uninstall `busy`, page Steam state `settingUp` | `Steam is being set up. Uninstall {title} when the setup has finished.` | info |
| (label) | PF2, PF4, PF5 with a log | `Log` (SD20), never QX5 | — |

New criteria: VST-47b (Play busy routing), VST-47c (a second press on the waited game does nothing), VST-47d (another game's refusal leaves the card), VST-49b (fade), VST-52b (PF log label), VST-62g (Uninstall busy). Routing: Engineer 3 (Play: T14u, T14b, 47b-47d, 49b, 52b) and Engineer 2 (Uninstall: T5c/T5d, 62g).

## 3. Findings
| # | Severity | Spec | Finding | Who |
|---|---|---|---|---|
| F-1 | **must-fix** | 2.7 (new rule), 2.8; VST-47c, 47d | **A second Play on the game being waited for removes the wait card while the wait goes on.** `play()` (`store.svelte.js`) sets `app.steamWait` again (new `since`, so the card hides at once), the backend answers `busy` (slot taken), the page shows T14 "Steam is being set up…" (false) and the `finally` sets `app.steamWait = null`. The first press is still waiting for sign-in, but the card with the sign-in sentence and Stop waiting is gone, and nothing on screen says Steam is waiting. Reachable in the Library with a pointer or key today: the Continue card's `▶ Resume` (R-8; the waited game is often the Continue game), tile double-click, Enter, the details Play, the menu Play row (Home is guarded by `home.starting`). Found by reading code, not run (the mock does not answer `busy`). Fix to the spec as now written: a press on the waited game does nothing (no call, no toast); the card belongs to its own press, and another press's answer never clears it. | Engineer 3 |
| F-2 | later | 2.3 | `openSteamFromCard` shows T10 for every rejection, including `cancelled` (2.3: any kind but `cancelled`), and never shows T1 when Steam was not running. From the cards Steam is usually running, so the cost is low. At the merge with slice 1, the cards should use slice 1's one Open Steam handler (the menu row's), not a second copy. | Engineer 3 at the slice 1 merge |
| F-3 | later | 6 Motion; VST-49b | The wait card appears without the 200 ms opacity fade (the quick-exit card has it). One CSS rule. | Engineer 3 |
| F-4 | later (input to G-1 B3) | 2.7 W2 | The handoff says L2 may be sent while a saved login is still being restored (`ActiveUser` 0 for a few seconds). W2 then says "Steam’s window is open. Sign in there…", which is false for those seconds. Design preference: the card stays on W1 until the sign-in state is certain (a grace in the backend, the TA's numbers after G-1 B3); the 1 s card delay already hides anything under one second. No string change either way. | TA after G-1 |
| F-5 | later (note for PLAY-LOCK-01) | 2.7; PLAY-LOCK-01 (c) | PLAY-LOCK-01 (c) reads `Setting up…` while `app.preparing` is non-null for the path. L1-L3 arrive as `pc-preparing`, so a literal build of PLAY-LOCK-01 would show `Setting up…` on a Steam game's Play; STEAM-1 2.7 says `Starting…` for the whole wait. Whoever builds PLAY-LOCK-01 must treat L1-L3 as "starting", not "setting up" (`isSteamLine`). | PM to attach to PLAY-LOCK-01 |

## 4. Ruling for the Tester on 12.3 / D6 (not a decision; the BA owns it)
The as-built page follows 2.9 as written: for a `steam:` key, `cardText` uses QXS1/1b/1c for every `cause` (no OnlineFix or Steam-client wording). From the design side, test VST-54 as written (every `cause` value, including `onlineFix` and `steamClient`, gives QXS1 by `runSecs`; none of the excluded phrases). 12.3 stays open for the BA; if the BA asks for the OnlineFix files to be named, only the QXS1 body changes (the files sentence of QX3 without its last two sentences), and VST-54 changes with it. It is not a reason to hold the PASS of slice 3.

## 5. What I could not judge
- W2b: not built (reserved, no line sends it), as the spec allows.
- PF2-PF5, T12-T14 and QXS1b/1c rendered: only PF1 and QXS1 (n = 4) have a picture; the rest checked in code and the Engineer's unit tests.
- Rail sidebar, hover and keyboard focus on the card buttons, pad, screen reader, reduced motion rendered: not run by me.
- F-1 by code reading only (no `busy` mock).
- Nothing against Steam or Wine (G-1 open: B0, B2, B3, B4).

## 6. Spec and UI.md follow-up (done, not committed)
- `docs/03-design/STEAM-1/screen-spec.md`: revision note 2026-12-22 (slice 3), 2.6 Uninstall answers, 2.7 second-press rule, 2.8 busy routing and PF log label, section 7 (T5c widened, T5d, T14 restated, T14u, T14b, PF label), 9 (behaviour checks), 9.1 (VST-42 restated; VST-47b, 47c, 47d, 49b, 52b, 62g), section 11 slice 3 table.
- `docs/03-design/UI.md`: the Steam paragraph gains the second-press rule and the busy wording; check count updated.
