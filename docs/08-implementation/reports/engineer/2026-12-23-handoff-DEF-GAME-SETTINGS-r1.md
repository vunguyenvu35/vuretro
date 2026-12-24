---
id: HANDOFF-DEF-GAME-SETTINGS-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/03-design/SET-13/screen-spec.md section 9
links: docs/04-wbs/backlog.md (DEF-015, DEF-018)
---
Role: engineer

# Handoff: DEF-GAME-SETTINGS r1 (DEF-015, DEF-018)
- Branch: `defect/DEF-GAME-SETTINGS`, worktree `.claude/worktrees/eng-game-settings`, `main` merged in. Head and the clean-extract result: in the message that hands this over (a file cannot name its own commit).
- Environment: macOS, Node 23, headless Chrome, sample data (`mock.js`).

## 1. Done
- **DEF-015**: `overridableFields()` with no tab gives all 11 fields, so the Library details list them. `hasGameSettings(system)` in `settingsTabs.js` is the one place that says Windows games have none; `Library.svelte` leaves the section out with it.
- **DEF-018**: `ScopeBar.svelte` takes `offers` and `scope`, given by Settings only. Settings shows and saves All games when the choice is a Windows one (`settingsScope` in `scope.js`) and never writes `app.scope` by itself. Controls passes neither.
- The sample data applies all 11 settings, for a game and for a system.
- `USAGE.md`: both paragraphs say these settings do not apply to Windows games.
- Tests were committed failing before each part (f5851fa, 95b419d). The T-SCP-9 test was added after the code.

## 2. How to run
```
npm ci
node --test ui/src/lib/scope.test.js ui/src/lib/library.test.js ui/src/lib/settingsTabs.test.js ui/src/lib/mock.overrides.test.js ui/src/lib/mock.registry.test.js ui/src/lib/appImports.test.js ui/src/components/gameSettings.render.test.js ui/src/components/uiDefects.style.test.js ui/src/lib/pcIcons.wiring.test.js ui/src/lib/controls.test.js
npm run build
node scripts/ui-shots.mjs --out /tmp/shots settings:display settings:gameplay settings:sound settings:data:system-scope library:details:steam-game controls
```

## 3. Self-check (not a PASS confirmation)
Measured at 1000 x 800 and 1280 x 800:

| Targets | Result |
|---|---|
| T-GSET-1 to 4, 7 | 11 rows on Neo Geo, 10 on SNES, PlayStation and GBA, in the order of the spec; one card, no heading; "Nothing on this tab" 0 times |
| T-GSET-5, 6 | each of the 11 rows changed in turn: only that row is customised, the other game is untouched, the value is kept after switching, "Inherit" restores it; the "again" button clears 11 of 11 and goes away |
| T-GSET-8 to 11 | card 16 px from the left, 249 px wide with the scrollbar; text and control at 14 px; smallest right margin 14.8 px; no sideways scroll; Window size 211.7 px on one line |
| T-GSET-12, 13 to 13d | closed at first; absent for a Windows and a Steam game, the 8 px gap in its place, every other block the same size as before; closed after a Windows game, open between console games, own values each time |
| T-GSET-14, T-SCP-10 | All games and Neo Geo on the three tabs: rows, card position, size, gap and hint identical before and after |
| T-SCP-1 to 7, 11 | as wanted for PC (Windows), a Windows game and a Steam game; "0 of 6" on Settings, "0 of 7" on Controls; Controls list identical before and after |
| T-SCP-9 | by unit test only |
| T-SCP-8 | by code reading only: nothing on the page writes a Windows override any more, and nothing deletes one |

The six `ui-shots` scenarios above: ok. fmt and clippy: skipped, no Rust changed.

## 4. Spec gaps
- A game that was the choice and is then removed from the library stays in `app.scope` (code reading, not tried). Its system is then unknown, so Settings shows the editor for its path, for a Windows game too. Older than this change, the same for console games; not changed.

## 5. Not done, not verified
- Not run in the packaged app or in WebKit, nor with the real backend; the full test suite and the other `ui-shots` scenarios were not run.
- No `ui-shots` scenario was added for the open section; the measures come from a scratch script that is not in the repository.
- Left alone: the intro sentence about Sound (DEF-011, SET-15), and on Controls the key bindings and macros of Windows games, which have no effect (spec, end of 9.2; waits for a decision).
