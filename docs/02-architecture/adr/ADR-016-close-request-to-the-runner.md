---
id: ADR-016
status: approved
date: 2026-12-28
author-role: ta
sources: docs/03-design/DATA-SAFE-SAVES-1/tech-design.md (section 2b); docs/01-business-analysis/reports/domain-expert/2026-12-28-research-core-own-saves.md (D1); code of main at 5a1bedc, read only (crates/core/src/protocol.rs, crates/library/src/adapters/launcher.rs, crates/play/src/session.rs)
links: DATA-SAFE-SAVES-1 (docs/04-wbs/backlog.md); docs/02-architecture/adr/README.md
---
Role: ta

# ADR-016: The app can ask the runner to close, with one line on its standard input
- Status: Accepted on the main session's recommendation under the user's advance approval of the evening of 2026-12-28 (CD-046), listed in the final review
- Date: 2026-12-28   Proposed by (role): ta   Decided by: the main session, as said under Status   Links: DATA-SAFE-SAVES-1

## Context (problem, forces, constraints)
Stop kills the runner. Five default cores write the game's save only when the game is unloaded, so everything saved in that session is lost. The runner already closes properly when its window is closed; the app has no way to ask for it. Today the two talk one way only: events from the runner on its standard output (`vuretro_core::protocol`, version 1). This adds the other direction, so it changes a contract between two modules.

## Options (each: pros, cons, cost)
| Option | For | Against | Cost |
|---|---|---|---|
| **A. A line `{"vuretro":1,"command":"close"}` on standard input (recommended)** | the same on macOS, Ubuntu and Windows; same shape as the events; no dependency; a runner that does not know it is killed at the limit, as today | a small thread in the runner | in run R1, 45 min |
| B. SIGTERM | short on Mac and Ubuntu | nothing like it on Windows; a signal handler and `libc` in the runner | as A, plus Windows |
| C. The end of standard input means "close" | no text at all | when vuretro quits or crashes, the game would close too; today it goes on | as A |
| D. Keep the kill | nothing to do | the saves of a session are lost | 0 |

## Decision (one sentence)
A: the app sends the line on Stop, and kills the runner if it has not left the game after 3 s or has not ended after 10 s; pressing Stop again changes neither limit.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: the last save, the core's own files, the carry-on state and the play time are written at Stop.
- Bad: a core that hangs now ends after 3 s, not at once, and the person cannot shorten that with a second Stop.
- The end of standard input means nothing: quitting vuretro leaves the game open, as today.
- Unknown lines are skipped. The version stays 1: a new line kind breaks no reader.
- No stored format changes. Windows, Steam and native games are not touched.
- The SAD gets one sentence when R1 is merged.

## Validation (spike, test, measurement) and results if run
Tests A1 to A11 of the design. None run yet.

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
Read from the code only. The two limits are estimates; no core was timed at closing. Not tried on Ubuntu or Windows.

## Conditions for revisiting
A second command is needed (pause, save now), or a core is seen that needs more than 10 s to close.
