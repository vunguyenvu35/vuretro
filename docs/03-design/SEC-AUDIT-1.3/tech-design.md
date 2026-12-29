---
id: TD-SEC-AUDIT-1.3
status: review
date: 2026-12-28
author-role: ta
sources: docs/04-wbs/backlog.md (SEC-AUDIT-1.3, 1.2, 1.1); docs/06-governance/reports/pm/2026-12-28-plan-option-a.md (section 3); docs/02-architecture/DATA-DICTIONARY.md (sections 2, 3, Q-2, Q-4); code of main at 9622034, read only (store.rs, service.rs, ports.rs, model.rs, archive.rs, storage.rs, native_installer.rs, files.rs, session.rs); docs/01-business-analysis/spec/data-files.md (Q-01 to Q-08, N1 to N11); the user in chat, 2026-12-28 (choice 5); docs/01-business-analysis/spec/pc-game-removal.md (REQ-LO-01 to 04)
links: docs/02-architecture/adr/ADR-014-data-notices-in-one-status.md; docs/01-business-analysis/spec/data-files.md; docs/04-wbs/context/SEC-AUDIT-1.3.md; docs/02-architecture/ARCHITECTURE.md (section 7); docs/02-architecture/SECURITY-PRIVACY.md (section 7)
---
Role: ta

# Tech design: SEC-AUDIT-1.3 with 1.2, no data lost through a damaged file or a half-finished save

Covers `settings.json` and `library.json` only. Step 1 is the safe reading and saving, and the protection of Windows games' folders. Step 2 is the message to the person. **Step 2 is section 14 (2026-12-29).** Revision 2 (2026-12-28) answers the BA's Q-01 to Q-07 (section 12). The choices are taken on recommendation, for the user's final review; the user has not approved them one by one, except choice 5: **approved by the user on 2026-12-28** (section 10).

## 1. Does the code really do this? Yes

Read from the code, not run. The first test of run E2 must show it red.

| Claim | Where | Finding |
|---|---|---|
| One bad entry empties the library | `store.rs:31-36` `read_json`: any error becomes `unwrap_or_default()`. `model.rs:80-83`: `last_played`, `play_secs`, `favorite` have no serde default | True. Also for one wrong type in any field, and for one invalid byte |
| The next save overwrites it | `service.rs:328` loads once at start; `save_meta` (`service.rs:663`) writes the whole map. Starting a game is enough (`service.rs:2427`) | True, with no copy |
| Same for the settings | `store.rs:40`; `Settings` | True: linked folder, chosen cores, added programs and the ScreenScraper login go |
| A failed save is silent | `store.rs:22-29`: two `let _ =` | True. `Store::save_meta` and `save_settings` return nothing (`ports.rs:19,21`) |
| A full disk can empty the file | `std::fs::write` empties the file before it writes | True by the way that call works |
| A log line would be enough | the app process installs no logger (`env_logger` is only in the runner) | **False**: `log::warn!` in the app goes nowhere. Step 1 needs its own file |

What is lost: play time, favorites, names, collections, core per game, date added. Games and saves are not in these files; the list of games comes from scanning the folders.

Two more facts shape the rule:
- **A rename alone would make one case worse.** Today a file with no read permission cannot be overwritten either. A rename needs only the folder's permission, so it would replace a good file that could not be read. The save must therefore know how the load ended (R6).
- **Lost settings can make Windows games look left behind.** Without `rom_dir`, `library_windows_games` (`service.rs:686`) returns the list without the linked folder's games. Disk space may then offer their folders, with their saves, for cleaning (`storage.rs:78-86`). It needs the person's click. After the first settings save the file is good again but has no linked folder, so the offer also comes at every later start. R14 closes this, in step 1.

## 2. The rule

| # | Rule |
|---|---|
| R1 | **A missing file** gives the defaults. A missing field takes its default. Neither is damage: no copy, no notice. |
| R2 | **A bad part does not take the rest with it.** An entry with a wrong value keeps every field that can be read; only the bad field takes its default. In a list or map (tags, cores, added programs), only the bad element goes. An entry that is not an object, or that has fields but none we know, is not loaded. An empty entry `{}` is only missing values (R1): it loads with defaults. |
| R3 | **A file that is not JSON at all**, or one that the reader refuses as a whole (a number too large such as `1e999`, half a character such as `"\ud800"`, nesting deeper than about 125 levels), or whose top level is not an object, gives the defaults. An invalid byte inside a text is replaced, and the rest is read (counts as damage). A UTF-8 byte-order mark at the start is skipped and is not damage. |
| R4 | **Copy first.** If anything in the file was not understood, the file is copied byte for byte to `<data>/damaged/` when it is loaded. If that fails, it is tried again before the next save, and **without a copy nothing is written over the file**. |
| R5 | **A file from a newer version**: unknown fields are ignored as today, but count as "not understood", so R4 keeps a copy before they are dropped. It is logged as `newer`, not as damage, and never shown to the person. |
| R6 | **A file that is there but cannot be read** (permission, disk error) is left alone: until a load succeeds or the file is gone, every save of it fails and is reported. A file that can be read again is still not written over before it is loaded again: memory holds defaults, not its content. **The same holds for a file that was not there at the load and is there at the save**, and for a link that led nowhere: a link that is there is never "no file". A first save that failed does not end this. Section 13, D1. |
| R7 | **A save is whole or not at all**: write a temporary file in the same folder, `sync_all`, rename. On any error the old file is untouched and the temporary file is removed. |
| R8 | **The next save tries again** by itself. What was changed stays in memory until the app closes. (step 2) Closing the app tries once more. |
| R9 | **A failed save is reported**: one line in `logs/data.log` (step 1); the result kept in the store and a message (step 2, E4). A line that the log cannot take, for example on a full disk, waits in memory (the first 8; one that waits already is not repeated) and is written with the next line or the next save that works. Marks that fail at a load are logged as `games not marked, <kind>`. |
| R10 | **At most 5 damaged copies per file**: the oldest and the 4 newest. Copies of `newer` files are counted apart, with the same limit, so they never push out a damaged one. A file equal to its newest copy of that kind is not copied again. A new copy is always named after the newest one, also when the clock was set back. |
| R11 | **Permissions**: the new file keeps the mode of the old one. A file marked read-only is not replaced: the save fails and is reported. A link is followed, and the file it points to is replaced; a link that leads nowhere fails the save. |
| R12 | **Copies are private**: folder 0700, files 0600 on macOS and Linux. |
| R13 | **Two saves at once**: saves in one process follow one another (a lock in the store); each temporary file has its own name, so the file is always one whole version. |
| R14 | **Our own clean-up never offers a game whose linked folder we lost.** When the linked folder is no longer known, every game folder that exists in `native/pc` at that moment gets a mark, the file `kept`. A marked folder is never called left behind and never cleaned, in this run or a later one. Section 2a. |
| R15 | **Clean checks first.** Before anything in a left-behind folder is deleted, the whole of it is walked, links not followed: every folder in it can be listed and changed, and on macOS no file in it is locked. If not, nothing is deleted and the message says so. |

**Names.** Copies: `damaged/library-<unix seconds>.json` and `damaged/settings-<unix seconds>.json`; `-2`, `-3` when the name is taken; `library-newer-<unix seconds>.json` for a newer file. Temporary: `.library.json.<pid>-<n>.tmp`. Leftover temporary files of that exact pattern, older than one day, are removed at load.

**Log.** `logs/data.log`, emptied when over 256 KiB. A line holds the time, file name, kind (`damaged`, `newer`, `unreadable`, `not saved`), counts, the copy's name, and the system's error kind. **Never the parser's message, a key or a value**: a parser message can quote the content, and the settings hold a password.

**Limits, stated.**
- Two vuretro processes on one data folder: the file stays whole, but the last save wins and the other's change is lost. As today. Only a single-instance guard cures it (new dependency, an ADR); section 7.
- A file cut off in the middle is not repaired: R3 and R4 apply. The copy can be repaired by hand.
- These files have no version number, so a newer one is known only by its unknown fields. A later change of shape must bring a version number, with an ADR.
- Keys that occur twice: the last one wins, as today.

## 2a. The protection of game folders (R14, Q-01)

**The path, read again and confirmed.** `scan_all` adds the linked folder only when `rom_dir` is set (`service.rs:672`). `library_windows_games` returns "unknown" only when a folder is named but absent (`:688-691`); with no folder named it returns a list that looks complete. `storage::report` then calls each unlisted folder left behind (`storage.rs:78-86`), and `clean_leftover` deletes it with its saves (`storage.rs:220`). Any disc image or `.pcgame` in the linked folder is such a game.

**When the marks are set:** by `JsonStore` at the load already, because a restored file is good and may never be saved; a try that failed is made again before the next save. By the restore, before it writes anything (below).

| Moment | Why |
|---|---|
| `settings.json` was damaged, could not be read, or is missing while game folders exist | the linked folder may have been in it |
| `settings.json` is from a newer version and has no linked folder that we can read (Q-08) | the newer version may keep it under another name. A newer file with a readable linked folder sets no marks |
| a backup is restored whose settings do not name for certain the same linked folder as the file on the disk (none if that file says for certain that no folder is linked) | the restored file is good, but the old link is gone |
| a save changes or removes the linked folder | the person unlinked a folder; they did not remove its games. Approved by the user (choice 5) |

**A restore, in this order** (`archive.rs`; `service.rs` does not change):
1. Read `settings.json` from the backup. If it cannot be read, nothing is restored.
2. Marks, if due. If one cannot be made, **nothing is restored** and the message says why.
3. All other files, as today.
4. `library.json`, then `settings.json` last, both by the safe write (R7).

So a restore that fails or is killed halfway leaves the old settings, which still name the link; and if it stops right after step 4, the marks are there.

**Order of a save:** copy, marks, write. If a mark cannot be made, the settings are not saved (R9), so the next start sees the same old file and tries again.

**A second check, for the run in which marking failed** (a full disk is just when a person opens Disk space). `native_installer.rs:425-437` hands `library_pc` to `storage.rs`; it passes "unknown" instead when:
- `settings.json` is missing, unreadable or damaged on disk, or newer without a readable linked folder; or
- the file names a linked folder that is not there, or that has **any** Windows game that is not in `library_pc`. The folder is scanned for this each time: one game below it proves nothing about the others (section 13, D3).

"Unknown" already means: nothing is left behind and nothing is cleaned (REQ-LO-03). So a person who never saved a setting is offered no leftovers until the first save; agreeing to install a Windows game is such a save.

**In `storage.rs`:** `report` and `clean_leftover` treat `kept` as they treat `installing`; `protect_all(paths)` sets the marks: real folders only, names that pass `is_game_id`.

**The marks are never removed by the app.** Seeing the game again would be the moment, but that makes a report write, and one wrong removal costs saves. The price: a folder that really was left behind before the event stays under "Windows games" with no Clean button, and takes room until the person deletes it by hand. "Remove from library" of a game deletes its folder, mark included, as today.

**The gap of a restore without marks is closed:** no marks, no restore.

**Not covered, for the backlog:** a linked folder or `roms/` that is there but cannot be listed (macOS refused access) scans as empty, and its games look removed. No settings are lost there; the cure is in `scan.rs` and `service.rs` (section 7, row 5).

## 3. Components and data flow (step 1)

| Part | What |
|---|---|
| `crates/library/src/adapters/safe_file.rs` (new, private) | `replace(path, bytes)` (R7, R11), `keep_copy(path, dir, now)` (R4, R10, R12), `sweep_tmp`. Knows nothing of the content |
| `crates/library/src/adapters/lenient.rs` (new, private) | `read<T: Serialize + DeserializeOwned + Default>(&Value) -> (Option<T>, Found)` (R2, R5); `Found { bad: usize, unknown: usize }` |
| `store.rs` | `read_json` and `write_json` go. `JsonStore` gains a `Mutex` with one state per file |
| `storage.rs` | the mark `kept`, `protect_all` (R14) |
| `native_installer.rs` | the second check of 2a, in its two storage methods |
| `adapters/mod.rs` | two `mod` lines |

Added after the first test (section 13): `archive.rs` (the restore) and the text of one message in `wine_installer.rs`.

Not touched: `ports.rs`, `service.rs`, `model.rs`, `src-tauri`, the page, `Cargo.toml`. No new dependency.

```
load:  read bytes -> parse -> per part (lenient) -> anything not understood? copy -> state
save:  state? -> Clean: replace()
              -> CopyDue: copy, then replace(); no copy = no save
              -> settings, link not known or changed: marks, then replace(); no marks = no save
              -> Unreadable: fail, report
              -> not there at the load: still not there? replace(); there now: fail, report
              -> not loaded yet: load first to learn the state
```

**Lenient reading.** Try the strict read first. Only when it fails, start from `to_value(T::default())` and put in one field at a time; a field that breaks the read is tried again element by element if it is a list or a map, else it is dropped. Unknown fields are found by comparing the keys of the raw value with those of the value written back, nested ones included. This works for both types without naming a field.

**Every load sets the state anew**: `restore_backup` loads a second time in the same process (`service.rs:428`). A poisoned lock is taken over, never a panic.

**Stored format: unchanged.** An older app reads the new files, and the reverse. `damaged/` is outside a backup: `backup::ALLOWED` lists exact names.

## 4. Rulings

| Question | Ruling | Why |
|---|---|---|
| Level | **2** for the item (the backlog says 1; the PM records it) | Escalation conditions met: more than three sentences of criteria; a copy of `settings.json` is a second plain-text copy of a password; step 2 changes what the person sees. Kept lean: the BA turned R1 to R14 into the spec (`data-files.md`), this file is the design |
| ADR, step 1 | **None** | No format, API or dependency changes. The folder, the log and the empty mark file are recorded in the DATA-DICTIONARY after the merge |
| ADR, step 2 | **A short one (ADR-014)**, for the user | A new command and event between app and page. It stays Proposed until the user decides |
| A build with step 1 only (Q-07) | **Merge yes; hand-over only with a sentence in its notes**: "If the disk is full or the data folder cannot be written, vuretro does not say so yet; see `logs/data.log`." The final build needs step 2 | A refused save is silent until then. Such a save would mostly fail today too, also in silence, and could empty the file |
| Must the person see a message? | **Yes, in two cases**: a damaged file at start, and a save that failed | Otherwise they see favorites or settings gone with no reason, or lose changes at closing with no warning. A log alone does not meet 1.2, "a failed write is reported" |

**What step 1 closes.** 1.3 fully. 1.2 except for the report, which until step 2 is only in the log.

### Words proposed to the Designer (step 2)
The app speaks English. "Show folder" opens `damaged/`.

| When | Text |
|---|---|
| Library, part | **Some of your library information was damaged.** Play time, favorites or names may be missing for {n} games. Your games and saves are not affected. A copy of the damaged file was kept. [Show folder] |
| Library, whole | **Your library information could not be read.** Play time, favorites, names and collections start again from empty. Your games and saves are not affected. A copy of the damaged file was kept. [Show folder] |
| Settings, part or whole | **Your settings file was damaged.** Some settings are back to their standard values. If you had linked a folder, link it again to see its games. Your games and saves are not affected. A copy of the damaged file was kept. [Show folder] |
| A file cannot be opened | **vuretro cannot open its {library / settings} file.** The file was left as it is. Changes you make now will not be kept. Close vuretro, make sure your account can open the file, then start vuretro again. [Show folder: the data folder] |
| A save failed | **Your last changes are not saved yet.** {The disk is full. Free some space. / vuretro could not write to its data folder.} vuretro tries again at your next change. Until then, closing it can lose them. |

"A copy was kept" shows only when it is true. The start notice shows only when this start made a new copy, or could make none: that is "once per damaged file" (16f) with nothing more to store. The save notice shows once, until a save works again.

### Step 2
Designed in section 14. Rejected: `Store::save_*` returning `Result` (ADR-014, option C).

## 5. Budget and platforms

Measured on this Mac (APFS, idle, a Python stand-in with made-up data, 60 saves each):

| File | Plain write, today | Temporary + rename | The same with full sync (R7) |
|---|---|---|---|
| 200 games, 49 KiB | 0.08 ms median | 0.20 ms | 4.1 ms median, 13.6 ms p95, 17 ms max |
| 2,000 games, 493 KiB | 0.13 ms | 0.20 ms | 4.0 ms median, 6.0 ms p95, 7 ms max |

- **Budget:** a save of 2,000 entries at most 20 ms p95; a clean load of 2,000 at most 30 ms; a damaged one at most 200 ms. Timed by an `#[ignore]` test in a release build; numbers in the handoff, no assertion on time in normal runs.
- **Known cost:** an import saves once per new game (`stamp_added`, `service.rs:1362`), so 1,000 games take about 4 s longer in all (1,000 times the median, not measured). Accepted: saving once per import belongs in `service.rs`; section 7.
- **macOS, Linux:** a rename replaces the file in one step. The folder itself is not synced: after a power cut the old whole file may be back, never half a file.
- **Windows:** `std::fs::rename` replaces too, but fails while another program holds the file (a virus scanner). Then R8 and R9 apply. Mode bits and R12 do not apply there. Not run on Windows.

## 6. Tests

Temporary folders and made-up data only. No app, no Wine. All in `vuretro-library`, all can run in CI.

| # | Test | Rule |
|---|---|---|
| T1 | Three entries, one without `play_secs`: all three load, no copy, no log line | R1 |
| T2 | Three entries, one with `"play_secs":"x"`: two whole, the third keeps favorite, tags and name; one copy, byte for byte. **Red today** | R2, R4 |
| T3 | Entries `null`, `5`, `[]`, `{"foo":1}` beside a good one: only the good one loads; copy | R2 |
| T4 | Settings with one bad program, one bad core, a login without password: the rest stays | R2 |
| T5 | Not JSON, empty file, `[]`, a file cut in the middle: defaults and a copy | R3, R4 |
| T6 | One invalid byte in one name: the other entries load; copy | R3 |
| T7 | Load a damaged file, save, load: the new content is there and the copy still equals the damaged file. **Red today** | R4 |
| T8 | `damaged` is a file, so no copy can be made: the save fails and the original is byte for byte the same; with the obstacle gone the next save works | R4, R8 |
| T9 | Unknown field, top level and inside a program: loads, kind `newer`, copy | R5 |
| T10 | `library.json` is a folder (all systems) and mode 000 (unix, skipped as root): load gives defaults, save fails, nothing changes | R6 |
| T11 | The writer stops halfway with "disk full" (a write function passed to the inner function): old file unchanged, no temporary file, reported; the next save works | R7, R8, R9 |
| T12 | Rename fails (target is a non-empty folder): temporary file gone, error returned | R7 |
| T13 | Seven different damaged files: 5 copies, the oldest among them; the same file loaded twice: one copy; two in one second: two names | R10 |
| T14 | Unix: mode 0600 and 0640 kept; 0444 not replaced; link followed and still a link; dead link fails; copy 0600 in a 0700 folder | R11, R12 |
| T15 | Two stores on one folder, 4 threads, 50 saves each, while another thread reads: each read is one whole version; no temporary file left | R13 |
| T16 | Damaged settings with the made-up password `s3cret-made-up` and a bad value beside it: neither the password nor any key is in `data.log` | log |
| T17 | A leftover temporary file older than a day goes; a fresh one and `library.json.bak` stay | names |
| T18 | Save without a load on a damaged file: copied first | R4 |
| T19 | Load, replace the file by a good one (as a restore does), load, save: state is clean, no second copy | state |
| T20 | A backup made with `damaged/` present does not hold it | backup |

**The BA's N1 to N11: all accepted, none rejected.** N10 and N11 move to step 1.

| # | Test | Run | Rule |
|---|---|---|---|
| N1 | No file at all, no game folders: no `damaged/`, no log line | E2 | R1 |
| N2 | Change A fails to save, change B saves: both are in the file | E1 | R8 |
| N3 | A log over 256 KiB: only the new line is left | E1 | log |
| N4, N5, N6, N8 | Notices: part or whole; "copy kept" only when true; none for `newer`; cannot open. Each on the backend status and on the page | E4, E5 | R9 |
| N7 | Second load of the same damaged file: no notice; when no copy could be made: a notice again | E4 | R9, R10 |
| N9 | One notice for many failed saves; cleared by a good one; a new one later | E4, E5 | R9 |
| N10 | Settings damaged, and settings that cannot be opened: nothing left behind, cleaning refused. **Red today** | E3 | R14 |
| N11 | As N10, then a settings save and a new store: still nothing, and the saves file in the folder is there. **Red today** | E3 | R14 |
| N12 | Settings file missing, two game folders: both marked; an `.arc-1` folder, a link and a plain file are not | E3 | R14 |
| N13 | A mark cannot be made (`kept` cannot be created: folder mode 0555, unix): settings not saved, the old file unchanged, reported; the report says unknown | E3 | R14, R4 |
| N14 | Linked folder changed, removed, and replaced by a restore: marked before the write; the same link saved again: no marks | E3 | R14 |
| N15 | File names a linked folder with a Windows game that is not in `library_pc`: unknown. With no Windows games in it: a real leftover is still offered | E3 | R14 |
| N16 | Healthy settings, a game folder no game uses: still offered and cleaned as today | E3 | REQ-LO-01 |
| N17 | Six newer and two damaged files: 5 newer copies, both damaged ones there | E2 | R10 |
| N18 | `{}` loads with defaults, no copy; a file with a byte-order mark loads whole, no copy | E2 | R1, R3 |
| N19 | A save failed, the cause is gone, `retry()`: the change is in the file; nothing pending: no write | E4 | R8 |

| N20 | A marked game folder with a saves file: "Remove from library" (`remove_pc_game`) deletes the folder, mark included; another marked folder stays | E3 | R14 (19h) |
| N21 | The last `retry()` fails: it returns, once, with no wait and no panic, and the quit step still says "go on". Real closing is checked by the Tester in V2 | E4 | R8 (20c) |
| N22 | Newer settings without a readable linked folder: marked, and unknown until saved. Newer with a linked folder: no marks | E3 | R14 (Q-08) |

**After the first test (run E3b), all seen red first:**

| # | Test | Where | Rule |
|---|---|---|---|
| N23 | Unix: `library.json`, then `settings.json`, is a link to a file that is away at the load and back at the save: the file is byte for byte the same, one line `unreadable, NotFound` at the load, one `not saved`; after a new load saving works | `data_files.rs` | R6 |
| N24 | No file at the load, one there at the save: unchanged, `not saved, AlreadyExists`; the file gone again: the save works. Also when a first save had failed in between (writer that fails) | `data_files.rs`; the last part in `store.rs` | R6 |
| N25 | A backup without the link and with a damaged entry: the restore fails, `settings.json` and `library.json` are byte for byte the old ones, and after a new start nothing is offered. The same with the entry `settings.json` damaged: no file changed at all | `kept_games.rs` | R14 |
| N26 | A backup without the link and a mark that cannot be made: the restore is refused and no file changed. With the same link it works | `kept_games.rs` | R14 |
| N27 | No mark can be made, then the folder `sub` inside the linked one is linked: nothing is offered, Clean is refused | `kept_games.rs` | 2a |
| N28 | Unix: a left-behind folder with a save and, deeper, a folder of mode 0555; on macOS also a locked file: Clean is refused and every file is there. Unlocked: cleaned | `storage.rs` | R15 |
| N29 | A game folder with no entry in the library: installing a game of that name is refused with the new text, and the folder is unchanged | `wine_installer.rs` | D4 |

The existing tests of `store.rs`, `storage.rs` and `archive.rs` stay green unchanged. **Real machine:** none for step 1. A real full disk and a power cut are not tried; T11 stands for the first.

## 7. Other files saved the same way (listed, not in this item)

| File | Where | On a bad file | A failed write |
|---|---|---|---|
| **Game saves: battery save** | `crates/runner/src/core.rs:245` | the game starts without it | reported by the runner |
| **Save states** | `crates/runner/src/files.rs:14` | the state does not load | reported by the runner |
| `config/game.json` | `crates/settings/src/lib.rs:113,127` | defaults, then overwritten | returned. Written by two processes: the app and the runner (`session.rs:618`) |
| `config/overrides.json` | `crates/settings/src/scoped.rs:181,202` | defaults, then overwritten | returned |
| controls: general, per system, per game | `crates/controls/src/lib.rs:250,263` | defaults, then overwritten | returned |
| macros | `crates/controls/src/macros.rs:260,273` | defaults, then overwritten | returned |
| `config/pad_names.json` | `crates/controls/src/padnames.rs:46,61` | defaults, then overwritten | returned |
| cheats, core options, art | `store.rs:159,184,124` | empty or no picture | returned |
| DAT and BIOS imports | `catalog.rs:101`, `bios.rs:102` | the person's source file still exists | returned |
| restoring a backup, all but the two files of this item | `archive.rs:153` | a safety zip is made first | returned |

Already safe (temporary, then rename): `pc_profile.rs`, the program icons, Steam's `state.json`, cores.

**Proposed new backlog rows (the PM logs them; the user decides):**
1. The runner's battery saves and save states written safely. The most valuable data of the list, small work: about 2 runs.
2. The five `config/` files, by the same rule. `safe_file.rs` would move to a crate that `controls` and `settings` can use.
3. A single-instance guard (new dependency, ADR).
4. An import saves the library once, not once per game.
5. A linked folder or `roms/` that is there but cannot be listed counts as "library unknown" (2a). **It can cost saves**, by the same click.

## 8. Risks

| Risk | Answer |
|---|---|
| Password in `damaged/settings-*.json` | R12, outside backups, never logged. **SEC-AUDIT-1.1 must also clean these copies**, and must still know the old password field, or R5 would copy it as "unknown" |
| E1 merged without E2 would replace a file it could not read | One branch, one merge for E1, E2 and E3 |
| Lenient reading hides a programming mistake in a type | Counted in `data.log`; the round-trip tests stay strict |
| The person deletes `damaged/` | Harmless: made again when needed. The marks of R14 are not in it |
| Marks keep a real leftover from being offered | Accepted: room on the disk against saves |

## 9. The split

| Run | Role | Work | Minutes |
|---|---|---|---|
| S0 | BA | Spec `data-files.md`: done. S0b, section 12 and the exception in REQ-LO-01: done | 0 |
| E1 | Engineer | Short plan. T11, T12, T14, T15, T17, N2, N3 red, then `safe_file.rs`, saving through it, `data.log` | 45 |
| E2 | Engineer | T1 to T10, T13, T16, T18 to T20, N1, N17, N18 red, then `lenient.rs`, copies, states; timing | 45 |
| E3 | Engineer | N10 to N16, N20, N22 (N10, N11, N14, N22 red first), then the marks and the second check; handoff | 45 |
| **E3b** | Engineer | After the FAIL of V1: N23 to N29 red, then the fixes of section 13; handoff r2 | 45 |
| V1b | Tester | r2: N23 to N29, `data_files`, `kept_games`, the scoped checks | 25 |
| V1 | Tester | fmt; clippy and tests of `vuretro-library`; build and tests of its dependent `src-tauri`; two or three rules broken on purpose, R14 among them | 45 |
| C1 | TA | Conformance; DATA-DICTIONARY 1 to 3, Q-2, Q-4; TROUBLESHOOTING lines for its owner | 20 |
| | | **Step 2: section 14.7** | |

**E1 could start at once**, then E2 and E3. E3 is not split and has no switch: the user has decided choice 5. E1, E2 and E3 share one branch and one merge. If E2 does not fit, `lenient.rs` with T1 to T4, T6 and T9 is its own run.

Step 1 changes `store.rs`, `storage.rs`, `native_installer.rs`, `adapters/mod.rs` and two new files. None is in the file list of STEAM-STARTING-1, DEF-034 or PC-HANDOFF-1 (PM plan, section 2). WIZ-ARCHIVE 3b (wave 4) also changes `native_installer.rs`, in other places; it is rebased later anyway.

## 10. Choices

**Choice 5 is approved by the user**, in chat, 2026-12-28: "Thôi mời dọn", to the question "Khi bạn bỏ liên kết thư mục game, app thôi mời dọn game Windows trong đó chứ?". They were told: the clean-up button can then not lose saves; folders that really were left behind at that time must be deleted by hand; "Remove from library" still deletes a game. This changes their decision of 2026-12-07 (Q2 = a, REQ-LO-01). For an unlinked folder that holds. For every case it is too strong: the gap named at the end of 2a stays open (a folder that cannot be listed: SCAN-UNREADABLE-1); the one of a restore is closed since E3b. The other five are taken on recommendation, for the user's final review.

| # | Choice | Taken | The other way |
|---|---|---|---|
| 1 | Tell the person when a file was damaged or a save failed | Yes, both (step 2, with ADR-014) | Only the log file; 1.2 stays half open |
| 2 | Damaged copies to keep | 5 per file, the oldest always | All, for ever |
| 3 | Copies of files from a newer version | Counted apart, also 5 | In the same 5: a damaged copy can be pushed out |
| 4 | Folders marked `kept` | Never offered for cleaning again; some room may stay taken | Unmark when the game is seen again: more room, a little more risk |
| 5 | **The person unlinks or changes the linked folder themselves** | **Approved by the user.** Its Windows games are protected too | Not chosen: as today, Disk space offers them, saves included, as "left behind by a removed game" |
| 6 | Closing the app | One more try to save | Changes since the failed save are lost |

## 11. Not verified

- Nothing of vuretro was built or run; section 1 is read from the code.
- The timing is a Python stand-in on one idle Mac, not the Rust code.
- Windows and Linux behaviour, a real full disk, a power cut and a network folder were not tried.
- Whether any real library was ever damaged is unknown: the user's data folder was not opened, as instructed.
- Section 2a is read from the code; the offer to clean after lost settings was not reproduced. N10 and N11 must show it red.

## 12. Answers to the BA's questions

| Q | Answer |
|---|---|
| Q-01 | Confirmed. Protected across restarts by marks in the game folders, plus a second check; in step 1, run E3, without `service.rs` (2a). Differs from the BA's proposal: it does not end when a folder is linked again, because that may be another folder |
| Q-02 | Counted apart, 5 each (R10) |
| Q-03 | SEC-AUDIT-1.1 cleans the password from the copies, also when the login is removed (section 8) |
| Q-04 | Yes, one try at closing, in step 2: it needs `main.rs` (section 4) |
| Q-05 | Both sentences added to the proposed words; the Designer decides the final ones |
| Q-06 | `{}` is not damage and loads with defaults; the byte-order mark is skipped, no copy (R2, R3) |
| Q-07 | Step 1 may be merged alone; a build handed over with it needs the sentence of section 4; the final build needs step 2 |
| Q-08 | Yes, as the BA recommends: a newer settings file with no linked folder that we can read sets the marks (2a, N22). The only cost is that of every mark: a real leftover of that moment is no longer offered |

## 13. After the first test (FAIL, `2026-12-28-test-SEC-AUDIT-1.3-step1-r1.md`)

Each rule leans to keeping. Taken on recommendation, for the final review.

| Defect | Rule | Why this one |
|---|---|---|
| D1 | A file that was not loaded is never written over: not there at the load and there at the save = refuse (R6) | Copying it first and then writing would keep the bytes, but the app would show an empty library at every start. The price: the changes of this session are lost, and until step 2 only the log says so |
| D2 | Both: marks before the restore writes anything, and `settings.json` last and whole (2a). No `service.rs` | The order alone leaves a gap between the last file and the load; the marks alone leave a cut settings file |
| D3 | The second check asks for every Windows game of the linked folder (2a), and Clean checks before it deletes (R15) | Either one stops this case; R15 also covers every other locked folder. The price: one more scan of the linked folder when Disk space is opened |
| D4 | No freeing by itself. The message says where the folder is; a way to free it is an idea for the final review (section 14.8) | It may hold saves |
| D5 | Accepted, written in R3: a copy is kept | Reading around it needs a reader of our own |

**The message of D4**, when the folder is there and the entry is not: `The folder of an earlier game named "{name}" is still there and may hold its saves: native/pc/{id} in the data folder. Choose another name`. When the entry is there, today's text stays.

**How, where it is not obvious**
- D1: in `read_and_copy`, `NotFound` becomes `Unreadable(AlreadyExists)` when `symlink_metadata` finds nothing (no log line, as R1 asks), else `Unreadable(NotFound)` with the line. `may_write_over` already does the rest. It must no longer set `Clean` for these two: `save_with` sets it after the write has worked.
- D2: `store.rs` gets one function for `archive.rs`: the bytes of the new settings in, marks made if due. The size limits stay for every entry. Compare the path from `restore_target` as a path, not as text.
- R15: `libc::access` on macOS (already a dependency there), the mode bits on other Unix systems; `st_flags` for locked files. Listing only on Windows. An access list that forbids only deleting is not seen: then the error says that a part may be gone.
- **SEC-AUDIT-1.1 (its run E3) also changes the restore**: it takes the password out of the bytes of step 1. It is built on this one.

**Still open after this:** a file that was loaded well and is then changed by another program is written over, as today (the last save wins).

**Conformance of E1 to E3:** conforms, by reading `store.rs`, `safe_file.rs` and the changes in `storage.rs` and `native_installer.rs`; `lenient.rs` was not read line by line. The four additions of the handoff (section 4) are accepted and written into R6, R9, R10 and 2a. D1 to D3 are faults of this design, not of the code: it did what was asked. Not a PASS.

## 14. Step 2: the notices, one more try at closing, and a link that was not saved

Written 2026-12-29 on main at 8640b5d; code read, nothing run. Contract: [ADR-014](../../02-architecture/adr/ADR-014-data-notices-in-one-status.md), Proposed. All choices here are on recommendation, for the final review. Nothing in this section changes a permission or a security rule, so there is no question for the user on that. **Revised 2026-12-29 after the build (C2, code at 3d42bfeb, read only): 14.10 has the rulings on what was built differently, and one change that is still to be made.**

### 14.1 Components

| Part | What |
|---|---|
| `crates/library/src/adapters/data_health.rs` (new) | the types of 14.4; `DataHealth`, a handle that can be cloned: `notices()`, `on_change(f)`, `retry_within(Duration)` |
| `store.rs` | paths and `Mutex<Files>` go into one `Arc` that `JsonStore` and `DataHealth` share; `JsonStore::health()`. `JsonStore` keeps a copy of the paths for its other files. `Files` gains what waits (`waiting_settings`, `waiting_library`) and `unsaved_link` |
| `storage.rs` | the file `.link-unsaved`: make, look, remove |
| `native_installer.rs` | `if_complete` is `None` while that file is there |
| `safe_file.rs` | `keep_copy` also says whether the copy is new |
| `src-tauri`: `state.rs`, `main.rs`, `commands/data.rs` (new), `commands/update.rs` | the handle in `Shell`, the command, the event, the last try |
| `ui`: `api.js`, `mock.js`, `lib/dataNotices.js` (new), one component, `App.svelte` | the page, after the Designer's screen spec |

`ports.rs`, `service.rs` and `Cargo.toml` stay as they are.

### 14.2 A link that was not saved (Q-09, REQ-DATA-21)

**Cause.** The file on the disk is healthy and names no folder, or the old one. At the next start nothing says that another folder was linked.

**Rule R16.** When the settings are not saved and the linked folder in memory is not the one the file names, vuretro leaves an empty file `native/pc/.link-unsaved`. While it is there, no folder is called left behind. The next start marks every game folder (R14) and then removes it.

It lies in `native/pc` because every new game folder is made there: where a game folder can be made, this file normally can be too. So a folder made after the failed save is covered without touching the code that makes it.

| Moment | What `store.rs` does, under its lock |
|---|---|
| A save of the settings fails; the link in memory is a folder and not `files.linked` | make the file (and `native/pc` if needed); remember the link in `unsaved_link`. If the file cannot be made: `protect_all` now, for the folders that are there; log once `link not noted, <kind>`; try again at every later save of either file and at closing |
| As above, but `unsaved_link` holds another folder | also `marks_due = true` |
| A save of the settings goes ahead | marks first, as today, and **also** when the file is there and `unsaved_link` is not the link being saved |
| It worked | remove the file. When the same link was saved after all, no marks were made: a real leftover is still offered (21c) |
| A load of the settings (start, restore) | the file is there: `marks_due = true`, marks, then remove it. Marks fail: it stays, and the next load or save tries again |

- If the file cannot be removed, that is not an error of the save: it stays, and nothing is offered. This leans to keeping.
- `is_game_id` refuses the name (it has a dot), and `report` and `protect_all` look at folders only.
- It holds nothing: no path, no name. It is not in a backup.

**Is REQ-DATA-21 kept in every case? No. These limits remain**, and the notice of a failed save is then the only guard:
1. This file could not be made (a full disk), room came back, a game folder was made, and vuretro was killed or crashed before any later save or the last try. A full disk alone is not enough: a new game folder cannot be made on it either.
2. A game folder of the new link was there already without a mark, and neither this file nor a mark could be made. Folders that lost their link since step 1 have a mark.
3. vuretro is killed between the failed save and the making of this file.
4. The person deletes `.link-unsaved` by hand.

Rejected: writing the link to a second settings file (two sources for one fact); marking all folders at every failed save (real leftovers would never be offered again after a passing fault); a mark at each place that makes a game folder (`wine_installer.rs` and `windows_pc.rs`, easy to forget one).

### 14.3 What waits, and the last try (R8)

- `pending` (in the code `waiting_settings` and `waiting_library`) holds the `Settings` or the library that the last failed save should have written. A save of that file that works, or a **load** of it, clears it. The load matters: after a restore, an old value must never be written over the restored file.
- **A save of one file that works tries the other one, if it waits.** Without this, "tries again at your next change" would be false for a setting followed by a favorite.
- Every try goes through the same steps as a save (`try_save`), so R4 to R7, R14 and R16 hold.
- The log has a line for each refused save that the app asked for. Our own new tries come with every change, so they add a line only when the cause is a new one.
- `retry_within(2 s)` works on its own thread and returns when done or when the time is up. It never panics and never waits longer: a network folder can hang. A write that is cut off leaves the old file whole (R7).
- **Where it is called.** Each way out passes at least one of these places:

| Place | For | Why there |
|---|---|---|
| `on_run_event`, `ExitRequested`, when the quit goes ahead (`Exit::Allow`) | the red button, Cmd+Q and Quit in the menu, a restart | after Steam was closed |
| `on_run_event`, `RunEvent::Exit` | **Quit in the Dock and logout send only `RunEvent::Exit`**, never `ExitRequested`; so does the end of a Windows session | the last moment that the app gets. The unpack question and closing Steam are skipped there (QUIT-DOCK-LOGOUT-1) |
| `commands/update.rs`, before `app.restart()` | an update on macOS and Linux | when tauri cannot send its events, a restart passes neither of the other two |
| `commands/update.rs`, `on_before_exit` of the updater (**not built yet, 14.10**) | an update on Windows | there the updater ends the process inside `download_and_install`; the three places above are never reached |

- **Once for each run** (`LastTry`, in `Shell`), for the first three: after each of them the app always ends. A second call while one is running waits for its end, so the whole wait stays at 2 s. The fourth place does not use it up: when Windows cannot open the installer (the person refuses its question), the app goes on, and the real closing must still try.
- With nothing waiting it writes nothing. Its result never changes the quit.
- **No deadlock:** the closing thread takes no lock of the store. The thread of the try does, and when a save holds the lock, or the page cannot be told, the closing goes on after 2 s.
- Not covered: a forced quit and a crash, also while Steam is being closed; a signal that ends the process, as a logout on Linux may send (not checked).

### 14.4 The contract

Command `data_notices` and event `data-notice` carry the same thing, always whole:

```
{ seq: number,
  start: [ { id: number, file: "library" | "settings",
             kind: "part" | "whole" | "unreadable" | "away",
             games: number | null,      // library, part: entries with something lost,
                                       // one with an invalid byte in it included
             copied: boolean,           // a copy exists
             show: string | null } ],   // the copy, or the file that cannot be opened; null when not there
  unsaved: [ { id: number, file: "library" | "settings",   // at most one per file; empty: all is saved
               tries: number,             // failed saves of this file in this run; never goes back
               why: "diskFull" | "cannotWrite" | "unreadable" | "away" | "appeared" | "notMarked" } ] }
```

- The page subscribes first, then asks, and keeps the highest `seq`. Closing a notice is by `id`, in the page's memory only.
- `id` is a number, given once in a run, for `start` and `unsaved` together. It means nothing after a restart.
- There is one listener: a second `on_change` replaces the first. The page is the only one to be told; every window gets the event. The listener runs outside both locks. A load before `watch` tells nobody, which is right: the page asks when it is ready.
- An event goes out only when the content changed. 100 failed saves give 100 events with the same `id` and a growing `tries`, so the page still shows one notice (18b). `f` is called after the lock of the store is released; it only emits and must not call `App`, whose settings lock may be held.
- `start`: one entry per file, set by each load. `part` and `whole` only when this load made a **new** copy, or could make none (16f). `newer`: no entry (16e). `unreadable`: at every start while it lasts.
- `unsaved`: one entry for each file that waits in `pending`, each with its own cause: one cause for both would hide a full disk for the library behind settings that cannot be opened. A new `id` when it begins again after a save that worked (18c), or when `why` changes.
- `tries` counts only saves that the app asked for, not our own new tries of a waiting file (14.3). The page needs it to know that a save was refused **after** a notice was closed: `id` and `why` stay the same then.
- `copied` and `show` follow the present: when a later try makes the copy, `copied` becomes true and an event goes out, with the same `id`, also when the write after it fails. A save that works removes an `unreadable` or `away` entry of that file: it is no longer true.
- "Show folder" uses today's `reveal_path` with `show`: the Finder opens `damaged/` with the copy selected. No new command.

| `why` | From |
|---|---|
| `diskFull` | `StorageFull` or a full quota, at any stage |
| `notMarked` | the marks (R14) failed for another reason; settings only |
| `unreadable`, `away` | the file could not be read at the load; or it is a link that leads nowhere |
| `appeared` | the file was not there at the load and is there now (R6) |
| `cannotWrite` | everything else, a copy that could not be made included |

### 14.5 States that need a text (for the Designer)

| # | State | The proposed words |
|---|---|---|
| 1 to 3 | library `part`, library `whole`, settings `part` or `whole` | section 4 |
| 4 | the same with `copied: false` | without the copy sentence and without the button; the file stays as it is until a copy can be made |
| 5 | `unreadable`, per file | section 4 |
| 6 | `away`, per file: the file is a link to a place that is not there, for example a drive that is not connected | new: connect it, then start vuretro again |
| 7 | unsaved, `diskFull` | section 4 |
| 8 | unsaved, `cannotWrite` | section 4 |
| 9 | unsaved, `appeared`: a file of that name came after the start; it was left as it is | new: changes of this run are not kept; start vuretro again to use that file |
| 10 | unsaved, `notMarked`: settings not saved because the game folders in `native/pc` cannot be changed | new |
| 11 | `unsaved` has an entry for the settings and the person may just have linked a folder | whether one more sentence is wanted: link it again after a restart |
| 12 | saved again after a notice | whether the notice just goes, or says it |

Rules for the page:
- `diskFull`, `cannotWrite` and `notMarked` say that closing "**can** lose" the changes, because of the last try. `appeared`, `unreadable` and `away` say that changes "are not kept" and what to do: the last try is refused too, unless that file is gone by then.
- One file has one notice at a time. While the notice of state 5 or 6 is open, `unsaved` for the same file stays hidden. When it is closed, the page remembers the last `tries` it saw for that file (0 when it saw none); the entry is shown once `tries` is higher, and closing it by `id` ends it (18a, "told once"). The other file is told at any time.

### 14.6 Failure cases and tests

Temporary folders and made-up data; all can run in CI except V2. "Red" means red on 8640b5d.

| # | Test | Where | Rule |
|---|---|---|---|
| N30 | `settings.json` read-only and healthy, no link: link a folder with a game that has a game folder; new store: not offered, Clean refused, the save is there. **Red** | `kept_games.rs` | 21a |
| N31 | As N30, the game folder is made after the failed save. **Red** | same | 21a |
| N32 | As N30 for a change from folder A to B, twice: (a) B's game folder was there before the change: a guard, green on 8640b5d too, because step 1 marks all folders before it tries to save a changed link (R14); (b) it is made after the change. **Red** for (b) only | same | 21a |
| N33 | After N30 the file can be written, another setting is saved, a third start: still not offered | same | 21b |
| N34 | The first save fails, the next one with the same link works: no `.link-unsaved`, no marks, a real leftover is offered and cleaned | same | 21c |
| N35 | Link B fails, link C is saved, or the link is removed again (saved, and not saved): B's folder is never offered | same | R16 |
| N36 | `.link-unsaved` cannot be made (`native/pc` mode 0555, unix): the folders there are marked, one log line; made at the next save of the library once it can be | same | R16 |
| N37 | At a load the marks fail: `.link-unsaved` stays, nothing is offered; the next load marks and removes it. A restore while it is there: marked | same | R16 |
| N4 to N8 | the start entries, as in section 6; also `away`, and `games` counts entries, not fields. No copy at the load, a later save makes it: `copied` true, `show` set, same `id`, one event. An `unreadable` entry goes when a save works | `data_health` tests; page | 16, 17 |
| N9 | 100 failed saves: one entry, same `id`, `tries` 100; a good save: no entry; a new failure (`tries` 101) or another `why`: new `id`. Each `why` once. Settings that cannot be opened, then a full disk for the library: two entries, each with its cause; the library is saved: only the settings' entry stays, its `tries` unchanged | same | 18 |
| N19 | Pending written by `retry_within`; nothing waiting: the file is not touched | `data_health` tests | 20a, 20b |
| N21 | The last try fails, or the lock is held by another thread: returns within the time, no panic | same | 20c |
| N38 | The settings fail, the cause goes, a library save: both files are written | same | R8 |
| N39 | A save fails, a restore loads new files, `retry_within`: the restored files are unchanged | same | R8 |
| N43 | A save of the settings fails, a restore loads new files, then a save of the library works: `settings.json` is byte for byte the restored one | same | R8 (20e) |
| N44 | Every way out has the last try: the arms of `Exit::Allow` and `RunEvent::Exit`, before `app.restart()`, and (**to be added**) in `on_before_exit`, there without `LastTry` and with `cleanup_before_exit` after it. Reads the source | `commands/data.rs` | 20a |
| N40 | The callback may call `notices()` without blocking | same | 14.4 |
| N41 | One JSON example, read by a Rust test and a page test | `commands/data.rs`, `ui/src/lib/dataNotices.contract.json` | ADR-014 |
| N42 | Page: an older `seq` is dropped; closing by `id`; the one-notice rule: refused while the start notice is open, nothing; after it is closed, nothing until the next refused save, then once; the library is told meanwhile; `App.svelte` subscribes before it asks | `dataNotices.test.js` | 14.4, 14.5 |

**By the Tester in the real app (V2), with a made-up data folder, never the user's:** closing by the menu, by the window, by Quit in the Dock, and with Steam running if the machine allows it; a small full disk image (check that it is attached first, r2 report section 7). Not covered by any test: a hanging network folder, Windows, an update's restart, a logout.

**Budget:** nothing new on a save that works, apart from one look for `.link-unsaved` when a link waits; `if_complete` gets one file look. The last try takes at most 2 s, and only when something waits. The copy in memory is about as large as the file (0.5 MB for 2,000 games).

### 14.7 Slices

| Run | Role | Work | Min |
|---|---|---|---|
| E4 | Engineer | R16: N30 to N37. `store.rs`, `storage.rs`, `native_installer.rs`. **Needs neither ADR-014 nor the Designer; can start now, and can be merged alone** | 45 |
| E5 | Engineer | `data_health.rs`, `pending`, the last try: N4 to N9 (backend), N19, N21, N38 to N40, N43 | 45 |
| E6 | Engineer | `src-tauri`: handle, command, event, the two places of the last try, N41; mock data | 30 |
| D1 | Designer | on its own branch, at the same time | |
| E7 | Engineer | the page: N42, N4 to N9 on the page; handoff | 40 |
| V2 | Tester | scoped checks of `vuretro-library`, `src-tauri` and the page; rules broken on purpose, R16 and the clearing of `pending` among them; the real app | 45 |
| C2 | TA | conformance; DATA-DICTIONARY (`.link-unsaved`), INTERFACE-SPEC, SAD | 20 |

One after the other: E4, E5, E6, E7. E5 to E7 build on ADR-014 while it is Proposed; as for ADR-017, the PM decides whether to build before the user's word. SEC-AUDIT-1.1 changes `store.rs` and `main.rs` too and comes after. WIZ-ARCHIVE and WIZ-ARCHIVE-CRASH also change `native_installer.rs`: one at a time, and their Clean must go through `if_complete` too.

### 14.8 For the final review

| # | Choice | Taken | The other way |
|---|---|---|---|
| 1 | ADR-014 | option A | the ADR's table |
| 2 | A link that was not saved | games kept (R16); a real leftover of that moment may need deleting by hand | offered as today; one wrong click can cost saves |
| 3 | The limits of 14.2 | accepted | none known without a second store |
| 4 | The last try | at most 2 s | longer: the quit can seem stuck |
| 5 | **Idea, not designed: a way in the app to free a kept folder** and its name (D4) | left out | a button that asks by name before it deletes; it deletes saves, so the user must want it first |

### 14.9 For the BA (the TA does not change the spec)
- **Q-09, answered:** REQ-DATA-21 is kept by R16, also for a game folder made after the failed save, except in the four cases of 14.2, which belong in "Limits". It is no longer a hypothesis without limits.
- Tests: 21a = N30 to N32, N36; 21b = N33, N35, N37; 21c = N16, N34.
- 16f, "a copy was kept", means a new copy at that start. 20e = N39 (at closing) and N43 (at the next change). 18a holds without the exception; for `appeared`, `unreadable` and `away` its words are "are not kept", not "can lose".

### 14.10 What was built differently (C2, 2026-12-29)

Read at 3d42bfeb with the sources of tauri 2.12.6, tao 0.37.2 and tauri-plugin-updater 2.14.1; nothing was run.

| # | Built | Ruling |
|---|---|---|
| 1 | `JsonStore` keeps its own `paths` | accepted: they never change, and the lock and the state are still shared |
| 2 | Our own new tries are logged only for a new cause | accepted (14.3) |
| 3 | One listener | accepted (14.4) |
| 4 | `id` is a number | accepted (14.4) |
| 5 | An invalid byte makes its library entry count as damaged | accepted: the text did lose something. An entry that already had the replacement sign is then counted too; only the number in the notice is affected |
| 6 | The last try also at `RunEvent::Exit`, and once for each run | accepted for macOS and Linux. **To change for an update on Windows** |

**The change.** On Windows `download_and_install` starts the installer and calls `std::process::exit(0)` itself, so the line before `app.restart()` is never reached and changes that wait are lost without a last try. In `install_update`, build the updater with `app.updater_builder().on_before_exit(...)`. The closure calls `retry_within` with the same 2 s directly, not through `LastTry`, and then `app.cleanup_before_exit()`, because it replaces the plugin's own closure, which does that. The call before `app.restart()` stays. N44 is extended. It cannot be tried on this Mac. Backlog: UPDATE-WIN-LASTTRY-1.

**SEC-AUDIT-1.1 changes the same files later. It must keep:**
- the one lock and one state (`DataFiles`) behind `JsonStore` and `DataHealth`; every load and save of the two files through `with_files`, and the listener called after the lock is released;
- that a load clears what waits, and that marks and note (R14, R16) come before a write; a new way of writing goes inside `write_over`, not beside it;
- the four places of the last try, its 2 s, and N41 and N44. A new way out of the app needs the last try too.
