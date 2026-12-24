---
id: HANDOFF-STEAM-TRAY-1-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/03-design/STEAM-TRAY-1/tech-design.md (draft); docs/01-business-analysis/spec/steam-engine-patch.md (draft); ADR-012 revision (b); CD-037; Q-A = R2; spike r2 artefacts (scratch wine-spike/)
links: STEAM-TRAY-1; ADR-012; SDP-STEAM-TRAY-1
---
Role: engineer

# Handoff — STEAM-TRAY-1 r1
- Branch: `feature/STEAM-TRAY-1` (worktree `.claude/worktrees/eng-steamtray`). Code head: `a662676`; this report and the plan are committed on top of it (docs only). Environment: macOS 27.2.1 arm64, Apple clang 21.0.0, rustc via the locked toolchain.
- Clean handoff (PRO-34): `git status --porcelain` is empty after the report commit. The scoped tests were run on a clean `git archive a662676` extract, all green: fmt (root, src-tauri); clippy `-D warnings` (library, runner, src-tauri); tests (library 669, runner 72, src-tauri 29; 0 failed). The vendored `winemac.so` SHA was checked in the extract.
- Nothing is merged. Nothing may merge before the trial result, the stakeholder's go and the Tester's PASS. S3 (docs) waits for the go.

## 1. Done (by requirement/task)
| Commit | What |
|---|---|
| `d738e07` | `vendor/wine-winemac/`: the r2 `winemac.so` (SHA-256 `09d30282…a404`, checked after the copy), `patches/winemac-dock-hidetray.patch`, `patches/winemac-tray-t1t2.patch` (marked not applied), `build.sh`, `SHA256SUMS.txt` (the spike's, verbatim), `SOURCE.md`, `COPYING.LIB` (from wine-10.0). `.gitignore` exception |
| `70c8d91` | `build.sh` takes `TARBALL OUTDIR` and writes nothing into the repository |
| `f5aa944` | Red tests U-01..U-22, with a compiling skeleton (24 failed before the code) |
| `a662676` | S1 + S2: pairing and embedded bytes; `steam/engine_copy.rs` (ensure, look, prune, remove, clonefile); the resolver at every Steam-prefix site; the two `SetAppDefault` writes before `steam.exe` starts cold; the engine line in `steam.log` / `steam-setup.log`; `VURETRO_STEAM_ENGINE=stock`; the copy removed with Remove Steam. R-01..R-03 written as `#[ignore]` tests |

Test map:
- `engines.rs`: U-01, U-02.
- `steam/engine_copy.rs`: U-04..U-09, U-10 (module half), U-11, U-16 (line), U-17 (module half), U-18, U-19 (copy), U-22, and R-01..R-03.
- `steam/tests.rs`: U-03, U-10, U-12 (the two builder tests, extended), U-13..U-17, U-19..U-21, and the Play case of U-13/U-14 (`play::play_runs_steam_and_the_hand_off_on_the_resolved_engine`).

Trial-script fix (scratch only, not in the repository):
- The bug: `ENGINE=stock . env.sh` in `wine-spike/trial/00-precheck.sh` and `01-reg.sh` set ENGINE only while the file was sourced. In zsh the later `log` calls then failed under `set -u`.
- The fix: the line is now `export ENGINE=stock; . env.sh`, and `zsh -n` passes.
- I showed the old failure and the fix with a dummy file.
- New SHA-256: `00-precheck.sh` 7ba8d715…8d24, `01-reg.sh` 3767758f…7226.

## 2. How to build, run and check (copy-pasteable commands)
```sh
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-steamtray
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
export CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/steamtray
shasum -a 256 vendor/wine-winemac/winemac.so   # 09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404
cargo fmt --all --check
cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test -p vuretro-library -p vuretro-runner
cargo test -p vuretro-library --lib -- adapters::steam adapters::engines   # the item's tests
(cd src-tauri && CARGO_TARGET_DIR=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/steamtray-tauri \
  sh -c 'cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test')
# Real machine, for the Tester only (read the installed engine, start no Wine):
cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::engine_copy::tests::real_steam_engine_copy_on_the_installed_engine
cargo test -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::engine_copy::tests::real_a5_exports_of_the_patched_and_stock_winemac
cargo test -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::engine_copy::tests::real_a1_imports_resolve_against_the_installed_engine
# M-01: vendor/wine-winemac/SOURCE.md "Rebuild check"
```

## 3. Self-check results: tests, fmt, clippy — not a PASS confirmation
| Check | Result |
|---|---|
| `cargo fmt --all --check` (root, src-tauri) | run: clean, in the worktree and on the extract |
| clippy `-D warnings`, `vuretro-library` + `vuretro-runner` (the library's direct dependents), all targets | run: clean, in the worktree and on the extract |
| tests `vuretro-library` + `vuretro-runner` | run: 669 + 72 passed, 0 failed (21 + 1 ignored), in the worktree and on the extract |
| src-tauri clippy `-D warnings` + tests | run: clean, 29 passed, in the worktree and on the extract |
| Red before code | run: 24 of the new tests failed at `f5aa944`, as expected. U-19 (source/env half), U-20, U-21 and the same-environment test passed before the code: they are regression pins |
| npm / UI | skipped: no UI file changed |
| R-01..R-03 | skipped: by instruction (the Tester runs them) |
| M-01 rebuild | skipped: not asked; needs the tarball download |

## 4. Spec gaps, contradictions, departures (no expected value changed)
The spec is a draft, and the BA is aligning it with the design (design section 11, A-1..A-5). I implemented the design's reading, for example: values written only when `steam.exe` is not running; clone or nothing.

Departures, each the smallest safe option:
1. **Vendored file names (PM instruction over design §1).** The patch keeps its spike name `patches/winemac-dock-hidetray.patch`, not `0001-vuretro-…`. The T1/T2 variant is vendored and marked "not applied" (the design says not vendored). `SHA256SUMS.txt` is the spike's file, verbatim; its paths are relative to the spike folder.
2. **`build.sh` work folder.** It is now `$TMPDIR/vuretro-winemac-build`, not the spike's `tmp-build/`. Byte-reproducibility from the new path is not re-verified (M-01 not run).
3. **The action.** It is `Action::SetAppDefault(AppExe, AppDefault)`, with a closed `AppExe { Steam }` and the table `APPDEFAULTS: &[(AppExe, AppDefault)]`, instead of `SetAppDefault(AppDefault)` + `APPDEFAULT_EXES: &[&str]`. The list stays closed: no string reaches `reg`.
4. **`APPDEFAULT_WRITE = 5 s`** is in the adapter (`steam/client.rs`), not in `vuretro_core::steam::limits`, because design §1 also says nothing in `vuretro-core` changes.
5. **`EngineChoice`** has two extra fields, `build` and `made_ms`, for the log line.
6. **The log line** carries the first 12 hex of the patched SHA (`09d3028268fe`). Design §6 shows `09d30282fe65`, which looks like a typo.
7. **Remove.** Each marked or `.work-*` child of `native/steam-engine/` is set aside as `native/.steam-del-engine-<t>-<n>` and deleted, and the folder is removed only when empty. Renaming the whole folder would let a later sweep delete any foreign content in it.
8. **`CLONE_NOFOLLOW`** (0x0001, `<sys/clonefile.h>`) is defined locally: `libc` 0.2.191 has `clonefile` but not the constant.
9. **Foreign entries** in `steam-engine/` are noted with `log::info!` (the app log), not in `steam.log`.
10. **Extra fixed reason words:** `stock-not-found`, `write-failed (errno N)`, `rename-failed (errno N)`, `no-copy` (from `look`), and `no-copy-on-this-machine` (the trait's default).
11. **The override** prunes the copy, as design §3.2 step 1 says. The copy is made again (about 1 s) at the next cold start without the override.
12. **Changes to test code, for the Tester's review.** No expected value changed. Existing call-order and limit expectations are unchanged.
    - The `Bed` fake and the Play `FakeSys` record the value writes apart from `calls`.
    - Two existing Play tests that call `start` directly now pass `EngineChoice::stock("/x/bin/wine")`, because the signature changed.
    - The allowlist in `the_helpers_outside_the_steam_folder_are_the_known_ones` gained four entries: `engines::WinemacPairing`, `STEAM_WINEMAC`, `PATCHED_WINEMAC` and `engines_dir`. These are constants and a path; they read nothing under the Steam prefix.
    - Hashes are read through `guard::read_bytes`, so the "no read outside the guard" scan holds.
13. **U-03** also accepts the patch's WCHAR-array spelling of `ShowTrayIcon` (`{'S','h','o',…}`).

## 5. Not done, known limitations, not verified
- Nothing was run under Wine, Steam or the app. No real engine was cloned.
  - `clonefile` was exercised only on a small fake engine tree in the macOS temp folder (APFS).
  - R-01..R-03 and M-01 were not run.
- Not verified on the real engine:
  - that `remove_dir_all` works if the engine holds read-only folders;
  - the time and disk budgets of design §8;
  - that Wine sees no prefix update after the switch (K1);
  - that `explorer.exe` follows the engine (K2).
- S3 (THIRD-PARTY-NOTICES, SECURITY-PRIVACY, SAD, ADR-012 accepted, user guide) is not done; it waits for the go.
- One Mac, macOS only. Linux and Windows builds were not compiled here. The new code is `cfg(target_os = "macos")` except the pairing struct and constant.

## 6. Fix round
None (r1).

## 7. S3 note (docs only, after the go, CD-038)
Base: `d576dfb`, then `git merge main` (`9e871c0`, no conflict, no history rewritten; brings in the hidden guide draft of `0a05bdf`). No code changed; the Tester's run on `d576dfb` is unaffected.

| Commit | What |
|---|---|
| `d55afab` | `THIRD-PARTY-NOTICES.md` §1: a row for the modified Wine `winemac.so` (LGPL-2.1-or-later, Wine 10.0 tarball `c5e0b3f5…3601`, the four files changed and the date (LGPL §2(a)), `vendor/wine-winemac/`, the source offer, the tarball mirror due at the first release that ships it); the minifb note "`vendor/` holds only this crate" corrected; an open item for the mirror |
| `7b1e855` | `SECURITY-PRIVACY.md` §2 (boundary 6), §5/§6 (no network; stored: `native/steam-engine/sikarugir-10.0-<sha12>/` APFS clone with the mark file, `ShowInDock`/`ShowTrayIcon` = `n` under `HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver`, no account data), §8 (the embedded, SHA-checked driver) |
| `1d9bf60` | `vendor/wine-winemac/SOURCE.md`: the `build.sh` line of `SHA256SUMS.txt` is the spike's script; the vendored script's SHA-256 is `b7b85a34…f7bf7`; the other spike-only lines named |
| `28f5b68` | `PC-INSTALL.md` "Steam": the known issue and the hidden draft replaced by "Steam in the Dock and the menu bar" (one Dock icon, no menu-bar item, Open Steam, quit from Steam's window menu or with vuretro, old menu issue gone, the stock-engine fallback in plain words). "Not goals" line left for STEAM-1 slice 4 |
| `78e7bb8` | `CHANGELOG.md` Unreleased, Fixed: one line |

Checks: docs only, so no cargo or npm (CD-006). `SOURCE.md` is read by U-03 (`steam/tests.rs:2208`); the edit only adds text, and the three asserted strings (patched SHA, tarball SHA, `LGPL-2.1-or-later`) were checked with `grep` in a clean `git archive` extract of the head; U-03 itself was not run.

Not done in S3: SAD 5.4, 6 and 12 (`native/steam-engine/`) are the TA's (conformance §4.3); the tarball mirror is a release act. The guide's wording on the helper Dock icon after the window closes does not say what a click does (Q-06 open).

## 8. Fix round r2 (Tester r1: DEF-STEAMTRAY-01, DEF-STEAMTRAY-02)
Base `17f2b3c`. No expected value of an existing test changed; no history rewritten.

| Commit | What |
|---|---|
| `b0a0521` | Red test `engine_copy::tests::making_the_copy_refuses_a_link_in_place_of_the_folder` (the Tester's E1): a link at `native/steam-engine` to a folder holding a marked `victim/` and a `.work-7/`. Expects stock with reason `steam-engine-not-a-folder` from `ensure` and `look`; `ensure` without pairing, with the override, and `prune` leave the target unchanged (walkdir manifest, links not followed); the link stays; a plain file in its place is refused and kept. Failed before the fix (`patched: true`, copy made through the link) |
| `e839c47` | DEF-01: `dir_is_own()` (`symlink_metadata`, never follows): `native/steam-engine` must be a real folder or absent. `ensure` and `look` return stock with `steam-engine-not-a-folder` (logged on `ensure`); `prune` does nothing and logs. Marked subfolders that are links were already skipped (`real_dir`, U-09). DEF-02: `#[cfg_attr(not(target_os = "macos"), allow(dead_code))]` on `WinemacPairing` and `STEAM_WINEMAC`, so the U-02 pairing test still runs on every OS |

Self-check (not a PASS confirmation), on a clean `git archive e839c47` extract, `CARGO_TARGET_DIR=.claude/cargo-target/steamtray`, CXXFLAGS as in the Makefile:
- `cargo fmt --all --check` (root) OK; `cargo fmt --check` (src-tauri) OK.
- `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` OK; `src-tauri: cargo clippy --all-targets -- -D warnings` OK.
- `cargo test -p vuretro-library -p vuretro-runner`: library 670 passed, 21 ignored; runner 72 passed, 1 ignored; 0 failed. `src-tauri: cargo test`: 29 passed.
- `cargo clippy --target x86_64-unknown-linux-gnu -p vuretro-library`: not run, no Linux target installed (only the two Apple targets). Instead the Tester's simulation was repeated on a second extract (`target_os = "macos"` replaced by an OS name that matches nothing in `crates/library/src`, `cargo clippy -p vuretro-library --lib`): the only lint left besides the simulation's own `unexpected cfg` notes is the pre-existing `make_prefix_at is never used` (`wine_installer.rs:1531`, on `main` too; out of scope, for the PM's backlog). `WinemacPairing` and `STEAM_WINEMAC` no longer warn.

```
X=<scratch>/extract && git archive e839c47 | tar -x -C "$X" && cd "$X"
export CARGO_TARGET_DIR=<repo>/.claude/cargo-target/steamtray CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check && (cd src-tauri && cargo fmt --check)
cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test -p vuretro-library -p vuretro-runner
cargo test -p vuretro-library --lib engine_copy
(cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test)
```

Gaps and not verified:
- `steam-engine-not-a-folder` is a new fixed reason word for the `Steam's engine:` log line (design §8 lists the others); it never reaches the UI. The TA may want it named in the design.
- The check is a check-then-act: a link planted between the check and the `create_dir_all`/`rename` is not caught (same as `remove()`). Not addressed.
- Not run on a real Linux or Windows runner; nothing run under Wine, Steam or the app.
