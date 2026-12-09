---
id: TEST-SET-13-r1
status: draft
date: 2026-12-07
author-role: tester
sources: docs/01-business-analysis/spec/settings-layout.md (approved), docs/08-implementation/reports/engineer/2026-12-07-handoff-SET-13-r1.md, git diff c2cf345..9c3cb2f
links: SET-13, DEF-009, DEF-010, DEF-011
---
# Test report — SET-13 r1
- Build tested (commit): 9c3cb2f (branch feat/set-13-settings-tabs)   Date: 2026-12-07   Environment: macOS (Darwin), node tests, vite build, throwaway node scripts. No window, no app launched.

## 1. Verdict: PASS (static): 0 blocker and 0 major defects; nothing was seen in a real window, so every "Look" case is unrun and the user must look at the page.
Honest limit: the rendered strip, 1280x800 and 720 px fit, sticky strip, focus ring, tooltip, the add-games menu item, the gamepad on the page and the storage-call count were not seen. This PASS is for code, tests and docs only.

## 2. Figures
| Group | run | passed | failed | skipped |
|---|---|---|---|---|
| `npm test` (all lib tests, incl. 11 new in settingsTabs.test.js and 1 in gamepadNav.test.js) | 72 | 72 | 0 | 0 |
| `npm run build` | build ok, no warnings printed | | | |
| `cargo fmt --check` | clean | | | |
| clippy / cargo test | not run: no Rust file changed (git diff shows no src-tauri change) | | | |
| svelte-check | not run: not installed (no node_modules/.bin in the worktree) | | | |
| Extra node scripts (scratchpad, not in repo) | see section 4 | all as expected | 0 | 0 |
Handoff claims checked: 72/72 confirmed. The two corrected assertions are in the new test files only (sort order, pad right-from-last); no pre-existing test or expected value was changed (diff of gamepadNav.test.js is additive). main is untouched (main is still c2cf345, the merge base).

## 3. New, closed and open defects
- DEF-009 minor: orphan duplicate bullet in USAGE.md section 8; README still says "Settings > Help and support".
- DEF-010 minor (spec deviation): "Data and backup…" is in the sidebar add-games menu, not in the native menu (`menu.rs`). Acceptable as a reading of Q1 = B ("menu item") only if the PM confirms with the user; a weak place for discoverability. Not an Engineer failure.
- DEF-011 minor: editor note "Sound and the other habits stay general" contradicts the Sound tab; also "Follow … again" now resets only the open tab (not "as today").
- Gamepad quirk (not a defect in this change, logged): confirmed with `pickNext`: Right on Help (last tab) gives a switch below it (index 6), Left on Display gives -1. Comes from `gamepadNav.js`, which the spec says stays unchanged.
- Trivial, no report: `aria-controls` on the five unselected tabs points to ids not in the page (REQ-SET-02 forbids rendering them; spec REQ-SET-20 contradicts itself). The `empty` branch of the editor ("Nothing on this tab can differ") cannot happen with the current field lists (Display, Gameplay, Sound always have at least one overridable field), so it is dead code, harmless.
Open blocker/major: none.

## 4. Beyond the suite
Scripts in /private/tmp/claude-501/s/989007701578/scratchpad (t.mjs, p.mjs):
- Every key of DEFAULTS is in exactly one tab; no extra keys; no missing key.
- `resetTabFields` on each of the six tabs changes exactly that tab's fields (app tabs change nothing); resetting the three game tabs in turn equals full defaults, so no setting is lost or left; unknown backend keys are kept.
- `parseTab`: null, undefined, "", " display", "DISPLAY", "data\n", 0, NaN, true, "hasOwnProperty", "__proto__", "constructor", "length", "0" all give display; the six ids are kept. `readSettingsTab` wraps localStorage in try/catch (read).
- `moveTab`: wrap both ways, Home/End, ArrowUp, unknown id, undefined and "__proto__" give null.
- Reading for Svelte pitfalls: `tab`, `info`, `scope` are `$derived` from `app`; no state captured once; `s` is loaded once in onMount and replaced from the backend on save/reset (as before); the editor stays mounted across game tabs of one scope (same `{#key app.scope}` branch), `tab` is a reactive prop, `FIELDS` and `shown` are `$derived`, so no reload and no stale list; the load `$effect` does not read `tab`, so no loop. All `{#each}` have keys. Reset reads `$state.snapshot(s)` after the awaits, so it uses the current values. No write to `app.scope` anywhere in the new code (REQ-SET-08). `Storage` is imported only by Settings.svelte and sits only in the `tab === 'data'` branch; the app-tab branches are outside any `{#if s}`, and the scope-editor branches are guarded by `showsScopeBar(tab)`, so with a system or game scope the Data, Shortcuts and Help tabs still render (REQ-SET-16, 17, read).
- Accessibility (read): tablist with aria-label, tab buttons with aria-selected, roving tabindex, tabpanel with aria-labelledby; arrows/Home/End move focus only; Enter/Space = click chooses (buttons). After a click or Enter the same button element stays (keyed each), so focus is kept; `scrollTop = 0` after `tick()`. Note for the looker: WebKit on macOS does not focus a button on mouse click; keyboard path is fine.
- Mock UI: `mock.js` not changed and the new code uses only existing api calls, so the browser build should still work (build passes); not opened in a browser.
- Decisions of the user: six tabs in order (unit); CRT/LCD/Scale2x on Display (unit); reset only the open tab with label "Reset <tab> to defaults", only on All games (unit + read); Data from the tab, from the add-games menu item and the Settings tile tooltip (read; native item missing, DEF-010); no new tile (read: SETTINGS item only changed in its title); no data-folder path or Open folder button (read: none). The handoff's "Follow … again" behaviour is consistent with Q4 but changes today's behaviour (DEF-011 notes).
- Files untouched as required: `gamepadNav.js`, `Backup.svelte`, `Storage.svelte`, `src-tauri`.

## 5. Not run, and why
No window could be driven (task rule). Unrun Look cases: REQ-SET-01 (strip visible), 04 (fit at 1280x800), 05 (sticky strip), 06 (720 px), 08 (scope kept across tabs), 09 (rows per tab for a system and a game, set/clear an override), 13 (restart keeps the tab), 14 (tile and Cmd/Ctrl+, open the remembered tab), 15 (entry points, tooltip, menu item), 17 (call count with devtools), 18 (backup/restore/export/clean really work), 19 (real pad), 20/21 (keyboard use, focus ring), 22 (looks like the app). Also not run: Windows and Linux, `svelte-check`, clippy and cargo test (no Rust change).

## 6. Traceability
| Req | Covered by | Note |
|---|---|---|
| 01 | unit (order, labels); look unrun | |
| 02 | read (`{#if}` chain, not CSS) | look unrun |
| 03 | unit (every key once; exact lists); my script | |
| 04 | NOT covered (look only) | |
| 05 | read (strip outside `.scroller`); look unrun | |
| 06 | read (overflow-x auto); look unrun | focus scroll-into-view relies on the browser |
| 07 | unit (`showsScopeBar`); read | |
| 08 | read (no `app.scope` write); look unrun | |
| 09 | unit (overridable fields per tab) + read of editor; look unrun | dead `empty` branch (trivial); DEF-011 |
| 10 | unit (`showsReset`); read (`scope.kind==='all'`) | "Follow again" per tab: DEF-011 |
| 11 | unit + my script | |
| 12 | unit (subtitles, saved flag); read (pill under `info.saved`) | |
| 13 | unit (`parseTab`); read (try/catch); restart unrun | |
| 14 | read (store unchanged for `view-settings`, tile unchanged); look unrun | |
| 15 | read (`openSettings(tab)`, tooltip, sidebar item) | native menu item missing: DEF-010 |
| 16 | read (no `{#if s}` or scope around app tabs); look unrun | |
| 17 | read (Storage only in Data branch, no other importer) | call count unrun |
| 18 | read (Backup/Storage files not in diff); behaviour unrun | |
| 19 | unit (pad geometry case; `gamepadNav.js` not in diff); look unrun | Right on Help quirk |
| 20 | unit (`moveTab`); read (roles, attributes) | aria-controls to absent panels (trivial); look unrun |
| 21 | read (`scrollTop=0`, same button kept); look unrun | |
| 22 | read (no dependency change in package.json, reduced-motion rule, CSS variables) | |
| 23 | read of UI.md and USAGE.md diff | DEF-009 |
| 24 | read + run (module, test in `npm test`, gamepad case added; tests were committed failing first) | |

## 7. Residual risks and recommendations
- The user must look at: the tab strip and spacing, the Display preview fit, the 720 px window, focus after choosing a tab, the "+" menu item, the Data tab opening and measuring once, and a backup/restore round.
- PM: decide DEF-010 with the user (native item or keep the sidebar item); decide whether "Follow … again" should reset the open tab only (current) or all.
- Fix DEF-009 and DEF-011 (copy only) before merging or accept them.
