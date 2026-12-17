Role: engineer

# Handoff: which Wine engine an install uses (engine-line, r1)

## Found (read-only trace, no Wine run)
The selected engine is NOT lost on the way. Path: `ui/src/components/PcWizard.svelte:405` (`<Select bind:value={w.engine}>`, values from `engineOptions` :116, Sikarugir = id `sikarugir-10.0`) -> `ui/src/lib/pcwizard.js:147` (`profileFrom`: `engine: orNull(w.engine)`) -> `PcWizard.svelte:264-265` (`installPcArchive` / `installPcGame` with `profileFrom(w)`) -> `src-tauri/src/commands/pc.rs:118-130` (profile passed as is; `PcProfile.engine` is `Option<String>`, `crates/core/src/pcprofile.rs:135`) -> `crates/core/src/service.rs:1881-1902` -> `wine_installer.rs install_game_logged` (`engines::locate_or_fetch(paths, profile.engine.as_deref(), log)`) -> `make_prefix` -> `template_dir(paths, wine)` (named after the engine's path). `applyProfile` (which resets `w.engine`) is only called in the settings mode (:85), not in the install mode. So the code gives no sign that a chosen Sikarugir is dropped; the likeliest reason for the log is that the dropdown was left on "The one the app fetches" (the default). Not proven either way: I did not see the run.
Side note (not changed, not this defect): `install_game_logged` uses `profile.engine` directly, while launching uses `engines::engine_for(engine, renderer)` (a DXMT game with no engine gets Sikarugir). An install of a profile with renderer dxmt and no engine therefore uses the default Wine. Raise to the PM/TA if wanted.

## Changed
- `engines::describe(engine)` (crates/library/src/adapters/engines.rs) and a first progress line in `install_game_logged` (wine_installer.rs), said before the engine is located or fetched (so it is in the log of a failure too, in "== Progress =="):
  - default: `Wine engine: the default (the Wine the app fetches)`
  - Sikarugir: `Wine engine: Wine 10.0 (Sikarugir, the engine of Porting Kit)`
  - other: `Wine engine: <id>`
- Tests (failing first, commit before the code): `the_engine_an_install_uses_is_named`, `an_install_says_first_which_engine_it_uses_even_when_the_engine_is_missing`.

## For the stakeholder
Install again; the first line in the wizard's progress and the "== Progress ==" part of `logs/install-<id>-<time>.log` says which engine. With Sikarugir chosen it must read `Wine engine: Wine 10.0 (Sikarugir, the engine of Porting Kit)`; if it reads `the default`, the dropdown was not on Sikarugir (then that is a UI finding to report back). Also a new folder under `native/templates/` appears for Sikarugir.

## Checks
- run: `cargo fmt --all --check` (ok); `cargo clippy -p vuretro-library -p vuretro-core --all-targets -- -D warnings` (ok); `cargo test -p vuretro-library` (504 passed, 13 ignored, 0 failed); `cargo check -p vuretro-core --tests` (ok).
- skipped: UI tests and `npm run build` (UI not touched); src-tauri check (API not touched, additive log line only); core tests (no change in core).
- Not verified: no real install, no Wine, nothing on the user's machine; self-check, not a PASS confirmation.
