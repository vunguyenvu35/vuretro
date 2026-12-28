---
id: TD-WIZ-ARCHIVE-CRASH
status: draft, revision 3 (one text for a taken name with SEC-AUDIT-1.3; answers Q-07 to Q-09 of docs/01-business-analysis/spec/pc-game-removal.md, part D)
date: 2026-12-28
author-role: ta
sources: >
  docs/04-wbs/backlog.md (WIZ-ARCHIVE-CRASH); docs/01-business-analysis/spec/pc-game-removal.md (REQ-LO-01 to 08); code of main at 23e969a, read only:
  crates/library/src/adapters/{wine_installer,storage,native_installer}.rs, crates/core/src/service.rs, ui/src/components/Storage.svelte, ui/src/lib/removal.js;
  read only on their branches: wiz-archive-step3b (diff), TD-PC-HANDOFF-1, TD-SEC-AUDIT-1.3, defect/DEF-034 (steam/leftover.rs). No app or Wine was started, and no data folder was read
links: WIZ-ARCHIVE-CRASH (docs/04-wbs/backlog.md); docs/04-wbs/context/WIZ-ARCHIVE-CRASH.md; WIZ-ARCHIVE; STO-18; PC-HANDOFF-1; SEC-AUDIT-1.3
---
Role: ta

# Tech design: an install cut by a crash can be cleaned (WIZ-ARCHIVE-CRASH)

## 1. Does the code do this? Yes

Confirmed by reading; no crash was made.

1. `install_game_logged` (`wine_installer.rs`) makes `native/pc/<id>/` and the file `installing` in it. The file goes only when the function gets to its end. A crash, a kill or a panic leaves both.
2. `storage.rs` takes `installing` as "an installer works here", with no way to see that it is old. So `report` shows the folder under "Windows games" with no button, and `clean_leftover` refuses it. **For ever.**
3. A new install under that name says "A game named X is there already", while the library shows no such game. (The wizard proposes "X 2" by itself.)

Nothing is lost and nothing breaks. Room stays taken, possibly tens of GB, and the person has no way to free it in the app.

## 2. The rule

1. **The mark is held by the app that installs.** The install opens `installing`, takes `File::try_lock` on it and keeps it open to the end. The system gives the lock back when the app ends, however it ends, and also after a panic.
2. **`installing` that nobody holds is an unfinished install.** If the lock is held, or cannot be asked for (some disks), it counts as "at work", as today.
3. **It is offered, never taken.** Settings > Data > Disk space lists it in its own group, with its size and Clean, under all the conditions of STO-18: the library is known whole, no game of it uses the folder, no `kept` mark (SEC-AUDIT-1.3), a plain name, a real folder.
4. **Clean looks again first.** It refuses while the lock is held, or while a program of that Windows still runs: an installer can outlive the app. It ends no process.
5. A new install under that name says what is there, and names Disk space only where the folder can be listed there (Q-07, section 3).
6. **No mark, no install (Q-08).** If `installing` cannot be made, written or held, the install does not start, says why, and takes back only the empty folder it just made. The one exception is a disk that has no locks: the install goes on and counts as "at work". Today the error is ignored (`wine_installer.rs:3791`), and a running install could be offered as "left behind".
7. **`kept` wins (Q-09, accepted).** An unfinished install that SEC-AUDIT-1.3 marked `kept` is not offered. Only room is lost.

**What is deleted, and when.** Only the folder `native/pc/<id>/` of that install, only after Clean and the question. In it: the Windows made for the game, the files installed or unpacked so far, the logs of the install. **Without a click nothing is deleted**, at start or later. The person's installer, disc image, archive or game folder is elsewhere; drive `I:` is a link, which is removed and not followed.

**A finished game with an old `installing`** (a crash in the last moment) is in the library, so it is never offered. The file stays and does no harm.

## 3. What the person sees

Words proposed; the Designer checks them (10 min). Same row and same question box as "Left behind by a removed game"; no new screen.

| Where | Words |
|---|---|
| Group | Installs that did not finish |
| Line under it | vuretro closed before these installs were done. They are not in the library. |
| Question | Clean "name"? · This install did not finish, so the game is not in the library. · Gives back about N. · Deletes what was installed so far. The file or folder you installed from is not touched. |
| Warning in it | If you already played it from its installer, those saves are deleted too. |
| Refused by rule 4 | The installer of this game is still running. Close its window, then try again. |
| Wizard, name taken by an unfinished install with no `kept` mark | An earlier install of "X" did not finish. Choose another name, or clean it in Settings > Data > Disk space if it is listed there. |
| Wizard, name taken by any other folder with `installing` (held, no locks, or `kept`) | The text that is there since SEC-AUDIT-1.3 (its test N29), unchanged: The folder of an earlier game named "X" is still there and may hold its saves: native/pc/(id) in the data folder. Choose another name |
| Wizard, rule 6 | The install could not start: vuretro cannot write in its data folder (reason). |

"If it is listed there" stays in the first message because the installer does not know whether the library can be read whole; without that, nothing is listed. Passing it down would change a port for one sentence.

No notice at start: nothing is urgent, and the row stays until it is cleaned.

## 4. Where it goes

| Place | Change |
|---|---|
| `adapters/install_mark.rs` (new, small) | `hold(root, wine) -> Held`; `state(root) -> None, AtWork, Unfinished`. The one place that knows the file name; the two `const INSTALLING` go |
| `wine_installer.rs` `install_game_logged` | makes the folder with `create_dir` (a folder that is there already is an error), then `hold`, before anything else is written; the messages of rules 5 and 6. `cancel_install` still reads the Wine path from the file (the lock does not stop a read on macOS and Linux; Windows installs nothing here) |
| `storage.rs` | group `unfinished`, clean name `leftover:<id>` as now; `clean_leftover` asks `state`, then looks for programs |
| Look for programs | macOS: the shared look of PC-HANDOFF-1 (`adapters/wine_procs/`), for this prefix: refuse for any program that is not a Wine service, and when the look is not complete. Elsewhere: today's `copies_in_use` |
| `ui/` `Storage.svelte`, `removal.js`, `mock.js` | the group and the words |

- No port, command, stored format or dependency changes: `group` is a text field that gains a value. **No ADR. Level 1.**
- No conflict with step 3b: its lock is for `.arc-*`, `.del-*` and `.iso-*`, which its sweep removes (`.iso-<id>` is the app's own copy of a disc). It never touches `<id>/`.
- Two copies of vuretro open at once: rule 1 works between them too. A lock kept in memory would not.
- Performance: one open and one lock per folder with the mark; not measurable beside the size count. The look at processes happens only at Clean.

## 5. Tests
Temporary folders; no Wine.

**Must fail first (C1):** `an_install_cut_by_a_crash_is_offered_and_one_at_work_is_not`, in `storage.rs`: two folders with `installing`, one held by the test. Today neither is offered.

| ID | Case |
|---|---|
| C2 | Clean of the unfinished one deletes only it; what link `i:` points to is intact |
| C3 | Clean while the lock is held: refused, all files there |
| C4 | Clean while a program of that prefix runs (stand-in process, as test T10 of DEF-034), and when the look is not complete: refused. Only a service left: allowed |
| C5 | Library unknown, a `kept` mark, or a library game with an old `installing`: not offered, refused |
| C6 | An install that panics: `state` is `Unfinished` at once |
| C7 | A child process holds the mark and is killed: `Unfinished` |
| C8 | `report`, and a new start of the installer adapter, delete nothing: same files before and after |
| C9 | Install under a name with an unfinished folder: the new message, the folder unchanged |
| C10 | `cancel_install` still finds the Wine path while the mark is held |
| C11 | Words of the group and the question (`removal.test.js`) |
| C12 | `installing` cannot be made: the install does not start, Wine is not called, no folder is left |
| C13 | Name taken by a folder that is held or has `kept`: the text of N29, which does not name Disk space |

**The BA's tests E1 to E3 are accepted:**

| ID | Precision |
|---|---|
| E1 | the answer of the lock is an argument of the function that decides, so the test gives it "not supported" |
| E2 | the ask-then-clean step moves from `Storage.svelte` to a function in `removal.js` that is given the question and the call, so it runs under `node --test` |
| E3 | as written; it is beside the existing link test of `clean_leftover` |

**Two existing tests change on purpose:** in `storage.rs`, `new-install/installing` and `busy/installing` are written with nobody holding them. They must hold the mark to stay "at work".

Checks: fmt; clippy and tests of `vuretro-library` and its direct dependents; the touched page tests; `npm run build`.

## 6. Order and runs

| Run | Who | Minutes | Content |
|---|---|---|---|
| 0 | BA (done), then Designer | 10 | the words of section 3 |
| 1 | Engineer | 45 | C1 and C12 failing; `install_mark.rs`, storage, messages, C2 to C10, C13, E1, E3 |
| 2 | Engineer | 25 | the page: group, words, C11, E2; handoff |
| 3 | Tester | 35 | clean extract; a screenshot of the row and the question with the mock |

**After:** SEC-AUDIT-1.3 step 1 (`storage.rs`, `kept`), PC-HANDOFF-1 (`wine_procs/`), REN-04 and WIZ-ARCHIVE 3b and step 2 (`wine_installer.rs`). This is the plan's wave 5. `launcher.rs` is not touched.

## 7. Not verified, and choices
- No real crash during a real install, and no installer seen to outlive the app. `File::try_lock` on this toolchain (1.100) was not compiled here; step 3b already uses it.
- A disk without locks (some network disks): the row is never offered there, as today.
- An installer allowed to see the whole computer (`host_access`) may have written elsewhere. Clean does not touch that.
- A folder that waits for a reinstall under the same name is not continued: an install starts from the beginning.

Choices taken on recommendation, for the final review. None deletes anything without a click.

| # | Choice | Other way |
|---|---|---|
| 1 | Offer it in Disk space; never clean by itself | clean at start; not taken, it needs the user's own yes |
| 2 | No notice at start | a notice once per folder |
| 3 | Clean refuses while the installer runs, and does not end it | end that Windows after the click, as Cancel does |
| 4 | An install that cannot write its mark does not start | go on without it; the folder could then be offered for cleaning while it is in use |
| 5 | An unfinished install marked `kept` is never offered | offer it; needs a way to tell it from a real game |
