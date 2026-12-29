---
id: research-memory-cards-in-backup
status: final
date: 2026-12-29
author-role: domain-expert
sources: [flyinghead/flycast, libretro/parallel-ps2, libretro/docs]
links: [BACKUP-SYSTEM-1, BACKUP-WORDS-1, CD-046]
---

Role: domain-expert

# BACKUP-SYSTEM-1: where the Dreamcast and PS2 memory cards lie, and what may go into a backup

For the BA to file (proposed name: `2026-12-29-research-memory-cards-in-backup.md`). Item: BACKUP-SYSTEM-1 with BACKUP-WORDS-1, CD-046 section 12.

**Nothing was run:** no core, no game, no build, and the app's data folder was not looked at. "Confirmed" below means read in source or in the core's documentation, never seen on a Mac.

**Marks**
- **C-app**: confirmed in this repository at 8640b5d2.
- **C-src**: confirmed in the core's public source, read 2026-12-29.
- **C-doc**: confirmed in the libretro documentation page.
- **A**: assumed, or general knowledge.

**Sources**
- Dreamcast: `flyinghead/flycast` master, latest commit fca27f0a.
- PS2: `libretro/parallel-ps2` master, tree a28c11ea. `libretro/ps2` now redirects there, and it still builds a core named `pcsx2`.
- `libretro/docs`: `flycast.md` and `lrps2.md`.
- No code was copied.

**Limit:** the app downloads nightly cores from the buildbot (C-app). The core on a person's Mac can be older than the source I read.

## Short answer

1. **The Dreamcast path in our papers needs a correction.** The cards are `system/dc/vmu_save_<port>.bin`, not `system/vmu_save*`. The PS2 folder `system/pcsx2/memcards/` is right.
2. By default the names are fixed and few: 8 possible files for Dreamcast and 8 for PS2. **Use an exact list of names, not a folder or a prefix.**
3. The per-game options put the cards in `saves/`, which a backup already holds.
4. A backup or restore of the cards must not happen while a game of that console runs. A restore during play can damage the card.
5. A restore replaces a whole card, so the saves of all games on it. The safety copy made before a restore must hold the cards too.

## 1. Names, sizes, folders and options

The app offers one core for each console, with no alternative: `flycast_libretro` and `pcsx2_libretro` (C-app, `systems.json`). The runner gives every core `<data>/system` and `<data>/saves` (C-app, `runner/src/main.rs`, `frontend.rs`).

### Dreamcast (Flycast)

| Fact | Mark |
|---|---|
| Default ("Per-Game VMUs" disabled): `system/dc/vmu_save_<port>.bin` | C-src, C-doc |
| `<port>` is A1, B1, C1, D1, and also A2, B2, C2, D2 when the second slot of a controller is set to a VMU. By default slot 1 is a VMU and slot 2 a rumble pack, so normally at most four files | C-src. The documentation page names only the four |
| Size: exactly **131,072 bytes** each, the raw card without a header | C-src |
| A card missing at the start is created already formatted. An all-zero file is formatted again | C-src |
| Option `flycast_per_content_vmus` = `VMU A1`: only A1 becomes per game. The other ports stay shared in `system/dc/` | C-src |
| The same option = `All VMUs`: all ports become per game | C-src |
| Per-game name: `saves/<game id>.<port>.bin`. Older name, still read: `saves/<ROM name>.<port>.bin` | C-src |
| A slot set to "DreamPotato" can keep its card on another program. That card is then not in our files | C-src (option text) |
| There is no folder-type card | C-src |

### PS2 (pcsx2, "LRPS2")

| Fact | Mark |
|---|---|
| Default (`pcsx2_shared_memory_cards` = enabled): `system/pcsx2/memcards/Mcd001.ps2` (slot 1) and `Mcd002.ps2` (slot 2) | folder C-doc and C-src; names C-src |
| With a multitap switched on, also `Mcd-Multitap1-Slot02.ps2` to `Slot04.ps2`, and the same for `Multitap2` | C-src |
| A new card is 8 MB: exactly **8,650,752 bytes** (8 x 1,081,344, with the error-correction bytes) | C-src |
| A person can put another card there under the same name. The core takes its size as it is, and treats 131,072 bytes as a PlayStation 1 card. Other PS2 sizes are multiples of 1,081,344 | first part C-src; the multiples follow from the format (A) |
| Option = disabled: `saves/<ROM name>.ps2`, one card per game; slot 2 is off | C-src |
| Folder memory cards: **not supported**; removed from this core on 2024-04-20 | C-src (history) |
| Core builds before today's source may have used other names or folders. The documentation calls the `system` cards "legacy" | A, not traced |

**Changing either option moves nothing.** The old shared card stays where it is, so both kinds can exist at once. The backup should therefore look for the shared cards **whatever the option says**.

## 2. What must never go in or out

| File | What it is | In a backup |
|---|---|---|
| `system/dc/dc_boot.bin`, `dc_flash.bin`, `dc_bios.bin`, `*.zip` | BIOS and flash dumps | never |
| `system/dc/dc_nvmem.bin` | Dreamcast system flash as the core keeps it, 131,072 bytes | **no**, see below |
| `system/dc/data/`, `textures/`, `texdump/`, pictures, shader cache | working files | no |
| `system/pcsx2/bios/*` | BIOS (`.bin`, `.rom1`, `.rom2`, `.erom`), console memory (`.nvm`), controller version (`.mec`) | never |
| `system/pcsx2/cheats*`, `cache/`, `resources/` | cheats and working files | no (not approved) |
| `system/pcsx2/DEV9hdd.*` | hard disk image, only with that option on; the size in the source starts at 40 GiB | no (not approved) |
| `system/pcsx2/memcards/*.id` | 8-byte identity of a card for copy protection. The core only reads it; a person puts it there | no (proposal) |

### Rule precise enough to test (proposal)

An entry of `system/` goes into a backup, or is written by a restore, only if **all** of these hold. Everything else under `system/` is ignored, in both directions.

1. The path relative to the data folder matches one of these exactly, case-sensitive, with nothing before or after:
   - `^system/dc/vmu_save_[A-D][12]\.bin$`
   - `^system/pcsx2/memcards/Mcd00[12]\.ps2$`
   - `^system/pcsx2/memcards/Mcd-Multitap[12]-Slot0[234]\.ps2$`
2. It is a regular file, not a link or a folder.
3. The size fits:
   - Dreamcast: exactly 131,072 bytes.
   - PS2: 131,072 bytes, or a multiple of 1,081,344 from 8 times upward. The upper limit is the TA's choice.

**Why both name and size are needed**
- `dc_nvmem.bin` has the same size as a VMU, so size alone cannot tell them apart.
- A PS2 BIOS renamed to `Mcd001.ps2` is refused by size: 4 MiB and 8 MiB are not multiples of 1,081,344.
- A 131,072-byte Dreamcast flash dump renamed to `vmu_save_A1.bin` would pass. I see no accidental way for that to happen.

**Must be refused, for the tests**
- `system/dc/dc_nvmem.bin`, `system/dc/dc_flash.bin`, `system/dc/dc_boot.bin`
- `system/vmu_save_A1.bin` (wrong folder), `system/dc/vmu_save_E1.bin`, `system/dc/vmu_save_A1.bin.bak`
- `system/pcsx2/bios/x.nvm`, `system/pcsx2/memcards/bios.bin`, `system/pcsx2/memcards/Mcd001.id`
- `system/neogeo.zip`

**Open point:** a card of the wrong size (a damaged save) would be left out. The person should be told, not left to believe it was saved.

### Does the Dreamcast flash hold user data?

**Yes, a little, but I know of no game progress in it.**
- It holds the clock, language, sound and auto-start settings, the network settings (account name, password, phone number, e-mail) and a console ID (C-src). The core fills these with placeholders; a person or an online game can put real ones there (A).
- The core sets the clock at every start, and the language and region from its options. It makes a new file if there is none (C-src).
- **Recommendation: leave it out.** It can hold a password, and it may derive from a person's console dump (A). The cost is that a person who set up online play enters it again.
- The PS2 `.nvm` is the same kind: console settings and identity, stored beside the BIOS (C-src). Leave it out.

## 3. When the card is written, and copying or restoring during play

| | Dreamcast | PS2 |
|---|---|---|
| Card held in memory during play | yes, all of it (C-src) | yes, all of it (C-src) |
| Written | at each write by the game, only the changed piece, in place (C-src) | the same (C-src) |
| Last piece can wait in a buffer until the next write or the close | yes (C-src for no flush after a write; A for the exact macOS behaviour) | yes, through a 64 KiB buffer (C-src; same A) |
| Also at close | the file is closed | 8 bytes at offset 0x210 are written again, then closed (C-src) |
| After a save state is loaded | the next save writes the **whole** card of that state (C-src) | the state does not hold the card (earlier report) |

This refines the report of 2026-12-28, which says PS2 writes go to the file "at once". The core asks for that, but its file layer buffers.

- **Backup during play:** does not harm the real card. The copy can lack the last pieces or catch a save half done, so **the copy can be damaged** for one game or, if the card's file table was being written, for more.
- **Restore during play:** **can damage the card.** The restore empties and rewrites the same file in place (C-app, `archive.rs`), while the core keeps the old card in memory and its file open. The next save puts old pieces into the restored card. The result is a mix, for all games on it.
- With a write-beside-and-rename restore, the running game would go on writing to the replaced file. The restored card stays whole, but that session's later saves are lost.
- `create_backup` and `restore_backup` in `service.rs` have **no check for a running game** (C-app). I did not check whether the screen blocks it.

**Proposed rule:** while a Dreamcast or PS2 game runs, refuse a restore, and either refuse a backup or say clearly that the cards are left out. The simplest rule for a person is "close the game first" for both. After the game's process has ended, the files are complete.

## 4. What a restore replaces, and sharing

- One file is one card. Restoring it **replaces the saves of every game on that card**, including games saved after the backup was made. Merging single saves is not possible with a file copy.
- Cards that are not in the backup should stay untouched.
- **The safety copy** (`backups/before-restore-<time>.zip`) uses the same list as a backup (C-app). It must include the cards, or a restore cannot be undone.
- The current restore message promises that "BIOS files … are not touched" (C-app). That stays true with the rule above. It should add that the memory cards of Dreamcast and PS2 are replaced for all games.
- Dreamcast save states hold the whole card. After a restore, loading an older state brings the older card back at the next save (C-src).

**Older backups and older apps**
- An old backup has no `system/` entries, so the cards stay as they are.
- An app from before this change skips `system/` entries silently (C-app, `ALLOWED`). A new backup restored there **loses the cards without a word**. Whether to raise the format number, which makes old apps refuse the file, is for the TA and the BA.

**Between cores and versions**

| Case | Answer |
|---|---|
| Dreamcast card, libretro Flycast and standalone Flycast | same name and the same 131,072-byte layout, so exchangeable (C-src; not tried) |
| PS2 card, this core and standalone PCSX2 | the `.ps2` file of 8,650,752 bytes is the usual PCSX2 file card (A). Not PCSX2's folder cards |
| Between versions of one core | card layouts are those of the real consoles, so expected to be stable (A) |
| Between Mac, Windows and Linux | plain bytes, so expected to work (A) |
| Dreamcast and PS2 with each other | no |

## 5. Other consoles with saves outside `saves/` (list only, not approved work)

**In the system folder**

| Console, core | What | Mark |
|---|---|---|
| DS, `melonds` | `firmware.bin`: when a game or the firmware changes user settings, the core writes them into the person's own BIOS file. Settings, not game saves | C-src |
| DS in DSi mode, `melonds` | `dsi_nand.bin` can hold saves of DSi software | file name C-src; saves in it A |
| PS2 | `DEV9hdd.*`, only with the hard disk option on | C-src |

**No default core of another console was found to keep normal game saves in the system folder.** GameCube, 3DS, PSP, current MAME and blueMSX use the save folder when the frontend gives one, and ours does (C-src for the folder choice). The remaining cores rest on the report of 2026-12-28; I did not read them again.

**Neither in `saves/` nor in `system/`, so also missed**

| Console, core | What | Mark |
|---|---|---|
| Amiga, `puae` | writes to the person's own disk image by default | earlier report |
| MSX, `fmsx` (alternative core) | builds `<ROM name>.sav` beside the ROM for cartridges with save memory | C-src; not tried |

## 6. Corrections to pass on

1. Backlog row and this task: "`system/vmu_save*`" should be `system/dc/vmu_save_*.bin`.
2. `USAGE.md` line 328 says the Dreamcast cards are "files whose names begin with `vmu_save`" in the `system` folder. Its advice to copy the whole folder works, but it should name `system/dc/`. The paragraph must change anyway when this item ships.
3. The comment and test in `backup.rs` say nothing from `system/` is ever in a backup. The spec should replace that with the exact list.

## 7. Facts for the words (BACKUP-WORDS-1)

- **Not in a backup:** the saves of Windows games and of Steam games (CD-046, P-34 = B).
- **In a backup after this item, when "Game saves and save states" is ticked:** the shared memory cards of Dreamcast and PS2.
- **"All console saves are in it" would be too wide**, because of Amiga disks and fMSX (section 5).

## 8. Not verified, and the cheapest checks

| Not verified | Check |
|---|---|
| That the installed cores use these names and sizes | The user starts one Dreamcast and one PS2 game, saves, closes it, then looks with File ▸ Show BIOS Folder |
| That a restored card is read again | Save, back up, delete the save in the game, close, restore, start the game |
| Where older PS2 core builds kept cards | Only if a person reports a missing card |
| The effect of a restore during play | Reasoned from source. No need to try it if the app refuses it |
