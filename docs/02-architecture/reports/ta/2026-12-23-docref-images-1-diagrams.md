---
id: TA-REPORT-DOCREF-IMAGES-1-DIAGRAMS
status: done
date: 2026-12-23
author-role: ta
sources: docs/04-wbs/backlog.md (DOCREF-IMAGES-1); docs/03-design/DIAGRAM-STYLE.md (CD-023); docs/assets/diagrams/*.mjs and *.svg; docs/assets/images/architecture.svg, game-flow.svg, rom-detection.svg, app-library.png, test-core.png; code of main at ac225cf: src-tauri/src/commands/launch.rs, pc.rs, crates/core/src/service.rs, detect.rs, pcprofile.rs, crates/library/src/archive/, unpack.rs, scan.rs, adapters/launcher.rs, adapters/native_installer.rs, adapters/wine_installer.rs, crates/runner/src/, crates/play/src/ports.rs, session.rs; scripts/docs-linkcheck.mjs
links: DOCREF-IMAGES-1; docs/02-architecture/ARCHITECTURE.md (sections 4.2, 4.3, 5.1-5.3, 6, 11, 12); docs/02-architecture/INTERFACE-SPEC.md; docs/02-architecture/DATA-DICTIONARY.md; docs/08-implementation/DEVELOPMENT.md; docs/02-architecture/reports/ta/2026-12-23-docref-sad-2.md
---
Role: ta

# DOCREF-IMAGES-1, architecture part: every generated figure and the images of 02-architecture and 08-implementation

Scope given by the PM: every figure in `docs/assets/diagrams/` and every image referenced by `docs/02-architecture/` (SAD, INTERFACE-SPEC, DATA-DICTIONARY, SECURITY-PRIVACY, ADRs) and `docs/08-implementation/`. Skipped: the five `screen-map-*` figures, used only by `docs/03-design/SCREEN-INVENTORY.md` (a Designer is editing it). SECURITY-PRIVACY and the ADRs embed no image (checked with grep).

## Method

1. **Source is current.** Every in-scope `.mjs` was re-run with plain `node` on the worktree at `ac225cf` before any change; `git status` stayed clean, so every committed SVG was the output of its source.
2. **Rendered and looked at.** Every SVG was rendered with `rsvg-convert` (librsvg, Homebrew) at its natural size (100 %) to PNG and looked at whole, right edge included. Tall sequence diagrams (`seq-*`, over 1 700 px) were also cut into slices with ImageMagick `magick -crop` and each slice looked at. PNGs stay in the session scratch folder; none is committed (DIAGRAM-STYLE section 1).
3. **Content against the text and the code.** Architecture figures were read against the SAD text and the code of `main` at `ac225cf` (files in `sources`). Figures owned by other roles (BA, Tester, user guide) were checked for readability and house style; content findings are listed for their owners, not changed.
4. **Fixes** were made in the `.mjs` source only, regenerated with `node`, rendered again and looked at again. Alt text of each changed figure was set to the SVG's `<desc>`, word for word (DIAGRAM-STYLE D18).

## Inventory

Verdicts: ok; fixed (content or layout corrected in the source); new (a generated figure that replaces a hand-made one); orphan (no longer used by any document in scope); removed (taken out of the document); re-shoot pending (a screenshot that needs the app). Renderer for every SVG: `rsvg-convert`; for PNGs: opened as an image.

| Figure | Used by | Generator | Size (px) | Verdict | Note |
|---|---|---|---|---|---|
| c4-context.svg | SAD 2.1 | c4-context.mjs | 1200 x 890 | ok | Redrawn by DOCREF-SAD-2; confirmed |
| c4-containers.svg | SAD 3, DIAGRAM-STYLE | c4-containers.mjs | 1650 x 860 | ok | Redrawn by DOCREF-SAD-2; confirmed; full-size link added to the caption (wide) |
| c4-components-core.svg | SAD 4.1 | c4-components-core.mjs | 1480 x 1010 | ok | Redrawn by DOCREF-SAD-2; confirmed; full-size link added |
| c4-components-library.svg | SAD 4.2a | c4-components-library.mjs | 1400 x 1070 | ok | Redrawn by DOCREF-SAD-2; confirmed |
| c4-components-library-archive.svg | SAD 4.2b | c4-components-library-archive.mjs | 1360 x 600 | fixed | `emit.rs` (progress at most four a second) was missing; `extract.rs` was drawn as part of what calls `unpack.rs`, but it is the copy loop that `unpack.rs` drives: staging now calls `unpack.rs` (`extract_with`, Control), which uses `extract`; formats named (zip, 7z; rar if built in) |
| c4-components-runner-play.svg | SAD 4.3 | c4-components-runner-play.mjs | 1400 x 1220 | fixed | `real.rs` (the `impl` of Emulator, Controller, FrameSource) was missing; each adapter now names the port it implements; the other runner modules (options, disc, display, fit, gl_keys, gl_menu, mamebios, autocoin, appicon) shown; the pure-rules node title ended with a comma; large empty gap in the play crate closed |
| seq-launch-console.svg | SAD 5.1 | seq-launch-console.mjs | 1640 x 2190 | fixed | "store last played" was at exit (the code stores it when the game is up, `begin`); `game-event` was drawn from ProcessLauncher straight to the UI and `started` from App straight to the UI (both go through the command's watcher thread, `launch.rs` `watch`); `game-exited` was missing |
| seq-launch-wine.svg | SAD 5.2 | seq-launch-wine.mjs | 1660 x 2885 | fixed | Missing: Wine fetched first by `core_to_install` (core-downloading, core-progress), `pc-preparing` and `pc-prepared`, the yield to Wine, `Running` back to the command, the watcher and window-raise threads, Stop through `stop_game`, the quick-exit rule and `game-exited`; "running" was drawn from App straight to the UI |
| seq-archive-install.svg | SAD 5.3 | seq-archive-install.mjs | 1440 x 2735 | fixed | `pc-archive-progress` is sent by the command's `ProgressEmitter` (was drawn from `library::archive` to the UI); the unpack outcome (installer, installed game, disc image), `discard_pc_archive`, and install by running the installer or moving the folder in, with `pc-install-log`, were missing |
| seq-steam.svg | SAD 5.4 | seq-steam.mjs | 1660 x 2770 | ok | Added by DOCREF-SAD-2; confirmed in slices; full-size link added |
| deployment.svg | SAD 6.1 | deployment.mjs | 1260 x 730 | fixed | The Steam folder (`native/steam`, macOS only, built in STEAM-1 slices 1-3) and `covers/` were missing from the data directory |
| runner-game-flow.svg | SAD 12 (Figure 12.1) | runner-game-flow.mjs | 1520 x 575 | new | Replaces `images/game-flow.svg`; fixes its "linear resampling" (Kaiser-windowed sinc, `resample.rs`) and "drops oldest samples" (the newest are dropped, `audio.rs`) |
| rom-detection.svg | SAD 12 (Figure 12.2) | rom-detection.mjs | 1730 x 655 | new | Replaces `images/rom-detection.svg`; same rules, in the order of `scan.rs` (BIOS first) and `detect.rs` |
| images/game-flow.svg | (none now) | hand-made | 900 x 360 | orphan | Dark, not house style, stale (SAD 11 of 2026-12-15); proposed for removal by the PM |
| images/rom-detection.svg | (none now) | hand-made | 900 x 330 | orphan | Dark, not house style; content was right; proposed for removal by the PM |
| images/architecture.svg | SAD (removed); root README.md | hand-made | 900 x 540 | removed | Taken out of the SAD (it sat under "Not verified"); Figures 3, 4.1-4.3 replace it. Still shown by the root `README.md` (out of scope, logged below) |
| interface-command-event-map.svg | INTERFACE-SPEC Figure 1 | interface-command-event-map.mjs | 1690 x 515 | ok | Redrawn by DOCREF-IFDD-2; confirmed; full-size link added |
| seq-interface-launch-events.svg | INTERFACE-SPEC Figure 2 | seq-interface-launch-events.mjs | 1560 x 3670 | ok | Redrawn by DOCREF-IFDD-2; confirmed in three slices; full-size link added |
| er-data-dictionary-library.svg | DATA-DICTIONARY 18.1 | er-data-dictionary-library.mjs | 1680 x 755 | ok | Full-size link added |
| er-data-dictionary-game-files.svg | DATA-DICTIONARY 18.2 | er-data-dictionary-game-files.mjs | 880 x 855 | ok | |
| er-data-dictionary-windows.svg | DATA-DICTIONARY 18.3 | er-data-dictionary-windows.mjs | 1670 x 915 | ok | STAGING_MARKER fields match `staging.rs` `Marker`; full-size link added |
| images/app-library.png | DEVELOPMENT.md | screenshot, 2026-12-07 | 1280 x 800 | re-shoot pending | Old sidebar; caption now says "Re-shoot pending", to be re-made with `node scripts/ui-shots.mjs` (Engineer or the stakeholder; the Designer tracks it in UI.md) |
| images/test-core.png | DEVELOPMENT.md | real output of `make screenshot` | 320 x 224 | ok | The fake core's frame at its native size (bars and the square match `crates/test-core/src/lib.rs`) |
| charter-context.svg | CHARTER | charter-context.mjs | 1240 x 745 | ok | Readable. Content note for the PM: no Steam client (the charter's own scope) |
| srs-product-perspective.svg | SRS | srs-product-perspective.mjs | 1590 x 815 | ok | Readable. Content note for the BA: no Steam client although the SRS has Steam requirements |
| test-levels.svg | TEST-PLAN | test-levels.mjs | 1700 x 545 | ok | Readable. Content note for the Tester: the counts (888 Rust, 574 UI tests) are a snapshot |
| er-domain-console.svg | GLOSSARY | er-domain-console.mjs | 1620 x 685 | ok | |
| er-domain-windows.svg | GLOSSARY | er-domain-windows.mjs | 1620 x 845 | ok | |
| glossary-console-add.svg | GLOSSARY 5.2 | glossary-console-add.mjs | 1490 x 485 | ok | |
| glossary-console-play.svg | GLOSSARY 5.2 | glossary-console-play.mjs | 1660 x 675 | ok | Content note for the BA: "Exit event: play time and last played are saved"; in the code last played is stored when the game is up (`service.rs` `begin`), play time at exit. The GLOSSARY text says the same as the figure |
| glossary-windows-prepare.svg | GLOSSARY 5.3 | glossary-windows-prepare.mjs | 1490 x 675 | ok | |
| glossary-windows-install-play.svg | GLOSSARY 5.3 | glossary-windows-install-play.mjs | 1490 x 505 | ok | |
| use-cases-setup-console.svg | USE-CASES | use-cases-setup-console.mjs | 1230 x 985 | ok | |
| use-cases-windows.svg | USE-CASES | use-cases-windows.mjs | 1100 x 745 | ok | |
| use-cases-play-console.svg | USE-CASES | use-cases-play-console.mjs | 1180 x 745 | ok | |
| use-cases-library.svg | USE-CASES | use-cases-library.mjs | 1100 x 865 | ok | Content note for the BA: UC-24 to UC-30 (Steam, one game at a time, quick exit, base components, keyboard focus) are in USE-CASES.md but in no use-case figure |
| netplay-big-picture.svg | NETPLAY | netplay-big-picture.mjs | 1380 x 665 | ok | Design of a planned feature; no netplay crate on `main`, so content not checked against code |
| netplay-frame-loop.svg | NETPLAY | netplay-frame-loop.mjs | 1690 x 1015 | ok | Same |
| netplay-layers-app.svg | NETPLAY | netplay-layers-app.mjs | 1700 x 595 | ok | Same |
| netplay-layers-runner.svg | NETPLAY | netplay-layers-runner.mjs | 1110 x 715 | ok | Same |
| netplay-phases.svg | NETPLAY | netplay-phases.mjs | 1660 x 485 | ok | Same |
| netplay-rollback.svg | NETPLAY | netplay-rollback.mjs | 1440 x 525 | ok | Same |
| netplay-seats.svg | NETPLAY | netplay-seats.mjs | 1300 x 485 | ok | Same |
| netplay-transport-layers.svg | NETPLAY | netplay-transport-layers.mjs | 1660 x 315 | ok | Same |
| seq-netplay-connection.svg | NETPLAY | seq-netplay-connection.mjs | 1480 x 2005 | ok | Same; looked at in two slices |
| state-netplay-session.svg | NETPLAY | state-netplay-session.mjs | 1610 x 760 | ok | Same |

**Counts:** 46 rows: ok 34 (33 generated figures, of which 7 redrawn earlier today by DOCREF-SAD-2 and DOCREF-IFDD-2 and only confirmed, plus `test-core.png`), fixed 6, new 2, orphan 2, removed 1, re-shoot pending 1.

No figure had clipped or overlapping text, text below 13 px, or a source out of date. The only rendering defect found was in a figure made in this item (the right edge of the first `rom-detection.svg` draft cut the "no" route; fixed with `d.bound` before commit).

## Wide figures

GitHub's Markdown column is about 1 000 px wide, so a 1 650 px figure is shown at about 60 %, and its 13 px labels at about 8 px. Text was not shrunk to fit.

| Action | Figures |
|---|---|
| Applied: a "Full size" link to the SVG in the caption | SAD Figures 3, 4.1, 5.1, 5.2, 5.3, 5.4, 12.1, 12.2; INTERFACE-SPEC Figures 1 and 2; DATA-DICTIONARY Figures 18.1 and 18.3 |
| Proposed (owner: TA, a later item): split into two pictures | `interface-command-event-map` (1690): page and shell in one, core, library and runner in the other; `rom-detection` (1730): the decision row in two rows of two |
| Proposed (owners: BA, Tester, user guide): reflow a single long row into two rows | `netplay-transport-layers` (1660 x 315), `netplay-phases` (1660), `test-levels` (1700), `netplay-layers-app` (1700), `glossary-console-play` (1660) |
| Kept wide on purpose | The sequence diagrams (`seq-*`, 6 or 7 lifelines at 230 px): narrower lanes would wrap every message; the full-size link is the remedy |

## Changes made

- `docs/assets/diagrams/`: sources and SVGs of `c4-components-library-archive`, `c4-components-runner-play`, `seq-launch-console`, `seq-launch-wine`, `seq-archive-install`, `deployment` corrected; `runner-game-flow` and `rom-detection` added. Each source's header says what was checked and what changed.
- `docs/02-architecture/ARCHITECTURE.md`: alt text of the changed figures set to their `<desc>`; captions say what was re-checked; full-size links; section 11 rewritten as the status of every figure; the old `architecture.svg` embed removed; section 12 uses Figures 12.1 and 12.2; "Not verified" names both renderers; front matter `sources` updated.
- `docs/02-architecture/INTERFACE-SPEC.md`, `DATA-DICTIONARY.md`: full-size links in four captions only.
- `docs/08-implementation/DEVELOPMENT.md`: the `app-library.png` caption says "Re-shoot pending".

No architectural decision, contract or stored format changed; the figures now draw what the code on `main` does.

## For the PM (not fixed here)

- Root `README.md` shows `docs/assets/images/architecture.svg` (stale, dark) and `app-library.png` (old sidebar): suggest the Figure 3 SVG and the re-shot screenshot when it exists.
- `docs/assets/images/game-flow.svg` and `rom-detection.svg` are now orphans: remove them, or keep them, by the PM's choice.
- Content notes above for the BA (`glossary-console-play`, `srs-product-perspective`, use-case figures), the Tester (`test-levels`) and the PM (`charter-context`).
- `docs/08-implementation/DEVELOPMENT.md` line "`make dev` # the app: Library, Cores & BIOS, Controls" names the old sidebar (text, not image; owner of DEVELOPMENT.md).

## Linkcheck

`node scripts/docs-linkcheck.mjs`: 134 problems before, 134 after (run after `git add`, since it reads `git ls-files`); none of them is in a file of this change, none is new.

## What was not verified

- Rendered with `rsvg-convert` only. librsvg picks its own fallback for `-apple-system`; Chrome or Safari may set text a few pixels wider. Not looked at in a browser at the width of GitHub's column, nor in GitHub dark mode; contrast ratios not measured (the palette was checked when DIAGRAM-STYLE was approved).
- Netplay figures: the feature is not built, so their content was not compared with code.
- Figures owned by the BA, the Tester and the user guide were checked for readability and style; their content only where it touches architecture.
- The five `screen-map-*` figures (SCREEN-INVENTORY), the images in `docs/03-design/`, the root `README.md`, `docs/assets/images/controls.svg` and the six images of `docs/presentation/vuretro-reference-2026-12-23.docx` are outside this part and were not reviewed.
- The figures describe the code; no flow was run on a real game for this item.
