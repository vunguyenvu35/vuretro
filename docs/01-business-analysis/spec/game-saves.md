---
id: SPEC-GAME-SAVES
status: review (revision 3: decided on recommendation 2026-12-28, under the user's approval in advance of that evening, CD-046 section 8; revision 4: added on the TA's ruling, not claimed under that approval; all of it stays in the final review)
date: 2026-12-29
author-role: ba
sources: docs/04-wbs/backlog.md (DATA-SAFE-SAVES-1); docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (at 77aef01: rules S1 to S15, sections 2a, 2b, 11 and 12, tests A1 to A11 and B1 to B31); docs/02-architecture/adr/ADR-016-close-request-to-the-runner.md; docs/01-business-analysis/reports/domain-expert/2026-12-28-research-core-own-saves.md (D1 to D7, RULE-CORE-01 to 04); docs/04-wbs/context/DATA-SAFE-SAVES-1.md; docs/06-governance/decisions/CD-046.md; BA read of the code at 1b0446c, not run (crates/runner/src/core.rs, main.rs, headless.rs; crates/play/src/session.rs; crates/core/src/service.rs `begin`, `watch`; crates/library/src/adapters/launcher.rs; crates/settings/src/lib.rs; ui/src uses of `onGameEvent`)
links: DATA-SAFE-SAVES-1 (docs/04-wbs/backlog.md); docs/03-design/DATA-SAFE-SAVES-1/tech-design.md; SEC-AUDIT-1.3
---
# A game's save is whole, or the old one stays

**Status.** The user chose to do this item on 2026-12-28 ("Thêm cả ba"). The seven choices of the design (section 8) are decided on recommendation: two earlier copies, of battery saves only; a save that cannot be read stops the start of the game; a save is written 2 to 4 s after the game saved; after a crash the game starts from its own last save, and Dreamcast and GameCube never carry on; a failed save is told in the title bar; Stop closes the game properly; quitting vuretro leaves a console game open. They stand under the user's approval in advance for the evening of 2026-12-28: "Tôi duyệt mọi khuyến nghị của bạn trong tối nay. Mục tiêu là làm xong tính năng này xong mai report cho tôi" (CD-046, section 8). ADR-016 (how the app asks a game to close) is taken on the main session's recommendation under the same word. The user has not looked at this text, the choices or the ADR one by one, so all of it stays in the final review and can still be undone.

**Revision 4 (2026-12-29).** Takes in the TA's rulings after the runs E1 to E3 (design, sections 12 and 13). Changed: 03a, 03b, 03c, 04a, 04c, 04d. New: 03e, 04g, 04h, 04i. Each is marked **(R4)**: added on the TA's ruling, for the user's final review. No ID was reused.

**Revision 3 (2026-12-28).** REQ-SAVE-10 (Stop) is new and is built first, as its own run and merge. REQ-SAVE-02, 03, 05 and 07 and the limits changed; Q-06, Q-08 and Q-09 are closed. No ID was reused.

**Revision 2 (2026-12-28).** Takes in the TA's answers (design, section 11). REQ-SAVE-03, 04, 05, 07 and 08 changed; Q-01 to Q-05 and Q-07 are closed; Q-08 is new. 05d is turned round. No ID was reused.

**Scope.** Console games played through a core. Windows, Steam and native games keep their own saves and are not touched by this item.

**Sourcing.** "documentation" = a rule of the design (S1 to S15). "observation" = read in the code, not run. "hypothesis" = the BA's proposal, not confirmed, with a question ID. No restricted reference source was used. "none" in a Test column means that the design has no such test yet.

## Problem (observation)
A save empties the old file before it writes the new one, so an interruption can destroy both. Stop ends the game at once and loses what was saved in the game in the last 30 s. For five default cores (Saturn, Neo Geo Pocket, Lynx, and the machine memory of FBNeo and MAME 2003-Plus), which write only when the game is unloaded, Stop loses every save of the session. A save that cannot be read is treated as no save, and is overwritten 30 s later. Evidence: design, section 1.

## Words
- **Battery save**: what the game itself saves, `saves/<game>.srm`.
- **Save state**: a slot made with a key, `saves/<game>.state1` to `.state10`.
- **Carry-on state**: `saves/<game>.stateauto`, written when the game window closes if "Carry on where I left off" is on. It is off by default.
- **Earlier copies**: `saves/<game>.srm.bak` (the first) and `saves/<game>.srm.bak2` (the second, older).
- **Set-aside state**: `saves/<game>.stateauto.old`, a carry-on state that is, or may be, older than the game's own save. `saves/<game>.stateauto.bak` is one that the core rejected or that could not be read.
- **Blank**: no bytes, or every byte 0x00, or every byte 0xFF.
- **Too little room** (R4; called "shorter" before): the save on the disk, without the 0xFF bytes at its end, is longer than the memory the core had at the start. It is about the core, not about a save whose last bytes changed.
- **Whole**: the file is one complete write. It does not promise that the game had finished saving (see Limits).

## What the person keeps
| What happens | What the person keeps |
|---|---|
| Stop | Everything saved in the game up to that moment, also for cores that write only at unload; with carry on, the place itself (not on Dreamcast and GameCube) |
| The core crashes, or hangs and is killed | The battery save up to about 4 s before (30 s for a game whose memory never rests). The five cores named under "Problem" lose the session |
| The game is killed, or the disk fills up, during a write | The old save, whole |
| The save cannot be read | The file, untouched. The game does not start |
| The game erases its save, or another core has too little room for it | The save as it was when the game was started, in an earlier copy, for a limited time (REQ-SAVE-04) |
| A crash, with carry on switched on | The game's own last save, not an older place (REQ-SAVE-07) |
| The core writes its own files | Stop lets it finish. Otherwise **not protected: vuretro does not see them** |

## Requirements

### REQ-SAVE-10: Stop closes the game properly (S12; run R1, built first)
Source: documentation (design, section 2b; ADR-016); Domain expert D1, D7; choices 6 and 7. It holds for Stop from the button and from the stop keys, for console games only.

| ID | Criterion | Test |
|---|---|---|
| 10a | Given a core that writes its save only when the game is unloaded, When the person saves in the game and presses Stop, Then that save is there at the next start | A1; real machine with a Neo Geo Pocket or Lynx game |
| 10b | Given any console game, When the person presses Stop, Then the battery save of that moment is written, the play time is counted, and with carry on switched on the carry-on state of that moment is written after the save (from run E3 on, not for Dreamcast and GameCube, 07i) | A2; A11 for the play time |
| 10c | Given a game that does not answer, Then it is still alive 2.9 s after Stop and is ended at 3 s | A3 |
| 10d | Given a game that answered (it left the game) but whose core does not finish, Then it is not ended at 3 s but at 10 s after Stop, and its play time counts | A4 |
| 10e | Given Stop was pressed, When it is pressed again, once or more, before or after the game answered, Then nothing changes: the game is not ended by it, and the 3 s and 10 s still count from the first Stop | A5 |
| 10f | Given the game is paused, or "Quit the game?" is open, When the person presses Stop, Then it closes as in 10b and asks nothing | A6; paused also on a real machine |
| 10g | Given Stop comes before the first picture of the game, Then no save, copy or state is written or renamed. A game still loading after 3 s is ended | A7; A3 |
| 10h | Given a console game is open, When the person quits vuretro or vuretro crashes, Then the game stays open and can be saved and closed by its own window, as today | A8 for the runner; reading for the app |
| 10i | Given the game has gone already, or the request cannot be sent, Then Stop ends what is left at once, as today, and no error is shown | A9 |
| 10j | Given a Windows, Steam or native game, Then Stop works as before this change | A8; existing tests |
| 10k | Given Stop was pressed and the game is not gone yet, Then "Playing" stays and no other game can be started; both end when the game is gone (REQ-LOCK-06) | A10 |

**What the person sees.** The picture stands still, the window goes, then "Playing" goes. Usually well under a second (estimate); at most 10 s. Nothing new is shown while it waits.

**What is lost when a game is ended by a limit:** what a crash loses (table above). The battery save and state on the disk stay whole once REQ-SAVE-01 is built; run R1 comes before it.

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
| 02a | Given the save memory changed once and then rests, Then it is in the file within about 4 s (a few pictures of the game more are allowed), also when the person pauses right after | B4 |
| 02b | Given the memory changes at every check, Then it is written every 30 s | B4 |
| 02c | Given the memory did not change for 10 minutes, or was never changed since the start, Then nothing is written | B3; B8 |
| 02d | Given the person saves in the game and presses Stop, with no wait, When they start it again, with carry on switched on or off, Then the save is there | A2; real machine (design, section 5) |
| 02e | Given a core that reports a shorter save after the first picture because only 0xFF bytes at the end are missing (`genesis_plus_gx`), and nothing was played, Then nothing is written or copied and no message is shown. One real change is written | B26 |

### REQ-SAVE-03: Two earlier copies (S3)
Source: documentation; choice 1.

| ID | Criterion | Test |
|---|---|---|
| 03a | Given a save exists, When the first write of a session comes, Then the first copy equals the save as it was at the start; later ordinary writes of that session do not touch it. The one exception is 04c. **(R4)** A save whose last bytes become 0xFF, and change back, is an ordinary write | B5; B30 |
| 03b | Given three sessions with three different saves, Then the two copies hold the saves of the last two starts. A session with no write, or that starts from the same save as the first copy, moves nothing. **(R4)** Except 04i, and except a core that leaves out the 0xFF at the end (`genesis_plus_gx`): there the second copy can be older than the last two starts, and is still a good save | B22 |
| 03c | Given a backup with saves is made and restored, Then the save and its earlier copies are back. **(R4)** Given a temporary file of an interrupted save is in `saves/`, Then the backup does not hold it, and holds the whole save beside it | B14 |
| 03d | Given the default Saturn core, which writes `<game>.srm` itself when the game is unloaded, Then the first copy holds the save from the start of the session. REQ-SAVE-01, 02 and 04c cannot hold for this core | B28 |
| 03e | **(R4)** Given two sessions that start from saves of the same length which differ only in the 0xFF bytes at the end, Then the copies move on as in 03b: the first copy moves to the second and is not dropped | B30 |

### REQ-SAVE-04: A blank save, or a core with too little room (S4, S6, S7, S13, S15)
Source: documentation. vuretro cannot know whether the person erased the save on purpose, so it obeys the game and keeps an earlier copy. 04h and 04i are the two cases where it does not simply obey.

| ID | Criterion | Test |
|---|---|---|
| 04a | Given the game erased its save, on purpose or not, When it is written, Then the file is blank, and the first copy still holds the good save, also after a second session with a blank save. **(R4)** Except 04h | B6 |
| 04b | Given a save of 128 KiB and a core that has room for 32 KiB, Then nothing is written until the game changes it, and then an earlier copy holds all 128 KiB, also in later sessions with that core | B8; B6 |
| 04c | **(R4: "too little room" replaces "shorter")** Given a good save, and a memory that is blank or a core with too little room for that save, Then it is written only when the first copy is byte for byte **the save being replaced**. If it is not, that save is copied first, also in the middle of a session. If that fails, nothing is written and the person is told (REQ-SAVE-08). A copy of another save is not enough | B19; B20; B9 |
| 04d | Given no copy can be made, the new save is not blank and the core has room enough, Then it is written and the failed copy is logged. **(R4)** Except 04i | B9 |
| 04e | Given a save file of 0 bytes, Then the first good earlier copy is loaded and this is logged. Given a file full of 0x00 or 0xFF, Then **that file** is loaded, so a save the person erased does not come back | B10; B21 |
| 04f | Given there is no save file but an earlier copy (the person removed the save to start fresh) and nothing to carry on from, Then the game starts new, and the copies are neither loaded nor changed | B21 (with carry on: Q-08) |
| 04g | **(R4)** Given a good save and a core that had save memory at the start, When the game erases the save and the core reports 0 bytes but still says where its memory is, Then the file is written full of 0xFF in the length the memory had at the start, the good save is in the first copy, and the next start gives the erased save, not the copy | B29 |
| 04h | **(R4)** Given a core that had save memory at the start, When it reports 0 bytes and no longer says where its memory is, Then nothing is written and the save stays | B29 |
| 04i | **(R4)** Given a good save and a core that offers its save memory only after the start, Then nothing is written while that memory is blank. Once the game has saved, it is written only after the save from the start is in the first copy, whatever its length. If that copy cannot be made, it is not written and the person is told (REQ-SAVE-08). If the earlier save is blank or missing, the game's save is written without a copy. With such a core the second copy, once good, is not replaced; only the first copy moves on | B31 |

**How long an earlier copy lasts.** Many games write a new, not blank save as soon as a new game begins. The old progress is then in the first copy for that session and in the second for the next one that writes. It is gone at the first write of the third. A person who wants it back must act before that.

### REQ-SAVE-05: A save that cannot be read stops the start (S5)
Source: documentation; choice 2. The app looks before it starts the runner, so the message does not depend on how fast the core loads.

| ID | Criterion | Test |
|---|---|---|
| 05a | Given the save file is there but cannot be read, When the person presses Play, Then the game does not start, a message names the file, and nothing in `saves/` changed | B7 |
| 05b | Given no save file and no copy, Then the game starts new with no message | B10 |
| 05c | Given a save that cannot be read and a core that is slow to load, Then the message comes at once and no runner was started | B18 |
| 05d | The rule holds for every core, also one without battery memory for this game (the TA's ruling, accepted: before the start nobody knows whether the core has any; the case is rare and the message says how to go on) | reading; B18 uses no core |
| 05e | The message names the game and the file with its folder, says that nothing was changed, and gives ways 1 and 2 below, with the carry-on state in way 2. TROUBLESHOOTING gives all four | B7, B18 for the message; review of the guide |
| 05f | Given the cause is gone, When the person presses Play again, Then the game starts with the save | B18 |

**What the person can do then** (File > Show Data Folder, then `saves/`):
1. Give their account access to the file, or let the disk or cloud service finish, and press Play again.
2. To play without it: move `<game>.srm` out of the folder. The game starts new; the moved file is kept.
3. To go back to an earlier copy: move `<game>.srm` out, then rename `<game>.srm.bak` (or `.bak2`) to `<game>.srm`.
4. Restore a backup.

For 2 and 3, `<game>.stateauto` must be moved out too, if it is there; otherwise a game with carry on switched on goes on from it, and its older save memory can replace the save just put back. The app does not notice this by itself until run E4, after option A (Q-08).

### REQ-SAVE-06: Save states are kept as they are (S8)
Source: documentation. No earlier copy: saving over a slot is the person's own act.

| ID | Criterion | Test |
|---|---|---|
| 06a | Given a state made before this change, Then the core gets the same bytes, and a new state is exactly what the core gave | B11 |

### REQ-SAVE-07: Carrying on never brings back an older save (S9, S11)
Source: documentation; choice 4; Domain expert, section 4. The order of the writes decides (design, section 2a); file times are only a second look. 07b to 07g are about cores that give their save memory to vuretro; 07h and 07i are about the others.

| ID | Criterion | Test |
|---|---|---|
| 07a | Given the core rejects the carry-on state, When the game is closed, Then the rejected one is kept as `<game>.stateauto.bak` | B12 |
| 07b | Given the carry-on state cannot be read, Then the game starts from the battery save and the state is kept as `<game>.stateauto.bak`. If it cannot be renamed, it stays unchanged and no new one is written | B23 |
| 07c | Given carry on is switched on and a carry-on state exists, When the game saves, then crashes or is killed, and the person starts it again, Then the game starts from its own last save, the title bar says once "started from the game's own last save, not from where you left off", and the older state is kept as `<game>.stateauto.old` | B15 |
| 07d | Given the same but the game had not saved, Then it carries on from the state, which is still right | B16 |
| 07e | Given the game is closed by its window or by Stop, Then the next start carries on from that moment | B16; A2 |
| 07f | Given a battery save file changed more than 10 s after the carry-on state (for example a state left by today's version), Then it is not carried on and is set aside as in 07c. 5 s newer, or older: it is carried on | B17 |
| 07g | Given carry on is switched off and a carry-on state is there, When the game saves, Then the state is set aside too, so that switching carry on back on later does not bring it back | B25 |
| 07h | Given a core that gives vuretro no save memory (list: Domain expert's report, section 2), Then it carries on from the state, and the state is set aside once the first picture has run. After a crash the next start uses the game's own save; after a normal close or Stop it carries on again | B27 |
| 07i | Given a Dreamcast or GameCube game (`flycast`, `dolphin`) and carry on switched on, Then the game never carries on: a state that is there is set aside without being loaded, and closing writes no new one | B27 |

**Dreamcast and GameCube no longer carry on, even with "Carry on where I left off" switched on.** On Dreamcast all games share one memory card and a state holds the whole card, so an old state could bring back old saves of every game. For GameCube it is not known whether a state holds other games' saves, so it is treated the same until somebody looks. What the person sees:
- The first time, if a carry-on state is there: the game starts as if switched on fresh, and the title bar says "started from the game's own last save, not from where you left off". The person loads their save in the game's own menu.
- After that: the game starts fresh each time, with no message. The switch in Settings still shows on. The user guide has to say that it does not work for these two systems.
- The ten save slots still work. Loading one on Dreamcast brings back the card of that moment for all games.

What the rest costs: only after a crash or a kill does the person start from their last save in the game. A set-aside state can be used again by renaming it to a free slot, for example `<game>.state10`, and loading it there (not tried); under its old name it may be set aside again. It brings back the save of that moment too, so copy `<game>.srm` first.

### REQ-SAVE-08: A failed save is told (S10)
Source: documentation; backlog criterion (3); choice 5.

| ID | Criterion | Test |
|---|---|---|
| 08a | Given a battery save fails, Then the title bar of the game says so and why, and the text stays until a save works, also after leaving full screen. Ten failures give one notice; after a save that worked, a new failure gives a new one. Each failure is in the log | B13; B24 |
| 08b | Given a save state fails, Then "save failed" is shown, as today | existing behaviour |
| 08c | Given a battery save failed and the cause is gone, Then the same save is tried again within 30 s and at the end, without a new change in the game | B24 |

### REQ-SAVE-09: Saving is not felt
Source: documentation (design, section 4).

| ID | Criterion | Test |
|---|---|---|
| 09a | Given a battery save of at most 128 KiB on a quiet Mac, Then 95 of 100 writes take at most 16 ms | measured by the Engineer, in the handoff |

## Limits the person should know
- **Cores that write their own files.** Eleven default cores do, among them those of Saturn, Neo Geo and arcade, DS, Dreamcast, GameCube, PS2, PSP and 3DS; some others do in part (list: Domain expert's report, section 2). vuretro does not see those writes. Stop lets them finish (REQ-SAVE-10) and carrying on does not bring back an older card (07h, 07i). Nothing else holds for them: a crash or a full disk can cut a file, and there is no earlier copy (but see 03d), no notice, and no message when a file cannot be read. After a crash, the five cores named under "Problem" lose every save of the session.
- **Shared memory cards.** Dreamcast and PS2 keep one card for all games. By the documentation of the cores it lies in the `system/` folder. A backup with game saves holds it ([backup.md](backup.md)); a restore replaces the whole card, with the saves of all games on it.
- **A game that hangs** cannot be ended faster by pressing Stop again: it takes 3 s, or 10 s when only its core hangs at the end.
- **A save that fails at Stop** is only in the log: the title bar is gone.
- **The Dock's Quit on the game, and logging out of the Mac,** were not checked. They probably end the game without its last save.
- **Quitting vuretro during a game** loses the play time of that session, as today.
- **The game was still saving.** vuretro sees only the memory, not when the game has finished. If a game pauses for 2 s or more in the middle of saving, never rests, or the person pauses or stops it in that moment (Stop does not wait for the game to finish saving), the file can hold a half-made save. The next write mends it; if there is none, the earlier copy is the way back.
- **Two copies only.** Three sessions that write a bad save that is not blank replace both. A game that erases and rewrites its save several times in one session can do so at once. A backup is the only longer protection.
- **(R4) A core that offers its save memory only after the start** (none is known) starts every session without the person's save, as before this item. Only the log says so. The second copy, once good, stays (04i). What stays open: if both copies were already good when such a core first ran, the save from before it is in the first copy for one session only.
- **(R4) The same kind of core, in a session that ends before its memory comes,** can push out the oldest copy. The save itself and the first copy stay. No core is known to do this.
- **(R4) Saturn:** when the runner ends the session with an error of its own (for example, the window fails), the core still writes its save and no copy is made (03d).
- **(R4) An erased save can come back** when the core stops saying where its memory is (04h). The TA believes that `genesis_plus_gx` keeps saying it, from memory, not looked up.
- **Loading an old save state or rewinding** also brings back the battery save of that moment, and it is now written within seconds.
- **Full screen** hides the title bar: a failed save is seen only when the person leaves full screen. If they press Stop from there, they never see it.
- Two games with the same file name on two systems share one save (design, section 9; a row of its own is proposed).
- The making of preview images uses a folder of its own and never touches these saves (observation).

## Architecture
REQ-SAVE-10 changes it: the app can now ask the runner to close, a new contract between two modules (ADR-016, status there: Proposed; taken as said under "Status"). The rest changes no layer, stored format or dependency (TA, design section 6). The four new file names go into the DATA-DICTIONARY after the merge.

## Domain rules
None of Wine or installers. From the Domain expert's report of 2026-12-28, read in the sources of the cores, not run:
- RULE-CORE-01: a core without save memory saves through its own files; vuretro neither writes nor protects them.
- RULE-CORE-02: `yabause`, `mednafen_ngp`, `handy`, and the machine memory of `fbneo` and `mame2003_plus` are written at unload; a killed game loses them.
- RULE-CORE-03: the states of `yabause`, `melonds`, `flycast`, `dolphin`, `mednafen_ngp`, `handy` and `fbneo` hold the save memory.
- RULE-CORE-04: the save size a core reports can change while it runs (`genesis_plus_gx`).

## Open questions
None is open.

**Closed (the TA, 2026-12-28; design, section 11; decided on recommendation)**

| ID | Question | Answer | Where |
|---|---|---|---|
| Q-01 | Can carrying on bring back an older save after Stop or a crash? | Not any more: Stop writes a new state, and after a crash the order of the writes decides | 07c to 07i; 10b |
| Q-02 | Is the message of REQ-SAVE-05 lost when a core is slow? | No: the app looks before it starts the runner. Other late start errors are a row of their own | 05c |
| Q-03 | Is any earlier copy enough before a blank save is written? | No, only one of the very save being replaced | 04c |
| Q-04 | What do "empty" and a missing file mean? | Only 0 bytes loads a copy; no file is a new game | 04e, 04f |
| Q-05 | A carry-on state that cannot be read; a core without battery memory? | Kept and set aside; the core makes no difference | 07b, 05d |
| Q-06 | Which cores write their own files? | Answered by the Domain expert: eleven default cores, some others in part. No core option is changed for the person | REQ-SAVE-10, 02e, 03d, 07h, 07i, Limits |
| Q-07 | Is the title bar enough in full screen? | For this item yes; the text stays until a save works | 08a |
| Q-08 | Can the carry-on state replace a save that the person put back by hand? | Yes, still: a renamed file keeps its old time. The message and the guide say to move the state out too; the code follows in run E4, after option A, and not for the cores of 07h and 07i | "What the person can do then" under REQ-SAVE-05 |
| Q-09 | May a second Stop end a game that is still writing its save? | No, a second Stop never ends it, also before the game answered; the two limits decide | 10e |

## Not verified
Nothing was run: no app, no core, no test. What the cores do is the Domain expert's reading of their sources; the versions on a person's Mac can be older. The limits of 3 s and 10 s are estimates: no core was timed while it closes. How often real games pause while saving, or leave a blank save when a new game begins, was not measured. The user's data folder was not opened.
