Role: tester

# DEF-PCART4-02: `src-tauri` is not rustfmt-clean
- Severity: minor (src-tauri is outside the root workspace, so `cargo fmt --all --check` and CI do not see it; it is the check the task named)
- Item: UI-PCART step 4, head bceb43d

## Steps
`cd src-tauri && cargo fmt --check` on a clean archive extract of bceb43d.

## Actual
Diff in `src-tauri/src/main.rs:18`: the `use vuretro_library::adapters::{...}` import list added by this change (`PcArtFiles`) is wrapped differently from rustfmt (`PcArtFiles, ProcessLauncher,` belong on the first line). Nothing else differs.

## Fix expected
`cd src-tauri && cargo fmt`, commit. The handoff lists no src-tauri fmt run.
