---
id: TD-ZIP-ZSTD
status: draft
date: 2026-12-14
author-role: ta
sources: Cargo.lock (zip 9.8.0), zip-9.8.0 Cargo.toml (registry), crates/library/src/unpack.rs, wine_installer.rs:1222, Engineer handoff 2026-12-14-handoff-blazblue-zip-r1
links: crates/library/Cargo.toml
---
Role: ta

# Tech design: zstd entries in zip archives (BlazBlue Centralfiction zip)

Level: 1 (one dependency feature, no format or API change). Not an ADR by the repo rules (no stored format, IPC contract or architecture changes), but a dependency feature change: the user is told and may veto (see section 1).

## 1. Reading zstd entries (zip method 93)
Facts: `Cargo.lock` has zip 9.8.0 (9.9.0 also in the local registry). Its features: `zstd = ["dep:zstd"]` (zstd crate ^0.14.4, default-features off, C zstd through zstd-sys) and `zstd-rs = ["zstd", "zstd/rust-backend"]` (same crate, pure-Rust backend). No zstd crate is in Cargo.lock or the local registry yet, so neither is verified to build here.

| Option | Pros | Cons | Cost |
|---|---|---|---|
| A. `features = ["deflate", "zstd"]` (C zstd via zstd-sys, built by cc-rs) | Reference decoder, fastest (about 1 GB/s class), what the zip crate tests; cc-rs already used by unrar_sys in this workspace, so no new toolchain need | New C compile on 3 OSes (about 20 s clean build, no extra system lib: zstd-sys vendors the source); adds roughly 0.5 to 1 MB | one line in Cargo.toml |
| B. `["deflate", "zstd-rs"]` (pure-Rust backend of the same crate) | No C | Newer, less used path; slower (about 2 to 3x, could matter at 17 GB); I could not verify it builds or how stable it is; the feature is also named in the zip crate's miri set, so it is maintained | one line, but needs a real-size timing run |
| C. Own decoder or another zip crate | none | Rewrite risk, scope | high |

Recommendation: A. Reasons: speed on a 17 GB file matters more than avoiding a C build we already accept (unrar_sys); smallest risk of wrong output. Fallback: if the Windows or Ubuntu build of zstd-sys fails, switch to B (same API, one word). Neither changes code in unpack.rs.

Licence: zip crate MIT (read from its Cargo.toml). zstd and zstd-sys crates are MIT/Apache-2.0 (not verified from source, not in the local registry; from my knowledge); the bundled C zstd is dual BSD-3 / GPL-2: we take BSD-3 (compatible, needs the notice in the third-party notices if the repo keeps one). No code is copied; it is a normal crates.io dependency, so no `vendor/` record. The Engineer must confirm the licences from `cargo metadata` after the fetch.

Stakeholder: adding a dependency with C code is borderline "dependency" under the TA's remit. Because the repo already ships C via cc-rs, I treat A as within the existing architecture. If the PM prefers to ask, send the table above with A recommended.

Build effect: enable the feature on `crates/library` only; the other crates inherit it through the library. Check `cargo tree -i zstd-sys` shows one copy (no duplicate of zstd from another crate; the lock has none today).

## 2. Related risks
Both are separate backlog items, not part of this fix. Reason: the fix is a one-word feature; these touch the install flow and UI text and need their own spec and tests.
- R1 Free space: `unpack_into_game` extracts a huge archive with no check, and a full disk gives a half-written `game.unpacking`. Minimal design: before `extract`, sum the uncompressed sizes of the entries (zip: `entry.size()`, 7z: header sizes; rar: skip and say so) and compare to the free space of the target volume plus a margin (for example 5 % or 500 MB, whichever is bigger). If short, return an error that names needed and free GB, before writing anything. Free space: `sysinfo` is already a dependency of `library` with `default-features = false, features = ["system"]`; its disk API needs the `disk` feature, or use `fs4` (tiny, MIT/Apache); I recommend enabling the sysinfo `disk` feature (no new crate). The check sits in `unpack.rs` as a pure function taking the sizes and the free bytes, so it is tested with numbers, no disk. Also remove `game.unpacking` on failure.
- R2 Progress text: `wine_installer.rs:1222` says "a minute or two" (line 1602 doc comment too). Minimal design: the text says "Unpacking the game's files (this can take a long time for big games)", and for archives above a threshold (for example 2 GB, computed from the same size sum) shows the size, "about 17 GB". Real progress (bytes done / total) needs a callback parameter on `extract`; log it every N MB through the existing `log`. Keep it for the item, not this fix.
Log both as New in `docs/04-wbs/backlog.md` (PM). A third observation to log: the zip is already an installed game folder; the flow still treats it as an installer archive. Not my call (BA).

## 3. Tests
- The Engineer's synthetic test `a_zip_with_zstd_entries_unpacks` builds a zip with method 93 entries. Keep it. To keep the test independent of the C dependency, write the fixture with a pure-Rust encoder or fixed bytes: either a small checked-in byte array (a zip with one zstd entry, a few hundred bytes, generated once and recorded with its source in the test comment), or compress with the `zstd` crate as a dev-dependency only if A is chosen. The checked-in bytes option makes the test valid for both A and B and proves the reader, not the writer; I recommend it, plus the writer-based round trip as an extra.
- Add: a stored entry and a zstd entry in the same zip (BlazBlue mixes methods); a corrupt zstd entry returns a text error, not a panic.
- Real machine, not CI: the 17.4 GB archive (time, memory flat, free space), on macOS first, and one Windows run of the build only (compile check). Unit tests cover R1 and R2 later as pure functions.
- Checks to run (scope): `cargo fmt --all --check`, clippy and tests of `library` and its dependents (`play`, `src-tauri` if they depend on it).

## 4. Network
Yes: the Engineer's sandbox does not have `zstd`, `zstd-safe`, `zstd-sys` in the registry (only zip and cc). Cargo needs to fetch them (crates.io). PM's step (the PM is the only one who changes the environment): run `cargo fetch` (or allow the network for the Engineer's `cargo build`) in the worktree, then commit the updated `Cargo.lock`. The Engineer then builds offline. A working C compiler is needed (the macOS CLT workaround in AGENT.md applies).

## Not verified
Nothing was built or run. zstd crate licences, size and build time figures, and the zstd-rs backend's behaviour come from my knowledge, not from source here (the crates are not in the local registry; no network used). The Engineer's branch was not read beyond the task text. `sysinfo` 0.33 `disk` feature name is from memory.
