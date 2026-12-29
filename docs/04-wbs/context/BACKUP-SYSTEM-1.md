---
id: CONTEXT-BACKUP-SYSTEM-1
status: draft
date: 2026-12-29
author-role: ba
sources: docs/01-business-analysis/spec/backup.md
links: docs/04-wbs/backlog.md (BACKUP-SYSTEM-1, BACKUP-WORDS-1)
---
Context note of BACKUP-SYSTEM-1 with BACKUP-WORDS-1 (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## Read, and what it says
- `docs/01-business-analysis/reports/domain-expert/2026-12-29-research-memory-cards-in-backup.md`: names, sizes, when the cores write; read in source, not run (domain expert)
- `crates/core/src/backup.rs`: `FORMAT` 1, `ALLOWED`, `includes()`, `restore_target()` looks at the first folder only (ba, read)
- `crates/library/src/adapters/archive.rs`: backup walks each include with links not followed and drops folders it cannot open without a word; restore writes settings and library in one step, all others in place (ba, read)
- `crates/core/src/service.rs`: `create_backup` and `restore_backup` do not look at `playing`; `begin` takes the one place; `set_up_for_play` covers a Windows game in set-up (ba, read)
- `ui/src/components/Backup.svelte`: all texts of the box; the page reloads 0.9 s after a restore; `includes` decides the word "saves" in the question (ba, read)
## Findings and decisions
- P-34 = B (user, CD-046 section 12): cards in, words clear, Windows and Steam saves not added
- Dreamcast and PS2 games are locked today: `HARDWARE_RENDERER = false` (`service.rs`), `blocked_reason` (`model.rs`). `launch_game` itself does not check it; the page does (ba, read; spec Q-01, Q-07)
- Out of scope, seen on the way: `create_backup` empties an existing file of the chosen name before the new backup is whole, and deletes it on failure. The offered name changes only once a day, so a failed second backup of a day can destroy the first. For the backlog
- Scope decided by the user, 2026-12-29: "Làm cả thẻ nhớ": cards, words, and BACKUP-OVERWRITE-1
- `App::core_options` also starts a core with a game, with the real `system` and `saves` (`service.rs`; ta, read)
- On a Mac a path answers to other upper and lower case: list the folder and compare names (ta)
- A backup holds no saves of native games, only the list of added programs in `settings.json` (`service.rs` `launch_native`, `launcher.rs` `spawn_native`; ta, read). Rulings on the screen spec: tech-design 4 and 9
- BACKUP-SAVES-SKIPPED-1 (user, 2026-12-29, "Sửa luôn"): tech-design 2a, run B1b after B1. `cards_left_out` is now `left_out`, for all places; `restore_backup` gets the path of the safety copy. `native/pc` is not in a backup (ta)
- B1b, rulings (ta, 2026-12-29, tech-design 2a): an incomplete backup goes beside the older file (09g); `missing` empty with `missing_more` 1 = the list cannot be read; refusals are whole texts until B4; two runs, B1b-1 and B1b-2, merged only together
## Commands and results
- none (no shell)
- B1 (engineer, 2026-12-29): O1 to O10 done, tested head be2c2cdc; results in the handoff `2026-12-29-handoff-BACKUP-OVERWRITE-1.md`. B2 to B6 not begun, deferred at the user's word
- A test can step into `ZipBackup::create` through `Step` (after each file, and with the finished zip)
- `safe_file::replace` gives a file that can be read back; SEC-AUDIT-1.1 (P8) needs the same
- B1b-1 (engineer, 2026-12-29), branch `design/BACKUP-SAVES-SKIPPED-1`: S1 to S8, S12 to S14; tests in `crates/library/src/adapters/archive/incomplete.rs`, `crates/core/tests/service.rs`, `core/src/backup.rs`. **Not into main without B1b-2**
- For B1b-2: `Archive::restore_backup(src, safety)` gets the path that the safety copy really has; the adapter does not use it yet (`_safety`)
- For B1b-2: `App::restore_backup` has a guard for the time between: a safety copy that lacks anything is removed and the restore refused with the text of `no_safety_copy`. Replace it by 10d; the test `a_safety_copy_that_lacks_something_stops_the_restore` and the first part of `library/tests/backup_safety.rs` go with it
- For B1b-2: `no_safety_copy` does not know `NOTHING_READ` yet (3c, last refusal); the safety copy has no `covers` yet (10e); page, mock, guide and CHANGELOG are not begun. `inspect_backup` answers `BackupContents` (the fields of the manifest as before, and `missing`, `missing_more`)
- `LeftOut::new` makes `place`; words are never read from a backup file. `safe_file::replace_or_beside` takes a free name; `Step` in `archive.rs` lets a test step in before a file is opened, and before each part is read or written
- Tests need a temporary HOME (with CARGO_HOME and RUSTUP_HOME kept) until SEC-AUDIT-1.3 step 2 is merged
## Do not read again
- CD-046 other sections: only section 12 concerns this item
## Left to do
- technical design: done (ta, 2026-12-29), `docs/03-design/BACKUP-SYSTEM-1/tech-design.md`, ADR-018 Proposed. Runs B1 to B6; B1 can start now, B4 waits for WIZ-ARCHIVE 3b, B5 for step 2 of SEC-AUDIT-1.3 and the Designer; SEC-AUDIT-1.1 after all
- REQ-BACKUP-09 (tech-design 8) into the spec: ba
- texts T1 to T9: designer
- tests, code, guide lines listed in the spec: engineer; then tester
