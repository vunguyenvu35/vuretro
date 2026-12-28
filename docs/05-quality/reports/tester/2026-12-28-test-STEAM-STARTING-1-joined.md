---
id: TEST-STEAM-STARTING-1-joined-r2
status: final
date: 2026-12-28
author-role: tester
sources: tech-design.md sections 2 to 5.3; docs/01-business-analysis/spec/steam-starting.md; the joined handoff with its addendum
links: STEAM-STARTING-1; DEF-034 (slice B); TEST-STEAM-UNSTEADY-1; DEF-035; ADR-013; 2026-12-28-test-STEAM-STARTING-1-rust.md (r1); 2026-12-28-test-STEAM-STARTING-1-page-r3.md
---
Role: tester

# Test report: STEAM-STARTING-1, app and page joined, r2 of the Rust side
- Tested: head `f7bf8c0`, code `ad1e583`, in clean `git archive` extracts with fresh file dates. Begun on `d6793c3`; the difference was then tested on its own. `git status` was clean.
- One Mac, Apple silicon, macOS 27.2, Rust as x86_64 under Rosetta. Estimate 45 min, used about 35, over midnight. No child agents.

## 1. Verdict: PASS for the item at `f7bf8c0`
It covers STEAM-STARTING-1, DEF-034 slice B and TEST-STEAM-UNSTEADY-1. No blocker or major defect; three small ones are open (section 3). The page's part rests on page test r3 (PASS at `d6793c3`, another Tester) and on my check of what changed after it.

One real Steam start showed the whole course, from the press to Steam's window and to `stopped`. The packaged app itself was not started: AC-ST-A1 to A3 stay with the user (section 7).

## 2. Checks (CD-006)
| Check | At | Result |
|---|---|---|
| fmt, root and src-tauri | both | run: clean |
| clippy `-D warnings`: core, library, play, runner, src-tauri | both | run: clean |
| core tests | `ad1e583` | run: 131, 4, 233 passed, 0 failed |
| library tests, slice A's among them | `ad1e583` | run: 765, 16 passed, 0 failed |
| src-tauri tests | `ad1e583` | run: 51 passed, 0 failed |
| play and runner tests, with R1 of DATA-SAFE-SAVES-1 | `d6793c3` | run: 109; 73 and 5 passed, 0 failed. Not repeated: no file of these crates changed after it |
| `npm run build` | both | run: built, no warning |
| Page tests of Steam, with the contract and R2 | `ad1e583` | run: 167 pass, 0 fail |
| 8 scenarios of the opening card, both sizes | `ad1e583` | run: 16 ok |
| The other scenarios and page tests | | skipped: page test r3 ran them; after it only `initSteam` changed |
| My extra cases of r1, and 3 new ones | `ad1e583` | run: section 4 |
| T-3 and T-4 repeated | `be34f55` | run in r1: 400 and 100 runs, 0 failed. Not repeated: these tests did not change |
| Full suite | | skipped: the user did not ask "test all" |

## 3. Defects
**Closed:** T8 and T6 of r1; R2 of page test r3.

| ID | Weight | What |
|---|---|---|
| J1 | minor, for the TA | **A normal start can show a window of `steam.exe` beside Steam's UI, and it counts as an odd window.** Seen in the real start: 700 x 440, on screen for about 7 s before the main window, while `steamwebhelper.exe` ran. Expected (section 2 of the design): no such window in a normal start. If it stays 30 s in a row, the card goes without a message before Steam is there. In run 0 the UI process came 39 s before the window, but no such window was seen then. What the window is, is not known |
| J2 | trivial, for the TA | **One bad look ends a slow start.** Once Steam's UI process has run for 60 s, a single failed look, or a single unreadable list, ends the opening as `unknown` at once, also when the next look is good. R8 says that a failed look never ends an opening; W3 does not say "in a row". Nothing false is claimed. Steps: UI process from 0 s, one bad look at 100 s, window at 110 s: `unknown` at 100 s |
| J3 | trivial (test) | `a_telling_that_panics_is_tried_again_within_a_second` hangs instead of failing when the telling is not tried again: it waits up to an hour. The same kind of fault as T-4 |

**DEF-035, new evidence (not a fault of this item):** it happened again with one single press, so overlapping starts are not needed. The first Dock value was not written within 5 s, on a prefix without the values. So `ShowInDock` was missing, `steam.exe` was a Dock app in that start, and the press took 9.5 s to answer.

## 4. The extra cases
- T8: every look panics: `unknown` at the limit, the notice is not lost, the thread lives.
- T6: the second press gets its own opening, and the notice is due once the window is there.
- Steam gone while its Wine server stays, with a readable and an unreadable list: `closed`, nothing watched afterwards.
- The R3 and R6 cases of r1, 36 pairs of answers, quit and Remove Steam during a start, a panic in a press: all as ruled.
- 8 real threads, 11 runs: no deadlock, numbers grow, no event twice, the last event is true.
- J2 came from the third new case.

**Broken on purpose**
| What | Caught |
|---|---|
| A: a failed look at the limit says `noWindow` | yes |
| A: a Steam that is gone says `noWindow` | yes |
| B: a failed telling is not tried again | only by the test hanging (J3) |
| The contract file, 17 ways: field names, value names, missing fields, `null`, numbers, the page's calls | all 17 by at least one side: the page's test 15, the app's 16 |

The app does not notice `id: 0` for the notice, because it does not read that id (C5). The page alone does not notice an ended failure sent again, or a wrong state without Steam; the app's test does.

## 5. One real start
The team's test prefix `e1-sikarugir`, the real core and adapter in a release build, and the shell's own `follow_opening`, `Publisher`, `Waker` and `pressed`, in a throwaway test. The data folder was temporary, the engine a copy of the team's backup; the app's folder was not used. `ps` showed no vuretro app, Steam or wineserver right before. Load 12 to 17.

| Time since the press | What the page would have been told, or what was seen |
|---|---|
| 0.07 s | `opening`, before Steam was asked |
| 9.5 s | the press answered: started |
| 10.5 s | `starting` |
| 19.7 s | a window of `steam.exe` on screen (J1) |
| 20.2 s | Steam's UI process |
| 20.9 s | state `signedOut` (the state without the sign-in check, as before) |
| 26.6 to 27.1 s | a second program sees the main window for the first time, 1280 x 800, on screen |
| **27.01 s** | **end `window`**, at most about 0.5 s after the window |
| 27 to 42 s | `engineNotice` stays `none` (patched copy); no tick in the last 12 s: the thread sleeps |
| 42.1 s | closing begins: the end is cleared |
| 43.8 s, 48.0 s | `stopping`, `stopped`; closing took 4.8 s |
| after it | both threads ended; no process of the prefix left, none ended by force from outside |

- `slow` was not reached: the window came long before 120 s. It is covered with a stand-in clock only.
- The state came every 2 s in this test; in the app it is every 10 s, so `stopped` can come later there.

**Cost of a look with Steam running:** from the UI process on, median 7.0 ms, slowest 21 ms: about 1 to 8 ms without the list of processes, 9 to 21 ms with it. Before Steam runs the list is read at every look: median 14 ms, the first one 108 ms. All 54 looks together took 0.64 s in 27 s. With Steam running it keeps the 10 ms of W4.

**Left in the test prefix:** the values `ShowTrayIcon` for `steam.exe` and `DockWhileWindow` for `steamwebhelper.exe`, which the start writes. They were not there before. I did not start Wine again to remove them. The temporary data folder and its log are deleted. No click, sign-in, store or game; no account name or window title was written down.

## 6. Not verified
- `watch_openings` and the commands in the running app: Tauri's delivery of events and answers, their order, a real reload.
- Whether macOS asks for a permission: the test ran from the terminal, and nobody watched the screen.
- Steam's update window, the sign-in window, the uninstall question, a minimised window or one on another Space, the stock engine and its notice on a real Steam, a sleeping Mac.
- Linux and Windows.

## 7. Only the user can try
1. Quit Steam, press Open Steam in the app: the card is there at once and goes about when Steam's window comes (AC-ST-A1), and macOS asks for nothing (AC-ST-A2).
2. "Uninstall in Steam…" with Steam closed: the card has its own text and goes when Steam's question is there; then Cancel in Steam.
3. During an opening, minimise Steam's window or go to another Space.
4. If it happens by itself: an update of Steam, or the Mac sleeping during an opening.

Afterwards `steam.log` has the owner and size of Steam's windows (AC-ST-A3); it can also settle J1.
