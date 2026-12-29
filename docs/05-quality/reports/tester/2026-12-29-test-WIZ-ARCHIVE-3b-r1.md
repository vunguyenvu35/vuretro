Role: tester

# WIZ-ARCHIVE 3b-B (repeat of the flaky test) and 3b-C (test round), 2026-12-29

**Verdict**
- **3b-B:** no failure on the new branch. By the 11f table, DEF-WIZA3B-04 closes as "not seen again on the merged code". No cause is claimed.
- **3b-C: PASS** for tree `8c451bc8`: e48e6d4c with main 46b47544 merged in, no conflict. 0 blocker, 0 major, 0 minor defects.
- **Before the merge:** main moved during the test to 994d3d96, which brings WIN-41, and that is code.
  - It touches `ports.rs`, `service.rs`, `tests/service.rs`, the launcher, `wine_installer.rs`, `launch.rs` and `front.rs`.
  - Git merges the code by itself; only CHANGELOG.md conflicts. **I did not build or test that merge.**
  - My PASS does not cover it. By PRO-40 it needs core, library and src-tauri run once on the merged tree.

## 3b-B: the repeat
A = main 0ed8edfa, B = 2a3cd957 (code 0e2ac875). `crates/library` and `crates/core` are the same in e48e6d4c, so the result holds for 3b-D. Each was built once from a clean extract and the test programs copied out. Runs went in turns, one at a time, without `taskpolicy`, with the lock released between blocks.

| Block | Runs each | Failures A / B | Load at start, at end |
|---|---|---|---|
| s1, short | 80 | 0 / 0 | 8.9, 11.9 |
| f1, full | 4 | 0 / 0 | 8.6, 10.6 |
| s2, short | 80 | 0 / 0 | 7.8, 9.5 |
| f2, full | 4 | 0 / 0 | 10.0, 8.9 |
| **Total** | **168** | **0 / 0** | |

**Different from the design:** 11f asks for full runs.
- One full run takes about 23 s, so 120 of each would be over 90 minutes.
- The flaky test ends about 0.9 s into the run. A short run starts the full suite normally and is stopped just after that test passes, so the same tests run beside it.
- Only 8 runs of each side were full.
- I dropped a third short block that was still waiting for the lock.

**What the numbers allow**
- At the old rate (6 of about 260), 168 runs would show at least one failure in about 98 of 100 series.
- With 0 of 168, the true rate is probably below about 1.8 % (95 % limit).

**What they do not allow**
- A rarer failure can still be there.
- Main did not fail either, so this shows no difference between the two and no cause.
- The Mac was not quiet (load 8 to 12). The old failures came at a load of 10 to 13.

**Observation, not of 3b:** in one trial I ran two suites side by side. One of the two failed on main and one on the branch, in timing tests of `launcher::follow`:
- `an_ordinary_game_ends_without_a_wait` failed on both.
- `the_session_ends_with_the_game_and_says_nothing_about_its_exit_status` failed on main only.

There was no SIGILL. These tests are sensitive to load, which could be a backlog row. The trial is not counted above.

## 3b-C: criteria

| ID | Result | Evidence |
|---|---|---|
| Q1 question before Steam | PASS | test ran; the break is noticed |
| Q2 Quit goes on to Steam, Keep working asks again | PASS | test ran; the break is noticed |
| Q3 Steam is closing: `Hold`, nothing asked | PASS | says what 11f now says |
| Q4 restart: always `Allow`, nothing looked at | PASS | says what 11f now says; the break is noticed |
| Q5 no unpack: as `quit_step` before | PASS | the old cases are all there |
| Q6 own Quit item with Cmd+Q | PASS | source test; the item calls `app.exit(0)` |
| Q7 update refused during an unpack | PASS | the check stands before anything is asked for or downloaded |
| REQ-WIZA-43 clean-up at start | PASS | suite, plus my test below |
| REQ-WIZA-44 question at closing | PASS for the decision and the strings | the dialog itself was not seen |

**Nothing is lost when quitting.** My own test used real processes and a 200 MB archive:
1. One process unpacks. A second vuretro installer leaves its folder alone and answers `Busy`.
2. The first is killed with SIGKILL. The next start removes only the partial folder.
3. The same after "Quit" (cancel, then the process ends at once).

After both, the archive, an installed game with its save, a folder `.arc-my-notes` and a folder with our name pattern but no marker were unchanged. The archive then unpacked completely.

**By reading only**
- The red button uses the same guard as Cmd+Q and the menu, asked while the window is still there. Cmd+Q and the menu go through `ExitRequested`.
- An update's restart passes before Steam is looked at, and no window is hidden.
- What main gained up to 46b47544 is intact: `ui` differs from main only in the three About/update files, `runner` and `play` not at all.

**About, in a real headless page:** both prefixes appear with the right action, the text wraps inside the window, and "Check for updates" can be pressed again and works. Pictures: `about-check.png` and `about-install.png` in the logs folder below.

## Checks

| Check | Result |
|---|---|
| `cargo fmt --check`, both workspaces | run: ok |
| clippy `-D warnings`: core, library, runner, play | run: ok |
| tests: core, library, runner, play | run: 1682 passed, 0 failed, 35 ignored |
| src-tauri clippy and tests | run: ok; 75 passed, 0 failed |
| `AboutDialog.render`, `updateNotice`, `appImports` | run: 18 passed, 0 failed |
| page build | run: ok, built once in my extract because none was stored |
| 4 deliberate breaks (marker check, second instance, Steam before the question, restart rule) | run: 4 of 4 noticed |
| settings, controls | skipped: not changed |
| whole `npm test`, other page pictures | skipped: scoped, three page files changed |

My first two attempts at the kill test did not compile: first a wrong field name of mine, then another worktree's build in the shared folder because I had not touched the sources again. The scoped set had touched them and ran in one hold of the lock, so it is not affected.

## Not verified
- **Nothing was tried in the real app:** Cmd+Q, the menu, the red button, the dialog coming to the front, any of these with Steam open, and a real update that leaves Steam running and is taken over by the new version. These stay for the user's try.
- The Dock's Quit and logging out ask nothing, by the TA's ruling.
- A real second volume (only simulated in the tests), Windows and Linux.
- The Designer still has to confirm the text "An archive is still being unpacked. Install the update when it is done."

## State
I committed nothing and changed no worktree. This text is the report; it still has to be saved in `docs/05-quality/reports/tester/`. My extracts are removed. Logs, scripts and my kill test (`tester_kill.rs`) are in `/private/tmp/claude-501/s/837890841234/scratchpad/tester-wiza3b-b`, pictures and check logs in `/private/tmp/claude-501/s/837890841234/scratchpad/tester-wiza3b-b/logs`.
