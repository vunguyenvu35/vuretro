---
id: SPEC-GAME-SAVES
status: review (revision 2; decided on recommendation 2026-12-28; the coordinating session reports that the user approved the recommendations in advance, see "Status"; stays in the final review)
date: 2026-12-28
author-role: ba
sources: docs/04-wbs/backlog.md (DATA-SAFE-SAVES-1); docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (revision 2 at 5ac8211: rules S1 to S11, sections 2a and 11, tests B1 to B24); docs/04-wbs/context/DATA-SAFE-SAVES-1.md; docs/06-governance/decisions/CD-046.md; BA read of the code at 1b0446c, not run (crates/runner/src/core.rs, main.rs, headless.rs; crates/play/src/session.rs; crates/core/src/service.rs `begin`, `watch`; crates/library/src/adapters/launcher.rs; crates/settings/src/lib.rs; ui/src uses of `onGameEvent`)
links: DATA-SAFE-SAVES-1 (docs/04-wbs/backlog.md); docs/03-design/DATA-SAFE-SAVES-1/tech-design.md; SEC-AUDIT-1.3
---
# A game's save is whole, or the old one stays

**Status.** The user chose to do this item on 2026-12-28 ("Thêm cả ba"). The five choices of the design (section 8) are decided on recommendation: two earlier copies, of battery saves only; a save that cannot be read stops the start of the game; a save is written 2 to 4 s after the game saved; after Stop or a crash the game starts from its own last save; a failed save is told in the title bar. The coordinating session reports that the user approved such recommendations in advance on 2026-12-28: "Tôi duyệt mọi khuyến nghị của bạn trong tối nay". The BA has this sentence only through that session, and the user has not seen this text, so it stays in the final review.

**Revision 2 (2026-12-28).** Takes in the TA's answers (design, section 11). REQ-SAVE-03, 04, 05, 07 and 08 changed; Q-01 to Q-05 and Q-07 are closed; Q-08 is new. 05d is turned round. No ID was reused.

**Scope.** Console games played through a core. Windows, Steam and native games keep their own saves and are not touched by this item.

**Sourcing.** "documentation" = a rule of the design (S1 to S11). "observation" = read in the code, not run. "hypothesis" = the BA's proposal, not confirmed, with a question ID. No restricted reference source was used. "none" in a Test column means that the design has no such test yet.

## Problem (observation)
A save empties the old file before it writes the new one, so an interruption can destroy both. Stop ends the game at once and loses what was saved in the game in the last 30 s. A save that cannot be read is treated as no save, and is overwritten 30 s later. Evidence: design, section 1.

## Words
- **Battery save**: what the game itself saves, `saves/<game>.srm`.
- **Save state**: a slot made with a key, `saves/<game>.state1` to `.state10`.
- **Carry-on state**: `saves/<game>.stateauto`, written when the game window closes if "Carry on where I left off" is on. It is off by default.
- **Earlier copies**: `saves/<game>.srm.bak` (the first) and `saves/<game>.srm.bak2` (the second, older).
- **Set-aside state**: `saves/<game>.stateauto.old`, a carry-on state older than the battery save. `saves/<game>.stateauto.bak` is one that the core rejected or that could not be read.
- **Blank**: no bytes, or every byte 0x00, or every byte 0xFF.
- **Whole**: the file is one complete write. It does not promise that the game had finished saving (see Limits).

## What the person keeps
| What happens | What the person keeps |
|---|---|
| Stop, or the core crashes | The battery save up to about 4 s before (30 s for a game whose memory never rests) |
| The game is killed, or the disk fills up, during a write | The old save, whole |
| The save cannot be read | The file, untouched. The game does not start |
| The game erases its save, or another core shortens it | The save as it was when the game was started, in an earlier copy, for a limited time (REQ-SAVE-04) |
| Stop or a crash, with carry on switched on | The game's own last save, not an older place (REQ-SAVE-07) |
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
| 02d | Given the person saves in the game, waits 5 s and presses Stop, When they start it again, with carry on switched on or off, Then the save is there | real machine (design, section 5) |

### REQ-SAVE-03: Two earlier copies (S3)
Source: documentation; choice 1.

| ID | Criterion | Test |
|---|---|---|
| 03a | Given a save exists, When the first write of a session comes, Then the first copy equals the save as it was at the start; later ordinary writes of that session do not touch it. The one exception is 04c | B5 |
| 03b | Given three sessions with three different saves, Then the two copies hold the saves of the last two starts. A session with no write, or that starts from the same save as the first copy, moves nothing | B22 |
| 03c | Given a backup with saves is made and restored, Then the save and its earlier copies are back | B14 |

### REQ-SAVE-04: A blank or shorter save (S4, S6, S7)
Source: documentation. vuretro cannot know whether the person erased the save on purpose, so it obeys the game and keeps an earlier copy.

| ID | Criterion | Test |
|---|---|---|
| 04a | Given the game erased its save, on purpose or not, When it is written, Then the file is blank, and the first copy still holds the good save, also after a second session with a blank save | B6 |
| 04b | Given a save of 128 KiB and a core that has room for 32 KiB, Then nothing is written until the game changes it, and then an earlier copy holds all 128 KiB, also in later sessions with that core | B8; B6 |
| 04c | Given a blank or shorter memory over a good save, Then it is written only when the first copy is byte for byte **the save being replaced**. If it is not, that save is copied first, also in the middle of a session. If that fails, nothing is written and the person is told (REQ-SAVE-08). A copy of another save is not enough | B19; B20; B9 |
| 04d | Given no copy can be made and the new save is neither blank nor shorter, Then it is written and the failed copy is logged | B9 |
| 04e | Given a save file of 0 bytes, Then the first good earlier copy is loaded and this is logged. Given a file full of 0x00 or 0xFF, Then **that file** is loaded, so a save the person erased does not come back | B10; B21 |
| 04f | Given there is no save file but an earlier copy (the person removed the save to start fresh) and nothing to carry on from, Then the game starts new, and the copies are neither loaded nor changed | B21 (with carry on: Q-08) |

**How long an earlier copy lasts.** Many games write a new, not blank save as soon as a new game begins. The old progress is then in the first copy for that session and in the second for the next one that writes. It is gone at the first write of the third. A person who wants it back must act before that.

### REQ-SAVE-05: A save that cannot be read stops the start (S5)
Source: documentation; choice 2. The app looks before it starts the runner, so the message does not depend on how fast the core loads.

| ID | Criterion | Test |
|---|---|---|
| 05a | Given the save file is there but cannot be read, When the person presses Play, Then the game does not start, a message names the file, and nothing in `saves/` changed | B7 |
| 05b | Given no save file and no copy, Then the game starts new with no message | B10 |
| 05c | Given a save that cannot be read and a core that is slow to load, Then the message comes at once and no runner was started | B18 |
| 05d | The rule holds for every core, also one without battery memory for this game (the TA's ruling, accepted: before the start nobody knows whether the core has any; the case is rare and the message says how to go on) | reading; B18 uses no core |
| 05e | The message names the game and the file with its folder, says that nothing was changed, and gives ways 1 and 2 below. TROUBLESHOOTING gives all four | B7, B18 for the message; review of the guide |
| 05f | Given the cause is gone, When the person presses Play again, Then the game starts with the save | B18 |

**What the person can do then** (File > Show Data Folder, then `saves/`):
1. Give their account access to the file, or let the disk or cloud service finish, and press Play again.
2. To play without it: move `<game>.srm` out of the folder. The game starts new; the moved file is kept.
3. To go back to an earlier copy: move `<game>.srm` out, then rename `<game>.srm.bak` (or `.bak2`) to `<game>.srm`.
4. Restore a backup.

For 2 and 3 with carry on switched on, `<game>.stateauto` must be moved out too, if it is there; otherwise the game carries on from it (Q-08).

### REQ-SAVE-06: Save states are kept as they are (S8)
Source: documentation. No earlier copy: saving over a slot is the person's own act.

| ID | Criterion | Test |
|---|---|---|
| 06a | Given a state made before this change, Then the core gets the same bytes, and a new state is exactly what the core gave | B11 |

### REQ-SAVE-07: Carrying on never brings back an older save (S9, S11)
Source: documentation; choice 4. The order of the writes decides (design, section 2a); file times are only a second look.

| ID | Criterion | Test |
|---|---|---|
| 07a | Given the core rejects the carry-on state, When the game is closed, Then the rejected one is kept as `<game>.stateauto.bak` | B12 |
| 07b | Given the carry-on state cannot be read, Then the game starts from the battery save and the state is kept as `<game>.stateauto.bak`. If it cannot be renamed, it stays unchanged and no new one is written | B23 |
| 07c | Given carry on is switched on and a carry-on state exists, When the game saves, the person presses Stop (or the core crashes) and starts it again, Then the game starts from its own last save, the title bar says that this is newer than the place they left off, and the older state is kept as `<game>.stateauto.old` | B15 |
| 07d | Given the same but the game had not saved, Then it carries on from the state, which is still right | B16 |
| 07e | Given the game is closed normally, Then the next start carries on from that moment | B16 |
| 07f | Given a battery save file changed more than 10 s after the carry-on state (for example a state left by today's version), Then it is not carried on and is set aside as in 07c. 5 s newer, or older: it is carried on | B17 |
| 07g | Given carry on is switched off and a carry-on state is there, When the game saves, Then the state is set aside too, so that switching carry on back on later does not bring it back | none (B15 has it switched on) |

What it costs: after Stop the person starts from their last save in the game, not from the moment of Stop. A set-aside state cannot be put back under its old name, because 07f sets it aside again. It can be renamed to a free slot, for example `<game>.state10`, and loaded there (observation: both are written from the same bytes of the core; not tried). Loading it brings back its older battery save.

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
- **Cores that write their own files.** Some cores write memory cards or whole folders into `saves/` themselves. vuretro does not see those writes. No rule here holds for them: they can be cut by Stop, a crash or a full disk; there is no earlier copy, no notice and no message when they cannot be read. Carrying on can still bring back an older memory card. Which cores do this was not checked (Q-06).
- **The game was still saving.** vuretro sees only the memory, not when the game has finished. If a game pauses for 2 s or more in the middle of saving, never rests, or the person pauses or stops it in that moment, the file can hold a half-made save. The next write mends it; if there is none, the earlier copy is the way back.
- **Two copies only.** Three sessions that write a bad save that is not blank replace both. A game that erases and rewrites its save several times in one session can do so at once. A backup is the only longer protection.
- **Loading an old save state or rewinding** also brings back the battery save of that moment, and it is now written within seconds.
- **Full screen** hides the title bar: a failed save is seen only when the person leaves full screen. If they press Stop from there, they never see it.
- Two games with the same file name on two systems share one save (design, section 9; a row of its own is proposed).
- The making of preview images uses a folder of its own and never touches these saves (observation).

## Architecture
No change: no layer, stored format or dependency changes, and no ADR is needed (TA, design section 6). The four new file names go into the DATA-DICTIONARY after the merge.

## Domain rules
None of Wine, macOS games or installers. The domain expert was not asked. Q-06 is a question for them.

## Open questions
| ID | Question | BA's proposal | Who |
|---|---|---|---|
| Q-06 | Which of the cores vuretro offers write their own files? | List them in the user guide. Protection would be an item of its own | Domain expert |
| Q-08 | **A save put back or taken away by hand, with carry on switched on.** The design (2a) counts on the file time to notice a save put back by hand. A rename or a copy in the Finder normally keeps the old time (general knowledge, not tried), so the carry-on state looks newer, is loaded, and its battery memory is written over the save the person just put back. And with no save file at all, the state is loaded, although the message of S5 promises a new game | The guide and ways 2 and 3 say to move `<game>.stateauto` out too. For the code: carry on only when a save file, if the state was made with one, is there and is the one the state was made with; or leave it to the guide | TA, before E3 |

**Closed (the TA, 2026-12-28; design, section 11; decided on recommendation)**

| ID | Question | Answer | Where |
|---|---|---|---|
| Q-01 | Can carrying on bring back an older save after Stop or a crash? | Not any more: the order of the writes decides, and an older state is set aside | 07c to 07g |
| Q-02 | Is the message of REQ-SAVE-05 lost when a core is slow? | No: the app looks before it starts the runner. Other late start errors are a row of their own | 05c |
| Q-03 | Is any earlier copy enough before a blank save is written? | No, only one of the very save being replaced | 04c |
| Q-04 | What do "empty" and a missing file mean? | Only 0 bytes loads a copy; no file is a new game | 04e, 04f |
| Q-05 | A carry-on state that cannot be read; a core without battery memory? | Kept and set aside; the core makes no difference | 07b, 05d |
| Q-07 | Is the title bar enough in full screen? | For this item yes; the text stays until a save works | 08a |

## Not verified
Nothing was run: no app, no core, no test. That most cores keep the battery memory inside a state is general knowledge, not checked. How often real games pause while saving, or leave a blank save when a new game begins, was not measured. The user's data folder was not opened.
