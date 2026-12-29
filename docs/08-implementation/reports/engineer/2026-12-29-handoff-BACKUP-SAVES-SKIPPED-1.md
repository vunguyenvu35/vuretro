---
id: HANDOFF-BACKUP-SAVES-SKIPPED-1-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/01-business-analysis/spec/backup.md (REQ-BACKUP-09, -10); docs/03-design/BACKUP-SYSTEM-1/tech-design.md (2a, 6, 7); docs/03-design/BACKUP-SYSTEM-1/screen-spec.md (3b, 3c, VBK-17 to VBK-22)
links: docs/04-wbs/context/BACKUP-SYSTEM-1.md
---
Role: engineer

# Handoff: BACKUP-SAVES-SKIPPED-1 r1 (runs B1b-1 and B1b-2 together)
- Branch `design/BACKUP-SAVES-SKIPPED-1`. Tested head `02c51668`, tree `415ade7e`, `main` c8c058c1 merged in; after it only this report and the context note. One Mac, macOS.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes; cargo checks ran on a clean `git archive` extract of `02c51668`.
- Page build (PRO-41): key `fe6e343a2aa73e72`. Take the page (`get`) before the page tests: those that start Vite make a `node_modules/.vite` in the worktree, which changes the key; remove it then.
- Time (PRO-37): B1b-1 22 min, B1b-2 about 15 min. No child agents. Context note updated: yes.
- **One criterion is not met: VBK-21 for the restore question (section 4, point 1).**

## 1. Where it is
| Rule | Code | Tests |
|---|---|---|
| 10a, 10b: what a backup leaves out | `library/src/adapters/archive.rs` `write_zip`, `files_of`, `add_file` | `archive/incomplete.rs` S1 to S7 |
| 09g, VBK-17b: a free name beside | `safe_file.rs` `replace_or_beside`; `archive.rs` `not_complete` | S12, O9 |
| 10c: the list in the backup | `core/src/backup.rs` `missing_list`, `read_missing_list` | S8, S14 |
| 10d: the restore is refused, or logs what it does not touch | `archive.rs` `check_copied`, `in_the_way`; `core/src/backup.rs` `not_copied` | `library/tests/backup_safety.rs` S9, S10 |
| 10e, S13: covers and real path of the safety copy | `core/src/service.rs` `restore_backup` | S11, S13 in `core/tests/service.rs`; `backup_safety.rs` |
| The words on the page | `ui/src/lib/backupText.js`, `Backup.svelte` | `backupText.test.js` |
| Page checks | `scripts/ui-shots.backup.mjs`, mock `#backupmock` | `ui-shots.backup.test.mjs` |

Also: CHANGELOG, USAGE.md (Back up, Restore), `overflow-wrap` in `ConfirmDialog.svelte`.

## 2. How to check
Cargo behind the command of process.md, "Light builds", sources touched first inside the lock, and with a temporary `HOME` (keep `CARGO_HOME` and `RUSTUP_HOME`):
```sh
P="-p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner"   # bash
cargo fmt --all --check; cargo clippy --locked --all-targets $P -- -D warnings; cargo test --locked --no-fail-fast $P
cargo test --locked -p vuretro-library --lib archive::incomplete; cargo test --locked -p vuretro-library --test backup_safety
(cd src-tauri && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked)   # target folder tauri
tools/build-once.sh get
node scripts/ui-shots.mjs --out <folder> --size 1000x640 settings:data:backup-made settings:data:backup-question settings:data:backup-refused settings:data:backup-times home:backup-line
node --test ui/src/lib/backupText.test.js scripts/ui-shots.backup.test.mjs
```

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| fmt; clippy of the four crates and of `src-tauri` | clean |
| Tests of the four crates | exit 0, none failed (library lib 1013, service 254, core lib 132) |
| `src-tauri` tests (an empty page instead of `ui/dist`) | 98 passed |
| Page: 210 tests of the touched and neighbouring files | passed; the whole `npm test` was skipped |
| `backup-made` (VBK-17, 21), `backup-refused` (20, 21), `backup-times` (17c), `home:backup-line` (22) | ok at 1000 x 640 |
| `backup-question` (VBK-19, 21) | **FAIL**: VBK-19 holds, VBK-21 does not |

- Seen failing first: `7c75c290` (17 tests) and the commit "Failing tests: a restore is refused …" (6 Rust tests; the page test had no module yet).
- Broken on purpose, ten in all: each was caught.
- 500 MB of saves: about 7.6 s, measured in B1b-1 (B1: 8.2 to 8.4 s).
- Expected values changed because the rule changed: O1 and O9 of B1; the first part of the old `backup_safety` test (a save that cannot be read and is not in the backup no longer stops a restore, 10d).

## 4. Points for others
1. **Designer, VBK-21:** at 1000 x 640 the question is taller than the window with two or more paths of 60 characters: its bottom is 64 px (two, or four and more) or 148 px (three) below the window, so the buttons are partly or wholly out of sight, and the dialog does not scroll. One such path fits. Ordinary names (about 40 characters) fit with any number. At 1280 x 800, the usual size, only three of the longest miss, by 8 px. The spec allows no other style change, so nothing was done; Esc and the keys still work.
2. **Designer:** `settings.json` or `library.json` as a link to a missing drive is named plainly "Settings" or "Library", not "…, all or in part" as 3c says (told by the coordinator).
3. **TA:** a refused restore leaves its safety copy in `backups/`; the design does not say. Each new try adds one.
4. **TA, older than this item:** the name of a safety copy has only seconds. Restoring a safety copy in the same second in which it was made would write the new copy over it. Only a test is that fast.
5. **TA:** whether the safety copy takes the covers follows `includes` in the backup's manifest. A backup made elsewhere with covers and without that word is refused by 10d, not restored blindly.

## 5. Not verified
- The real app; a real drive taken out; exFAT and network drives. Errors while reading and writing were simulated.
- Windows and Linux were not compiled; most new tests run only on Unix. On Windows "the same file" is told by its full path.
- Until B5 the message goes after 20 s and names up to three places (known limit of 10a).
- Memory cards are still not in a backup (B2 to B6).
