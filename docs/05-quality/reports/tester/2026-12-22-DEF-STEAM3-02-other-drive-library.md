---
id: DEF-STEAM3-02
status: draft
date: 2026-12-22
author-role: tester
sources: tech design 4.2 step 1 (both path forms; "a known `steamapps\common\<installdir>\`" of any library); crates/library/src/adapters/steam_play/{matching.rs (`under`), mod.rs (`inside_prefix`)} at 61e1e1b; slice 2 library.rs at 358ea8e (libraries inside the prefix through `dosdevices/<letter>:`)
links: STEAM-1 slice 3; TEST-STEAM-1-S3-r1; test plan 2 (traversal corpus: library folders `D:\Games`)
---
Role: tester

# DEF-STEAM3-02 — A Steam game in a library on a drive letter other than C: cannot be played or followed
- Severity: minor (rare setup: an extra drive letter inside the Steam prefix)   Priority (PM): P3 (proposed)
- Commit: 61e1e1b   Environment: as DEF-STEAM3-01   Frequency: always for such a library
- Found in: r1, extra case `tx_a_game_on_another_drive_letter_is_seen`   Owner: Engineer (TA to rule on scope)   Status: new

## 1. Steps to reproduce
`classify` of a process whose program is `D:\Games\steamapps\common\Hades\Hades.exe` (the Windows form, in the prefix), with `install_dir = <prefix>/drive_c/Games/steamapps/common/Hades`. That is the resolved folder when `dosdevices/d:` links to `drive_c/Games`.

## 2. Expected result
Slice 2 lists the games of every library folder inside the prefix, including those reached through `dosdevices/<letter>:`. Play should then follow such a game (REQ-STEAM-15 and -18). Tech design 4.2 accepts the Windows form of the program path.

## 3. Actual result
The process is `Other`. `under` only maps `drive_c` to `C:\`. As a result:
- A library whose drive letter leads inside `drive_c`: the game is never seen. Play shows "did not start" after 180 s while the game runs, untracked (no lock, no play time, no Stop).
- A library whose letter leads elsewhere in the prefix (not `drive_c`): `inside_prefix` refuses it, and Play shows the generic "did not start" card (`other`). The game is still listed by slice 2.
- The Unix form (`<prefix>/drive_c/...`) is matched. Whether Wine shows that form is G-1 B2.

## 4. Failing test / test to add
`tx_a_game_on_another_drive_letter_is_seen` (scratchpad extract `x-61e1e1b-extra`). Alternatively, if the TA rules such libraries out of scope, slice 2 should not list them, and a test should say so.

## 5. Notes on cause
`under` would need the drive letter of the library the game is in, from slice 2's `libraryfolders.vdf` path or from `dosdevices`, not a fixed `c:`.
