---
id: TD-BACKUP-SYSTEM-1
status: review
date: 2026-12-29
author-role: ta
sources: docs/01-business-analysis/spec/backup.md; docs/01-business-analysis/reports/domain-expert/2026-12-29-research-memory-cards-in-backup.md; docs/04-wbs/backlog.md (BACKUP-SYSTEM-1, BACKUP-WORDS-1, BACKUP-OVERWRITE-1); code of main at 0ed8edfa, read only (backup.rs, archive.rs, safe_file.rs, service.rs, launcher.rs, runner/src/main.rs, frontend.rs, Backup.svelte, ui.svelte.js); design/SEC-AUDIT-1.1 (tech-design, P7, P8, section 13); design/SEC-AUDIT-1.3-S2; design/WIZ-ARCHIVE-3B
links: docs/02-architecture/adr/ADR-018-backup-format-2-for-memory-cards.md; docs/04-wbs/context/BACKUP-SYSTEM-1.md
---
Role: ta

# Tech design: a backup with the memory cards, honest words, and no older backup lost

BACKUP-SYSTEM-1, BACKUP-WORDS-1, BACKUP-OVERWRITE-1 and BACKUP-SAVES-SKIPPED-1 (section 2a; the user, 2026-12-29, "Sửa luôn"), one piece of work, level 2. The user chose the scope on 2026-12-29 ("Làm cả thẻ nhớ"). The choices below are on recommendation, for the final review. Read from the code; nothing was built or run.

## 1. Answers to the spec's questions

| Q | Answer |
|---|---|
| Q-03 | **69,206,016 bytes** (64 x 1,081,344), as the BA proposes. A card is held in memory while it is copied, so there must be a limit |
| Q-04 | **Yes**: `safe_file::replace`, as for settings and library. It follows a link, so links are refused before it (section 3) |
| Q-05 | **In `backups/`**: `before-restore-<time>-<file name>`, with the time of the safety copy, `-2`, `-3` when taken. It does not end in `.zip`, so SEC-AUDIT-1.1 (P8) never opens it |
| Q-06 | **Format 2 when a good card is in the file, else 1** (ADR-018, Proposed). The question gets its consoles from the names and sizes in the zip |
| Q-07 | **It cannot be ruled out, so it is prevented** (section 5). A preview gives the core the real `system` folder, and only `saves` is a scratch folder. It has no window, so a core that asks for the graphics card is told no; whether Flycast or pcsx2 has made or opened a card before that was not read. The page asks for no preview of a locked game; the backend does not check. **Found beside it:** the page of core options also starts the core with a game of the library, with the real `system` and `saves` |
| Q-08 | **No.** After vuretro quits, nothing tells the next start which game window is still open. It stays a limit. A restore then leaves the card whole, but what that game saves later is lost |

## 2. A new backup never harms the older one (BACKUP-OVERWRITE-1)

`create_backup` goes through `safe_file::replace(dest, ..)`:

1. A temporary file `.<name>.<pid>-<n>.tmp` beside the chosen place. The zip is written into it.
2. **Check:** the same open file is read back as a zip. The manifest parses; the number of entries, each name and each size are those written; every entry is read to its end, which checks its CRC.
3. Force to the disk, then rename onto the chosen name. Any error before that: the temporary file is removed, and the older backup is byte for byte the same.

| Case | What happens |
|---|---|
| Full disk | Fails, old one whole. It needs room for both at once: the message says that there is not enough room and that the older backup is unchanged |
| No second file can be made in that folder | Fails, old one whole; the message asks for another folder. **It never writes in place instead** |
| The chosen file is read-only, or a folder | Fails, nothing changed |
| **Something is missing from the new backup (2a), and a file has the chosen name** | The older file stays. The new one gets a free name beside it (2a) |
| The chosen name is a link | The file it leads to is replaced, the link stays |
| External drive (exFAT, FAT) | Rename replaces. Taken out during the work: the old one is whole; a hidden `.tmp` can stay, and goes at the next backup of the same name a day later (`sweep_tmp`) |
| Network drive | The same. Some do not support the full sync: see below |
| Quit or crash | The old one is whole; a hidden `.tmp` can stay |
| Safety copy before a restore | The same code. If it is not whole and checked, nothing is restored |
| The backup is saved inside a folder that is backed up | The temporary file (`is_tmp`) and the chosen name are skipped |

**Sync.** Today a backup is not synced. A full sync that a drive does not support (`ENOTSUP`, `EINVAL`, `ENOTTY`) must not make a backup fail that works today: `safe_file` then tries a plain `fsync`, and goes on if that is not supported either. Every other sync error still fails. This also helps a data folder on such a drive.

**`create_tmp`** opens the file for reading too, for the check. The same need is in SEC-AUDIT-1.1 (P8).

**Messages** (English, by the Designer): no room; no file can be made there; everything else as today. Each says that the older backup is unchanged, but only when there was one.

## 2a. Nothing is left out without a word (BACKUP-SAVES-SKIPPED-1)

**What a backup covers:** `settings.json`, `library.json`, `config/`, `dats/`; with the tick `saves/` and the cards; with the second tick `covers/`. **`native/pc` is not in a backup**, so nothing of it can be missing from one; the words of the row say that.

**Rule for a backup the person makes: make it, and say what is missing.** One broken folder must not end all backups for good, and the rest of the saves is worth keeping. The danger of the other side, a person who believes that all is in it, is met three times: a notice that stays until it is closed, the list inside the backup, and the question before a restore. A backup is refused only when **nothing** could be read, or when writing or checking the new file fails (section 2).

| Found | Meaning |
|---|---|
| A folder that cannot be listed | left out, one line for the folder, `unreadable` |
| A file that cannot be opened, or fails while it is read | left out, `unreadable`. The half entry is taken out of the zip again (`abort_file`). Reading and writing are told apart: an error of the **new** file fails the backup |
| A covered place itself is a link (`saves` moved to another drive, `settings.json` as a link) | followed, as the app does. **Today a linked `settings.json` or `library.json` is dropped in silence** |
| A link deeper inside | not followed (it can lead out, or in a circle); left out, `link` |
| A link that leads nowhere; or a covered place that was there at the start of the walk and is gone at its end: the drive is away | left out, `away`, one line for the place |
| A covered place that does not exist | nothing: normal for a new user |
| A file that is gone between the listing and the opening, while its place is still there | nothing: it was removed, for example a temporary file |
| Something that is no file, folder or link | left out, `notFile` |
| `.icon`, our own `.tmp`, the older backup itself | left out on purpose, nothing said, as today |

**An incomplete backup never takes the place of a file that is there** (09g; ruling of 2026-12-29). The older one may be complete, and vuretro does not look into it to find out. So when something is missing and a file has the chosen name, that file stays byte for byte, and the new backup gets a free name in the same folder:
- `<name> (not complete).zip`, then `<name> (not complete 2).zip` and so on; the name is cut when it would be too long. The final words are the Designer's.
- Whether the name is taken is looked at when the zip is done and checked, not only at the start. `safe_file` gets one function for it that shares all the steps of `replace`: the caller says at the end "this name" or "a free one beside", and gets the path that was used. The free name is taken with `create_new` and the finished file is renamed onto it, so no other file is ever replaced; on an error both are removed. Not `hard_link`: exFAT has none. Of a link, "beside" is beside the file it leads to.
- `BackupSummary.path` is the path that was used, and `older_kept` is true. The message names the new file.
- No free name, or any other error: the backup fails as in section 2.
- The refusals of section 2 come first and stay: a read-only file, or a folder where nothing can be made.
- The restore takes the path of its safety copy from `BackupSummary.path`, never from the name it asked for.
- A backup with a tick off is not incomplete: it lacks what the person chose to leave out. It replaces the older one, as they said in the file window.

Why not refuse: one folder that stays broken would stop every second backup of a day, after all the work, and the good saves would not be kept.

**The backup carries what is missing.** When something is missing, the zip gets one more entry, last: `missing.json`, `{ "left_out": [..], "more": n }`, the cards included, paths inside the data folder only. It is last because it is known only at the end. An older vuretro ignores it (it is not under `data/`), so the format number does not change (ADR-018). The check of section 2 counts it. It is read up to 256 KiB; the writer keeps it under that size: lines that do not fit are only counted in `more`. Its paths are shown, never used; control characters in them are replaced, so a path cannot add a line to the question.

**When the list cannot be read**, `inspect_backup` succeeds with `missing` empty and `missing_more` = 1 (as the Designer proposed). This is the only case with an empty list and a number above 0, and it means "something is missing, unknown what". It covers: damaged, too large, not understood (also a `why` or `area` of a newer version), and a list that says nothing. No `missing.json`: empty and 0. A restore is still possible.

**Before a restore**, `inspect_backup` gives it as `missing`, and the question says it. What a backup does not hold stays as it is on this computer, as today.

**The safety copy is stricter.** The restore goes on only if every file that it would replace is in the safety copy.
- `restore_backup` gets the path of the safety copy. **Before anything is written**, each target is looked up: something is there (a file, a folder, a link, or it cannot be told), and it is not in the safety copy: the whole restore is refused, nothing has changed, and the text names the places (from B4 on also `BackupError.left_out`).
- "The same file" is told by device and number on a Mac and Linux, not by the spelling of the name, which can differ in case. `.icon` files do not count.
- What the copy lacks but the restore does not touch does not stop it: one line in `logs/data.log`, no notice, because nothing of it can be lost.
- The cards keep their own rule (section 3): put aside, or that card alone is not restored.
- On a new computer nothing is there, so nothing stops the restore.
- **`covers/`: the safety copy takes them too when the backup holds any.** Today it never does, though a restore replaces pictures that the person chose. It needs more room for a moment. Whether it holds any is read from `includes` in its manifest: every version that could write covers has named them there (checked in every commit that changed `backup.rs` or `archive.rs`, from the first, 5e217c02). A zip with covers and without that word was changed by hand or made elsewhere; if it would replace a cover, it is refused like anything else that was not copied, and that is right.
- **The name of a safety copy is always a free one** (ruling of 2026-12-29): `before-restore-<time>.zip`, and when that second is taken, the next one that is free. So a safety copy never replaces another, not even the one that is being restored.
- **A refused restore takes its safety copy away again** (ruling of 2026-12-29). Nothing was changed, so it holds only what is there anyway, and the message asks to try again: with large saves each try would fill the disk. Only the file that this very try made, and only when the check above refuses, before the first write. After any other error it stays. If it cannot be removed, it stays, and the message is the same. This is safe only with the free name of the line before: both or neither.

Why refuse here and not above: a restore destroys, is rare, and can be made later; the person can repair the folder first or move it away.

**How B1b sends its refusals, before `BackupError` exists:** the whole text, as an error of type `String`, as every refusal today. No step of B4 comes first. B4 puts the same text into `BackupError.text`, unchanged.
- `core/backup.rs` makes the texts and `{place}` (screen spec, 3c). Each entry of `left_out` and `missing` carries `place`, ready to show, so the page needs no second rule for names and long paths; it only joins them. The path of 60 characters is counted there, in characters.
- `no_safety_copy` replaces every error it does not know by a text about writing. "Nothing could be read" gets a constant first line, as `NO_ROOM` has, so that a restore can tell it apart.

**One way of telling.** `left_out` is the list for cards and for all other places; `show` opens the first one. No second notice, no second list.

## 3. The cards

**One rule, in `core/src/backup.rs`, pure:** `card(rel: &str) -> Option<Card>` (16 names, exact) and `Card::good_size(u64) -> bool`. `Card { console: "dreamcast" | "ps2", rel, file }`. Not a pattern: a table of the 16 names.
- `restore_target` gives a path for `data/system/...` only when `card(..)` knows it; otherwise as today.
- `ALLOWED` and `includes()` do not get `system`: a folder there would be walked. The service passes `cards: bool` (= the tick) beside `includes`.

**Backup.** The folders `system/dc` and `system/pcsx2/memcards` are **listed**, and the names compared as they are on the disk. Asking for a path is not enough: on a Mac `VMU_SAVE_A1.BIN` answers to `vmu_save_A1.bin`.

| Found | Result |
|---|---|
| Folder not there | nothing said, nothing made |
| Folder there, cannot be listed | left out, told: console, no file name |
| `system`, `dc`, `pcsx2` or `memcards` is a link | each card name behind it: left out, told as `link` |
| The same, and it leads nowhere or cannot be listed | one line for the folder: `link`, no file name. **Not `away`** (ruling of 2026-12-30): "connect the drive, then back up again" would not help, because a link to cards is never followed |
| Card name, but a link, a folder, or a wrong size | left out, told |
| Good card | read whole, size checked again, written. A read error: left out, told as `unreadable` (section 2a; changes 03f) |

**A card is never `away`.** One whose folder is gone between the listing and the reading is `unreadable`, with its name.

The good cards are known before the manifest is written, so it can say format 2.

**Restore, in this order:**
1. Read everything that decides: the settings (as today) and the list of entries.
2. Marks of the linked folder (as today).
3. **The cards, before all other files:** a failed write then leaves everything else as it was.
4. The other files; `library.json`; `settings.json` last (as today).

For each card entry:
- Read it into memory, at most its good size plus one byte. A wrong size, a wrong CRC, or more or fewer bytes than declared: not restored, told, go on. **Every fault of the entry is `damaged`**, its size too: the person can do the same about each. `size` is only for a card on the disk, at a backup.
- A link in place of the card or of a folder on its way, or a folder at its place: not restored, told, go on.
- **The old file is held by the safety copy only when it is a good card with exactly this name.** If it is not, copy it to the place of Q-05 first, and sync. If that fails, also because the old card cannot be read: not restored, told as `notKept`; the old one stays where it is.
- **Its name in `backups/`** is `before-restore-<time>-<file name>`; when that is taken, `before-restore-<time>-2-<file name>` and so on, never over another file. The file name is as it was on the disk, also in upper and lower case.
- **A name that differs only in case** (Q-09): a replace on a Mac keeps the old name (tried on this Mac's disk, 2026-12-29: after the replace the file was still `VMU_SAVE_A1.BIN`, with the new content). So, after the old file is put aside and **before** the replace, it is renamed to the exact name. If that fails: not restored, told as `notKept`, and the copy that this try made in `backups/` is removed again: the old card is still in its place, and T9 would be untrue. On a disk where upper and lower case are two files, the other file is not in the way and stays.
- Then `safe_file::replace`. A write error stops the restore, as for any other file: the card is the whole old one or the whole new one. **The error carries `cards_kept`** (D-1): whatever stops the restore after an old card was put aside, the person is told where it is.

The kept files take their time from the name of the safety copy, which `service.rs` passes on.

### Contract

```
Archive::create_backup(dest, includes, cards: bool, app_version, created) -> BackupSummary
Archive::inspect_backup(src) -> BackupContents   // the manifest's fields, flattened, and `cards`, `missing`
Archive::restore_backup(src, safety: &Path) -> BackupSummary, or RestoreFailed { text, cards_kept, left_out }

BackupContents: format, app_version, created, includes, cards: ["dreamcast" | "ps2"],
                missing: [ as left_out, without show ], missing_more: number   // what that backup did not hold
BackupSummary:  path, files, bytes,           // path: the name that was used
                older_kept: boolean,          // incomplete: put beside the file of the chosen name
                left_out: [ { area: "settings" | "library" | "config" | "dats" | "saves" | "covers" | "card",
                              console: "dreamcast" | "ps2" | null,      // cards only
                              file: string | null,    // cards: the file name; others: the path in the data folder
                              folder: boolean, show: string | null,
                              place: string,          // for reading: "Game saves (saves/snes/Zelda.srm)";
                                                  // cards: "Dreamcast memory card (vmu_save_A1.bin)", "PS2 memory cards (folder memcards)"
                              why: "unreadable" | "link" | "away" | "notFile" | "size" | "damaged" | "notKept" } ],
                left_out_more: number,                // beyond the first 200
                cards_kept:     [ { console, file, kept, show } ]
BackupError:    { code: "gameOpen" | "working" | "failed", game: string | null, text, cards_kept, left_out }   // cards_kept: [] but after a restore that stopped;
                                       // left_out: [] but after a restore that was refused before it wrote
```

- `show` is a full path for `reveal_path`: the file, or the folder when `file` is null (`system/dc` or `system/pcsx2/memcards`). It is null when a **restore** left the card out as `damaged`. `kept` is the new file name.
- `create_backup` and `restore_backup` (commands) return `BackupError` in place of a text. `gameOpen` carries the title, for T7. `failed` carries the whole sentence, those of section 2 included, with "the older backup is unchanged" when there was one. `inspect_backup` and `Archive::create_backup` keep their texts.
- **A restore that stopped with `cards_kept`:** the page shows the error as always and, at once, the message card T9 for the kept cards, until it is closed. No reload follows, so nothing is left in `afterReload`. The words of T9 are true here too: **no new text**. T6 is not shown, because "everything else was restored" would be untrue.
- **Play (T8) needs no new error type.** The page knows that it started a backup or a restore (`app.dataWork`) and answers a press itself. The backend is the guard: its refusal is the text of T8, word for word, so the page shows no raw error.
- B4 brings `BackupError` and, in `Backup.svelte`, the one line that shows its `text`; the rest of the page is B5.

**`place` is there for cards too** (ruling of 2026-12-30), made in `LeftOut::new` from the console and the file name, never the bare path: the line "Not in this backup" is built from `place`, and cards can be in that list. The page needs no second rule. The message card goes on using `console` and `file`.

`notKept`: the old file could not be put aside. `damaged`: the entry of the zip. The texts are made in the page; no sentence comes from the backend here. SEC-AUDIT-1.1 adds `may_hold_password` to the same summary.

## 4. One message that outlives the reload (also for SEC-AUDIT-1.1)

`ui/src/lib/afterReload.js`, used by both items:
- `leave(notices)` replaces the whole list in the page's `sessionStorage`, key `vuretro.afterReload`; with nothing to say it removes it. It holds **codes and data, never a sentence**: `{ code: 'notRestored', leftOut }` (T6) and `{ code: 'kept', kept }` (T9), apart because each is closed by itself; `{ code: 'backup', .. }` (T5, T13), because a restore's reload must not take the open notice of a backup away; and later `{ code: 'password' }`. No password; the only paths are the `show` of section 3.
- `pending()` reads the list. `done(code)` removes one notice **when the person closes it**, not when it is shown, so it also outlives a further reload. Broken content or an unknown code is ignored.
- `App.svelte` calls `pending()` once, after its listeners are set, and gives the notices to the message card: one at a time, in the order of the screen spec (not restored, kept, password, backup).
- **No timer for any of them.** The line of SEC-AUDIT-1.1 after a restore stands in the card too, until it is closed (the coordinator with the Designer, 2026-12-29): a toast on Home would cut it. After a backup its toast of 12 s stays.
- The reload stays at 0.9 s: until it reloads, the page can write old values over restored ones.
- If the storage refuses, the notice is shown in a box that blocks the page, and the reload comes when it is closed.

**Not kept over a new start of the app.** The storage of the page ends with the app. Keeping it longer is one word (`localStorage`), but then it can be untrue: the next start may have cleaned the password, and the kept card may be gone. The gap is small: the card is on the screen from the reload on, and only quitting without closing it loses it. What the person still finds:
- the old card, under its name in `backups/`, beside the safety copy;
- one line per card in `logs/data.log`, written by the restore: `backups: the memory card system/pcsx2/memcards/Mcd001.ps2 was not restored: Damaged` and `backups: the memory card … that was there is now backups/before-restore-…`. Disk space can clean the logs;
- the backup itself: restoring it again tells the same.

A backup does not reload the page: its notice is shown at once by the same function. Rejected: keeping the message in the backend (a new command for something the page knows already).

SEC-AUDIT-1.1, E4: adds its code, its title and its text, nothing else. Its section 13 still says 12 s after a restore; it is corrected before its run E1.

## 5. A game, a backup and a restore exclude one another

- `App` gets a claim `data:` in the set `installing`, beside `play:`. Lock order: **`playing`, then `installing`**; nothing takes them the other way round.
- `create_backup` and `restore_backup` start with `begin_data_work()`: under both locks, no game in the slot and no `play:` claim; then the claim is set. Else an error that names the game. It is given back when dropped, also after an error or a panic.
- `begin` looks for the `data:` claim while it holds `playing`, before it takes the slot; `prepare_pc` looks for it and sets `play:` under the same lock. Each refuses with T8.
- **`finish` frees the place only after the play time is saved**, also after a panic. A restore that began in between would have its library replaced by the one in memory. It never holds `playing` together with `meta`, so the order of the locks stays.
- `core_options` looks for the claim once, when it starts: a backup can begin while a core tells its options. Accepted: it gets no game of the two consoles, and it takes seconds.
- `set_up_for_play` is not changed: it looks only for `play:`.
- The page looks at `playing` before it opens a file window (07a). The backend is the guard (07b).
- **Q-07:** `plan_covers` skips `dreamcast` and `ps2`, also when they are unlocked one day: a preview must not play on the person's only card. `core_options` passes no game for the cores of these two, and refuses while a backup or restore works. That the two cores tell their options without a game is an assumption; if one does not, its page of options is empty until it is unlocked. The Engineer checks it only if the cores are installed.

## 6. Files, slices, and what waits

| Run | Work | Files | Min | Waits for |
|---|---|---|---|---|
| **B1** | Section 2: O1 to O10 | `safe_file.rs`, `archive.rs` | 45 | nothing. **Can start now and be merged alone** |
| **B1b-1** | Section 2a, the backup: S1 to S8, S12, S14; `place` and the texts | `safe_file.rs`, `archive.rs`, `backup.rs`, `ports.rs`, the fake | 45 | B1. **Never merged without B1b-2**: a restore would then go on over a file that the safety copy lacks, which fails today |
| **B1b-2** | The safety copy: S9 to S11, S13. The page: P8, the toast and the line in the question until B5, words by the Designer (3c) | `archive.rs`, `ports.rs`, `service.rs` (its two backup functions), `Backup.svelte`, `ConfirmDialog.svelte` (`.msg`: `overflow-wrap: anywhere`, nothing else), `mock.js`, the fake | 35 | B1b-1 |
| B2 | The rule, the cards into a backup, format, `inspect`: C1 to C7, C16 | `backup.rs`, `archive.rs`, `ports.rs`, `service.rs` (its two backup functions), the fake in `core/tests/service.rs` | 45 | B1b |
| B3 | The restore: C8 to C15, C17 | the same | 45 | B2 |
| B4 | Section 5: G1 to G7 | `service.rs`, `commands/backup.rs`, one line of `Backup.svelte`, `core/tests/service.rs` | 45 | B3, and **WIZ-ARCHIVE 3b merged** (it changes `Busy` and `service.rs`) |
| B5 | The page: P1 to P7 | `Backup.svelte`, `afterReload.js`, `App.svelte`, `mock.js` | 45 | B4, the Designer's spec, and **step 2 of SEC-AUDIT-1.3 merged** (`App.svelte`, `mock.js`) |
| B6 | The lines of the guide listed in the spec, CHANGELOG, handoff | `docs/09-user-guide/`, `CHANGELOG.md` | 25 | B5 |
| V | Tester: core, library, the page; rules broken on purpose (the list, the check, the order, both locks) | | 45 | B6 |
| C | TA: conformance; DATA-DICTIONARY 14, INTERFACE-SPEC, comments of the SAD | | 20 | V |

- **Toasts of B1b stay 20 s, not 8 s, until B5** (the PM on the Designer's recommendation, for the final review): `toast(text, 'error', 20000)`, for "not everything is in it" and for the errors of Back up and Restore. The page cannot tell a refusal from another error before B4, so all errors of these two get it; Export keeps 8 s.
- `store.rs` and `main.rs` are not touched. Step 2 of SEC-AUDIT-1.3 changes `keep_copy` in `safe_file.rs`; B1 changes `replace` and `create_tmp`. Different places; whoever merges second runs both sets of tests.
- `ports.rs`: WIZ-ARCHIVE 3b adds one method to another trait. No waiting.
- **SEC-AUDIT-1.1 comes after all of this**: it changes the same functions of `archive.rs`, `backup.rs` and `Backup.svelte`.
- **B2, B3, B5 and B6 go to `main` only together.** Without B3 a card would be restored without its rules. Without B5 the question does not say that whole cards are replaced, newer saves on them too, and nobody is told of a card that was left out or put aside. Without B6 the guide says that cards are not in a backup. B4 says nothing untrue by itself, but it is built on the `RestoreFailed` of B3: it would have to be made again for `main`. So: all in one merge.
- Texts that would promise cards must not be merged before B3. If the words shall go first, only the sentence on Windows and Steam saves may go alone.

## 7. Tests

Temporary folders and made-up files. All can run in CI. "Red": red on 0ed8edfa.

| # | Test | Rule |
|---|---|---|
| O1 | An older backup, then a new one that fails at an unreadable file (unix): the older one is byte for byte the same, no temporary file. **Red**. *From B1b on such a file no longer fails a backup: the same test then ends the work with an error of the new file* | 09a |
| O2 | The same with a writer that says "disk full" halfway. **Red** | 09a |
| O3 | A folder of mode 0555 that holds the older one (unix): refused, unchanged. **Red** | 09b |
| O4 | The written file is changed before the check (a hook of the test): refused, older one unchanged. **Red** | 09c |
| O5 | All works: the new one replaces the older one, mode kept, opens, every entry equal | 09d |
| O6 | No older file and a failure: nothing at the chosen name, no temporary file | 09a |
| O7 | A safety copy that fails: nothing restored, every file unchanged | 04d |
| O8 | A sync that is "not supported" passes; one that says "input/output error" fails | section 2 |
| O9 | The chosen file is read-only: refused, unchanged, no temporary file. Holds already today; it guards the new way, where a rename could replace such a file | 09b |
| O10 | The words of a failure: with an older backup it says that it is unchanged; without one it does not speak of an older one; no room is named in both | 09f |
| S1 | A folder in `saves/` of mode 0000 (unix): the rest is in the backup; `left_out` has one line; `missing.json` the same without `show`. **Red** | 10a, 10c |
| S2 | A file of mode 0000 in each covered place, `settings.json` and `library.json` included: the backup is made, each is told. **Red** (today it fails) | 10a |
| S3 | A source that fails in the middle of a file (hook): no half entry, the backup passes its check, told. A write error in the same place: fails, the older one whole | 10a, 09a |
| S4 | `saves` and `settings.json` are links that lead somewhere: in the backup. **Red** for `settings.json`. A link deeper: `link`; the outside is not in the zip | 10a, 10b |
| S5 | `saves` is a link that leads nowhere, and `saves` renamed away during the walk (hook): `away`, one line | 10b |
| S6 | A file removed between listing and opening (hook); no `dats` folder; `.icon` and `.tmp`: nothing told, no `missing.json` | 10b |
| S7 | Nothing at all can be read: refused, no file | 10a |
| S8 | `inspect` gives `missing`; a damaged `missing.json`, one over the limit; an old backup: empty. The rule and the list of today (`restore_target`) skip `missing.json` | 10c, 06a |
| S9 | A file on the disk that the safety copy lacks and the backup holds: refused, every file byte for byte the same, the place is named. **Red.** The same for a link and for a folder at the target | 10d |
| S10 | The safety copy lacks something the backup does not hold: restored, one log line. A target that differs only in case from a held file (disk that ignores case): restored | 10d |
| S11 | A backup with covers: the safety copy holds the old ones. **Red** | 10e |
| S12 | A complete older backup, then one with an unreadable file under the same name: the older one byte for byte the same; the new one beside it, passes its check, has `missing.json`; `path` and `older_kept` say so. Once more: a third file, both others unchanged. The free name is a folder or a link: the next one. All readable again: the older one is replaced, `older_kept` false. No older file: the chosen name. A file that appears under the chosen name during the work (hook): kept. An error while naming: no new file, no empty one | 09g |
| S13 | The safety copy got another name than asked: the restore uses that one | 10d |
| S14 | `place`: each area, file, folder, the place itself, `away`, 60 and 61 characters, not ASCII, a line break in the name; a card of each console, and the folder of each. `missing.json` with a `why` that is not known, an empty list, a list too long for the limit when written | 10a, 10c |
| S15 | A refused restore (S9), twice: `backups/` holds the same files as before, byte for byte, an older safety copy and a file of the person's own among them; the data is unchanged. A restore that works, and one that fails while it writes: the safety copy is there. **Red** | 10d |
| S16 | A safety copy is restored at once, in the second in which it was made, once accepted and once refused: that copy is there byte for byte, and what it holds is what gets restored. The name of this second and of the next one taken: the third is used. **Red** | 09e |
| S17 | A zip with covers that its `includes` does not name: refused when a cover is there, nothing changed; restored when none is. A guard, green already | 10d, 10e |
| P8 | The toast and the question for one, three, four and more places and for the list that cannot be read; the name of the new file when `older_kept`; 20 s. Seen in the page at 1000 x 640 with the longest texts | 10a, 10c, 09g |
| C1 | `card()` and `restore_target` on the 16 names and on **every name of the refused list**, one table | 01 |
| C2 | Sizes of 01d and 01e, and 69,206,016 good, 70,287,360 not | 01d, 01e |
| C3 | **Into a backup:** all 16 cards and every refused file on the disk, the refused ones with 131,072 bytes: the zip has exactly the 16 of `system/`, byte for byte. Names that differ only in case are put in a run of their own | 01a, 01b |
| C4 | Tick off: none. No `system/` folder: as today, no folder made, no message. Any value of the two core options: the cards are in | 02 |
| C5 | Wrong size, link, folder, linked `system`, a linked folder that leads nowhere (`link`, no file name), a folder that cannot be listed, a good card that cannot be read: rest saved, each told with its `why` | 03a, 03b, 03f |
| C6 | With a card: format 2, which the rule `format > 1` of today refuses. Without: format 1 | 06b, 06c |
| C7 | `inspect` names the consoles of good cards only, also when the manifest says something else | 05a, 05b |
| C8 | **Out of a backup:** a zip with every refused name: none written; files of those names on the disk are unchanged | 01c |
| C9 | A1 replaced byte for byte; a card not in the zip unchanged; the safety copy holds the old ones, and restoring it brings them back | 04a to 04c |
| C10 | A backup from before this item, kept as a fixed file: restored as today, cards unchanged, nothing told | 06a |
| C11 | An entry with a wrong size; one that declares a good size and holds one byte more, one less; one with a wrong CRC: card unchanged, told, rest restored; one line each in `data.log` | 03c, 03d |
| C12 | An old file of a wrong size, and one whose name differs in case: kept in `backups/` byte for byte, told; when it cannot be kept, the card is not restored. **After an old `VMU_SAVE_A1.BIN` the listed name is `vmu_save_A1.bin`, and a new backup holds the card** (only on a disk that ignores case; else skipped, and said so) | 04f, Q-09 |
| C13 | Links at the card, at `dc` and at `system`: the outside is unchanged | 04g |
| C14 | The first card cannot be written (read-only): the restore fails; settings, library, saves unchanged | 04e, section 3 |
| C15 | A writer that stops halfway in a card: the whole old card | 04e |
| C16 | Cards of single games in `saves/` (`x.A1.bin`, `x.ps2`) and shared cards: both are in the backup; tick off: neither | 02b |
| C17 | A1 on the disk is not good and is put aside, then B1 cannot be written: the error carries A1 with its new name and path, and that file is there byte for byte | 04f, D-1 |
| G1 | A game open, starting, or a Windows game being set up: both functions refuse with `gameOpen` and the title, the archive was not called | 07b |
| G2 | While the archive works: a console game, a Windows game, a native game, the demo and a Steam game are refused; afterwards they start; also after an error and a panic | 07c |
| G3 | The game ends in any way: both work again | 07d |
| G4 | Play and a backup at the same time, 200 rounds on two threads: never both, no deadlock (time limit) | 07b, 07c |
| G7 | The refusal of Play during a backup and during a restore is T8 word for word | 07c |
| G5 | `plan_covers` makes no job for the two systems; another system as today | 07f |
| G6 | `core_options` gives no game for the two cores, and refuses during the work | 07f |
| P1 | A game open: no file window, message with its name; Export works | 07a, 07e |
| P2 | The question: no card, Dreamcast, PS2, both | 05 |
| P3 | The words of the row; no "all saves" in the app or the guide | 08 |
| P4 | `leave`, then a new page: shown; a further reload before it is closed: shown again; closed: never again. A later restore takes away an open T6, but not an open T9 (12a). Broken content; storage refuses | 03e |
| P5 | Three notices: one at a time, in order; an unknown code is skipped | section 4 |
| P6 | A backup that left a card out: told at once | 03a |
| P7 | A restore that stopped with a kept card: the error and T9, no T6, no reload; without one: only the error | 04f, D-1 |

**Budget.** The check reads the backup once more. Aim: a backup with 500 MB of saves takes at most twice as long as today; the time is in the handoff, not in a test. Listing two folders costs nothing worth measuring.

**On this Mac, by the Tester, without a game:** a small full disk image, attached and checked first, with an older backup on it; an exFAT image; a restore in the real app with a made-up data folder: does the message survive the reload in its web view?

**Only a real game can show** (not possible while the systems are locked): that the installed cores use these names and sizes; that a restored card is read again; that a card of 64 MB is accepted; that the page of options and an open game do not touch a card in another way.

## 8. For the BA: BACKUP-OVERWRITE-1

> ### REQ-BACKUP-09: A new backup never harms the older one (decision: the user, 2026-12-29)
> | ID | Criterion |
> |---|---|
> | 09a | Given an older backup of the chosen name, When the new backup fails at any point (full disk, the new file cannot be written, the drive it is written to is taken out, nothing at all can be read), Then the older one is byte for byte the same. Without an older one there is no file of that name. Except after a crash or a drive taken out, no half file stays |
> | 09b | Given a folder where no second file can be made, Then the backup is refused, the message says so, and the older one is unchanged |
> | 09c | Given the new file cannot be read back whole, Then it does not take the name, the backup fails with a message, and the older one is unchanged |
> | 09d | Given the new backup is whole and nothing is missing from it, Then it takes the name in one step, and "Backup saved" is said only then |
> | 09e | The same holds for the safety copy before a restore; if it fails, nothing is restored |
> | 09f | When a backup fails and there was an older one, Then the message says that the older one is unchanged |
> | 09g | Given a file has the chosen name, and something could not be read (10a), When the backup is made, Then that file is byte for byte the same, the new backup is in the same folder under a free name, and the message names the new file and says that the older one is unchanged |

Limits: it needs room for both files for a moment. After a crash or a drive taken out, a hidden file `.<name>….tmp` can stay in that folder. "Read back" does not prove that the drive itself keeps it.

Other lines of the spec: Q-03 to Q-08 are answered in section 1; 04f: a file whose name differs only in case counts as "not good"; 07f: no preview is made for the two consoles, and the page of options does not start their games.

### REQ-BACKUP-10, for the BA (BACKUP-SAVES-SKIPPED-1)

> ### REQ-BACKUP-10: Nothing is left out of a backup without a word (decision: the user, 2026-12-29, "Sửa luôn"; how: on recommendation)
> | ID | Criterion |
> |---|---|
> | 10a | Given a file or a folder that a backup covers cannot be read, When a backup is made, Then the rest is saved, and the result names each missing place and says that it is not in the backup, until the person closes it. If nothing can be read, no backup is made |
> | 10b | The same for a link inside a covered folder, and for a covered place whose drive is not connected. A file that was removed meanwhile, and a place that never existed, are not told |
> | 10c | Given a backup with something missing, When it is chosen for a restore, also on another computer, Then the question says what it does not hold, and that this stays as it is on this computer |
> | 10d | Given the safety copy lacks a file that the restore would replace, Then nothing is restored, no file is changed, and the message names the place. Lacks it something that the restore does not touch, Then the restore goes on. A memory card follows 04f |
> | 10e | Given the backup holds cover pictures, Then the safety copy holds the present ones |

**09a and 10a** (ruling of 2026-12-29): a file that cannot be read is no longer a failure of the backup, so 09a does not name it any more; 09g says what happens to the older backup then. **03f** agrees with 10a and stays as it is.

Changes with it: **03f** (a good card that cannot be read is left out and told; it no longer fails the backup); the words "as for any other file today" there. Limit: a backup made before this version says nothing about what it lacks.

## 9. After the Designer's spec (b4353b1d)

**Native games: a backup does not hold their saves.** Read in the code: a native game is a program, started in its own folder with no save folder given (`launch_native`, `spawn_native`), so it decides itself where it saves. That is its folder (`native/<name>/` or where the person keeps it) or a place of its own in the account. A backup takes none of these. It holds only the **list** of added programs, which is in `settings.json`. A game that is offered from `native/<name>/game.json` is not in that list until it is added.

**The Designer adds**
1. T1 and line 3 of T4: native games beside Windows and Steam games.
2. T6 for a card that is **not** damaged in the backup, because "It is damaged in the backup" would be untrue: `link` and `notFile` (there is a link or a folder in its place on this computer), `notKept` (the old card there could not be put aside). One text can serve all three; "Show in folder" is possible here.
3. The three failures of section 2, each with and without an older backup: no room; no file can be made in that folder; the file could not be read back.
4. T6 and T9: "also over … a new start of the app" goes (section 4), and VBK-10 stays as it is.

**The BA adds**
1. 08a and 05e: "Windows, Steam and native games". USAGE 320: the same; USAGE 58 stays true.
2. A limit: a card notice that was not closed before the app quits is not shown again; the log and `backups/` have it.
3. 03e: "until the person closes it, or quits the app".

**States of BACKUP-SAVES-SKIPPED-1 that need words** (one card for files and memory cards together, "Show in folder" for the first)
1. Something is not in the backup: one place, several, "and {n} more". By `why`: `unreadable` file, `unreadable` folder, `link`, `away` (connect the drive, then back up again), `notFile`. By place: names the person knows, such as "Game saves", "Settings", "Library", "Cover pictures", with the path in the mono line.
2. The question before a restore: "This backup does not hold …; what you have of it stays as it is". One, several, and "something" when the list cannot be read.
3. A refused restore: "Nothing was restored", because {place} could not be copied first; make it readable or move it away, then restore again.
4. A refused backup because nothing could be read.
5. For B1b, one line each for 1 and 2 as plain text.
6. The backup is not complete and a file had the chosen name: where the new one is (its file name), and that the older one is unchanged. Also the words in the new file's name.

## 10. Choices for the final review

| # | Choice | Taken | The other way |
|---|---|---|---|
| 1 | Format of a backup with cards | ADR-018, option A | its table |
| 2 | No second file possible in the folder | refuse | write in place, and risk the older one |
| 3 | A new backup is read back before it counts | yes; it takes longer | trust the write |
| 4 | No previews of Dreamcast and PS2 games, also later | yes | previews on a copy of the cards: more work |
| 5 | A backup when something cannot be read | made, and what is missing is told, also inside the backup | refuse until all can be read; one broken folder then stops every backup |
| 5a | An incomplete backup when a file has the chosen name | the older file stays, the new one gets a free name beside it (09g) | refuse, and keep only the older one; or replace it, and lose saves that only it has |
| 6 | A restore when the safety copy lacks what would be replaced | refuse, nothing changed | go on without those files, or go on and lose them |
| 7 | Cover pictures in the safety copy when the backup has some | yes; more room for a moment | as today: chosen pictures can be lost |

## 11. Seen beside the way, for the backlog (not in this item)
- A restore writes all other files in place (known from the test of SEC-AUDIT-1.3).
- **Export…** also empties an existing file of the chosen name first (`write_text`). It can be made again, so it is minor.
- Quitting vuretro during a restore stops it halfway. The question of WIZ-ARCHIVE 3b at quitting could cover it.

## 12. What was built (run C, 2026-12-30, head 55496c0c, read only)

| Point of the handoff | Ruling |
|---|---|
| 1 `RestoreFailed.left_out` | accepted (section 3) |
| 2 the place is freed after the play time is saved | accepted; needed (section 5) |
| 3 two codes for T6 and T9 | accepted (section 4) |
| 4 T5 and T13 outlive every reload; Steam's Play answered from `app.dataWork`; line breaks between the names | accepted |
| 5 a stopped restore adds to an open T9; `dataWork` stays until the reload | accepted, **but see 12a** |
| 6 behind a link that works, a console without cards is not told | accepted: nothing is missing |
| 7 the silent points of B3 | ruled before (section 3) |
| 8 expected values changed | accepted: they follow the rulings and the screen spec |
| 9 `core_options` looks once | accepted (section 5) |

**Locks.** `playing` before `installing` in `begin` and `begin_data_work`; everything else takes one of them alone. Each claim is looked at and set under the same lock, and is given back when dropped, also after a panic. **Writes around a card:** what is in the way, then the copy of an old card to `backups/` with sync, then the exact name, then the replace; an error after the copy carries `cards_kept`. Both as designed.

**12a. To change: an open T9 must outlive the next restore.** After a restore that stopped, T9 tells where an old card is. The person then tries again; when that works, `restored()` in `backupNotices.js` keeps only an open `backup`, and T9 goes with the reload although nobody closed it (03e). What it says is still true. `restored()` joins the open `kept` with the new ones, as `stopped()` does. Test: stopped with a kept card, then restored with nothing to say and with another kept card; after the reload T9 names all of them. An open T6 goes: the later restore has its own answer.

**12b. A reload of the page during a backup or a restore: a row for the backlog, not now.** The backend keeps the rule, so no data is at risk from a game. But the page no longer knows of the work: a Steam game is refused with words about an update, and nobody is told how the work ended, T6 and T9 included. The page reloads by itself only after a restore, so it takes a reload from outside. Repair: a field `data_work: "backup" | "restore" | null` in `Overview`, beside `playing` (additive), read at the start of the page; for the result, a line that points to the log is enough.

**SEC-AUDIT-1.1 changes the same files next. It must keep:**
- the claim `data:` over the whole of both functions, the lock order, and the free name of the safety copy; cleaning a password in a restored file happens inside the claim;
- the order of a restore: the check against the safety copy, marks, cards, other files, library, settings last; the safety copy goes only when that check refuses;
- one list of notices: `password` goes into `CODES` between `kept` and `backup`, with its words in `WORDS`; errors stay `BackupError`; it does not raise the format, which is 2 only for cards.

## 13. Not verified
- Nothing was built or run. How Flycast and pcsx2 behave without a window was not read in their source.
- That Rust's full sync fails on some network drives is general knowledge, not tried here.
- Rename onto an existing file on a network drive was not tried. Windows and Linux were not tried.
