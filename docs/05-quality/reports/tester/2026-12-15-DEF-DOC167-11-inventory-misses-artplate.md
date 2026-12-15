---
id: DEF-DOC167-11
status: draft
date: 2026-12-15
author-role: tester
sources: docs/03-design/SCREEN-INVENTORY.md
links: docs/05-quality/reports/tester/2026-12-15-test-doc-16-7-8-12-r2.md
---
Role: tester

# DEF-DOC167-11 — SCREEN-INVENTORY does not name ArtPlate.svelte and shows tiles without the UI-PCART icon or generated tile
- Severity: minor   Priority (PM): to set
- Commit: main 61526d7 plus the uncommitted document (PRO-34 clean extract cannot apply to an uncommitted file)   Environment: macOS, read and grep   Frequency: always
- Found in: r2 (main moved from 983efb8, the head of r1, to 61526d7 when UI-PCART step 6 was merged at 08:50; the documents were written against 983efb8)
- Owner: the author role of the document   Status: new
## 1. Steps to reproduce
1. `git diff --diff-filter=A --name-only 983efb8 HEAD -- ui` adds `ui/src/components/ArtPlate.svelte`; `grep ArtPlate docs/03-design/SCREEN-INVENTORY.md` finds nothing (every other of the 44 .svelte files is named). `Tile.svelte`, `Library.svelte`, `Home.svelte` changed in the same merge.
## 2. Expected result
The component that draws a game's picture (icon or generated tile) is named in the rows that use it (SC-01 Home tile, SC-03 Library tile / PN-02) and the file count in the document is current.
## 3. Actual result
Missing. The screen pictures are of the mock backend and are not affected. Counts of screens (37) are unchanged: no screen was added.
## 4. Failing test / test to add
Re-run the script check (every .svelte file named in the inventory); no code test.
