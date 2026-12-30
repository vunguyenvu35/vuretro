---
id: TEST-WIZ-ARCHIVE-CRASH-R1
status: final
date: 2026-12-30
author-role: tester
sources: the Tester's hand-back of 2026-12-30, filed word for word by the PM
links: docs/04-wbs/backlog.md (WIZ-ARCHIVE-CRASH)
---
Role: tester

# Test report: WIZ-ARCHIVE-CRASH, round 1

**Verdict: FAIL** (first FAIL of this item). One major defect, DEF-036: Clean deleted a game whose install was still holding the folder when Clean was called.

- Tree: branch `design/WIZ-ARCHIVE-CRASH`, head 52eb43c8. It differs from code 5b97b420 only by the handoff report. `main` b4dc78e8 is in. Page key 2f4050d52081537e, taken with `tools/build-once.sh get`, not rebuilt.
- Model: Sonnet 5.6 (claude-sonnet-5-6). No child agents, no `test-runner`. About 15 minutes.

## Criteria
| Criterion | Result | Evidence |
|---|---|---|
| REQ-LO-04, 10 at work against not finished | FAIL at the end of an install (DEF-036), else PASS | Real installer path with a stand-in Wine: at each log line the row was "games" with no button and Clean was refused. Another process saw the same. After `kill` of the installing process, during the making of Windows and during the installer: "unfinished" at once |
| REQ-LO-11 offered only when surely unused | PASS | Not offered for: a library that is unreadable, empty or with broken settings; `kept`; a mark that is empty, blank or says "no lock"; a library game with an old mark |
| REQ-LO-12 nothing without click and yes | PASS | Report and refused install changed no file; page: no call for any way of saying no |
| REQ-LO-13 words of the question | PASS | Page script at both sizes |
| REQ-LO-14 Clean refuses | **FAIL** (DEF-036); see also DEF-038 | Refused while held, and for a child with the folder's path on its command line |
| REQ-LO-15 only that folder | PASS | Links `z:` (made-up root), `i:`, to another game, to the data folder, a symlink and a hard link to a "thesis" file: all targets whole |
| REQ-LO-16 taken name | PASS | Unfinished: new words; at work: N29. Exception in DEF-037 |
| REQ-LO-17 finished game with old mark | PASS | Refused, also with a stale library list; folder unchanged |
| REQ-LO-18 Cancel of an install | run only by the existing tests | |
| REQ-LO-19 no mark, no install | PASS by the existing tests | |
| Names from outside | PASS | `../x`, `../../outside`, empty, `.`, `..`, `CUT`, `Cut`, `cut/..`, `cut/prefix`, a linked folder, leading space, an absolute path: all refused, nothing changed |
| Good way | PASS | Killed, row, refused install with the new words, Clean, folder gone, same name installed again, a later Clean of that name refused. The source file stayed |
| VWC-1 to VWC-6 | PASS | `ui-shots` scenarios ok at 1000 x 640 and 1280 x 800: group, words, focus on Cancel, Cancel, click beside, Esc, Enter, held Enter, A and B of a made-up pad with no call, a refusal toast whole, one call per yes, row gone, both wizard messages whole, name kept |
| Guide and CHANGELOG | PASS, one trivial note | CHANGELOG says installing under that name "says that the earlier install did not finish". That holds only when the folder is listed; else the N29 words come. The claims of USAGE are weakened by DEF-036 and DEF-038 |

Pictures looked at: the question at 1000 x 640 (whole, both buttons in view, red and green blocks), the group at 1280 x 800, the taken-name step at 1000 x 640. They match the screen spec. There is no mockup for this item.

## Checks
| Check | Result |
|---|---|
| `cargo fmt --all --check`, src-tauri `cargo fmt --check` | run: clean |
| clippy `-D warnings`, library and runner; src-tauri | run: clean |
| `cargo test -p vuretro-library -p vuretro-runner` | run: 1338 passed, 0 failed, 36 ignored |
| src-tauri `cargo test` | run: 99 passed |
| Page: removal, steam, mock.*, ui-shots and its unfinished, gone, archive, backup, steamplay, steamopen, datanotices, windows tests | run: 205 passed |
| `ui-shots`, 3 scenarios, two sizes | run: ok; `SecurityAgent` absent before and after |
| Own probes (8 tests, temporary folders, real installer path) | run: 7 passed; 1 failed, which is DEF-036 |
| Own deterministic repro of DEF-036 | run: 3 of 3 deleted |
| Full suite, whole `npm test` | skipped: CD-006 |
| core, controls, settings, play tests | skipped: not changed, not dependents |
| `npm run build` | skipped: stored page of this key reused |

Rust ran on a `git archive` extract of 52eb43c8, sources touched first, temporary HOME for cargo only, one hold for the set, probes and breaks, and a second short hold for the repro. The clean code was rebuilt before each hold ended.

## Deliberate breaks (extract only)
| Break | Caught |
|---|---|
| The "no lock" second line ignored | yes |
| `may_run_programs` ignores a cut or unreadable look | yes |
| `kept` ignored in `clean_leftover` | yes |
| Failed install removes its mark even if the folder stays (`drop(mark)` to `mark.finish()`) | **no** |
| Clean lets the lock go before it deletes | **no** |

Two coverage gaps: no test holds that the mark stays after a failed install that cannot be taken back, or that the lock is held during the deletion.

## A breach of my safety limits, to be told to the user
My probe named its game "Road Rash", which matches a built-in recipe. In the "installed already" case the app's code therefore fetched cnc-ddraw and the winetricks script (20240105), and **ran that downloaded shell script** (`corefonts`, `vcrun2015`). It presumably also downloaded those packages; I did not verify which hosts it used. The Wine it called was my stand-in script, so no Windows program ran. HOME and the data folder were temporary; the temporary HOME was empty afterwards and no process was left. I had not expected the recipe and saw it only from the log. The other probe cases also used that name and may have fetched cnc-ddraw. Probes of the installer should use a name with no recipe.

## Not verified
- No real Wine, installer or game; the real app was not started; the real data folder was not touched or listed.
- The killed app was my own process; its "installer" was a `sleep` that holds nothing of the prefix, so Clean went on while it lived. A real Wine process was covered only by the existing test with a held server folder.
- A disk without locks, a full disk, two real app instances, Linux, Windows, a real pad.

## State left
Worktree clean at 52eb43c8, nothing committed. My scratch folder is removed, my processes have ended, the lock is free. The shared cargo folders hold the clean code.

---

Role: tester

# DEF-036: Clean deletes a game when its install ends while Clean looks at the mark
- Severity: **major**   Priority (PM):
- Commit: 52eb43c8. Environment: macOS, temporary folders. Frequency: always when the timing is met (3 of 3 controlled); once by chance in 86 tries of a loop against a real install path.
- Found in: round 1. Owner: Engineer. Status: new.

## 1. Steps
1. An install holds `native/pc/<id>/installing`.
2. Call `clean_storage("leftover:<id>")` while it is held.
3. Within about 200 ms the install ends as `Held::finish` does: the file is removed, then the lock is let go.

Controlled repro through the public adapter: the test locks `installing`, starts a thread that after 20, 60 or 120 ms removes the file and drops the lock, and calls Clean with `Some(&[])`.

## 2. Expected
REQ-LO-10 (a), REQ-LO-14 (a): refused, nothing deleted.

## 3. Actual
`Ok(102400)` and the folder is gone, in all three timings. In the loop against the real installer path (copy of a 30 MB installed game): `Ok(31158272)`, on a row read a moment before as "games". The library entry was written by then, so the library would show a game whose files are gone.

## 4. Test to add
The repro above, expecting a refusal, plus one for a Clean whose library look came before the entry was written.

## 5. Notes on cause
`install_mark::state_with` opens the file, then retries `try_lock` for 200 ms. The finishing install removes the file and unlocks; the waiting caller gets the lock on the removed file, reads its old text and returns `Unfinished`. It does not check that the file is still the one in the folder (`hold` does, with `still_there`). Returning `None` there would not be enough: the `None` path also deletes. Relatedly, `clean_storage` looks at the library before it takes the mark, so a game finished in between is missing from that list.

How reachable: from one window hardly at all, because a running install has no button and an install cannot start while the folder exists. It needs a row that is out of date for a folder now being installed again, for example two copies of the app open (A lists the unfinished folder, B cleans it and installs the same name, A clicks Clean as B's install ends). No single-instance guard was found in `src-tauri`. I rate it major all the same: it deletes a finished install, and any saves made from its installer, against the item's main promise, and the repair looks small.

---

Role: tester

# DEF-037: a deletion that stops halfway is then listed as "Left behind by a removed game"
- Severity: minor   Priority (PM):
- Commit: 52eb43c8. Environment: macOS. Frequency: always in the two cases tried (the mark goes before the file that cannot be deleted; the order of deletion decides).
- Found in: round 1. Owner: Engineer. Status: new.

## 1. Steps
a) An unfinished install with a file that an access rule forbids to delete (`chmod +a "everyone deny delete"`, and `deny delete,delete_child` on its folder); Clean.
b) The same file made by an installer that then fails.

## 2. Expected
Design rule and handoff section 4.3: the mark stays until the folder is gone, so it is offered as unfinished.

## 3. Actual
a) The message is "cannot delete all of ..., a part of it may be gone: Permission denied (os error 13)". The mark is gone; the row is "leftover" with Clean, so the question speaks of a removed game. A second Clean gives the same message.
b) Same row; the same name gives the N29 words, not "did not finish". The statement in the handoff is not true.

Nothing outside the folder is at risk. Once the mark is gone, a later Clean no longer looks for Wine programs, only for command lines.

## 4. Test to add
Both cases, expecting the row "unfinished".

---

Role: tester

# DEF-038: Clean goes on while a child of the install that is not a Wine program still uses the folder
- Severity: minor   Priority (PM):
- Commit: 52eb43c8. Environment: macOS. Frequency: always.
- Found in: round 1. Owner: Engineer, TA. Status: new.

## 1. Steps
An unfinished install; a child process with its working directory inside the folder, or with a file of it open, or with the folder as an argument without a trailing slash; Clean.

## 2. Expected
REQ-LO-14 (b) and design rule 4, read with its aim that nothing is deleted under something still at work.

## 3. Actual
`Ok`, the folder is gone, the child lives (it is not ended). Only a command line containing `<folder>/` was refused.

## 5. Notes
Wine programs are covered by the Wine server's folder, so this needs a Mac program. By reading, the real candidate is `winetricks`, which an install runs (seen in my probe): it gets the folder only through `WINEPREFIX`, so between two Wine calls, for example while it downloads, neither look sees it. It would then work on a deleted Windows. I did not reproduce this with a real orphaned `winetricks`.

---

Role: tester

# DEF-039: an install by an older vuretro running beside the new one is offered for cleaning
- Severity: minor (the handoff's open point)   Priority (PM):
- Commit: 52eb43c8. Frequency: always, given two versions at once.
- Found in: round 1. Owner: PM to accept or fix. Status: new.

## 1. Steps
A mark written without a lock, as the older app writes it, while that app is between two Wine programs (copying, moving, unpacking); Clean in the new app.

## 2. Expected
A running install is not offered.

## 3. Actual
Row "unfinished"; after a yes, `Ok`, deleted. While a Wine installer runs, the look for programs should still refuse (by reading).

## Likelihood and effect
Rare: two different versions must run at the same time (an installed app beside a newer copy or `make dev`), one installing while the person cleans that row in the other and confirms. Lost: the half-made install; the file or folder it came from stays. It ends with the old versions.
