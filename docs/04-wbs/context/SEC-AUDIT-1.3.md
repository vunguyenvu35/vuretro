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
- E3 (engineer, 2026-12-28), tests a3f4fcf: 10 of 11 new tests red (N16 held already). `kept_games.rs`; one line of N13 was corrected in the code commit: after a new start a healthy file names the link again, so a folder that no game uses may be offered
- Handoff run: main 876b1c8 merged in; code head bddaab2; a mark that fails at a load is logged (`games not marked`). All 10 breaks of E3 caught; scoped checks green on a clean extract. Results: `docs/08-implementation/reports/engineer/2026-12-28-handoff-SEC-AUDIT-1.3-r1.md`
- Time budget, release, load 1.6 before the build, p95: save 5.3 ms, good load 7.5 ms, damaged load 42.6 ms (2,000 games)
- E3b (engineer): tests ee7a3b2, all 9 red; code 6b067fb with main 219bf81; 10 breaks caught; clean extract green. Handoff: `2026-12-28-handoff-SEC-AUDIT-1.3-r2.md`. `Clean` is now set only by a load that worked, a copy, or a save that worked; `store::protect_before_new_settings` serves the restore (SEC-AUDIT-1.1 E3 changes the bytes of its step 1 in `archive.rs`)
## How step 1 is built (for the Tester, the TA and E4)
- `store.rs`: one lock `files` holds a `State` per file, the linked folder of the file, `marks_due` and the lines the log could not take. It is not re-entrant
- Load: `look` = `read_and_copy`, then `looked` (settings: decides if marks are due and makes them at once). Save: `may_write_over`, `before_write` (marks), `safe_file::replace`, `written`
- `Read` says how much was understood: `Whole`, `Newer`, `Lost`; `known_link` turns it into "the link is certain or not", for the store and for the second check
- `storage.rs`: `protect_all`, `is_kept`. `native_installer.rs`: `if_complete` is the second check
- Tests, public API only: `data_files.rs` (R1 to R13), `kept_games.rs` (R14)
## After the first test (FAIL r1: D1, D2 major)
- The four additions of the handoff are in the design (R6, R9, R10, 2a) (ta)
- Rules for D1 to D5, how to build them and the restore order: tech-design 13 and 2a; tests N23 to N29 in 6. No `service.rs` (ta)
- `archive.rs` is new in this item; SEC-AUDIT-1.1 E3 changes the restore too and is built on this
## Do not read again
- `~/Library/Application Support/dev.vuvn.vuretro`: never open it for this item
- the callers in `service.rs`: they do not change in step 1
## Left to do
- S0b BA done: spec takes in tech-design 12 (REQ-DATA-19 in step 1, REQ-DATA-20 new); exception in REQ-LO-01 of `pc-game-removal.md`
- E1, E2, E3 and their handoff done; V1 r1 FAIL. E3b done. V1b Tester 25, then one merge; C1 TA 15 (conformance done)
- Step 2 (ta, 2026-12-29): tech-design 14, ADR-014 Proposed. E4 to E6 done (below), E7 40, V2 45, C2 20
## Step 2, what to know
- Q-09 settled: an empty `native/pc/.link-unsaved` while a link is not saved; next start marks, then removes it. Four limits in 14.2
- `pending` must be cleared by a load, or closing after a restore writes old values over the restored files (N39)
- Spec wording for the BA: 14.9
## Paused after E4 (engineer, 2026-12-29, at the user's word)
- **Done:** E4, rule R16 (`store.rs` `not_written`, `forget_unsaved_link`, `note_unsaved_link`; `storage.rs`; `if_complete`). Tests N30 to N37 and two more in `kept_games.rs`, red first
- **N32 is red today only for a game folder made after the change.** One that is there already is marked by step 1 before the write fails: that test is a guard. The spec (21a) calls N32 red without this (ta, ba)
- **These tests need a game in the app's own library:** an empty one with no link offers nothing (SCAN-UNREADABLE-1), and they would pass for that reason
- When the note cannot be made, each later failed try marks the folders again; the log has one line
- The shared build folder can hold another checkout's `vuretro-core`: `touch` the sources inside the lock, not before it
## E5 (engineer, 2026-12-29): what E6 needs
- From `vuretro_library::adapters`: `JsonStore::health(&self) -> DataHealth` (take it in `main.rs` **before** the store is boxed for `App`); `DataHealth` is `Clone + Send + Sync`: `notices() -> DataNotices`, `on_change(impl Fn(&DataNotices) + Send + Sync + 'static)`, `retry_within(Duration)`
- `DataNotices { seq, start, unsaved }` is `Serialize` with the names of 14.4 (`diskFull`, `notMarked`...); `id` is a number, unique over both lists
- One listener: a second `on_change` replaces the first. It runs on the thread of the save, no store lock held; it only emits, never calls `App`. Events can come out of order: `seq`. Loads are done before a listener can be set: the page asks once
- The last try: `retry_within`, called only through `Shell::save_before_closing` (E6)
- Inside: `Files.waiting_settings`, `waiting_library` are the design's `pending`; `look` (every load) clears them; `try_save(.., asked)`: `asked = false` is our own new try, not counted, and logged only when its cause is new. Tests: `data_health/tests.rs`

## Step 2, the notices (designer, 2026-12-29, branch design/NOTICES-RESUME)
- Screen spec: `docs/03-design/SEC-AUDIT-1.3/screen-spec.md`, criteria VDN-1 to 20; final revision (4), in line with tech-design 14.4 and 14.5 at f83f932 (branch design/SEC-AUDIT-1.3-S2) and the BA's final 16a to 18f; no request is open
- The card counts as the message card (`QuickExitCard`) for `cardLift`, `--qx-lift` and the order of cards; new places only on Home without games (`HomeEmpty.svelte`)
- `Backup.svelte` reloads the page after a restore: that load drops what waited, so no "saved now" toast during a restore

## E6 (engineer, 2026-12-29): what E7, V2 and C2 need
- **Every `cargo test` gets a temporary HOME** (keep `CARGO_HOME`, `RUSTUP_HOME`): up to E6 a test in `tile_icon.rs` read two real games of this Mac (TEST-REAL-HOME-1)
- Page: `api.dataNotices()`, `api.onDataNotice(fn)` (subscribe, ask, keep the highest `seq`). Contract: `ui/src/lib/dataNotices.contract.json`, made by `src-tauri/src/commands/data.rs`. Show in folder: `api.reveal(show)`
- Mock: `#data=<case>` (`dataNotices.fixtures.js`), then `globalThis.dataMock`: `fail(file, why)`, `save(file)`, `copied(file)`, `found(file, kind, ..)`
- The last try is made once for each run of the app (`closeguard::LastTry`, a second caller waits for the first): at `Exit::Allow`, before `app.restart()`, and at `RunEvent::Exit`
- Read in tauri 2.12.6: `restart()` off the main thread, as here, sends `ExitRequested` and `Exit`; when that fails it restarts with no event. Quit in the Dock and a logout send only `Exit` (tao, `applicationWillTerminate`)
- **For C2, deviations:** (1) `JsonStore` keeps its own `paths` beside the `Arc`; (2) own new tries are logged only for a new cause; (3) one listener; (4) `id` is a number; (5) an invalid byte counts its library entry as damaged; (6) the last try has a third place, `RunEvent::Exit`, and is made once
