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
- Open for the user: the message (A recommended), number of copies (5 recommended)
- SEC-AUDIT-1.1 must clean the password from `damaged/settings-*.json` too
## Commands and results
- Python stand-in in the scratchpad, 60 saves: 4 ms median with full sync, 493 KiB (tech-design 5)
- `node scripts/docs-linkcheck.mjs`: 142 problems before this change, all older
- cargo, npm, the app: not run
## Do not read again
- `~/Library/Application Support/dev.vuvn.vuretro`: never open it for this item
- the callers in `service.rs`: they do not change in step 1
## Left to do
- S0 BA 20, E1 45, E2 45, V1 Tester 40, C1 TA 20; step 2 (A1, D1, E3, E4, V2) after the user's yes and STEAM-STARTING-1
