---
id: CONTEXT-SCAN-UNREADABLE-1
status: draft
date: 2026-12-28
author-role: ta
sources: code of main at 5a1bedc; docs/03-design/SCAN-UNREADABLE-1/tech-design.md
links: docs/04-wbs/backlog.md (SCAN-UNREADABLE-1)
---
Role: ta

Context note of SCAN-UNREADABLE-1 (process.md, PRO-37). Designed on branch `design/DATA-SAFE-SAVES-1`.

## Read, and what it says
- `crates/library/src/scan.rs:24-28`: errors of the walk are dropped (ta)
- `crates/core/src/service.rs:686-700`: "unknown" only when the linked folder is not a folder
- `crates/library/src/adapters/storage.rs:78-86,220`: what is not in the list is offered; Clean deletes it with its saves
- `crates/core/src/detect.rs:46`: a game is recognised by its name, the file is not opened
- no scan removes anything from `library.json`
## Findings and decisions
- Fault confirmed by reading (ta, tech-design 1)
- Built into the check of SEC-AUDIT-1.3 E3 in `native_installer.rs`; no `service.rs`, no `ports.rs` (ta, 4)
- Level 1, no ADR; two choices on recommendation (ta, 6 and 7)
- A message on the library page: its own row proposed (ta, 3)
## Commands and results
- Shell, made-up folder with mode 000: is a folder, listing refused
- `node scripts/docs-linkcheck.mjs`: no new problem. cargo, the app: not run
## Do not read again
- the other callers of `scan_all`: they only show or add
## Left to do
- After SEC-AUDIT-1.3 step 1: S0 BA 10, E1 40, V1 30
