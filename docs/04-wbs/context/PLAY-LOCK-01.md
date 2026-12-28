---
id: CONTEXT-PLAY-LOCK-01
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/PLAY-LOCK-01/tech-design.md
links: docs/04-wbs/backlog.md (PLAY-LOCK-01), docs/08-implementation/reports/engineer/2026-12-29-plan-PLAY-LOCK-01.md
---
Context note of PLAY-LOCK-01 (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## Read, and what it says (main at 395cddc)
- The slot: `playing` in `crates/core/src/service.rs`; taken and handed over in `begin()`, freed by the guard `Slot` or `finish()`. All five kinds of game pass `begin()`.
- The slot's title is the file name (`start`, `launch_pc`) or Steam's name, not the person's name for the game: corrections T1 to T4 are in the plan, section 2.
- `finish()` frees the slot before `game-exited` is sent (`src-tauri/src/commands/launch.rs`, `watch`): a refresh on that event sees `null`.
- `prepare_pc` and the download of a core run before `begin()`: not in the slot.

## Run 1 (engineer, 2026-12-29): Rust
- `InSlot { title, key, open }` in `service.rs`, `PlayingView` in `model.rs`, `Overview.playing`; asked last in `overview()`, after the scan.
- Tests: `crates/core/tests/play_lock/service.rs`; the waiting Steam game in `tests/steam_play/service.rs`. They read the JSON.

## Run 2 (engineer, 2026-12-29): what the page knows
- `ui/src/lib/playLock.js`: `busy(app)` is the one question every control asks: `{ kind, key, title }` or null. `refusal(app, key)` gives the line of a press; `line: null` is the busy game's own Play.
- `mayPlay` in `store.svelte.js` is the first line of `play`, `playNative` and `runDemo`: every entry point that calls them is locked already. Runs 3 and 4 add the looks; Home must act before it calls `play` (focus, not a toast).
- `app.launching` has an `id` when a press waits, `restored` after a reload. `refresh()` raises `playEpoch`: only the newest question may set the open game.
- A native game's key is `native:<id>`, the demo's is `null`; its title is `Demo` (constant `DEMO`), the slot says `demo`.
- The mock keeps the slot: Play sets it, `stop_game` and every `game-exited` clear it. `#library,playing=<key>`, `playing=demo`, `playing=starting-<key>` are the reload shots.
- `playLock.test.js` runs the real store on Vite's server side, with a backend of the test behind `api`.
- `quickExit.test.js` fixes the text of the `game-exited` handler in `App.svelte`: leave its first four lines.

## Commands
- `node --test ui/src/lib/playLock.test.js`; `cargo test -p vuretro-core --test service play_lock`; `npm run build`, then `node scripts/ui-shots.mjs --item PLAY-LOCK-01 --out <scratch> home:keys` (one scenario at a time).

## Left to do
- Runs 3, 4 and 5 of the plan. `playingNote` loses its last reader with the banner's new second line (run 3).
- For the TA: T1 to T7 of the plan, section 2. For the Designer: T8.
