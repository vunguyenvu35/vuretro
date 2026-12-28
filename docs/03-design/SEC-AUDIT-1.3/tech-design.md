---
id: TD-SEC-AUDIT-1.3
status: review
date: 2026-12-28
author-role: ta
sources: docs/04-wbs/backlog.md (SEC-AUDIT-1.3, 1.2, 1.1); docs/06-governance/reports/pm/2026-12-28-plan-option-a.md (section 3); docs/02-architecture/DATA-DICTIONARY.md (sections 2, 3, Q-2, Q-4); code of main at 9622034, read only (store.rs, service.rs, ports.rs, model.rs, archive.rs, storage.rs, files.rs, session.rs)
links: docs/04-wbs/context/SEC-AUDIT-1.3.md; docs/02-architecture/ARCHITECTURE.md (section 7); docs/02-architecture/SECURITY-PRIVACY.md (section 7)
---
Role: ta

# Tech design: SEC-AUDIT-1.3 with 1.2, no data lost through a damaged file or a half-finished save

Covers `settings.json` and `library.json` only. Step 1 is the safe reading and saving, inside the storage adapter. Step 2 is the message to the person, and waits for the user's word.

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
- **Lost settings can make Windows games look left behind.** Without `rom_dir`, `library_windows_games` (`service.rs:686`) returns the list without the linked folder's games. Disk space may then offer their folders, with their saves, for cleaning (`storage.rs:78-86`). It needs the person's click. Step 1 makes it rarer (R2); only step 2 closes it (R14).

## 2. The rule

| # | Rule |
|---|---|
| R1 | **A missing file** gives the defaults. A missing field takes its default. Neither is damage: no copy, no notice. |
| R2 | **A bad part does not take the rest with it.** An entry with a wrong value keeps every field that can be read; only the bad field takes its default. In a list or map (tags, cores, added programs), only the bad element goes. An entry that is not an object, or holds no field we know, is not loaded. |
| R3 | **A file that is not JSON at all**, or whose top level is not an object, gives the defaults. An invalid byte inside a text is replaced, and the rest is read (counts as damage). |
| R4 | **Copy first.** If anything in the file was not understood, the file is copied byte for byte to `<data>/damaged/` when it is loaded. If that fails, it is tried again before the next save, and **without a copy nothing is written over the file**. |
| R5 | **A file from a newer version**: unknown fields are ignored as today, but count as "not understood", so R4 keeps a copy before they are dropped. It is logged as `newer`, not as damage, and never shown to the person. |
| R6 | **A file that is there but cannot be read** (permission, disk error) is left alone: until a load succeeds or the file is gone, every save of it fails and is reported. |
| R7 | **A save is whole or not at all**: write a temporary file in the same folder, `sync_all`, rename. On any error the old file is untouched and the temporary file is removed. |
| R8 | **The next save tries again** by itself. What was changed stays in memory until the app closes. |
| R9 | **A failed save is reported**: one line in `logs/data.log` and the state kept in the store (step 1); a message (step 2). |
| R10 | **At most 5 copies per file**: the oldest and the 4 newest. A file equal to its newest copy is not copied again. |
| R11 | **Permissions**: the new file keeps the mode of the old one. A file marked read-only is not replaced: the save fails and is reported. A link is followed, and the file it points to is replaced; a link that leads nowhere fails the save. |
| R12 | **Copies are private**: folder 0700, files 0600 on macOS and Linux. |
| R13 | **Two saves at once**: saves in one process follow one another (a lock in the store); each temporary file has its own name, so the file is always one whole version. |
| R14 | (step 2) While the settings of this run came from a damaged or unreadable file, no Windows game folder is called left behind. |

**Names.** Copies: `damaged/library-<unix seconds>.json` and `damaged/settings-<unix seconds>.json`; `-2`, `-3` when the name is taken. Temporary: `.library.json.<pid>-<n>.tmp`. Leftover temporary files of that exact pattern, older than one day, are removed at load.

**Log.** `logs/data.log`, emptied when over 256 KiB. A line holds the time, file name, kind (`damaged`, `newer`, `unreadable`, `not saved`), counts, the copy's name, and the system's error kind. **Never the parser's message, a key or a value**: a parser message can quote the content, and the settings hold a password.

**Limits, stated.**
- Two vuretro processes on one data folder: the file stays whole, but the last save wins and the other's change is lost. As today. Only a single-instance guard cures it (new dependency, an ADR); section 7.
- A file cut off in the middle is not repaired: R3 and R4 apply. The copy can be repaired by hand.
- These files have no version number, so a newer one is known only by its unknown fields. A later change of shape must bring a version number, with an ADR.
- Keys that occur twice: the last one wins, as today.

## 3. Components and data flow (step 1)

| Part | What |
|---|---|
| `crates/library/src/adapters/safe_file.rs` (new, private) | `replace(path, bytes)` (R7, R11), `keep_copy(path, dir, now)` (R4, R10, R12), `sweep_tmp`. Knows nothing of the content |
| `crates/library/src/adapters/lenient.rs` (new, private) | `read<T: Serialize + DeserializeOwned + Default>(&Value) -> (Option<T>, Found)` (R2, R5); `Found { bad: usize, unknown: usize }` |
| `store.rs` | `read_json` and `write_json` go. `JsonStore` gains a `Mutex` with one state per file |
| `adapters/mod.rs` | two `mod` lines |

Not touched: `ports.rs`, `service.rs`, `model.rs`, `src-tauri`, the page, `Cargo.toml`. No new dependency.

```
load:  read bytes -> parse -> per part (lenient) -> anything not understood? copy -> state
save:  state? -> Clean: replace()
              -> CopyDue: copy, then replace(); no copy = no save
              -> Unreadable: fail, report
              -> not loaded yet: load first to learn the state
```

**Lenient reading.** Try the strict read first. Only when it fails, start from `to_value(T::default())` and put in one field at a time; a field that breaks the read is tried again element by element if it is a list or a map, else it is dropped. Unknown fields are found by comparing the keys of the raw value with those of the value written back, nested ones included. This works for both types without naming a field.

**Every load sets the state anew**: `restore_backup` loads a second time in the same process (`service.rs:428`). A poisoned lock is taken over, never a panic.

**Stored format: unchanged.** An older app reads the new files, and the reverse. `damaged/` is outside a backup: `backup::ALLOWED` lists exact names.

## 4. Rulings

| Question | Ruling | Why |
|---|---|---|
| Level | **2** for the item (the backlog says 1; the PM records it) | Escalation conditions met: more than three sentences of criteria; a copy of `settings.json` is a second plain-text copy of a password; step 2 changes what the person sees. Kept lean: the BA turns R1 to R14 into the spec, this file is the design |
| ADR, step 1 | **None** | No format, API or dependency changes. The folder and the log are recorded in the DATA-DICTIONARY after the merge |
| ADR, step 2 | **A short one (ADR-014)**, for the user | A new command and event between app and page. Written only if the user wants the message |
| Must the person see a message? | **Yes, in two cases**: a damaged file at start, and a save that failed | Otherwise they see favorites or settings gone with no reason, or lose changes at closing with no warning. A log alone does not meet 1.2, "a failed write is reported" |

**What step 1 closes.** 1.3 fully. 1.2 except for the report, which until step 2 is only in the log.

### Words proposed to the Designer (step 2)
The app speaks English. "Show folder" opens `damaged/`.

| When | Text |
|---|---|
| Library, part | **Some of your library information was damaged.** Play time, favorites or names may be missing for {n} games. Your games and saves are not affected. A copy of the damaged file was kept. [Show folder] |
| Library, whole | **Your library information could not be read.** Play time, favorites, names and collections start again from empty. Your games and saves are not affected. A copy of the damaged file was kept. [Show folder] |
| Settings, part or whole | **Your settings file was damaged.** Some settings are back to their standard values. Your games and saves are not affected. A copy of the damaged file was kept. [Show folder] |
| A file cannot be opened | **vuretro cannot open its {library / settings} file.** The file was left as it is. Changes you make now will not be kept. |
| A save failed | **Your last changes are not saved yet.** {The disk is full. Free some space. / vuretro could not write to its data folder.} vuretro tries again at your next change. Until then, closing it loses them. |

"A copy was kept" shows only when it is true. The start notice shows once per damaged file, the save notice once until a save works again.

### Step 2, outline
`JsonStore::health()` returns a shared handle taken in `main.rs` before the store goes into `App`; command `data_notices` for the page at start; event `data-notice` when a save fails or works again. `ports.rs` stays as it is; R14 needs one check in `service.rs`. Touches `main.rs`, `state.rs`, a new command file, `App.svelte` and `mock.js`, so it goes after STEAM-STARTING-1, one writer at a time with PLAY-LOCK-01. Rejected: `Store::save_*` returning `Result`; about 25 call sites and several commands would change for the same message.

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

The existing tests of `store.rs` stay green unchanged. **Real machine:** none for step 1. A real full disk and a power cut are not tried; T11 stands for the first.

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
| restoring a backup | `archive.rs:153` | a safety zip is made first | returned |

Already safe (temporary, then rename): `pc_profile.rs`, the program icons, Steam's `state.json`, cores.

**Proposed new backlog rows (the PM logs them; the user decides):**
1. The runner's battery saves and save states written safely. The most valuable data of the list, small work: about 2 runs.
2. The five `config/` files, by the same rule. `safe_file.rs` would move to a crate that `controls` and `settings` can use.
3. A single-instance guard (new dependency, ADR).
4. An import saves the library once, not once per game.

## 8. Risks

| Risk | Answer |
|---|---|
| Password in `damaged/settings-*.json` | R12, outside backups, never logged. **SEC-AUDIT-1.1 must also clean these copies**, and must still know the old password field, or R5 would copy it as "unknown" |
| E1 merged without E2 would replace a file it could not read | One branch, one merge for both runs |
| Lenient reading hides a programming mistake in a type | Counted in `data.log`; the round-trip tests stay strict |
| The person deletes `damaged/` | Harmless: made again when needed |

## 9. The split

| Run | Role | Work | Minutes |
|---|---|---|---|
| S0 | BA | R1 to R13 as numbered requirements in `docs/01-business-analysis/spec/` | 20 |
| E1 | Engineer | Short plan. T11, T12, T14, T15, T17 red, then `safe_file.rs`, saving through it, `data.log` | 45 |
| E2 | Engineer | T1 to T10, T13, T16, T18 to T20 red, then `lenient.rs`, copies, states; timing; handoff | 45 |
| V1 | Tester | fmt; clippy and tests of `vuretro-library`; build and tests of its dependent `src-tauri`; two or three rules broken on purpose to see a test fail | 40 |
| C1 | TA | Conformance; DATA-DICTIONARY 1 to 3, Q-2, Q-4; TROUBLESHOOTING lines for its owner | 20 |
| | | **Step 2, only after the user's yes and STEAM-STARTING-1 merged** | |
| A1 | TA | ADR-014 for the user | 15 |
| D1 | Designer | Notices, words, mockup | 35 |
| E3 | Engineer | Handle, command, event, R14 | 45 |
| E4 | Engineer | The page and the mock | 40 |
| V2 | Tester | Step 2 | 40 |

If E2 does not fit, `lenient.rs` with T1 to T4, T6 and T9 is its own run; nothing is merged before both are done.

## 10. Choices for the user

| # | Choice | Options | Recommendation |
|---|---|---|---|
| 1 | Tell the person when a file was damaged or a save failed? | A: yes, both (step 2, about 3 hours of runs, a small ADR). B: only the log file (0 runs; 1.2 stays half open). C: only the failed save | **A**, after STEAM-STARTING-1. Step 1 does not wait for it |
| 2 | How many damaged copies to keep? | A: 5 per file, oldest always kept. B: all, for ever | **A**: the oldest usually holds the most, and passwords do not pile up |

## 11. Not verified

- Nothing of vuretro was built or run; section 1 is read from the code.
- The timing is a Python stand-in on one idle Mac, not the Rust code.
- Windows and Linux behaviour, a real full disk, a power cut and a network folder were not tried.
- Whether any real library was ever damaged is unknown: the user's data folder was not opened, as instructed.
