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
- S0 written: lines 03a to 03h under REQ-LO-03 in `docs/01-business-analysis/spec/pc-game-removal.md`, Q-04 to Q-06 there (ba); all three answered: yes, log now, yes (ta, tech-design 9)
- Branch `design/SEC-AUDIT-1.3` adds lines under REQ-LO-01 and changes the front matter of that file: this branch leaves both alone, so the two should merge without a conflict; not tried (ba)
## Commands and results
- Shell, made-up folder with mode 000: is a folder, listing refused
- `node scripts/docs-linkcheck.mjs`: no new problem. cargo, the app: not run
## Do not read again
- the other callers of `scan_all`: they only show or add
## Left to do
- S0b done: 03c and 03h changed, 03i (log) new, Q-04 to Q-06 closed (ba)
- E1 done 2026-12-29 (engineer), waits for V1, 30
## E1 (engineer, 2026-12-29, branch `fix/SCAN-UNREADABLE-1`)
- The design still fits the code after SEC-AUDIT-1.3 step 1: its check is `if_complete` in `native_installer.rs`. No `service.rs`, `ports.rs` or `wine_installer.rs`
- The defect was reproduced: with a closed linked folder, `road-rash` was offered and Clean deleted it with its save
- `scan_listed` in `scan.rs` gives the games and the listing from one walk; `scan` is its first half
- The check also runs when the service already says "unknown" (a missing linked folder), or 03i would have no line for it
- Tests: `crates/library/tests/unread_folders.rs`; the bed of `kept_games.rs` now has a `roms/` folder, because a missing one is "not known"
- For the TA: five points in the handoff, section 4: `docs/08-implementation/reports/engineer/2026-12-29-handoff-SCAN-UNREADABLE-1.md`
