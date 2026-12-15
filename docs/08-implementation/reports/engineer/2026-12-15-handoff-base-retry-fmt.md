Role: engineer

# Handoff: BASE-RETRY-FMT (level 0)

Branch `fix/BASE-RETRY-FMT` from local main 2e37256. Change: `cargo fmt` in src-tauri; one `assert!` in `src-tauri/src/commands/launch.rs` (test `only_the_lines_of_a_base_step_set_base_step`) re-wrapped. Formatting only, no other file touched.

## Commands and results (self-check, not a PASS confirmation)
- `cargo fmt --manifest-path src-tauri/Cargo.toml --check`: clean
- `cargo fmt --all --check` (root): clean
- `cargo fmt --manifest-path vendor/minifb/Cargo.toml --check`: differences. Vendored third-party code, not touched, not in scope (log for the PM if wanted).
- `CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/tauri CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo test --manifest-path src-tauri/Cargo.toml --offline`: 7 passed, 0 failed
- Cargo roots (`git ls-files '*Cargo.toml'`): root workspace, `src-tauri` (not a member), `vendor/minifb` (path dependency, not a member).

## Gap for the Tester
The earlier `cargo fmt --all --check` at the root cannot see `src-tauri` (not a workspace member). Run the fmt check in src-tauri separately: `cargo fmt --manifest-path src-tauri/Cargo.toml --check`.

## Not verified
Clippy of src-tauri not run (not changed code). Clean `git archive` test: see head hash in the handoff message.
