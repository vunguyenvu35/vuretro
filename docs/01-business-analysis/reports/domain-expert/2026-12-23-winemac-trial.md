Role: domain-expert

---
id: DE-WINEMAC-TRIAL-2026-12-23
status: final
date: 2026-12-23
author-role: domain-expert
sources: >
  docs/08-implementation/reports/engineer/2026-12-23-spike-winemac.md (r2 section, appendix C; uncommitted);
  docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md (exit criteria, revision 2026-12-23);
  trial scripts and logs under /private/tmp/claude-501/s/037950122213/scratchpad/wine-spike/trial/
  (env.sh, 00-precheck.sh, 01-reg.sh, 10-start.sh, 20-look.sh, 90-stop.sh; logs/trial.log, reg.log,
  steam-copy-DC1.log, steam-copy-DC2.log, steam-copy-C1.log, look-copy-DC1.txt, look-copy-DC2.txt, look-copy-C1.txt)
links: >
  ADR-012; STEAM-TRAY-1; CD-035 (spike approved); CD-037 (hide Steam's menu-bar icon, keep Steam running);
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-tray-icon-lifecycle.md
---

# ADR-012 r2 trial, no-click part: copy engine on the G-1 test prefix

Go from the stakeholder, 2026-12-23 ("theo khuyến nghị, vừa thử vừa làm song song"), for the G-1 test prefix only.
This report covers only the part that needs no clicks. It is not a go/no-go and not a PASS.

## Setup as run

- Machine: one Mac, macOS 27.2.1 (Darwin 27.2.0), Apple silicon with Rosetta, display 3024x1964, Dock at the bottom.
- Prefix: `~/Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir` (G-1 test prefix), server dir `server-1000011-26fec6b`. The app's prefix was not touched.
- Engine: `ENGINE=copy`, the spike's APFS copy in which only `winemac.so` differs. Precheck SHA-256: stock `e55ad44f…81d9`, copy `09d30282…a404` (the r2 build).
- Environment: the scripts' `env.sh` (`WINEMSYNC=1 ROSETTA_ADVERTISE_AVX=1 WINEDLLOVERRIDES=mscoree,mshtml=`, `DYLD_FALLBACK_LIBRARY_PATH` of the chosen engine). `WINEDEBUG=err+all,trace+systray` on DC1/DC2, `-all` on C1. No `/usr/bin/timeout`, no launcher.
- Before the trial: no steam, steamwebhelper or wineserver process. vuretro (pid 70153) was left alone.

## Steps and results

| Step | Time | Result |
|---|---|---|
| 00-precheck | 19:28 | marker touched; test Steam and Spacewar present; hashes as above. **Five orphan `winedevice.exe` processes, parent 1, no wineserver**, found before any trial run (below) |
| 01-reg | 19:29 | `HKCU\Software\Wine\AppDefaults\steam.exe\Mac Driver`: `ShowInDock=n`, `ShowTrayIcon=n` (REG_SZ), read back with `reg query`; wineserver ended |
| DC1 (copy, trace) | 19:29:06-19:31:19 | started, settled by 30 s (7 Steam processes), look at 97 s, `-shutdown` ended `steam.exe` after **2 s**, `wineserver -k` |
| DC2 (copy, trace) | 19:31:27-19:33:13 | same; 6 Steam processes from 15 s; `-shutdown` **3 s** |
| C1 (copy, plain env) | from 19:33:13 | started and **left running** for the stakeholder; 6 Steam processes from 15 s, look at about 95 s |

### The points to settle

1. **A2 runtime half: confirmed (run, 2 of 2 plus C1).** No `version mismatch` in DC1 or DC2 (`grep -ci` = 0). No `err:` line from a mac driver channel. Our driver is the one loaded: `steam.exe` is `UIElement`, which only the patch's D1 code does, and `explorer.exe` prints the patch's own trace line `owner_hides_tray_icon`. Windows come up (the main `steamwebhelper.exe` is a Foreground app with a Dock icon).
2. **Owner of Steam's tray icon (G-E): `steam.exe`. Confirmed (trace, DC1 and DC2).** Both runs: `add_icon hwnd 0x200a6 id 0x1`, then `owner_hides_tray_icon owner 0x200a6 pid 0020 exe L"steam.exe": hidden (ShowTrayIcon)`. Steam adds the icon twice (the second `NIM_ADD` for the same hwnd and id); both were hidden. No tray icon came from `steamwebhelper.exe`. The TA's ruling holds; no value is needed for the helper.
   - This also settles the engineer's open point that the P-a2 lookup (`ProcessImageFileNameWin32` on Sikarugir's `ntdll.so`, across WoW64 for the 32-bit `steam.exe`) works: it returned the image name.
   - The trace reached the launcher's log, so `explorer.exe` does inherit the first launcher's stderr (the engineer's "expected, not verified" is now seen).
3. **ShowTrayIcon took effect: confirmed (trace, 2 of 2; screen, DC1).** `modify_icon … flags f` follows, with no status item created. The DC1 capture of the menu bar showed no Steam item.
4. **Dock app types (lsappinfo), 3 of 3 runs (DC1, DC2, C1):** exactly **one Foreground** Steam process, the main `steamwebhelper.exe` (the one with `-nocrashdialog … -uimode=7`). `steam.exe` is `UIElement`. `explorer.exe` and the helper's utility/renderer processes are `BackgroundOnly`. The DC1 capture of the Dock showed exactly one Steam icon (Steam's own logo).
5. **New crash reports: none** in `~/Library/Logs/DiagnosticReports` newer than the marker, across all three runs.

### Other observations

- `err:` counts: DC1 98, DC2 93. By channel (DC1): wined3d "Using the Vulkan renderer" notices 27, HID matching 21, NTLM/Kerberos init 27, OLE/combase 13, wow64 "experimental mode" notices 3, `gldriverquery.exe` missing `SDL2.dll` 2, `winemenubuilder` 1. All are known stock noise; none names the mac driver. **The stock DS baseline was not run in this step**, so "the copy does not exceed stock" is still open.
- The ADR-011 tie: every trial process holds `server-1000011-26fec6b` (15 holders per look; 14 are trial processes, one is the stale orphan 85890).
- The helper runs with `-steamid=0`: Steam is at the sign-in stage or not yet signed in (no account data was read; only the process list).
- Captures: one of the menu bar and one of the Dock, DC1 only. The Dock strip also caught part of an unrelated browser page, so both files were deleted (guarded `rm`) after they were described here.

### Pre-existing orphans (not started by this trial, left alone)

| PID | Prefix server dir | Engine | Age at 19:28 |
|---|---|---|---|
| 85890 | `server-1000011-26fec6b` (the G-1 test prefix) | stock sikarugir-10.0 | about 22 h |
| 21721, 54920, 61612, 99659 | `server-1000011-29ec8f6` (another prefix, not the test one) | stock sikarugir-10.0 | 1.5-12 h |

They are `winedevice.exe` processes whose wineserver has gone (parent 1, no socket in the server dir). They did not block a new wineserver. `wineserver -k` does not reach them, so 90-stop's "expect none" always lists them. They match the known pattern of `winedevice.exe` outliving its server. Who stops them is for the PM/stakeholder; this trial did not.

### Script faults found (for the Engineer through the PM; not fixed in the scripts)

- `00-precheck.sh` and `01-reg.sh` source env.sh as `ENGINE=stock . env.sh`. In zsh this sets ENGINE only for the `.` command, so `log` fails under `set -u` with "ENGINE: parameter not set". The checks ran, but their log lines did not reach `trial.log`. Worked around by exporting `ENGINE=stock` before calling them; the precheck line was added to `trial.log` by hand.
- 20-look and 90-stop list every Wine process on the Mac (the filter is `.exe`), so other prefixes' processes show up.

## Exit criteria after DC1, DC2, C1 (superseded by the table in the update below)

| # | Criterion | So far |
|---|---|---|
| 1 | Reproducible build | pass (engineer, earlier) |
| 2 | ABI A1-A3, A5 | A1, A3, A5 static pass (engineer). **A2 runtime: pass** (2 runs plus C1). A3 functional, partly: windows show and the tray record is handled. The clipboard was not tested |
| 3 | Dock: one Steam icon, click brings the library forward, 5 of 5 | **lsappinfo: one Foreground, 3 of 3 starts**; screen: one Steam icon (DC1). Open: signed in plus library, the click, and 5 starts with the stakeholder looking |
| 4 | No Steam menu-bar item, 5 of 5, with and without a game; Open Steam brings the window | **without a game: hidden in 2 of 2 traced runs**, and the screen shows none (DC1). Open: C1 to C5 seen by the stakeholder, the game run, Open Steam while a game runs, another program's tray icon |
| 5 | Steam unchanged | `-shutdown` 2 s and 3 s (pass is 35 s or less); the tie holds. Open: sign-in, library, store, a game install |
| 6 | Games unchanged | not run |
| 7 | Rollback, values inert on stock | not run (stock S1 and R not run in this step) |
| A4 | No crash reports; `err:` not above stock | no crash reports (3 runs). The comparison with stock is open (no DS run) |

## Run C1, left for the stakeholder (stopped at 19:48:45; see "Update: C1 result and run C2")

| PID | Process | App type |
|---|---|---|
| 79892 | steam.exe (launcher pid) | UIElement |
| 79983 | steamwebhelper.exe (main, owns the Dock icon) | Foreground |
| 80061, 80064, 80158, 80290 | steamwebhelper.exe (utility and renderer) | BackgroundOnly |
| 80050 | steamservice.exe | none |
| 79940 | explorer.exe /desktop | BackgroundOnly |
| 79929, 79931, 79933, 79935, 79938, 79944 | services, winedevice x2, plugplay, svchost, rpcss | none |
| 79900 | wineserver of the copy engine, G-1 prefix | none |

Stop command for the next step (the same as DC1/DC2: `-shutdown`, a 35 s check, then `wineserver -k` for the G-1 prefix only):

```sh
ENGINE=copy /private/tmp/claude-501/s/037950122213/scratchpad/wine-spike/trial/90-stop.sh C1
```

## Proposed rules (for the BA's specs; IDs follow RULE-WINE-63)

- **RULE-WINE-64**: Steam on Windows owns its notification-area icon from a window of `steam.exe` (not `steamwebhelper.exe`), and adds it twice with the same hwnd and id. **Confirmed (run, wine-10.0 Sikarugir copy, `trace+systray`, 2 of 2, Steam build 1797451042)**. One Mac, one Steam build.
- **RULE-WINE-65**: Under Wine on macOS with stock `winemac`, the Steam client shows as two Dock apps; with D1 (`ShowInDock=n` for `steam.exe`), only the main `steamwebhelper.exe` is a Foreground app and `steam.exe` is UIElement. **Confirmed (run, lsappinfo, 3 of 3 on the copy)**. The stock "two icons" half comes from earlier reports and was not re-run today.
- **RULE-WINE-66**: A `winemac.so` built from clean wine-10.0 loads under Sikarugir 10.0's `win32u.so` with no driver-version mismatch, and its `explorer.exe` systray code can read a process image name across WoW64. **Confirmed (run, 2 traced runs plus 1 plain)**, for this pin only.
- **RULE-WINE-67**: `winedevice.exe` can outlive its wineserver (parent 1, no server socket) for hours; `wineserver -k` does not reach it, and it does not block a new server for the same prefix. **Confirmed (seen, five such processes on this Mac)**. Why they were left behind is a **hypothesis** (an earlier abrupt end of a server).

No data-file entry (pc_games.json, game_fixes.json) is proposed: nothing here is a per-game recipe or fix.

## Not verified

- No click and no sign-in. No library, store, install or game run (criteria 3 to 6 need the stakeholder).
- No stock baseline (S1, DS) and no rollback run (criterion 7) in this step.
- C1 runs with `WINEDEBUG=-all`, so it has no trace. That the tray icon is hidden in C1 is expected from DC1/DC2; it rests on the stakeholder's look.
- One Mac, one Steam build, one engine pin.

## Update: C1 result and run C2 (Spacewar through the hand-off), 2026-12-23 19:48-19:51

### C1 as the stakeholder saw it

- Stakeholder: "ok, chỉ có 1 icon Steam trong Dock" (only one Steam icon in the Dock). **Criterion 3, Dock count: 1 of 5 starts seen by the stakeholder.** They did not report on the menu bar, the click or the sign-in/library state, so those are not recorded for C1.
- C1 stopped with `90-stop.sh C1` at 19:48:45: `steam.exe` gone after **2 s**. After `wineserver -k`, only the five pre-existing orphans remained.

### C2 as run

| Step | Time | Result |
|---|---|---|
| Start (`10-start.sh C2`, plain app environment, `WINEDEBUG=-all`) | 19:48:56 | launcher pid 96462; 5 helpers at 15 s |
| **Steam updated itself on this start**: the client's `-buildid` went from 1797451042 (DC1 to C1) to **1797911173**. The launcher pid 96462 exited, and Steam restarted as `steam.exe` pid **96599** (parent 1) | 19:49 | the D1 result holds on the new build: 96599 is `UIElement` |
| Hand-off (`10-start.sh C2h -- steam://rungameid/480`) | 19:49:31 | hand-off launcher pid 97406, exited after handing the request over. `SteamWorksExample.exe` (Spacewar) pid **97442** within 5 s; `gameoverlayui64.exe` pid **97534** |
| `20-look.sh C2` while the game runs | 19:50 | below |
| Captures of the menu bar and Dock | 19:50:23 | below; deleted after being described (the Dock strip showed part of another app's window) |

### What C2 showed (agent side, not yet the stakeholder's look)

- **Dock app types (lsappinfo)**: `steam.exe` UIElement; main `steamwebhelper.exe` (96639) **Foreground**; Spacewar (97442) **Foreground**. Explorer, the helper's utility/renderer processes and the overlay are BackgroundOnly. That is **one Steam Foreground plus the game**, as expected.
- **Screen (capture, 19:50:23)**: menu bar, **no Steam item while the game runs**. Dock: **one Steam icon** plus a generic "exec" icon, which is Spacewar's own Dock icon (the default icon Wine gives an exe with no icon of its own).
- **Renderer (criterion 6, the "no Metal renderer" clause)**: Spacewar is a **32-bit Direct3D 9** program. It maps the copy engine's `lib/wine/i386-windows/d3d9.dll`, `wined3d.dll`, `d3dx9_42.dll`, `d3dcompiler_47.dll` and `opengl32.dll`, plus `x86_64-unix/opengl32.so` and Apple's `AppleMetalOpenGLRenderer` (macOS's OpenGL, which runs on Metal). It also maps the engine's `libMoltenVK.dylib`. **No `winemetal`, no D3DMetal, no DXMT**: these are wined3d builtins from the engine, as C-1 requires.
  - **Correction for the measure**: ADR-012 criterion 6 and 20-look expect `d3d11.dll`/`dxgi.dll`. Spacewar never loads them, so 20-look's "Spacewar modules" section is empty by design. The right measure for Spacewar is "`d3d9.dll` and `wined3d.dll` from the engine, no `winemetal`". The BA/TA should restate it, and 20-look's pattern should include `d3d9|wined3d` (Engineer).
- **ADR-011 tie**: every Steam, helper, game and overlay process holds `server-1000011-26fec6b`. The list also includes the stale orphan 85890.
- **Crash reports since the marker: none.**

### Exit criteria after C2, before the stakeholder's answer (superseded by the final table)

| # | Criterion | So far |
|---|---|---|
| 1 | Reproducible build | pass (Engineer) |
| 2 | ABI | A1, A3, A5 static pass. **A2 runtime pass.** The clipboard was not tested |
| 3 | One Dock icon; click brings the library forward; 5 of 5 | lsappinfo: one Steam Foreground in **4 of 4** starts (DC1, DC2, C1, C2, including Steam's new build). Stakeholder: **1 of 5 (C1, count only)**. Open: the click, signed in plus library, starts 2 to 5 |
| 4 | No Steam menu-bar item, with and without a game; Open Steam while a game runs | without a game: trace 2 of 2 plus a capture. **With a game: capture shows none (C2, agent)**. Open: the stakeholder's look in C2 and the other runs; the Dock click or Open Steam while the game runs |
| 5 | Steam unchanged | `-shutdown` 2 s, 3 s, 2 s; tie holds; **a Steam self-update and the restart worked on the copy**; a game starts through the hand-off. Open: sign-in, library, store, a game install |
| 6 | Games unchanged | Spacewar starts on the copy with the engine's wined3d (d3d9) and no Metal renderer. Open: keys, drawing, fullscreen, 5 minutes (stakeholder); a regular PC game on stock |
| 7 | Rollback | not run (it waits for the stakeholder's answer on C2) |
| A4 | Crash reports and `err:` lines | no crash reports in 4 runs. The comparison with a stock run is open |

### Run C2, left for the stakeholder (stopped at 19:55:13)

| PID | Process | App type |
|---|---|---|
| 96599 | steam.exe (after the self-update restart) | UIElement |
| 96639 | steamwebhelper.exe (main, owns the Steam Dock icon) | Foreground |
| 96715, 96720, 96792, 96934 | steamwebhelper.exe (utility and renderer) | BackgroundOnly |
| 97442 | SteamWorksExample.exe (Spacewar) | Foreground |
| 97534 | gameoverlayui64.exe | BackgroundOnly |
| 96722 | steamservice.exe | none |
| 96498 | explorer.exe /desktop | BackgroundOnly |
| 96475, 96477, 96479, 96481, 96486, 96501 | services, winedevice x2, plugplay, svchost, rpcss | none |
| 96471 | wineserver of the copy engine, G-1 prefix | none |

Stop command for the next step (`-shutdown` with the 35 s check, then `wineserver -k` for the G-1 prefix only; `-shutdown` also ends the game):

```sh
ENGINE=copy /private/tmp/claude-501/s/037950122213/scratchpad/wine-spike/trial/90-stop.sh C2
```

### Rules proposed from C2

- **RULE-WINE-68**: Spacewar (appid 480, `SteamWorksExample.exe`) is a 32-bit Direct3D 9 program. On Sikarugir 10.0 it renders through wined3d's d3d9 on OpenGL and never loads `d3d11.dll` or `dxgi.dll`. **Confirmed (run, lsof, C2)**. So it cannot show whether a D3D11 path is unchanged; criterion 6 needs a D3D10/11 game for that.
- **RULE-WINE-69**: A Steam client self-update under Wine ends the first `steam.exe` and restarts it with a new pid (parent 1). Any check by the launcher pid loses track of Steam; checks must match `steam.exe` by image path (as 90-stop does). **Confirmed (run, C2, buildid 1797451042 to 1797911173)**.

### Not verified (C2)

- The stakeholder has not looked at C2 yet: drawing, keys, the Dock click while the game runs.
- Fullscreen, 5 minutes of play, a store page and a game install were not done.
- The stock rollback was not run (on hold until the stakeholder answers).

## Final: C2 result, stock rollback, clean-up, 2026-12-23 19:55-19:58

### C2 as the stakeholder saw it

The stakeholder answered "ok" to the four checks for C2:
- no Steam item in the menu bar while the game ran;
- one Steam Dock icon plus the game's;
- Spacewar drew and took keys;
- a click on the Steam Dock icon during the game brought Steam's window up.

**Recorded as seen by the stakeholder.**

C2 was stopped with `90-stop.sh C2` at 19:55:13. `steam.exe` was gone after **2 s**, and `-shutdown` also ended Spacewar and the overlay.

### Stock rollback run R (ENGINE=stock, values still set)

- Setup: the stock engine, read only. `reg query` before the start showed `ShowInDock=n` and `ShowTrayIcon=n` still set. `WINEDEBUG=err+all,trace+systray`, the same as DC1/DC2, so the counts compare. Steam build 1797911173 (the updated one).
- Start at 19:55:29 (launcher pid 9935); 6 Steam processes from 15 s. Look and captures at about 97 s and at 19:57:08.
- **The values are inert on stock (confirmed, run):**
  - lsappinfo: `steam.exe` is **Foreground** and the main `steamwebhelper.exe` is **Foreground**, so two Steam Dock apps. The capture showed **two Steam icons** in the Dock.
  - Trace: `add_icon hwnd 0x200a6 id 0x1`, then `modify_icon created status item`, with no `owner_hides` line (the stock driver has no such code). Steam deleted its icon once and added it again, and a status item was created each time. The capture showed **one more status item in the menu bar** than in the copy runs. It is drawn as a small "«" glyph, so I cannot say from the picture alone that it is Steam's logo. The trace says it is Steam's.
- Driver: no "version mismatch". The server-dir tie held (15 holders, one of them the stale orphan 85890).
- `err:` lines: **stock R 92**, against **copy DC1 98 and DC2 93**. The channels are the same in both. The small differences are one fewer NTLM/Kerberos/OLE round and two fewer wined3d notices on stock. None is a mac driver line. Read: **the copy does not add errors.** One caveat: DC1/DC2 ran on Steam build 1797451042 and R on 1797911173.
- Stop with `90-stop.sh R` at 19:57:24: `steam.exe` was gone after **3 s**, then `wineserver -k`.
- Captures deleted after being described (the Dock strip showed part of another app's window).

### Clean-up and final state

- Values removed with the stock engine's `reg delete`: `ShowInDock`, `ShowTrayIcon`, then the empty `steam.exe\Mac Driver` key. `user.reg` of the test prefix has **no** `ShowInDock`/`ShowTrayIcon` line.
- An empty `[Software\\Wine\\AppDefaults\\steam.exe]` key is left, with no values. It is inert: Wine reads values, not keys. It was most likely created by today's `reg add`, but I could not prove it was not there before, so I did not delete it.
- Wine processes: none from this trial. The wineserver of the test prefix has ended.
- The five pre-existing orphan `winedevice.exe` processes (85890 for the test prefix; 21721, 54920, 61612, 99659 for prefix `server-1000011-29ec8f6`) are still there, untouched.
- Crash reports newer than the 19:28 marker: **none**, across all five runs (DC1, DC2, C1, C2, R).
- The engine copy, the logs and `trial.log` stay in the scratch folder. vuretro (pid 70153) was never touched.

## Final exit criteria (ADR-012 as amended)

| # | Criterion | Result | Evidence | What stays unverified |
|---|---|---|---|---|
| 1 | Reproducible build | **pass** | two clean builds, identical SHA-256 (Engineer) | none |
| 2 | ABI (A1-A3, A5) | **pass** | A1, A3, A5 from static checks. A2 at runtime: no "version mismatch" in 3 traced runs, and the patch's own code ran (UIElement, the `owner_hides` trace). A3 in use: windows, tray records, a game | the clipboard was not tested |
| 3 | One Steam Dock icon; a click brings Steam forward; 5 of 5 | **open, all evidence positive** | lsappinfo one Steam Foreground in **4 of 4** copy starts, across two Steam builds. Stakeholder: one icon in C1 and C2, and a click brought Steam's window up (C2, during the game) | **2 of the 5 starts** seen by the stakeholder; the click with the library open and signed in |
| 4 | No Steam menu-bar item, with and without a game; Steam reached through Open Steam | **pass on what ran; count short** | trace hidden in 2 of 2; captures none in DC1 and C2; stakeholder none during the game (C2) | 5 starts seen; vuretro's own Open Steam button (the trial used the Dock click and the hand-off, not the app); "another program's tray icon still shows" (none at hand) |
| 5 | Steam unchanged | **open** | `-shutdown` 2, 3, 2, 2 s (pass is 35 s or less); a self-update and restart worked on the copy; a game starts through the `steam://rungameid` hand-off; the ADR-011 tie holds for Steam, helper, game and overlay | Steam was **never signed in** in this trial (`-steamid=0`): sign-in, library, store page and a game install were not done |
| 6 | Games unchanged | **open, positive** | Spacewar on the copy: draws and takes keys (stakeholder); the engine's wined3d d3d9 on OpenGL, no winemetal/DXMT/D3DMetal | 5 minutes of play, the fullscreen toggle; a D3D10/11 game (Spacewar is D3D9); a regular PC game on stock (unaffected by construction: the stock engine's SHA is unchanged, but not run) |
| 7 | Rollback: values inert on stock | **pass** | run R: two Dock apps, Steam's status item created, normal start and stop | "deleting the copy" was shown by running stock with the copy left in place (same effect, since the copy is a separate folder) |
| 8 | Esc closes the tray menu | dropped by the revision | - | - |
| A4 | No crash reports; `err:` not above stock | **pass** | 0 crash reports in 5 runs; err 98/93 copy against 92 stock, same channels, no mac driver lines | the runs were on two Steam builds |

Overall: **every measured point passed; nothing failed.** What is open is coverage: signed-in Steam use (library, store, install), the 5-start counts seen by the stakeholder, vuretro's own Open Steam path, and longer play with fullscreen.

## Recommendation for the go/no-go on ADR-012 (the stakeholder decides)

| Option | What it means | For | Against |
|---|---|---|---|
| **A. Go, with the open checks moved into STEAM-TRAY-1's acceptance (recommended)** | Accept ADR-012. The open items (signed in: library, store, a game install; 5 starts; Open Steam from vuretro; 5 minutes plus fullscreen; one D3D11 game through Steam on the copy) become blocking acceptance tests of the packaged build, before any release | the mechanism is proven on every point that can fail at the driver level; the packaging work (already chosen: winemac.so built into the app) can start now; signed-in checks are more realistic on the real build than on the spike | if a signed-in flow breaks, it is found after some build work (which can still be stopped before release) |
| B. Finish the spike first | One more session on the test prefix: sign in, library, store, install, 5 starts, 5 minutes plus fullscreen; then decide | the decision rests on the complete criteria list | it needs a Steam sign-in on the test prefix and about 20-30 min of clicks, and it delays the build work |
| C. No-go | E5 (guide text) plus the upstream request with the patch | no native binary to maintain | it drops a fix that worked on every point measured |

Why A: the patch touches only the Dock activation policy of `steam.exe` and the creation of Steam's status item in `explorer.exe`. Sign-in, the store and installs run in `steamwebhelper.exe` and in Steam's own code, which the patch does not touch. The C2 click showed that the hidden-from-Dock `steam.exe` does not stop Steam's window from coming up. The remaining risk is low but not zero: a Steam dialog owned by `steam.exe` itself (rather than the helper) might not come to the front. The signed-in tests in A must cover exactly that.

## Rules proposed from the rollback

- **RULE-WINE-70**: Under stock wine-10.0 `winemac`, the per-exe values `ShowInDock` and `ShowTrayIcon` are ignored: Steam shows two Dock apps and its status item. **Confirmed (run R, lsappinfo, trace, capture)**.
- **RULE-WINE-71**: Steam on Wine deletes its notification icon and adds it again early in a start (same hwnd and id), so a hide rule must act on every `NIM_ADD`, not just the first. **Confirmed (trace: twice on the copy in each of DC1/DC2, once delete and re-add on stock R)**.

## Not verified (whole trial)

- Steam was never signed in. No library, store, install, Steam Guard or friends windows.
- vuretro's own Steam path (the app's Open Steam and Play buttons, the packaged build) was not used. The trial started Wine directly with the app's environment.
- Counts: 4 copy starts by lsappinfo, 2 seen by the stakeholder (the criteria ask 5).
- One Mac (macOS 27.2.1), one engine pin (sikarugir-10.0), two Steam builds (1797451042 and 1797911173), one game (Spacewar, D3D9).
