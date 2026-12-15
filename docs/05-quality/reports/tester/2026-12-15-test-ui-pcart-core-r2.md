Role: tester

# Test report: UI-PCART steps 4 and 4a, round 2

- Date: 2026-12-15. Result: **PASS** (0 blocker, 0 major, 1 minor: DEF-PCART4-03)
- Round-1 report: 2026-12-15-test-ui-pcart-core.md (FAIL, head bceb43d: DEF-PCART4-01, DEF-PCART4-02)
- Head tested: 067fc80 (code head 8c4051c; 067fc80 only changes the handoff doc), branch ui-pcart-core.

## Intake (PRO-34)
- run: `git status --porcelain` in worktree eng-pcart-core: empty. HEAD = 067fc8064e2d.
- run: tested a fresh `git archive 067fc80` extract in a scratch dir (not the worktree). Diff vs main: 16 files (core, library, src-tauri, 2 handoff/plan docs); no ui/ file.

## Checks (CD-006 scope: crates core, library, runner, src-tauri; no ui/ change)
All with the PRO-32 prefix and `--offline`; `crates/core/src/lib.rs` and `crates/library/src/lib.rs` touched first.
- run: `cargo fmt --all --check` root: clean (DEF-PCART4-02 part 1).
- run: `cargo fmt --all --check` in src-tauri: clean (DEF-PCART4-02 fixed).
- run: clippy `-D warnings --all-targets` core, library, runner: clean.
- run: clippy `-D warnings --all-targets` src-tauri: clean.
- run: tests core (64 + 4 + 105 integration), library (453 passed, 13 ignored: pre-existing ignored), runner: all pass, 0 failed.
- run: tests src-tauri: 5 passed.
- run: `cargo check` src-tauri: ok.
- skipped: npm build and UI tests: no file under ui/ changed.
- skipped: full suite: not asked ("test all").

## Defect verification
- DEF-PCART4-01 fixed. The store test `forgetting_a_game_removes_its_preview_its_art_and_its_program_icon` now covers games A and B, each with `.icon` and `.icon.tmp`: A's both are gone, B's stay, and the other-game check holds.
  - Mutation 1: deleted the `.icon.tmp` removal: test FAILED (store.rs:299). Restored: passes.
  - Mutation 1b: deleted the `.icon` removal too: FAILED (store.rs:306). Restored.
- DEF-PCART4-02 fixed (fmt, both roots, above).
- New panic guard in `run_pc_icons` (read the code): a `Running` drop guard resets `running` only while armed; on an empty queue the loop resets `running` under the lock and disarms the guard, so a normal exit does not touch the flag a newer worker set. The reader runs outside the queue lock, so a panic does not poison it.
  - Mutation 2: guard created disarmed (`Running(.., false)`, i.e. effectively no guard): `a_reader_that_panics_does_not_stop_later_icon_requests` FAILED (service.rs:3555). Restored: passes.
  - Mutation 3: removed the disarm line `guard.1 = false;`: all 5 icon tests still pass. The "normal exit must not cancel a newer worker" behaviour is correct by reading but not pinned by a test: DEF-PCART4-03 (minor, not blocking).
  - All mutations restored; the extract matched 067fc80 again (diff of service.rs and store.rs empty).

## Round-1 regressions
- run: everything of round 1 (icon judgement thresholds, trim, the hook that removes icons with the game, kept-out-of-backup, the API contract of the icon commands/events) lives in the library, core and src-tauri tests above: all pass, none changed or weakened (expected values untouched).

## Scratch merge with current main
- run: merged local main 5f7ab4d into 067fc80 in a scratch clone (no conflicts, merge commit 31ff2f7, not pushed): `cargo check` src-tauri ok; tests core and library pass (same counts as above).
- skipped: clippy and fmt on the merged result (the merge touched docs and a Cargo.toml version line only; the source files are unchanged).

## Not verified
- No real app or UI run: no screen change was in this scope; the icon display on the page (a later step) is untested here, and no real Windows game's .exe was read in this round beyond the unit tests.
- Windows and Linux not run (macOS only; CI is off).
- Races of the worker under real threads are covered by reading, not by stress tests.

## Defects
- DEF-PCART4-03 (minor): docs/05-quality/reports/tester/2026-12-15-DEF-PCART4-03-icon-worker-disarm-untested.md. Suggest a backlog entry.
