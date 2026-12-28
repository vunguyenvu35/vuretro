---
id: CONTEXT-SEC-AUDIT-1.3
status: draft
date: 2026-12-28
author-role: ta
sources: code of main at 9622034; docs/03-design/SEC-AUDIT-1.3/tech-design.md
links: docs/04-wbs/backlog.md (SEC-AUDIT-1.3, SEC-AUDIT-1.2)
---
Role: ta

Context note of SEC-AUDIT-1.3 with 1.2 (process.md, PRO-37). Branch `design/SEC-AUDIT-1.3`.

## Read, and what it says
- `crates/library/src/adapters/store.rs:22-36`: `write_json` drops every error; `read_json` turns every error into the defaults (ta)
- `crates/core/src/model.rs:80-83`: three fields of `GameMeta` have no serde default; `Settings` `:10`
- `crates/core/src/service.rs:327-328` load at start; `:428-429` load again after a restore; `:659-665` the only two save helpers, each holding the lock of its data while it saves, so saves in one process are in order
- `crates/core/src/ports.rs:18-21`: the two saves return nothing
- `crates/core/src/service.rs:686` with `storage.rs:78-86`: without `rom_dir`, linked Windows games can look left behind
- `src-tauri/src/main.rs`: no logger and no single-instance guard in the app process
- `crates/core/src/backup.rs:13`: a backup takes exact names, so `damaged/` stays out
## Findings and decisions
- The reported fault is real, by reading (ta); T2 and T7 must show it red
- Rename alone is unsafe for a file that cannot be read: E1 and E2 are merged together (ta, tech-design 1, 8)
- Level 2; no ADR for step 1; a short ADR-014 for step 2 if the user wants the message (ta, tech-design 4)
- Choice 5 (the person unlinks or changes the folder: marks too) approved by the user in chat, 2026-12-28, "Thôi mời dọn"; changes Q2 = a of 2026-12-07. The other five on recommendation, for the final review (tech-design 10)
- SEC-AUDIT-1.1 must clean the password from `damaged/settings-*.json` too
- Spec written: `docs/01-business-analysis/spec/data-files.md`, REQ-DATA-01 to 19, Q-01 to Q-07; decided on recommendation, for the final review, not approved by the user (ba)
- Before revision 2, R14 lasted one run only: after a settings save and a restart, Disk space can again offer the linked folder's Windows games, with their saves; read in `service.rs:686`, `storage.rs:73-86` (ba, Q-01)
- Tests the design lacks: N1 to N3 (step 1), N4 to N11 (step 2), listed in the spec (ba)
- Q-01 to Q-07 answered (ta, tech-design 12). Q-01: mark `kept` in each folder of `native/pc` when the linked folder is no longer known, never removed by the app; second check in `native_installer.rs:425-437`; no `service.rs`; run E3, step 1 (ta, 2a)
- The same offer comes today when the person unlinks a folder: protected too, changes REQ-LO-01 (ta, choice 5)
- N1 to N11 accepted, N12 to N22 added; Q-08 yes (ta, tech-design 6)
## Commands and results
- Python stand-in in the scratchpad, 60 saves: 4 ms median with full sync, 493 KiB (tech-design 5)
- `node scripts/docs-linkcheck.mjs`: 142 problems before this change, all older
- npm, the app: not run
- E1 (engineer, 2026-12-28), tests c702e63: 13 of 17 new tests red on the behaviour of before; code a23c98f. The other four guard what held already; mode, read-only and link were proved by breaking the code, 9 breaks, all caught
- Really full small disk images (16 MB, HFS+ and ExFAT, removed again): old file whole, no temporary file, the next save works. **On HFS+ the line in `data.log` could not be written either: the same disk is full**
- E2 (engineer, 2026-12-28), tests b0b55fa: 21 of 22 new tests red (N1 held already); code 2e32204; 9 breaks of the code, all caught after one test was made stronger
- **Timing of section 5 not measured:** the Mac had a load of 35 to 80. The test is there: `cargo test --release -p vuretro-library --test data_files -- --ignored --nocapture budget`
- E3 (engineer, 2026-12-28), tests a3f4fcf: 10 of 11 new tests red (N16 held already). `kept_games.rs`; one line of N13 was corrected in the code commit: after a new start a healthy file names the link again, so a folder that no game uses may be offered
- The checks of E1 and E2 ran in the shared `cargo-target/root`; they were repeated with E3 in `cargo-target/sec-audit-13`
- E3 at 75b2f22, own target folder: clippy clean (library, runner). Breaks of the code: 2 of 10 done, both caught. **Left for the handoff run:** the other 8, `vuretro-runner` tests, `cargo check` in src-tauri, the clean extract, the timing (only with a load under 15)
## How step 1 is built (for the Tester, the TA and E4)
- `store.rs`: one lock `files` holds a `State` per file, the linked folder of the file, `marks_due` and the lines the log could not take. It is not re-entrant
- Load: `look` = `read_and_copy`, then `looked` (settings: decides if marks are due and makes them at once). Save: `may_write_over`, `before_write` (marks), `safe_file::replace`, `written`
- `Read` says how much was understood: `Whole`, `Newer`, `Lost`; `known_link` turns it into "the link is certain or not", for the store and for the second check
- `storage.rs`: `protect_all`, `is_kept`. `native_installer.rs`: `if_complete` is the second check
- Tests, public API only: `data_files.rs` (R1 to R13), `kept_games.rs` (R14)
## For the TA: add to the design
- **R9, accepted by the coordinator 2026-12-28:** a full disk can also refuse the log line. It then waits in memory (8 lines at most, the first ones; a line that waits already is not repeated) and is written with the next line or the next save that works. It keeps the time of the failure
- **R10:** a new copy is always named after the newest one, also when the clock was set back; else the next copy would push it out before older ones
- **R6:** a file that can be read again is still not written over before it is loaded again: memory holds defaults, not its content
- R9's "state kept in the store" (the result of the last save) comes with E4: nothing reads it before
- **R14, when:** the marks are made at the load already, as the copies are, not only before the next save: a restored file is good and may never be saved. A failed try at the load writes no log line; the save after it does
## Do not read again
- `~/Library/Application Support/dev.vuvn.vuretro`: never open it for this item
- the callers in `service.rs`: they do not change in step 1
## Left to do
- S0b BA done: spec takes in tech-design 12 (REQ-DATA-19 in step 1, REQ-DATA-20 new); exception in REQ-LO-01 of `pc-game-removal.md`
- E1, E2, E3 done; the one handoff 25 (clean extract, timing), one merge; V1 Tester 45, C1 TA 20
- Step 2 after STEAM-STARTING-1: A1 15, D1 35, E4 45, E5 40, V2 40
