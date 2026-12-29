---
id: SDP-WIZ-ARCHIVE-3B
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (3.4, 7, 11a, 11b R1, 11c 1); ADR-004; spec REQ-WIZA-43, 44; screen-spec section 5 (S14)
links: docs/08-implementation/reports/engineer/2026-12-14-handoff-wiz-archive-step3a.md
---
Role: engineer

# Implementation plan: WIZ-ARCHIVE step 3b (lock, start-up sweep, `.ptr`, close guard, `on_staged`, cancel reset)   Branch: wiz-archive-step3b

## 1. Scope
REQ-WIZA-43 (M) sweep, REQ-WIZA-44 (S) close guard, TA 11b R1 (`.ptr`), 11c point 1 (`on_staged`, job id in progress events), backlog WIZ-ARCHIVE-4A-CANCELRESET. ADR-004 C1. Not touched: 4b (ask/resolve), step 2, storage report, flag, `ui/`.

## 2. Approach (no new crate, no format change; marker v1 unchanged)
- New `crates/library/src/archive/sweep.rs`: `StagingLock` + `take_lock(pc_dir)` (`File::try_lock`, handle kept for the process life), `sweep(pc_dir, &StagingLock) -> Swept` (rules 1..6; the lock is a parameter so a sweep without the lock cannot be written), the one log line, a `Gate` (an unpack waits while the sweep runs, so the sweep never meets this process's own new staging).
- `staging.rs`: `Staging` owns an optional `.arc-<job>.ptr`; `run_unpack_with(.., on_staged)` (`run_unpack` stays as the wrapper, so no existing test changes); `.ptr` written before extraction when `moved_staging`; `remove_now`, `retire` + `delete_retired` take it away at every end of a job.
- `job.rs`: progress events of the unpack carry the job id (through `on_staged`).
- Adapter (`native_installer.rs`) + port `NativeInstaller::start_up` (default no-op) + `App::start_up`: take the lock, spawn the sweep, state `Held / Contended / Unavailable`; `unpack_pc_archive` returns `Busy` when another instance holds the lock, and waits for the gate.
- `core/service.rs`: `archive_cancel` is cleared by a drop guard (panic-safe).
- `src-tauri`: `closeguard.rs` (pure decision + strings of S14 + an `Asker` seam), `main.rs`: `start_up` in `setup`, window close and exit requests go through the guard.

## 3. Order
Red tests (stubs compile, tests fail) and commit; code; fmt/clippy/tests; handoff.

## 4. Tests (red first)
sweep.rs: lock with two handles and a stale lock file; every ADR rule 1..6 on real temp dirs with synthetic data; links; `.ptr` cases; log line; gate. staging.rs: `.ptr` lifecycle (success, failure, cancel, other volume), `on_staged`. job.rs: events carry the job id. core: panicking unpack resets the flag. adapter: Contended gives Busy; start_up sweeps leftovers. src-tauri: close-guard decisions and the S14 strings equal to the screen spec text.

## 5. Risks
Close dialog: S14 names ConfirmDialog (5b). Until 5b the guard asks with the native dialog and the exact S14 strings (interim, flagged). Cmd+Q and window close are both guarded; the GUI path is not testable here. A live `.iso-*` of the old installer flow is not gated against the sweep (see handoff).

## 6. Handoff conditions
Each check run or skipped with the reason; deviations and not-verified listed.
