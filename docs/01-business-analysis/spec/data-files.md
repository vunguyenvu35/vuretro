---
id: SPEC-DATA-FILES
status: review (decided on recommendation 2026-12-28, for the final review; not approved by the user)
date: 2026-12-28
author-role: ba
sources: docs/04-wbs/backlog.md (SEC-AUDIT-1.3, SEC-AUDIT-1.2); docs/03-design/SEC-AUDIT-1.3/tech-design.md (rules R1 to R14, tests T1 to T20); docs/04-wbs/context/SEC-AUDIT-1.3.md; docs/06-governance/decisions/CD-046.md (option A, section 6); BA read of the code at 11e99ea, not run (store.rs, storage.rs, service.rs, model.rs, removal.js)
links: SEC-AUDIT-1.3, SEC-AUDIT-1.2, SEC-AUDIT-1.1 (docs/04-wbs/backlog.md); docs/03-design/SEC-AUDIT-1.3/tech-design.md; docs/06-governance/decisions/CD-046.md
---
# What the app remembers is not lost through a damaged file or a half-finished save

**Status.** The user has not approved this spec. On 2026-12-28 they told the team to go on until option A is done and to leave the review for the end: "Tự kiểm tra hoặc chạy cho tới khi hoàn thành đi. Xong tôi sẽ tổng duyệt" (CD-046, section 6). Two choices of the design (section 10) are taken here on the TA's recommendation, for the same final review:

| Choice | Taken |
|---|---|
| 1. Tell the person about a damaged file and a failed save | A: yes, both (part 2) |
| 2. Copies of damaged files to keep | A: 5 per file, the oldest always kept |

**Scope.** Two files: `library.json` and `settings.json`. Other files are listed in the design, section 7, and are not part of this item. Part 1 is step 1 of the design, part 2 is step 2.

**Sourcing.** "documentation" = a rule of the design (R1 to R14), decided on recommendation. "observation" = read in the code, not run. "hypothesis" = not confirmed, with a question ID. No restricted reference source was used.

## Problem (observation)
One wrong value in the library file makes the app start with an empty library file, and the next save writes that emptiness over the old file. The settings file behaves the same. A save that fails says nothing. Evidence: design, section 1.

## What the person keeps
| What happens | What the person keeps |
|---|---|
| One value is damaged | Everything else, and a copy of the damaged file |
| The whole file is damaged | A copy of the damaged file. The app starts from standard values |
| The file cannot be opened | The file, untouched |
| A save fails | The last good file. The new changes stay until the app closes |
| The app or the computer stops during a save | One whole version, the old or the new |

Games and saves are not in these two files. One indirect risk to saves is in REQ-DATA-19 and Q-01.

## Words
- **Library file**: `library.json`: play time, last played, favorites, names, collections, core per game, date added.
- **Settings file**: `settings.json`: linked folder, systems, cores, added programs, ScreenScraper login, switches.
- **Damaged**: a part of the file could not be understood.
- **Newer**: the only thing not understood is a field this version does not know.
- **Copy**: the file as it was, byte for byte, in the folder `damaged/` of the app's data folder.
- **Log**: `logs/data.log` in the same data folder.

## Part 1: safe save, safe reading with copies (step 1)
T1 to T20 are the tests of the design, section 6. "To add" is a test the design does not have yet; the list is in "Tests to add".

### REQ-DATA-01: A missing file or a missing value is normal (R1)
Source: documentation; SEC-AUDIT-1.3.

| ID | Criterion | Test |
|---|---|---|
| 01a | Given neither file exists, When the app loads, Then it uses standard values, and makes no copy and no log line | existing `settings_and_meta_round_trip_and_missing_files_give_defaults` (values); N1 to add (no copy, no log line) |
| 01b | Given one of three games has no play time in the file, When it loads, Then all three games keep their other values, and there is no copy and no log line | T1 |
| 01c | Given a file written by an older version, When it loads, Then its values are kept | existing `a_library_file_from_before_games_could_be_renamed_still_loads`, `a_library_file_from_before_the_date_added_still_loads_with_no_date` |

### REQ-DATA-02: A bad part does not take the rest with it (R2)
Source: documentation; SEC-AUDIT-1.3.

| ID | Criterion | Test |
|---|---|---|
| 02a | Given one of three games has a wrong play time, When the file loads, Then the other two are whole and the third keeps its favorite, collections and name | T2 |
| 02b | Given entries that are not a game record beside a good one, When the file loads, Then the good one loads, the others do not, and a copy is kept | T3 |
| 02c | Given settings with one bad program, one bad core and a login without a password, When they load, Then every other setting is kept | T4 |

### REQ-DATA-03: A file damaged as a whole does not stop the app (R3)
Source: documentation.

| ID | Criterion | Test |
|---|---|---|
| 03a | Given a file that is empty, cut in the middle, not JSON, or a list instead of a record, When it loads, Then the app uses standard values and a copy is kept | T5 |
| 03b | Given one invalid byte in one name, When the file loads, Then the other games load and a copy is kept | T6 |

### REQ-DATA-04: Copy first, write after (R4)
Source: documentation; SEC-AUDIT-1.3 ("backed up before any overwrite").

| ID | Criterion | Test |
|---|---|---|
| 04a | Given a damaged file was loaded, When the app saves, Then the new file holds the new content and the copy equals the damaged file byte for byte | T7 |
| 04b | Given no copy can be made, When the app saves, Then the save fails and the damaged file is byte for byte the same | T8 |
| 04c | Given the obstacle of 04b is gone, When the app saves again, Then the copy is made and the save works | T8 |
| 04d | Given a damaged file that was not loaded yet, When the app saves, Then it is copied first | T18 |
| 04e | Given a damaged file was replaced by a good one (as a restore does) and loaded again, When the app saves, Then no further copy is made | T19 |

### REQ-DATA-05: A file from a newer version is copied, not called damaged (R5)
Source: documentation.

| ID | Criterion | Test |
|---|---|---|
| 05a | Given a field this version does not know, at the top or inside a program, When the file loads, Then all known values load, a copy is kept, and the log says `newer` | T9 |

### REQ-DATA-06: A file that cannot be opened is left alone (R6)
Source: documentation.

| ID | Criterion | Test |
|---|---|---|
| 06a | Given the file is there but cannot be opened, When the app loads and then saves, Then it runs with standard values, the save fails, and the file is unchanged | T10 |

### REQ-DATA-07: A save is whole or not at all (R7)
Source: documentation; SEC-AUDIT-1.2.

| ID | Criterion | Test |
|---|---|---|
| 07a | Given the disk fills up halfway through a save, When the save fails, Then the old file is unchanged and no temporary file is left | T11 |
| 07b | Given the last step of a save (the swap) fails, Then an error is returned and no temporary file is left | T12 |

### REQ-DATA-08: A failed save is tried again at the next change (R8)
Source: documentation. See Q-04 for closing the app.

| ID | Criterion | Test |
|---|---|---|
| 08a | Given a save failed and the cause is gone, When the next change is saved, Then the file holds that change and the earlier unsaved ones | T11 (the next save works); N2 to add (the earlier change is in it) |

### REQ-DATA-09: Problems are written to the log, without private content (R9)
Source: documentation; SEC-AUDIT-1.2 ("a failed write is reported"). Until part 2 is built, the log is the only report.

| ID | Criterion | Test |
|---|---|---|
| 09a | Given a save fails, Then the log has one line with the time, the file name, `not saved` and the kind of error | T11 |
| 09b | Given damaged settings with a password in them, When they load, Then the log holds neither the password nor any key or value of the file | T16 |
| 09c | Given a log over 256 KiB, When a line is written, Then the log is emptied first | N3 to add |

### REQ-DATA-10: A limited number of copies (R10)
Source: documentation; choice 2, A. See Q-02.

| ID | Criterion | Test |
|---|---|---|
| 10a | Given seven different damaged versions of one file, one after another, Then 5 copies remain: the first and the 4 latest | T13 |
| 10b | Given the same damaged file is loaded twice, Then there is one copy | T13 |
| 10c | Given two copies are made in the same second, Then both are kept, under two names | T13 |

### REQ-DATA-11: Permissions and links stay as the person set them (R11)
Source: documentation. macOS and Linux.

| ID | Criterion | Test |
|---|---|---|
| 11a | Given a file with its own permissions, When the app saves, Then the new file has the same ones | T14 |
| 11b | Given a file marked read-only, When the app saves, Then the save fails and the file is unchanged | T14 |
| 11c | Given the file is a link, When the app saves, Then the link is still a link and the file it points to has the new content. A link that leads nowhere fails the save | T14 |

### REQ-DATA-12: Copies are private (R12)
Source: documentation. The settings file holds a password until SEC-AUDIT-1.1 is done. See Q-03.

| ID | Criterion | Test |
|---|---|---|
| 12a | Given a copy is made on macOS or Linux, Then only the person's own account can open the copy and its folder | T14 |
| 12b | Given copies exist, When the person makes a backup, Then the backup does not hold them | T20 |

### REQ-DATA-13: Saves at the same time do not mix (R13)
Source: documentation.

| ID | Criterion | Test |
|---|---|---|
| 13a | Given several saves run at once while the file is read, Then every read gets one whole version and no temporary file is left | T15 |

### REQ-DATA-14: Leftovers of a stopped save are cleaned, and nothing else (design, "Names")
Source: documentation.

| ID | Criterion | Test |
|---|---|---|
| 14a | Given a temporary file of the app older than one day, a fresh one, and a file `library.json.bak` of the person, When the app loads, Then only the first is removed | T17 |

### REQ-DATA-15: Saving stays quick (design, section 5)
Source: documentation. Measured by hand in a release build; the numbers go in the handoff.

| ID | Criterion | Test |
|---|---|---|
| 15a | Given 2,000 games, Then 95 of 100 saves take at most 20 ms, a good file loads in at most 30 ms and a damaged one in at most 200 ms | the timing test marked `#[ignore]` (design, section 5; no T number) |

## Part 2: the notices (step 2)
Choice 1, A. It is built after STEAM-STARTING-1 (design, section 9). The words and the look are the Designer's; the proposed words are in the design, section 4. The design names no tests for step 2, so every test here is to add.

### REQ-DATA-16: The person is told about a damaged file
Source: documentation (section 4, choice 1); R5 for 16e.

| ID | Criterion | Test |
|---|---|---|
| 16a | Given part of the library file was damaged, When the app opens, Then a notice says what may be missing and for how many games | N4 |
| 16b | Given the whole library file was damaged, When the app opens, Then a notice says that play time, favorites, names and collections start again from empty | N4 |
| 16c | Given the settings file was damaged, When the app opens, Then a notice says that some settings are back to standard values | N4 |
| 16d | Given a notice of 16a to 16c, Then it says that a copy was kept, and offers "Show folder", only when the copy exists. "Show folder" opens the folder `damaged/` | N5 |
| 16e | Given a file from a newer version, When the app opens, Then there is no notice | N6 |
| 16f | Given the notice for a damaged file was shown, When the app opens again with that same file, Then it is not shown again | N7 |

### REQ-DATA-17: The person is told when a file cannot be opened
Source: documentation (section 4).

| ID | Criterion | Test |
|---|---|---|
| 17a | Given a file cannot be opened, When the app opens, Then a notice names which file, says it was left as it is, and says that changes made now will not be kept | N8 |

### REQ-DATA-18: The person is told when a save failed
Source: documentation (section 4); SEC-AUDIT-1.2.

| ID | Criterion | Test |
|---|---|---|
| 18a | Given a save fails, Then a notice says that the last changes are not saved, why (disk full, or the folder cannot be written), and that closing the app loses them | N9 |
| 18b | Given the notice is shown and more saves fail, Then no second notice appears | N9 |
| 18c | Given a save works again, Then the page is told and the notice no longer says that changes are unsaved. If a later save fails, a new notice appears | N9 |

### REQ-DATA-19: Lost settings never make a game's folder look abandoned (R14)
Source: documentation (R14); observation: cleaning a "left behind" Windows folder deletes the saves inside it.

| ID | Criterion | Test |
|---|---|---|
| 19a | Given the settings of this run came from a damaged file or could not be opened, When the person opens Disk space, Then no Windows game folder is called left behind and none can be cleaned as such | N10 |
| 19b | **hypothesis, Q-01, not in the design.** Given 19a, and the app then saved its settings and was opened again without the linked folder, Then 19a still holds | N11, if Q-01 is taken |

## Tests to add
For the TA and the Engineer. The numbers are this spec's own.

| # | Test | For |
|---|---|---|
| N1 | No file at all: no `damaged/` folder, no log line | 01a |
| N2 | Change A, save fails; change B, save works; load: A and B are there | 08a |
| N3 | A log over 256 KiB, one new line: only the new line is left | 09c |
| N4 to N9 | One each for the notices, as named in part 2 | 16 to 18 |
| N10 | Damaged settings, and settings that cannot be opened: the left-behind list is empty and cleaning is refused | 19a |
| N11 | As N10, then a settings save and a second start | 19b |

## Limits the person should know (design, "Limits, stated")
- Two copies of vuretro open on one data folder: the last save wins.
- A file cut in the middle is not repaired by the app. Its copy can be repaired by hand.
- After a power cut the last change may be gone, but the file is whole.
- An import of 1,000 games takes about 4 seconds longer (estimate, not measured).

## Architecture
Part 1 changes no layer, stored format or dependency, so it needs no ADR. Part 2 adds a command and an event between the app and the page, so it needs a short one, ADR-014. Both are the TA's rulings (design, section 4).

## Domain rules
None from Wine, macOS games or installers apply to these two files. The domain expert was not asked.

## Open questions for the PM
Recommendations are the BA's. None is decided.

| ID | Rule | What would surprise the person | Recommendation |
|---|---|---|---|
| Q-01 | R14 | **Possible loss of saves.** R14 holds only for the run that read the damaged file. If the linked folder was lost, the first settings save writes a good file without it. At the next start R14 is off, and Disk space can offer the linked folder's Windows games, with their saves, as left behind. It still needs the person's click (observation: `service.rs:686`, `storage.rs:73-86`) | The TA makes the protection last over restarts, until the person links a folder again or says there is none. Bring this one check forward, ahead of the notices |
| Q-02 | R5, R10 | Copies of "newer" files count in the same 5. A person who switches between two versions can push out the copy of a really damaged file | Count the two kinds apart, or drop "newer" copies first |
| Q-03 | R10, R12 | A person who removes their ScreenScraper login still has the password in the copies, and the oldest copy is never dropped | SEC-AUDIT-1.1 cleans the copies too (the design says so), and removing the login also cleans them |
| Q-04 | R8 | A person frees disk space and closes the app: the changes are lost, because the app tries again only at the next change | Try once more when the app closes |
| Q-05 | Words, section 4 | Settings notice: it does not say that games of a linked folder may not show until it is linked again. "Cannot open" notice: it does not say what to do, and the app must be opened again after the cause is fixed | The Designer adds one sentence to each |
| Q-06 | R1, R2 | An empty entry `{}` is "missing values" by R1 (normal) and "no field we know" by R2 (damage). A file saved by an editor that adds a byte-order mark would count as damaged as a whole (hypothesis, not tried) | The TA rules on both. BA's view: `{}` is not damage, and the mark is skipped |
| Q-07 | R4, R6 | With step 1 alone, a save can be refused to protect the old file, and the person sees nothing: changes are gone at closing. Today such a save is silent too, but in the R4 case it works | Do not give the person a build with step 1 only, or say so in its notes |

Q-01 is the one to settle before step 2 is built. Q-02 and Q-06 touch run E2.

## Not verified
Nothing was run: no app, no tests. The code was read only where named in the sources. No real library file was opened, so whether one was ever damaged is unknown. Windows and Linux, a real full disk and a power cut were not tried (design, section 11).
