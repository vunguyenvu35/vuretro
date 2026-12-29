---
id: ADR-018
status: proposed
date: 2026-12-29
author-role: ta
sources: docs/01-business-analysis/spec/backup.md (REQ-BACKUP-01, 05, 06, C-3, Q-06); docs/03-design/BACKUP-SYSTEM-1/tech-design.md; code of main at 0ed8edfa, read only (backup.rs, archive.rs)
links: BACKUP-SYSTEM-1; docs/03-design/BACKUP-SYSTEM-1/tech-design.md
---
Role: ta

# ADR-018: A backup with a memory card has format 2; one without a card stays format 1
- Status: Proposed
- Date: 2026-12-29   Proposed by (role): ta   Decided by: open; the user, in the final review. That the cards go in is decided ("Làm cả thẻ nhớ", 2026-12-29); how the file says so is not   Links: [design](../../03-design/BACKUP-SYSTEM-1/tech-design.md)

## Context (problem, forces, constraints)
A vuretro from before this item skips every `system/` entry of a backup without a word. It refuses a backup with a higher format before it touches anything. Old apps cannot be changed. The question before a restore must name the consoles whose cards are in the file.

## Options (each: pros, cons, cost)

| Option | Pros | Cons | Cost |
|---|---|---|---|
| **A. Format 2 only when a good card is in the file** (recommended) | nobody loses cards in silence; backups without a card still open in an older app | an older app refuses the whole file of a person with cards, and says to update | small |
| B. Always format 2 | one format | older apps refuse every new backup, for nothing | small |
| C. Stay at 1 and name the cards in the manifest | opens everywhere | an older app says "restored" and leaves the cards out | small, but fails REQ-BACKUP-06b |

## Decision (one sentence)
Proposed: option A; the consoles of the question are read from the names and sizes inside the zip, never from the manifest, so there is no new manifest field.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: no migration. This version reads formats 1 and 2 with the same rules.
- Bad: a safety copy that holds cards cannot be opened by an older app either.
- Contract: `inspect_backup` also returns `cards` and `missing`; `BackupSummary` also returns `left_out` and `cards_kept`. Additive for the page.
- **What a backup lacks** (BACKUP-SAVES-SKIPPED-1) is in one more entry, `missing.json`, only when something is missing. Older apps ignore it, so it does not raise the format; the files that are there are sound.
- Follow-up with the merge: DATA-DICTIONARY 14, INTERFACE-SPEC (Backup).

## Validation (spike, test, measurement) and results if run
Tests C6, C7 and C10 of the design. Nothing was run.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
Read in the code only. The refusal by an older app follows from its rule `format > 1`; no older app was started.

## Conditions for revisiting
Another part of `system/` shall go into a backup; the layout of the zip changes.
