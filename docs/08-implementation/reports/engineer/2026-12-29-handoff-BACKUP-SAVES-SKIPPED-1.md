---
id: HANDOFF-BACKUP-SAVES-SKIPPED-1-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/01-business-analysis/spec/backup.md (REQ-BACKUP-09, -10); docs/03-design/BACKUP-SYSTEM-1/tech-design.md (2a, 6, 7); docs/03-design/BACKUP-SYSTEM-1/screen-spec.md (3b, 3c, VBK-17 to VBK-22, with 21b and 21c)
links: docs/04-wbs/context/BACKUP-SYSTEM-1.md
---
Role: engineer

# Handoff: BACKUP-SAVES-SKIPPED-1 r1 (runs B1b-1 and B1b-2 together, with the corrections before the first test)
- Branch `design/BACKUP-SAVES-SKIPPED-1`. Tested head `4364340e`, tree `097e7118`, `main` c8c058c1 merged in; after it only this report and the context note. One Mac, macOS.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes; cargo checks ran on a clean `git archive` extract of `4364340e`.
- Page build (PRO-41): key `2211ba665fc12df3`. Take the page (`get`) before the page tests: those that start Vite make a `node_modules/.vite` in the worktree, which changes the key; remove it then.
- Time (PRO-37): B1b-1 22 min, B1b-2 about 15 min, corrections about 20 min. No child agents. Context note updated: yes.
- Corrections after 2d41a503 (TA) and 7e2fae5e, 815a1c8f (Designer): S15 to S17, VBK-21, 21b, 21c.

## 1. Where it is
| Rule | Code | Tests |
|---|---|---|
| 10a, 10b: what a backup leaves out | `library/src/adapters/archive.rs` `write_zip`, `files_of`, `add_file` | `archive/incomplete.rs` S1 to S7 |
| 09g, VBK-17b: a free name beside | `safe_file.rs` `replace_or_beside`; `archive.rs` `not_complete` | S12, O9 |
| 10c: the list in the backup | `core/src/backup.rs` `missing_list`, `read_missing_list` | S8, S14 |
| 10d: the restore is refused, or logs what it does not touch | `archive.rs` `check_copied`, `in_the_way`; `core/src/backup.rs` `not_copied` | `library/tests/backup_safety.rs` S9, S10 |
| 10e, S13: covers and real path of the safety copy | `core/src/service.rs` `restore_backup` | S11, S13 in `core/tests/service.rs`; `backup_safety.rs` |
| 10d: a refused restore removes the copy of this try | `archive.rs` `restore_backup`, at `check_copied` only | S15 in `backup_safety.rs` |
| 09e: a safety copy takes a free name | `service.rs` `restore_backup` | S16; S17 is a guard |
| VBK-21, 21b, 21c: only the message scrolls | `ConfirmDialog.svelte`; `gamepadNav.js` `scrollMessage`, `holdMessage` | `gamepadNav.hooks.test.js`, `uiDefects.style.test.js`; ui-shots `backup-question`, `-long`, `-fits` |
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
node scripts/ui-shots.mjs --out <folder> --size 1000x640 settings:data:backup-made settings:data:backup-question settings:data:backup-long settings:data:backup-fits settings:data:backup-refused settings:data:backup-times home:backup-line
node --test ui/src/lib/backupText.test.js ui/src/lib/gamepadNav.hooks.test.js ui/src/components/uiDefects.style.test.js scripts/ui-shots.backup.test.mjs
```
VBK-21c, before and after: `backup-fits` prints the places. Run it on the old page (stored key `fe6e343a2aa73e72`) and on the new one, at both sizes, and compare the notes.

## 3. Self-check results (not a PASS confirmation)
| Check | Result |
|---|---|
| fmt; clippy of the four crates and of `src-tauri` | clean |
| Tests of the four crates | 1752 passed, none failed, 37 ignored (library lib 1013, service 254, core lib 132, `backup_safety` 7) |
| `src-tauri` tests (an empty page instead of `ui/dist`) | 98 passed |
| Page: 245 tests of the touched and neighbouring files | passed; the whole `npm test` was skipped |
| `backup-question` (VBK-19, 21), at 1000 x 640 and 1280 x 800 | ok |
| `backup-long` (VBK-21b), 1000 x 640, by key and by D-pad | ok |
| `backup-fits` (VBK-21c), both sizes: a short question, one with a warning and a note, a restore with nothing missing | ok; every place the same as on the old page |
| `backup-made` (17, 21), `backup-refused` (20, 21), `steam-confirm`, 1000 x 640 | ok, on key `ce88aec0519a4654`: the same page sources |
| `backup-times` (17c), `home:backup-line` (22) | ok before the corrections, not repeated: no toast was changed |

- Seen failing first: `7c75c290` (17 tests) and the commit "Failing tests: a restore is refused …" (6 Rust tests; the page test had no module yet); for the corrections `c32fcfde` (S15, S16; S17 green) and `bc755aa6` (style and pad tests; `backup-question` and `backup-long` failed on the old page).
- Broken on purpose, twelve in all: each was caught. New: the copy removed also after a failed write (S15); a link that leads nowhere taken for a free name (S16).
- 500 MB of saves: about 7.6 s, measured in B1b-1 (B1: 8.2 to 8.4 s).
- Expected values changed because the rule changed: O1 and O9 of B1; the first part of the old `backup_safety` test (a save that cannot be read and is not in the backup no longer stops a restore, 10d).

## 4. Points for others
1. **Designer:** `.msg` also has `width: 100%`, which the spec does not name. Without it a short message would be narrower than before in the new layout (VBK-21c). While it scrolls it has `tabindex="-1"`, or Chrome would make it a stop of Tab.
2. **Backlog row, older than this item:** with a question open that fits, pad Up and Down move the focus to a control behind it (seen on the old page: "Clean", "Measure again"). `gamepadNav.js` now knows the open message, so one line in `move` could keep the focus inside. Not done.
3. **TA:** the free name of a safety copy is looked up, then used. Two restores at the same moment could still choose the same name; the page asks one question at a time.
4. **TA:** the copy is removed at every refusal of `check_copied`, also when the copy itself cannot be read back. If it cannot be removed it stays, with a line in the app's log; no test does that.

## 5. Not verified
- The real app; a real drive taken out; exFAT and network drives. Errors while reading and writing were simulated.
- A real pad and the stick (a made-up D-pad in the page only); WebKit, which the Mac app uses (the pictures are Chrome); Tab in a long question; the wheel.
- Windows and Linux were not compiled; most new tests run only on Unix. On Windows "the same file" is told by its full path.
- Until B5 the message goes after 20 s and names up to three places (known limit of 10a).
- Memory cards are still not in a backup (B2 to B6).
