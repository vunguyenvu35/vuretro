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

## Run 0 (engineer, 2026-12-28; handoff `docs/08-implementation/reports/engineer/2026-12-28-handoff-steam-starting-1-run-0-r1.md`)
- `steam/window.rs`: the rule and the log lines; `steam/window_macos.rs`: the list and the Dock check. `SteamAdapter::window_look(watch, procs, since, wanted, off_screen_counts)` answers `WindowSeen { there, helper, update, odd }`. Nothing in the app calls it yet: run 2 does, with one `WindowWatch` per opening and the same `procs` as its other checks.
- One start in the test prefix (r3.1 copy, signed in, busy Mac): helper process seen at 37.9 s, main window (1152 x 721) and a second one (630 x 397) at 77.1 s, both of the helper, layer 0, on screen. No window of `steam.exe` was seen.
- **For the TA before run 1:** the helper has a hidden 500 x 500 window from 46.9 s, on layer 0, 30 s before Steam's window. It fits the size, so the line "Yes, not on screen" is true as soon as the helper is a Dock app for 1 s. Five other Mac processes and Wine's explorer have the same one, so it is not Steam's. Proposal: a hidden window of exactly 500 x 500 never counts. Not built: it changes the design.
- The 30 s rule for an unreadable list would have ended the card at about 68 s, 9 s before the window.
- Open for the TA: does an odd window count on another layer than 0? The rule's first line says no (built so), its table "another size, layer or owner" says yes.
- Cost of a look without the process list: median 4.3 ms, slowest 133 ms on a busy Mac (budget 10 ms).

## Commands and results
- `sh docs/03-design/STEAM-STARTING-1/render-mockup.sh`: headless Chrome, board.png looked at.

## Do not read again
- STEAM-1 screen spec, except 2.3, 2.7, 2.8, 4.3, 4.4 and 6.

## Left to do
- The backlog row: PM.
- ta: the two points of run 0 above.
- Engineer: runs 1 to 5 of design section 8.
- Engineer, then Tester: after the design; slice A of DEF-034 merges first.
