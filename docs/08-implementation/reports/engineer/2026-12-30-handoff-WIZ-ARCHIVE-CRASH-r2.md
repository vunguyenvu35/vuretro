---
id: HANDOFF-WIZ-ARCHIVE-CRASH-r2
status: draft
date: 2026-12-30
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE-CRASH/tech-design.md, section 8
links: docs/04-wbs/context/WIZ-ARCHIVE-CRASH.md; docs/08-implementation/reports/engineer/2026-12-30-handoff-WIZ-ARCHIVE-CRASH-r1.md
---
Role: engineer

# Handoff — WIZ-ARCHIVE-CRASH r2 (DEF-036 to DEF-039, both test gaps)
- Branch `design/WIZ-ARCHIVE-CRASH`. **Tested head: 03707d60**; after it only this report. `main` b4dc78e8 is in, and had nothing newer. Run on: this Mac only.
- Clean handoff (PRO-34): worktree clean; the Rust set ran on a `git archive` extract of 03707d60, all green.
- Page build: key `a2d8c37c5a0652d5` (`tools/build-once.sh get`).
- Estimate 45 min, taken about 20. No child agents. Context note updated: yes.

## 1. Done
| Commit | What |
|---|---|
| 42d2a34a | the tests, red, with seams in the code that keep the old behaviour; the clean name in the page's test data |
| d4eb0f40 | the code, rules R1 to R7 |
| 03707d60 | two older tests wrote `installing` by hand; they use `hold` now |

## 2. How to run
As in the handoff r1, section 2. The item alone:
```
cargo test -p vuretro-library --lib -- storage:: install_mark:: clean_reads_the_library a_failed_install_that winetricks_that_outlives
```

## 3. Self-check results, not a PASS confirmation
- fmt and clippy `-D warnings` (library, runner, src-tauri): clean. Library and runner: 1351 passed, 36 ignored. src-tauri: 99 passed.
- The first full run, on d4eb0f40, had 2 failures, both the hand-written marks of 03707d60. The whole set then ran again.
- Page: 271 passed (the touched files and all tests that name them or `mock.js`). The three scenarios: ok at 1000 x 640. No password window before or after.
- **Red first:** all 12 tests of the design, `clean_holds_the_mark_while_it_deletes`, and C1 with the new clean name: 14 failed on an assertion, 26 others passed.
- **Five breaks** (on d4eb0f40, in the extract), each caught by one test; then the clean code built again, 40 passed:

| Break | Caught by |
|---|---|
| a failed install removes its mark although the folder stays (Tester) | `a_failed_install_that_cannot_be_taken_back_stays_unfinished` |
| Clean lets the lock go before it deletes (Tester) | `clean_holds_the_mark_while_it_deletes` |
| Clean reads the library before it takes the mark | `a_game_that_is_finished_while_clean_waits_is_not_deleted` |
| the held file is not compared with the one in the folder | `a_mark_that_goes_while_its_lock_is_waited_for_is_not_unfinished` |
| the output of `winetricks` is not locked | `winetricks_that_outlives_the_app_holds_its_output_file` |

- Skipped: the whole `npm test` and the full suite (CD-006); core, controls, settings, play (not changed).

## 4. Differences from the design
- One more test, `clean_holds_the_mark_while_it_deletes`: the named ones test `remove_folder`, not that Clean uses it. For it `clean_leftover` gets the deletion of one entry from outside (`Looks`).
- `the_report_looks_at_the_library_after_the_marks` has a second install that stops in the same moment. With the case of the design alone it would pass with the old order too.
- Expected value changed, as R3 says: the clean name of an unfinished install is `unfinished:<id>`, in C1 and in the page's tests. Tests that cleaned such a folder use that name.

## 5. Not verified, known limits
- No real crash, no real `winetricks`, no real installer that outlives the app, no disk without locks: stand-ins only. The real app was not started. Linux and Windows not run.
- Not broken on purpose: R3, R4, R7, and the look at `winetricks.run` in Clean. Their tests were red before the code.
- The limits of section 8, "Left open", are as they were.
