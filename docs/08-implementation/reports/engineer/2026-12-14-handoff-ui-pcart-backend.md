---
id: HO-UI-PCART-BACKEND
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/08-implementation/reports/engineer/2026-12-14-plan-ui-pcart-backend.md, docs/03-design/UI-PCART/tech-design.md
links: docs/04-wbs/backlog.md (UI-PCART)
---
Role: engineer

# Handoff — UI-PCART steps 1-3 (backend only), r1
Branch `ui-pcart-backend`, worktree `.claude/worktrees/eng-pcart-backend`, 2 commits on `main` 100824d (red tests, then code). Not pushed, not merged, not declared done. No `ui/` change.

## What was done
- Step 1 `pe_icon.rs` (+ `png = "0.17"` in `crates/library/Cargo.toml`, locked 0.17.16, offline; `Cargo.lock` and `src-tauri/Cargo.lock` get one line each): public `Image`, `extract_icon(&[u8])` (all groups, per group the biggest then deepest entry that decodes; PNG entries; fully transparent entries skipped; caps: 96 MB, 8 groups, 16 entries, 512 px, PNG limits 4 MB and size checked before allocation), `is_app_patched` (a `.icon` section and a first group of one 256x256 32-bit icon), `resource_window` + `compact_resources` (a program over 96 MB is read through its headers and resources only). `replace_icon` now takes its source picture from the same reader (so `mac_style_icon`/`set_icon` also work for exes whose best icon is a PNG), without the 96 MB cap.
- Step 2 `adapters/pc_art.rs` (new, exported from `adapters`), `Paths::icon_file` (`covers/<name>.png.icon`, not `*.png`, so "make all previews again" keeps it): `ExeSource::{Entry, Host}`, `cached_icon` (cache only), `icon_for` (lazy, `Option<Vec<u8>>` of PNG at natural size), `cache_icon` (pre-patch, best effort, logs "The tile keeps no icon: ..."). Zero-byte file = no icon. Written whole or not at all (tmp then rename). Valid when cache mtime >= exe mtime; exe missing or unreadable keeps the cache; a damaged cache (no PNG signature or no IEND) is remade; an app-patched exe is never read for its picture: a kept icon is trusted (its mtime is refreshed so the exe is not re-read each time), none kept gives no icon.
- Step 3 `wine_installer.rs`: `cache_icon` before `patch_program` in `apply_recipe` (recipe path) and `run_installer`. `game_exe(paths, entry)` (new, small) resolves the launched exe of an entry from its `ready` file (`C:` via the prefix, `D:` via the recipe's `program_in_game`).

## Cache key at the hook points (asked by the PM)
`disc` is the library entry path at both points (the same value `game_id`/`game_root` use), so `icon_file(disc)` equals the key the lazy path uses for the entry. In `run_installer` it was already in scope. `apply_recipe` had no `disc`: I added one parameter (its 2 callers, `prepare_with` and `refresh`, pass it). No point had to be stopped.

## Checks (CARGO PREFIX of PRO-32 used)
| Check | Result |
|---|---|
| `cargo fmt --all --check` (workspace) | run: clean |
| `cargo fmt --check` in src-tauri | run: clean |
| `cargo clippy --offline -p vuretro-core -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run: clean |
| `cargo clippy --offline -- -D warnings` in src-tauri | run: clean |
| `cargo test --offline -p vuretro-core -p vuretro-library -p vuretro-runner` | run: all pass (library 432 passed, 13 ignored; core 64 + 4 + 98 across its test targets; runner 72) |
| `cargo check --offline` in src-tauri | run: ok |
| src-tauri tests, ui tests, `npm run build` | skipped: no UI or src-tauri source changed |
| `#[ignore]` real exes: `cargo test --offline -p vuretro-library --lib the_real_programs -- --ignored --nocapture` | run (files only read by `std::fs::read`, never run, changed or copied): BBCF.exe 128x128, NFS13.exe 256x256 (the PNG entry), neither patched. GGST-Win64-Shipping.exe not found on this machine: skipped |

Commands to repeat (from the worktree): `export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/root CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"; cargo test --offline -p vuretro-library`.

## Tests added (red first, commit 0c6a62f)
`pe_icon::extract_tests` (27 in the module with the old ones): synthetic PE builder `pe_icon::fixtures` (BMP 4/8/24/32 with AND mask, PNG entry, several groups, no 256, cut at every length, corrupt PNG and DIB falling back, hostile sizes and counts, looping directory, over the cap, patched detection, windowed read). `pc_art::tests` (12). `wine_installer` tests: extract, patch (`apply_recipe` with the fake Wine), ask again: same bytes; patched and nothing kept: no icon; `game_exe`. `paths::icon_file`.

## Deviations and decisions for the TA/PM
1. Alpha rule fixed in `decode_icon`: it treated every 32-bit pixel with alpha 0 and no mask hole as opaque, so the transparent corners of a 32-bit icon with alpha (BBCF's round badge) came out opaque black. Now the Windows rule: alpha is used when any pixel has alpha, else the mask. This also changes the picture `mac_style_icon` draws from such icons (corrected). One of my own red tests (a 32-bit icon with alpha 0 everywhere "is passed over") encoded the old rule; I changed that test's fixture to use the mask (not a spec value).
2. `apply_recipe` got a `disc` parameter (hook needs the key). `game_exe` and `ExeSource` are additions beyond "two one-line hooks".
3. The exe rule is mtime only, as the TA designed. REQ-PCART-24 also names path and size as triggers: a replaced exe with an older mtime (copy with preserved time) would not refresh. For TA/BA decision.
4. The group rule is "first group that has a readable icon" (Explorer's rule). The TA addendum's tie-break (prefer the group with the largest icon) is not implemented. BBCF's first group yields 128 px.
5. Not implemented (not in steps 1-3): the usability thresholds of REQ-PCART-13 (near-transparent, flat colour; only a fully transparent entry is skipped), the "below 32 px counts as no icon" idea, trimming of transparent borders (REQ-15), the size limit of REQ-PCART-28 (a cached PNG is at most 512x512 RGBA, in practice 256 px, 10-60 KB estimated).
6. Windows without Wine: `game_exe` reads the Wine layout (`ready` under `native/pc`); the `windows_pc` layout is not covered, so those games give no icon (generated art). Unverified.
7. A shared cargo target dir gave a stale `vuretro-core` once (error "no method icon_file"); `touch crates/core/src/*.rs` fixed it. Not a code problem.

## Not verified / gaps
- No real window, no screenshot, no UI. The lazy path was not run on the real library through the app (only the two exes through `pe_icon`). Time per exe and memory not measured. The over-96 MB path is tested only with a sparse synthetic file.
- `run_installer`'s hook has no test of its own (it needs a real Wine run); it is one line identical to the recipe one. The recipe hook is tested through `apply_recipe`.
- REQ-PCART-26 (removing a game removes its `.icon` file) is not done: it belongs to the removal code (step 4+ or a separate change). `backup.rs` exclusion of `.icon` (TA note) was not checked.
- Games with `NativeGame.exe` use `ExeSource::Host`; KC Ultimate Masters and YUGI POC YUGI storage is still unknown (Domain-expert), so no `ExeSource` variant for them.

## Backlog notes (out of scope, not fixed)
- `windows_pc::prepare` has its own layout: check whether it patches the exe icon too (then it needs the pre-patch hook).
- `refresh` rewrites the exe from the disc and re-patches it; the hook now also re-saves the icon there (intended, original icon), worth the Tester's attention.
