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

For run 2 (page only; no command or type changed):
- `report().items[]`: `{group: "unfinished", label: <folder name>, bytes, clean: "leftover:<folder name>"}`. The same clean name as a left-behind folder: the question must be chosen by the group, not by the name.
- `clean_storage` refuses with a text that the toast shows as it is.
- To do: `GROUPS` in `Storage.svelte`, words and ask-then-clean in `removal.js` (C11, E2), a row in `mock.js`, guide, handoff, page build.

For the TA (differences from the design, none changes what is deleted):
- Clean of an unfinished install also asks `copies_in_use` on macOS: a program of the Mac that still unpacks into the folder is not a Wine program.
- "Look not complete" also means: the list of processes is empty, or the files of a Wine program or Wine server cannot be read.
- `hold` checks after the lock that the file is still the one in the folder: a Clean could come between making and locking it.
- An own library folder that is empty is "not known whole" (SCAN-UNREADABLE-1). So a first install ever that was cut off is not offered until the library has a game. The message says "if it is listed there".
- A disk that says "no locks" for a moment only (ENOLCK): that install goes on unheld and could be shown as unfinished meanwhile; Clean still looks for programs.
