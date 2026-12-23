---
id: DEF-STEAM3-06
status: new
date: 2026-12-23
author-role: tester
sources: STEAM-1 slice 3 r6, head 402da04 (clean git archive extract)
links: docs/03-design/STEAM-1/screen-spec.md (2.6, VST-61, VST-61b), docs/05-quality/reports/tester/2026-12-23-test-steam1-slice3-r6.md
---
Role: tester

# DEF-STEAM3-06: a Steam game started by Play is never marked as open, so "Uninstall in Steam…" and the Delete key stay live while it starts or runs

- Severity: minor. The backend still refuses with `busy` and the page then shows T5c, so nothing is uninstalled. But two exact acceptance criteria fail (VST-61, VST-61b), and the page asks the backend for an uninstall it should never send.   Priority (PM): to set
- Commit: 402da04 (`feature/STEAM-1-slice3-play`).   Environment: macOS, headless Chrome on the mock build (`vite build` of the extract; the only change is a tester-side mock `steam_uninstall_game` that counts its calls, `window.__uninstCalls`).   Frequency: always (3/3 wait kinds, 1/1 running)
- Found in: slice 3 r6, the VST-61/VST-61b probe after the merge of slice 2 into slice 3.   Owner: Engineer   Status: new

## 1. Steps to reproduce
1. Build the page of 402da04 (`npm run build`) and open `index.html#library,steamgames,steamplay=w1`. `w1` holds the Play in "Starting Steam". `#...steamplay=fast` lets the game start, and the "Playing Portal 2" banner shows.
2. Click the Portal 2 card, then Play in the details panel.
3. While it waits (w1/w2/w3), or after "Started Portal 2" (fast), look at "Uninstall in Steam…" in the details panel and in the "…" menu, then press Delete twice on the focused card.
Probes: `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/probe-s3r6.mjs` and `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/probe-s3r6b.mjs`.

## 2. Expected result
- Screen spec 2.6 and VST-61: the "Uninstall in Steam…" row is disabled while the Steam game is open or starting.
- VST-61b: each Delete press gives one T5c toast ("Close Portal 2 first, then uninstall it in Steam.", info), and `steam_uninstall_game` is called 0 times.

## 3. Actual result
- In all four cases the "Uninstall in Steam…" button and the "…" menu row are enabled (`disabled: false`). The cases are steamplay=w1, w2, w3 (waiting), and fast (the "Playing Portal 2" banner is up).
- Two Delete presses gave 2 calls to `steam_uninstall_game` and 2 × T2 ("Confirm the uninstall in Steam's window.").
- Screenshot (scratch): `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/out/DEF-STEAM3-06.png`. It shows the "Playing" state, the menu with "Uninstall in Steam… ⌫" enabled, and the toast "Started Portal 2".
- With the real backend, `steam_uninstall_game` answers `busy` (`steam_game_open`), so the person gets T5c after a call: the uninstall is not done, but the row is not disabled and the call is made.

## 4. Failing test / test to add
- A page test, not only a unit test of `isOpen` with a hand-built state. Steps: press Play on a Steam game, then, while `steamWait` is set and after the Play resolves, `isOpen(app, game)` must be true, the details panel and menu rows must be disabled, and Delete must make 0 calls.
- Optionally, a ui-shots scenario for VST-61/61b on a Steam game started by Play. The existing `library:menu:steam-game` scenario passes because it does not start the game through `playSteam`.

## 5. Notes on cause (read in the code, not changed)
- `ui/src/lib/steamGames.js` `isOpen` (slice 2) is true only when `state.playing && state.playingPath === g.path`, or when `state.preparing && state.preparingPath === g.path`.
- `ui/src/lib/store.svelte.js` `playSteam` (slice 3) sets `steamWait` (through `pressSteamPlay`) and, on success, `app.playing`. It never sets `app.playingPath` or `app.preparingPath`, because only `play()` for non-Steam games sets them.
- The two slices were each right on their own branch. The merge (1d78f89) joined them without a test of the pair.
- A fix likely sets `playingPath` in `playSteam` on success and counts `steamWait.path` in `isOpen`. That is for the Engineer, to the screen spec.
