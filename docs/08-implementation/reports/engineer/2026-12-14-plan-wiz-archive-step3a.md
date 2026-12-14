---
id: SDP-WIZ-ARCHIVE-S3A
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (sections 3.1, 3.4, 3.5, 3.7, 3.10, 10, 11a step 3a); docs/02-architecture/adr/ADR-004-archive-job-and-staging.md; docs/01-business-analysis/spec/wiz-archive.md rev 3 (REQ-WIZA-24, 33, 34, 40, 41, 42, 45, 50, 51, 54, 56, 57, 59)
links: docs/08-implementation/reports/engineer/2026-12-14-handoff-wiz-archive-step3a.md
---
Role: engineer

# Implementation plan: WIZ-ARCHIVE step 3a (safe, stoppable extraction and the staging core)   Branch: wiz-archive-step3a
## 1. Scope
REQ-WIZA-24, 33, 34, 40, 41 (zip, 7z; rar between entries), 42 (the failures this step can raise), 45, 50 (zip, 7z), 51 (zip), 54, 56, 57, 59 (the cap inside the extractor). ADR-004 is Accepted. Not in scope (3b and later): the lock, the start-up sweep, the close guard, `pc_archive_status`, every Tauri command, the plan-phase checks, `decide`, UI.
## 2. Approach (no API, stored format, IPC or dependency change beyond ADR-004)
- `crates/core/src/archive_issue.rs` (new, plain data, no I/O): `ArchiveIssue` (serde `kind`, snake_case) with the English `Display` of the Designer's sentences. In its own file so that step 4a, which adds the other core types, does not collide with it.
- `crates/library/src/archive/extract.rs` (new): `Control`, `Progress`, `ReportPolicy` + pure `should_emit`, `ExtractError`, `copy_limited` (1 MiB, cancel per chunk, limits, `classify_io`), the write guard (`Guard`: no symlink component, directories one by one), `sweep_links`, `check_entry_count`, `is_split_name`, the pure rar gate (`rar_before`), the 7z and zip error mappers.
- `crates/library/src/unpack.rs`: `extract_with` (zip, 7z through `decompress_file_with_extract_fn`, rar between entries), `extract` stays as the wrapper with the same text errors; `SUPPORTED`; Cargo feature `rar` (default on, `unrar` optional).
- `crates/library/src/archive/staging.rs`: `Volumes` seam, `same_volume`, `Staging` (`.arc-<job>/{marker.json, content/}`), `remove_now`, `retire` (+ background delete), `staging_parent` (REQ-57 placement), `move_dir` (never copies), `run_unpack` (create, extract, failure cleanup, cancel retire).
- Test helpers move from `unpack.rs` tests to `archive/fixtures.rs` (`#[cfg(test)]`), as the design says; no expected value changes.
## 3. Order of work and estimate
Plan; stubs with `todo!()` so that tests compile; red tests commit; code commit; handoff. About one session.
## 4. Tests (first, red)
Pure: `should_emit` table with a fake clock, `copy_limited` (exact copy, cancel mid-stream, lying reader, total limit, failing writer StorageFull and OS error 28, read error to corrupt, progress monotone and last = total), `classify_io`, `check_entry_count` (499,999 / 500,000 / 500,001 / 18,773), `is_split_name`, rar gate (cancel between entries only, encrypted, split, link, limit before the entry, accounting), error mappers (7z `PasswordRequired`, zip password text). Fixtures: zip deflate/stored/zstd mix, 7z, equal trees; lying zip (patched sizes); encrypted zip (flag bit); `../`, absolute and backslash names; zip symlink entry; 7z link entry (attribute word); pre-made link directory; case collision (asserted both ways, depending on the volume); nested zip stays a file; 2000-entry zip and 7z cancelled after 100 files within 5 s then `retire` leaves no `.arc-*`; archive size and mtime unchanged after success, cancel and failures; listing of `<data>/native/` equal after every failure; staging layout, marker, job ids, same volume with real device ids and with a fake `Volumes`, `move_dir` with different devices (no copy), `remove_now` does not follow a link; E0d: what the storage report shows for `.arc-*` and `.del-*`.
## 5. Risks, points needing a spike
rar: no fixture and no rar writer, so only the pure gate is tested; the real header loop compiles but does not run. 7z encrypted: the `aes256` feature is not built, so only the error mapper is tested. Whether the zip reader honours a patched declared size (checked by the lying fixture). `File::try_lock`, the sweep and the sysinfo mount choice are 3b/E0c.
## 6. Handoff conditions
`cargo fmt --all --check`, clippy `-D warnings` and tests of vuretro-core, vuretro-library, vuretro-runner, `cargo check` of src-tauri (with CXXFLAGS), `cargo check -p vuretro-library --no-default-features`; every check named as run or skipped; deviations and what was not verified.
