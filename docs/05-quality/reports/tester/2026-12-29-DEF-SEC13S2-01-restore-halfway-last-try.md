---
id: DEF-SEC13S2-01
status: final
date: 2026-12-29
author-role: tester
sources: the Tester's hand-back of 2026-12-29, filed word for word by the PM
links: docs/04-wbs/backlog.md (DEF-SEC13S2-01); docs/05-quality/reports/tester/2026-12-29-test-SEC-AUDIT-1.3-step2-r1.md
---
Role: tester

# DEF-SEC13S2-01
The text is that of the [test report](2026-12-29-test-SEC-AUDIT-1.3-step2-r1.md).

**A restore that stops halfway, then the try at closing, writes the old waiting values over the library that was already restored.**

Steps (reproduced with the real `App`, `JsonStore` and `ZipBackup` on made-up files):
1. Make a backup.
2. Lock `library.json` (`chflags uchg`) and change a favorite. The save fails and waits.
3. Unlock it, lock `settings.json`, and restore the backup.
4. The restore returns "cannot write .../settings.json". The library on disk is already the restored one.
5. Unlock it and run the last try, as at closing.

Actual: `library.json` holds the waiting value from before the restore. Expected (design 14.3): an old value is never written over a restored file.

Why minor: the person is told that the restore failed; memory and the page still show that value; the backup can be restored again. By reading, main already writes memory over that file at the next library change; step 2 adds the try at closing and the try after the other file saves. REQ-DATA-20e covers only a restore whose files were loaded. Suggested for the backlog: reload, or drop what waits, also when a restore fails after writing.
