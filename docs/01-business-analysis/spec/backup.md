---
id: SPEC-BACKUP
status: review (not seen by the user; the choices in "Choices for the final review" are taken on recommendation)
date: 2026-12-29
author-role: ba
sources: docs/04-wbs/backlog.md (BACKUP-SYSTEM-1, BACKUP-WORDS-1); docs/06-governance/decisions/CD-046.md section 12 (P-34 = B); docs/01-business-analysis/reports/domain-expert/2026-12-29-research-memory-cards-in-backup.md; docs/01-business-analysis/spec/play-lock.md, game-saves.md; BA read of the code on branch design/BACKUP-SYSTEM-1, not run (crates/core/src/backup.rs, service.rs, model.rs; crates/library/src/adapters/archive.rs; src-tauri/src/commands/backup.rs; ui/src/components/Backup.svelte)
links: BACKUP-SYSTEM-1, BACKUP-WORDS-1; docs/04-wbs/context/BACKUP-SYSTEM-1.md; docs/09-user-guide/USAGE.md ("Backup, restore and export")
---
# A backup holds the Dreamcast and PS2 memory cards, and says what it does not hold

**Decided by the user (2026-12-29, P-34 = B, "Đồng ý cả ba câu, làm luôn"):** the memory cards go into **Back up…**, and the box says clearly that a backup does not hold the saves of Windows and Steam games. Those saves are not added. Cards of other consoles are not approved work.

**Read this first (observation).** In today's app a person cannot start a Dreamcast or PS2 game: 3D systems are locked (`HARDWARE_RENDERER = false` in `service.rs`; `blocked_reason` in `model.rs`; USAGE, "3D systems"). So vuretro itself does not normally make these cards yet. The item protects cards a person copied in, and is ready for the day these systems are unlocked. The words help everybody now. The backlog row and P-34 do not mention this: see Q-01.

**Sourcing.** "decision" = the user's; "documentation" = the domain expert's report, read in the source of the cores, not run; "observation" = read in our code, not run; "hypothesis" = proposed, with a question or choice ID. The BA read no source of a core.

## Words
- **Shared card**: a memory card file that all games of the console use, in the `system` folder of the data folder.
- **Card name**: a path of REQ-BACKUP-01. **Good card**: a card name that also passes the checks of kind and size.
- **Safety copy**: `backups/before-restore-<time>.zip`, made before a restore.
- **Tick**: the box "Game saves and save states".

## Today (observation)
- A backup is a zip with a manifest (`format` 1) and files under `data/`. It takes `settings.json`, `library.json`, `config`, `dats`, with the tick `saves`, and with the second tick `covers`. Nothing from `system/` goes in.
- A restore skips, without a word, every entry outside that list. Files that are not in the backup stay. A manifest with a higher format is refused: "this backup was made by a newer Vuretro … update the app to restore it".
- The safety copy always has the saves. If it cannot be made, nothing is restored.
- Settings and library are replaced in one step. Every other file is emptied and written in place.
- Neither the page nor `create_backup` / `restore_backup` looks at whether a game is open.
- The box says that games and BIOS files are left out. It says nothing about Windows and Steam saves.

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
| PS2 (2 names) | `system/pcsx2/memcards/Mcd00[12].ps2` | 131,072; or a multiple of 1,081,344, from 8,650,752 to the upper limit (Q-03) |
| PS2 multitap (6 names) | `system/pcsx2/memcards/Mcd-Multitap[12]-Slot0[234].ps2` | as above |

It is also a regular file: not a link, not a folder.

| ID | Criterion |
|---|---|
| 01a | Given all 16 names as good cards and the tick, When a backup is made, Then it holds all 16, byte for byte |
| 01b | Given each file of the refused list, with any size (also that of a card), When a backup is made, Then none is in it |
| 01c | Given a zip that holds each file of the refused list under `data/`, When it is restored, Then none is written and a file of that name on the disk is unchanged |
| 01d | Given a PS2 card of 131,072, 8,650,752 or 17,301,504 bytes, Then it is good. Given 0; 131,071; 1,081,344; 4,194,304; 8,388,608; or 8,650,753 bytes, Then it is not |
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
| 03e | The notice does not vanish by itself before the person can read it, also when the page reloads after a restore |
| 03f | Given a good card that cannot be read, Then the backup fails with a message and leaves no file, as for any other file today |

### REQ-BACKUP-04: A restore replaces whole cards, safely (documentation; 04e and 04f hypothesis)
| ID | Criterion |
|---|---|
| 04a | Given card A1 on the disk and another A1 in the backup, When it is restored, Then A1 equals the one in the backup, byte for byte. Nothing is merged |
| 04b | Given a card on the disk that is not in the backup, Then it is unchanged |
| 04c | Given good cards on the disk, When any backup is restored, Then the safety copy holds them all, and restoring the safety copy brings them back byte for byte |
| 04d | Given the safety copy cannot be made, Then nothing is restored (as today) |
| 04e | (Q-04) Given writing a card stops halfway (full disk, crash), Then the file on the disk is the whole old card or the whole new one |
| 04f | (Q-05) Given a card on the disk that is not good, so that the safety copy cannot hold it, and a good one in the backup, When it is restored, Then the old file is not lost: it is kept under another name and the person is told where |
| 04g | Given a link at the place of a card or of a folder on its way, Then nothing outside the data folder is written |

### REQ-BACKUP-05: The question before a restore tells the truth about cards (decision to protect saves; words by the Designer)
| ID | Criterion |
|---|---|
| 05a | Given the backup holds at least one good card, Then the question says, before the person agrees: the memory card of that console is replaced as a whole; the saves of **all** its games on it are replaced, also those made after the backup. It names only the consoles whose cards are in the file |
| 05b | Given the backup holds no good card, Then the question does not say that cards are replaced |
| 05c | The question still says that a copy of the current state is made first; given 05a, that this copy has the cards |
| 05d | When the person cancels, Then no file is changed and no safety copy is made |
| 05e | The question says that the saves of Windows and Steam games are not in a backup and are not changed |

### REQ-BACKUP-06: Older and newer backups (source: backlog draft (3) for 06a; documentation for 06b)
| ID | Criterion |
|---|---|
| 06a | Given a backup made before this item (format 1, no `system/` entries), When it is restored, Then everything in it is restored as today, the cards on the disk are unchanged, and there is no message about cards |
| 06b | Given a backup **with** a card and an app from before this item, When the person restores it there, Then that app does not report success while it leaves the cards out. Old apps cannot be changed; they refuse a higher format before anything is touched |
| 06c | (hypothesis, C-3) Given a backup **without** a card, Then an app from before this item can still restore it |

How the file says this (the format number, the `includes` list) is the TA's choice (Q-06).

### REQ-BACKUP-07: Close the game first (hypothesis, C-4; source: documentation, RULE-CARD-04)
What PLAY-LOCK-01 gives (observation): one place for the open or starting game, of every kind, held until its process has ended, and `playing` in the overview, also for a Windows game that Play is still setting up. It locks Play only; its spec does not mention backup or restore.

| ID | Criterion |
|---|---|
| 07a | Given a game of any kind is open or starting, When the person presses **Back up…** or **Restore…**, Then no file window opens, nothing is written, and a message names the game and says to close it first |
| 07b | Given the same, When the backend is asked directly (a game started after the page looked), Then `create_backup` and `restore_backup` refuse before they write anything: no zip, no safety copy |
| 07c | Given a backup or restore is working, When Play is pressed for any game, Then the game does not start and a message says why. After the work ends, also with an error, Play works again |
| 07d | Given the game has ended in any way, Then both buttons work again without a reload |
| 07e | **Export…** and all other parts of the page work during a game as today |
| 07f | (Q-07) Given a preview of a Dreamcast or PS2 game is being made, Then no card is read or replaced in that moment |

### REQ-BACKUP-08: The words are honest (decision, BACKUP-WORDS-1)
| ID | Criterion |
|---|---|
| 08a | The **Back up** row says, without a click or hover and with the tick on or off, that the saves of Windows games and of Steam games are not in a backup |
| 08b | It says that the memory cards of Dreamcast and PS2 belong to the tick |
| 08c | No text of the app or the guide says that a backup holds "all" saves or "all console saves" |
| 08d | It still says that games and BIOS files are not included |
| 08e | The guide names the known exceptions: Amiga games that write to their own disk image, and MSX games with the fMSX core, whose save lies beside the game file (documentation) |
| 08f | Every sentence is true for both consoles as long as they are locked: it does not suggest that they can be played (Q-01) |

## Texts the Designer writes
| No. | Text | For |
|---|---|---|
| T1 | Description of the row **Back up**: what is in; not in: games, BIOS files, saves of Windows and Steam games | 08a, 08d |
| T2 | The tick, or a line under it: console games, with the Dreamcast and PS2 memory cards | 08b, 08c |
| T3 | Restore question: whole card, all games on it, also newer saves. Three forms: Dreamcast, PS2, both | 05a |
| T4 | Restore question: the line on what is replaced ("saves" becomes the saves of console games), Windows and Steam saves are not changed, the safety copy has the cards | 05c, 05e |
| T5 | Backup result: a card was left out (one, several) and what the person can do | 03a, 03b |
| T6 | Restore result: a card was not restored; it must outlive the reload, which comes after 0.9 s today | 03c, 03e |
| T7 | "Close <game> first", for Back up and for Restore; also while it is only starting | 07a |
| T8 | Play refused because a backup or restore is working | 07c |
| T9 | An unusable old card was kept, and where | 04f |

## Lines of the guide that change (after the build)
| Place | Change |
|---|---|
| USAGE.md 260 (`system/` in the folder table) | not only BIOS files: also the shared Dreamcast and PS2 cards |
| USAGE.md 268 | copying `saves/` alone does not keep the shared cards |
| USAGE.md 320 | the cards belong to the tick; "only the saves of console games are" gets the exceptions of 08e; close the game first |
| USAGE.md 323 | whole cards are replaced; the safety copy has them; close the game first; a card left out is told |
| USAGE.md 326 | from `system/` only the cards are written, never BIOS files |
| USAGE.md 328 | replaced: the cards **are** in a backup with the tick; exact places `system/dc/vmu_save_…bin` and `system/pcsx2/memcards/`; not for backups made before this version; the advice to copy the whole BIOS folder goes; an older Dreamcast save state brings the older card back |
| TROUBLESHOOTING.md 215 | "copy `saves/`" also needs the cards |
| `spec/game-saves.md`, Limits, "Shared memory cards" | "which vuretro's backup does not hold" is no longer true (BA, after the merge) |

USAGE.md 321, 322 and 324 and PC-INSTALL.md 278 stay true.

## Limits
- One game's save cannot be restored without the others on the card.
- A BIOS or flash dump that a person renamed to `vmu_save_A1.bin`, with exactly that size, passes. Name and size are all that is checked.
- The Dreamcast's own settings (`dc_nvmem.bin`: clock, language, network account) are not in a backup; the person enters online settings again.
- A Dreamcast save state from before the restore brings its older card back (RULE-CARD-05).
- A console game that was left open when vuretro quit is not known to the next start of vuretro, so REQ-BACKUP-07 cannot see it (from game-saves.md, "quitting vuretro leaves a console game open"; Q-08).
- A size check does not prove that the saves on a card are sound.
- Safety copies grow by up to the size of the cards; nothing deletes old ones today.

## Architecture note
No new component, process or port is needed: the rule belongs to `crates/core/src/backup.rs`, the zip work to `archive.rs`, the check for a running game to `service.rs`. The content of a backup, and probably its format or manifest, does change. That is a data contract, so the TA decides whether ARCHITECTURE.md or INTERFACE-SPEC.md needs an edit. The comments in `backup.rs` (above `ALLOWED`) and `service.rs` (above `create_backup`) stay true for BIOS files; they must name the cards.

## Tests
The test names are the TA's. At least: the list and the refused list as one table test on both ways (01); a round trip with cards, with a missing card and with a wrong size (02, 03, 04); an old backup kept as a fixed file (06a); a game open or starting, and Play during a restore, with fakes (07); the texts on the page with and without cards (05, 08). 06b is tested with the check of today: the manifest of a backup with a card is refused by the rule `format > 1`.

## Choices for the final review (on recommendation, not approved by the user)
| ID | Choice | Recommended | Other way |
|---|---|---|---|
| C-1 | Which tick takes the cards | "Game saves and save states"; no new box | a box of its own |
| C-2 | A damaged card (wrong size) | left out and told; the rest is saved | the backup fails; or the damaged card goes in |
| C-3 | A backup with a card in an older vuretro | the older app refuses the whole file and says "update the app"; a backup without a card still opens there | it restores the rest and loses the cards without a word |
| C-4 | A game is open | close it first, for Back up and Restore, for every kind of game: one simple rule. **Cost:** today a backup during a game is possible, and this ends | only for Dreamcast and PS2, or only for console games; but a restore under any open console game can also be overwritten when that game saves |
| C-5 | Amiga and fMSX exceptions | in the guide only | also in the box |
| C-6 | `dc_nvmem.bin` | left out (can hold a password) | in the backup |

## Open questions
| ID | Question | For | Blocks |
|---|---|---|---|
| Q-01 | Dreamcast and PS2 games are locked today, which P-34 did not say. Go on with the cards now, or build the words now and the cards when the systems are unlocked? **Recommendation: go on**: it is approved, it is small, and saves are then safe from the first day. The value today is small and the user should know it | PM, to tell the user | nothing; the approval stands |
| Q-02 | Do the installed cores use these names and sizes? The check of the domain expert (play, save, close, look in the BIOS folder) cannot be done in the app while the systems are locked | domain expert; when the systems are unlocked | the claim that it works with a real game, not the build |
| Q-03 | Upper limit of a PS2 card. BA's proposal: 69,206,016 bytes (64 × 1,081,344) | TA | 01 |
| Q-04 | Can the cards use the same one-step replacement as settings and library? | TA | 04e |
| Q-05 | Where is an unusable old card kept? BA's proposal: in `backups/`, beside the safety copy | TA | 04f, T9 |
| Q-06 | Format number, and how the question knows which cards are in the file | TA | 05a, 06 |
| Q-07 | A preview starts the core with the real `system` folder (`plan_covers`, observation) and does not check that the system is locked. Can it create or change a card? | TA | 07f |
| Q-08 | Can the app see a console game left open by an earlier vuretro? If not, it stays a limit | TA | nothing |

## Not verified
Nothing was run. The names, sizes and moments of writing come from the domain expert's reading of source code. That a restored card is read again by a game was not tried, and cannot be while the systems are locked.
