Role: tester

# DEF-BASERETRY-02: "retry refused while this game is being set up" has no test
- Item: BASE-RETRY, head f091d22 (same at 35e6019). Severity: major (a guard that protects a prefix from `wineserver -k` mid-install; named in tech-design 5.1 and the handoff). Found by: mutation check.
- Mutation: in `App::retry_pc_base` (`crates/core/src/service.rs`) remove the `Busy::claim(&self.installing, "pc:{path}")` branch that answers `PC_BUSY`. Result: the whole `vuretro-core` suite passes (survives). Removing the `playing` guard or both is caught by `the_retry_of_the_windows_components_is_refused_while_a_game_runs_and_only_for_windows_games`.
- That test only starts a running game; no case holds the installing claim (a prepare or a second retry in progress) and expects `PC_BUSY` with no event.
- Expected: a test where this game is being prepared (or retried) and `retry_pc_base` answers `PC_BUSY`, no log line, nothing run; it must fail without the claim.

- Status after r2 (head 9ea4864): CLOSED. New test `the_retry_is_refused_while_this_game_is_being_set_up_and_goes_through_after` fails when the Busy::claim branch is removed; run 600+ times from a copied binary with 0 failures.
