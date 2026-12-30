---
id: CONTEXT-BACKUP-SYSTEM-1
status: draft
date: 2026-12-29
author-role: ba
sources: docs/01-business-analysis/spec/backup.md
links: docs/04-wbs/backlog.md (BACKUP-SYSTEM-1, BACKUP-WORDS-1)
---
Context note of BACKUP-SYSTEM-1 with BACKUP-WORDS-1 (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## Read, and what it says
- `docs/01-business-analysis/reports/domain-expert/2026-12-29-research-memory-cards-in-backup.md`: names, sizes, when the cores write; read in source, not run (domain expert)
- `crates/core/src/backup.rs`: `FORMAT` 1, `ALLOWED`, `includes()`, `restore_target()` looks at the first folder only (ba, read)
- `crates/library/src/adapters/archive.rs`: backup walks each include with links not followed and drops folders it cannot open without a word; restore writes settings and library in one step, all others in place (ba, read)
- `crates/core/src/service.rs`: `create_backup` and `restore_backup` do not look at `playing`; `begin` takes the one place; `set_up_for_play` covers a Windows game in set-up (ba, read)
- `ui/src/components/Backup.svelte`: all texts of the box; the page reloads 0.9 s after a restore; `includes` decides the word "saves" in the question (ba, read)
## Findings and decisions
- P-34 = B (user, CD-046 section 12): cards in, words clear, Windows and Steam saves not added
- Dreamcast and PS2 games are locked today: `HARDWARE_RENDERER = false` (`service.rs`), `blocked_reason` (`model.rs`). `launch_game` itself does not check it; the page does (ba, read; spec Q-01, Q-07)
- Out of scope, seen on the way: `create_backup` empties an existing file of the chosen name before the new backup is whole, and deletes it on failure. The offered name changes only once a day, so a failed second backup of a day can destroy the first. For the backlog
- Scope decided by the user, 2026-12-29: "Làm cả thẻ nhớ": cards, words, and BACKUP-OVERWRITE-1
- `App::core_options` also starts a core with a game, with the real `system` and `saves` (`service.rs`; ta, read)
- On a Mac a path answers to other upper and lower case: list the folder and compare names (ta)
- A backup holds no saves of native games, only the list of added programs in `settings.json` (`service.rs` `launch_native`, `launcher.rs` `spawn_native`; ta, read). Rulings on the screen spec: tech-design 4 and 9
- BACKUP-SAVES-SKIPPED-1 (user, 2026-12-29, "Sửa luôn"): tech-design 2a, run B1b after B1. `cards_left_out` is now `left_out`, for all places; `restore_backup` gets the path of the safety copy. `native/pc` is not in a backup (ta)
- B1b, rulings (ta, 2026-12-29, tech-design 2a): an incomplete backup goes beside the older file (09g); `missing` empty with `missing_more` 1 = the list cannot be read; refusals are whole texts until B4; two runs, B1b-1 and B1b-2, merged only together
## Commands and results
- none (no shell)
- B1 (engineer, 2026-12-29): O1 to O10 done, tested head be2c2cdc; results in the handoff `2026-12-29-handoff-BACKUP-OVERWRITE-1.md`. B2 to B6 not begun, deferred at the user's word
- A test can step into `ZipBackup::create` through `Step` (after each file, and with the finished zip)
- `safe_file::replace` gives a file that can be read back; SEC-AUDIT-1.1 (P8) needs the same
- B1b-1 (engineer, 2026-12-29), branch `design/BACKUP-SAVES-SKIPPED-1`: S1 to S8, S12 to S14; tests in `crates/library/src/adapters/archive/incomplete.rs`, `crates/core/tests/service.rs`, `core/src/backup.rs`. **Not into main without B1b-2**
- B1b-2 (engineer, 2026-12-29): S9 to S11, the page, guide and CHANGELOG; handoff `2026-12-29-handoff-BACKUP-SAVES-SKIPPED-1.md`, first head 02c51668
- B1b, corrections (engineer, 2026-12-29): S15 to S17, VBK-21, 21b, 21c; tested head 4364340e, page key 2211ba665fc12df3; same handoff
- `ConfirmDialog` gives its message to `gamepadNav.js` (`holdMessage`); keyboard and pad scroll it through `scrollMessage`. ui-shots `backup-fits` prints the places of three ordinary questions, to compare two builds
- A test that starts Vite leaves `node_modules/.vite` in the worktree and changes the page key: remove it before `build` or `get`
- A test of the adapter alone restores with `restore_after_copy`; the page is fed by the mock's `#backupmock`
- `LeftOut::new` makes `place`; words are never read from a backup file. `safe_file::replace_or_beside` takes a free name; `Step` in `archive.rs` lets a test step in before a file is opened, and before each part is read or written
- B2 (engineer, 2026-12-29), branch `design/BACKUP-SYSTEM-1-B2`: C1 to C7, C16; tests in `crates/library/src/adapters/archive/cards.rs`, `core/src/backup.rs`, `core/tests/service.rs`. **Merged only with B3 to B6.**
  - rule: `CARDS`, `card(rel)`, `Card::good_size`, `file()`, `CARD_FOLDERS`, `LARGEST_CARD`, `Console`; `restore_target` knows the 16 names now
  - `LeftOut.path` is the path in the data folder, not sent to the page; `file` is what the page gets (of a card the name, null for its folder)
  - the safety copy always asks for the cards (`service.rs`); the tick does it for the person's backup
  - the first good card is read before the manifest is written, so format 2 is never said of a file without a card; one card at a time is in memory (`Cards`, `next_card`)
  - a test can put cards in with `Bed::put` and `card_of` of `cards.rs`; `restore_after_copy` takes the cards too
  - gap for TA and Designer: `place` "not for cards", but line (b) of the question is made from `place` of `missing`, which has cards too. Until ruled, `place` of a card is its plain path. Also: a linked card folder that leads nowhere is told as `away`, without a file name; T5 has no words for it
- B3 (engineer, 2026-12-30), same branch: C8 to C15, C17; tests in `archive/restore_cards.rs`, one through the app in `library/tests/backup_safety.rs`. `library/tests/data/backup-format-1.zip` was made by the code of 942239f7 (2026-11-20) from made-up files. For B4:
  - `Archive::restore_backup` gives `RestoreFailed { text, cards_kept }`; **`App::restore_backup` still returns only the text** (`map_err(|e| e.text)` in `service.rs`), so B4 must carry `cards_kept` into `BackupError`. Until then only `logs/data.log` names a card that was put aside before a restore stopped
  - `BackupSummary.cards_kept` is filled; `CardKept` has the contract's fields. `RestoreFailed` holds no `left_out`
  - `Why` is complete: `damaged` (`show` null) is every fault of the entry in the zip, also its size
  - where the design is silent (for the TA): the second name is `before-restore-<time>-2-<file name>`, with the name as it was on the disk; an unreadable card on the disk is `notKept`; when the wrong upper and lower case cannot be put right, our copy in `backups` is removed again, as the old card stays in its place; a folder on the way that cannot be looked into is `unreadable`, and a file in its place `notFile`
  - whether an old card is safe is asked of the safety copy itself (what is in the zip), not judged again on the disk
- B4 (engineer, 2026-12-30), same branch: G1 to G7, tests in `crates/core/tests/data_work/service.rs`, tested head e89ce54b. For B5:
  - `create_backup` and `restore_backup` reject with `{ code, game, text, cards_kept, left_out }`, codes `gameOpen`, `working`, `failed`. An error of the shell or the file window is still a plain text: `e?.text ?? String(e)`. `inspect_backup` rejects with a text. `text` of `gameOpen` is T7 and of `working` T14 already; T15 is the page's
  - `game` is null only for a set-up whose file has no name; `cards_kept` can be filled only with `failed`. `left_out` is filled only when a restore was refused before it wrote, each with `show`
  - Play rejects with T8 as a text, `prepare_pc` too. **A Steam game rejects with the kind `busy`, without words:** without `app.dataWork`, `busyToast` would say that Steam is updating the game, which is untrue
  - `core_options` rejects with the two sentences of the screen spec, section 5; `CoreOptions.svelte` shows them as they are
  - the mock still throws plain texts for both; B5 gives it the object
  - `finish` gives the place back only after the play time is saved (a restore in between would lose its library)
- S14, C5 (engineer, 2026-12-30): `place` of a card in words; a linked card folder that leads nowhere or cannot be listed is `link`. Behind a link that works, a console without cards is not told (it was told as `away` before)
- B5 (engineer, 2026-12-30), same branch, tested head 66d23777: P1 to P7. Not measured in the page: pad B on the card, the order with F and a quick exit (unit test only), the password line. Words of the cards and their rules `ui/src/lib/backupNotices.js`, the storage `afterReload.js`, of the row and the question `backupText.js`; tests beside them
  - codes in the storage: `notRestored`, `kept`, `backup`, two in place of the design's `cards`, because T6 and T9 are closed one by one. SEC-AUDIT-1.1 adds `password` to `CODES` between `kept` and `backup`, and its words to `WORDS`
  - points for conformance (coordinator): the open card about a backup stays over a restore; Play of a Steam game is answered by `app.dataWork`; the names keep their line breaks. Also: a restore that stopped adds its kept cards to a T9 that is still open; `dataWork` stays after a restore until the reload
  - after a reload of the page during a backup `dataWork` is lost: a Steam game is then refused as `busy` with the words for an update, until the interface carries more
  - pictures: `settings:data:backup-made`, `-cards`, `-reload` (over 60 s), `-unkept`, `-busy`, `-question`, `home:backup-card`, `home:backup-line`. All scenarios share one tab, so `runBackup` clears the page's storage at its end
- B6 (engineer, 2026-12-30): guide and CHANGELOG; page key 0f973fa05e69100a; handoff `2026-12-30-handoff-BACKUP-SYSTEM-1.md`
- C (ta, 2026-12-30), branch `design/BACKUP-SYSTEM-1-C`: tech-design 12 has the rulings; one change to make (12a: an open T9 outlives the next restore, `restored()` in `backupNotices.js`), one backlog row (12b: the page is reloaded during the work), and what SEC-AUDIT-1.1 must keep
- 12a (engineer, 2026-12-30), branch `design/BACKUP-SYSTEM-1-C`, code head bf8c9ff8: `restored()` joins an open `kept` with the new one; page key 62395f220d74585e; handoff section 6
## Do not read again
- CD-046 other sections: only section 12 concerns this item
## Left to do
- technical design: done (ta, 2026-12-29), `docs/03-design/BACKUP-SYSTEM-1/tech-design.md`, ADR-018 Proposed. Runs B1 to B6; B1 can start now, B4 waits for WIZ-ARCHIVE 3b, B5 for step 2 of SEC-AUDIT-1.3 and the Designer; SEC-AUDIT-1.1 after all
- REQ-BACKUP-09 (tech-design 8) into the spec: ba
- texts T1 to T9: designer
- tests, code, guide lines listed in the spec: engineer; then tester
