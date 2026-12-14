---
id: SDP-WIZ-ARCHIVE-S4A
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (4, 5, 6, 10, 11a step 4a, 11b rulings R1-R6 and the start brief); ADR-004; docs/01-business-analysis/spec/wiz-archive.md rev 3; docs/03-design/WIZ-ARCHIVE/screen-spec.md
links: docs/08-implementation/reports/engineer/2026-12-14-handoff-wiz-archive-step4a.md
---
Role: engineer

# Implementation plan: WIZ-ARCHIVE step 4a (look, decide, place: installed game, installer, disc)   Branch: wiz-archive-step4a
## 1. Scope
REQ-WIZA-10, 11, 12, 13(a)(b)(d), 14, 16, 17, 18, 19, 35, 55, 57, 58, plus `unsupported_disc`, the five commands and the event `pc-archive-progress` with the R4 emitter. Not in scope: lock, sweep, `.ptr`, close guard (3b); `ask` handling and `resolve_pc_archive` (4b; `ask` returns the temporary `io` issue after discarding the staging); REQ-70..72 (step 2); any `ui/` file; the storage-report change (R5, needs the Designer's string); `pe_info` ProductName and the 32/64 pair rule (E0a/E0b not run: both stay off, as the design says).
## 2. Approach
- Core (`pcprofile.rs`, `ports.rs`, `service.rs`): plain data types `ArchivePlan`, `ArchiveSpace`, `ArchiveTight`, `ArchiveOutcome`, `ArchiveChoice`, `ArchiveProgress`, `PcInstallError`; `PcInstalled.runtimes_failed`; `PcOptions.archive_formats` (empty until 5a); default-erroring `NativeInstaller` methods; `App` holds the job's cancel flag and claims `Busy`. First commit publishes these and the command list (stubs).
- `archive/plan.rs` (pure): `split_kind`, `is_nested_only`, `console_hint`, `first_guess`, `warn_after_unpack`, `has_program`.
- `archive/rank.rs` (pure, new): helper and never-program folder lists, `rank_programs` (name group, launcher demotion, depth, size, name); `is_helper` of the installer path gains the extended names and `rank_installed` calls `rank_programs` (one rule).
- `archive/decide.rs` (pure): `decide(files, name, probe)` steps 1 to 6, `propose_name`.
- `archive/emit.rs` (pure, new): R4 emitter with a `Clock` trait.
- `archive/job.rs` (new): `inspect` (list, first_guess, name in use, free space, plan) and `unpack` (run_unpack, listing of the staged tree, decide, outcome, staged `Job`); the real installer probe is injected from the adapter.
- `wine_installer.rs`: `PlaceSource {Installer, Folder{root, program, Place::{Copy, Move}}}` in `install_into`, `base_marks`, the runtimes log line, `runtimes_failed`, `install_from_job` (installer/disc: `install_game` on the staged file; game: `Folder{Move}`), staging removed on every path.
- `native_installer.rs`: the port methods and the job table. `src-tauri/commands/pc.rs` + `main.rs`: thin commands and the emitter with its timer tick.
## 3. Order of work
Commit 1: types, port, commands, stubs (`todo!()`), compiles. Commit 2: tests (red). Commits 3+: code until green. Then handoff.
## 4. Tests (first)
Pure tables for every function above (BlazBlue-shaped fixture, spec section 8 shapes, panicking probe for `.bat/.cmd/.url/.lnk/.vbs/.ps1`, ask list at most 5, `.mdf` only, `.iso` + `.nfo`); the emitter with a fake clock (first sent, at most 4 per second, last delivered, tick sends pending, never silent over 2 s); job tests on synthetic zips with a fake `FreeSpace` and fake `Volumes` (order name-in-use before space, nothing under `native/` after inspect, the only new path is `.arc-<job>`, every failure leaves the listing equal, staging gone after failure, cancel returns `Cancelled`, archive unchanged); `install_game` tests with the fake Wine and a fake winetricks: `base_marks`, success and failing verb (game added, one line, `runtimes_failed`), `Move` is a rename (same inode, no copy), staging removed after installer/disc/game, installer receives the staged file.
## 5. Risks
`run_unpack` creates the staging before the job id is known to the caller, so the first progress events cannot carry the job (`job` is optional in `ArchiveProgress`): raised to the TA. `moving` is not an event (T73 is a log line). rar, real Wine, the real 17 GB archive: not run.
## 6. Handoff conditions
fmt, clippy `-D warnings` and tests of core, library, runner; `cargo check` (and tests if feasible) of src-tauri; each check named run or skipped; deviations; not verified.
