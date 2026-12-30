---
id: CONTEXT-WIZ-ARCHIVE-CRASH
status: draft
date: 2026-12-28
author-role: ta
sources: docs/03-design/WIZ-ARCHIVE-CRASH/tech-design.md
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE-CRASH)
---
Context note of WIZ-ARCHIVE-CRASH (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## Read, and what it says (main at 23e969a; ta, 2026-12-28)
- `crates/library/src/adapters/wine_installer.rs` `install_game_logged` (about 3750): refuses when the entry or the folder exists; writes `installing` (it holds the Wine path, read by `cancel_install`); removes it only at its end.
- The library entry is written last, in `install_into`.
- `adapters/storage.rs:82` and `clean_leftover`: `installing` there means never offered, never cleaned. Tests at about :449 and :516 write the mark with nobody holding it.
- `ui/src/components/Storage.svelte` `GROUPS`: a group it does not know is not shown.
- Branch `wiz-archive-step3b`: lock and sweep for `.arc-*`, `.del-*`, `.iso-*` only; does not change `wine_installer.rs` or `storage.rs`.
- TD-SEC-AUDIT-1.3: adds the mark `kept` to the same two places of `storage.rs`.
- There is no single-instance check in the app.

## Findings and decisions
- The mark becomes a lock held by the installing app; a mark nobody holds is offered in Disk space. Nothing is deleted without a click. No ADR; level 1.
- Clean refuses while a program of that Windows runs (`wine_procs/` of PC-HANDOFF-1); it ends no process.

- Spec: `docs/01-business-analysis/spec/pc-game-removal.md` part D, REQ-LO-10 to 19, note in REQ-LO-04, tests E1 to E3, Q-07 to Q-09 (ba). These were Q-04 to Q-06 until the merge with SCAN-UNREADABLE-1, whose numbers were on main first.
- `wine_installer.rs:3791` ignores an error when it writes `installing`; without the file a running install is offered as "left behind" (ba, Q-08, by reading).
- Q-07 to Q-09 answered (ta, design rev 2, rules 5 to 7): Disk space is named only where the folder can be listed; no mark, no install; `kept` wins. E1 to E3 accepted. The spec is in line: REQ-LO-16 has two messages ((b) is the text of N29, already on main: ta, design rev 3), REQ-LO-19 is new (C12) (ba).

## Commands and results
- none run (documents only)

## Do not read again
- `launcher.rs`: not involved.

## Left to do
- REQ-LO-04 and new entries: done (ba). Words: done, `docs/03-design/WIZ-ARCHIVE-CRASH/screen-spec.md`, checks VWC-1 to 6; they replace the proposals of tech-design 3 (designer, 2026-12-29). Code, 45 and 25 min, Engineer; test, 35 min, Tester. After SEC-AUDIT-1.3 step 1, PC-HANDOFF-1, REN-04, WIZ-ARCHIVE 3b and step 2.

## Run 1, the app's side (engineer, 2026-12-30; base 31a75452)
- `crates/library/src/adapters/install_mark.rs` (new): `hold`, `state` (None, AtWork, Unfinished), `wine_of`. The only place that knows the file name.
- `storage.rs`: `report` gives the group `unfinished` with the clean name `leftover:<id>`; `clean_leftover` holds the mark while it looks and deletes; the refusal is `INSTALLER_RUNS` (screen-spec 1). `wine_procs/prefix.rs` `may_run_programs`: the look for programs, macOS.
- `wine_installer.rs`: `begin_install` (no mark, no install) and `folder_taken` (the two messages). After a failed install the mark stays until the folder is gone, so what could not be deleted is offered as unfinished.

## Run 2, the page (engineer, 2026-12-30)
- `ui/src/lib/removal.js`: `cleanCopy` chooses the question by the group (two groups have the same clean name), `askThenClean` is the only way to the call. `Storage.svelte`: the group.
- Mock `#unfinished` (`globalThis.mockUnfinished`: what was cleaned, a refusal, a failing install). Pictures and VWC-1 to 6: `scripts/ui-shots.unfinished.mjs`.
- `native_installer.rs` `surely_unused`: a taken name points to Disk space only when the folder is listed there.
- A mark without a lock has the second line `no lock` and counts as at work for ever (the TA's ruling); so does an empty mark.
- How to run, results, not verified: the handoff, `docs/08-implementation/reports/engineer/2026-12-30-handoff-WIZ-ARCHIVE-CRASH-r1.md`.

For the TA (differences from the design, none changes what is deleted):
- Clean of an unfinished install also asks `copies_in_use` on macOS: a program of the Mac that still unpacks into the folder is not a Wine program.
- "Look not complete" also means: the list of processes is empty, or the files of a Wine program or Wine server cannot be read.
- `hold` checks after the lock that the file is still the one in the folder: a Clean could come between making and locking it.
- An own library folder that is empty is "not known whole" (SCAN-UNREADABLE-1). So a first install ever that was cut off is not offered until the library has a game. The message for a taken name is then the one of N29.
- A disk that says "no locks" for a moment only: closed in run 2, see there.

## Ruling after test round 1 (ta, 2026-12-30)
- DEF-036 to DEF-039 and the two test gaps: tech-design section 8 (rules R1 to R7, order of Clean, test names). One Engineer run, 40 min. No new text, no ADR.
- An install writes its library entry before its mark goes (`install_into`, then `mark.finish()`), so "mark first, library second" is enough.
- `flock` through an inherited output file: tried with a script on this Mac, held until the last child ended.

## Run 3, the fixes of round 1 (engineer, 2026-12-30)
- As section 8 of the design, R1 to R7. `storage.rs`: `report_with` and `clean_with` ask for the library themselves (`Library`); `report` and `clean` with a fixed library are for the tests only. `native_installer.rs` `windows_games` replaces `if_complete`.
- `Looks` in `storage.rs` also carries the deletion of one entry, so that a test sees that Clean still holds the mark then (`clean_holds_the_mark_while_it_deletes`, not in the design's list).
- Results, breaks, not verified: `docs/08-implementation/reports/engineer/2026-12-30-handoff-WIZ-ARCHIVE-CRASH-r2.md`.
