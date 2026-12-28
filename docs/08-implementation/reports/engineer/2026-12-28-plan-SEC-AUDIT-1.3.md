---
id: SDP-SEC-AUDIT-1.3
status: draft
date: 2026-12-28
author-role: engineer
sources: docs/03-design/SEC-AUDIT-1.3/tech-design.md; docs/01-business-analysis/spec/data-files.md
links: SEC-AUDIT-1.3; SEC-AUDIT-1.2; docs/04-wbs/context/SEC-AUDIT-1.3.md
---
Role: engineer

# Implementation plan: SEC-AUDIT-1.3 with 1.2, step 1   Branch: design/SEC-AUDIT-1.3

## 1. Scope: requirements, rules, ADRs, screens
Step 1 of the TA's design, REQ-DATA-01 to 15 and 19. No ADR, no screen. Runs E1, E2, E3 on one branch, one merge: E1 must not be merged alone.

## 2. Approach: modules touched
- E1: `safe_file.rs` (`replace`, `sweep_tmp`), saving in `store.rs` through it, `logs/data.log`.
- E2: `lenient.rs`, `keep_copy`, the state per file. E3: the mark `kept`, `storage.rs`, `native_installer.rs`.
- No change to an API, a stored format, a dependency, `ports.rs`, `service.rs` or `model.rs`.

## 3. Order of work and estimate
E1 35 minutes, E2 45, E3 45. In each run: red tests, commit, code, commit, checks.

## 4. Tests
- E1: T11, T12, T14 (without the copies), T15, T17, N2, N3. The copy half of T14 needs `keep_copy`, so it goes to E2.
- The red tests run against a skeleton that does what the code does today (`std::fs::write`). Some rules hold today and must survive the rename (mode kept, read-only, link followed, error returned): those tests start green and are proved by breaking the new code.
- Existing: `vuretro-library`; its dependents `vuretro-runner` and `src-tauri`.

## 5. Risks
- A rename needs only the folder's permission: a file that may not be written is refused before the write (R11).
- `sync_all` makes a save about 4 ms (design, section 5).

## 6. Handoff conditions
After E3: clean status, fmt, clippy and tests on a clean `git archive` extract, timing numbers, one handoff report for E1 to E3.
