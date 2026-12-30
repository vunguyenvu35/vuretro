---
id: TD-WIZ-ARCHIVE-CRASH
status: draft, revision 4 (section 8: DEF-036 to DEF-039, where it differs from sections 2 to 5 it holds; revision 3: one text for a taken name with SEC-AUDIT-1.3; answers Q-07 to Q-09 of docs/01-business-analysis/spec/pc-game-removal.md, part D)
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
| `storage.rs` | group `unfinished`, clean name `unfinished:<id>` (section 8); `clean_leftover` asks `state`, then looks for programs |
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

## 8. After the first test round: DEF-036 to DEF-039 (ta, 2026-12-30)

In doubt nothing is offered and nothing is deleted. No new text, port, command or dependency. No ADR: the mark `installing` is a working file of one install, and both old and new marks are read.

### Rules

| Rule | Defect | What holds |
|---|---|---|
| R1 | 036 | **A lock counts only on the file that is in the folder.** After `ask_again` gave the lock, `state_with` compares the held file with the one at the path (`still_there`). Path gone: `None`. Another file, or it cannot be seen: `AtWork`. |
| R2 | 036 | **Mark first, library second.** Clean takes the mark, and only then reads the library from the disk. This is enough because an install writes its library entry before its mark goes: a mark that is gone means the entry can be seen. |
| R3 | 036 | **Clean does only what the person was shown.** The clean name says it: `unfinished:<id>` or `leftover:<id>`. Another state than that is refused. |
| R4 | 036 | **The report looks in the same order:** sizes, then marks, then the library. Today the library is read before the sizes are counted, so an install that ends during the count is listed as left behind. |
| R5 | 037 | **The mark goes last.** Everything else in the folder is deleted first, under the lock; the first error stops it, and the mark stays. So the row stays "Installs that did not finish". The same function takes back a failed install. |
| R6 | 038 | **The output file of `winetricks` is locked too.** `winetricks` and all it starts have that file as their output, so they hold its lock until the last of them ends, also when the app is gone. Clean refuses while `<id>/winetricks.run` is locked. |
| R7 | 039 | **A mark says how it was made.** Line 2 is `locked` or `no lock`. A mark with one line is from an older vuretro: it counts as at work until the file is more than 24 hours old. A time in the future, or none, is at work. Any other line 2 is at work. |

**Why not let `winetricks` inherit the mark itself (R6)?** It needs `unsafe` code between fork and exec, and the mark handed down through five functions. The output file is inherited already. Tried on this Mac with a script (`flock`, a shell that starts a program and ends before it): held until the last program ended, then free.

**Does R6 block anything normal? No.** Only Clean asks for this lock. Remove from the library does not. An install always makes a new folder, so it never meets an old lock. At the end of each run the app deletes the file, so a Wine service that lives on holds a file that is no longer there. The one change: after a crash *during* `winetricks`, a Wine service it started also makes Clean refuse, until it ends or the computer restarts. The text says so already. This narrows C4 ("only a service left: allowed") for that case.

### `install_mark.rs`
- `hold` writes `{wine}\nlocked\n`, or `{wine}\nno lock\n` as now, in one write. `wine_of` reads line 1, as now.
- `Held::remove_folder(self) -> io::Result<()>`, over `remove_folder_with(self, delete: &dyn Fn(&Path) -> io::Result<()>)` for the tests:
  1. `still_there`, else the error.
  2. List the folder; call `delete` for each entry but the mark; stop at the first error. The real `delete` is `remove_dir_all` for a real folder and `remove_file` for all else (a link is removed, not followed).
  3. List again. Something new is there (`.DS_Store`): step 2 again, at most 3 rounds, then an error.
  4. Remove the mark, close it, `remove_dir`. "Not found" is no error.
- `may_be_held(file: &Path) -> bool`: not there: false. Not a plain file, cannot be opened, lock taken, or any error: true. It uses `ask_again`.

### `clean_storage`, in this order
`NativeInstaller::clean_storage` no longer calls `if_complete` first. It hands `storage::clean` a function that looks when it is called. This returns `(games, whole)`:
- `library_pc` is `None`, or `known_games` fails: `([], false)`.
- else: the Windows games of `known_games` and of `library_pc` together; `whole` is false when `known_games` has one that `library_pc` has not (today's rule of `if_complete`).

`clean_leftover(paths, id, shown, ...)`, `shown` being unfinished or left behind:

| # | Step | Otherwise |
|---|---|---|
| 1 | The name is a game id | refused, as today |
| 2 | The folder: a real one, or not there | a link or a file: refused, as today |
| 3 | Take the mark (`state`); it is kept to the end | `AtWork`: `INSTALLER_RUNS` |
| 4 | Look at the library now. First: does a game use the id? | "A game of the library uses this folder" |
| 5 | Is the library whole? | today's text "The library cannot be read completely..." |
| 6 | The folder was not there | gives 0, as today |
| 7 | No `kept` | today's text |
| 8 | The state is the one shown | `INSTALLER_RUNS` |
| 9 | No program: unfinished: `programs`; left behind: `copies_in_use`; both: `may_be_held(winetricks.run)` | `INSTALLER_RUNS`; for left behind "A game is running from this folder: close it first" |
| 10 | `check_deletable`, then the size | today's text |
| 11 | Unfinished: `remove_folder`. Left behind: `state` once more, still `None`, then `remove_dir_all` | an error: today's text "cannot delete all of..."; a mark now: `INSTALLER_RUNS` |

Step 8 uses the text there is: something worked in the folder since the list was made. The page measures again after a refusal, so the row is right at the next try. In the case of DEF-036 the person reads the text of step 4, which is exact.

### Other places

| Place | Change |
|---|---|
| `storage::report` | takes the same function; calls it once, after all marks were looked at. `whole` false: nothing is offered |
| `install_game_logged`, failure | `let _ = mark.remove_folder();` in place of `remove_dir_all` and `drop(mark)`; the log is saved before, as now |
| `run_winetricks` | removes an old `winetricks.run`, makes it, `try_lock` (an error is ignored: such a disk has the mark `no lock`), then starts the child. The name is one constant, used by `storage.rs` too |
| `ui/src/lib/mock.js`, `removal.test.js`, `scripts/ui-shots.unfinished.mjs` | the clean name `unfinished:<id>`; the page passes it on and does not change. The comment on `cleanCopy` ("are alike") goes |
| Tests that write `installing` by hand | use `hold` and drop it; a bare mark is now an old one. `report` and `clean` with the old arguments may stay as `#[cfg(test)]` wrappers, so the other tests do not change |

### Tests
The first of each defect must fail before the change.

| Defect | File | Name | Case |
|---|---|---|---|
| 036 | install_mark | `a_mark_that_goes_while_its_lock_is_waited_for_is_not_unfinished` | `ask` removes the file, then gives the lock: `None`. It puts another file there: `AtWork` |
| 036 | storage | `a_game_that_is_finished_while_clean_waits_is_not_deleted` | the look at the library finds the mark held, and gives the game: text of step 4, all files there |
| 036 | native_installer | `clean_reads_the_library_after_it_took_the_mark` | `library_pc` without the game, its entry on the disk: text of step 4, all files there |
| 036 | storage | `clean_refuses_a_folder_that_is_not_what_the_list_said` | `unfinished:` on a folder with no mark, `leftover:` on an unfinished one: refused, all files there |
| 036 | storage | `the_report_looks_at_the_library_after_the_marks` | the function finishes an install when it is called and gives its game: the row is not offered |
| 037 | install_mark | `a_deletion_that_stops_halfway_keeps_the_mark` | the second `delete` fails: the mark is there, then `Unfinished` |
| gap 2 | install_mark | `the_mark_is_held_until_all_else_is_deleted` | in every `delete`: the mark is there and `state` is `AtWork`; at the end the folder is gone |
| 037, gap 1 | wine_installer | `a_failed_install_that_cannot_be_taken_back_stays_unfinished` | the stand-in for Wine makes a folder with a file and mode 0555, then fails: the first error is returned, `state` is `Unfinished`. The test gives the mode back |
| 038 | wine_installer | `winetricks_that_outlives_the_app_holds_its_output_file` | through `run_winetricks`: the script starts a program that lives on; while the script runs `may_be_held` is true |
| 038 | storage | `a_folder_is_not_cleaned_while_winetricks_works_in_it` | a child has the locked file as its output and the test closed its own: both kinds refuse; after the child ended Clean works |
| 039 | install_mark | `a_mark_of_an_older_vuretro_is_unfinished_only_after_a_day` | one line, set with `File::set_modified`: now, 23 hours, in the future: `AtWork`; 25 hours: `Unfinished` |
| 039 | install_mark | `a_mark_says_whether_it_was_locked` | line 2 `locked`: `Unfinished`; `no lock` or any other word: `AtWork`; `wine_of` gives line 1 |

**One run, 40 minutes:** `install_mark.rs` with its tests 12; `storage.rs` and `native_installer.rs` 15; `wine_installer.rs` 8; the page's test data and the handoff 5. If time is short, R6 is the part to leave for a second run; it stands by itself.

### Left open
- An older vuretro still runs an install after 24 hours. Then only the look for programs protects it.
- An older vuretro looks at no lock. It never offers a folder that has a mark, so it deletes nothing here. Its Cancel cannot stop an install of the new one.
- A crash between the end of `remove_folder` step 4's mark and its `remove_dir` leaves an empty folder. It takes no room and is not listed, but its name stays taken.
- `winetricks` that was ended at its time limit: programs it started may write on for a moment, and the app deletes the output file then. As today.
- A left-behind folder that is deleted halfway stays "left behind"; it has no mark to keep.
- Not run: any of this in Rust, a real `winetricks`, a real crash.
