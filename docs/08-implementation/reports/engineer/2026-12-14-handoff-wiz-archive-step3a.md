---
id: HANDOFF-WIZ-ARCHIVE-S3A-r1
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (3.1, 3.4, 3.5, 3.7, 3.10, 10, 11a), ADR-004, docs/01-business-analysis/spec/wiz-archive.md rev 3
links: docs/08-implementation/reports/engineer/2026-12-14-plan-wiz-archive-step3a.md
---
Role: engineer

# Handoff: WIZ-ARCHIVE step 3a r1 (safe, stoppable extraction and the staging core)
- Branch: `wiz-archive-step3a` (worktree `.claude/worktrees/eng-wizarchive-3a`, from main b8ba902). Commits: `69ad255` red tests and plan, `2a9c516` code, `7a78270` measurement test. Not pushed, not merged. macOS only (Darwin, rustc 1.100, case-insensitive temp volume).
- Design re-read at the start and before finishing (the main checkout's 11a with the handover list); no change to 3a between the two reads.

## 1. Done
- `extract_with(archive, dest, &Control) -> Result<Extracted, ExtractError>` for zip, 7z (`decompress_file_with_extract_fn`) and rar (between entries); `extract(archive, dest)` is now a wrapper (same text errors; library import tests green). One `copy_limited` (1 MiB, cancel per chunk, entry and total limits, `DiskFull`, read error = corrupt), `ReportPolicy` + pure `should_emit`, `Control`/`Progress`/`Extracted`.
- Write guard: `Guard` (folders one by one, refuses a link or a file where a folder is needed), `open_new` (`create_new`, collision = `NameCollision`), zip/7z/rar link entries skipped and counted, `sweep_links` after every unpack, names refused before anything is written (zip, 7z, rar pre-pass; rooted names `/x`, `\x`, `C:` refused, not made relative), protected (zip flag, 7z/rar error codes), split names (`is_split_name`, checked before anything is opened or made), cap of 500,000 entries (`check_entry_count`), `precheck`.
- rar: pure `rar_before` (cancel, unsafe, protected, split, link, byte limit before the entry), `rar` Cargo feature (default on; off gives `UnsupportedFormat("rar")`), `unpack::SUPPORTED`.
- `archive/staging.rs`: `Volumes` seam (`RealVolumes`, unix `st_dev`), `same_volume`, `staging_parent` (REQ-57 placement), `Staging::create` (`.arc-<16 hex>/{marker.json v1, content/}`), `remove_now`, `retire` (`.del-<job>`) + `delete_in_background`, `move_dir` (never copies), `run_unpack` (create, extract, failure removed at once, cancel retired).
- `ArchiveIssue` (20 kinds of 3.10, serde `kind` snake_case, `Display` with the screen-spec sentences) in `crates/core/src/pcprofile.rs`; `ExtractError::issue()`.
- Test helpers moved from `unpack.rs` to `archive/fixtures.rs`; new `lying_zip`, `seven_with` (attribute word), `many_zip`, `many_seven`, `raw_zip_flags`.

## 2. How to build, run and check
```
cd /Users/vunguyenvu/Projects/myapp/vuretro/.claude/worktrees/eng-wizarchive-3a
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check
cargo clippy -p vuretro-core -p vuretro-library -p vuretro-runner --all-targets --offline -- -D warnings
cargo test -p vuretro-core -p vuretro-library -p vuretro-runner --offline
cargo check -p vuretro-library --no-default-features --offline          # rar off
cargo clippy -p vuretro-library --no-default-features --all-targets --offline -- -D warnings
cargo check --manifest-path src-tauri/Cargo.toml --offline
cargo test -p vuretro-library --lib --offline --release measure_the -- --ignored --nocapture   # speed, not a check
```

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run, clean |
| clippy `-D warnings`, core + library + runner, all targets | run, clean (the minifb C warning is old) |
| tests core 63+4+92, library 283 (12 ignored), runner 72 | run, all pass; red commit had 58 library + 3 core tests failing before the code |
| `vuretro-library --no-default-features` check, clippy, `unpack` tests | run, pass |
| `cargo check` src-tauri | run, pass (re-run after the core type move) |
| UI, npm | skipped (no UI change) |
| Cargo.lock | unchanged (no new package; `unrar` only made optional) |
Measured on this Mac only: cancel after 100 of 2000 files returned in 27 ms (zip) and 64 ms (7z). 1 GiB stored zip in 171 ms (6.3 GB/s) is the page cache, not a disk figure, so the 150 MB/s budget is not measured. Memory not measured (one 1 MiB buffer by construction).
Case collision: this volume is case-insensitive, so only that branch ran; the case-sensitive branch is written, not run.

## 4. Spec gaps, deviations, decisions (expected values not changed)
1. **REQ-WIZA-24 vs the 4/s cap**: "once per 100 MB or 2 s" and "at most 4 per second" conflict above 400 MB/s. I let the 100 MB trigger win (design: "forced"), so the library can send more than 4/s on a very fast disk (11 reports for 1 GiB in 0.17 s). 4a's event emitter must throttle again to 4/s.
2. **REQ-WIZA-33 for zip** depends on a message of the zip crate ("larger than its declared"): the reader itself stops a lying entry and my loop maps that to `LargerThanDeclared`. If a crate upgrade changes the text the result degrades to `Corrupt`, not to a silent overwrite (a test pins it).
3. **Absolute names** (`/abs/x.exe`) are refused as `UnsafeName`; the zip crate would have made them relative. Stricter than REQ-54's "refused or skipped"; say if relative-isation is preferred.
4. **Same name twice**: the zip reader merges them before we see them (one file written); 7z gives `NameCollision`. Both never overwrite.
5. **Location**: `ArchiveIssue` is in `pcprofile.rs` as the TA's handover says. Extra files not in the handover list (all new, no conflicts): `archive/extract.rs`, `archive/fixtures.rs`; one test added to `adapters/storage.rs` (E0d, tests only). `archive/mod.rs` will conflict on one `pub mod` line with 1b (`decide`), as the TA predicted.
6. **REQ-57 placement**: when the destination is on another volume the staging goes beside the destination, outside `pc_dir`; the 3b sweep (direct children of `pc_dir` only) will not see it. TA to decide for 3b (sweep that volume too, or refuse).
7. Wrapper behaviour change for the library import: it no longer overwrites existing files, skips link entries and refuses rooted names. Its only callers extract into a freshly cleared folder, so nothing observable changes.
8. rar `EWrite` is mapped to `Io`, not `DiskFull` (cannot be told from other write errors).
9. Cancel budget: REQ-41 says 5 s (test asserts 5 s), the 11a text says 1 s; measured about 30-60 ms.

## 5. E0d: hidden folders (read and tested, storage screen not changed)
- Scanners: `found_native_games` reads the direct children of `native/` only (so `native/pc` and everything under it is not a candidate); `scan::scan` works on the roms folder; no other code lists `native/pc`. Ignored by reading, not by a test.
- **Storage report DOES list them**: `report()` lists every directory of `native/pc`; a name starting with `.` is not a game id, so `.arc-<job>`, `.del-<job>` and the existing `.iso-<id>` appear as rows in the group "games", labelled with the raw folder name (for example `.arc-0123456789abcdef`), with their size, and no `clean` action; `clean("leftover:.arc-...")` is refused. A 17 GB unpack in flight (or left behind before 3b) would show as one big unlabelled "games" row. Pinned by `the_report_lists_the_hidden_unpack_folders_as_game_rows_that_cannot_be_cleaned` (it documents today's behaviour; WIZ-ARCHIVE-STORAGE should change it with the TA/Designer decision).

## 6. Not done, not verified
- Real 17 GB archive, real cancel at half, memory and peak disk, a real full disk (only a failing-writer double), executable bit under Wine.
- rar: no fixture or writer. Only `rar_before` and the feature switch are tested; the real header loop (`rar_extract`), `file_attr` of a symlink, whether `unrar` creates links, and REQ-41 for rar are **not run**. 7z/rar protected and 7z encrypted: only the error mappers are tested (no `aes256` writer).
- Windows and Ubuntu: not run (symlink tests are `cfg(unix)`; `RealVolumes` is a stub on Windows; `Guard` untested there). `File::try_lock` and the sweep are 3b.
- Not touched (E0c leftovers): 7z dictionary size before decoding, `Disks` mount choice beyond step 1.
- `split_kind`/`is_nested_only` as plan-phase functions are 4a; here only `is_split_name`, the typed kinds `Split`/`Nested`, and a test that an inner archive stays a plain file.
- Nothing was run from an archive; no network; the user's Downloads archive was not touched.

## 7. Fix round
None yet.
