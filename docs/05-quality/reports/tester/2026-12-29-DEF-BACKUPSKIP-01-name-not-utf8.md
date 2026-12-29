---
id: DEF-BACKUPSKIP-01
status: final
date: 2026-12-29
author-role: tester
sources: the Tester's hand-back of 2026-12-29, filed word for word by the PM
links: docs/04-wbs/backlog.md (DEF-BACKUPSKIP-01); docs/05-quality/reports/tester/2026-12-29-test-BACKUP-SAVES-SKIPPED-1-r1.md
---
Role: tester

# DEF-BACKUPSKIP-01
The text is that of the [test report](2026-12-29-test-BACKUP-SAVES-SKIPPED-1-r1.md).

**D-1, minor: a save whose name is not valid UTF-8 is left out without a word (Linux; by reading, not run).**
- Where: `crates/library/src/adapters/archive.rs`, `files_of` builds `rel` with `to_string_lossy()`, and `write_zip` opens `data_dir().join(rel)`.
- Steps: on Linux, put `saves/snes/` + a Latin-1 byte name (for example `Pok\xE9mon.srm`) in the data folder, then back up.
- Expected (10a): the file is in the backup, or it is named as left out.
- Actual by reading: opening the altered path gives NotFound, which returns `Added::Gone`, so nothing is said. A folder with such a name hits `continue` ("removed meanwhile") and is skipped with everything in it. The backup counts as complete and can replace an older one.
- This is a regression from `main` by reading: the old code opened the real path (`entry.path()`), so the content went into the zip under an altered name.
- Why minor: macOS (APFS) does not allow such names, so the primary platform is not affected, and I could not create one here. No restore overwrites the original file through this.
