Role: tester

# Test report: ZIP-ZSTD (zstd entries in zip), r1

Branch `fix-blazblue-zip`, worktree `.claude/worktrees/eng-blazblue`, head 6c742c4 (merge-base with main: c1dcf81). Machine: macOS, offline, CXXFLAGS as the Makefile. CI is off; local checks only.

## Scope (CD-006)
`git diff --name-only` against the merge-base: `Cargo.lock`, `crates/library/Cargo.toml`, `crates/library/src/unpack.rs`, two Engineer handoffs. (Plain `git diff main` also lists docs/backlog/tech-design because main moved on; these are not branch changes.) Uncommitted in the worktree: `src-tauri/Cargo.lock`. Rust change, so: fmt, clippy and tests of vuretro-library and its direct dependent vuretro-runner (cargo metadata: runner is the only workspace dependent; vuretro-app in src-tauri also depends on library, which is a separate workspace), `cargo check` of src-tauri.

## Read (diff)
- `crates/library/Cargo.toml`: only `zip` features `["deflate"]` -> `["deflate", "zstd"]`.
- `unpack.rs`: a single hunk, inserted after `mod tests {` (+147 lines, 0 removed): test helpers (crc32, zstd_frame, raw_zip), a 143-byte fixed zip, 4 tests. Production code unchanged. Confirmed.
- Root `Cargo.lock`: +29 lines, only zstd, zstd-safe, zstd-sys, jobserver, cc, pkg-config entries / edges.
- `src-tauri/Cargo.lock` (uncommitted): +41 lines: new packages `zstd` 0.14.5, `zstd-safe` 8.4.0, `zstd-sys` 2.2.0+zstd.1.6.0, `jobserver` 0.1.35; new dependency edges `zip -> zstd`, `cc -> jobserver, libc`; jobserver -> getrandom 0.4.3, libc (existing packages). `cc` and `pkg-config` packages already existed there (pkg-config appears only as an edge of zstd-sys). Nothing else changed (no version bumps, nothing removed). **It must be committed**: src-tauri is its own workspace with its own lock file; without it the app build changes the lock (and `--locked` builds fail). Note the lock is in the app build the user ships.

## Checks
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: ok |
| `cargo clippy --offline -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run: clean (only a C warning from the third-party minifb build script) |
| `cargo test --offline -p vuretro-library -p vuretro-runner` | run: library 204 passed / 0 failed / 11 ignored; runner 72 passed / 0 failed / 1 ignored |
| `unpack::` tests | run: 12 passed, including the four zstd tests (zip_with_zstd_entries, checked_in_zip, mixing_stored_and_zstd, corrupt_zstd_entry) |
| `cargo check --manifest-path src-tauri/Cargo.toml --offline` | run: ok (zstd-sys C build compiles on macOS) |
| `cargo tree -i zstd-sys` (root and src-tauri) | run: one copy, zstd-sys 2.2.0 <- zstd-safe <- zstd <- zip 9.8.0 <- vuretro-library <- runner / vuretro-app |
| Mutation (scratch copy of HEAD in the scratchpad, own target dir, branch untouched): `zstd` feature removed | run: 3 tests FAIL (zip_with_zstd, checked_in_zip, mixing). The 4th (corrupt entry) still passes without the feature, because any error satisfies it: it guards "no panic", not the feature. Not a defect. |
| Synthetic realistic zip (scratch copy with feature restored, test calling `unpack::extract`): 12 entries, 1.5 MB, alternating stored and zstd method 93, real frames from the `zstd` CLI (levels 3, random and compressible data, empty file, 0.7 and 1.5 MB entries) | run: extracted; every entry's size and CRC32 equals the original (0 bad) |
| Licences (cargo metadata) | run: zip MIT; zstd BSD-3-Clause; zstd-safe BSD-3-Clause; zstd-sys BSD-3-Clause AND BSD-2-Clause; jobserver, cc, pkg-config MIT OR Apache-2.0. All permissive; compatible with the MIT repo. |
| Third-party notices file | run (searched the tree outside target/node_modules): there is none (no NOTICE / THIRD_PARTY / licenses file). README links `LICENSE` and the ARCHITECTURE licence section, which covers cores only, not Rust crates; no existing crate (sevenz-rust2, unrar, zip, ...) is listed either. BSD licences require the notice to be reproduced in binary distributions, so a notices file is a gap for the project as a whole, not a new defect of this change. Recommend a backlog item (see below). |
| Rust tests of other crates / vuretro-app tests, UI | skipped: not touched, no dependents beyond those named; app only `cargo check`ed |

## Defects
None blocker or major. Observations (not defects of this change):
- OBS-1 (minor, process): `src-tauri/Cargo.lock` is uncommitted; commit it with the branch.
- OBS-2 (minor, docs/legal): no third-party notices file; the BSD-3/BSD-2 notice of zstd should be reproduced with shipped binaries. Suggest a backlog item "THIRD-PARTY notices for Rust dependencies" (all crates, not only zstd); the TA's design guessed MIT/Apache for zstd, the real licence is BSD.

## Verdict: PASS (for what was verified)
0 blocker/major defects; all cases I set were run. Conditions for the PM: commit `src-tauri/Cargo.lock`; log OBS-2 in the backlog.

## Not verified
- The real 17.4 GB BlazBlue archive (not touched, per instruction): real zstd frames of that packer, multi-GB entries, zip64, speed, memory, free disk space (TA risks R1/R2 are separate items).
- Windows and Ubuntu builds of zstd-sys (C compiler there, `cc` crate); only macOS compiled. CI is off, so nothing covers them until a build is requested.
- The real app (install flow, progress UI); no Wine, no game launch.
- Python's zipfile (3.13) cannot read method 93, so the synthetic zip's validity was checked by comparing the extraction to the originals, not by a second zip reader.

Scratch files: `/private/tmp/claude-501/s/470997086627/scratchpad/` (mut, mut-target, synth.zip, mkzip.py), outside the repo.
