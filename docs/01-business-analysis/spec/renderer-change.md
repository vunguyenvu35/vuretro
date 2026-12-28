---
id: SPEC-RENDERER-CHANGE
status: review (decided on recommendation, approved in advance by the user's word of the evening of 2026-12-28, CD-046 section 8; still in the final review. Q-01 and Q-03 are answered; Q-02 is the first step of run 1. 04a, 04a2, 04c, 06a, 06d and one limit are the TA's proposal of 2026-12-29, for the BA to confirm)
date: 2026-12-28
author-role: ba
sources: docs/04-wbs/backlog.md (REN-04); docs/03-design/REN-04/tech-design.md (revision 2 at 5780a1f: rules 1 to 4, table 2a, tests R1 to R16); docs/04-wbs/context/REN-04.md; docs/06-governance/decisions/CD-046.md (section 8, on main); firm limits from the coordinator, 2026-12-28; BA read of the code in this worktree, not run (wine_installer.rs, gptk.rs)
links: REN-04 (docs/04-wbs/backlog.md); docs/03-design/REN-04/tech-design.md; docs/06-governance/decisions/CD-046.md
---
# Changing the renderer of a Windows game leaves nothing of the old one behind

**Sourcing.** "limit" = a firm limit given with this item. "documentation" = a rule of the design, decided on recommendation. "observation" = read in the code, not run. "hypothesis" = not confirmed, with a question ID. R1 to R16 are the design's tests. P1 to P6 came from this spec and are accepted there; P7 and P8 are new here.

**What the approval in advance does not cover:** deleting the user's data (CD-046, section 8). So REQ-REN-05 is not a choice of the team.

## Problem (observation)
A renderer draws the game's picture. vuretro puts its libraries into the game's Windows, over Wine's own. When the person picks another renderer, the old libraries stay. When they go back to an earlier one, nothing is copied again. The game then runs with a mix, while vuretro says otherwise.

## Words
- **Renderer**: Wine's own, DXVK, DXVK for Direct3D 9, DXMT or D3DMetal.
- **Library**: a file such as `d3d11.dll` in `system32` or `syswow64` of the game's Windows.
- **Engine**: the Wine that runs the game. It holds Wine's own libraries.
- **Record**: what vuretro notes in the game's file `ready` before it copies a library: its name, its folder and a fingerprint of its content (SHA-256).
- **Known library**: its content is the same as in the record, in a renderer release that vuretro has on this disk, or in the engine, for the same name and folder. Only the content proves it; a mark does not.
- **Foreign library**: any other file under one of the renderers' names.
- **Kept beside**: a copy named `<name>.vuretro-kept` in the same folder, then `-2`, `-3`. vuretro never writes over one, never puts one back and never deletes one. It goes only when the person removes the game.
- **Log**: `logs/renderer.log` in the data folder (new).

## Requirements

### REQ-REN-01: The game gets the renderer that was chosen
Source: REN-04; documentation (rules 2 to 4). For known libraries; REQ-REN-05 says what happens with a foreign one.

| ID | Criterion | Test |
|---|---|---|
| 01a | Given a game used DXVK and then DXMT, When the person chooses DXVK again and presses Play, Then DXVK's libraries are there and none of DXMT's | R1 |
| 01b | Given a game used DXMT, When the person chooses Wine's own and presses Play, Then Wine's own libraries are there, in both folders | R2 |
| 01c | Given a game used D3DMetal, When the person chooses DXVK and presses Play, Then DXVK's libraries are there and none that D3DMetal put there | R3 |
| 01d | Given a game used DXVK for Direct3D 9, When the person chooses Wine's own and presses Play, Then `d3d9.dll` is Wine's own | P1 |

### REQ-REN-02: Games that have a mix today are cured by themselves
Source: documentation (rule 1); the user's rule "no manual configuration".

| ID | Criterion | Test |
|---|---|---|
| 02a | Given a game that carries the marks of two renderers, When it is started, Then only the chosen one is left, with no step by the person | R4 |
| 02b | Given a game whose settings were reset while DXMT was in its Windows, When it is started, Then Wine's own libraries are back | R9 |
| 02c | Given a game made by an older vuretro, with no record and with the release gone from the disk, When its renderer changes, Then the libraries that Wine has are Wine's own again and the old ones are kept beside. One that Wine does not have (`winemetal.dll`) stays, and the log names both | R13 |

### REQ-REN-03: Nothing happens when nothing changed
Source: documentation (rule 1).

| ID | Criterion | Test |
|---|---|---|
| 03a | Given a game that already has the chosen renderer, When it is started again, Then no library is written | R5 |

### REQ-REN-04: A failure or a crash does no lasting harm
Source: documentation (rules 2 to 4; section 4).

| ID | Criterion | Test |
|---|---|---|
| 04a | (proposal) Given DXVK, for Direct3D 9 or for 10 and 11, cannot be had, When the person presses Play, also for the first time, Then Wine's own libraries are there, the game is started, and a message on the page and the log say so. The next Play tries again | R6, R20, R22, R24; at an install R25 |
| 04a2 | (proposal) Given DXMT or D3DMetal cannot be had, When the person presses Play, Then the game is not started, no library is changed, and the message names the renderer and the reason | R20, R21 |
| 04b | Given vuretro stopped in the middle of a change, When the game is started again, Then the change is done to the end | R7 |
| 04c | (proposal) Given the engine's folder of libraries is missing, When the renderer changes, Then nothing is put back or removed and the log says so. The new renderer is still put in, and every library it replaces is kept beside unless it is known. The next Play tries again | R8 |
| 04d | Given a copy fails, Then no library is left half written under its real name | P2 (a kill in the middle is not tested) |
| 04e | Given the game's file `ready` cannot be written, Then the old one is whole | R16 |
| 04f | Given Wine's own libraries could not all be put back, When the game is started again and the cause is gone, Then the rest is put back, also when the person did not change the renderer again | P8 (Q-03, answered: design rule 3) |

### REQ-REN-05: Only vuretro's own libraries are removed or lost
Source: limit; documentation (table 2a). The check of the limit is below.

| ID | Criterion | Test |
|---|---|---|
| 05a | Given a library that the engine does not have (such as `winemetal.dll` or `nvapi64.dll`), When the renderer changes, Then it is removed only if it is known. A foreign one stays under its own name, and the log says so | P3 (a), (b); R12 (the record alone proves it) |
| 05b | Given a foreign library under a name that Wine has or that the new renderer brings, When the renderer changes, or a renderer is put in for the first time, Then it is kept beside before it is replaced | P3 (c), (d); R13 |
| 05b2 | Given a library was kept beside before, When another foreign one under the same name is replaced, Then both are there. If the copy beside cannot be made, the library is not changed | R14 |
| 05b3 | Given a 32-bit library of a release in the folder for 64-bit ones, Then it is not known there | R15 |
| 05b4 | Given a link or a folder under one of the names, When the renderer changes, Then it is left as it is, what the link points to is unchanged, and the log says so | P7 |
| 05c | Given D3DMetal, which vuretro puts into `system32` only, When the renderer changes, Then `syswow64` is not changed because of D3DMetal | P4 |
| 05d | Given a renderer that was chosen but never copied, because it could not be had, When the renderer changes again, Then nothing is removed because of it | P5 |
| 05e | Given a file with any other name in the two folders, or a library in the game's own folder, When the renderer changes, Then it is not touched | R10 |
| 05f | Given the game's folder and the saves in its Windows, When the renderer changes, Then every file outside the two folders has the same content as before, the game's file `ready` and the log excepted | P6 |
| 05g | Given a Windows with no `syswow64`, When the renderer changes, Then only `system32` is changed | R11 |

**Does the limit hold in every row of table 2a?** Checked by reading, 2026-12-28: yes.

| The file there now | Put back, Wine has the name | Put back, Wine does not | Copy the new renderer |
|---|---|---|---|
| none | holds: nothing to lose | holds | holds |
| known | holds: the content is vuretro's or Wine's | holds: proved by its content | holds |
| foreign | holds: kept beside first | holds: left | holds: kept beside first |
| a link or a folder | holds: left | holds: left | holds: left |

One fine point: if the person puts in a file that is the same, byte for byte, as a release vuretro has, it counts as known and can be removed. Nothing is lost, because the same file is in vuretro's folder.

### REQ-REN-06: The person has nothing to do
Source: documentation (section 3).

| ID | Criterion | Test |
|---|---|---|
| 06a | Given the renderer was changed, When the person presses Play, (proposal) Then there is no question and no reinstall. The set-up card says that Wine's own graphics parts are put back; the log names the renderer that was there before | R24 (the card); R2 (add: the log) |
| 06b | Given a change was made or failed, Then the log has the time, the game's folder name, the renderer before and after, and each library that was put back, removed, kept beside or left | R13 (kept and left); R2 and R6 (add: the rest) |
| 06d | (proposal) Given the renderer that was asked for is not, or not wholly, in the game's Windows, When the game starts, Then the start line names what is there, not what was asked for | R23 |
| 06c | Given a log over 256 KiB, When a line is written, Then the log is emptied first | R17 (run 2) |

## Tests that came from this spec
Made-up files in a temporary folder, as R1 to R16. The design makes P2, P3 and P6 more exact (section 5); its wording counts.

| # | Test | For |
|---|---|---|
| P1 | DXVK for Direct3D 9, then Wine's own: `d3d9.dll` holds the engine's text in both folders | 01d |
| P2 | The copy of a library fails halfway: the file with the real name is whole, old or new | 04d |
| P3 | After DXMT or D3DMetal was put in, a file of another origin takes the place of (a) `winemetal.dll`, (b) `nvapi64.dll`, which the import did not have, (c) `d3d11.dll`. After a change (a) and (b) are there, and the content of (c) can still be found | 05a, 05b |
| P4 | D3DMetal, then Wine's own, with a foreign `d3d10.dll` and `d3d11.dll` in `syswow64`: both unchanged | 05c |
| P5 | D3DMetal chosen without the toolkit, a foreign `nvapi64.dll` in `system32`, then Wine's own: the file is unchanged | 05d |
| P6 | All files of the game's folder and of its Windows, outside the two folders, before and after: the same bytes | 05f |
| P7 (new) | `d3d11.dll` is a link to a file outside, `dxgi.dll` is a folder; change to another renderer and back: both are as before, and so is the file outside | 05b4 |
| P8 (new) | DXMT, then Wine's own, while the engine's folder is missing (and once more: while a copy beside cannot be made); the cause gone, the next call: all of Wine's own libraries are back | 04f |

## Limits the person should know
- (proposal) If DXVK cannot be had, the game starts with Wine's own graphics and a message says so; the game's window may cover it. With DXMT or D3DMetal the game does not start, and the message says why (design, choice 2).
- A foreign library that is kept beside is no longer used by the game. The person is not told on the page; only the log says so (design, choices 3 and 4). To use it again they rename it by hand.
- A foreign library that Wine does not have goes on being used, as before the change.

## Architecture
No contract and no layer changes; new lines in the game's file `ready` (a mark and the record), and a new log file. No ADR (the TA's ruling, design section 4).

## Domain rules
The design says that a fresh Windows holds the same libraries as the engine's folder. This is knowledge of Wine, **not checked** (hypothesis, Q-02). The domain expert was not asked.

## Questions
**Answered: Q-01, how does vuretro prove that a library is its own?** By its content, never by a mark: the record, a release on the disk, or the engine (the TA, 2026-12-28, design section 2a). A foreign library is kept beside or left. D3DMetal is looked at in `system32` only, and a renderer's mark is written only once it is there to be copied. See REQ-REN-05.

**Answered: Q-03, are the old marks dropped when putting back failed?** No. An old mark goes only when each of its libraries is done: put back, removed, not there, or left on purpose. A link, a folder or a foreign library that was left counts as done, so it is not tried again at every Play (the TA, 2026-12-28, design revision 3, rule 3). See 04f.

| ID | Open question | Recommendation | Who, when |
|---|---|---|---|
| Q-02 | Does a fresh Windows hold the engine's libraries, byte for byte? | The Engineer compares first and stops if not (design, section 5) | Engineer, start of run 1 |

## Not verified
Nothing was run: no app, no engine, no game. That a real library of the user was ever at risk is not known. What each mix does to a real game was not seen. "A game that starts" (the backlog's criterion) is not shown by these tests; a real game is an optional try at the final review.
