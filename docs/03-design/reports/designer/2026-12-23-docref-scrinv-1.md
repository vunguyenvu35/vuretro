Role: designer

---
id: REPORT-DESIGNER-2026-12-23-DOCREF-SCRINV-1
status: done (awaiting the PM's merge)
date: 2026-12-23
author-role: designer
sources: ui/src at main b64f839 (App.svelte, components/SteamDialog.svelte, SteamWaitCard.svelte, QuickExitCard.svelte, DownloadBanner.svelte, PlayingBanner.svelte, Sidebar.svelte, Storage.svelte, Library.svelte, Home.svelte; lib/gameMenu.js, steam.js, steam.svelte.js, steamGames.js, steamPlay.js, quickExit.js, baseRetry.js, store.svelte.js), read only; git log of main (merges 8ceb5d5, 5e3f3fc, 35150c3, 8cb013c, fb41290, 3f1665f, e34f434); docs/03-design/reports/designer/2026-12-23-reference-ch5-design.md (#8, #9, #10, 5.5); docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md (X-01); docs/04-wbs/backlog.md (DOCREF-SCRINV-1, DEF-SCRINV-01); screen specs STEAM-1, PC-QUICKEXIT-1, BASE-RETRY, PLAY-LOCK-01, UI-LAUNCHCARD. No reference product.
links: docs/03-design/SCREEN-INVENTORY.md, docs/assets/diagrams/screen-map-play.mjs, docs/04-wbs/backlog.md (DOCREF-SCRINV-1, DEF-SCRINV-01)
---

# DOCREF-SCRINV-1: screen inventory refresh

Facts and status only; no design decision was made.

## 1. What was added (code evidence)

Recount: `find ui/src -name '*.svelte'` gives 47 files (44 on 2026-12-15). Places: 37 to 42.

| New id | Place | Evidence in the code | Item, merge | Spec |
|---|---|---|---|---|
| DL-08 | Steam setup dialog | `components/SteamDialog.svelte`, mounted in `App.svelte` with `phase={steam.open ? steam.phase : null}`; phases intro, working, signin, ready, failed (`lib/steam.svelte.js`); opened by `steamRow()` from the Add games "…" menu | STEAM-1 slice 1, 8ceb5d5 | STEAM-1 2.1-2.3 |
| OV-11 | Windows setup card | `DownloadBanner.svelte` first block (`app.preparing`, not "Starting", not a Steam line). Built before 2026-12-15 but missed by the first count; the old OV-07 row wrongly gave its status line to the Playing banner | UI-LAUNCHCARD; footnotes from BASE-RETRY | UI-LAUNCHCARD; BASE-RETRY 4 |
| OV-12 | Windows components notice | `DownloadBanner.svelte` second block (`app.baseNotice`, set in `onPrepared` of `store.svelte.js`); 12 s timer, X, Esc | BASE-RETRY, fb41290 | BASE-RETRY 3 |
| OV-13 | Quick-exit card | `components/QuickExitCard.svelte`, mounted in `App.svelte` from `app.quickExit`; `showQuickExit` on `game-exited`; also carries `steamFailure` (PF1-PF5) from a failed Steam Play | PC-QUICKEXIT-1, 8cb013c; STEAM-1 slice 3, 35150c3 | PC-QUICKEXIT-1; STEAM-1 2.8, 2.9 |
| OV-14 | Steam wait card | `components/SteamWaitCard.svelte`, mounted in `App.svelte` from `app.steamWait` and `app.preparing`; W1-W3, 1 s delay | STEAM-1 slice 3, 35150c3 | STEAM-1 2.7 |

Rows and parts inside existing places (new section 2.5, not counted): Steam row of OV-02 (`Sidebar.svelte`, `rowLabel`); "Retry Windows components" in OV-01 (`retryItem`, `insertRetryItem`, `addRetryEntry` in Library and Home); a Steam game's menu (`steamMenuItems`: Open Steam, Uninstall in Steam…); Steam details in PN-02 (" · Steam", no File row, Uninstall button); "Updating in Steam" lock on Home tiles; the Steam group with "Remove Steam…" in PN-10 (opens DL-03 with `removeConfirm`); Steam and retry toasts.

Planned, not built (new section 2.6): PLAY-LOCK-01 (approved, ready for build; none of its strings, such as "Keep playing" or the menu note row, is in `ui/src`).

Corrections of facts in existing rows: OV-06 named UI-LAUNCHCARD as its spec, which is the setup card's spec (now "none"); OV-07 said it shows the setup status line (it shows "Runs in …" and the stop keys); DL-03, PN-05, PN-10, OV-01, OV-02 gained the Steam and retry uses.

## 2. Flows

- New map 6 of 6, `docs/assets/diagrams/screen-map-play.mjs` → `.svg` (10 nodes): Add games menu → Steam setup dialog → Steam's own window; Play → Steam wait card → Open Steam → Steam's window → game window; Play → setup card → game window; setup card → components notice; game menu → Retry → setup card; game window → quick-exit card (also a failed Steam Play).
- Map 4 (Settings): the Data tab's confirmation now also covers "Remove Steam…" (node renamed "Confirmation", label "Clean / Remove Steam…", `<desc>` and the alt text updated together).
- Maps 1-5: titles and comments say "of 6"; nothing else changed (regenerated SVG diffs are the title line only, and the settings changes above).
- The alt text of every map in SCREEN-INVENTORY equals its SVG `<desc>` (D18).

## 3. Figures checked, and how

Each of the six SVGs was regenerated with `node docs/assets/diagrams/screen-map-<area>.mjs` (no kit warnings), rendered with `rsvg-convert -z 1.25` to PNG in the session scratchpad (not committed), and the whole image was looked at, including the right edge. `qlmanage -t` was tried first and crops to a square, so it was not used for the check. Map 6 was first drawn with 120 px between columns; the label pills covered the arrowheads (D12), so the columns were moved to 200 px gaps (canvas 1440 x 585, under the 1700 limit of D20). Final result: no clipped or overlapping text and no hidden arrowhead in any of the six. Not measured to the pixel: the D-criteria of DIAGRAM-STYLE were checked by eye only. The existing titles keep their "Screen map N of 6:" prefix for consistency with maps 1-5, although D16 says "no number prefix"; that older difference is left as it was.

## 4. Shots to re-take (Engineer, from a fresh build of main)

All eleven in `docs/03-design/SCREEN-INVENTORY/real/` are marked "re-shoot pending". Reason: they were taken from a `ui/dist` built 2026-12-14 22:28, but `ArtPlate.svelte` (UI-PCART step 6) was committed 2026-12-15 08:32 (3f1665f) and merged 08:49 (e34f434). The Home shots visibly show the generic monitor icon on the Windows tiles (home-open, home-shell, home-cold), so they do not prove UI-PCART. All eleven also predate STEAM-1, PC-QUICKEXIT-1 and BASE-RETRY.

1. home-open.png, home-shell.png, home-cold.png (Windows tiles with the generic icon)
2. home-system.png, sidebar-expanded.png, sidebar-rail.png, library-menu-normal.png (pre-UI-PCART build; Library Windows card shows the brand preview)
3. data.png (predates the Steam group in Disk space)
4. display.png, shortcuts.png, library-confirm-remove.png (stale build, no visible change expected)
5. New, none yet in the inventory: DL-08 states, OV-11, OV-12, OV-13, OV-14, OV-02 with the Steam row, OV-01 with Retry and the Steam menu, PN-10 with the Steam group (mock routes exist). BASE-RETRY has no shot anywhere.

Section 5 (real-window shots asked of the stakeholder) now points to the existing `real/` folder with a `window-` prefix instead of the never-made `real-window/` (DEF-SCRINV-01). The Tester report `docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12.md` still names `real-window/`; it is outside this task's scope and was not edited.

## 5. Linkcheck

`node scripts/docs-linkcheck.mjs` before: 134 problems, one in SCREEN-INVENTORY.md (`real-window/`). After: 133 problems; that one is gone and none is in SCREEN-INVENTORY.md, this report or the diagram files. The other problems are elsewhere and were already there.

## 6. Not verified

- The app was not run and no window was driven; every flow is read from the code. No new shot was taken.
- Steam toasts are summarised from `lib/steam.js`, `steamGames.js` and `steamPlay.js`, not each one seen.
- Whether the mock gives the Library's Windows card a preview (which would explain the brand mark in sidebar-expanded.png) was not checked.
- The DIAGRAM-STYLE criteria were checked by eye on the rendered PNGs, not measured.
- Item status (Done or not) for STEAM-1, PC-QUICKEXIT-1 and BASE-RETRY is the backlog's; this document only says the code is on main.
