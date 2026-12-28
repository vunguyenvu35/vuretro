---
id: ADR-017
status: proposed
date: 2026-12-29
author-role: ta
sources: docs/03-design/REN-04/tech-design.md section 3a; docs/03-design/REN-04/screen-spec.md section 2; src-tauri/src/commands/launch.rs, crates/core/src/service.rs, ui/src/lib/quickExit.js at 15f34b6, read only; ADR-007
links: REN-04 (docs/04-wbs/backlog.md); ADR-007 (amended by this one, additive); docs/02-architecture/INTERFACE-SPEC.md 2.4 (to be updated on acceptance)
---
Role: ta

# ADR-017: `game-exited` also says that the game's graphics parts could not be changed
- Status: Proposed
- Date: 2026-12-29   Proposed by (role): ta   Decided by: (open)   Links: REN-04

## Context (problem, forces, constraints)
When a game's renderer could not be changed, the person is told on the message card after the game has ended (screen spec). Run 2c sends the sentence as a line of `pc-preparing`. That event has no path, and two games can be set up at the same time, so the page cannot tell whose sentence it is. And one Play prepares twice: the second time, just before the start, sends no lines. If only that one gets DXVK, the sentence already sent is untrue.

## Options (each: pros, cons, cost)
- **A. A second key in the payload of `game-exited`:** `graphics: null | { game, text }`. Pros: it comes at the moment it is shown, with the path; it is made after the last preparation, so it is true; a start that fails sends nothing; the page keeps no state and needs no order of events. Cons: the event's meaning grows a second time. Cost: about 30 lines of Rust.
- **B. A new event** with the path and the sentence, sent during Play, an empty sentence to clear it. Pros: `game-exited` untouched. Cons: the page keeps a text for each game from Play to the end, and drops it on an error; one more event. The second preparation has to be heard for this too. Cost: the same Rust and more page (`store.svelte.js`, which PLAY-LOCK-01 changes too).
- **C. As built:** the page takes the last sentence. Cons: with two games it can name the wrong one, and it can say what is not true. Cost: none.

## Decision (one sentence)
Recommended: option A, with `graphics` always present like `quickExit`, and the sentence no longer sent as a line of `pc-preparing`.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: the page changes only where it words the card. Listeners that ignore the key keep working. Nothing is stored.
- Bad: `Running` in `crates/core` carries the lines of the last preparation.
- Follow-up: INTERFACE-SPEC 2.4 (`game-exited`, `pc-preparing`) and the index, by the TA on acceptance.
- If vuretro is quit during the game, the sentence is not shown, as with the quick exit. `logs/renderer.log` has it.

## Validation (spike, test, measurement) and results if run
Not built. Planned: `ui/src/lib/gameExited.contract.json`, written by the Rust test and read by the page's test (R28, R29 of the tech design).

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
From reading the code only. No app, game or Wine was started.

## Conditions for revisiting
A third thing to say at the end of a game (then a list of messages, not a third key); the sentence wanted during the game; two games that may be open at once.
