---
id: TEST-STEAM-TRAY-1-r1
status: draft
date: 2026-12-23
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-23-handoff-steam-tray-1.md (r1, with section 7 at 17f2b3c); docs/03-design/STEAM-TRAY-1/tech-design.md; docs/01-business-analysis/spec/steam-engine-patch.md (draft); ADR-012 (Accepted, CD-038); docs/06-governance/process.md "Which checks to run"
links: STEAM-TRAY-1; ADR-012; CD-038; DEF-STEAMTRAY-01; DEF-STEAMTRAY-02
---
Role: tester

# Test report: STEAM-TRAY-1 r1

- Builds tested:
  - code baseline `d576dfb` (code head `a662676`), on a clean `git archive` extract;
  - docs head `17f2b3c` (S3 docs, plus the merge of `main` at `9e871c0`), on a second clean extract.
  - `git diff --stat d576dfb 17f2b3c -- crates src-tauri ui Cargo.* vendor/wine-winemac/{winemac.so,build.sh,patches}` is empty, so the d576dfb code results apply to 17f2b3c.
- Date: 2026-12-23.
- Environment: macOS 27.2.1 arm64, Apple clang 21.0.0, locked toolchain. `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"`. Own target folders under `.claude/cargo-target/test-steamtray{,-tauri,-red,-explore}`.
- Intake (PRO-34): the worktree `git status --porcelain` was empty at d576dfb and at 17f2b3c. Both extracts are in the scratch folder, not in the repository.

## 1. Verdict: code-level PASS (0 blocker, 0 major, 2 minor)

- Every scoped check is green on clean extracts of both heads.
- The 24 new tests failed at `f5aa944` and pass now, with no expected value changed.
- R-01..R-03 and M-01 (twice) pass.
- The code matches the design and spec on every point checked. The two minor defects are below.
- **Not a release acceptance.** CD-038's gate is still open: the stakeholder's own Steam, signed in, on the packaged build (5 starts, Open Steam, 5 minutes fullscreen, one D3D11 game through Steam), plus the design's A-1..A-7. REQ-STEAMPATCH-20 item 3 (the spec approved; it is still draft) is also open. The PM decides on the merge.

## 2. Figures: scope and checks

Scope (CD-006). `git diff --name-only $(git merge-base main d576dfb)...d576dfb` changed:
- `.gitignore`;
- `crates/library/src/adapters/{engines.rs, steam/{client,command,engine_copy,mod,play,real,setup,tests}.rs}`;
- `vendor/wine-winemac/**`;
- two Engineer docs.

The changed crate is `vuretro-library`. Its direct dependents are `vuretro-runner` and `src-tauri`. 17f2b3c adds docs only (S3, and the docs merged from main).

| Check | Result |
|---|---|
| `cargo fmt --all --check` (root, d576dfb extract) | run: clean |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` (d576dfb) | run: clean |
| `cargo test -p vuretro-library -p vuretro-runner` (d576dfb) | run: library 669 passed, 0 failed, 21 ignored; runner 72 passed, 0 failed, 1 ignored |
| src-tauri `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (d576dfb) | run: clean, clean, 29 passed |
| `vendor/**` row: `cargo check --workspace` | skipped: covered by the clippy and tests of every crate that uses the vendored file (only `vuretro-library` embeds it). Other workspace crates were not built |
| Red first: `cargo test -p vuretro-library --lib -- adapters::steam adapters::engines` at `f5aa944` | run: 24 failed, 143 passed. The 24 are U-01..U-11, U-13..U-18, U-22, the extended builder test (U-12) and the Play U-13/14 test. U-19 (adapter half), U-20, U-21 and the same-environment test passed before the code; they pin existing behaviour (as the handoff says) |
| Expected values unchanged between `f5aa944` and `a662676` | run (read the diff): 3 test edits. 2 Play tests pass `EngineChoice::stock(...)` because the signature changed, and one `slice::from_ref` is equivalent. No assertion removed or loosened |
| U-03 + U-01 by `--exact` on the 17f2b3c extract (U-03 reads `SOURCE.md`) | run: 2 passed |
| R-02 `real_a5_exports_of_the_patched_and_stock_winemac` | run: passed |
| R-03 `real_a1_imports_resolve_against_the_installed_engine` | run: passed (ntdll 37 imports, win32u 65 imports, all exported) |
| R-01 `real_steam_engine_copy_on_the_installed_engine`, `--release` | run: passed. First copy 66 ms (budget 3 s), again 1.8 ms (budget 15 ms), about 1.13 MB of disk (budget 10 MB), manifest differs only in `winemac.so`, `codesign -v` OK, `wine.inf` mtime equal |
| M-01 rebuild, `build.sh` twice from the verified tarball, two different `$TMPDIR` work paths | run: both `09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404`, byte-identical to the vendored file. Departure 2 (new work folder) does not affect reproducibility |
| Vendored file provenance | run: `winemac.so`, both patches and `COPYING.LIB` equal the spike originals and the `wine-10.0` tree. The vendored `build.sh` SHA is `b7b85a34…7bf7`, as `SOURCE.md` at 17f2b3c says |
| npm / UI | skipped: no UI file changed |
| Linux / Windows compile | skipped: no such Rust target is installed (only the PM installs tools). Partly replaced by a simulation (DEF-STEAMTRAY-02) |
| Full suite | skipped: not asked ("test all" not given) |

How the R tests were run. R-01..R-03 never touch a Wine prefix. They write only to the macOS temp folder and read an engine. To avoid even pointing the tests at the stakeholder's data folder, I set `VURETRO_TEST_STEAM_ENGINE` to an APFS clone (`cp -cRp`) of the installed engine in the scratch folder. That clone was a read-only use of the installed engine: same 6,144 entries, stock `winemac.so` `e55ad44f…81d9`, same `wine.inf` mtime. The installed engine's `winemac.so` SHA is unchanged after all runs.

## 3. Defects

New, both minor:
- [DEF-STEAMTRAY-01](2026-12-23-DEF-STEAMTRAY-01-steam-engine-link.md): with a link at `native/steam-engine`, `ensure`/`prune` follow it. They delete marked folders at the target and write the copy outside the data folder. `remove()` refuses the same link.
- [DEF-STEAMTRAY-02](2026-12-23-DEF-STEAMTRAY-02-nonmac-dead-code.md): on non-macOS builds `WinemacPairing` and `STEAM_WINEMAC` are dead code, so ci.yml's clippy `-D warnings` gets two new errors (simulated). `main` seems to have one such error already (`make_prefix_at`), out of scope, for the backlog.

Closed: none. Open blocker or major: none.

## 4. Beyond the suite

Exploratory cases E1..E8 ran in a scratch copy of the code; the branch is unchanged. All 8 ran; 7 behave as designed and E1 is DEF-STEAMTRAY-01:
- E2: a link at the key folder is removed (not followed), and the copy is made.
- E3: a leftover `.work-<own pid>` is cleared.
- E4: a marked copy without `bin/wine` is not used by `look` and is made again by `ensure`.
- E5: a stock wine outside the engines folder gives `stock-not-found`, and nothing is made.
- E6: `engines/sikarugir-10.0` as a link is refused.
- E7: a mark that is a folder, not a file, does not count. A foreign file and a foreign folder survive `ensure` and `remove`.
- E8: 5 more `ensure` calls make no clone and return the same path.

Review against the design and spec (read, plus the tests above):

| Point | Finding |
|---|---|
| Clone or nothing | `clonefile` with `CLONE_NOFOLLOW` only. Any error leads to `clone-failed (errno)` and the stock engine. No copy fallback exists (U-08) |
| SHA before and after | The stock `winemac.so` is checked against `stock_winemac_sha256` before the clone (U-07). The new file is checked (SHA and length) after writing (U-06). On reuse the copy's file is hashed (U-05 tamper case) |
| Atomic, idempotent | Work in `.work-<pid>`, mark written, then one `rename`. A crash leaves only `.work-*`, which is pruned. Reuse makes no clone (U-05, E8) |
| Never switch under a running Steam | `engine_for` takes the adapter mutex. When the probe sees any process of the prefix it calls `look`, which is read only (U-10 both halves) |
| Fallback with one log line | One `Steam's engine:` line per cold start, after the log rotation. It carries the fixed reason words and the first 12 hex only (U-16) |
| Values only before a cold start | Written only when `!probe().steam`, before `steam.exe` is spawned. None on a hand-off. Still written when only a server lingers (U-13). A failure gives one line and Steam starts (U-15). The arguments come from closed enums |
| Copy outside `engine-copies/`, not swept | `native/steam-engine/`. `prune_engine_copies` and `storage::clean("engine-copies")` leave it (U-11). `engines::list/locate` never return it (U-22) |
| Remove Steam deletes only ours | Only marked or `.work-*` real folders are set aside as `.steam-del-engine-*` and deleted. The folder itself is removed only when empty, and a link is refused (U-17, E7). Gap: DEF-STEAMTRAY-01, in `ensure`/`prune`, not in `remove` |
| Embedded on macOS only | `PATCHED_WINEMAC` and `engine_copy` are `cfg(target_os = "macos")`. The pairing is not (DEF-STEAMTRAY-02) |
| Environment-equality test | `every_steam_command_carries_the_same_environment` lists every `Action` variant, including both `SetAppDefault`. U-14 checks that every built program and `DYLD_FALLBACK_LIBRARY_PATH` of a whole run come from the copy, with `make_prefix` on the stock engine |
| No account data read | No new read under the Steam prefix. Hashes go through `guard::read_bytes` (16 MiB cap, no links, credential guard). The helper allowlist gained 4 entries, all constants or the engines path |
| LGPL files | `COPYING.LIB` (identical to wine-10.0's), the patch with its LGPL header, `build.sh`, `SOURCE.md` (tarball URL and SHA, toolchain, rebuild check). U-03 passes at 17f2b3c |

Departures in handoff section 4, judged:
1. File names, and the T1/T2 patch vendored as "not applied": acceptable. Documented in `SOURCE.md` and THIRD-PARTY-NOTICES. Not built (M-01 output equals the shipped file).
2. Work folder under `$TMPDIR`: acceptable. M-01 shows byte-identical output from two different paths.
3. `SetAppDefault(AppExe, AppDefault)` with a closed table: acceptable, stricter than the design (no string list).
4. `APPDEFAULT_WRITE` in the adapter: acceptable, consistent with "nothing in vuretro-core changes".
5. Extra `EngineChoice` fields: acceptable (log only).
6. 12-hex log value `09d3028268fe`: correct. The design's `09d30282fe65` is a typo; the TA should fix it.
7. Remove sets aside only our children: acceptable and safer than renaming the whole folder.
8. Local `CLONE_NOFOLLOW = 0x0001`: correct value per `<sys/clonefile.h>`. R-01 shows links stay links.
9. Foreign entries go to the app log: acceptable.
10. Extra reason words: acceptable (fixed words plus errno).
11. The override prunes the copy: per the design; the copy is made again at the next cold start.
12. Test-code changes: reviewed, not weakened. The fakes record the value writes apart from `calls`. Their order is asserted in U-13 through `seq`, so the existing order assertions stay exact.
13. U-03 accepts the WCHAR-array spelling: acceptable. The patch really uses that form.

S3 docs at 17f2b3c (reading review):
- THIRD-PARTY-NOTICES: the Wine entry has the licence, base and SHA, the vendored files, a notice of change (files and date), "Wine loads it", the source offer and the open tarball-mirror act. It matches REQ-STEAMPATCH-18.
- SECURITY-PRIVACY 6 and the data table: accurate against `engine_copy.rs`, `client.rs`, `command.rs` and `engines.rs`. Two notes:
  - "no file outside the data folder" is untrue in the DEF-STEAMTRAY-01 case;
  - the integrity table says the copy is used only when the stock and patched SHAs match. That holds when the copy is made. On reuse only the copy's file is re-hashed, and `look` checks only the mark.
- `SOURCE.md` note: the `build.sh` hash is verified (above).
- PC-INSTALL and CHANGELOG: read only, not verified against a run.

Real app (observed, not driven):
- At 20:21 a packaged branch build (`.claude/cargo-target/steamtray-build-tauri/.../Vuretro.app`) was running, started by someone else: the stakeholder's trial.
- That run made `native/steam-engine/sikarugir-10.0-09d3028268fe/` in the stakeholder's data folder. Its `winemac.so` hashes `09d30282…a404`.
- `ps` shows `wineserver` from the copy, and `steam.exe -silent` and `steamwebhelper.exe` running.
- I did not start, stop or click anything, and read no Steam or account file. Whether the Dock and menu bar look right is for the stakeholder's acceptance.

## 5. Not run, and why
- CD-038 acceptance on the packaged build, and the design's A-1..A-7: the stakeholder's runs. The gate is open.
- Linux and Windows compile and clippy: no target installed. Only a simulation (DEF-STEAMTRAY-02).
- `cargo check --workspace`: covered by the crate checks (above). Other crates not built.
- Wine-level behaviours by the Tester: K1 (no prefix update window), K2 (`explorer.exe` engine), the value-write timing and mixed engines. They need Wine and Steam runs, which were not allowed in the stakeholder's prefix.

## 6. Traceability
- Covered by tests run here: AC-01..AC-10 at code level (U-01..U-22, R-01..R-03).
- AC-11: by reading and U-03.
- AC-T1: by M-01.
- Not covered: AC-A1..A4 and AC-T3..T9 (trial or acceptance, the stakeholder's). The AC-02 "stock fixture byte-identical after remove" half is covered for make and remove (U-04, U-17). Remove after a real use is not run.

## 7. Residual risks and recommendations
- Fix DEF-STEAMTRAY-01 (check `native/steam-engine` with `symlink_metadata` in `ensure`/`prune`, as `remove` does). Fix DEF-STEAMTRAY-02 (`cfg` or use the pairing items). Both are small. They can go in a fix round or be logged, as the PM decides.
- PM: log the possible pre-existing non-macOS dead code `make_prefix_at` (out of scope).
- TA: correct the design's log example `09d30282fe65` to `09d3028268fe`.
- `shut_down` and `signed_in` probe again inside `engine_for`. If every process ends between the two probes, `ensure` may make the copy during a shutdown. This is harmless (the prefix is idle), so it is noted only.
