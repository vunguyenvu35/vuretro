---
id: TEST-DEF-021-r1
status: draft
date: 2026-12-24
author-role: tester
sources: docs/03-design/SET-13/screen-spec.md section 9.4 (T-GONE-1 to 14); docs/08-implementation/reports/engineer/2026-12-24-handoff-DEF-021-r1.md
links: docs/04-wbs/backlog.md (DEF-021, DEF-019, DEF-023)
---
Role: tester

# Test report — DEF-021 r1
- Build tested: `4077a2b3fc138d55a3971b3c66c83c2a80789f3b`, branch `defect/DEF-021`, in a clean `git archive` extract with its own `npm ci`. The worktree was clean and on that head at the start and at the end.
- Compared with: 7798bde (`defect/DEF-019`). Only the difference from it was judged.
- Date: 2026-12-24. Environment: macOS, Node 23.0.0, headless Chrome 1280 x 800, sample data.

## 1. Verdict
**PASS.** In every timing I tried, nothing was saved for the gone game after it went. No late answer for it replaced or changed the All games values, and its saved settings, bindings and macros stayed as they were.

## 2. Figures

| Check | Result |
|---|---|
| Scoped tests on the head (the 18 files of the handoff) | run: 237 of 237 |
| `npm run build` | run: ok |
| ui-shots: `library:gone-settings`, `gone-controls`, `gone-macros`, `windows-macros`, `quick-exit`, `details:steam-game`, `controls`, `settings:display`, `gameplay`, `sound`, `data:system-scope` | run: 11 of 11 ok |
| My own timing script on the head | run: 104 different checks, 102 passed. One failure is the new minor defect. The other is the page error from a read I made fail on purpose |
| The same script on 7798bde, before I added the last 10 checks | run: 47 of 91 fail, so it does detect the defect |
| New tests with the fix taken out | run: they fail, with one gap (section 5) |
| Trial merge with main 5d3bc83 | run: no conflict; code identical to the head; 237 of 237; build ok |
| docs-linkcheck | run: 145 problems on main, 144 after the merge; none added |
| cargo | skipped: no Rust changed (confirmed from the diff) |
| Full `npm test`, other ui-shots scenarios | skipped: outside the scope (CD-006) |

**How the timings were tried.** I replaced the sample backend with one that keeps separate stores for general, system and game data, delays any chosen answer, makes a call fail, and logs every write. Each case compares the stores before and after.

| The game goes... | Result |
|---|---|
| while Controls waits for a key | the wait ends; the next key is not saved |
| while Controls or Macros waits for a **gamepad button** (simulated) | the same, also for a press in the same moment as the new list. A press before the game went is saved for it, so the simulation works |
| while Macros waits for a trigger key | the wait ends; nothing saved |
| during a recording, with a key held down | the recording ends; later keys and Esc change nothing; the old steps are kept |
| during a recording, with an earlier edit waiting to be saved | the edit is saved, the recorded steps are not |
| with "Delete profile?" open | "Delete profile" and Cancel both leave both profiles. The question stays on screen until answered |
| while a binding, a setting, "Use the general ones", "Follow again" or a macro is being saved | the late answer is not shown. The next change to a binding or a setting was exactly All games plus that change |
| right after Controls or Macros is opened | All games / Every game; the late answer is dropped |
| and returns at once, during a wait or a recording | the wait or recording has ended; nothing saved |

| Target | Result |
|---|---|
| T-GONE-1, 2 | pass for a console, a Windows and a Steam game |
| T-GONE-3 | pass: every text the card showed was recorded; no "Choose…", path or key |
| T-GONE-4, 5, 6 | pass: table above |
| T-GONE-7 | pass through the app's own remove functions: others removed, its own removal failed (alone and among several), it among several removed |
| T-GONE-8 | pass: a 600 ms refresh and a failed refresh change nothing, even while a key is awaited |
| T-GONE-9, 10 | pass: back with its own values; "All games" chosen meanwhile stays |
| T-GONE-11 | pass: a renamed game shows its new name and the wait goes on. A chosen system is covered by the unit test |
| T-GONE-12, 13 | pass: also with a system's last game gone, and with a second game of the same file name |
| T-GONE-14 | pass for settings, bindings and macros in the sample stores. Cheats and the real files by reading only: `remove_one` deletes none of them, and the save functions do not drop entries of missing games |

## 3. Defects
**New, minor (needs a number): a stale first read can hide a newer change of a game's own bindings.**
- **Steps:** open Controls on a game whose bindings are slow to read. The game goes and returns, and the person adds a key. Then the first read answers.
- **Actual:** the page shows the bindings without the new key. The key is still stored, but by code reading the next change would save the list without it.
- **Expected:** an answer older than the newest read is dropped.
- **Cause:** the check in `load()` compares the choice, which is the same again, and not which read it was.
- **Why minor:** I needed a 900 ms delay, and the real read is of small local files. It touches that game's own bindings only. 7798bde has no check for late answers at all.

**Old: none found.**

## 4. The behaviour changes the Engineer names
- **Picking another entry ends a wait or a recording: acceptable, and better than before.** On 7798bde the awaited key was saved to the newly picked entry. The macro now also keeps its old steps, which used to be emptied as soon as a recording started.
- **A press right after the game went is not saved, and nothing says so: acceptable.** The page still shows the gone game's bindings for that moment, so saving them would overwrite All games. The moment lasts one local read.
- **One correction to the handoff (trivial):** "Reset player 1" pressed in that moment does say something, and it is wrong: "Player 1 reset to defaults", with nothing saved. The message should appear only after a save.
- If reading the general bindings fails, Controls keeps showing the gone game's bindings under "All games" and saves no press. I forced this; in the code that read has no failure path of its own.

## 5. Tests seen failing
- **The five gaps of DEF-019 are closed.** I undid each piece of product code myself, and one test failed each time: Settings editing the raw choice, the sentence taken out of Macros, the opening choice ignored, Macros with its own list, the gamepad checkbox hidden behind a condition.
- With the old pages, all three `library:gone-*` scenarios fail. With the old `scope.js`, or without the Macros rule, the unit tests fail. With the three guards of Controls removed, `gone-controls` fails, but no unit test does.
- **Gap (minor):** two guards in `Macros.svelte` can be removed and every committed check stays green:
  - The effect that ends a wait or a recording. Without it, a game that goes and returns is still recording, and the next key is saved.
  - The check after "Delete profile". Without it, the page throws an error; nothing is lost.

## 6. Not run, and why
- The packaged app, WebKit, the real backend and the real files on disk: not built or started in this task.
- A real gamepad: simulated at the point where the page receives its button events.
- A real drive being disconnected: simulated as a game missing from the list.
- Unsaved text in a game's Cheats box while the game goes: not tried; this change does not touch it.
- Other operating systems: none available.

## 7. Recommendations
1. Merge after DEF-019 has its PASS.
2. Fix the new defect by numbering the reads and keeping only the newest answer.
3. Add "goes and returns during a wait and a recording" to `library:gone-macros`; that closes the more important half of the gap.
4. In the app build, try once with a real gamepad and a real removed game.
