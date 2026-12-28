---
id: SPEC-GAME-SAVES
status: review (decided on recommendation 2026-12-28, for the final review; the user chose to do the item, not this text)
date: 2026-12-28
author-role: ba
sources: docs/04-wbs/backlog.md (DATA-SAFE-SAVES-1); docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (rules S1 to S10, tests B1 to B14); docs/04-wbs/context/DATA-SAFE-SAVES-1.md; docs/06-governance/decisions/CD-046.md; BA read of the code at 1b0446c, not run (crates/runner/src/core.rs, main.rs, headless.rs; crates/play/src/session.rs; crates/core/src/service.rs `begin`, `watch`; crates/library/src/adapters/launcher.rs; crates/settings/src/lib.rs; ui/src uses of `onGameEvent`)
links: DATA-SAFE-SAVES-1 (docs/04-wbs/backlog.md); docs/03-design/DATA-SAFE-SAVES-1/tech-design.md; SEC-AUDIT-1.3
---
# A game's save is whole, or the old one stays

**Status.** The user chose to do this item on 2026-12-28 ("Thêm cả ba"). They have not approved this text or the three choices of the design (section 8). Those are taken on the TA's recommendation, for the final review: one earlier copy of battery saves only; a save that cannot be read stops the start of the game; a save is written 2 to 4 s after the game saved.

**Scope.** Console games played through a core. Windows, Steam and native games keep their own saves and are not touched by this item.

**Sourcing.** "documentation" = a rule of the design (S1 to S10). "observation" = read in the code, not run. "hypothesis" = the BA's proposal, not confirmed, with a question ID. No restricted reference source was used. "none" in a Test column means that the design has no such test yet.

## Problem (observation)
A save empties the old file before it writes the new one, so an interruption can destroy both. Stop ends the game at once and loses what was saved in the game in the last 30 s. A save that cannot be read is treated as no save, and is overwritten 30 s later. Evidence: design, section 1.

## Words
- **Battery save**: what the game itself saves, `saves/<game>.srm`.
- **Save state**: a slot made with a key, `saves/<game>.state1` to `.state10`.
- **Carry-on state**: `saves/<game>.stateauto`, written when the game window closes if "Carry on where I left off" is on. It is off by default.
- **Earlier copy**: `saves/<game>.srm.bak`.
- **Blank**: no bytes, or every byte 0x00, or every byte 0xFF.
- **Whole**: the file is one complete write. It does not promise that the game had finished saving (see Limits).

## What the person keeps
| What happens | What the person keeps |
|---|---|
| Stop, or the core crashes | The battery save up to about 4 s before (30 s for a game whose memory never rests) |
| The game is killed, or the disk fills up, during a write | The old save, whole |
| The save cannot be read | The file, untouched. The game does not start |
| The game erases its save, or another core shortens it | The save as it was when the game was started, in the earlier copy, for a limited time (REQ-SAVE-04) |
| The core writes its own files | **Not protected. vuretro does not see them** |

## Requirements

### REQ-SAVE-01: Whole or not at all (S1)
Source: documentation; backlog criteria (1), (2). For battery saves and save states.

| ID | Criterion | Test |
|---|---|---|
| 01a | Given the disk fills up halfway through a write, Then the old file is the same byte for byte, no temporary file is left and the failure is reported | B1 |
| 01b | Given the game is killed at any moment of a save, Then the file read back is one whole version, old or new | B2 |

### REQ-SAVE-02: Saved soon after the game saved, and only then (S2)
Source: documentation; choice 3.

| ID | Criterion | Test |
|---|---|---|
| 02a | Given the save memory changed once and then rests, Then it is in the file within 4 s, also when the person pauses right after | B4 |
| 02b | Given the memory changes at every check, Then it is written every 30 s | B4 |
| 02c | Given the memory did not change for 10 minutes, or was never changed since the start, Then nothing is written | B3; B8 |
| 02d | Given the person saves in the game, waits 5 s and presses Stop, When they start it again with carry on switched off, Then the save is there | real machine (design, section 5) |

### REQ-SAVE-03: One earlier copy (S3)
Source: documentation; choice 1.

| ID | Criterion | Test |
|---|---|---|
| 03a | Given a save exists, When the first write of a session comes, Then the earlier copy equals the save as it was at the start; later writes of that session do not touch it | B5 |
| 03b | Given a new session writes, Then the earlier copy moves on to the save of that session's start. A session with no write leaves it | B5; none for the second part |
| 03c | Given a backup with saves is made and restored, Then the save and its earlier copy are both back | B14 |

### REQ-SAVE-04: A blank or shorter save (S4, S6, S7)
Source: documentation; 04c, 04e and 04f are hypothesis (Q-03, Q-04). vuretro cannot know whether the person erased the save on purpose, so it obeys the game and keeps the earlier copy.

| ID | Criterion | Test |
|---|---|---|
| 04a | Given the game erased its save, on purpose or not, When it is written, Then the file is blank, and the earlier copy still holds the good save, also after a second session with a blank save | B6 |
| 04b | Given a save of 128 KiB and a core that has room for 32 KiB, Then nothing is written until the game changes it, and then the earlier copy holds all 128 KiB | B8 |
| 04c | Given a blank or shorter memory over a good save, When no copy **of that very save** can be made, Then it is not written and the person is told as in REQ-SAVE-08. An older copy of another save is not enough | B9 in part; none with an older copy present |
| 04d | Given no copy can be made and the new save is neither blank nor shorter, Then it is written and the failed copy is logged | B9 |
| 04e | Given a save file of 0 bytes and a good earlier copy, Then the copy is loaded and this is logged. Given a file full of 0x00 or 0xFF, Then **that file** is loaded, so a save the person erased does not come back | B10 for 0 bytes; none for the rest |
| 04f | Given there is no save file but an earlier copy (the person removed the save to start fresh), Then the game starts new and the earlier copy is not loaded | none |

**How long the earlier copy lasts.** It is protected only while the save is blank or shorter. Many games write a new, not blank save as soon as a new game begins. The old progress is then in the earlier copy for the rest of that session, and is replaced at the first write of the next one. A person who wants it back must act before that.

### REQ-SAVE-05: A save that cannot be read stops the start (S5)
Source: documentation; choice 2. 05c to 05e are hypothesis (Q-02, Q-05).

| ID | Criterion | Test |
|---|---|---|
| 05a | Given the save file is there but cannot be read, When the person presses Play, Then the game does not start, a message names the file, and nothing in `saves/` changed | B7 |
| 05b | Given no save file, Then the game starts new with no message | B10 |
| 05c | Given the core or the game takes longer than 1.5 s to load, Then the message of 05a is still shown in the app | none |
| 05d | Given the core has no battery memory for this game, Then an unreadable file of that name does not stop it | none |
| 05e | Given the message, Then the person can learn from it, or from TROUBLESHOOTING, each way out below | review of the words |
| 05f | Given the cause is gone, When the person presses Play again, Then the game starts with the save | none |

**What the person can do then** (File > Show Data Folder, then `saves/`):
1. Give their account access to the file, or let the disk or cloud service finish, and press Play again.
2. To play without it: move `<game>.srm` out of the folder. The game starts new; the moved file is kept.
3. To go back to the earlier copy: move `<game>.srm` out, then rename `<game>.srm.bak` to `<game>.srm`.
4. Restore a backup.

The message must at least say where the file is and that moving it away lets the game start new. The design's words do not say this yet.

### REQ-SAVE-06: Save states are kept as they are (S8)
Source: documentation. No earlier copy: saving over a slot is the person's own act.

| ID | Criterion | Test |
|---|---|---|
| 06a | Given a state made before this change, Then the core gets the same bytes, and a new state is exactly what the core gave | B11 |

### REQ-SAVE-07: The carry-on state (S9)
Source: documentation for 07a; observation and hypothesis for 07b (Q-05) and 07c (Q-01).

| ID | Criterion | Test |
|---|---|---|
| 07a | Given the core rejects the carry-on state, When the game is closed, Then the rejected one is kept as `<game>.stateauto.bak` | B12 |
| 07b | Given the carry-on state cannot be read, or cannot be renamed, Then it is not overwritten | none |
| 07c | Given carry on is switched on and a carry-on state from an earlier session, When the person saves in the game, presses Stop (or the core crashes) and starts it again, Then the newer battery save is not replaced by the older one inside that state | none; **open, Q-01** |

### REQ-SAVE-08: A failed save is told (S10)
Source: documentation; backlog criterion (3).

| ID | Criterion | Test |
|---|---|---|
| 08a | Given a battery save fails, Then the title bar of the game says so and why; ten failures give one notice; after a save that worked, a new failure gives a new notice. Each failure is in the log | B13 |
| 08b | Given a save state fails, Then "save failed" is shown, as today | existing behaviour |
| 08c | Given a battery save failed and the cause is gone, Then the same save is tried again without a new change in the game | none |

### REQ-SAVE-09: Saving is not felt
Source: documentation (design, section 4).

| ID | Criterion | Test |
|---|---|---|
| 09a | Given a battery save of at most 128 KiB on a quiet Mac, Then 95 of 100 writes take at most 16 ms | measured by the Engineer, in the handoff |

## Limits the person should know
- **Cores that write their own files.** Some cores write memory cards or whole folders into `saves/` themselves. vuretro does not see those writes. No rule here holds for them: they can be cut by Stop, a crash or a full disk; there is no earlier copy, no notice and no message when they cannot be read. Which cores do this was not checked (Q-06).
- **The game was still saving.** vuretro sees only the memory, not when the game has finished. If a game pauses for 2 s or more in the middle of saving, never rests, or the person pauses or stops it in that moment, the file can hold a half-made save. The next write mends it; if there is none, the earlier copy is the way back.
- **One copy only.** Two sessions that write a bad save that is not blank replace it. A backup is the only longer protection.
- **A core with less room.** While the save stays shorter, the earlier copy keeps the long one, so the new progress in the short save has no copy of its own.
- **Loading an old save state or rewinding** also brings back the battery save of that moment, and it is now written within seconds.
- **Full screen** hides the title bar, so a failed save may not be seen there (Q-07).
- Two games with the same file name on two systems share one save (design, section 9; a row of its own is proposed).
- The making of preview images uses a folder of its own and never touches these saves (observation).

## Architecture
No change: no layer, stored format or dependency changes, and no ADR is needed (TA, design section 6). The two new file names go into the DATA-DICTIONARY after the merge.

## Domain rules
None of Wine, macOS games or installers. The domain expert was not asked. Q-06 is a question for them.

## Open questions
| ID | Question | BA's proposal | Who |
|---|---|---|---|
| Q-01 | **Data loss that the design does not cover.** Stop and a crash do not write the carry-on state (`finish` does not run), so it stays from an earlier session. The next start loads the newer battery save and then this older state, which for most cores (hypothesis) holds the older battery memory. Rule S2 then writes it over the newer save within 4 s. The newer save is left only in the earlier copy, until the next session. It happens today too, after 30 s. Only with carry on switched on | Do not carry on when the battery save is newer than the carry-on state: start from the battery save and say so. Or put the battery save back after the state is loaded, if the TA finds that safe | TA, before E2 |
| Q-02 | The app shows a start error only in the first 1.5 s (`LAUNCH_GRACE`). After that the runner's error reaches the page, and nothing there shows it: the game would just not open. The save is read after the core and the game are loaded, which can take longer | Read the file before the slow steps and report at once, or show a late error. The first must still respect 05d | TA, before E2 |
| Q-03 | S6 says "only when the earlier copy exists". A copy left from an older session exists too, but does not hold this save | "Only when the copy holds the save about to be replaced" | TA, before E1 |
| Q-04 | S7 says "empty", S4 counts 0x00 and 0xFF as blank. And a missing file beside a copy is not named | 04e and 04f as written | TA, before E1 |
| Q-05 | S9 names only a state that the core rejects, not one that cannot be read. S5 does not say whether it holds for a core without battery memory | 07b and 05d as written | TA |
| Q-06 | Which of the cores vuretro offers write their own files? | List them in the user guide. Protection would be an item of its own | Domain expert |
| Q-07 | Is a notice in the title bar enough in full screen? | Keep it for this item; say so in the final review | TA, Designer |

## Not verified
Nothing was run: no app, no core, no test. That most cores keep the battery memory inside a state is general knowledge, not checked. How often real games pause while saving, or leave a blank save when a new game begins, was not measured. The user's data folder was not opened.
