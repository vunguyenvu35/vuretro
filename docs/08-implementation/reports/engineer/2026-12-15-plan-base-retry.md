---
id: SDP-BASE-RETRY
status: draft
date: 2026-12-15
author-role: engineer
sources: docs/01-business-analysis/spec/base-runtimes-retry.md; docs/06-governance/decisions/CD-024.md; docs/03-design/BASE-RETRY/screen-spec.md (Designer, draft); the TA's tech-design.md did not exist when this was written
links: BASE-RETRY, BASE-CABEXTRACT (backlog); crates/library/src/adapters/wine_installer.rs
---
Role: engineer

# Implementation plan — BASE-RETRY a failed base verb is recorded, logged and retryable   Branch: defect/BASE-RETRY-failed-base-verb

## 1. Scope: requirements, rules, ADRs, screens
- In: REQ-BASE-01 (record), 02 (per-game log), 03 (manual retry, one automatic try per engine change), 04 (text, with the Designer's screen spec), 05 (old `ready` files, recipe verbs unchanged), 06 (no change of who gets the base set).
- Not in this plan: REQ-BASE-07..11 (cabextract) belong to BASE-CABEXTRACT; `BASE-RETRY` only has to leave the failure-reason seam (tool vs verb failure, REQ-BASE-08) open.
- ADR: none proposed. The new mark in `ready` is a stored format: the TA decides its spelling and whether it needs an ADR. The tests isolate the spelling (`failed_mark`, `without_failed` in the test module).
- Screens: the Designer's screen-spec (menu item "Retry Windows components", a notice variant of the setup card). UI work waits for the TA's design and the approved spec.

## 2. Approach (provisional until the TA's design)
- `wine_installer.rs`: `pending_base_verbs` also skips a verb that has the failed mark (`nobase` still wins). `apply_winetricks` marks a failed base verb instead of only logging it; recipe verbs still return the error.
- `apply_winetricks` appends the full output of each verb run (verb and date header, bounded size) to a file in the game's folder (outside `prefix/`), so it dies with the game.
- Retry: a function that removes the failed marks (only those), stops that game's own wineserver and clears the cache of the retried verb only (no `pkill`); the next preparation runs those verbs.
- Engine change: the engine in use must be recorded with the failure (or compared with a stored one) so one automatic try happens per engine change and none per app update; the way to detect it is the TA's.
- Existing pin to keep green: `a_runtime_that_fails_is_one_line_the_game_is_added_and_the_flag_says_so` expects `runtimes_failed == true` after a failed verb, while `install_from_job` computes it as `!pending_base_verbs(..).is_empty()` (~3424). Once a failed verb is no longer pending, that line must instead ask "is a base verb not done" (done or failed-mark). Not a change of the test's expected value.
- API/IPC: a backend command for the retry and an event with a reason key for the notice: names come from the TA's design.

## 3. Order of work and estimate
1. Red tests (done, below). 2. Rule + mark + `runtimes_failed` fix (small). 3. Log file. 4. Retry command (clear marks, wineserver of the game, one verb's cache). 5. Engine-change detection (after the TA's design). 6. UI (menu item, card variant, footnote) and the guide line 47. 7. Handoff. Roughly one working day of code, after the TA's design.

## 4. Tests
Run first: `cargo test -p vuretro-library --offline wine_installer` (86 green before). New, in `wine_installer.rs` `mod tests`:
| Test | REQ | Today |
|---|---|---|
| `a_base_verb_that_failed_is_not_pending_and_the_other_is_judged_alone` | 01 | red |
| `a_failed_base_verb_is_recorded_and_not_run_at_the_next_start` | 01 | red |
| `the_first_base_verb_failing_does_not_stop_or_hide_the_second` | 01 | red |
| `a_retry_runs_only_the_failed_verb_and_a_second_failure_is_recorded_again` | 03 | red |
| `the_winetricks_output_of_each_run_is_kept_in_the_game_folder` | 02 | red |
| `a_ready_file_from_before_loads_and_reads_as_nothing_failed` | 05 | green (guard) |
| `nobase_wins_over_any_failed_mark` | 05 | green (guard) |
| `when_both_base_verbs_succeed_nothing_is_recorded_as_failed_and_nothing_reruns` | 01, 05 | green (guard) |
| `a_recipe_verb_that_fails_still_ends_the_setup_with_an_error_and_no_failed_mark` | 05 | green (guard) |
Not yet written, waiting for the TA's seams: wineserver of the game only and cache of the retried verb only (03), engine change gives one try and an app update none (03), the UI strings and the guide grep (04), the checks of 07..09 (BASE-CABEXTRACT).

## 5. Risks, points needing a spike
- Where the engine of a game is recorded (needed for the automatic try).
- `runtimes_failed` meaning changes with the rule (see section 2).
- Stopping only the game's wineserver: use the engine's `wineserver -k` with that `WINEPREFIX`, as `WineEnv::run_in` already does.

## 6. Handoff conditions
Clean worktree, scoped tests (`vuretro-library`, then dependents) on a `git archive` extract of the head, fmt and clippy `-D warnings` clean; the report states head hash and results.
