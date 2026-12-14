Role: engineer

# Handoff: WIZ-ARCHIVE flag ON (level 0, stakeholder request 2026-12-14)

Branch `wiz-archive-flag` (worktree `.claude/worktrees/eng-wizarchive-flag`, from main aadf36b). Not merged, not pushed. This is not a PASS confirmation.

## Changed
- `crates/library/src/adapters/native_installer.rs`: `ARCHIVE_FORMATS_VISIBLE = true`. `pc_options().archive_formats` is now `unpack::SUPPORTED` (zip, 7z, and rar because the default feature `rar` is on).
- Test `the_wizard_is_offered_the_archive_formats_of_the_unpacker` replaces the one that asserted "none". Committed red first (64f50ba: const-assert failed to compile), then the flag flipped.

## UI: nothing needed
`PcWizard.svelte` reads `options.archive_formats` (from `pc_options` via `normalizeOptions`) for `archives`, `api.pickInstaller(options.archive_formats)` and `routeFor(file, options.archive_formats)`. The mock `#archive` switch only feeds the mock. Old path unchanged: with an empty list the picker is exe/msi/iso and `routeFor` returns `installer`; exe/msi/iso are never archives. UI tests for that (pcarchive, pcwizard, pcwizard.render) pass.

## Checks (run in the worktree; CXXFLAGS set)
- `cargo fmt --all --check`: run, ok. `cd src-tauri && cargo fmt --check`: run, ok.
- clippy `--all-targets -D warnings`: core, library, runner, src-tauri: run, clean.
- `cargo test -p vuretro-core`: 63+4+98 passed. `-p vuretro-library`: 398 passed, 12 ignored. `-p vuretro-runner`: 72 passed, 1 ignored. `src-tauri cargo test`: 4 passed.
- `cargo check` src-tauri: run, ok.
- `cd ui && npm test`: 566 pass, 0 fail. `npm run build`: ok.
Commands: `cargo test -p vuretro-library --lib the_wizard_is_offered`; `cd ui && npm test && npm run build`.

## Not verified
No real window, no real zip/7z/rar picked or installed (BlazBlue not tried), no native file dialog filter on macOS, no rar on Windows/Linux build, no `node scripts/ui-shots.mjs`. The picker list and routing are checked only by unit/source tests.

## Doc gaps for the BA (not edited)
- `docs/09-user-guide/PC-INSTALL.md` line 142 still says the wizard chooser offers only `.exe/.msi/.iso` and archives go through Add games; now stale. The Requirements/T03/T04 text is already in the wizard component, so only the guide needs a BA wording.
- Note: with `rar` feature off the build offers zip/7z only; the Requirements sentence names rar always (design question, not changed).
