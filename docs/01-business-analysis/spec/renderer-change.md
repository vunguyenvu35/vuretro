---
id: SPEC-RENDERER-CHANGE
status: review (decided on recommendation, approved in advance by the user's word of the evening of 2026-12-28, CD-046 section 8; still in the final review. Q-01 is open and must be answered before the code)
date: 2026-12-28
author-role: ba
sources: docs/04-wbs/backlog.md (REN-04); docs/03-design/REN-04/tech-design.md (rules 1 to 5, tests R1 to R11); docs/04-wbs/context/REN-04.md; docs/06-governance/decisions/CD-046.md (section 8, on main); firm limits from the coordinator, 2026-12-28; BA read of the code in this worktree, not run (wine_installer.rs, gptk.rs)
links: REN-04 (docs/04-wbs/backlog.md); docs/03-design/REN-04/tech-design.md; docs/06-governance/decisions/CD-046.md
---
# Changing the renderer of a Windows game leaves nothing of the old one behind

**Sourcing.** "limit" = a firm limit given with this item. "documentation" = a rule of the design, decided on recommendation. "observation" = read in the code, not run. "hypothesis" = not confirmed, with a question ID. R1 to R11 are the design's tests; P1 to P6 are tests this spec adds.

**What the approval in advance does not cover:** deleting the user's data (CD-046, section 8). So REQ-REN-05 is not a choice of the team.

## Problem (observation)
A renderer draws the game's picture. vuretro puts its libraries into the game's Windows, over Wine's own. When the person picks another renderer, the old libraries stay. When they go back to an earlier one, nothing is copied again. The game then runs with a mix, while vuretro says otherwise.

## Words
- **Renderer**: Wine's own, DXVK, DXVK for Direct3D 9, DXMT or D3DMetal.
- **Library**: a file such as `d3d11.dll` in `system32` or `syswow64` of the game's Windows.
- **Engine**: the Wine that runs the game. It holds Wine's own libraries.
- **vuretro's own library**: a file that vuretro itself copied there for a renderer.

## Requirements

### REQ-REN-01: The game gets the renderer that was chosen
Source: REN-04; documentation (rules 2 to 5).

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

### REQ-REN-03: Nothing happens when nothing changed
Source: documentation (rule 1).

| ID | Criterion | Test |
|---|---|---|
| 03a | Given a game that already has the chosen renderer, When it is started again, Then no library is written | R5 |

### REQ-REN-04: A failure or a crash does no lasting harm
Source: documentation (rules 2, 3 and 5; section 4).

| ID | Criterion | Test |
|---|---|---|
| 04a | Given the new renderer cannot be fetched, When the person presses Play, Then Wine's own libraries are there, the game is started, and the log says so. The next Play tries again | R6 |
| 04b | Given vuretro stopped in the middle of a change, When the game is started again, Then the change is done to the end | R7 |
| 04c | Given the engine's folder of libraries is missing, Then no library is changed and the log says so | R8 |
| 04d | Given a copy is cut in the middle, Then no library is left half written under its real name | P2 |

### REQ-REN-05: Only vuretro's own libraries are removed or lost
Source: limit. **The design does not prove this yet: Q-01.**

| ID | Criterion | Test |
|---|---|---|
| 05a | Given a library that the engine does not have (such as `winemetal.dll` or `nvapi64.dll`), When the renderer changes, Then it is removed only if it is proved to be vuretro's own. In doubt it stays, and the log says so | P3 |
| 05b | Given a library with one of the renderers' names that the game, an installer or the person put there, When the renderer changes, Then its content is not lost | P3 |
| 05c | Given D3DMetal, which vuretro puts into `system32` only, When the renderer changes, Then `syswow64` is not changed because of D3DMetal | P4 |
| 05d | Given a renderer that was chosen but never copied, because it could not be had, When the renderer changes again, Then nothing is removed because of it | P5 |
| 05e | Given a file with any other name in the two folders, or a library in the game's own folder, When the renderer changes, Then it is not touched | R10 |
| 05f | Given the game's folder and the saves in its Windows, When the renderer changes, Then every file outside the two folders has the same content as before, vuretro's own record of the game excepted | P6 |
| 05g | Given a Windows with no `syswow64`, When the renderer changes, Then only `system32` is changed | R11 |

### REQ-REN-06: The person has nothing to do
Source: documentation (section 3).

| ID | Criterion | Test |
|---|---|---|
| 06a | Given the renderer was changed, When the person presses Play, Then there is no question and no reinstall, and the set-up log names the renderer that was there before | R2 (add: the log line) |

## Tests to add
Made-up files in a temporary folder, as R1 to R11.

| # | Test | For |
|---|---|---|
| P1 | DXVK for Direct3D 9, then Wine's own: `d3d9.dll` holds the engine's text in both folders | 01d |
| P2 | The copy of a library fails halfway: the file with the real name is whole, old or new | 04d |
| P3 | After DXMT or D3DMetal was put in, a file of another origin takes the place of (a) `winemetal.dll`, (b) `nvapi64.dll`, which the import did not have, (c) `d3d11.dll`. After a change (a) and (b) are there, and the content of (c) can still be found | 05a, 05b |
| P4 | D3DMetal, then Wine's own, with a foreign `d3d10.dll` and `d3d11.dll` in `syswow64`: both unchanged | 05c |
| P5 | D3DMetal chosen without the toolkit, a foreign `nvapi64.dll` in `system32`, then Wine's own: the file is unchanged | 05d |
| P6 | All files of the game's folder and of its Windows, outside the two folders, before and after: the same bytes | 05f |

## Limits the person should know
- If the new renderer cannot be had, the game starts with Wine's own and only the log says so (design, choice 2).
- Libraries that a `winetricks` verb puts under the same names are not told apart by a mark (design, section 7). REQ-REN-05 covers them once Q-01 is answered.

## Architecture
No contract and no layer changes; one new mark in the game's own record. No ADR (the TA's ruling, design section 4).

## Domain rules
The design says that a fresh Windows holds the same libraries as the engine's folder. This is knowledge of Wine, **not checked** (hypothesis, Q-02). The domain expert was not asked.

## Open questions
| ID | Question | Recommendation | Who, when |
|---|---|---|---|
| Q-01 | **How does vuretro prove that a library is its own?** The design trusts the mark. The mark says that a renderer was put in once, not that the file there now is vuretro's. By reading, it goes wrong in four ways. (1) Something replaced the file later: an installer, a `winetricks` verb, the person. (2) D3DMetal copies only what the import has (`gptk.rs:364-368`), but all nine names count as its own. (3) D3DMetal is put into `system32` only, but rule 3 works on both folders. (4) Rule 2 writes the wanted mark before anything is copied; if the copy never happens, the next change removes files vuretro never put there | Compare the bytes with the releases vuretro keeps in its own folder (`native/wine/<release>`, `native/gptk`). **Remove** only on an exact match; otherwise leave the file and log it. **Overwrite** freely on a match with a release or the engine; otherwise first rename the old file beside it, so that nothing is lost. For D3DMetal, look at `system32` only | TA, before run 1 |
| Q-02 | Does a fresh Windows hold the engine's libraries, byte for byte? | The Engineer compares first and stops if not (design, section 5) | Engineer, start of run 1 |

## Not verified
Nothing was run: no app, no engine, no game. That a real library of the user was ever at risk is not known. What each mix does to a real game was not seen. "A game that starts" (the backlog's criterion) is not shown by these tests; a real game is an optional try at the final review.
