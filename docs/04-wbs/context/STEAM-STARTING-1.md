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
- The helper has a hidden 500 x 500 window from 46.9 s, as other Mac apps do. The TA ruled on this and the limits: design section 2.1 (W1 to W4). W1 is built.

## Run 2 (engineer, 2026-12-28; handoff `docs/08-implementation/reports/engineer/2026-12-28-handoff-steam-starting-1-run-2-r1.md`)
- Adapter: `open_started`, `uninstall_started`, `launch_started`, `window_look`, `steam_alive`, `steam_there`, `log_path` (`steam/mod.rs`; the looks are in `steam/window.rs`, `look_for_opening`).
- Core: `App::on_steam_news(tell)` is called on the pressing thread at the press, before Steam is asked, and at every later change by a press, Play, quit, Remove Steam or `steam_sign_shown`. `steam_news()` gives the status when the page was not told it yet. `steam_tick` = `steam_watched_look` (can take seconds) + `steam_news_of`, which looks again when any status was numbered since.
- Shell: `commands/steam.rs`: `publish` is the only sender of `steam-state` (one lock over make and send); `watch_openings` is the one thread, at least 100 ms between looks; `steam_sign_shown({sign, id})`; `logShown` is filled in answers and events.
- A look with the process list took 32 and 44 ms (median, debug build, load 56 and 70), so by W4 the list is read every 2 s while Steam runs. Without Steam it is read at every look, so that a restart of 9 s does not look like 10 s.
- src-tauri without `ui/dist`: `TAURI_CONFIG='{"build":{"frontendDist":"<folder with an index.html>"}}'`.

## Joined (engineer, 2026-12-28; handoff `docs/08-implementation/reports/engineer/2026-12-28-handoff-steam-starting-1-joined.md`)
- `ui/src/lib/steamOpening.contract.json`: what the real `App` and shell say in every stage. `src-tauri/src/commands/steam_contract.rs` makes and checks it (`VURETRO_WRITE_CONTRACT=1` writes it), `steamOpening.contract.test.js` feeds it to the page.
- A look that panics counts as an unreadable list (`WindowLook::FAILED`). A cold start whose opening is already over begins a new one, unless vuretro closed Steam meanwhile.
- `scripts/ui-shots.mjs` takes the page from `ui/dist`: run `npm run build` first.

## Commands and results
- `sh docs/03-design/STEAM-STARTING-1/render-mockup.sh`: headless Chrome, board.png looked at.

## Do not read again
- STEAM-1 screen spec, except 2.3, 2.7, 2.8, 4.3, 4.4 and 6.

## Left to do
- The backlog row: PM.
- ta: check INTERFACE-SPEC 2.8 and the rulings for T6 and T8 (handoff of the joined item, section 4); figure 1 of that document still says 115 commands. ba: check REQ-STEAMSTART-09.
- A try of the whole in the app, with the real Steam.
- Engineer, then Tester: after the design; slice A of DEF-034 merges first.
