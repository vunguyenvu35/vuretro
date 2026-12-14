---
id: HANDOFF-WIZ-ARCHIVE-S4A-r1
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (4, 5, 6, 10, 11a, 11b), ADR-004, docs/01-business-analysis/spec/wiz-archive.md rev 3, docs/03-design/WIZ-ARCHIVE/screen-spec.md
links: docs/08-implementation/reports/engineer/2026-12-14-plan-wiz-archive-step4a.md
---
Role: engineer

# Handoff: WIZ-ARCHIVE step 4a r1 (look, decide, place: installed game, installer, disc)
- Branch: `wiz-archive-step4a` (worktree `.claude/worktrees/eng-wizarchive-4a`, from main 6da6a35). Commits: `70932f0` types, port and the five commands (stubs, so 5a can start on a mock), `5a37080` failing tests, `9d6bce6` code. Not pushed, not merged. macOS only (Darwin, rustc 1.100, case-insensitive temp volume).

## 1. Done
- Core: `ArchivePlan`, `ArchiveSpace`, `ArchiveTight`, `ArchiveOutcome` (`installer`/`game`/`disc`/`ask`), `ArchiveChoice`, `ArchiveProgress`, `PcInstallError` (untagged: object with `kind` or string), `PcInstalled.runtimes_failed`, `PcOptions.archive_formats`; `NativeInstaller` default-erroring methods; `App::{inspect,unpack,cancel,discard,install}_pc_archive`, `archive_job_running`. No new `ArchiveIssue` kind was needed (all 20 of 3a cover 4a).
- Commands (src-tauri): `inspect_pc_archive`, `unpack_pc_archive`, `cancel_pc_archive`, `discard_pc_archive`, `install_pc_archive`; event `pc-archive-progress` through `archive::emit::ProgressEmitter` (R4: first sent, latest kept, >=250 ms gap, last and phase end forced, a 250 ms timer thread sends pending). Unpack goes only through `staging::run_unpack`.
- Library: `archive/plan.rs` (`first_guess`, `has_windows_program`, `is_nested_only`, `console_hint`, `warn_after_unpack`, `tight`), new `rank.rs` (helper and never-program lists, `rank_programs`, one rule for the installer and archive paths), `decide.rs` (`decide` steps 1-6, `propose_name`), new `emit.rs`, new `job.rs` (`inspect`, `unpack`, `Job`, `prune_ignored`, `Names` and `Env` seams).
- `wine_installer.rs`: `PlaceSource {Installer, Folder{root, program, Place::{Copy, Move(vols)}}}` in `install_into`; `Move` is `staging::move_dir` (rename, never `copy_tree`); `base_marks` (REQ-58: no `nobase` for any `Folder`, so the picked-folder branch also gets the runtimes); log line "Adding the Windows runtimes the game needs"; `runtimes_failed`; `install_from_job` (installer and disc: `install_game` on the staged file; game: prune, then move; staging removed on every path; `pick` is only compared, never a path).
- `pc_options.archive_formats`: stays empty (`ARCHIVE_FORMATS_VISIBLE = false` in `native_installer.rs`, a test asserts it; 5a flips both).
- `ask` outcome: staging removed, `io{detail:"not available in this build yet"}`.

## 2. How to build, run and check
```
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-wizarchive-4a
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check
cargo clippy -p vuretro-core -p vuretro-library -p vuretro-runner --all-targets --offline -- -D warnings
cargo test -p vuretro-core -p vuretro-library -p vuretro-runner --offline
cargo check -p vuretro-library --no-default-features --offline
cargo clippy -p vuretro-library --no-default-features --all-targets --offline -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo check --manifest-path src-tauri/Cargo.toml --offline
cargo clippy --manifest-path src-tauri/Cargo.toml --offline --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --offline
```

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| fmt (workspace, src-tauri) | run, clean |
| clippy `-D warnings` core + library + runner, all targets | run, clean (old minifb C warning only) |
| tests core / library / runner | run: core 63 + 4 + 98, library 394 passed (12 ignored, the old ones), runner 72 passed; all green |
| `cargo check` and clippy of library with `--no-default-features` (rar off) | run, clean |
| `cargo check`, clippy, tests of src-tauri | run: clean, 4 tests green (no test covers the new commands: they are thin glue) |
| Red step | tests committed first (`5a37080`): 100+ new tests failed on `todo!()` before the code |
| 20,000-entry list: inspect + decide | test, 0.45 s (budget 2 s) |

## 4. Spec gaps, contradictions, deviations (for the TA and BA; nothing decided silently)
1. **`ArchiveProgress.job` is `Option`.** `run_unpack` makes the staging inside the call, so the events of the unpack itself cannot carry the job id (the page has one job; it learns the id from the outcome). The `checking` event has it. TA: accept, or add an `on_staged` hook to `run_unpack` in 3b.
2. **No `moving` event.** T73 is a `pc-install-log` line; `install_pc_archive` has no progress sink. TA: drop `moving` from section 6 or give the command a sink.
3. **`cannot_move` at install time is a text error**, not the typed kind: `install_game` returns `String`, so `PcInstallError::Text(CannotMove.to_string())`. Typed would need `install_game` to change its error type.
4. **`.cue`/`.bin` (REQ-WIZA-19 vs REQ-WIZA-11)**: spec lists `bin+cue` as a PC disc to be named "not supported yet", but a `.cue` is also what the library import reads. At plan time I give `.cue`/`.chd`... the console hint ("Add games"), and `.mdf`/`.mds` `unsupported_disc` at once (before unpacking). `decide` still returns `unsupported_disc` for `bin+cue`/`mdf`/`chd` when no real program is there (for example only a program in `Crack/`). BA/TA to confirm.
5. **Name in use** is `name_in_use` as the spec says (O-2 of the screen spec, the "(2)" proposal, still open).
6. **Items-beside test** (REQ-WIZA-13 b): loose notes do not count; scene folders do (as `is_preinstalled` counted everything); an installed marker waives the test. A lone program that fails it ends as `no_game_program{only_helpers:false}`, not "only setup helpers" (that is for helpers and scene-folder programs). My reading, please check.
7. **My additions**: a program stem of 1-2 letters is never "name-like" (substring match is meaningless); a demotion word that is in the game's own name does not demote (`Crash Bandicoot`).
8. **Behaviour change on the old installer path** (TA expected it): `rank_installed` now calls `rank::rank_programs` (demoted group, depth from the shallowest program), `is_helper` has the RULE-WIZA-05 names (one test per name; these are hypotheses until a real archive).
9. **REQ-WIZA-33 margin** is `plan::margin` (500 MB floor), so a lying archive is not caught at job level in a unit test (3a tests it at extract level).
10. **Busy** shares the key `pc-install` with `install_pc_game`: one wizard job at a time. A waiting job is dropped when a new unpack starts.
11. **Protected** zip is found during extraction (staging removed), not at plan time; 7z/rar protected not run.
12. The unit-test seam for winetricks is a `#[cfg(test)]` thread-local in `wine_installer.rs`.
13. R2 (rar `Io` to `DiskFull`) not done (optional). R5 (storage report rows) not done: needs the Designer's string. E0a/E0b not run: ProductName and 32/64 pair rules stay off.

## 5. Not done, not verified
- Not run: a real Wine, a real winetricks (fake scripts only), the real 17 GB zip, any rar (no fixture), 7z through `job` (zip fixtures only), a real disc image success path (no ISO builder in the tests: the disc outcome is tested up to `install_game` called with the staged file, and its failure cleanup), the Tauri commands and the event on a real window (compiled and clippy only), the timer thread with the real clock, Windows and Ubuntu builds, peak disk and memory.
- Out of scope, untouched: lock, sweep, `.ptr`, close guard (3b), `ask`/`resolve_pc_archive` (4b), REQ-70..72 (step 2), any `ui/` file, storage report.
- For the Tester: REQ-58 now also makes the picked-folder branch download and run winetricks at install time (decided; slower first add).
