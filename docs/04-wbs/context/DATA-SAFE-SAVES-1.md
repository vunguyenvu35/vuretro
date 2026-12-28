---
id: CONTEXT-DATA-SAFE-SAVES-1
status: draft
date: 2026-12-28
author-role: ta
sources: code of main at 5a1bedc; docs/03-design/DATA-SAFE-SAVES-1/tech-design.md
links: docs/04-wbs/backlog.md (DATA-SAFE-SAVES-1)
---
Role: ta

Context note of DATA-SAFE-SAVES-1 (process.md, PRO-37). Branch `design/DATA-SAFE-SAVES-1`.

## Read, and what it says
- `crates/runner/src/core.rs:228-247`: battery load drops read errors; the write is plain (ta)
- `crates/runner/src/files.rs:13`: states are written plainly, through the port `Files` of `play`
- `crates/play/src/session.rs:31,720`: automatic battery save every 30 s, changed or not; `:932-962` the last save; `:239` carry on
- `crates/library/src/adapters/launcher.rs:77`: Stop is a kill, so the last save does not run
- `crates/runner/Cargo.toml`: the runner already depends on `vuretro-library`
- `scripts/smoke.sh:24-29`: two headless runs, the battery must count on to 200
## Findings and decisions
- Fault confirmed by reading, with F2 to F8 beside it (ta, tech-design 1)
- `safe_file` of SEC-AUDIT-1.3 E1 becomes a public module of `library`; no new crate (ta, 3)
- Level 2, no ADR; five choices on recommendation (ta, 6 and 8)
- Same file name on two systems shares one save: new row proposed (ta, 9)
- S0 written: `docs/01-business-analysis/spec/game-saves.md`, REQ-SAVE-01 to 09, each criterion with its B test or "none" (ba)
- Q-01 to Q-05, Q-07 answered (ta, tech-design 11): S11 carry on decided by order, not by clock; S5 looked at in `launcher.rs` before the runner starts, so 05d is not taken; second copy `.srm.bak2`. Q-06 goes to the Domain expert
- F10: a runner error after 1.5 s is lost for every start error: new row proposed (ta, 9)
- Q-01: Stop does not write `.stateauto` (`session.rs` `finish`), so with carry on switched on an older state can replace a newer save at the next start (ba, reading)
- Q-02: `service.rs` `begin` shows a start error for 1.5 s only; the page ignores a later one (`onGameEvent` is used by `SaveSlots.svelte` alone) (ba, reading)
- Previews run with a scratch save folder (`launcher.rs:232`): they do not touch saves (ba)
- Revision 3 (ta): S12 Stop asks first (2b, ADR-016), S11 by kind of core, S13 (0xFF tail), S14 (`yabause`); Q-08: words now, code in E4 after option A
- Quitting vuretro leaves a console game open: no hook exists, and the runner ignores a closed output (ta, reading)
- `gl_menu.rs:82`: Cmd+Q in the game is a proper close; the Dock's Quit was not checked (ta)
## Commands and results
- Python stand-in, busy Mac: 128 KiB 8 ms, 16 MiB 25 ms median with sync (tech-design 4)
- `node scripts/docs-linkcheck.mjs`: no new problem. cargo, the app: not run
## Do not read again
- `service.rs`, `core/src/ports.rs`: not changed by this item (`watch` polls every 100 ms after Stop, so the limits fit in `Runner::poll`)
## For the Engineer of R1 (Stop)
- Read: tech-design 2b, tests A1 to A11 in 5, the R1 rows in 3; REQ-SAVE-10 (**not 10e**: Q-09 replaces it); ADR-016. Nothing else of the design
- Branch from main; do not take this one's `safe_file` or `battery.rs`: they are E1
- `launcher.rs`: `spawn` pipes stdin (`spawn_native` keeps null); `Runner` holds the pipe, the time of the first Stop, "exit seen" (set in `read_events`). `stop`: first call writes the line, later calls return; no pipe: as today; write fails: kill. `poll` kills at 3 s without `exit`, at 10 s in all; `wait` must hold the limits too
- Limits as fields of `Runner`, so that tests use short ones
- `protocol.rs`: writer and reader of the line side by side, as for `Event`
- Runner: thread started only with `--events`; an atomic flag of its own; end of input = nothing. Both `is_open` and the headless loop look at it
- `session.rs`: `finish` sends `exit` first (keep that: it is the answer). No frame run (`frames_run` 0): send `exit`, write nothing
- A1 needs a made-up core that writes at unload: extend the one of `make smoke`
- A10 goes in `crates/core/tests/service.rs`, A11 beside A2 (with the real runner, else it is not red today); `service.rs` itself does not change. If it must, stop and report
- `launcher.rs` has one writer at a time: merge before PC-HANDOFF-1 run 2b starts
- Measure and report: time from Stop to the end with the made-up core
## Left to do
- S0b, S0c done (ba): spec revision 3, REQ-SAVE-10 (Stop) for R1; Q-06, Q-08 closed. Q-09 answered (ta): a second Stop does nothing; 10e of the spec still has the old rule (ba to correct). 10b, 10i, 10k: A11, A9, A10
- User guide (C1): carry on does not work for Dreamcast and GameCube (07i)
- R1 45 (Stop, no dependency; before PC-HANDOFF-1 in `launcher.rs`; ADR-016 accepted, see its status), V0 30
- After SEC-AUDIT-1.3 step 1: E1 45, E2 40, E3 45 (after PC-HANDOFF-1 and REN-04), V1 45, C1 15. After option A: E4 30
- After the merge (ba): NFR-REL-02 in SRS, "Save RAM" in GLOSSARY and UC-05 still say "every 30 seconds and on exit"
