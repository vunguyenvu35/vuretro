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

## Run 3 (engineer, 2026-12-29): Library and the shared places
- `playLook(app, key)` gives a control its words and shape, `lockNote(app, key)` the reason for a menu, a cover or a save slot. `.btn.held` (app.css) and `LockLabel.svelte` draw it.
- The game menu's rows read the lock while the menu is open (getters in `lockPlay`, `gameMenu.js`).
- Off Home the toasts stand on the Playing banner (`above` of `Toasts.svelte`): before, the reason covered Stop for its 4 s.

## Run 4 (engineer, 2026-12-29): Home
- `press(from)` in `Home.svelte` is the one way in for the pill and the tile. `homePill` (playLock.js) says what the pill is, `shelfHolding` (homeShelf.js) where the open game is.
- `home.starting` is gone: `busy(app)` says it. The pill keeps the focus through start, open and end.
- `ConfirmDialog`: `glyph: 'warn'`; a click beside it no longer takes the focus away afterwards.
- The pill unlocks from `game-exited` or an overview, never from the press of Stop.

## Run 4b (engineer, 2026-12-29): the set-up before Play
- `prepare_pc` holds the claim `play:<path>` in `installing`; `set_up_for_play` in `service.rs` reads it when the slot is empty.

## Commands
- `node --test ui/src/lib/playLock.test.js ui/src/lib/playLock.render.test.js ui/src/lib/playLock.home.test.js`; `cargo test -p vuretro-core --test service play_lock`.
- `npm run build`, then one scenario at a time: `node scripts/ui-shots.mjs --item PLAY-LOCK-01 --out <scratch> library:play-lock:grid` (also list, menu, starting, native, welcome) and `home:play-lock:open` (also confirm, other, jump, menu, demo, starting, steam-wait, welcome); `--size 1000x640`.
- The page has more scenarios: `library:play-lock:wizard`, `:wizard-end`, `home:play-lock:demo-message`.

## Run 5 (engineer, 2026-12-29)
- `npm test` hung now and then, in any test that starts a Vite server, not only in this item's. Under a stress run (the 16 Vite test files side by side) 6 of about 18 rounds hung; the process had nothing left but its pipes, so it waited for a promise that never ends. `vite.config.js` now starts no packages scan, watcher or socket when Node's test runner runs it (`NODE_TEST_CONTEXT`): 0 of 10 rounds. Which of the three it was is not known.
- `playLock.test.js` left real timers of 5 s behind; it has one fake clock now.
- The Playing banner tells App (`canStop`) whether it has its Stop: Toasts and the quick-exit card follow it.
- `playingNote` is gone; `quickExit.test.js` no longer expects it.
- With PC-HANDOFF-1: `crates/library/src/adapters/launcher/follow.rs`, `the_other_games_stay_locked_until_the_game_that_a_launcher_started_has_ended` (the real App and real processes, no Wine).
- Builds: one at a time through `lockf` on `.claude/cargo-target/.one-build`, with `taskpolicy -c utility` and 3 jobs (the user's Mac gets hot).
