---
id: TA-REPORT-DOCREF-IFDD-2
status: final
date: 2026-12-23
author-role: ta
sources: src-tauri/src/commands/launch.rs, src-tauri/src/commands/steam_play.rs, src-tauri/src/front.rs, crates/core/src/service.rs, crates/core/src/service/steam_play.rs, ui/src/lib/api.js; docs/02-architecture/INTERFACE-SPEC.md sections 2.2, 2.4, 2.5, 2.8, 2.9; git at f115e30
links: docs/04-wbs/backlog.md (DOCREF-IFDD-2), docs/02-architecture/reports/ta/2026-12-23-docref-ifdd-1.md, docs/02-architecture/INTERFACE-SPEC.md, docs/assets/diagrams/seq-interface-launch-events.mjs, docs/assets/diagrams/interface-command-event-map.mjs, docs/03-design/DIAGRAM-STYLE.md
---
Role: ta

# DOCREF-IFDD-2: INTERFACE-SPEC figures 1 and 2

Level 0, docs only. Parts (b) and (c) done; part (a) still blocked. Facts read at `f115e30`. Run: the two generators with plain `node` (no npm), `qlmanage` to render the SVGs, `node scripts/docs-linkcheck.mjs`. No cargo, no npm, no app run.

## What changed

| Part | File | Change |
|---|---|---|
| (b) | `docs/assets/diagrams/seq-interface-launch-events.mjs` and `.svg` | Figure 2 redrawn from the code. Six lifelines: Svelte UI (`api.launchGame`), Tauri command (`launch.rs`, `steam_play.rs`), `front.rs` (yield to Wine), `core::App`, Launcher port (ProcessLauncher; SteamHost for Steam), Game process (runner, Wine program or Steam game). A top `alt` splits the two commands `api.launchGame` routes to. `launch_game` branch: `core_to_install`, `opt` core or Wine download (`core-downloading`, `install_core`, `core-progress`), `pc-preparing "Starting"`, `prepare_pc` with its lines, its result `Ok(true)` / `Ok(false)` / error, `pc-prepared {baseStep}` (not for `PC_BUSY`), `alt` error (rejects, nothing yielded or started) / else (`opt` Windows game: `yield_to_wine_now`, macOS 14+, at most 250 ms; `App::launch_game` refusing a `steam:` key or a taken slot; `spawn` or `spawn_native`; runner `--events` or the Wine program; ready or the 1.5 s / 0.6 s grace; stop keys and watcher thread; the `raise_wine_game` thread with the renewed yield; resolve). `play_steam_game` branch: slot taken at once, `SteamHost.launch` (Steam, sign-in), `-applaunch`, the Steam `pc-preparing` lines, `Ok(Some)` / `Ok(None)` / `SteamIssue`, `opt` yield once when seen, `pc-prepared {baseStep: false}` always, watcher with no window raise, resolve or `SteamIssue {kind, log, logShown}`. Shared: the 100 ms watcher loop (`game-event`, runner only) and `game-exited {quickExit}` (null unless a Windows or Steam game closed by itself within 15 s, ADR-007). Same kit (`diagram-kit-seq.mjs`), colours and legend as the other sequence figures; frames full width so badges never sit on a frame border |
| (c) | `docs/assets/diagrams/interface-command-event-map.mjs` and `.svg` | Row 1 boxes 100 to 120 px high (all five, so the row stays even), row 2 moved from y 290 to 310 (same 80 px gap), the two pairs of horizontal arrows moved from 30/70 px to 40/80 px. The generator no longer warns (was "needs ~224x102, has 290x100") |
| (b) | `docs/02-architecture/INTERFACE-SPEC.md` | Only figure text: figure 2's alt text and caption (now names `play_steam_game`, the yield, the payload, the quick exit, and `f115e30`); the section 10 line that said figure 2 was not redrawn now says it was, and how it was checked |

## How each figure was checked by eye

Each SVG was copied to a square `viewBox` (whole figure, then 780 x 780 px crops at about 2x) in the scratchpad and rendered with `qlmanage -t -s 1600`; every PNG was read.

- Figure 1: whole figure and a crop of the commands box. The four lines of "Tauri commands (115)" sit inside the box with about 20 px above and below (was about 10 px); no arrow or label moved onto a box; legend unchanged.
- Figure 2: whole figure, then ten crops covering it. First render found: pills and badges 11 and 12 on the borders of the narrow frames, and step 14 wrapping on three lines. Fixed (frames full width, a two-line array for step 14, 40-character wrap for messages to the page) and re-rendered: no text crosses a box, frame border or another pill; frame labels sit on their colour patch; 33 numbered steps in order; legend in one row inside the 1560 px width. Height is 3670 px (the old figure was shorter because it showed only the console path).

### Re-check for the stakeholder's image rule (2026-12-23: clear, professional images)

After the commit both figures were looked at again as full-size images, including the right edge of each (figure 1 x 890 to 1690, figure 2 x 780 to 1560 down to the legend): no clipped, overflowing or overlapping text; the frames and boxes end inside the canvas. Font sizes are the house kit's, not shrunk to fit: figure 2 uses 13 px for message labels, 15 px for frame labels, 18 px for lifeline titles, 26 px for the title (the same sizes as `seq-launch-wine.svg`); figure 1 uses the base kit's sizes (box titles 18 px, sub-lines 14 px). Limit: both figures are wide (1560 and 1690 px), so in a narrow Markdown column a viewer scales them down; at 100 % (opened on their own) every label reads clearly. Making them narrower would mean fewer lifelines or boxes, a content change not made here.

## Findings for later (not changed here; not in this item's scope)

1. INTERFACE-SPEC 2.2, `launch_game` row: "Refuses a `steam:` path ... before anything else" is not exact at the command level. The command first runs `core_to_install`, emits `pc-preparing "Starting"`, runs `prepare_pc` (which returns `Ok(false)`) and emits `pc-prepared`; only `App::launch_game` (`service.rs:1645`) refuses the key. Section 2.8's "before any detection" (in `App::launch_game`) is correct. Figure 2 shows the as-built order (step 13). The page never sends a `steam:` path to `launch_game` (`api.js:90`), so nobody sees this today. A one-line text fix for the next IS pass.
2. `play_steam_game` emits `pc-prepared` on every way out, a failure or `Busy` included (`steam_play.rs:32`), unlike `launch_game`, which skips it for `PC_BUSY`. IS 2.8 already says "always `baseStep: false`"; the asymmetry is drawn ("always") but not stated in the text of 2.4. Low.

## Part (a)

Still blocked: STEAM-TRAY-1's code (Steam on its own engine copy, ADR-012) is not on `main` at `f115e30`. DATA-DICTIONARY 12.6 and SECURITY-PRIVACY 2.6 were not touched. DOCREF-IFDD-2 stays open for (a).

## Checks

- `node docs/assets/diagrams/interface-command-event-map.mjs`, `node docs/assets/diagrams/seq-interface-launch-events.mjs`: run, no warning.
- `node scripts/docs-linkcheck.mjs`: run on a clean checkout of `f115e30` (temporary worktree, removed) and on this change: identical output, 156 problems, none in the files of this change. No new problem.
- cargo, npm, Tester: not run (docs only, CD-006).

## Not verified

- Nothing was run in the app: no launch, no event seen, no Steam, no yield. The figure is what the code says at `f115e30`, read, not observed.
- The figures were checked in macOS Quick Look's renderer only, not in a browser or on GitHub; font metrics there could differ slightly.
- The order "stop keys, then the raise thread, then resolve" is the order of statements in `launch_game`; the threads may run in any order after that.
- The Steam wait lines are named as "the three Steam wait lines" (IS 2.8); their text (the Designer's) was not re-read.
