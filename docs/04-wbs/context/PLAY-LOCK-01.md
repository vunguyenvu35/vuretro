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

