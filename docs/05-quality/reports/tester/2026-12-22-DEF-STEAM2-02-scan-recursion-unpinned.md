---
id: DEF-STEAM2-02
status: draft
date: 2026-12-23
author-role: tester
sources: worktree .claude/worktrees/eng-steam2 at 38e4dd0 (clean git archive extract); crates/library/src/adapters/steam/tests.rs (`steam_sources`, `the_scans_see_subfolders_and_only_skip_fixtures`); TA re-check S6 (b)
links: STEAM-1 slice 2; TEST-STEAM-1-S2-r5 (2026-12-22-test-steam1-slice2-r5.md)
---
Role: tester

# DEF-STEAM2-02 — The test named "the scans see subfolders" passes when the scans do not recurse
- Severity: trivial (test gap; the product behaviour is right)   Priority (PM): P4 (proposed)
- Commit: 38e4dd0   Environment: macOS 26, Apple Silicon, own cargo target   Frequency: always
- Found in: slice 2 round r5, mutation M3   Owner: Engineer   Status: new

## 1. Steps to reproduce
1. In a scratch copy of the 38e4dd0 extract, make `steam_sources()` in `crates/library/src/adapters/steam/tests.rs` stop descending into subfolders. Replace the block `if entry.file_name() != "fixtures" { todo.push(path); }` with a no-op.
2. `cargo test -p vuretro-library --lib adapters::steam`.

## 2. Expected result
TA re-check S6 (b) asks for both scans to cover subfolders, skipping only `fixtures/`. The test `the_scans_see_subfolders_and_only_skip_fixtures` should therefore fail when the scans do not recurse.

## 3. Actual result
All 70 Steam tests pass with the mutant, including `the_scans_see_subfolders_and_only_skip_fixtures`. The test checks only that `library.rs` is listed and that nothing under `fixtures/` is. Today the only subfolder of `adapters/steam/` is `fixtures/`, so nothing distinguishes a recursive walk from a flat one.

The behaviour itself is right at 38e4dd0. I planted `sub/planted.rs` containing `fs::read(` in a scratch copy, and `no_file_of_the_steam_path_is_read_anywhere_but_through_the_guard` failed with `sub/planted.rs has fs::read(`. The same plant passes unseen in the M3 mutant.

## 4. Failing test / test to add
Make `steam_sources()` take its root as a parameter, so a test can run it on a temp folder holding `a.rs`, `sub/b.rs` and `fixtures/c.acf`. The test should assert that it returns `a.rs` and `sub/b.rs`, and not `fixtures/c.acf`.

## 5. Notes
No risk today, because there are no subfolders with code. The gap matters only if a later refactor drops the recursion.
