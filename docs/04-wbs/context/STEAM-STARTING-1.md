---
id: CONTEXT-STEAM-STARTING-1
status: draft
date: 2026-12-28
author-role: designer
sources: docs/03-design/STEAM-STARTING-1/screen-spec.md
links: docs/04-wbs/backlog.md (STEAM-STARTING-1, DEF-034)
---
Context note of STEAM-STARTING-1 (process.md, PRO-37). At most 80 lines: shorten or drop what is no longer needed. Facts with their place, no conclusions about PASS.

## Read, and what it says (designer, 2026-12-28, code at dae0428)
- `ui/src/lib/steam.svelte.js` `openSteam`: toast T1 only after `open_steam` has answered, 4.2 s; T10 on failure. `RUNNING` states give no toast.
- `ui/src/lib/steam.js` `rowLabel`: "Open Steam" for every state after setup. The row is in `Sidebar.svelte` (Add games "…" menu); a Steam game's menu row is in `gameMenu.js`.
- `SteamWaitCard.svelte`: Play's card, left 20 / bottom 20, 350 wide; it covers Add games and "…". On Home the slot above Play. Its 1 s delay is `WAIT_DELAY_MS`.
- `DownloadBanner.svelte`: the notice that goes after 12 s and stops counting under the pointer or the focus; pattern for notice B.
- `QuickExitCard.svelte`: message card with Open Steam and log rows; `covered` hides it on Home; used for the failure.
- `App.svelte:85`: sidebar width = `SIDEBAR_RAIL` or `app.sidebarW`. Smallest app window 1000 x 640.
- `crates/library/src/adapters/steam/setup.rs`: setup's "window process is up" means `steam.exe` and `steamwebhelper.exe` run. That is a process check, not a window.
- `crates/library/src/adapters/steam/command.rs:59`: `steamwebhelper.exe` shows Steam's windows. No `CGWindowList` use in the Rust code.
- DEF-034 (branch defect/DEF-034): `stockEngine` none / leftover / other; one start at a time; up to 10 s more.

## Findings and decisions (designer)
- One place for A (opening) and B (notice), beside the sidebar; A first, then B. Spec sections 2 and 6.
- B's time runs only while vuretro is in front, because Steam's window has just covered it.
- B1 or B2 by "is a game open now", not by the button used: the BA adjusts REQ-STEAMPATCH-38 and AC-25.
- T1 is replaced; T10 for Open Steam and Uninstall becomes the message card; T2 only when Steam already ran.

## Findings and decisions (ta, 2026-12-28; `tech-design.md`, ADR-013 Proposed)
- Steam's window = layer 0, at least 480 x 300, owned by `steamwebhelper.exe` of the prefix; the update window is `steam.exe`'s (inference). Owner and sizes are confirmed in run 0 on the user's Mac, before the screens are built.
- The backend owns every limit; its clock does not count sleep. The 300 s stand still while the update window shows; F2 at the latest 900 s after the press.
- Fields `opening`, `openEnd`, `engineNotice`, command `steam_sign_shown`. B1/B2 by "is a game open now": agreed; BA lines in design section 9.
- Needed from DEF-034 slice A: design section 6. `client.rs` `start` detaches a cold Uninstall start: it has to be followed.
- `PlayOps::prefix_seen` counts any tied process: a leftover that cannot be ended would keep Play waiting up to 210 s. For the Engineer of DEF-034.

## Approval and alignment (designer, 2026-12-28)
- The user approved the look and option A: "Duyệt, hiện suốt" (relayed). Screen spec = approved, aligned with 1b53349 in the lines marked "(TD)", new VSS-26 to 29.
- Not set up / setup running give the existing T13, T4, T5d. Today `openSteam` gives T10 for both, which wrongly advises removing Steam.
- B goes when Steam was gone for 10 s, not at once: a shorter gap is a restart (VSS-20 changed).
- Open for the ta: design section 4 watches Steam for only 15 s after B is drawn; B can stay longer behind another app. Watch while B is drawn.

## Requirements (ba, 2026-12-28; `docs/01-business-analysis/spec/steam-starting.md`, approved)
- The user, "Duyệt, hiện suốt" (relayed): the screens. ADR-013 was accepted separately the same day. The spec: "Duyệt", same day (its D-03), except the 900 s case with an unreadable window list, which the user was not told.
- REQ-STEAMSTART-01..11, AC-ST-01..13, AC-ST-A1..A3. Q-02 to Q-04 closed (ta): 15 min in all; the 30 s rule also for an odd window on screen; its end is `unknown`.

## To apply in `docs/01-business-analysis/spec/steam-engine-patch.md` section 15 after DEF-034 slice A is merged (ba)
Not applied anywhere yet. Each item replaces the whole line or lines named.
1. REQ-STEAMPATCH-38, the bullet "It shows once per Steam run…":
   `  - It shows once per Steam run, whichever way vuretro started Steam: Open Steam, Uninstall in Steam or Play. After Open Steam and Uninstall in Steam it comes when the card "Opening Steam…" has gone without a failure (REQ-STEAMSTART-04, -07). After Play it comes when Play's own card has gone. It is not shown again after a reload of the page. A start that failed gives no notice; if Steam's window still comes later, the notice follows then. It goes when Steam has been gone for 10 s. How long it stays and what goes before it: STEAM-STARTING-1 screen spec, sections 5 and 6.`
2. REQ-STEAMPATCH-38, the bullet "Second sentence…" and its two sub-bullets:
   `  - Second sentence, only when something still running prevented the copy. It is chosen by whether a game is open in vuretro **now**, not by the button that was used, and it changes if that changes while the notice shows (screens approved 2026-12-28, "Duyệt, hiện suốt"):`
   `    - no game open: **"To bring the fix back, quit and reopen Vuretro, then open Steam."**`
   `    - a game open: **"To bring the fix back, finish your game, then quit and reopen Vuretro."** Quitting vuretro stops the running game, so the notice must not ask for it at once. A game started from Steam's own window is not known to vuretro, so the first sentence may show then.`
3. REQ-STEAMPATCH-38, in the last bullet, "This limit was not in the summary they approved; the PM reports it to them (Q-25)." becomes:
   `The stakeholder was told of this limit on 2026-12-28 and has not answered (Q-25).`
4. AC-25, the whole line:
   `- **AC-25** (approved 2026-12-28, with slice B; the choice of the sentence and the reload added with STEAM-STARTING-1; covers REQ-STEAMPATCH-38, automated): Given a cold start by Open Steam, by Uninstall in Steam and by Play (one run each), When Steam runs without the fix, Then each reason gives the first sentence once per Steam run, after the opening card or Play's card has gone, and not again after a page reload. Only "something still running" gives the second sentence: the first form with no game open, the second form with a game open, also when that changes while the notice shows. The next Steam run without the fix gives it again. The override, a start on the copy, a failed start, a hand-off to a running Steam and a Steam found running when vuretro starts give nothing. VSS-17 to VSS-20 of STEAM-STARTING-1.`
5. Section 15.4, second table, the row "Sections 9 and 14.6…":
   `| Sections 9 and 14.6, no IPC field is added | the Steam status gets the field for this notice (`engineNotice`), together with those for the opening card and one command | ADR-013 |`
6. Section 15.5, the last sentence:
   `The notice (slice B) needs the field `engineNotice` in the Steam status and the command that reports it as shown (ADR-013).`
7. Section 15.6, Q-24, the last sentence: `The sign that Steam is still starting is STEAM-STARTING-1 (steam-starting.md).`
8. Section 15.6, Q-25, the last cell:
   `**Not answered.** On 2026-12-28 the stakeholder was told that we recommend accepting it, and to say so if they disagree; they have not answered this point. Until they do: as REQ-STEAMPATCH-38, no notice until the next cold start without the fix`

## Commands and results
- `sh docs/03-design/STEAM-STARTING-1/render-mockup.sh`: headless Chrome, board.png looked at.
- No cargo, no npm; no app was started.

## Do not read again
- STEAM-1 screen spec, except 2.3, 2.7, 2.8, 4.3, 4.4 and 6.

## Left to do
- The backlog row: PM.
- ta: the watch of Steam while B is drawn, 5 min.
- The user: ADR-013. Engineer: runs 0 to 5 of design section 8, after slice A.
- ba: apply the replacement texts above after slice A is merged, 5 min.
- Engineer, then Tester: after the design; slice A of DEF-034 merges first.
