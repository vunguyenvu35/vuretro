---
id: SPEC-DATA-FILES
status: review (part 1 built: merged to main as ef01b77 on 2026-12-29 after the Tester's PASS r2; part 2 in work, not merged, 2026-12-29; Q-09 is answered, REQ-DATA-21 stays with four limits; decided on recommendation 2026-12-28, for the final review; not approved by the user, except choice 5, the linked folder that the person unlinks or changes: approved by the user 2026-12-28, "Thôi mời dọn")
date: 2026-12-28
author-role: ba
sources: docs/04-wbs/backlog.md (SEC-AUDIT-1.3, SEC-AUDIT-1.2); docs/03-design/SEC-AUDIT-1.3/tech-design.md (revision 2 at 3216005: rules R1 to R14, sections 2a and 12, tests T1 to T20 and N1 to N19); docs/01-business-analysis/spec/pc-game-removal.md (REQ-LO-01 to 07); docs/04-wbs/context/SEC-AUDIT-1.3.md; docs/06-governance/decisions/CD-046.md (option A, section 6); BA read of the code at 11e99ea, not run (store.rs, storage.rs, service.rs, model.rs, removal.js); docs/05-quality/reports/tester/2026-12-28-test-SEC-AUDIT-1.3-step1-r2.md (D6)
links: SEC-AUDIT-1.3, SEC-AUDIT-1.2, SEC-AUDIT-1.1 (docs/04-wbs/backlog.md); docs/03-design/SEC-AUDIT-1.3/tech-design.md; docs/06-governance/decisions/CD-046.md
---
# What the app remembers is not lost through a damaged file or a half-finished save

**Status.** The user has approved one part of this spec, choice 5, in chat on 2026-12-28: "Thôi mời dọn", to the question "Khi bạn bỏ liên kết thư mục game, app thôi mời dọn game Windows trong đó chứ?". It changes their decision of 2026-12-07 (REQ-LO-01, Q2 = a). They have not approved the rest. On 2026-12-28 they told the team to go on until option A is done and to leave the review for the end: "Tự kiểm tra hoặc chạy cho tới khi hoàn thành đi. Xong tôi sẽ tổng duyệt" (CD-046, section 6). The other five choices of the design (section 10) are taken here on the TA's recommendation, for the same final review:

| Choice | Taken |
|---|---|
| 1. Tell the person about a damaged file and a failed save | Yes, both (part 2) |
| 2. Copies of damaged files to keep | 5 per file, the oldest always kept |
| 3. Copies of files from a newer version | Counted apart, also 5 per file |
| 4. Game folders that were marked `kept` | Never offered for cleaning again; some disk space may stay taken |
| 5. The person unlinks or changes the linked folder themselves | **Approved by the user, 2026-12-28.** Its Windows games are protected too. This changes REQ-LO-01 of [pc-game-removal.md](pc-game-removal.md) |
| 6. Closing the app after a failed save | One more try to save (part 2) |

**Revision 2 (2026-12-28).** The TA answered Q-01 to Q-07 (design, section 12). REQ-DATA-19 moved to part 1 and grew; REQ-DATA-20 is new; REQ-DATA-01, 03, 10, 16, 17 and 18 changed; Q-08 is new. No ID was reused.

**Revision 3 (2026-12-29), after the merge of part 1.** The lines the TA wrote after the first test were checked against the design (section 13), the tests and the Tester's r2 report. Confirmed: 03d, 06b, 06c, 19k, 19l, with clearer words. Corrected: 19f, 19j, "What the person keeps" and three of the limits. New and open, for part 2: REQ-DATA-21 and Q-09.

**Revision 4 (2026-12-29), after the TA's design of part 2** (design, section 14; ADR-014, Proposed). Q-09 is closed: REQ-DATA-21 stays, with its tests and four limits. Corrected to agree with the design: 16f, 17a, 18a, and the way to free a kept folder, which is not in part 2. New: 08b, 17b, 18d, 18e, 18f, 20d, 20e. From the Designer's screen spec, revision 2 (docs/03-design/SEC-AUDIT-1.3/screen-spec.md, section 11): 16c, the button's label in 16d, and "are not kept" where no other try can help (17b, 18d, 18e). No ID was reused. All of it is decided on recommendation, for the final review.

**Scope.** Two files: `library.json` and `settings.json`, and the protection of Windows games' folders when the linked folder is lost. Other files are listed in the design, section 7, and are not part of this item. Part 1 is step 1 of the design (runs E1 to E3, one merge), part 2 is step 2.

**Sourcing.** "documentation" = a rule of the design (R1 to R14), decided on recommendation. "observation" = read in the code, not run. "hypothesis" = not confirmed, with a question ID. No restricted reference source was used.

## Problem (observation)
One wrong value in the library file makes the app start with an empty library file, and the next save writes that emptiness over the old file. The settings file behaves the same. A save that fails says nothing. Evidence: design, section 1.

## What the person keeps
| What happens | What the person keeps |
|---|---|
| One value is damaged | Everything else, and a copy of the damaged file. Three rare kinds count as "the whole file" (03d) |
| The whole file is damaged | A copy of the damaged file. The app starts from standard values |
| The file cannot be opened, or was not there at the start and is there later | The file, untouched. Changes made in that run are not kept |
| A save fails | The last good file. The new changes stay until the app closes |
| The app or the computer stops during a save | One whole version, the old or the new |
| The linked folder is lost from the settings, or the person unlinks it | The Windows games' folders with their saves: the app never offers them for cleaning |
| The person links a folder, and the settings cannot be written in that whole run | The folder's Windows games with their saves: they are not offered for cleaning (REQ-DATA-21, part 2; four rare cases are not covered, see the limits). The link is gone after a restart. Until part 2 is merged, those games can be offered |

Games and saves are not in these two files. Saves could be lost only when the app offers a Windows game's folder for cleaning by mistake and the person confirms. REQ-DATA-19 closes this for a lost link, REQ-DATA-21 for a link that could not be saved, and REQ-LO-03 of [pc-game-removal.md](pc-game-removal.md) for a folder that cannot be listed. What stays open is in the limits.

## Words
- **Library file**: `library.json`: play time, last played, favorites, names, collections, core per game, date added.
- **Settings file**: `settings.json`: linked folder, systems, cores, added programs, ScreenScraper login, switches.
- **Damaged**: a part of the file could not be understood.
- **Newer**: the only thing not understood is a field this version does not know.
- **Copy**: the file as it was, byte for byte, in the folder `damaged/` of the app's data folder.
- **Log**: `logs/data.log` in the same data folder.
- **Game folder**: the folder `native/pc/<id>` of one Windows game, with its Windows and its saves.
- **Mark**: an empty file `kept` in a game folder. It means: the app never calls this folder left behind and never cleans it.
- **Note**: an empty file `.link-unsaved` in `native/pc`. It means: a linked folder could not be saved. While it is there, the app calls no game folder left behind. It holds no path and no name.

## Part 1: safe save, safe reading with copies (step 1)
T1 to T20 and N1 to N22 are the tests of the design, section 6.

### REQ-DATA-01: A missing file or a missing value is normal (R1)
Source: documentation; SEC-AUDIT-1.3.

| ID | Criterion | Test |
|---|---|---|
| 01a | Given neither file exists and there is no game folder, When the app loads, Then it uses standard values, and makes no copy and no log line | existing `settings_and_meta_round_trip_and_missing_files_give_defaults` (values); N1 (no copy, no log line) |
| 01b | Given one of three games has no play time in the file, When it loads, Then all three games keep their other values, and there is no copy and no log line | T1 |
| 01c | Given a file written by an older version, When it loads, Then its values are kept | existing `a_library_file_from_before_games_could_be_renamed_still_loads`, `a_library_file_from_before_the_date_added_still_loads_with_no_date` |
| 01d | Given an empty game entry `{}`, When the file loads, Then the game has standard values and no copy is made | N18 |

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
| 03c | Given a good file that starts with a UTF-8 byte-order mark (some editors add one), When it loads, Then all of it loads and no copy is made | N18 |
| 03d | Given a file with a number too large (`1e999`), half a character (`"\ud800"`) or nesting deeper than about 125 levels, When it loads, Then the whole file counts as damaged, as in 03a: standard values, and a copy is kept (accepted; TA, design section 13, D5) | no test of its own; tried by the Tester (r1 and r2, D5) |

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
| 06b | Given the file is a link to a disk that is away at the start, When the disk comes back and the app saves, Then the save fails, the file is unchanged, and it loads at the next start | N23 |
| 06c | Given there was no file at the start and one that the app did not write is there later, When the app saves, Then the save fails and that file is unchanged. When that file is gone again, Then the next save works | N24 |

### REQ-DATA-07: A save is whole or not at all (R7)
Source: documentation; SEC-AUDIT-1.2.

| ID | Criterion | Test |
|---|---|---|
| 07a | Given the disk fills up halfway through a save, When the save fails, Then the old file is unchanged and no temporary file is left | T11 |
| 07b | Given the last step of a save (the swap) fails, Then an error is returned and no temporary file is left | T12 |

### REQ-DATA-08: A failed save is tried again at the next change (R8)
Source: documentation. The try at closing is REQ-DATA-20.

| ID | Criterion | Test |
|---|---|---|
| 08a | Given a save failed and the cause is gone, When the next change is saved, Then the file holds that change and the earlier unsaved ones | T11 (the next save works); N2 (both changes are in the file) |
| 08b | (Part 2) Given a save of one of the two files failed and the cause is gone, When a change to the other file is saved, Then the waiting changes are written too, and both files are up to date | N38 |

### REQ-DATA-09: Problems are written to the log, without private content (R9)
Source: documentation; SEC-AUDIT-1.2 ("a failed write is reported"). Until part 2 is built, the log is the only report.

| ID | Criterion | Test |
|---|---|---|
| 09a | Given a save fails, Then the log has one line with the time, the file name, `not saved` and the kind of error | T11 |
| 09b | Given damaged settings with a password in them, When they load, Then the log holds neither the password nor any key or value of the file | T16 |
| 09c | Given a log over 256 KiB, When a line is written, Then the log is emptied first | N3 |

### REQ-DATA-10: A limited number of copies (R10)
Source: documentation; choices 2 and 3.

| ID | Criterion | Test |
|---|---|---|
| 10a | Given seven different damaged versions of one file, one after another, Then 5 copies remain: the first and the 4 latest | T13 |
| 10b | Given the same damaged file is loaded twice, Then there is one copy | T13 |
| 10c | Given two copies are made in the same second, Then both are kept, under two names | T13 |
| 10d | Given six files from a newer version and two damaged ones, Then 5 newer copies remain and both damaged copies are still there | N17 |

### REQ-DATA-11: Permissions and links stay as the person set them (R11)
Source: documentation. macOS and Linux.

| ID | Criterion | Test |
|---|---|---|
| 11a | Given a file with its own permissions, When the app saves, Then the new file has the same ones | T14 |
| 11b | Given a file marked read-only, When the app saves, Then the save fails and the file is unchanged | T14 |
| 11c | Given the file is a link, When the app saves, Then the link is still a link and the file it points to has the new content. A link that leads nowhere fails the save | T14 |

### REQ-DATA-12: Copies are private (R12)
Source: documentation. The settings file holds a password until SEC-AUDIT-1.1 is done. That item also cleans the password from the copies, and does so when the person removes the login (Q-03).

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

### REQ-DATA-19: Lost settings never make a game's folder look abandoned (R14)
Source: documentation (R14; design, section 2a); choices 4 and 5; observation: cleaning a "left behind" game folder deletes the saves inside it. Run E3. The number stays from the first version, where this was in part 2.

| ID | Criterion | Test |
|---|---|---|
| 19a | Given the settings file is damaged or cannot be opened, When the person opens Disk space, Then no game folder is called left behind, and cleaning one is refused | N10 |
| 19b | Given 19a, and the app then saved its settings and was opened again without the linked folder, When the person opens Disk space, Then 19a still holds and the saves are still in the folder | N11 |
| 19c | Given the settings file is missing and two game folders exist, When the app loads and saves its settings, Then both folders have the mark. A folder that is not a game folder, a link and a plain file get none | N12 |
| 19d | Given a mark cannot be made, When the app saves its settings, Then the settings are not saved, the old file is unchanged, the failure is reported (REQ-DATA-09), and nothing is offered for cleaning | N13 |
| 19e | Given the person changes or removes the linked folder, or restores a backup with another one, When the settings are saved, Then the game folders were marked first. Saving with the same linked folder makes no marks | N14 |
| 19f | Given the settings file names a linked folder with any Windows game that is missing from the app's list, When the person opens Disk space, Then nothing is offered for cleaning. If that folder holds no Windows game, a folder really left behind is still offered | N15 |
| 19g | Given good settings and a game folder without a mark that no game uses, When the person opens Disk space, Then it is offered and can be cleaned as today | N16 |
| 19h | Given a game folder with the mark, When the person removes that game from the library and confirms, Then its folder is deleted as today, mark included | N20 |
| 19i | Given a settings file from a newer version without a linked folder that this version can read, When the app loads and saves its settings, Then the game folders were marked first. With a linked folder it can read, no marks are made (Q-08) | N22 |
| 19j | Given a linked folder, and a backup whose settings do not name it, When a damaged entry or a full disk makes the restore fail, Then the settings and library files are the old ones, and after a new start no game of the linked folder is offered for cleaning. Other files of the backup may be restored already. If the app is stopped between its last two steps, the library file is the new one and the settings file still the old one, both whole, and the rest of 19j holds | N25; a full disk and the stops: tried by the Tester (r2) |
| 19k | Given a backup as in 19j and a mark that cannot be made, When the person restores it, Then nothing is restored and a message says why. A backup that names the same linked folder is restored | N26 |
| 19l | Given no mark could be made and the person links a folder inside the linked one, When they open Disk space, Then nothing is offered, and cleaning is refused | N27 |

What this costs the person: every game folder that exists at that moment is marked, also one that really was left behind. It then stays under "Windows games" with no Clean button, and takes room until the person deletes it by hand. The app never removes a mark.

## Part 2: the notices, and one more try at closing (step 2)
Choices 1 and 6, and REQ-DATA-21. It had to wait for STEAM-STARTING-1 (design, section 9), which is merged (1174783). ADR-014 is Proposed and needs the user; REQ-DATA-21 does not depend on it. The words and the look are the Designer's; the proposed words are in the design, section 4, and the states that need a text in its section 14.5. N30 to N42 are tests of its section 14.6.

### REQ-DATA-16: The person is told about a damaged file
Source: documentation (section 4, choice 1); R5 for 16e.

| ID | Criterion | Test |
|---|---|---|
| 16a | Given part of the library file was damaged, When the app opens, Then a notice says what may be missing and for how many games | N4 |
| 16b | Given the whole library file was damaged, When the app opens, Then a notice says that play time, favorites, names and collections start again from empty | N4 |
| 16c | Given the settings file was damaged, When the app opens, Then a notice says that some settings are back to standard values, and, only when no folder is linked now, that a folder that was linked must be linked again to see its games | N4; screen spec VDN-3 |
| 16d | Given a notice of 16a to 16c, Then it says that a copy was kept, and offers "Show in folder", only when the copy exists. "Show in folder" shows the copy in the folder `damaged/` | N5; screen spec VDN-4, VDN-16 |
| 16e | Given a file from a newer version, When the app opens, Then there is no notice | N6 |
| 16f | Given a damaged file, When the app opens, Then the notice is shown if this start made a new copy of it, or could make none. If a copy of that same file was there already, it is not shown again | N7 |

### REQ-DATA-17: The person is told when a file cannot be opened
Source: documentation (section 4).

| ID | Criterion | Test |
|---|---|---|
| 17a | Given a file cannot be opened, When the app opens, Then a notice names which file, says it was left as it is, says that changes made now will not be kept, and says what to do: close vuretro, make sure the account can open the file, start again | N8 |
| 17b | **Drive away.** Given the file is a link to a place that is not there (for example on a drive that is not connected), When the app opens, Then a notice names which file, says that it is a link to a place that is not there, says that changes made now will not be kept, and says what to do: connect the drive, close vuretro and start it again. The file and the link are left as they are | N8 (with `away`); screen spec VDN-2; N23 (the file is unchanged) |

### REQ-DATA-18: The person is told when a save failed
Source: documentation (section 4); SEC-AUDIT-1.2.

| ID | Criterion | Test |
|---|---|---|
| 18a | Given a save fails and another try can help (the disk is full, the folder cannot be written, or the game folders cannot be marked), Then a notice says that the last changes are not saved, why, that vuretro tries again, and that closing the app can lose them ("can", not "loses", because of REQ-DATA-20) | N9 (each reason once); screen spec VDN-2, VDN-11 |
| 18b | Given the notice is shown and more saves fail, Then no second notice appears | N9 |
| 18c | Given a save works again, Then the page is told and the notice no longer says that changes are unsaved. If a later save fails, a new notice appears | N9 |
| 18d | Given the notice of 17a or 17b is open, When a save of that same file is refused, Then no further notice appears. Given it was closed, When the next save of that file is refused, Then the person is told once: changes are not kept, why, and what to do as in 17a or 17b. It does not say that vuretro tries again. A failed save of the other file is told as in 18a | N42 (one notice per file); screen spec VDN-13 |
| 18e | **File appeared.** Given there was no file at the start and one that vuretro did not write is there later, When a save of it is refused (06c), Then a notice names which file, says that it was left as it is and that changes made now are not kept, and says what to do: to use that file, close vuretro and start it again. It does not say that vuretro tries again | N9 (`appeared`); screen spec VDN-2; N24 (the file is unchanged) |
| 18f | **Folders not marked.** Given the game folders cannot be marked for a reason other than a full disk, When the settings are therefore not saved (19d), Then the notice of 18a says that vuretro could not protect the folders of the Windows games, that the settings are not saved for that reason, and to check that the account can change that folder. With a full disk, the notice names the full disk | N9 (`notMarked`); screen spec VDN-2; N13 (the settings are not saved) |

### REQ-DATA-20: Closing the app tries once more to save (R8)
Source: documentation (R8; design, section 4, outline); choice 6. A forced quit or a crash is not covered.

| ID | Criterion | Test |
|---|---|---|
| 20a | Given a save failed and the cause is gone, When the person closes the app, Then the changes are in the file | N19 (the retry itself; that closing calls it is checked by the Tester in run V2) |
| 20b | Given nothing is waiting to be saved, When the person closes the app, Then nothing is written | N19 |
| 20c | Given the last try fails too, When the person closes the app, Then the app closes all the same | N21; real closing by the Tester in run V2 |
| 20d | Given the last try cannot finish (for example, the disk does not answer), When the person closes the app, Then the app waits at most 2 seconds for it and closes. A write that is cut off leaves the old file whole (REQ-DATA-07) | N21 (another save holds the file); a network folder that hangs: not tested |
| 20e | Given a save failed, and a restore then put new files in place and they were loaded, When the app tries again, at the next change or at closing, Then the old waiting values are not written, and the restored files are unchanged by that try | N39 (the try at closing) |

### REQ-DATA-21: A new link that could not be saved does not cost the saves of its games (R16)
Source: observation (the Tester, step 1 r2, D6, with made-up data); documentation (design, section 14.2, the TA's answer to Q-09). Decided on recommendation, for the final review; not approved by the user. It leans to keeping the person's data, as REQ-DATA-19 does. **It does not hold in every case:** four rare ones are in the limits below.

How it works: when a linked folder cannot be saved, the app leaves the note. While the note is there, nothing is offered for cleaning. The next start marks every game folder and then removes the note.

| ID | Criterion | Test |
|---|---|---|
| 21a | Given the settings file cannot be written in a whole run, and in that run the person links a folder, or changes to another one, that holds a Windows game with a game folder, When vuretro is started again and they open Disk space, Then that game folder is not offered, cleaning it is refused, and its saves are there. The same when the game folder was first made after the failed save, by playing the game. If the note cannot be made, the game folders that are there are marked at once, the log has one line, and the note is tried again at every later save and at closing | N30 (a new link), N31 (a game folder made later), N32 (a changed link: once with a game folder that was there before the change, once with one made after it); N30, N31 and the second case of N32 are red on 8640b5d, the first case of N32 is a guard that was green there already, because step 1 marks the game folders before it tries to save a changed link; N36 (no note) |
| 21b | Given 21a, and the settings can be written again and are saved without that link, When vuretro is started once more, Then 21a still holds. The same when another folder is linked next, or the link is removed. If the game folders cannot be marked at a start, the note stays, nothing is offered, and the next start tries again. A restore while the note is there marks them too | N33, N35, N37 |
| 21c | Given every save of the settings worked, or the same link was saved after all at a later try, Then this rule protects no folder more than REQ-DATA-19 does: there is no note and no new mark, and a folder really left behind is offered and cleaned as today | N16, N34 |

What it costs: while the note is there, nothing at all is offered. After the next start, a folder really left behind at that moment is marked and no longer offered; the person deletes it by hand. The link itself is still lost if it was never saved; the notice of REQ-DATA-18 says that the change is not saved.

## Limits the person should know (design, "Limits, stated")
- Two copies of vuretro open on one data folder: the last save wins.
- A file cut in the middle is not repaired by the app. Its copy can be repaired by hand.
- After a power cut the last change may be gone, but the file is whole.
- **An update on Windows (REQ-DATA-20):** there the updater ends the process inside `download_and_install`, so changes that wait are lost without a last try (TA, design 14.10; backlog UPDATE-WIN-LASTTRY-1).
- An import of 1,000 games takes about 4 seconds longer (estimate, not measured).
- A person who never saved a setting is offered no left-behind folders until the first save. The game folders that are there while the settings file is missing are marked (19c), so they are not offered after it either.
- The name of a game folder that is still there without its game in the library, marked or not, cannot be used for a new game. The message says where the folder is; the person can choose another name or delete the folder by hand. A way to free it in the app is an idea only, not part of this item; it would delete saves, so the user must want it first (design, section 14.8).
- **A link that was not saved (REQ-DATA-21): four cases are not covered.** The game folder can then be offered for cleaning after a restart, and the notice of a failed save (REQ-DATA-18) is the only guard:
  1. The note could not be made (a full disk), then there was room again and a game folder was made, and vuretro was killed or crashed before any later save or the last try at closing. A full disk alone is not enough, because no game folder can be made on it either.
  2. A game folder of the newly linked folder was there before, without a mark, and neither the note nor a mark could be made.
  3. vuretro is killed between the failed save and the making of the note.
  4. The person deletes `.link-unsaved` by hand.
- A file that loaded well and is then changed by another program is written over at the next save, as before.
- **Not covered by this item:** a linked folder, or the app's own games folder, that is there but cannot be listed (macOS refused access) looks empty, so its games can look removed. It can cost saves by the same click. The item SCAN-UNREADABLE-1 closes this: REQ-LO-03 (03a to 03i) of [pc-game-removal.md](pc-game-removal.md), built (merged as 9147dce on 2026-12-29). A refusal by macOS privacy itself was not tried. Its limit: a person who links a folder and has no `roms/` folder is offered nothing for cleaning.

## Architecture
Part 1 changes no layer, stored format or dependency, so it needs no ADR. The empty mark file is recorded in the DATA-DICTIONARY after the merge. Part 2 adds a command and an event between the app and the page, so it needs a short one, ADR-014. Both are the TA's rulings (design, section 4).

## Domain rules
None from Wine, macOS games or installers apply to these two files. The domain expert was not asked.

## Questions answered (the TA, 2026-12-28, design, section 12; Q-09 on 2026-12-29, section 14)
Decided on recommendation, for the final review.

| ID | Question | Answer | Where |
|---|---|---|---|
| Q-01 | Does the protection of game folders last over a restart? | Yes, by the mark `kept`, in step 1. It does not end when a folder is linked again, because that may be another folder | REQ-DATA-19 |
| Q-02 | Can copies of newer files push out a damaged one? | No, they are counted apart, 5 each | 10d |
| Q-03 | Does the password stay in the copies after the login is removed? | SEC-AUDIT-1.1 cleans it there too | REQ-DATA-12 |
| Q-04 | Are changes lost when the person fixes the cause and closes the app? | One more try at closing, in step 2 | REQ-DATA-20 |
| Q-05 | Do the notices say what to do? | One sentence added to each; the Designer decides the final words | 16c, 17a |
| Q-06 | Are `{}` and a byte-order mark damage? | No, neither | 01d, 03c |
| Q-07 | May a build have step 1 only? | It may be merged. A build handed over needs this sentence in its notes: "If the disk is full or the data folder cannot be written, vuretro does not say so yet; see `logs/data.log`." The final build needs step 2 | REQ-DATA-09 |
| Q-08 | A newer settings file may keep the linked folder under a name this version does not know. Are its games protected? | Yes: with no linked folder that we can read, the marks are set (the BA's recommendation, taken by the TA). No such version exists today | 19i |
| Q-09 | How is REQ-DATA-21 kept, also for a game folder made after the failed save, and what holds when nothing at all can be written in the data folder (a full disk)? | By the note in `native/pc`, where every new game folder is made too. If it cannot be made, the folders that are there are marked. Four cases remain and are limits; they go to the final review | REQ-DATA-21, limits |

No question is open.

## Not verified
The BA ran nothing: no app, no tests. What the Tester ran for part 1, and what not, is in the r2 report; it was not tried in the app or with a real library. The code was read only where named in the sources. No real library file was opened, so whether one was ever damaged is unknown. Windows and Linux, a real full disk and a power cut were not tried (design, section 11).
