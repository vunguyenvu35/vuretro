---
id: DEF-BACKUPSKIP-02
status: final
date: 2026-12-29
author-role: tester
sources: the Tester's hand-back of 2026-12-29, filed word for word by the PM
links: docs/04-wbs/backlog.md (DEF-BACKUPSKIP-02); docs/05-quality/reports/tester/2026-12-29-test-BACKUP-SAVES-SKIPPED-1-r1.md
---
Role: tester

# DEF-BACKUPSKIP-02
The text is that of the [test report](2026-12-29-test-BACKUP-SAVES-SKIPPED-1-r1.md).

**D-2, trivial: the refusal can name a file that does not exist.**
- Steps: back up with `saves/s/n/e/deep.srm`; replace the folder `saves/s` with a file; restore.
- Result: refused, nothing changed (correct), but the message names `Game saves (saves/s/n/e/deep.srm)` and says to check that it can be opened or move it. The obstacle is the file `saves/s`.
