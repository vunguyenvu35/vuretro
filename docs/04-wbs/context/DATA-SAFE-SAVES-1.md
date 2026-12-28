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
## Commands and results
- Python stand-in, busy Mac: 128 KiB 8 ms, 16 MiB 25 ms median with sync (tech-design 4)
- `node scripts/docs-linkcheck.mjs`: no new problem. cargo, the app: not run
## Do not read again
- `service.rs`, `core/src/ports.rs`: not changed by this item
## Left to do
- S0b BA 15: spec takes in tech-design 11
- After SEC-AUDIT-1.3 step 1: E1 45, E2 40, E3 40 (`launcher.rs`: not beside PC-HANDOFF-1), V1 45, C1 15
- After the merge (ba): NFR-REL-02 in SRS, "Save RAM" in GLOSSARY and UC-05 still say "every 30 seconds and on exit"
