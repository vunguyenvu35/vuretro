---
id: TEST-STEAM-TRAY-1-DOCK-2-r1
status: draft
date: 2026-12-24
author-role: tester
sources: docs/01-business-analysis/spec/steam-engine-patch.md; docs/03-design/STEAM-TRAY-1/tech-design.md section 16; ADR-012 revision (c); CD-038; CD-041; docs/08-implementation/reports/engineer/2026-12-24-handoff-steam-tray-1-steam-dock-2-r1.md
links: STEAM-TRAY-1; STEAM-DOCK-2
---
Role: tester

# Test report: STEAM-TRAY-1 + STEAM-DOCK-2, one change, r1

- Build tested: `d30c156` (code head `2888eff`; the last commit adds only the handoff report). The worktree was clean at the start and at the end.
- Date: 2026-12-24. Environment: one Mac, Apple silicon, macOS 27.2.1 (26B131), Apple clang 21.0.0.
- Method: a clean `git archive` extract with its own cargo target folder. No Wine, Steam or vuretro was started by the Tester.

## 1. Verdict: PASS

Every check that needs no user was run or read and holds, with no blocker, major or minor defect. The user's go on the trial and the acceptance round come after the merge (CD-041 section 7). They are listed as not run in section 5. Neither item is Done before that round.

## 2. Figures and checks

| Check | Result |
|---|---|
| Clean handoff (PRO-34) | run: worktree clean, head as stated |
| `cargo fmt --check`, root and `src-tauri` | run: clean |
| clippy `-D warnings`: library, runner, `src-tauri` | run: clean |
| library tests | run: 677 passed, 0 failed, 21 ignored |
| runner tests | run: 72 passed, 0 failed, 1 ignored |
| `src-tauri` tests | run: 34 passed, 0 failed |
| R-01, the copy on a real engine | run: passed; 72 ms the first time, 2 ms after that, about 1.4 MB; only `winemac.so` differs |
| R-02, exports | run: passed; only `_macdrv_functions` is missing against stock, as ruled |
| R-03, imports | run: passed; 37 from ntdll and 65 from win32u, none missing |
| M-01, vendored `build.sh` twice, in two different work folders | run: both `84012d62…3983` |
| Tests fail without the product code | run: 20 of 20 mutations caught (section 4.2) |
| The Tester's own cases on the engine copy | run: 5 of 5 passed (section 4.1) |
| Trial merge with `origin/main` `bfaaaee` | run: no conflict; `crates/`, `src-tauri/`, `vendor/` and the root Cargo files identical to the tested head |
| Revert of `132b930` | run: no conflict on the head or on the merged tree. On the head: `winemac.so` is r2 (`09d30282…a404`), clippy of library and runner clean, library 675 passed and 23 ignored, runner 72, `src-tauri` 34, 0 failed |
| docs-linkcheck | run: exits 1 with 142 problems on the merged tree. Against `main` at `eb089d5` (144) the merge fixes 4 and adds 2. The 2 new ones are paths to git-ignored build folders in Engineer reports |
| UI tests, `npm run build` | skipped: the change touches no file in `ui/`, `scripts/` or `package.json` |
| Full suite | skipped: the user did not ask "test all" |
| CI | skipped: CI is off |
| Linux and Windows builds | skipped: no such machine; only the code's platform guards were read |
| Packaged app | skipped: the PM builds it after the merge |

R-01 to R-03 used a copy of the engine left in scratch by an earlier test, not the installed one, because the user's data folder was off limits. Its `winemac.so` has the paired stock SHA-256 (`e55ad44f…81d9`). The Engineer ran the same three checks on the installed engine.

## 3. Defects

**New: none.**

Observations, not defects:
- **O-1, documents.** The handoff lists AC-T11 and AC-T20 as unfinished. They were run on 2026-12-24 and need to be filed (section 4.4).
- **O-2, a leftover process means one run on the stock engine.** If anything of the Steam prefix still runs at the first start after the update, no copy is made. That run shows two icons and the log says `no-copy`. This is by design (REQ-STEAMPATCH-11), but the user could mistake it for a failure. Quit the old vuretro first.
- **O-3, how the soak time is counted.** The report's 1.501 to 1.505 s starts when the driver notices that no window is left. The spec counts from the moment the window is ordered out. Counted that way the longest soak close is 1.616 s, still under 2.0 s.
- **O-4, documents after the merge.** ADR-012 and SECURITY-PRIVACY still say "not merged yet" (DOCREF-IFDD-2 covers this).
- **O-5, user guide.** PC-INSTALL does not mention the rare case of an icon that takes about 4.5 s to go, or that a click clears a leftover icon. One sentence would help.

**Old problems, not caused by this change:**
- USAGE.md has no Steam section (DOCREF-USERGUIDE-1).
- First-time setup and "Uninstall in Steam" do not yield the front (STEAM-FRONT-1).
- Dead code off macOS (NONMAC-DEADCODE-1).
- The small check-then-act window in the copy code (STEAMTRAY-NOFOLLOW-1).

## 4. Beyond the suite

### 4.1 The diff and the engine copy

By reading the whole code diff:
- **Values.** The three values are written only in `SteamAdapter::start`, only when `steam.exe` does not run, and before it starts. They go through the Steam command builder, which always sets the Steam prefix. A hand-off writes nothing. A failed write is one log line and Steam still starts.
- **Reach.** No code outside the Steam folder can build that command. Imported games keep the stock engine.
- **Override.** `VURETRO_STEAM_ENGINE=stock` is read once, when vuretro starts.

The Tester's own cases used the real driver files on a small fake engine:

| Case | Result |
|---|---|
| Full disk (a real, filled 60 MB APFS volume) | stock engine, `clone-failed (errno 28)`, nothing left behind, stock files unchanged; with space again the copy is made |
| Disk that cannot clone (a real HFS+ volume) | stock engine, `errno 45`, no folder left |
| Half-made copies: work folders, no mark, cut `winemac.so`, stock `winemac.so` under a good mark, no `wine` | each one is made again; stock files unchanged |
| Upgrade from no copy, and from r2 | while something runs: stock, nothing touched. Next cold start: the r3.1 copy is made and the r2 copy removed. The way back to r2 also works |
| Folder that cannot be written; Remove Steam | stock engine, `errno 13`; Remove Steam takes the copy and leaves a foreign folder and the stock engine |

The full disk stopped at the clone step. A failure while writing `winemac.so` itself is covered by the project's test U-06, not by a real full disk.

### 4.2 Mutations: all 20 caught

- **Values:** not written; also written on a hand-off; written after `steam.exe`; helper row missing; helper data `n`; a failed write stops the start.
- **Copy:** made under a running Steam; its SHA not checked; stock `winemac.so` not checked; written bytes not checked; failed copy left behind; no pruning; override ignored; Remove Steam keeps the copy; r2 SHA in the constant; template prefix made from the copy.
- **Open Steam:** yield after opening; renewal after a failed open; renewal that never stops early; a late answer ends it.

### 4.3 The binary and the licence

- `winemac.so` is `84012d6271213eb48478732e34de73732e67bc92141b77c18741ea1749263983`, 545,344 bytes. This equals the app's constant, SOURCE.md, SHA256SUMS.txt and both rebuilds.
- The patches are `26199827…` (first) and `dcb9d6dc…` (second), as reported. `build.sh` applies them in that order and never the dropped T1/T2 variant.
- **Complete for a local build:** both patches, the build script, the base source address with its SHA-256, the change notice with date, and an LGPL text identical to the one in the Wine 10.0 tarball.
- **Missing for a release:**
  1. The Wine 10.0 source tarball mirrored next to the release.
  2. The LGPL text and the notices delivered with the app. `tauri.conf.json` bundles neither; no built app was inspected.

### 4.4 The soak and the later starts, from the logs

**32 of 32 is confirmed**, by a separate count of the driver's own trace:
- Each of the 32 closes has a leave that macOS accepted, a confirmation 0.5 s later, and a reopen. The last 16 ran under load.
- Each of the 32 leaves also has a tile removal in the Dock's own log close to it. The tile names are hidden there, so this supports the count but does not prove it alone.
- There was no retry, lost timer, version mismatch, `err:` line from the mac driver or crash report.
- macOS misreported the Dock state twice; the driver handled both.
- The script's own figure of 4 leaves comes from a macOS log that dropped lines. It is not usable, as the Engineer says.

| Closes on r3.1 | By command | By the X |
|---|---|---|
| Probe rounds | 2 | 0 |
| Soak | 32 | 0 |
| Idle check | 1 | 0 |
| AC-T11 starts, 2026-12-24 | 5 | 0 |
| **Total** | **40, all good** | **0** |

**No close happened while Steam was the active app.** The trace says `active 0` at all 40, so handing the front to another app has never run on r3.1.

- **AC-T11, team part: holds, 5 of 5.** Each cold start had one Steam process in the Dock, one close (icon gone 1.505 to 1.594 s after the window) and one reopen.
- **AC-T20, team part: holds, one start.** On the stock engine with the three values set, two Steam processes were in the Dock, and both were still there 14 s after the close.
- **The menu-bar item is not verified by either.** The script counted none on the stock engine too, where one is expected, so its zero proves nothing.

### 4.5 Open Steam

- The order is yield, open, then renew; there is no renewal if opening failed.
- The renewal is at most 120 rounds of 0.5 s. It ends once vuretro is no longer in front. If the app's main thread is busy, each round can take 0.25 s more, so about 90 s at worst.
- Play's own calls are unchanged. The shared function was split in two and behaves the same.
- Not tried with a real Steam.

### 4.6 Documents the user reads

PC-INSTALL.md and CHANGELOG.md describe the change correctly, including the fallback. The changelog says honestly what is not yet checked. USAGE.md is not changed and says nothing wrong about it.

## 5. Not run, and why

**Only the user can check these**, on a build of `main` with their own Steam, in this order. Quit the old vuretro completely first.

1. **Open Steam.** No new setup, no sign-in, no "Wine configuration is being updated" window, games still there. One Dock icon, **no Steam item in the menu bar**, window in front, typing works without a click. `steam.log` should say `the patched copy (sikarugir-10.0, winemac 84012d627121)`. If it says `the stock engine`, note the reason and stop: the checks below would test the wrong driver. (AC-A1, AC-A5)
2. **Close with the X while Steam is the active app**, three times, with Open Steam after each. The icon goes within about 2 s, Steam leaves Cmd-Tab, another app's menu bar shows, and Steam comes back in front and takes typing. (AC-A6, AC-T19)
3. **A Steam game with Steam's window closed.** Only the game's icon, keys work without a click, no Steam icon after Stop. If a Steam notification appears, does the game keep the keyboard? This is the one case the TA says does not fail safe. (AC-A2, AC-A8, AC-T16, AC-T18)
4. **Minimize**, then click the icon. (AC-A7, AC-T12)
5. **Hide**, with Cmd+H or the menu, for 5 s or more, then click the icon. (AC-A7, AC-T22)
6. **Click the icon and switch apps** three times, and once with Steam on another Space. The icon stays. (AC-T23)
7. **Full screen** for 30 s, then close from it. No empty Space is left. (AC-T17)
8. **Quit vuretro with Steam's window closed.** No Steam process is left. (AC-A3, AC-A9)
9. **One imported Windows game** runs as before. (AC-A4)
10. **The rest of CD-038:** store and a game install, five starts, five minutes of a game in full screen, one D3D11 game from Steam.
11. **Last, because it needs signing out:** sign-in to main window, and Big Picture. The icon does not flicker. (AC-T15)

**Read, not run again by the Tester:**
- the driver-version and call-table checks (A2, A3), from the reports of the Engineer and the TA;
- the test program outside Wine (AC-T24), whose log says 0 failures.

## 6. Traceability

| Requirement | State |
|---|---|
| AC-01 to AC-11, AC-12 to AC-16 | covered |
| AC-T10 | covered: rebuild, exports and imports run; A2 and A3 read |
| AC-T11, AC-T13, AC-T14 (a), AC-T20, AC-T21, team parts | covered by reading the logs |
| AC-T24 | read |
| AC-T12, T15 to T19, T22, T23; AC-A1 to A9; the five CD-038 checks | not run, user only |
| Tech design 16.6b, items 1 to 4 | met; item 5 is this report |

## 7. Residual risks and recommendations

- **The largest risk is closing with the X while Steam is active.** The previous build, r3, failed at a real close, and this path has not run on r3.1. That is why it comes right after the first start.
- If the icon stays after a close, note the time. A click on the icon or an app switch should clear it.
- **Way back:** `git revert 132b930`. It builds and its tests pass here. Steam's icon then stays after a close.
- Everything comes from one Mac, one Steam build and one engine version.
- No release before the user's round and the two licence points in 4.3.

---

**Evidence kept:** `/private/tmp/claude-501/s/837890841234/scratchpad/tester-dock2-RVLHgf` holds the check logs (`log-*.txt`), both rebuilt drivers (`m01-a`, `m01-b`), the mutation results and the scripts. The build folders were removed. The folder is temporary.
