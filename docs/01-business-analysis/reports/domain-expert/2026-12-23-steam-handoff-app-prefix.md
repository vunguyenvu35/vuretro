Role: domain-expert

---
id: DE-STEAM-HANDOFF-APP-PREFIX-2026-12-23
status: draft
date: 2026-12-23
author-role: domain-expert
sources: >
  Runs on the stakeholder's Mac (Apple chip, macOS 27.2.1), 2026-12-23 08:13-08:24, in the app's Steam prefix
  ~/Library/Application Support/dev.vuvn.vuretro/native/steam/prefix with the Sikarugir 10.0 engine.
  ps / ps -E of the running wineserver, lsof, the four macOS crash reports of `wine` in
  ~/Library/Logs/DiagnosticReports (08:13:43, 08:14:57, 08:16:08, 08:18:42), the registry values SteamExe,
  SteamPath, Universe, RunningAppID, ActiveProcess\pid (user.reg, both prefixes, nothing else read),
  the steam URL handler in system.reg, steamapps/ listings, two hand-off attempts of mine (output in
  /private/tmp/claude-501/s/037950122213/scratchpad/handoff/a1.log, a2.log).
  Code read only: crates/library/src/adapters/steam/{command,play,real}.rs, wine_installer.rs (machine_env),
  engines.rs (env_for) on feature/STEAM-1-slice3-play (worktree eng-steam3).
  Not opened: Steam/config/, userdata/, Steam/logs/, loginusers.vdf, config.vdf, localconfig.vdf, ssfn*, AutoLoginUser.
links: STEAM-1 slice 2 (Uninstall), slice 3 (Play); DE-G1-RESULTS-2026-12-22; RULE-WINE-21
---

# Why `steam.exe -- steam://install/480` did nothing in the app's prefix

Labels: **confirmed (run)** = seen on this Mac today; **documentation** = public sources, not re-read; **hypothesis** = not shown.

## 1. Cause

- **Exit 136 is a crash of the `wine` launcher itself, before any Windows output.** confirmed (run): each of the main session's three runs (08:13:43, 08:14:57, 08:16:08) and my attempt 1 (08:18:41) left a macOS crash report `wine-2026-12-23-*.ips`: `EXC_ARITHMETIC` / `SIGFPE` (integer divide, code 1), x86_64 under Rosetta, on Wine's Windows main thread (started from `ntdll.so`), same fault address `0x20806543c` in all four. 136 = 128 + 8 (SIGFPE). With `WINEDEBUG=+seh,+process` the output was empty: it dies before Wine prints anything. The running Steam never received the command.
- **The hand-off works when the launcher has the same environment as the running Steam.** confirmed (run): the prefix's `wineserver` was started by the app with `WINEMSYNC=1`, `ROSETTA_ADVERTISE_AVX=1`, `WINEDLLOVERRIDES=mscoree,mshtml=`, `WINEDEBUG=-all` (read from its environment). Attempt 2, with those variables and the Steam folder as working folder (as the app's builder does), ended at once with **exit 0**, no crash report, only normal Wine noise in the output.
- **Which variable matters: not isolated** (two attempts only). The main session's runs and attempt 1 lacked `WINEMSYNC`, `ROSETTA_ADVERTISE_AVX`, `WINEDLLOVERRIDES` and the working folder. Hypothesis: `WINEMSYNC` (a client without msync talking to a wineserver running msync; Sikarugir's Wine is not expected to survive the mismatch cleanly, documentation for the msync/esync family says the client must match the server). `ROSETTA_ADVERTISE_AVX` is the second candidate. A third run that adds only `WINEMSYNC=1` would settle it; I did not run it (limit of 2).
- **Not the cause** (confirmed (run)): the registry hand-off values are identical in the two prefixes (`SteamExe` = `c:/program files (x86)/steam/steam.exe`, `SteamPath` = `c:/program files (x86)/steam`, `Universe` = `Public`); the running steam.exe (macOS pid 82232) held the same wineserver directory `server-1000011-29ec8f6` (= dev/inode of the prefix) as the wineserver 79803; the engine is the same. `ActiveProcess\pid` was `0x1e4` (a Windows pid, cannot be matched to a macOS pid without Wine; not needed, since the launcher crashed before reading it). The G-1 runs worked because its `env.sh` set `WINEMSYNC=1 ROSETTA_ADVERTISE_AVX=1` and the same overrides (confirmed by reading the script).
- Side fact, confirmed (run): `/usr/bin/timeout` is SIP-protected and strips `DYLD_*` (the attempt 2 output says FreeType and gnutls were not found). The hand-off still worked without them. RULE-WINE-21 applies to any wrapper in `/usr/bin`.

## 2. Did Steam act on the hand-off? Not verified

- After attempt 2 (08:19:33) no `appmanifest_480.acf` appeared up to 08:23:43 (G-1: manifest within about 30 s). Steam then **exited cleanly** around 08:22:30 (`ActiveProcess\pid` = 0, wineserver gone, no crash report). I sent no signal and did not stop it; who quit it is not known to me.
- Meanwhile `Pentasma (Free)` (appid 1226360) was installed: its folder was created at 08:19:05, **before** attempt 2 and after attempt 1 crashed, so not by my commands (inference: the stakeholder installed it from Steam's window). `libraryfolders.vdf` `apps` holds only 1226360.
- So: exit 0 means the launcher ran and ended (hand-off, as in G-1), not that Steam queued 480. Possible reasons it did not show: an install dialog waiting in Steam's window (I took no capture), queued behind Pentasma, or lost when Steam quit. The stakeholder can tell by looking at Steam.

## 3. Impact on vuretro

- **Play (`-applaunch`) and Uninstall (`steam://uninstall`) as built: not affected by this crash** (inference from code + attempt 2). `command::build` gives every Steam command the same variables as the start of Steam: `machine_env` (`WINEMSYNC=1` for Sikarugir on an Apple chip, `ROSETTA_ADVERTISE_AVX=1` when translated), `WINEDLLOVERRIDES`, `WINEPREFIX`, `DYLD_FALLBACK_LIBRARY_PATH`, working folder = Steam folder. That is what attempt 2 used.
- `real.rs` `run` treats a non-zero exit as failure. The hand-off exit is **0** (confirmed (run), once, for `-- steam://install/480`; G-1's 127 was meaningless). Not run: the exit of `-applaunch` and of `steam://uninstall/<id>` hand-offs.
- **Risk 1 (real):** the variables must stay identical between the command that started Steam and every later command. If one path builds without `machine_env` (or the machine detection differs between calls), the launcher crashes with exit 136 and the app reports "could not be handed to Steam". Worth one test asserting that `Steam(Silent)`, `AppLaunch`, `Uninstall`, `Shutdown` and `RegQueryActiveUser` all carry the same environment.
- **Risk 2 (unverified):** Uninstall passes `steam://uninstall/<id>` **without `--`**; the prefix's own URL handler is `"...\steam.exe" -- "%1"`, and G-1 only proved the `--` form. Recommend the builder uses `-- steam://uninstall/<id>` (the handler's form), or the Tester checks the bare form once.
- Any manual or scripted command in this prefix (diagnostics, tests, user guide) must use the app's environment; without it the result is exit 136 and nothing happens.

## 4. Recommended fix

- Product: no change needed for the crash; add the "same environment for every Steam command" test and use the `--` form for Uninstall (Engineer, after the TA/BA agree; I write no code).
- Process: diagnostic runs in the app prefix use the same variables as the app (`WINEMSYNC=1 ROSETTA_ADVERTISE_AVX=1 WINEDLLOVERRIDES=mscoree,mshtml=`, Steam folder as working folder).
- User step: none. The stakeholder may check Steam's window for a pending "Install Spacewar" dialog next time Steam runs, and say whether they quit Steam at about 08:22.

## 5. Rules proposed (numbering continues RULE-WINE-49)

- **RULE-WINE-50**: A `wine` command into a prefix whose wineserver runs with `WINEMSYNC=1` must carry the same sync and Rosetta variables; on Sikarugir 10.0 a command without them (`WINEMSYNC`, `ROSETTA_ADVERTISE_AVX`, overrides) crashed the launcher with SIGFPE, exit 136, no output. **Confirmed (run)** for the set; which single variable is the trigger is a **hypothesis** (`WINEMSYNC`).
- **RULE-WINE-51**: A successful hand-off of `steam.exe -- steam://...` to a running Steam ends with exit 0 within a second. **Confirmed (run, once)**; for `-applaunch` and `steam://uninstall` **hypothesis**.
- **RULE-WINE-52**: `/usr/bin/timeout` (and any SIP-protected wrapper) strips `DYLD_*`; do not wrap Wine commands in it when the engine needs `DYLD_FALLBACK_LIBRARY_PATH`. **Confirmed (run)** (extends RULE-WINE-21).

No data-file entries proposed (`pc_games.json` / `game_fixes.json` are not concerned).

## 6. Privacy check

`a1.log`: empty. `a2.log` (21 lines, all reviewed): no Steam ID (`7656119…` pattern: 0), no account or login value; kept. Account name: not found. AutoLoginUser was not read.

## 7. Addendum (08:24): Play of Pentasma (Free) said "Steam did not start" while Steam ran

Inputs: vuretro's own `logs/steam.log` (4561 lines; Steam ID pattern: not found; account name: not found, no line of the app carries one), the code of `feature/STEAM-1-slice3-play` at 43f09ed (read only; the app was built from 8da2a28, I assume the same Play path), `ps`, `lsof`, `vmmap` (read only) of a Wine process of the app prefix, crash reports.

**Which step failed (confirmed from code + log):** the only app line is `[1797989079] Play: app 1226360 ended with SteamDidNotStart` (08:24:39). In `steam_play::wait_and_launch` that issue comes from two places only: `start_steam` failing (it would also write "Play: Steam could not be started"; absent) or **`steam_running()` false for `EARLY_END` = 10 s after the start**. So Steam was started (the stakeholder saw PID 72472 up about 26 s) and the app **never recognised it as running**. The `-applaunch` hand-off was **never sent** (no "could not be handed" line, and no `wine` crash report after 08:18, so no exit-136 launcher either). Not a Wine or Steam failure.

**Why it was not recognised (inference, not reproduced: Steam is not running now and I may not start it):** `steam_running` = some process tied to the prefix by `Tie::ours_with_regions` and classified `steam.exe`. The tie rests on the server directory `server-1000011-29ec8f6`:
- A Wine process holds that folder **only as memory mappings** (`txt REG .../tmpmap-*`, confirmed (run) by `lsof` on the app prefix's `winedevice.exe` 21721; no descriptor). Wine unlinks its tmpmap files after creating them (documentation, Wine server source). So the descriptor pass finds nothing and **only the bounded region walk** (4096 calls, **10 ms**) can tie `steam.exe`.
- A small Wine process of this engine has about **2,950 regions** (vmmap of 21721, confirmed (run)); a starting `steam.exe` under Rosetta has more, and the machine is busy (wineserver start, Rosetta translation, webhelpers). The Engineer's own r-handoff already records the warm probe hitting the time bound (21.9 ms > 20 ms target, `time_bound` growing each round).
- **A negative verdict is cached for the life of the process** once it is 5 s old (`matching.rs` line ~210: `if ours || age >= SETTLED_SECS` → insert `ours = false`), and a `TimeBound`/`CallBound` walk counts as "not ours". So one walk that runs out of time at age ≥ 5 s makes `steam.exe` "not ours" forever, and with `EARLY_END` 10 s the Play fails at about 10-12 s, while Steam keeps running. This matches what the stakeholder saw.
- Side fact: the SIGFPE of section 1 is at `0x20806543c`, inside the range where `libRosettaRuntime` is mapped in another process of this engine (208015000-20807d000, vmmap): the launcher crash is inside Rosetta's runtime (inference; supports `ROSETTA_ADVERTISE_AVX` or the msync mismatch as trigger, still not isolated).

**What the Engineer should change (for the TA to confirm; I write no code):**
1. **Do not cache a negative verdict from a walk that hit a bound.** Cache "not ours" only when the walk ended (`Ended`/`Failed` at the end of the address space); after `TimeBound`/`CallBound`, walk again on the next poll (or continue from the last address).
2. **Tie the PID the app spawned.** G-1 confirmed that the PID returned by spawning `wine steam.exe` is the `steam.exe` process itself (RULE-WINE-37 notes). When Play starts Steam, that child PID (while alive and its command line is `...\steam.exe`) is Steam: no walk needed. Keep the walk for a Steam started elsewhere.
3. **Do not fail "did not start" while the spawned child is alive.** `EARLY_END` should count from the child's exit (or from the moment nothing of the prefix, including its wineserver, is seen), not from a probe that cannot see it; the 210 s Ready limit stays the bound.
4. **Log the tie stats on every Play failure**, not only when a game ends ("region pass on N processes: H tied, C call bound, T time bound, F not tied"), so the next report names the cause without a rerun.
5. Keep one environment for every Steam command (section 3, risk 1) and use `-- steam://uninstall/<id>` (risk 2).

**What the Tester should check after the change:** Play with Steam not running (cold, the app starts it), Play with Steam already running (warm), each 3 times on this Mac; `steam.log` tie stats show `steam.exe` tied; the game process appears. Not verified by me: any of this.

The later line `[1797989131] processes of Steam's Windows are still listed` (08:25:31) is the app's own; Steam and its wineserver were gone at 08:24-08:25 (`ps`), only an orphan `winedevice.exe` (21721, 54 min old) of the app prefix and one (85890) of the G-1 prefix remain. Who ended Steam is not known to me; I signalled nothing.
