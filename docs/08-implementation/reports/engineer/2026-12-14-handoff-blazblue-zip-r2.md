Role: engineer

# Handoff: BlazBlue-Centralfiction-AnkerGames.zip, zstd entries in zip (r2, supersedes r1: not blocked any more)

## Root cause (unchanged, see r1)
`zip` was built with `["deflate"]` only; 4903 of 18773 entries of the user's zip use zstd (method 93), so `unpack::extract` failed with `compression method not supported: 93`.

## Change (branch fix-blazblue-zip, TA design docs/03-design/ZIP-ZSTD/tech-design.md, option A)
- `crates/library/Cargo.toml`: `zip` features `["deflate", "zstd"]` (f0c4fba); `Cargo.lock` by the PM (30fbde3: zstd 0.14.5, zstd-safe 8.4.0, zstd-sys 2.2.0+zstd.1.6.0).
- Tests in `crates/library/src/unpack.rs` (19abb67, a8f2f7a): synthetic zstd zip; 143 fixed bytes with origin in the comment; stored+zstd mixed zip; corrupt zstd entry. No code change in `unpack.rs` was needed.

## Checked (macOS, offline, CXXFLAGS as the Makefile)
- `cargo fmt --all --check`: ok.
- `cargo clippy --offline -p vuretro-library -p vuretro-runner --all-targets -- -D warnings`: clean.
- `cargo test --offline -p vuretro-library -p vuretro-runner`: library 204 passed (11 ignored), runner 72 passed (1 ignored), 0 failed. The 4 zstd tests in `unpack::` pass, before the feature 3 of them failed with `compression method not supported: 93`.
- Corrupt entry: real decoder errors are text, no panic: bad magic gives `cannot unpack it: Unknown frame descriptor`; a cut frame gives `cannot unpack it: incomplete frame`.
- `cargo check --manifest-path src-tauri/Cargo.toml --offline`: ok. The C build of zstd-sys worked on macOS; the fallback `zstd-rs` was not needed.
- `cargo tree -i zstd-sys`: one copy (zstd-sys 2.2.0 <- zstd-safe 8.4.0 <- zstd 0.14.5 <- zip 9.8.0 <- vuretro-library <- runner).
- Licences (cargo metadata): zip MIT; zstd BSD-3-Clause; zstd-safe BSD-3-Clause; zstd-sys BSD-3-Clause AND BSD-2-Clause. These differ from the TA's guess (MIT/Apache); all permissive. TA/PM: check whether the repo keeps a third-party notices file that needs the BSD notices.

## Not verified
The real 17.4 GB archive was not unpacked (so real zstd frames, speed, memory and free space are untested); Windows and Ubuntu builds of zstd-sys not compiled; no real app run, no install, no Wine, no game launch; no other crate's tests (dependents are only runner and src-tauri; src-tauri was only `cargo check`ed). The related risks R1/R2 of the TA's design (free-space check, wrong "a minute or two" text) are not done (separate items). Nothing pushed or merged.
