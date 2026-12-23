---
id: HANDOFF-DEF-RESHOOT-01-03-04-r2
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/03-design/SET-13/screen-spec.md (7d), docs/05-quality/reports/tester/2026-12-23-test-report-docref-reshoot-1-r1.md (section 3), docs/04-wbs/backlog.md (DEF-RESHOOT-01, 03, 04)
links: ui/src/lib/mock.registry.test.js, ui/src/components/uiDefects.style.test.js
---
Role: engineer

# Handoff — DEF-RESHOOT-01, 03, 04 r2
- Branch: `defect/DEF-RESHOOT-01-04`, stacked on `defect/DEF-DSPEC-01-04` (87cac63). Tests first: `96b3220`; code: `e305958`. r2, the wizard names: test `8d1e5b1`, code `a8adca0`. The commit after it holds the pictures and this report. Environment: macOS, Node 23.
- Clean handoff (PRO-34): everything committed; the hand-back message gives the scoped tests and the build on a clean `git archive` extract of the final head.
- Browser: headless Chrome through `ui-shots` and a throwaway measuring script, mock backend, device scale 1.

## 1. Done
- **01, system cards:** name, cores, file types, BIOS files and notes, `hardware`, `coin_op` and `renderer_ready` in `mock.js` are those of `crates/core/data/systems.json` and `SystemView`; a new test compares them, so they cannot drift again. The PC Engine of `#home,noise` too. `RENDERER_DEFAULT` is gone.
- **01, "BIOS missing":** Neo Geo is the only system in the registry with a required BIOS, and it also holds the game shown first on Home. So the normal mock has no blocked game, and the new address word `#nobios` takes the Neo Geo BIOS away. `library:menu:blocked` and the blocked part of `home:states` use it, with "Sample Fighter" instead of "Sample Racer".
- **01, names:** replaced as asked. The long quick-exit title is still 95 characters ("and the Bonus" became "and a Bonus"). `install_road_rash` stays: it is the command of a real feature, not a sample game.
- **01, archive wizard (r2):** "BlazBlue Centralfiction" is "Sample Arena Tournament" and its program `SampleArena.exe`, in `pcarchive.fixtures.js` and in `pcarchive.test.js`, which reads it. The address `#archive=blazblue` is now `#archive=arena`; the old handoffs of WIZ-ARCHIVE name the old one.
- **03:** only the gradient of `.glow`. **04:** a 26 px bottom margin on the header of `Controls.svelte`; `ScopeBar.svelte` has no diff to `main`.

Expected values changed because the names changed:
- `home:system` typed "sam" and wanted 1 PC game and 11 in all. "Sample Runner" also has "sam", so it now types "er" (1 and 7, computed with the app's own `homeShelf`).
- `pcIcons.test.js`: the path of the game with an icon.
- "Sample Runner" is now the last unplayed tile; "Mega Man X8" was the first. `home:states` finds the blocked game by name instead of by the End key.

## 2. How to run and check
```
npm ci
node --test ui/src/lib/mock.registry.test.js ui/src/lib/pcIcons.test.js ui/src/components/uiDefects.style.test.js scripts/ui-shots.test.mjs scripts/ui-shots.steamplay.test.mjs ui/src/lib/settingsTabs.test.js ui/src/lib/removal.test.js ui/src/lib/steam.test.js ui/src/lib/steamGames.test.js ui/src/lib/appImports.test.js ui/src/lib/homeShelf.test.js ui/src/lib/controls.test.js ui/src/lib/pcarchive.test.js ui/src/lib/pcwizard.test.js ui/src/lib/pcwizard.render.test.js
npm run build
node scripts/ui-shots.mjs --out "$(mktemp -d)" sidebar:expanded cores controls home:open settings:display home:states home:system library:menu:blocked
```

## 3. Self-check results — not a PASS confirmation
- New or changed tests failed before their code (13 failures in r1, 6 in r2) and pass after it.
- Skipped: cargo (no Rust change), the rest of `npm test`.
- `ui-shots`, all ok: every `library:*` and `home:*` scenario, `cores`, `controls`, `settings:display`, `settings:data` and its variants, `sidebar:expanded`, `sidebar:rail-tip-hover`. Not run: the other `sidebar:*` and `settings:*` scenarios and `steam:*`.

| Target | Before (c0f4c79) | After |
|---|---|---|
| T-SET-13, largest step in column A, 1x to 6x (limit 4) | 21 to 22 | 2 at every size |
| T-SET-14, y 222 to 226 at 1x and 2x | #241625 from y 224 | #0d101a on the rows read (222, 224, 226) |
| T-SET-15, brightest row and colour at 1x | y 226 | y 269 to 270; #502239 at y 270 |
| T-SET-16, ends of the pink at 1x | not comparable, see below | 289 px left, 288 px right of the centre; #0d101a at y 318 |
| T-SET-17, preview, monitor, pill | | boxes, pill text and pill colours identical at all six sizes |
| T-CTL-1, gap, 1280 and 720, all games and one system | 4 px | 26 px in all four |
| T-CTL-2, everything from the card down | | sizes and distances identical in all four |
| T-CTL-3, Settings, three game tabs, both widths | 26 and 20 px | 26 and 20 px |

For T-SET-16 "pink" means more than 2 levels of red over the background, read at y 270. Before the fix the glow was widest higher up, so its width at that row (246 px) says nothing; I compared the new width with the spec's 287 px.

## 4. Pictures
Taken twice from a build of `a8adca0`; four of the five shots are byte-identical, Home differs only in the clock digits. Each was looked at whole.
- Re-made: `app-library`, `app-cores`, `app-controls`, `app-home` (docs/assets/images), `SCREEN-INVENTORY/real/home-open.png` (the same shot as `app-home`), `SET-13/real/display.png`.
- `app-cores`: all cards "Ready" or "Off", no "BIOS missing" any more. `app-home`: "Sample Runner" is the last tile now, so the icon plate is out of view; `app-library` shows it.
- Not re-made: `rail-tip-hover.png` (a new shot is byte-identical); `app-welcome.png` (a new shot differs only in the clock digits).
- SCREEN-INVENTORY.md line 158 updated.

## 5. For the PM
- **For the backlog:** the mock lists PC (Windows) before Nintendo 64; the registry has them the other way round, so the real Cores & BIOS page and sidebar do too. Left as is, as asked; the scenarios count on the row order.
- STO-18 screen spec 8.5 and STEAM-1 screen spec (R-4, S2-8) describe the mock with the old names; the Designer changes them. The older pictures in `STO-18/real`, `STEAM-1/real` and `PC-QUICKEXIT-1/real` were taken with the old names.
- Not verified: the real app (WKWebView), other device scales, Linux and Windows. The wizard with its new sample names was not opened in a browser (no `ui-shots` scenario); its tests pass.
