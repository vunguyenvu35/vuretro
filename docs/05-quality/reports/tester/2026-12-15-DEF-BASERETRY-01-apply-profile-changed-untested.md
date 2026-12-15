Role: tester

# DEF-BASERETRY-01: the rule "a repeated failure counts as changed" is not tested where it matters (apply_profile)
- Item: BASE-RETRY, head f091d22 (same at 35e6019). Severity: major (a key rule with no test; "no tests, no merge"). Found by: mutation check.
- Mutation: in `apply_profile` (`crates/library/src/adapters/wine_installer.rs`) change `changed || ready.marks != before` to `changed || ready.marks.len() != before.len()`. Result: all 111 wine_installer tests pass (the mutant survives).
- Why it matters: an engine-change try that fails again replaces the old failure mark by a new one with the same count of marks. With a count compare `ready` is not written, the old engine key stays, and the "automatic try" repeats at every launch (minutes each time), which is the bug of the item.
- The unit test `an_engine_change_gives_one_try_and_a_repeated_failure_is_a_change` checks `apply_winetricks().changed` only; nothing checks what `apply_profile` returns.
- Extra case I ran (scratch copy, not in the repo): `apply_profile` with marks `[winetricks:corefonts, winetricks-failed:vcrun2015:verb:oldoldoldold:0.0.1]` and a failing fake tool returns `true` on the real code (code is correct) and the probe FAILS under the count mutant.
- Expected: a test through `apply_profile` (or a launch-level test) that fails under the count mutant. No expected value to change.

- Status after r2 (head 9ea4864): CLOSED. New test `a_repeated_failure_with_the_same_number_of_marks_still_makes_ready_changed` fails under the count mutant and passes on the real code.
