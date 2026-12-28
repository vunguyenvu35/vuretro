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
## E1 is done; what E2 needs
- `safe_file::replace(path, write)` and `sweep_tmp(path)`: both follow a link. `keep_copy` is not there yet; the copy half of T14 (0600 in 0700) goes with it
- `store.rs`: all saves of the two files pass `save_with(path, value, write)`; tests give it a writer that fails. It holds `saving: Mutex<()>` (one lock for both files, taken over when poisoned): put the state per file in it, and let the loads take it too. The lock is not re-entrant: a save that loads first (T18) must do so inside
- `log(file, what)` writes `<http date> library.json: <what>`; `error_kind(&e)` gives kind and number. Pass counts and names of copies only
- `read_json` still gives defaults on any error and calls `sweep_tmp`; keep that call when it goes
- Mode 000 and 0444 are refused by `replace` already. A file that can be written but not read (0200) is **not**: that is R6, in E2
- The result of the last save is not kept in the store: nothing reads it before step 2, and clippy refuses a field nobody reads. E4 adds it
- Integration test with the real `App`: `crates/library/tests/data_files.rs`
## Open, for the TA
- A full disk can also refuse the log line, so R9 is not met then until the message of step 2. Cheap cure: keep the line and write it with the next save that works
## Do not read again
- `~/Library/Application Support/dev.vuvn.vuretro`: never open it for this item
- the callers in `service.rs`: they do not change in step 1
## Left to do
- S0b BA done: spec takes in tech-design 12 (REQ-DATA-19 in step 1, REQ-DATA-20 new); exception in REQ-LO-01 of `pc-game-removal.md`
- E1 done; E2 45, E3 45, one merge (E1 is never merged alone); V1 Tester 45, C1 TA 20
- Step 2 after STEAM-STARTING-1: A1 15, D1 35, E4 45, E5 40, V2 40
