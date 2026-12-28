---
id: SDP-PLAY-LOCK-01
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/01-business-analysis/spec/play-lock.md (REQ-LOCK-01..14); docs/03-design/PLAY-LOCK-01/tech-design.md, tech-note.md and screen-spec.md; code of main at 395cddc, read only
links: docs/04-wbs/backlog.md (PLAY-LOCK-01), docs/04-wbs/context/PLAY-LOCK-01.md
---
Role: engineer

# Implementation plan: PLAY-LOCK-01, one game at a time, shown before the press   Branch: feat/PLAY-LOCK-01

No older branch of the item exists; only its documents were on `main`.

## 1. Scope
REQ-LOCK-01 to 14, screen spec sections 4 to 9, CD-036. One additive field in the data of `get_overview`: a line in INTERFACE-SPEC, no ADR (decided on recommendation, option A plan, question 5). Not in scope: a guard for the installers (design section 1) and for Restore while a game runs (R2).

## 2. Approach
- Rust, only `vuretro-core`: the playing slot holds title, key and `open`; `Overview.playing` is a copy of it. No command, event, timer or stored format.
- Page: one pure module `ui/src/lib/playLock.js` decides what is locked and why; the store feeds it; every control asks it.

### Does the design still fit `main` at 395cddc? Yes, with these corrections (for the TA)
| # | Design | Found | Correction taken |
|---|---|---|---|
| T1 | 2.3: `{open: true}` sets `playing = title` | The slot's title is the file name (console, Windows) or Steam's own name; the page shows the person's name for the game. `refresh()` runs after every Play, so the banner would change its title a moment after the start | The page takes the title of the library game with that key, and the slot's title only when the library does not list it. Rust as designed |
| T2 | 2.2: the demo's title is `demo`; who supplies `Demo` was left open | Screen spec S19, WP-D6: never `demo` | The page says `Demo` for the key `null`. The slot keeps `demo`, so the refusal is unchanged (REQ-LOCK-08) |
| T3 | 2.2: key `track.clone().or(demo_key)` | The demo's key is `None` | `track.clone()` |
| T4 | 6: the tests go into `crates/core/tests/service.rs` | PC-HANDOFF-1 changes that file now | They are in `crates/core/tests/play_lock/service.rs`; `service.rs` gets three added lines |
| T5 | 2.3: `playEpoch` goes up at every `game-exited` | A test of PC-QUICKEXIT-1 fixes the text of that handler in `App.svelte`; it calls `refresh()` at once | `refresh()` itself raises the counter: only the newest question may say which game is open. This also orders two overlapping questions, which the design did not |
| T6 | 2.3: a restored `steamWait` has `since: now` | Screen spec 4.6 (R4, rule 1) wants the card at once | `since: 0` |
| T7 | 2.3: after a reload during a Windows set-up, "the next `pc-preparing` line" brings the lock | The same lines come from "Retry Windows components", which must not lock (P-03) | The lines do not lock. At `pc-prepared` with no press waiting, the page asks at once and again after 5 s, so it finds the game once it is open |
| T8 | For the Designer: section 7 has no line for a press while another game is starting (S3 says "is open") | | The toast is the button's own text S6, `Starting <title>…` |

Steam sign (STEAM-STARTING-1), safe saving (SEC-AUDIT-1.3), DATA-SAFE-SAVES-1 and REN-04 do not change the slot, `begin()`, `finish()` or `steamOpened()` in a way that matters here.

## 3. Order of work and estimate
| Run | Content | Estimate | State |
|---|---|---|---|
| 1 | Rust: tests red, the slot, `Overview.playing`, INTERFACE-SPEC | 20 min | done |
| 2 | Page state: `playLock.js` (busy, refusal, reconcile), the store (`play`, `playSteam`, `playNative`, `runDemo`, `refresh`, `onPrepared`), the lost race S7, the mock's slot and `#playing=` | 40 min | done |
| 3 | Library and the shared places: buttons, Continue card, save slots, list and grid (dim after 300 ms, badge), game menu with its note row, wizard, native games, demo; the banner's second line | 40 min | open |
| 4 | Home: the pill's cases, focus and widening of the shelf, the Stop confirm, the banner's button only without a tile, W2b on a restored Steam wait card | 40 min | open |
| 5 | Screenshots of the real page (`ui-shots`), guide, UI.md, changelog, trace documents, checks on a clean extract, handoff | 40 min | open |

Total about 3 h in five runs; runs 1 and 2 took about 10 min together with the reading, so 3 to 5 may be much shorter. They go one after the other (they share `store.svelte.js`, `gameMenu.js` and `mock.js`), so no child agents. Each ends green. **Merge only after run 5**: after run 2 the page keeps a lock that works at every Play press, but the controls do not look locked yet, and Home stays silent.

## 4. Tests
- Existing: all of `vuretro-core` unchanged (`only_one_game_can_be_open_at_a_time` guards the refusal); `npm test`.
- New, red first: `crates/core/tests/play_lock/service.rs` (console, stop, Windows, native, demo, failed and early end, JSON shape) and two in `steam_play/service.rs` (waiting, open, cancelled, failed); `playLock.test.js`; a test per entry point of REQ-LOCK-01; render tests for the pill, the Library button and the banner.

## 5. Risks
- An old overview that arrives after a newer event: the counter `playEpoch` of design 2.3; tested with answers out of order.
- SEC-AUDIT-1.3 step 2 and WIZ-ARCHIVE 3b and 4b touch the same page files and `service.rs`: not beside this item.
- PC-HANDOFF-1 adds lines to `crates/core/tests/service.rs`; no conflict is expected (other places).

## 6. Handoff conditions
fmt, clippy (`-D warnings`) and tests of `vuretro-core` and its dependents, `npm test` and the build on a clean extract of the head; screenshots saved; the context note current; nothing left in `git status`.
