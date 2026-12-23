---
id: HANDOFF-DOCREF-RESHOOT-1-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/04-wbs/backlog.md (DOCREF-RESHOOT-1), docs/03-design/reports/designer/2026-12-23-docref-images-1-inventory.md (section 3)
links: DOCREF-RESHOOT-1, DOCREF-IMAGES-1, DOCREF-UIMD-2
---
Role: engineer

# Handoff — DOCREF-RESHOOT-1 r1
- Branch: `worktree-agent-abd6c7ea3c0eb209a`, from `main` 00dce47. Commits: 4a037bf (failing tests), e891072 (scenarios, images, captions), then this report. Environment: macOS, Node, headless Google Chrome.
- Clean handoff (PRO-34): scoped tests on a `git archive` extract of e891072: 120 pass, 0 fail (the commit after it adds only this file).

## 1. Done
1. New scenarios `home:empty`, `cores`, `controls` (`scripts/ui-shots.screens.mjs`). Each checks the page before the picture: heading, Home row, lit tile, content, no sideways scroll; for the Welcome: title, first button focused, no cut or overlapping button.
2. Eight images, all 1280 x 800, mock data, from a fresh `npm run build`; each opened whole at 100 %. Fonts loaded and no real user data in any of them.

| Image | Scenario | Seen |
|---|---|---|
| docs/assets/images/app-library.png | sidebar:expanded | Current sidebar with Home row; details panel closed (the 2026-12-07 shot had it open) |
| docs/assets/images/app-welcome.png | home:empty | Home's Welcome, four buttons, the first focused; full screen, so no sidebar |
| docs/assets/images/app-cores.png | cores | Current sidebar; Ready, BIOS missing and Off cards; the second row runs past the fold |
| docs/assets/images/app-controls.png | controls | Current sidebar; four players; the page continues below the fold |
| docs/assets/images/app-home.png (new) | home:open | Windows tiles with monogram and icon plate; the last tile fades at the edge by design |
| docs/03-design/SCREEN-INVENTORY/real/home-open.png | home:open | Same view |
| docs/03-design/SET-13/real/display.png | settings:display | Current sidebar; the page continues below the fold |
| docs/03-design/UI-03/real/after/rail-tip-hover.png | sidebar:rail-tip-hover | Home icon in the rail; tooltip "Neo Geo · 2 games" |

3. Captions, line numbers as in 00dce47. Removed: UI.md 14-15, 35, 41, 91, 99 and the "Real screenshot: pending" sentences in 61 (the new image is linked above that paragraph); `reports/designer/2026-12-23-reference-ch5-design.md` 180, 286, 334 (and the shot date in 178). Reworded: README.md 59, DEVELOPMENT.md 25, SCREEN-INVENTORY.md 151, 158, 210 (ten of its eleven shots stay pending). No screen spec was edited: UI-03 and SET-13 had no such caption.

## 2. How to check
```sh
npm ci && npm run build
node --test scripts/ui-shots.test.mjs scripts/ui-shots.steamplay.test.mjs
node scripts/ui-shots.mjs --out "$(mktemp -d)" sidebar:expanded home:empty cores controls home:open settings:display sidebar:rail-tip-hover
node scripts/docs-linkcheck.mjs | tail -1
```

## 3. Self-check results — not a PASS confirmation
- Script tests: 120 pass, 0 fail. The new tests failed before the code.
- The eight shots: every scenario `ok`.
- Linkcheck: 142 problems before, the same 142 after (identical output).
- Skipped: cargo (no Rust change); the rest of `npm test` (no `ui/` change).

## 4. For the PM to decide or log (nothing here was fixed)
1. **The Cores picture needs a workaround.** `ui/src/lib/mock.js` omits `renderer_ready` for its 2D systems, so the page called them all "3D not supported yet". The backend sends `!hardware` (`crates/core/src/model.rs:435`). Product code was out of bounds, so the `cores` and `controls` scenarios supply that default in the page. Better fix: add the field to the mock and drop `RENDERER_DEFAULT`.
2. Settings, Display: the pink glow starts with a hard edge that crosses the lower part of the "608 × 448 px" pill.
3. Controls: the "Applies to" card sits almost against the intro text; Settings leaves clear space there.
4. Cores & BIOS: the PC (Windows) card has an empty "Core" value on the mock; the real backend was not checked.
5. UI.md, under the Welcome picture, still says "Choose ROM folder"; the picture shows "Import ROMs…" and "Import a folder…" (Designer; fits DOCREF-UIMD-2).
6. The mock uses a real game's name, "Mega Man X8", so it shows in the Library and Home pictures.
7. The ch5 report's finding 10 (stale `home-open.png`) is now out of date; left as a record.

## 5. Not done, not verified
- **Acceptance 4, the reference docx, was not rebuilt**, on the PM's instruction: it waits for the merge of the work on `scripts/docs-reference/`. The docx still holds the old images and captions.
- `sidebar-rail-tip-hover.png`, the old twin of the UI-03 picture, was left as a round record.
- The real app was not started; other `ui-shots` scenarios were not re-run; nothing was run on Linux or Windows.
