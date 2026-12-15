Role: tester

# DEF-PCART4-01: removing `.icon.tmp` with the game is not covered by any test
- Severity: major (a stated requirement, REQ-PCART-26, and the mutation criterion of the task)
- Item: UI-PCART step 4/4a, branch ui-pcart-core, head bceb43d
- Found by: mutation on a clean `git archive bceb43d` extract

## Steps
1. In `crates/library/src/adapters/store.rs`, `JsonStore::remove_cover`, replace `let _ = std::fs::remove_file(part);` (the `.icon.tmp` removal) by `let _ = part;`.
2. `cargo test -p vuretro-library --lib`.

## Expected
A test fails (the Engineer says "test with real files"; the spec says no file of the game remains).

## Actual
All 453 tests pass. `forgetting_a_game_removes_its_preview_its_art_and_its_program_icon` (store.rs ~l.272-300) only writes cover, art and `.icon`, never an `.icon.tmp`, and counts 3 remaining files. The other three mutations (remove the `.icon` removal, the backup exclusion of `.icon`, the backup exclusion of `.icon.tmp`) were killed.

## Fix expected
Add an `.icon.tmp` file for game A (and B) to that test, assert A's is gone and B's stays, and re-run the mutation. No expected value changes; the code is right by reading (the name `<icon>.tmp` matches `pc_art::keep`).
