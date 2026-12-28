---
id: SDP-PC-HANDOFF-1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/PC-HANDOFF-1/tech-design.md; docs/01-business-analysis/spec/pc-quickexit.md revision 3
links: PC-HANDOFF-1 (docs/04-wbs/backlog.md); docs/04-wbs/context/PC-HANDOFF-1.md
---
Role: engineer

# Implementation plan: PC-HANDOFF-1, a game started by a launcher that ends is no longer stopped   Branch: design/PC-HANDOFF-1

## 1. Scope
REQ-QEXIT-06 and -18 to -25. ADR-007, -010 and -011 are used as they are. No screen.

## 2. Approach
As designed. `adapters/wine_procs/` holds the look at Wine's processes for every prefix; `adapters/handoff.rs` decides, over that look and a clock, whether the session is over; `Runner` in `launcher.rs` asks it. No command, event, stored format, port or dependency changes.

## 3. Order of work and estimate (minutes, from the design; not measured)

| Run | Min | Work | Tests | Starts when |
|---|---|---|---|---|
| 1b | 45 | Move the look from `adapters/steam/` to `wine_procs/{mod,matching,tie_macos,real,look}.rs`; add `ProcInfo.wine`, always false | H16 | now |
| 1a | 25 | Stand-ins and H1 in the tests of `launcher.rs`; H1 committed failing | H1 red | DATA-SAFE-SAVES-1 is merged |
| 2a | 40 | The rule for games in `wine_procs/{matching,real}.rs`; classes in `class.rs` | H12, H13, H19, H18 (table), H16 | after 1b |
| 2b | 45 | `handoff.rs`, with fakes only | H5 to H11, H17 (fake), H18, H20 to H22 | after 2a |
| 2c | 45 | `launcher.rs` follows and ends the prefix; core tests; changelog | H1 green, H2 to H4, H14, H15, H17 (real), H20 | after 1a and 2b |
| 3 | 45 | Quiet programs are let go after 10 minutes (option B); handoff report | I1 to I10 | after 2c |

Order: 1b, 2a, 2b, then 1a, 2c, 3. `main` can take the work after 1b, 2a or 2b (nothing uses the new code yet) and after 2c, never between 1a and 2c. If run 3 passes 45 minutes it is left out (option A).

## 4. Tests
- Each run writes its own tests first and commits them red. 1b is the exception: it changes no behaviour, so the existing Steam tests are its check.
- Run 1b compares before (f534724) and after: the list of tests and their results, the moved text line by line, and every changed line of `steam/tests.rs`.
- Every run: fmt, clippy and tests of `library`, `runner` and `src-tauri`, on a clean extract. 2c and 3 also `core`.

## 5. Risks
- **Steam breaks (R4).** Text is moved, not rewritten; Steam keeps its rule in every run.
- **Unused code in 2a and 2b.** Nothing calls the new parts before 2c, and `-D warnings` refuses dead code. The run says how it was solved; no blanket `allow`.
- **Real processes in tests** are the test's own stand-ins, ended by PID.

## 6. Handoff conditions
Clean `git status`, the checks of section 4 on an extract of the head commit, one handoff report after run 3. A real launcher game is tried by the user or the Tester; no run here starts Wine.
