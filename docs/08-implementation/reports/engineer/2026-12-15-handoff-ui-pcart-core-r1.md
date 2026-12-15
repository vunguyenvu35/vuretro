---
id: HANDOFF-UI-PCART-4-r1
status: draft
date: 2026-12-15
author-role: engineer
sources: docs/03-design/UI-PCART/tech-design.md (9, 10), docs/01-business-analysis/spec/pc-tile-art.md, docs/03-design/UI-PCART/screen-spec.md (3.3)
links: 2026-12-15-plan-ui-pcart-core.md
---
Role: engineer

# Handoff — UI-PCART step 4 and 4a r1
- Branch: ui-pcart-core (worktree .claude/worktrees/eng-pcart-core), red commit 883bbd1, code commit on top   Environment: macOS arm64, local only

## 1. Done
- REQ-PCART-13/15 (4a): `crates/library/src/tile_icon.rs` `judge`, applied in `pc_art` for the lazy path and the pre-patch `cache_icon`; the stored PNG (or a zero-byte file) is the decision. Rules as screen-spec 3.3; "unusable" is also decided for an icon under 32 px (longer side). Trim: box of alpha >= 32 pixels, centred in a square, not made when it would leave under 32 px.
- Step 4: port `PcArt` (core), `App::{with_pc_art, pc_icons, request_pc_icons, run_pc_icons}`, `PcArtFiles` (library), Tauri `get_pc_icons` (path -> data URL, `null` = no icon, absent = not known) and `generate_pc_icons` (events `icons-updated` per game with its path, `icons-done`), registered in `main.rs`. PC (wine) games only. A game already looked at is asked again on each request (mtime check, REQ-PCART-24).
- REQ-PCART-26: `JsonStore::remove_cover` (called by game removal) also deletes `.icon` and `.icon.tmp`; test with real files.
- Backup: `.icon` and `.icon.tmp` are left out of the zip (`archive.rs`); "make all previews again" keeps icons (test).
- Read-only check: `windows_pc::prepare` DOES patch the exe (`patch_program(..., false, ...)` -> `mac_icon_for`, not Wine-only). Added the same `cache_icon` hook before it (helper `patch_game_program`) with a test.

## 2. Commands
```
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cd .claude/worktrees/eng-pcart-core
CARGO_TARGET_DIR=<repo>/.claude/cargo-target/root cargo fmt --all --check
CARGO_TARGET_DIR=<repo>/.claude/cargo-target/root cargo clippy --offline -p vuretro-core -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
CARGO_TARGET_DIR=<repo>/.claude/cargo-target/root cargo test --offline -p vuretro-core -p vuretro-library -p vuretro-runner
cd src-tauri && CARGO_TARGET_DIR=<repo>/.claude/cargo-target/tauri cargo clippy --offline --all-targets -- -D warnings && cargo test --offline && cargo check --offline
```

## 3. Self-check (not a PASS confirmation)
fmt --check: ok. clippy -D warnings core/library/runner: ok. Tests: core 64+4+104, library 453 (13 ignored, as before), runner 72: all ok. Red commit 883bbd1 had 19 library and 5 core tests failing before the code. src-tauri: clippy -D warnings ok, tests 5 ok, cargo check ok.

## 4. Spec gaps, contradictions
- Fixtures: the 2 px icon of `pe_icon::tests::program()` and the 2-colour `halves` icons of `pc_art` tests are unusable under the new rule. Their inputs were changed (new `fixtures::usable_program()`, four-colour `halves`; used by two wine_installer/windows_pc/pc_art tests); no expected value was changed.
- Screen-spec 3.3 rule 3 says "colours after reducing to 4 bits": counted over the pixels with alpha >= 32 only (a transparent corner is not a colour). The size rule is applied to the icon before the trim, and a trim never goes below 32 px, so the stored size is always >= 32. The UI may rely on that.
- The Designer's 3.1 says REQ-PCART-15 is not done in the UI; it is done in the backend now, so that deviation can be closed by the Designer.

## 5. Not done, not verified
- Native games (`ExeSource::Host`, key `native:<id>`) are not in the API (no path in the UI list); their `.icon` is not removed by `remove_native_game` (no icon is ever made for them yet).
- Windows without Wine: `game_exe` for the `windows_pc` layout is still the separate item; the pre-patch hook only needs the exe it is given, and is tested on macOS only (test is OS-neutral).
- Real BBCF/NFS13 test reads the exes under `~/Library/Application Support/dev.vuvn.vuretro` (read only), is skipped elsewhere; it asserts usable, square, 32 px <= size <= original, not exact sizes. Not run on Windows/Linux. No real app run, no real UI.
- Out of scope, noticed: none new. `cargo clippy` of another session's job ran in the same target dir at times (stale `PcArt` errors cleared by `touch crates/core/src/*.rs`).

## 7. Fix round (Tester round 1: DEF-PCART4-01, DEF-PCART4-02)
- DEF-PCART4-01: the store test now gives games A and B each an `.icon` and an `.icon.tmp` and asserts only A's go. Mutation (the `.icon.tmp` removal deleted) made the test fail at store.rs:300; restored, it passes.
- DEF-PCART4-02: `cargo fmt` run in src-tauri; fmt --check ok on both roots.
- Tester's risk: `run_pc_icons` now holds a drop guard that clears `running` if the reader panics (disarmed on normal exit, so it cannot cancel a newer worker); test `a_reader_that_panics_does_not_stop_later_icon_requests`. No design change.
- PRO-34: `git status --porcelain` empty at head 8c4051c. Run on a clean `git archive` extract of 8c4051c (fresh scratch dir, lib.rs of core and library touched first): fmt --check both roots ok; clippy -D warnings core/library/runner and src-tauri ok; tests core 64+4+105, library 453 (13 ignored), runner 72, src-tauri 5 ok; cargo check src-tauri ok. Not run: UI, other OS.
