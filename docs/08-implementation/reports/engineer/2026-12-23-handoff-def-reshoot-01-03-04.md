---
id: HANDOFF-DEF-RESHOOT-01-03-04-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/03-design/SET-13/screen-spec.md (7d), docs/05-quality/reports/tester/2026-12-23-test-report-docref-reshoot-1-r1.md (section 3), docs/04-wbs/backlog.md (DEF-RESHOOT-01, 03, 04)
links: ui/src/lib/mock.registry.test.js, ui/src/components/uiDefects.style.test.js
---
Role: engineer

# Handoff — DEF-RESHOOT-01, 03, 04 r1 (render measurements and re-shoot pending)
- Branch: `defect/DEF-RESHOOT-01-04`, stacked on `defect/DEF-DSPEC-01-04` (87cac63). Tests first: `96b3220`; code head: `e305958`; this report is the commit after it. Environment: macOS, Node 23.
- Clean handoff (PRO-34): everything committed; scoped tests on a clean `git archive` extract of `e305958`: 217 of 217 pass, `npm run build` ok. The hand-back message gives the same check for the final head.
- **No browser was started** (the user is watching the Dock). Nothing below was seen on a render.

## 1. Done
- **01, system cards:** name, cores, file types, BIOS files and notes, `hardware`, `coin_op` and `renderer_ready` in `mock.js` are those of `crates/core/data/systems.json` and `SystemView`; a new test compares them, so they cannot drift again. The PC Engine of `#home,noise` too. `RENDERER_DEFAULT` is gone.
- **01, "BIOS missing":** Neo Geo is the only system in the registry with a required BIOS, and it also holds the game shown first on Home. So the normal mock has no blocked game, and the new address word `#nobios` takes the Neo Geo BIOS away. `library:menu:blocked` and the blocked part of `home:states` use it, with "Sample Fighter" instead of "Sample Racer".
- **01, names:** replaced as asked. The long quick-exit title is still 95 characters ("and the Bonus" became "and a Bonus"). `install_road_rash` stays: it is the command of a real feature, not a sample game.
- **03:** only the gradient of `.glow`. **04:** a 26 px bottom margin on the header of `Controls.svelte`; `ScopeBar.svelte` has no diff to `main`.

Expected values changed because the names changed:
- `home:system` typed "sam" and wanted 1 PC game and 11 in all. "Sample Runner" also has "sam", so it now types "er" (1 and 7, computed with the app's own `homeShelf`).
- `pcIcons.test.js`: the path of the game with an icon.
- "Sample Runner" is now the last unplayed tile; "Mega Man X8" was the first. `home:states` finds the blocked game by name instead of by the End key.

## 2. How to run and check
```
npm ci
node --test ui/src/lib/mock.registry.test.js ui/src/lib/pcIcons.test.js ui/src/components/uiDefects.style.test.js scripts/ui-shots.test.mjs scripts/ui-shots.steamplay.test.mjs ui/src/lib/settingsTabs.test.js ui/src/lib/removal.test.js ui/src/lib/steam.test.js ui/src/lib/steamGames.test.js ui/src/lib/appImports.test.js ui/src/lib/homeShelf.test.js ui/src/lib/controls.test.js
npm run build
```

## 3. Self-check results — not a PASS confirmation
- New or changed tests failed before the code (13 failures) and pass after it. The style tests read the rules, not pixels.
- Skipped: cargo (no Rust change), the rest of `npm test`.

## 4. Pending until a browser may run
1. Measure T-SET-13 to 17 and T-CTL-1 to 3 on a render.
2. Run the scenarios whose data or code changed: `cores`, `controls`, `library:menu:*`, `library:details:*`, `library:confirm-remove`, `library:quick-exit*`, `home:quick-exit*`, `settings:data:*`, and all `home:*` (the shelf order changed).
3. Re-shoot: `app-cores`, `app-library`, `app-home`, `app-controls` (docs/assets/images), `SCREEN-INVENTORY/real/home-open.png`, `SET-13/real/display.png`. Looked at and not affected: `UI-03/real/after/rail-tip-hover.png` (only Neo Geo games in view). `app-welcome` is the empty library, so it should not change.
4. With the new `home-open.png`: line 158 of SCREEN-INVENTORY.md names "Mega Man X8".

## 5. For the PM
- The mock lists PC (Windows) before Nintendo 64; the registry has them the other way round. Not in the defect and the scenarios count on the row order, so left as is.
- The archive wizard's sample data (`pcarchive.fixtures.js`, `#archive=blazblue`) uses a real game's name. It was not in the list, so left as is.
- STO-18 screen spec 8.5 and STEAM-1 screen spec (R-4, S2-8) describe the mock with the old names; they belong to the Designer. The older pictures in `STO-18/real`, `STEAM-1/real` and `PC-QUICKEXIT-1/real` were taken with the old names.
