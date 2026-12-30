---
id: SPEC-PC-REMOVE
status: draft (built: DEF-012 and STO-18 each had Tester PASS r1 on 2026-12-07, and the STO-18 text "Left behind by a removed game" is in ui/src/components/Storage.svelte on this branch; the backlog rows still read "awaiting the Tester"; merge commits not checked; the lines of SEC-AUDIT-1.3 step 1 in REQ-LO-01 and REQ-LO-06 are built: merged as ef01b77 on 2026-12-29 after the Tester's PASS r2; those of SCAN-UNREADABLE-1 in REQ-LO-03 (03a to 03i) are built: merged as 9147dce on 2026-12-29 after the Tester's PASS r1; not adopted by the BA, not approved, except the exception to REQ-LO-01 for a linked folder that the person unlinks or changes: approved by the user 2026-12-28, "Thôi mời dọn")
date: 2026-12-23
author-role: engineer
sources: WIZ-ARCHIVE-CRASH of 2026-12-30 (TA, for the BA's review: REQ-LO-04, 10, 14, 15, 16, from section 8 of its design, DEF-036 to DEF-039); WIZ-ARCHIVE-CRASH of 2026-12-28 (BA: part D, REQ-LO-10 to 19, a note in REQ-LO-04, Q-07 to Q-09; from docs/03-design/WIZ-ARCHIVE-CRASH/tech-design.md); SEC-AUDIT-1.3 of 2026-12-28 (BA: exception added to REQ-LO-01, from docs/03-design/SEC-AUDIT-1.3/tech-design.md section 2a and choice 5); DOCREF-SPECFIX-1 of 2026-12-23 (BA: status note, open points Q-01..Q-03, proposed priorities; no requirement changed); docs/05-quality/reports/tester/2026-12-07-test-DEF-012-r1.md; docs/05-quality/reports/tester/2026-12-07-test-STO-18-r1.md; the user's report (2026-12-07: "megaman-x8" removed but Settings > Data still lists it); the user's decisions of 2026-12-07 (Q1 = b, Q2 = a); docs/09-user-guide/PC-INSTALL.md; crates/core/src/service.rs `remove_one`; crates/library/src/adapters/wine_installer.rs `remove_installed`; crates/library/src/adapters/storage.rs
links: DEF-012, STO-18 (docs/04-wbs/backlog.md); docs/03-design/STO-18/screen-spec.md
---
# Removing a Windows game removes everything it keeps

Status draft: written by the Engineer; the PM or BA confirms it. Part A was built for DEF-012 (level 1). Part B and C are STO-18 (level 2) and record the two decisions the user made on 2026-12-07.

## A. Removing deletes the folder (DEF-012, built)
- REQ-RM-01: Removing a game of the system "PC (Windows)" from the library (a `.pcgame` entry, a disc image, or an archive) also deletes its folder `native/pc/<id>` (its game files, its Windows (prefix) and its marks), however the game was added.
- REQ-RM-02: Nothing under `native/pc` is deleted unless the library file itself was removed, and a game of another system never touches `native/pc`.
- REQ-RM-03: If the folder cannot be deleted, the removal reports the error for that game (it is not silent). The entry is already out of the library: the folder is then a leftover (part C).
- REQ-RM-04: A game that never ran (no folder) is removed without error.
- REQ-RM-08: Whatever the game is called (`..`, `a/b`, an empty name, an absolute path), the folder that is deleted is a direct child of `native/pc`, never a path outside it. (The id is made of the letters a-z, the digits and `-` only; `game` when nothing is left.)

## B. Remove asks first and says what is lost (user decision Q1 = b)
The Windows of a game also holds that game's own saves. They are deleted with the game. The person is told before, in plain words, and can say no.
- REQ-RM-05: Removing one Windows game from the library shows a confirmation that names the game and says plainly that the game's saves, kept inside its Windows, are deleted with it (and its Windows and files). The choices are Cancel (the one with the focus) and Remove game.
- REQ-RM-06: Removing several games at once, when at least one is a Windows game, shows the same warning in the confirmation (it says how many Windows games are among them). With none, the confirmation is as before.
- REQ-RM-07: Cancel, Esc or a click outside does nothing: the game stays in the library and its folder stays.
- The confirmation for a game of another system is not changed.

## C. Folders left behind (user decision Q2 = a)
Folders of games that were removed before REQ-RM-01 existed (for example `megaman-x8`), or whose folder could not be deleted (REQ-RM-03), are listed and can be cleaned.
- REQ-LO-01: Settings > Data > Disk space lists a folder `native/pc/<id>` that no game of the library maps to (the id the library game's file name gives) in its own group, "Left behind by a removed game", with its size and a Clean button. It is no longer in the group "Windows games".
  - **Exception (2026-12-28, SEC-AUDIT-1.3; built, merged 2026-12-29 as ef01b77).** The case "the person unlinks or changes the folder" is approved by the user in chat, 2026-12-28: "Thôi mời dọn", to the question "Khi bạn bỏ liên kết thư mục game, app thôi mời dọn game Windows trong đó chứ?". It changes their decision Q2 = a of 2026-12-07. The case "the linked folder is lost" is decided on recommendation, for the final review. Games of a folder that the person unlinks or changes are not offered as "left behind by a removed game", because the person did not remove them. The same holds when the linked folder is lost from the settings (a damaged, missing or unreadable file, one from a newer version, or a restore). Every folder in `native/pc` at that moment gets the mark `kept`. A marked folder stays in "Windows games" with no Clean button, also after a restart, and Clean refuses it (this adds to REQ-LO-06).
  - What it costs: a folder that really was left behind, or that could not be deleted (REQ-RM-03), is no longer offered once it is marked. The person deletes it by hand.
  - Criteria and tests: REQ-DATA-19 of [data-files.md](data-files.md) (N10 to N16, N20, N22, N25 to N27). A new link that could not be saved is covered by REQ-DATA-21 there (step 2, not merged yet), with four limits.
  - Given a game folder is still there and its game is not in the library (marked or not), When the person installs a game of that name, Then it is refused, the folder is unchanged, and the message says that the folder is still there, may hold saves, and where it is (N29). A way to free the name in the app is an idea only, not part of step 2.
- REQ-LO-02: A folder that a library game maps to is never listed as left behind (it stays in "Windows games", with no button). The library is the app's own library plus the folder the person linked, if any.
- REQ-LO-03: When the library cannot be read completely (a linked folder that is not there, for example an unplugged drive), nothing is listed as left behind and nothing can be cleaned, because a game of that folder would look removed.
  - **What "cannot be read completely" means (2026-12-28, SCAN-UNREADABLE-1; 03a to 03i built, merged as 9147dce on 2026-12-29).** The user chose to do the item ("Thêm cả ba"). The rules are decided on recommendation; the coordinating session reports that the user approved such recommendations in advance on 2026-12-28 ("Tôi duyệt mọi khuyến nghị của bạn trong tối nay"). The BA has this sentence only through that session, and the user has not seen this text, so it stays in the final review. Source: docs/03-design/SCAN-UNREADABLE-1/tech-design.md, revision 2, rules U1 to U6, tests L1 to L10.
  - 03a: Given `roms/`, the linked folder or any folder inside them is there but cannot be listed, When the person opens Disk space, Then no game folder is offered for cleaning, and the saves are still there (L1, L2).
  - 03b: Given the list was shown while everything could be read, and a folder then became unreadable, When the person confirms Clean, Then it is refused with today's message and nothing is deleted (L3).
  - 03c: Given the linked folder or `roms/` is missing, or the linked folder holds no file (an unplugged drive can leave its empty folder), or `roms/` holds no file and no folder is linked, Then 03a holds. An empty `roms/` beside a good linked folder is normal (L4).
  - 03d: Given a link inside that leads nowhere, Then 03a holds. A link back to a folder that it is in does not count; links that lead only to each other, or to themselves, lead nowhere (L5).
  - 03e: Given only folders of the system cannot be listed (names in the design, U4), Then the library is known and a real leftover is still offered (L6).
  - 03f: Given the folder can be read again, When the library is refreshed, Then its games are back with their play time and favorites, and the scans changed nothing in the library (L7).
  - 03g: Given a healthy library, Then a real leftover is offered and cleaned as today (L8).
  - 03h: Given a folder holds only empty folders, folders of the system, or files the system makes by itself such as `.DS_Store` (names in the design, U3 and U4), Then it holds no file. One ordinary file is enough to count as read (L9).
  - 03i: Given the library is not known completely, Then the log `logs/data.log` has one line that names the folder or link and the kind of error, with `~` for the home folder. The same reason is not written again; another reason is (L10).
  - What it costs: while any part cannot be read, or `roms/` is missing, a real leftover is not offered, and the page does not say why; only the log does. One dead link has this effect until it is removed. A person who removed their last game and links no folder is not offered the last leftovers. A person who links a folder and never imported or installed anything has no `roms/` folder yet, so nothing is offered until the first import, also when the linked folder reads well (03c). Telling the person why is LIB-UNREADABLE-MSG-1.
  - Limits: an empty folder **inside** a linked folder that has other files counts as read, also when a drive should be mounted there. A game file that a cloud service has not downloaded may look removed (not tried).
- REQ-LO-04: A folder that an installer is working in (the file `installing` is in it) is not left behind. "At work" means that a running vuretro holds that file, or that this cannot be found out. A file nobody holds is an install that did not finish: part D. (WIZ-ARCHIVE-CRASH; built on its branch, not merged, test round 1 failed.)
- REQ-LO-05: Clean asks first. The question names the folder, says how much room it gives back, says that the game's files, its Windows and its saves are deleted, and that the game is not in the library. Cancel changes nothing.
- REQ-LO-06: Clean accepts only a direct child of `native/pc` (a name of the letters a-z, digits and `-`; not a path, not `.` or `..`) that is a real folder (not a link), that no library game uses, with nothing running from it. Otherwise it is refused with a message and nothing is deleted. A game that is running from the folder (its path is in a process command line, as for the engine copies) refuses; when the processes cannot be listed, the answer is "running".
  - Clean looks at the whole folder first. If any part of it cannot be deleted (a folder that may not be changed, a locked file), it is refused with a message and **nothing** is deleted (2026-12-28, SEC-AUDIT-1.3, R15; N28).
  - Limits: locked files are seen on macOS only, and on Windows only a folder that cannot be listed is seen. A special access rule that forbids only deleting is not seen before; the message then says that a part may be gone.
- REQ-LO-07: Clean deletes the folder with a plain recursive delete; links inside it are removed as links, never followed. It reports the room given back. A folder that is already gone is not an error (0 bytes).
- REQ-LO-08: A failure is told in a message (toast), and the list is measured again afterwards.
- REQ-LO-09: The engine copies, templates and logs rows keep working as before.

## D. Installs that did not finish (WIZ-ARCHIVE-CRASH, built on its branch, not merged)
Status of this part: written by the BA on 2026-12-28. Decided on recommendation, approved in advance by the user's word of the evening of 2026-12-28 (CD-046 section 8), and still in the final review. That word does not cover deleting the user's data, so REQ-LO-12 to 14 are firm limits, not choices. Source of all entries: [the design](../../03-design/WIZ-ARCHIVE-CRASH/tech-design.md), revision 2, rules 1 to 7, tests C1 to C13. E1 to E3 came from this spec and are accepted there.

**Problem (observation, by reading).** When vuretro stops in the middle of an install, the half-made folder stays for ever. It can take many GB, it is in no list with a button, and its name cannot be used again.

| ID | Requirement and criterion | Test |
|---|---|---|
| REQ-LO-10 | An install at work and one that did not finish are told apart. (a) Given an install is running, Then its folder is not offered. (b) Given vuretro ended or crashed during it, Then it counts as not finished at once. (c) Given the disk cannot tell, Then it counts as at work. (d) Given the install was started by an older vuretro, which does not hold the file, Then it counts as at work until the file is more than 24 hours old | (a) C1; (b) C6, C7; (c) E1; (d) `a_mark_of_an_older_vuretro_is_unfinished_only_after_a_day` |
| REQ-LO-11 | Given an install that did not finish, When the person opens Settings > Data > Disk space, Then it is listed in its own group, "Installs that did not finish", with its size and Clean. It is not listed when the library is not known completely, when a library game uses the folder, or when the folder has the mark `kept` (SEC-AUDIT-1.3) | C1, C5 |
| REQ-LO-12 | **Nothing is deleted without the person's click and yes.** (a) Given an install that did not finish, When vuretro starts, or Disk space is opened, Then no file is deleted. (b) Given Clean was pressed, When the person cancels the question, Then nothing is deleted | (a) C8; (b) E2 |
| REQ-LO-13 | The question names the folder and the room it gives back. It says that the install did not finish, that the file or folder it was installed from is not touched, and that saves are deleted too if the game was already played from its installer. The words are the Designer's | C11 |
| REQ-LO-14 | Clean refuses, deletes nothing and ends no program, (a) while an install holds the folder, (b) while a program of that Windows, or `winetricks` or a program it started, runs, or when this cannot be found out. The message says to close the installer first. (c) Given the install finished after the list was shown, When the person confirms Clean, Then it is refused, the game is untouched, and the message says that a game of the library uses the folder. (d) Given the folder is in another state than the list showed (left behind, did not finish), Then it is refused and the list is measured again | (a) C3; (b) C4, `a_folder_is_not_cleaned_while_winetricks_works_in_it`; (c) `a_game_that_is_finished_while_clean_waits_is_not_deleted`; (d) `clean_refuses_a_folder_that_is_not_what_the_list_said` |
| REQ-LO-15 | Given the person said yes, Then only the folder of that install is deleted. The installer, disc image, archive or game folder it came from is untouched, and so is everything that a link inside the folder points to, the person's own folders included. If the deletion stops halfway, or a failed install cannot be taken back whole, what is left is still an install that did not finish: same group, same checks at the next Clean | C2 (link `i:`); E3 (a link to a folder of the person); `a_deletion_that_stops_halfway_keeps_the_mark`; `a_failed_install_that_cannot_be_taken_back_stays_unfinished` |
| REQ-LO-16 | Given an install under a name whose folder is there and holds the file `installing`, Then the install does not start and the folder is unchanged. (a) If Disk space lists that install as one that did not finish (REQ-LO-11), the message says so, and says to choose another name, or to clean it in Disk space if it is listed there. (b) Otherwise (at work, a disk without locks, `kept`, or a library that is not known completely) the message is the one of the exception to REQ-LO-01 (N29): the folder is still there, may hold saves, where it is, and to choose another name. It does not name Disk space | (a) C9; (b) C13 |
| REQ-LO-17 | Given a game that is in the library and still has the old file `installing`, Then it is never offered and can be played as usual | C5 |
| REQ-LO-18 | Cancel of a running install works as before | C10 |
| REQ-LO-19 | **No mark, no install**, so that a running install is never offered for cleaning. Given the file `installing` cannot be made, written or held, When an install is started, Then it does not begin, no program of Wine is started, the message says that vuretro cannot write in its data folder and why, and only the empty folder it has just made is taken back. On a disk without locks the install goes on and counts as at work (REQ-LO-10 c) | C12; E1 (no locks) |

Tests that came from this spec: **E1** the lock cannot be asked for: at work, not offered. **E2** Cancel in the question calls nothing (page test). **E3** a link in the folder's Windows to a folder outside, with a file in it: the file is there after Clean.

What it does not do: an unfinished install with the mark `kept` is never offered, so its room stays taken (Q-09). An install is not continued; it starts again from the beginning. Files that an installer with access to the whole computer wrote elsewhere stay.

## Acceptance criteria (each is checked by a test or a screenshot)
| ID | Check |
|---|---|
| REQ-RM-01..04 | existing tests (wine_installer, core service) stay green (weak: no test named per requirement; open point Q-01) |
| REQ-RM-08 | test: hostile names `..`, `a/b`, ``, `/etc/passwd`, `../../x`, `C:\x`, a very long name give an id of `[a-z0-9-]+`; `remove_installed` with such an entry deletes only a direct child of `native/pc` and a sibling folder outside it (and the `native` folder) survives |
| REQ-RM-05..07 | UI unit test of the wording (`removeCopy` in `library.js`); screenshot `confirm-remove` of the real page (mock backend) |
| REQ-LO-01, 02, 04 | storage test: report with three folders (one used, one left behind, one installing); core test: the list of library Windows games reaches the adapter |
| REQ-LO-03 | core test: a linked folder that is not a folder gives "library unknown"; storage test: unknown library lists none and refuses to clean |
| REQ-LO-03, 03a to 03i | L1 to L10 of TD-SCAN-UNREADABLE-1, as named at each line |
| REQ-LO-05, 08 | screenshots `data-leftover` and `confirm-clean-leftover`; wording kept by a UI test |
| REQ-LO-06 | storage tests: `..`, `a/b`, `/`, an empty name, `UPPER`, a name with a dot, a folder a library game uses, a link to a folder outside, a file, a folder with a running program (a process that holds its path) are all refused and nothing outside is touched; N28: a folder with a part that cannot be deleted is refused and every file is still there |
| REQ-LO-07 | storage test: the folder is gone, the size is returned, a link inside it is removed and its target is intact; a second Clean of the same name returns 0 |

## Open points (added 2026-12-23 by the BA, DOCREF-SPECFIX-1)
The BA has not adopted this Engineer-written spec yet: the points below must be settled first. No criterion was invented here.

| ID | Point | Source | Who answers |
|---|---|---|---|
| Q-01 | The criterion of REQ-RM-01..04 is only "existing tests (wine_installer, core service) stay green". That is weak: it does not name a test per requirement, nor say what each test checks (folder deleted for each kind of entry; nothing deleted when the library file stays or for another system; the error reported per game; no error for a game with no folder). The Tester's DEF-012 r1 report (docs/05-quality/reports/tester/2026-12-07-test-DEF-012-r1.md) is the likely source of the test names; the BA has not read it for this purpose. | observation (this file) | BA writes the criteria from the named tests, the PM confirms; Tester checks they exist |
| Q-02 | Adoption: the file says "the PM or BA confirms it" and `author-role` is `engineer` in the BA's folder. The BA adopts it (author-role becomes `ba`) only after Q-01 is closed and the PM agrees. | observation (this file); DOC-REF-1 register X-08 | BA and PM |
| Q-03 | Approval: the user made the decisions Q1 = b and Q2 = a on 2026-12-07, but no approval of the spec text is recorded. | observation | the user (via the PM) |
| Q-04 | SCAN-UNREADABLE-1: an empty folder of an unplugged drive can still hold `.DS_Store` or a system folder. Rule U3 says "nothing in it at all", so it would count as read and the games would be offered. **Closed: yes, only files count (03h).** | BA, reading of the design | TA, 2026-12-28 |
| Q-05 | SCAN-UNREADABLE-1: the person cannot learn which folder or link blocks the cleaning. **Closed: in the log now (03i); to the person with the later row for the library page.** | BA, reading of the design | TA, 2026-12-28 |
| Q-06 | SCAN-UNREADABLE-1: `roms/` is there but empty, no folder is linked, and `native/pc` has game folders. Every one would be offered. It is right if the person removed all games, and wrong if `roms/` was emptied or is an unmounted drive. **Closed: it counts as not known (03c); the last leftovers are then not offered.** | BA, reading of the design | TA, 2026-12-28 |
| Q-07 | (Part D) **Answered.** Does the "name taken" message send the person to Disk space when the folder is not offered there? Two messages now. The first still says "if it is listed there", because the installer cannot tell whether the library is known completely (REQ-LO-16). | design, rule 5 and section 3 | the TA, 2026-12-28 |
| Q-08 | (Part D) **Answered.** What if `installing` cannot be written? The install does not start (REQ-LO-19). Today the error is ignored (`wine_installer.rs:3791`), and a running install could be offered as "left behind". | design, rule 6 | the TA, 2026-12-28 |
| Q-09 | (Part D) **Answered.** An unfinished install that SEC-AUDIT-1.3 marked `kept` is not offered; accepted, only room is lost. | design, rule 7 | the TA, 2026-12-28 |

## Proposed priority (awaiting stakeholder)
This spec had no M/S/C priority. The BA's proposal only; not decided.

| Requirement | Proposed | Reason |
|---|---|---|
| REQ-RM-01..04, 08 | M | The defect fix (DEF-012) and the path-safety rule |
| REQ-RM-05..07 | M | The user's decision Q1 = b (say that saves are lost, Cancel by default) |
| REQ-LO-01..08 | M | The user's decision Q2 = a; REQ-LO-03, 04, 06 guard against deleting a game in use |
| REQ-LO-09 | M | No regression of the other Disk space rows |

## Not decided here
Nothing was open when the Engineer wrote this; see "Open points" above for what the BA added on 2026-12-23. The Engineer chose: no ADR (no stored format or API changes: the two Tauri commands keep their names and arguments; the list the app builds from the library is passed inside the app, between the core and the adapter).

## Known limit
Detecting "running" is by the command lines of processes (`ps`), like the engine copies. A game of a removed folder that was started in another way and holds no path of the folder in any command line is not seen; the person is also told in the question to close games first.
