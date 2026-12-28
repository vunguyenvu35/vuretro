---
id: TEST-RAISE-WRONG-WINE-1-r1
status: draft
date: 2026-12-29
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-29-handoff-RAISE-WRONG-WINE-1.md, docs/03-design/RAISE-WRONG-WINE-1/tech-design.md, docs/01-business-analysis/spec/game-front.md
links: RAISE-WRONG-WINE-1 (docs/04-wbs/backlog.md), RAISE-ENDS-EARLY-1, WIN-41
---
Role: tester

# Test report — RAISE-WRONG-WINE-1 r1
- Tested: commit `f208274`, tree `54cf0a8`, with `origin/main` e9cf5dd merged in (no conflict). Worktree clean before and after. One Mac (macOS 27.2). Estimate 40 minutes, one run, no child agents.
- WIN-41 is not built, and none of its text is in the guide, the changelog or the code of this branch.

## 1. Verdict: PASS
All checks and cases that can run without a window are green, with 0 defects. **Nobody has seen a real game come to the front with this build.** That is the user's try (section 5).

## 2. Checks
Scope from `git diff --name-only origin/main...`: core, library, the app crate, and play and runner as dependents. Run once in the clean worktree, sources touched first, under one hold of the lock.

| Check | Result |
|---|---|
| `cargo fmt --check`, workspace and app crate | run: clean |
| clippy `-D warnings`, core, library, play, runner | run: clean |
| clippy `-D warnings`, app crate | run: clean |
| tests of core, library, play, runner | run: 1638 passed, 0 failed, 35 ignored (marked so in the code) |
| tests of the app crate | run: 63 passed, 0 failed |
| npm, page tests, screenshots | skipped: no file under `ui/` differs from main |
| full suite | skipped: only for "test all" |

No test had to be repeated for slowness.

## 3. Defects
None. Gaps and observations:

| # | What | Weight |
|---|---|---|
| O1 | **Three places have no test that fails when they break** (section 4, breaks 2, 3, 5): the second look at the front, the zoom's proof inside `launch_game`, and the count at the end of a game. The code is right in all three. The design and the handoff name the count and the prefix as read only | test gap |
| O2 | A program that is 5 s old or more at its first look and cannot be read once, or maps its server file only later, is never asked about again. On main it was raised. Seen with a fake; needs a failed read at that moment | accepted by the TA (section 9) |
| O3 | A program with 70,000 mapped regions before its server file is never proven (stand-in). Real Wine has that file near the start, see section 4, so a big game should not meet this | very unlikely |
| O4 | The "60 s" is 120 waits of half a second plus the looks: up to about 72 s when every look uses its 100 ms | wording |
| O5 | If a game is never proven and is closed in the last moments, the line can still come: the count goes up only when vuretro has seen the session end (about 0.8 s for an ordinary game, some seconds with helpers) | trivial, by reading |

## 4. Beyond the suite

### Old way and new way, line by line (read)
| Step | Main | Now |
|---|---|---|
| Who starts it | every start by `launch_game` | only a start with a prefix; every Windows game's start carries `WINEPREFIX` |
| First look, pause, number of looks | 0.5 s, 0.5 s, 120 | the same |
| vuretro not in front, or macOS names no app | ends | the same |
| Which app | first `/wine` app with a Dock icon | first of those that is proven |
| Yield | just before the activation | the same place |
| Between yield and activation | nothing | one more look at the front; no name counts as free |
| Activation | `activateWithOptions: 3` to the app in the list | the same message to the app of that PID; gone: looks again |
| Frame after 2.5 s, centring 1 s later | by PID | unchanged |
| Zoom | last `/wine` app, 180 looks | last proven one, 180 looks |

**Raised on main and not now:**
1. A program that is never proven (O2, O3).
2. Another app takes the front during the proof or the yield (at most about 0.35 s). If it is another program of the same game or Steam, main would have raised the game over it.
3. The proof needs a second look and the game takes the front itself meanwhile. It has the keys, but gets no frame and no centring (RAISE-ENDS-EARLY-1, a little more likely now).
4. macOS names no app at the start of a look: ends the search on both, but a slow proof has more looks in which it can happen.

I found no other case. All four need a slow proof, a failed read or an unlucky moment, and with real Wine the proof was quick.

### The proof with real Wine
Wine Staging 11.21 (the checksum the app pins) unpacked in my own folder, two new prefixes, display driver off, so no window or Dock icon could appear. The program was Wine's `ping`. Asked by `PrefixApps`, as the raise does.

| Case | Seen |
|---|---|
| New prefix, first start | proven at 3.0 s, while Wine was still setting itself up |
| Second new prefix beside it | proven at the second look, 0.5 s |
| Prefix used before | proven at 54 ms (asked every 50 ms) |
| Both running, each prefix asked about both, 40 looks each | always only its own |
| Longest look | 4.4 ms |
| Place of the server's file | call 30 of 969 regions, at a low address (0x800000), and again at 0x7ffe0000 |

### Stand-ins and fakes
- **Speed**, a program of my own with many mapped regions: 1,000 in 3 ms, 20,000 in 43 ms, 60,000 at the second look (0.7 s), 70,000 never. No look took over 101 ms.
- **Late file:** a young program that maps its file after 3 s is proven at the next look; one that does so after 8 s is not (O2).
- **A PID used again:** by Steam's program, not proven; by the game's, proven anew; gone, not proven. Between proof and activation there is no check of the start time, only at most about 0.25 s; not a practical risk.
- **Two searches side by side**, and a prefix made again: each keeps to its own.
- **`windows_of` and `ours_of` joined with real processes** of two prefixes: raise and zoom both choose the game, and nothing once it has ended.
- **The real `raise_wine_game`,** called from a program that is not in front: it ended at the first look, asked for no proof and renewed no yield. The real reader of the front app gave a name in 200 of 200 reads. The list of Wine apps was empty, which was right.
- **The log line** by the count: game still running, 1 line; ended, none; ended and another started, none; the next game, 1 of its own. The log is opened for appending by Wine and by vuretro, so neither writes over the other.

### The prefix in `launch_game` (point 5)
It stays read, because the command needs a running app. I checked its source with a test: the prefix comes from `r.wine_prefix()`, both threads get `ours_of(&prefix)`, the count is read before `watch`, and `watch` counts twice. The project already has such a test for `launch_game`, so the Engineer can add this one and close two gaps of O1.

### Broken on purpose (5, judged by the Engineer's tests only)
| # | Break | Result |
|---|---|---|
| 1 | every Wine app counts as the game's | caught, 3 tests |
| 2 | no second look at the front after the proof | **not caught** |
| 3 | the zoom gets every Wine app | **not caught** |
| 4 | the line is written although the game ended | caught, 1 test |
| 5 | the end of a game is not counted | **not caught** |

## 5. Not run, and why
- **A window coming to the front, being centred or zoomed:** the user is at this Mac, and no window may be shown. So the activation by PID and the zoom were only read, and the list of Wine apps was never seen with an app in it.
- **Steam, a real game, D3DMetal, DXMT, a virtual desktop:** not allowed or not possible here.
- **Sikarugir:** its archive is not in the offline folder and nothing may be downloaded. That it ties the same way was seen by others (PC-HANDOFF-1).
- **Windows and Linux:** not compiled; their stand-ins were read.

**Only the user can try:**
1. Steam's window open, start a Windows game: the game comes to the front and takes the keys; Steam's window does not move.
2. The same with a console game: its window keeps the front.
3. A game that needs the zoom, with Steam's window open.
4. One D3DMetal game; look at its frame and its place.
5. If a game stays behind: look in `logs/native.log` for "no window was proven to be this game's".

## 6. Traceability
| Requirement | Covered by |
|---|---|
| REQ-FRONT-01, -02 | R1, R3, R6, R7, break 1, real Wine, real processes; on screen: open (tries 1, 3) |
| REQ-FRONT-03 | R4, R6; on screen: open (try 2) |
| REQ-FRONT-04 | R2, R7, speed and late-file cases. The 10 minutes for Guilty Gear belong to WIN-41 |
| REQ-FRONT-05 | R8, break 4, the count; the place of the count: read |
| REQ-FRONT-06 | R5, the real function; the second look: rule tested, place read |

Changelog, guide, architecture and spec are updated and say that no real game was tried.

## 7. Residual risks and recommendations
- The biggest risk left is what only the screen shows: that macOS obeys the activation by PID as it did before. The message is the same one.
- Recommended, not a condition: add the source test for `launch_game` and `watch`, and one for the second look (O1).
- My scratch folder, engine copy, prefixes and their two server folders are removed; no Wine process was left. `.claude/cargo-target/raise-win41` last built my changed copy: touch the sources before using it again.
