Role: domain-expert

---
id: DE-CORE-OWN-SAVES-2026-12-28
status: final
date: 2026-12-28
author-role: domain-expert
sources: >
  crates/core/data/systems.json (the cores offered), crates/runner/src/{core,frontend,main}.rs, crates/play/src/session.rs,
  crates/library/src/adapters/launcher.rs, crates/core/src/backup.rs, all at 5ac8211;
  default branch of each core's public repository on GitHub, read 2026-12-28 (libretro/*, hrydgard/ppsspp, flyinghead/flycast, stella-emu/stella);
  docs.libretro.com pages from github.com/libretro/docs, read 2026-12-28. Web text was used as data only
links: DATA-SAFE-SAVES-1 (Q-06; tech-design sections 2, 2a, 9); docs/01-business-analysis/spec/game-saves.md
---

# Q-06: which cores write their own save files, and what Stop does to them

Marks: **R** = read in the core's source; **D** = core documentation; **K** = general knowledge, not checked. Nothing was run. The core on a person's Mac can be older than the source read here.

## 1. Answer

1. **Eleven of the default cores save (also or only) through files of their own.** Another four computer and Atari cores do in part.
2. **The worst case is not a cut file but no file.** Five default cores write only when the game is unloaded: Saturn, Neo Geo Pocket, Atari Lynx, and the machine memory of FBNeo and MAME 2003-Plus. Stop kills the runner, so **everything saved in that session is lost**, not 30 s of it.
3. **None of these default cores can be switched to the frontend's memory by an option.** The PlayStation cores and the other Saturn core already use it by default.
4. **The TA's fear is right** for Dreamcast, GameCube, DS, Saturn, Neo Geo Pocket, Lynx and FBNeo: their states hold the card. DS and Dreamcast are the most dangerous.

The best single change is outside the list of cores: **Stop asks the runner to close, and kills it only if it does not.**

## 2. The default cores that write their own files

`saves/` and `system/` are the folders vuretro hands to the core. "Kill" means Stop or a crash.

| System, core | Where | When it writes | After a kill | Is the card inside a save state? |
|---|---|---|---|---|
| Saturn, `yabause` | **`saves/<game>.srm`, the same name vuretro uses** (R) | only at unload (R) | the session's saves are lost | yes (R) |
| Neo Geo Pocket, `mednafen_ngp` | `.flash` file for the game (R; folder from the save path, K) | only at unload (R) | lost | yes (R) |
| Lynx, `handy` | `saves/<game>.eeprom`, the few games with a chip (R) | at unload and reset (R) | lost | yes (R) |
| Neo Geo and arcade, `fbneo` | `saves/fbneo/<set>.fs`; memory card `<set>.memcard` or `shared.memcard`, off by default (R) | at unload; Neo Geo cartridges also at reset (R) | lost | yes for `.fs` (R) |
| Arcade, `mame2003_plus` | `saves/mame2003-plus/nvram/`, `hi/`, `cfg/`, `memcard/` (D) | nvram when the machine stops (R); the others not read | nvram lost | not read |
| DS, `melonds` | `saves/<game>.sav` (R) | about 2 s after the last write, whole file, in place (R) | the last 2 s lost; a kill during the write cuts the file | yes, and **loading a state asks for the file to be written** (R) |
| Dreamcast, `flycast` | `vmu_save_A1.bin` and others, **shared by all games**, in the system folder (D, R) | each block as the game writes it, in place, without a flush in that file (R) | the last blocks can be missing: a damaged card for all games | yes (R) |
| GameCube, `dolphin` | under `User/` in the save folder; card A is a folder with one file per save (R) | about 1 s after the last write (R) | the last second lost, or one file cut | yes (R) |
| PS2, `pcsx2` | card files, **shared by all games** by default; the page says `system/pcsx2/memcards/` (D) | each changed region at once, in place (R) | the last write can be half done: a damaged card for all games | no, only its position and a check (R) |
| PSP, `ppsspp` | `saves/PSP/SAVEDATA/` or `saves/PPSSPP/PSP/SAVEDATA/` (D names the second) | while the game saves, each file emptied and written (R) | only the save being written can be cut | no (K) |
| 3DS, `citra` | `saves/Citra/sdmc/` and `nand/` (D) | while the game saves (K) | as PSP | no (K) |

In part, or not fully read:

| Core | What |
|---|---|
| `pcsx_rearmed` (PlayStation) | card 1 is vuretro's `.srm`. **Card 2 is its own file**, `saves/pcsx-card2.mcd`, shared by all games, written block by block (R). Neither card is in a state (R) |
| `stella` | `savekey_eeprom.dat`, only for games that use that accessory (R); when, not read |
| `vice_x64` | disk images, generated save disks and cartridge files in `saves/`. A disk inside a ZIP is unpacked to a temporary folder and **what the game saves on it is lost** (D) |
| `puae` | by default writes to **the person's own disk image**; an option sends it to `saves/` (R, option text) |
| `bluemsx` | cartridge memory written when the machine is closed (R); so lost by a kill |

**Only through vuretro's `.srm` (R):** `snes9x`, `fceumm`, `genesis_plus_gx`, `mednafen_pce_fast`, `mednafen_wswan`, `mednafen_vb`, `picodrive`, `mupen64plus_next`, `virtualjaguar`; `mgba` and `gambatte` (K). `prosystem` offers no save memory (R).

**Alternative cores**

| Core | What |
|---|---|
| `mednafen_saturn` | `.srm` by default; the external cartridge has its own `.bcr`, about 3 s after a change (R, D) |
| `mednafen_psx_hw` | card 1 `.srm`; card 2 off by default, else `.1.mcr`, about 2 s after the last write (R) |
| `swanstation` | card 1 `.srm`; card 2 off by default, else `.mcd`, 5 s after a write, by a safe rename (R) |
| `mesen`, `nestopia` | `.srm`; `nestopia` also has its own file for Famicom disks (R) |
| `parallel_n64`, `mednafen_pce` | `.srm` (R) |
| `mednafen_lynx` | no save memory, and no file found in its main source (R) |
| `mame`, `mame2003` | as `mame2003_plus` (K); `mame2003` offers no save memory (R) |
| `vice_x64sc` | as `vice_x64` |
| `fmsx` | save memory, and disks by an option (R) |

## 3. Can a core option help?

| Core | Option | Safe for saves that exist? |
|---|---|---|
| `yabause`, `melonds`, `ppsspp`, `dolphin`, `pcsx2`, `citra`, `flycast`, `mednafen_ngp`, `handy`, `fbneo`, `mame2003_plus` | none: they never offer save memory. For ten this is in the source (R); for `fbneo` no such function was found in the file read | does not apply |
| `flycast` per-game cards, `pcsx2` shared cards off | moves the cards to one per game in `saves/`; still the core's own files | **No.** The old shared card stays where it is and the games look empty. Only with a copy of the card for each game |
| `mednafen_saturn` "Save Method", PlayStation card 1 | already on the frontend's memory | Leave it. A `.bkr` from an older version of the Saturn core is not read until it is renamed to `.srm` (R, option text) |

**Recommendation: change no option for the person.**

Changing the Saturn core is a risk of its own. `yabause` keeps 64 KiB in `<game>.srm`, `mednafen_saturn` 32 KiB in another layout under the same name (R). The new core gets a file it cannot use. In the other direction `yabause` writes 64 KiB over the file at unload, and vuretro does not see it.

## 4. "Carry on where I left off"

S11 watches vuretro's own battery writes. These cores make none, so step 1 never happens. The second look (the time of `.srm`) helps only `yabause`.

| Core | What carrying on from an older state does |
|---|---|
| `melonds` | the old card is written over the newer `.sav` about 2 s after the start, **without the game saving** |
| `flycast` | the old card is in memory; the next save writes only its own blocks into the newer file. **The result is a mix of old and new, for all games on that card** |
| `dolphin` | the old saves are in memory; writing them over the newer file is expected at the game's next save (K) |
| `mednafen_ngp`, `handy`, `fbneo` | the old memory is written at the next normal close |
| `yabause` | the same, but the second look prevents it if the `.srm` is more than 10 s newer |
| `pcsx2`, `pcsx_rearmed`, `ppsspp`, `citra` | the card stays the newer one. The game itself continues from the older place, and can overwrite a newer save by saving again |

A save slot loaded by hand does the same. That is the person's own act, as the design says for `.srm`.

## 5. What the design should add

| # | Proposal | Why |
|---|---|---|
| D1 | **Stop closes the runner properly first.** Ask it to end (it then runs `finish` and unloads the core), wait at most about 3 s, then kill as today. The same when vuretro quits, if it ends games | the only protection for the five cores that write at unload; also closes the 2 to 4 s gap of S2 and writes a right carry-on state. The time is a proposal, not measured |
| D2 | **A small list in a data file:** for each core with its own files, where they are and whether a state holds them | needed for D3; also for D4 and the user guide |
| D3 | **S11 for these cores:** if one of its files is more than 10 s newer than `.stateauto`, do not carry on; rename the state as in S11, with the same notice. For a shared card this also happens after another game saved, and that is right: the state would bring back the older card | covers crashes and a kill after D1's time limit |
| D4 | If D3 is too much now: **no carrying on for `melonds`, `flycast`, `dolphin`, `mednafen_ngp`, `handy`, `fbneo`** | the cheap way; the person loses the comfort there. FBNeo is the core of Neo Geo, so this one is felt |
| D5 | **`yabause` and S1 to S4:** vuretro makes no copy and no safe write there. Make the `.bak` at the start of the game, before the core is loaded, for a file named `<game>.srm`, whoever writes it | same file name, unseen writer |
| D6 | **`genesis_plus_gx` changes its save size.** Before the first frame it reports 64 KiB, then only up to the last byte that is not 0xFF, and 0 for a blank save (R). S2 and S6 would see a "shorter save" though nothing was played. Rule: a missing tail that is all 0xFF is equal | default core of three systems. **Needed before E1** |
| D7 | Tests with the made-up core: one that writes at unload (file there after Stop); one that ignores the request (killed after the limit); one with a shrinking size | D1, D6 |

**For the PM, possible rows:**
- The backup takes `saves/`, not `system/` (`backup.rs`). The shared cards of Dreamcast and PS2 lie in the system folder by the documentation, so they are **not in the backup**.
- Earlier copies of the cores' own files are an item of their own.
- The user guide should say: with these systems, close the game with its window, not with Stop, until D1 is built.

## 6. Rules

- **RULE-CORE-01** A core without save memory saves through its own files; the frontend neither writes nor protects them. *Confirmed (read).*
- **RULE-CORE-02** `yabause`, `mednafen_ngp`, `handy`, the `.fs` of `fbneo` and the nvram of `mame2003_plus` are written at unload (some also at reset). A killed runner loses them. *Confirmed (read); not seen in a run.*
- **RULE-CORE-03** The states of `yabause`, `melonds`, `flycast`, `dolphin`, `mednafen_ngp`, `handy` and `fbneo` hold the save memory. *Confirmed (read).*
- **RULE-CORE-04** The save size a core reports can change while it runs (`genesis_plus_gx`). *Confirmed (read).*

## 7. Not verified

- No core and no game was run, nothing was killed, and the user's data folder was not opened. The versions installed there are not known.
- That a normal close unloads the core is read from the runner (`Drop` of `Core`), not run.
- The PS2 and PSP folders: source and documentation were not followed to the end. The list of D2 needs one look at real folders of a test run.
- Everything marked K, and the cells "not read".
