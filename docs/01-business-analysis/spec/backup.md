---
id: SPEC-BACKUP
status: review (revision 2: REQ-BACKUP-09 added, Q-01 and Q-03 to Q-08 answered; revision 3: REQ-BACKUP-10 and 09g added, 03f, 09a and 09d changed; the user chose the scope but has not seen this text; the choices in "Choices for the final review" are taken on recommendation)
date: 2026-12-29
author-role: ba
sources: docs/04-wbs/backlog.md (BACKUP-SYSTEM-1, BACKUP-WORDS-1, BACKUP-OVERWRITE-1); docs/03-design/BACKUP-SYSTEM-1/tech-design.md (with its section 9); docs/02-architecture/adr/ADR-018-backup-format-2-for-memory-cards.md (proposed); docs/06-governance/decisions/CD-046.md section 12 (P-34 = B); docs/01-business-analysis/reports/domain-expert/2026-12-29-research-memory-cards-in-backup.md; docs/01-business-analysis/spec/play-lock.md; docs/01-business-analysis/spec/game-saves.md; BA read of the code on branch design/BACKUP-SYSTEM-1, not run (crates/core/src/backup.rs, service.rs, model.rs; crates/library/src/adapters/archive.rs; src-tauri/src/commands/backup.rs; ui/src/components/Backup.svelte)
links: BACKUP-SYSTEM-1, BACKUP-WORDS-1, BACKUP-OVERWRITE-1, BACKUP-SAVES-SKIPPED-1; docs/03-design/BACKUP-SYSTEM-1/tech-design.md; docs/03-design/BACKUP-SYSTEM-1/screen-spec.md; docs/04-wbs/context/BACKUP-SYSTEM-1.md; docs/09-user-guide/USAGE.md ("Backup, restore and export")
---
# A backup holds the Dreamcast and PS2 memory cards, and says what it does not hold

**Decided by the user (2026-12-29, P-34 = B, "Đồng ý cả ba câu, làm luôn"):** the memory cards go into **Back up…**, and the box says clearly that a backup does not hold the saves of Windows and Steam games. Those saves are not added. Cards of other consoles are not approved work.

**Decided by the user (2026-12-29, "Làm cả thẻ nhớ", the answer to P-37 as the coordinator passed it on):** all of it now: the cards, the words, and the fix of a new backup that can destroy an older one (BACKUP-OVERWRITE-1, REQ-BACKUP-09).

**Read this first (observation).** In today's app a person cannot start a Dreamcast or PS2 game: 3D systems are locked (`HARDWARE_RENDERER = false` in `service.rs`; `blocked_reason` in `model.rs`; USAGE, "3D systems"). So vuretro itself does not normally make these cards yet. The item protects cards a person copied in, and is ready for the day these systems are unlocked. The words and REQ-BACKUP-09 help everybody now. P-34 did not say this, so the scope was asked again (P-37, Q-01).

**Sourcing.** "decision" = the user's; "documentation" = the domain expert's report, read in the source of the cores, not run; "observation" = read in our code, not run; "hypothesis" = proposed, with a question or choice ID. The BA read no source of a core.

## Words
- **Shared card**: a memory card file that all games of the console use, in the `system` folder of the data folder.
- **Card name**: a path of REQ-BACKUP-01. **Good card**: a card name that also passes the checks of kind and size.
- **Safety copy**: `backups/before-restore-<time>.zip`, made before a restore.
- **Tick**: the box "Game saves and save states".
- **Covered place**: what a backup takes: `settings.json`, `library.json`, `config`, `dats`; with the tick `saves` and the shared cards; with the second tick `covers`.
- **Whole backup**: the new file was read back without an error (09c). **Incomplete backup**: a whole backup that lacks something of a covered place, as 10a and 10b say. A backup with a tick off is not incomplete: the person chose that.

## Today (observation)
- A backup is a zip with a manifest (`format` 1) and files under `data/`. It takes `settings.json`, `library.json`, `config`, `dats`, with the tick `saves`, and with the second tick `covers`. Nothing from `system/` goes in.
- A restore skips, without a word, every entry outside that list. Files that are not in the backup stay. A manifest with a higher format is refused: "this backup was made by a newer Vuretro … update the app to restore it".
- The safety copy always has the saves. If it cannot be made, nothing is restored.
- Settings and library are replaced in one step. Every other file is emptied and written in place.
- Neither the page nor `create_backup` / `restore_backup` looks at whether a game is open.
- The box says that games and BIOS files are left out. It says nothing about the saves of Windows, Steam and native games.
- A native game gets no save folder from vuretro; it decides itself where it saves (TA, read in the code, no game run). A backup holds only the list of added native games, in `settings.json`.
- A new backup with the name of an older one empties the older one first. If the new one then fails, that file is deleted, so both are lost. The offered name has the date only, so a second backup on one day gets the same name.

## Rules of the domain (documentation)
| ID | Rule |
|---|---|
| RULE-CARD-01 | Dreamcast (Flycast): shared cards are `system/dc/vmu_save_<port>.bin`, port A to D and slot 1 or 2, always 131,072 bytes. The backlog row's `system/vmu_save*` is wrong |
| RULE-CARD-02 | PS2 (pcsx2): shared cards are in `system/pcsx2/memcards/`: `Mcd001.ps2`, `Mcd002.ps2`, and with a multitap `Mcd-Multitap1-Slot02.ps2` to `Slot04.ps2`, the same for `Multitap2`. A new card has 8,650,752 bytes. A PS1 card has 131,072; larger PS2 cards are multiples of 1,081,344. Cards that are folders are not supported by the core |
| RULE-CARD-03 | A core option can give each game its own card, in `saves/`. Changing the option moves nothing, so both kinds can exist |
| RULE-CARD-04 | The core holds the card in memory during play and writes the file in place. The file is complete when the game's process has ended |
| RULE-CARD-05 | A Dreamcast save state holds the whole card. Loading an older one after a restore brings the older card back |
| RULE-CARD-06 | The same folders hold BIOS and flash files. `dc_nvmem.bin` has the size of a Dreamcast card and can hold a network password |

## Requirements

### REQ-BACKUP-01: Only these files of `system/` go in or out (decision for the cards; documentation for the list)
The path, relative to the data folder, matches one of these in full, with the same upper and lower case:

| Console | Names | Size in bytes |
|---|---|---|
| Dreamcast (8 names) | `system/dc/vmu_save_[A-D][12].bin` | exactly 131,072 |
| PS2 (2 names) | `system/pcsx2/memcards/Mcd00[12].ps2` | 131,072; or a multiple of 1,081,344, from 8,650,752 to 69,206,016 (64 × 1,081,344; TA, Q-03) |
| PS2 multitap (6 names) | `system/pcsx2/memcards/Mcd-Multitap[12]-Slot0[234].ps2` | as above |

It is also a regular file: not a link, not a folder.

| ID | Criterion |
|---|---|
| 01a | Given all 16 names as good cards and the tick, When a backup is made, Then it holds all 16, byte for byte |
| 01b | Given each file of the refused list, with any size (also that of a card), When a backup is made, Then none is in it |
| 01c | Given a zip that holds each file of the refused list under `data/`, When it is restored, Then none is written and a file of that name on the disk is unchanged |
| 01d | Given a PS2 card of 131,072, 8,650,752, 17,301,504 or 69,206,016 bytes, Then it is good. Given 0; 131,071; 1,081,344; 4,194,304; 8,388,608; 8,650,753; or 70,287,360 bytes, Then it is not |
| 01e | Given a Dreamcast card of 0, 131,071 or 131,073 bytes, Then it is not good |
| 01f | The existing refusals still hold: `data/roms/…`, `data/cores/…`, `..`, absolute paths, drive paths, backslashes |

**Refused list, both ways:** `system/dc/dc_boot.bin`, `system/dc/dc_flash.bin`, `system/dc/dc_bios.bin`, `system/dc/dc_nvmem.bin`, `system/vmu_save_A1.bin`, `system/dc/vmu_save_E1.bin`, `system/dc/vmu_save_A3.bin`, `system/dc/VMU_SAVE_A1.BIN`, `system/dc/vmu_save_A1.bin.bak`, `system/dc/data/x.bin`, `system/pcsx2/bios/x.bin`, `system/pcsx2/bios/x.nvm`, `system/pcsx2/memcards/bios.bin`, `system/pcsx2/memcards/Mcd001.id`, `system/pcsx2/memcards/Mcd003.ps2`, `system/pcsx2/memcards/x/Mcd001.ps2`, `system/pcsx2/cheats/x.pnach`, `system/neogeo.zip`.

### REQ-BACKUP-02: The tick decides, not the core's option (documentation; the tick is choice C-1)
| ID | Criterion |
|---|---|
| 02a | Given shared cards on the disk and any value of `flycast_per_content_vmus` and `pcsx2_shared_memory_cards`, also none, When a backup is made with the tick, Then every good shared card is in it |
| 02b | Given cards of single games in `saves/`, Then they are in the backup as today, beside the shared ones |
| 02c | Given the tick is off, Then no card is in the backup |
| 02d | Given no card on the disk, Then the backup is made as today, with no message about cards, and no folder is created in `system/` |

### REQ-BACKUP-03: A card that is left out is told (hypothesis, C-2; source: documentation)
A card name that is not a good card is left out and the person is told. Names that are not card names are ignored without a word.

| ID | Criterion |
|---|---|
| 03a | Given `Mcd001.ps2` with a wrong size, When a backup is made with the tick, Then the rest is saved, and the result names the console and the file and says that it is not in the backup |
| 03b | The same when the card is a link or a folder, or when its folder exists and cannot be opened |
| 03c | Given a backup whose card entry has a wrong size, When it is restored, Then the card on the disk is unchanged, the rest is restored, and the result names the card that was not |
| 03d | Given a zip entry that declares a good size but holds more or fewer bytes, Then the card on the disk is unchanged and it is told as in 03c |
| 03e | The notice stays until the person closes it, or quits the app. It has no timer, and it is there again after every reload of the page until it is closed (revision 2, on the TA's ruling; C-11) |
| 03f | Given a card of a good name and size that cannot be read, When a backup is made with the tick, Then the rest is saved, and the card is left out and told as in 03a |

### REQ-BACKUP-04: A restore replaces whole cards, safely (documentation; 04e and 04f: BA's proposal, confirmed as possible by the TA)
| ID | Criterion |
|---|---|
| 04a | Given card A1 on the disk and another A1 in the backup, When it is restored, Then A1 equals the one in the backup, byte for byte. Nothing is merged |
| 04b | Given a card on the disk that is not in the backup, Then it is unchanged |
| 04c | Given good cards on the disk, When any backup is restored, Then the safety copy holds them all, and restoring the safety copy brings them back byte for byte |
| 04d | Given the safety copy cannot be made, Then nothing is restored (as today) |
| 04e | (Q-04) Given writing a card stops halfway (full disk, crash), Then the file on the disk is the whole old card or the whole new one |
| 04f | (Q-05) Given a card on the disk that is not good, so that the safety copy cannot hold it, and a good one in the backup, When it is restored, Then the old file is not lost: it is kept under another name and the person is told where. The place: `backups/before-restore-<time>-<file name>`. A file whose name differs only in upper and lower case counts as not good. If the old file cannot be kept, or a link or a folder is in the place of the card, it stays as it is, that card is not restored, and this is told |
| 04g | Given a link at the place of a card or of a folder on its way, Then nothing outside the data folder is written |

### REQ-BACKUP-05: The question before a restore tells the truth about cards (decision to protect saves; words by the Designer)
| ID | Criterion |
|---|---|
| 05a | Given the backup holds at least one good card, Then the question says, before the person agrees: the memory card of that console is replaced as a whole; the saves of **all** its games on it are replaced, also those made after the backup. It names only the consoles whose cards are in the file |
| 05b | Given the backup holds no good card, Then the question does not say that cards are replaced |
| 05c | The question still says that a copy of the current state is made first; given 05a, that this copy has the cards |
| 05d | When the person cancels, Then no file is changed and no safety copy is made |
| 05e | The question says that the saves of Windows, Steam and native games are not in a backup and are not changed |

### REQ-BACKUP-06: Older and newer backups (source: backlog draft (3) for 06a; documentation for 06b)
| ID | Criterion |
|---|---|
| 06a | Given a backup made before this item (format 1, no `system/` entries), When it is restored, Then everything in it is restored as today, the cards on the disk are unchanged, and there is no message about cards |
| 06b | Given a backup **with** a card and an app from before this item, When the person restores it there, Then that app does not report success while it leaves the cards out. Old apps cannot be changed; they refuse a higher format before anything is touched |
| 06c | (hypothesis, C-3) Given a backup **without** a card, Then an app from before this item can still restore it |

The TA proposes format 2 when a good card is in the file, else format 1 (Q-06, ADR-018; the user decides on the ADR in the final review). A safety copy that holds cards is then refused by an older app too.

### REQ-BACKUP-07: Close the game first (hypothesis, C-4; source: documentation, RULE-CARD-04)
What PLAY-LOCK-01 gives (observation): one place for the open or starting game, of every kind, held until its process has ended, and `playing` in the overview, also for a Windows game that Play is still setting up. It locks Play only; its spec does not mention backup or restore.

| ID | Criterion |
|---|---|
| 07a | Given a game of any kind is open or starting, When the person presses **Back up…** or **Restore…**, Then no file window opens, nothing is written, and a message names the game and says to close it first |
| 07b | Given the same, When the backend is asked directly (a game started after the page looked), Then `create_backup` and `restore_backup` refuse before they write anything: no zip, no safety copy |
| 07c | Given a backup or restore is working, When Play is pressed for any game, Then the game does not start and a message says why. After the work ends, also with an error, Play works again |
| 07d | Given the game has ended in any way, Then both buttons work again without a reload |
| 07e | **Export…** and all other parts of the page work during a game as today |
| 07f | (Q-07) Given a preview of a Dreamcast or PS2 game is being made, Then no card is read or replaced in that moment. The design goes further: no preview is made for these two consoles, also later when they are unlocked, and the page of core options does not start their games (C-10) |

### REQ-BACKUP-08: The words are honest (decision, BACKUP-WORDS-1)
| ID | Criterion |
|---|---|
| 08a | The **Back up** row says, without a click or hover and with the tick on or off, that the saves of Windows, Steam and native games are not in a backup (native games: revision 2, observation by the TA; the user's decision named Windows and Steam) |
| 08b | It says that the memory cards of Dreamcast and PS2 belong to the tick |
| 08c | No text of the app or the guide says that a backup holds "all" saves or "all console saves" |
| 08d | It still says that games and BIOS files are not included |
| 08e | The guide names the known exceptions: Amiga games that write to their own disk image, and MSX games with the fMSX core, whose save lies beside the game file (documentation) |
| 08f | Every sentence is true for both consoles as long as they are locked: it does not suggest that they can be played (Q-01) |

### REQ-BACKUP-09: A new backup never harms the older one (decision: the user, 2026-12-29; the way: TA)
In plain words: the new backup is written as a second file beside the older one, read back, and only then takes its name. So for a moment **the drive needs room for the old and the new file at once**. **Where no second file can be made in the folder, the backup is refused**; vuretro never writes over the older one instead. **An incomplete backup never takes the name of an older one**: it goes beside it as "(not complete)", and the older file stays (09g). The older one may hold the very saves that the new one lacks.

| ID | Criterion |
|---|---|
| 09a | Given an older backup of the chosen name, When the new backup fails at any point (full disk, the new file cannot be written, the drive it is written to is taken out, nothing at all can be read), Then the older one is byte for byte the same. Without an older one there is no file of that name. No half file stays, except after a crash or a drive taken out |
| 09b | Given a folder where no second file can be made, Then the backup is refused, the message says so and asks for another folder, and the older one is unchanged. The same when the chosen file is read-only: refused, unchanged |
| 09c | Given the new file cannot be read back whole, Then it does not take the name, the backup fails with a message, and the older one is unchanged |
| 09d | Given the new backup is whole and nothing is missing from it, Then it takes the chosen name in one step, also when an older one has it, and only then is the plain message "Backup saved" shown. An incomplete backup never gets that plain message (09g, 10a) |
| 09e | The same holds for the safety copy before a restore; if it fails, nothing is restored |
| 09f | When a backup fails and there was an older one of that name, Then the message says that the older one is unchanged. When there was none, it does not speak of one. When the room is not enough, it says that |
| 09g | Given a file has the chosen name and the new backup is incomplete, When the backup is made, Then that file is byte for byte the same; the new backup is in the same folder as `<name> (not complete).zip`, or, if that name is taken, `<name> (not complete 2).zip` and so on (a name that already ends so gets only the next number; one that is too long is cut before the bracket), and no other file is replaced; the message names the new file and says that the older one is unchanged. Given no file has the chosen name, Then the incomplete backup takes the chosen name, and the message does not speak of an older one. The refusals of 09b come first |

### REQ-BACKUP-10: Nothing is left out of a backup without a word (decision: the user, 2026-12-29, "Sửa luôn"; how: on recommendation)
| ID | Criterion |
|---|---|
| 10a | Given a file or a folder of a covered place cannot be read, When a backup is made, Then the rest is saved, and the result names each missing place (a folder that cannot be opened is one place) and says that it is not in the backup, until the person closes it. If nothing at all can be read, no backup is made and the message says so. **Until B5** the limit below holds |
| 10b | The same for a link inside a covered folder (it is not followed), for something there that is no file, folder or link, and for a covered place that is a link to a place that is not there, for example on a drive that is not connected. A covered place that is a link to a place that is there is followed: its files are in the backup. Not told: a file that was removed while the backup was made, a covered place that never existed, and vuretro's own `.icon` and `.tmp` files |
| 10c | Given an incomplete backup, When it is chosen for a restore, also on another computer, Then the question says what it does not hold, and that this stays as it is on this computer. With four or more places it names two and the number of the others. If the list in the backup cannot be read, it says that something is missing and that the list cannot be read. The restore is still possible |
| 10d | Given something is on this computer that the restore would replace and the safety copy does not hold, When the person agrees to the restore, Then nothing is restored, everything that was there is unchanged, and the message names the places (with four or more: two, and the number of the others). Given the safety copy lacks only things that the restore does not touch, Then the restore goes on. A memory card follows 04f instead |
| 10e | Given the backup holds cover pictures, When it is restored, Then the safety copy holds the cover pictures that were there before; one that it cannot hold follows 10d |

**Limit of 10a until B5.** The result is a message that goes by itself after 20 s (it waits while the pointer is on it). It names up to three places; with four or more it names two and the number of the others. For run B1b, 10a is met when this message is right. "Until the person closes it", with all names, is met only with B5. Until then the list also stands in the backup, and the question before a restore tells it again (10c).

## Texts the Designer writes
| No. | Text | For |
|---|---|---|
| T1 | Description of the row **Back up**: what is in; not in: games, BIOS files, saves of Windows, Steam and native games | 08a, 08d |
| T2 | The tick, or a line under it: console games, with the Dreamcast and PS2 memory cards | 08b, 08c |
| T3 | Restore question: whole card, all games on it, also newer saves. Three forms: Dreamcast, PS2, both | 05a |
| T4 | Restore question: the line on what is replaced ("saves" becomes the saves of console games), the saves of Windows, Steam and native games are not changed, the safety copy has the cards | 05c, 05e |
| T5 | Backup result: a card was left out (one, several) and what the person can do | 03a, 03b |
| T6 | Restore result: a card was not restored; it must outlive the reload, which comes after 0.9 s today | 03c, 03e |
| T7 | "Close <game> first", for Back up and for Restore; also while it is only starting | 07a |
| T8 | Play refused because a backup or restore is working | 07c |
| T9 | An unusable old card was kept, and where | 04f |
| T10 | Backup failed: not enough room; with and without an older backup | 09a, 09f |
| T11 | Backup refused: no second file can be made in this folder (choose another), or the chosen file is read-only; with and without an older backup | 09b, 09f |
| T12 | Backup failed: the new file could not be read back, or any other error; with and without an older backup | 09c, 09f |
| T13 | Backup made but incomplete: what is not in it; with an older backup of that name also the new file's name and that the older one is unchanged. The line in the restore question; the refusals (screen spec, 3c) | 09g, 10a to 10d |

T5 and T6 must be true for every reason, not only for a damaged card: a link or a folder in its place, and an old file that could not be kept (04f).

## Lines of the guide that change (after the build)
| Place | Change |
|---|---|
| USAGE.md 260 (`system/` in the folder table) | not only BIOS files: also the shared Dreamcast and PS2 cards |
| USAGE.md 268 | copying `saves/` alone does not keep the shared cards |
| USAGE.md 320 | the cards belong to the tick; "only the saves of console games are" gets the exceptions of 08e; the saves of Windows, Steam and native games are not in a backup (already said there: keep it); close the game first; a backup over an older one needs room for both, and the older one stays if the new one fails |
| USAGE.md 323 | whole cards are replaced; the safety copy has them; close the game first; a card left out is told |
| USAGE.md 326 | from `system/` only the cards are written, never BIOS files |
| USAGE.md 328 | replaced: the cards **are** in a backup with the tick; exact places `system/dc/vmu_save_…bin` and `system/pcsx2/memcards/`; not for backups made before this version; the advice to copy the whole BIOS folder goes; an older Dreamcast save state brings the older card back |
| TROUBLESHOOTING.md 215 | "copy `saves/`" also needs the cards |
| [game-saves.md](game-saves.md) (this folder), Limits, "Shared memory cards" | "which vuretro's backup does not hold" is no longer true (BA, after the merge) |

USAGE.md 321, 322 and 324 and PC-INSTALL.md 278 stay true.

## Limits
- A backup made before this version says nothing about what it lacks.
- One game's save cannot be restored without the others on the card.
- A BIOS or flash dump that a person renamed to `vmu_save_A1.bin`, with exactly that size, passes. Name and size are all that is checked.
- The Dreamcast's own settings (`dc_nvmem.bin`: clock, language, network account) are not in a backup; the person enters online settings again.
- A Dreamcast save state from before the restore brings its older card back (RULE-CARD-05).
- **A console game left open by an earlier vuretro.** When vuretro quits, the game stays open ([game-saves.md](game-saves.md)), and the next start does not know of it (TA, Q-08). REQ-BACKUP-07 cannot see it. A restore then leaves a whole card on the disk, but what that game saves later is lost; a backup can catch a card half written.
- **The cards were never tried with a real game** (Q-02): not the names, not the sizes, not that a restored card is read again.
- **A notice about a card that was not closed before the person quits the app is not shown again.** The kept card stays in `backups/`, and by the design `logs/data.log` has one line for each card.
- A size check does not prove that the saves on a card are sound.
- A card file whose name differs only in upper and lower case is not in a backup and is not told, although a Mac may give it to the core as the card. This is the one known exception to REQ-BACKUP-10.
- Until B5, the message about an incomplete backup goes after 20 s and names up to three places (REQ-BACKUP-10).
- As long as a place cannot be read, each backup under a name that is taken adds one more "(not complete)" file. Nothing deletes them; the person does.
- A backup over an older one needs room for both files for a moment. A drive with room for only one takes no backup under that name until the person makes room or moves the older one.
- After a crash or a drive taken out, a hidden file `.<name>….tmp` can stay beside the backup. By the design it goes at the next backup of the same name, a day later or more.
- Reading the new backup back takes longer, and does not prove that the drive keeps it.
- A restore that fails halfway can leave some cards new and others old. Each one is whole, and the safety copy has the good old ones.
- Safety copies grow by up to the size of the cards; nothing deletes old ones today.

## Where the design does not meet a criterion as written
Checked against the tech design, sections 1 to 9; read, not run. Everything not listed here is met on paper. One criterion was changed on the TA's ruling: 03e ("or quits the app").

| ID | Criterion | Difference | BA's recommendation |
|---|---|---|---|
| D-1 | 04f | If a later card cannot be written, the restore ends with an error, and the error does not carry `cards_kept`. The page then does not tell where an old card is that was already put aside; only `logs/data.log` has it | TA: the error says it too |
| D-2 | 02a, 04c | Good cards behind a folder that is a link are left out and told, also from the safety copy. Nothing is lost: a restore does not touch them | accept |
| D-3 | 03a, 03b | A folder that cannot be opened is told with the console, without file names | accept: the names cannot be known |
| D-4 | 05a | The question goes by the names and declared sizes in the zip. A card damaged inside is named in the question, and then told as not restored | accept: the error is on the careful side |
| D-5 | 02b | No test is named for cards of single games in `saves/` (09b and 09f now have O9 and O10) | TA or Engineer adds it |
| D-6 | 10a | Until B5 the message goes after 20 s and names up to three places | accept until B5; written down as a limit |

## Architecture note
No new component, process or port is needed: the rule belongs to `crates/core/src/backup.rs`, the zip work to `archive.rs`, the check for a running game to `service.rs`. The content of a backup and its format do change. That is a data contract: ADR-018 (proposed), and the TA updates DATA-DICTIONARY and INTERFACE-SPEC (design, section 6). The comments in `backup.rs` (above `ALLOWED`) and `service.rs` (above `create_backup`) stay true for BIOS files; they must name the cards.

## Tests
The tests are the O tests (09), the S tests and P8 (09g, 10), C1 to C15, G1 to G7 and P1 to P6 of the tech design, section 7; gaps: D-5. What they must cover at least: the list and the refused list as one table test on both ways (01); a round trip with cards, with a missing card and with a wrong size (02, 03, 04); an old backup kept as a fixed file (06a); a game open or starting, and Play during a restore, with fakes (07); the texts on the page with and without cards (05, 08). 06b is tested with the check of today: the manifest of a backup with a card is refused by the rule `format > 1`.

## Choices for the final review (on recommendation, not approved by the user)
| ID | Choice | Recommended | Other way |
|---|---|---|---|
| C-1 | Which tick takes the cards | "Game saves and save states"; no new box | a box of its own |
| C-2 | A damaged card (wrong size) | left out and told; the rest is saved | the backup fails; or the damaged card goes in |
| C-3 | A backup with a card in an older vuretro | the older app refuses the whole file and says "update the app"; a backup without a card still opens there | it restores the rest and loses the cards without a word |
| C-4 | A game is open | close it first, for Back up and Restore, for every kind of game: one simple rule. **Cost:** today a backup during a game is possible, and this ends | only for Dreamcast and PS2, or only for console games; but a restore under any open console game can also be overwritten when that game saves |
| C-5 | Amiga and fMSX exceptions | in the guide only | also in the box |
| C-6 | `dc_nvmem.bin` | left out (can hold a password) | in the backup |
| C-7 | No second file can be made in the folder, or no room for two | refuse, and keep the older backup | write over the older one, and risk it |
| C-8 | A new backup is read back before it counts | yes. **Cost:** it takes longer; the design aims at twice today's time at most | trust the write |
| C-9 | An unusable old card at a restore | kept in `backups/`, and told | not kept |
| C-10 | Previews of Dreamcast and PS2 games | none, also when the systems are unlocked, so that a preview never touches the card | previews on a copy of the cards: more work |
| C-11 | A card notice that is still open when the person quits | not shown again; it could be untrue by then | kept over a new start of the app |
| C-12 | Something cannot be read during a backup (design, 5) | the backup is made, and what is missing is told, also inside the backup | refuse until all can be read; one broken folder then stops every backup |
| C-13 | An incomplete backup when a file has the chosen name (design, 5a; 09g) | the older file stays, and the new one goes beside it as "(not complete)". **Cost:** more files in the folder | refuse, and keep only the older one; or replace it, and lose saves that only it has |
| C-14 | The safety copy lacks what a restore would replace (design, 6) | refuse the restore, nothing changed | go on without those files; or go on and lose them |
| C-15 | Cover pictures in the safety copy when the backup has some (design, 7) | yes. **Cost:** more room for a moment | as today: chosen pictures can be lost |

Decided by the user, so not in this table: the cards, the words, that a new backup must not harm the older one, and that the silent gaps are repaired now ("Sửa luôn"). C-3 is ADR-018.

## Open questions
| ID | Question | For | Blocks |
|---|---|---|---|
| Q-02 | Do the installed cores use these names and sizes? The check of the domain expert (play, save, close, look in the BIOS folder) cannot be done in the app while the systems are locked | domain expert; when the systems are unlocked | the claim that it works with a real game, not the build |
| Q-09 | On a Mac, an old `VMU_SAVE_A1.BIN` is put aside and `vmu_save_A1.bin` is restored in its place. Which name does the file have then? If it keeps the old one, the next backup leaves the card out without a word | Engineer; test C12 can show it | nothing; that one case |

**Answered**

| ID | Question | Answer |
|---|---|---|
| Q-01 | The systems are locked today: the cards now or later? | now (the user, 2026-12-29, "Làm cả thẻ nhớ") |
| Q-03 | Upper limit of a PS2 card | 69,206,016 bytes (TA) |
| Q-04 | One-step replacement for cards? | yes, as for settings and library; links are refused before it (TA) |
| Q-05 | Where is an unusable old card kept? | `backups/before-restore-<time>-<file name>` (TA) |
| Q-06 | Format, and how the question knows the cards | format 2 with a good card, else 1; the consoles come from the names and sizes in the zip (TA, ADR-018, proposed) |
| Q-07 | Can a preview create or change a card? | it cannot be ruled out, so none is made for the two consoles; the page of core options does not start their games either (TA). That the two cores tell their options without a game is an assumption; if not, that page is empty for them |
| Q-08 | Can the app see a game left open by an earlier vuretro? | no; it stays a limit (TA) |

## Not verified
Nothing was run. The names, sizes and moments of writing come from the domain expert's reading of source code. That a restored card is read again by a game was not tried, and cannot be while the systems are locked. The loss of an older backup was read in the code, not reproduced. The TA's answers come from reading, too, also the one on native games; network drives, Windows and Linux were not tried.
