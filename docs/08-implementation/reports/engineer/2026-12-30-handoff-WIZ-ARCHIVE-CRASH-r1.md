---
id: HANDOFF-WIZ-ARCHIVE-CRASH-r1
status: draft
date: 2026-12-30
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE-CRASH/tech-design.md; docs/03-design/WIZ-ARCHIVE-CRASH/screen-spec.md; docs/01-business-analysis/spec/pc-game-removal.md (REQ-LO-04, 10 to 19); docs/06-governance/decisions/CD-046.md, section 16; rulings of the TA and the coordinator of 2026-12-30
links: docs/04-wbs/context/WIZ-ARCHIVE-CRASH.md
---
Role: engineer

# Handoff — WIZ-ARCHIVE-CRASH r1 (runs 1 and 2)
- Branch: `design/WIZ-ARCHIVE-CRASH`, from `design/WIZ-ARCHIVE-NAMES` at 31a75452. **Tested head: 106ef492**; after it only this report, the context note and two pictures. Run on: this Mac only.
- Clean handoff (PRO-34): worktree clean; the Rust set ran on a `git archive` extract of 106ef492, all green. The page tests ran in the clean worktree at the same commit.
- Page build: none stored. It comes after the merge of `main`, with `design/WIZ-ARCHIVE-NAMES` (a fix is in work) and `design/WIZ-ARCHIVE-5B-FIX`, on the coordinator's word.
- No child agents. Context note updated: yes.

## 1. Done
| Commit | What |
|---|---|
| d26711e8, 0880abfa | the mark `installing` is held by the installing app (`install_mark.rs`); one that nobody holds is offered in Disk space; Clean looks again; no mark, no install (C1 to C10, C12, C13, E1, E3) |
| c3cedc73 | an install takes away only its own mark |
| e633f9bb, eed131bd | the group, the question, its words (C11, E2); a taken name points to Disk space only when the folder is listed there |
| b0f3de8a, ebe9d7ed | an install that got no lock is never offered (the TA's ruling) |
| 106ef492 | guide, changelog, picture script |

## 2. How to run
Take the lock and the command of process.md (PRO-40), a temporary HOME for cargo, and touch the sources first inside the lock.
```
cargo fmt --all --check && (cd src-tauri && cargo fmt --check)
cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo test -p vuretro-library -p vuretro-runner
(cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test)     # target folder "tauri"; an extract needs a stub ui/dist/index.html
cargo test -p vuretro-library --lib -- storage:: install_mark:: wine_procs:: a_taken_name got_no_lock     # the item alone
node --test ui/src/lib/removal.test.js scripts/ui-shots.unfinished.test.mjs
# with a built page, your normal HOME:
node scripts/ui-shots.mjs --item WIZ-ARCHIVE-CRASH --out <folder> --size 1000x640 settings:data:unfinished settings:data:unfinished-question library:name-taken
```
`settings:data:unfinished-question` drives the real page: Cancel, a click beside it, Esc, Enter, a held Enter, A and B of a made-up pad (no call each time), a refusal, and a yes with the mouse and with the pad (one call each). By hand: open the page with `#library,unfinished`.

**Safety when breaking on purpose:** only in an extract. The tests delete only in temporary folders; their made-up `i:` and `z:` never lead to the real `/` or home. Keep it so.

## 3. Self-check results, not a PASS confirmation
- fmt, clippy `-D warnings`: clean. Library and runner 1330 passed, 36 ignored; src-tauri 99 passed. Page: 343 passed, the touched files and their neighbours.
- Pictures at 1000 x 640: all three scenarios ok, looked at against the screen spec; two are in `docs/03-design/WIZ-ARCHIVE-CRASH/real/`. No password window came.
- **Red first:** C1, C12, the taken name, and the install without a lock each failed on their assertion. The case of a replaced mark failed after a break had shown the gap. C11 and E2 failed only because the functions did not exist. **Not seen red:** the other tests of run 1 (C2 to C10, C13, E1, E3), `a_mark_that_says_nothing_yet_is_at_work` and the picture script; they came with the code.
- **Five breaks in Rust** (run 1, on 0880abfa): the lock's answer ignored; the folder left after a failed mark; no look for Wine programs; `kept` ignored in the message: caught. The fifth, no check that the held file is still the one in the folder, was **not** caught. The test did not cover a folder that was replaced, and that case held a real fault: `finish` deleted the mark of the other install, which could then be offered while it ran. Test and code fixed in c3cedc73, the break repeated there and caught.
- Two breaks on the page: the call without waiting for the yes; the words of the other group. Caught. No break was made of the code of ebe9d7ed and `surely_unused`; their tests were red before it.
- Tests changed: in `storage.rs` two marks are held now, as section 5 of the design says; the tests of C9 and C13 got a library that is known whole. No expected value changed.
- Skipped: the whole `npm test` and the full suite (CD-006); core, controls, settings, play (not changed, not dependents).

## 4. For the TA, the BA and the Designer
1. While the app's own library folder is empty and no folder is linked, an unfinished install is not listed (SCAN-UNREADABLE-1). The message for its name is then the one of N29. Accepted.
2. Clean refuses also when a program of the Mac has the folder in its command line, when the list of processes is empty, or when the files of a Wine program cannot be read. Accepted.
3. After a failed install the mark stays until the folder is gone, so what could not be deleted is offered as unfinished. Accepted.
4. An install that got no lock could be cleaned while it ran: closed. Price: if it crashes, it is never offered. An empty mark is treated the same.
- BA: REQ-LO-04 still says "not built yet", and REQ-LO-16 (a) does not yet say that Disk space is named only when the folder is listed. Designer: `docs/03-design/UI.md` does not have the group yet.

## 5. Not verified, known limits
- No real crash of a real install, and no real installer that outlives the app: a stand-in process holds the Wine server's folder. "Only services left" is tested with made-up processes only.
- No real disk without locks, no full disk; the words "the disk is full" were seen only in the mock.
- The pad is a made-up one in headless Chrome; the real app was not started. Linux and Windows not run.
- An install of a vuretro from before this change holds no lock. If that older app still runs beside the new one, its install counts as unfinished; Clean then has only the look for programs. By reading, not tried.
