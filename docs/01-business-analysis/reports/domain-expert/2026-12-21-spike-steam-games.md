Role: domain-expert

---
id: DE-SPIKE-STEAM-2026-12-21
status: draft
date: 2026-12-21
author-role: domain-expert
sources: >
  Local, read on 2026-12-21 (read-only, nothing executed):
  docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md (all sections);
  docs/04-wbs/backlog.md (BBTAG-PLAY-1, PFX-WINVER-1, PC-QUICKEXIT-1); docs/09-user-guide/PC-INSTALL.md (lines 61-62, 132, 216-226, 252);
  crates/library/src/adapters/engines.rs (DEFAULT, SIKARUGIR, engine_for, copies_dir); crates/library/src/adapters/wine_installer.rs (WINE_URL, DXVK/DXMT URLs, BASE_VERBS, gptk);
  crates/library/data/pc_games.json; crates/library/data/game_fixes.json;
  <data>/native/engines/sikarugir-10.0/wswine.bundle/{version, lib/wine/x86_64-windows/kernelbase.dll strings, dcomp.dll size};
  <data>/native/wine/Wine Staging.app/.../lib/wine/x86_64-windows/{kernelbase.dll, dcomp.dll} (strings, size);
  <data>/native/wine/winetricks (load_steam, the app's pinned 20240105 copy);
  ~/Library/Application Support/portingkit/{config.json, config-dev.json} (Porting Kit's cached preset list, timestamp 1788971713 = 2026-09-09);
  memory notes project-sparking-zero-igruha-experience, project-nfs-lag-porting-kit.
  Web: NOT fetched. The sandbox has no network and running curl outside it was refused by the permission system on 2026-12-21.
  Every statement marked "doc/knowledge" below comes from my own prior knowledge of public sources (Valve Developer Community
  "Command line options" and "SteamCMD" pages, Steam support notice on Windows 7/8 end of support, WineHQ bugs 22053/44985/49839,
  CodeWeavers CrossOver notes, Whisky/Sikarugir/Gcenx repositories) and was not re-read today.
links: docs/04-wbs/backlog.md (BBTAG-PLAY-1, PFX-WINVER-1, PC-QUICKEXIT-1); docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md
---

# Spike BBTAG-PLAY-1, widened: how to play games that need Steam (read-only)

Stakeholder, 2026-12-21: "muốn chơi game steam thì làm sao, hãy tìm solution".

Nothing was launched in this spike (no Wine, no Steam, no installer). New evidence comes from reading binaries and configuration files already on this Mac. Web research could not be done: the network is blocked in my sandbox and the permission system refused a fetch outside it. Facts from public documentation are therefore from my knowledge, labelled "doc/knowledge (not re-read)". They should be re-checked before anything is built on them.

## 1. Summary

- **Steam games split into three cases, and each needs something different.**
  1. A game the user owns that has a macOS version: Steam for Mac plays it. No Wine is involved.
  2. A game (owned, or an OnlineFix release) whose program calls `SteamAPI_Init` and exits when it fails. It needs **Windows Steam running and logged in, in the same Wine prefix**. On this Mac that is blocked today: on Wine Staging 11.21 the login window is black (RULE-WINE-09).
  3. A release with a standalone Steam emulator: it works today (BBCF, 2 h played).
- **New finding (seen in the binary):** the Sikarugir 10.0 engine, which the app already fetched onto this Mac, has a CrossOver/Proton-style hack in `kernelbase.dll`. It adds ` --no-sandbox --in-process-gpu --disable-gpu` to every `steamwebhelper.exe` it starts, and has similar entries for Battle.net, EA app and GOG Galaxy. The app's Wine Staging 11.21 has no such hack. Steam was **never tried on Sikarugir**. The same three Chromium switches were already passed on Staging through Steam's `-cef-*` flags, and the window stayed black. If Sikarugir does better, the reason must be its other CrossOver-derived changes (window driver and composition), not these switches. That is a hypothesis, and one run would settle it.
- **New untried change (from the winetricks source the app already pins):** the winetricks `steam` verb disables `libglesv2` for `steamwebhelper.exe` (WineHQ bug 44985, "Store and Library function correctly") and disables `gameoverlayrenderer` (bug 22053). Neither was applied in the black-window runs.
- **Scope:** `docs/09-user-guide/PC-INSTALL.md` lists "Game stores and their clients (Steam, ...)" as a **not-goal**. Bringing Steam into vuretro in any form is a scope change for the stakeholder to decide.

## 2. Cases

### A. A Steam game the user owns (legitimate)

**A1. A native macOS version through Steam for Mac**
- What: Valve's own Mac client. Games marked with the Apple icon on the store run natively or through Rosetta. No Wine.
- Fit: fully legal, and nothing is shipped. vuretro could at most add a library shortcut that opens `steam://rungameid/<appid>`. That is store integration, so a scope change.
- BBTAG and BBCF: as far as I know (doc/knowledge, not re-read), both are **Windows-only** on Steam, so A1 does not help them. The store API check (`store.steampowered.com/api/appdetails?appids=702890`) was blocked by the network.
- Steam for Mac is not installed on this Mac (no `Steam.app` was found).
- Effort: none, used outside the app. A shortcut feature would be level 1 to 2 (spec and UI).
- Confidence: high for the titles that have a Mac build.

**A2. Windows Steam client in a Wine prefix**
- Seen on this Mac (previous report): it installs, updates (build 1797451042) and connects. The "Sign in to Steam" window is black on Staging 11.21 with every flag tried.
- Candidates:

| Candidate | What | Licence / rules | Effort in vuretro | Confidence that the Steam UI works | Basis |
|---|---|---|---|---|---|
| Sikarugir 10.0 (already fetched, LGPL, SHA-pinned in `engines.rs`) | Wine 10.0 built from CrossOver's sources; Porting Kit's engine | Fits (already an app engine, no new binary, no ADR for the engine) | Data/recipe level if it works, plus a "Steam prefix" design (see the prefix point below) | Medium-low, **untested** | Seen: kernelbase hack for `steamwebhelper.exe`. Porting Kit's current preset list allows Sikarugir/CrossOver engines on Apple chips |
| Sikarugir + DXMT engine copy (`<data>/native/engine-copies/dxmt-...`, exists) | d3d11/dxgi on Metal for CEF's GPU path | Fits (existing mechanism) | Same as above | Low, untested | Hypothesis: Steam's composer needs `CreateSwapChainForComposition`; whether DXMT v0.80 implements it is not known |
| Staging 11.21 + the winetricks overrides (`steamwebhelper.exe` -> `libglesv2` disabled, `gameoverlayrenderer` disabled) | The app's default engine, only overrides changed | Fits | Small | Low, untested | Read in the pinned winetricks `load_steam` (bug 44985). With libGLESv2 missing, Chromium may fall back to pure software output (hypothesis) |
| Newer Wine dev/staging (Gcenx builds) with DirectComposition work | Upstream progress on `dcomp` | Fits (LGPL, the same source as the current engine) | Engine bump: an ADR-level change of a default, with regression tests on the existing games | Unknown | Seen: Staging 11.21's `dcomp.dll` is 118 KB (more than Sikarugir's 53 KB), yet it still logged `fixme:dcomp:DCompositionCreateDevice3` 25 times. I do not know of a release that completes it (not re-read) |
| CrossOver (CodeWeavers) | The commercial reference; CodeWeavers treats Steam as a key app | **Cannot be shipped or fetched** (commercial). The user may use it alone, outside vuretro (14-day trial, then paid) | None in the app | Medium-high (doc/knowledge, not re-read; not on macOS 26 or this Mac) | |
| Whisky (GPTK-based) | Discontinued in 2025 (doc/knowledge); Wine 7.7 era | GPTK cannot be shipped; the project is dead | n/a | Low for the 2026 Steam client (Windows 10, Chrome 126, 64-bit only) | |
| An older pinned Steam client (`-overridepackageurl`, `-nobootstrapupdate`) | Avoid the new UI | Fits licence-wise, but fragile; Valve refuses old clients at login (doc/knowledge) | Small | Very low | |

- Flags (the 2024-2026 client), from the Valve Developer Community list as far as I know (not re-read):

| Flag | Status |
|---|---|
| `-cef-disable-gpu`, `-cef-disable-gpu-compositing`, `-cef-in-process-gpu`, `-no-cef-sandbox`/`-cef-disable-sandbox`, `-cef-single-process` | Exist (doc/knowledge). **Tried on this Mac: black** |
| `-noreactlogin` | Obsolete. **Tried: no effect.** It was the 2023 GPTK/Whisky workaround for the black React login (doc/knowledge) |
| `-cef-disable-d3d11` | Exists, I believe (doc/knowledge). **Not tried.** It forces ANGLE off D3D11 |
| `-allosarches` | Present in Porting Kit's dev preset and in winetricks' Darwin warning (**seen in local files**). It lets the client run on an OS it does not recognise. Not tried |
| `-cef-force-32bit` | In the same two local files (seen). Probably **obsolete**: the run on this Mac started only a 64-bit `steamwebhelper.exe` (seen), and Valve moved to a 64-bit-only client (doc/knowledge). Guess |
| `-cef-force-occlusion` | **Guess.** I cannot confirm that it exists |
| `-silent` | Starts in the tray with no window (doc/knowledge). Useful only **after** a login has been saved, so it does not get around the black login |
| `-gamepadui` / `-tenfoot` (Big Picture) | Exist (doc/knowledge). Big Picture is drawn by the same CEF/composer, so it is **likely just as black** (guess). Cheap to try in the same experiment |
| `-login <user> <pass>` | Exists in old documentation. It puts a password on a command line, and Steam Guard still needs the UI. **Not acceptable for the app** (never handle passwords) |

- **Prefix point (hypothesis; the string was seen, the mechanism is from knowledge):** `steam_api.dll` finds Steam through `HKCU\Software\Valve\Steam\ActiveProcess` and the client's shared memory and pipes. So a game must run **in the same prefix, under the same wineserver,** as a running Steam. The app's model is one prefix per game. Steam-dependent games would need one shared "Steam prefix" (Steam plus the games), or Steam installed in each game's prefix (about 1 GB each, and a login each). Either way this is an architecture decision (TA and ADR).
- PFX-WINVER-1 is a prerequisite: the Steam prefix must report Windows 10 (RULE-WINE-07).

**A3. SteamCMD (Valve's console tool, no CEF) plus running the game in a vuretro prefix**
- What (doc/knowledge, not re-read): Valve ships a macOS SteamCMD. `+@sSteamCmdForcePlatformType windows +force_install_dir <dir> +login <user> +app_update <appid> validate +quit` downloads the Windows depots of a game the account owns. It asks for the password and the Steam Guard code on its own console, then keeps a login token in its own folder.
- The game afterwards:
  - **DRM-free on Steam** (no SteamStub `.bind` section, and it does not exit when `SteamAPI_Init` fails): it runs in a vuretro prefix with no client. PCGamingWiki keeps a list of these.
  - **Games that need Steam** (SteamStub-wrapped, or that quit like BBTAG): they still need A2. Running them with an emulator instead would be circumventing DRM, which vuretro does not do (RULE-WINE-17).
- Fit: SteamCMD is Valve's proprietary tool. It would be fetched from Valve on the user's machine, like an engine; it is not shipped. A new fetched binary needs an ADR. The UI must pass the user's typed password and Guard code straight to SteamCMD's prompt and never store them. SteamCMD's own token file is Valve's storage, and the user must be told about it.
- Effort: level 2 (ADR, wizard source "From my Steam account", credential prompt UI, detection of `.bind`/`steam_api` to predict whether the client is needed). Confidence: high that downloading works (a common use); medium that a given game runs without the client (it has to be tried per game).

### B. A release that needs the Steam client (OnlineFix)

- It is the same requirement as A2: Windows Steam running and logged in, in the game's prefix (RULE-WINE-01, confirmed for BBTAG: `[S_API FAIL] SteamAPI_Init() failed`, then `c0000409`).
- **Fact only:** I know of no OnlineFix mode that works without the Steam client. Its design is to use the real client with app 480 (seen in BBTAG's `OnlineFix.ini`: `FakeAppId=480`). This was not researched further, and no sourcing advice is given. vuretro neither ships nor finds cracks.
- So B becomes playable exactly when A2 works on some engine. Nothing in the app is specific to it, apart from the PC-QUICKEXIT-1 message (already designed).

### C. Releases with a standalone Steam emulator

- Works today: BBCF (RUNE emulator) played 7312 s on this Mac, on Staging 11.21 with wined3d (RULE-WINE-02, confirmed).
- No change is needed in the app. Choosing such a release is the user's own action, outside vuretro's sourcing.
- Sparking ZERO (FLT emulator) crashed inside the emulator's `steamclient64.dll` (memory note; closed by the user). So "standalone emulator" is not a guarantee. It depends on the emulator.

## 3. Rules (proposed for docs/01-business-analysis/spec/domain-wine.md)

That file does not exist yet, and this spike was told not to edit other files. RULE-WINE-01 to 09 are in the BBTAG diagnosis report. These continue the numbering.

- **RULE-WINE-10**: The Sikarugir 10.0 engine (`wine sikarugir 10.0 (revision 3)`) rewrites the command line of `steamwebhelper.exe` in `kernelbase.dll`, adding ` --no-sandbox --in-process-gpu --disable-gpu`. It has similar entries for `Battle.net.exe` (` --in-process-gpu --use-gl=swiftshader`), `EADesktop.exe` and `GalaxyClient.exe`. Wine Staging 11.21 (the default) has no such entries. **Confirmed (strings read from both engines' `x86_64-windows/kernelbase.dll`, 2026-12-21). Effect on Steam's window: not run.**
- **RULE-WINE-11**: On Staging 11.21, Steam's `-cef-disable-gpu -cef-in-process-gpu -no-cef-sandbox` reach Chromium as the same switches as the Sikarugir hack, and the window stayed black. If Steam paints on Sikarugir, the cause is elsewhere in that engine (window driver, composition). **Hypothesis (inference from RULE-WINE-09 and 10).**
- **RULE-WINE-12**: The winetricks `steam` verb (the app's pinned 20240105) installs Steam, disables `gameoverlayrenderer` (bug 22053) and disables `libglesv2` for `steamwebhelper.exe` (bug 44985). On Darwin it warns "launch with `-allosarches -cef-force-32bit -cef-in-process-gpu -cef-disable-sandbox`" (bug 49839), and it installs `corefonts`. **Confirmed (read from the local script). Whether the `libglesv2` override fixes the black window: not run.**
- **RULE-WINE-13**: Porting Kit's preset list (dev variant, timestamp 2026-09-09) makes Steam a 32-bit Wine preset: `gameoverlayrenderer` disabled, winetricks `steam`, `renderer=gl`, `win10`, main program `%ProgramFiles%\Steam\steam.exe -allosarches -cef-force-32bit`, `requireLogin: true`. The release variant only runs winetricks `steam`. Its compatibility table allows Wine/Staging >= 11.0 and CrossOver-type engines on Apple chips. **Confirmed (read from `~/Library/Application Support/portingkit/config*.json`). Whether it works: not known. `-cef-force-32bit` is probably stale (guess).**
- **RULE-WINE-14**: A game that needs the Steam client must run in the same prefix, under the same wineserver, as a running, logged-in Steam. **Hypothesis** (the `Software\Valve\Steam\ActiveProcess` string was seen in BBTAG's `steam_api.dll`; the rest is doc/knowledge). This conflicts with one prefix per game and needs an architecture decision.
- **RULE-WINE-15**: The current Windows Steam client needs Windows 10 or later. With a Windows 7 prefix it falls back to `steam_client_legacy_win64` and crashes. **Confirmed on this Mac** (it is RULE-WINE-07 applied to Steam; Valve ended Windows 7/8 support on 2024-01-01, doc/knowledge).
- **RULE-WINE-16**: A Steam download made with SteamCMD runs without the client only if the game is DRM-free on Steam: no `.bind` (SteamStub) section, and it does not exit when `SteamAPI_Init` fails. BBTAG is not such a game: it exits (RULE-WINE-06). **Hypothesis (doc/knowledge); the BBTAG half is confirmed.**
- **RULE-WINE-17**: Running an owned Steam game without its client by putting in a Steam emulator is DRM circumvention. vuretro neither ships nor configures it; the user's own releases (case C) stay the user's action. **Confirmed (project rule: AGENT.md, PC-INSTALL.md line 252).**
- **RULE-WINE-18**: Store clients (Steam and others) are a not-goal of the PC installer (PC-INSTALL.md lines 62 and 132). Any Steam feature is a scope change for the stakeholder. **Confirmed (document).**
- **RULE-WINE-19**: The Steam client's "Sign in" window cannot be bypassed with flags: `-silent` only helps after a saved login, and `-login` would need a password on a command line. The first login needs a window that paints, on Windows Steam itself. **Hypothesis (doc/knowledge).**

## 4. Data files (proposals with evidence)

- `pc_games.json` / `game_fixes.json`: **nothing proposed.** No fix was run that makes Steam or BBTAG usable, so any entry would claim something unverified.
- Sketch for later, **only if experiment E1 passes** (not for adding now). This is a Steam-client recipe, which is a new kind of entry, not a game:
  - engine `sikarugir-10.0` (or whichever engine passes), Windows version `win10`;
  - DLL overrides `gameoverlayrenderer=` (disabled), and the app override `steamwebhelper.exe: libglesv2=` (disabled);
  - program `C:\Program Files (x86)\Steam\steam.exe`, with flags taken from what E1 shows works;
  - evidence required: a window capture showing the login form, and one Steam-dependent game starting.

## 5. Next experiments (each needs the stakeholder's approval, because each runs Wine and Steam)

- **E1 (primary). Steam on Sikarugir, in a new scratch prefix** (not a game's prefix, outside the app's data folder). Runs one at a time, about 30 s each, capturing only Steam's window (`screencapture -l`, as before), with no clicks and no typing:
  1. Sikarugir 10.0 (already on this Mac), `win10`, the official installer (SHA-256 already checked: `7d3654...bcb`), `steam.exe` with no flags (the engine's own hack applies);
  2. the same plus `gameoverlayrenderer` and `steamwebhelper.exe:libglesv2` disabled;
  3. the same plus `-cef-disable-d3d11`, then `-gamepadui`;
  4. the Sikarugir + DXMT engine copy.

  Also (cheap): Staging 11.21 with only the `libglesv2` override.

  Success means the login form is visible. Then, and only if the stakeholder wants, the stakeholder logs in themselves (I never type credentials).

  Needs approval for: running Wine and Steam, about 1-2 GB on disk, Steam windows on the screen while the Mac is in use.
- **E2 (only if E1 passes and the stakeholder logged in).** Import BBTAG from the user's own archive (`~/Downloads/BlazBlue-Cross-Tag-Battle-AnkerGames.zip`) into that same prefix and start it with Steam running. Expected: no `[S_API FAIL]`, and a D3D9 window on wined3d. Needs approval for: the import (about 25 GB) and running the game.
- **E3 (owned games, independent of E1).** SteamCMD for macOS, with one DRM-free game the user owns. Needs approval for: downloading and running a new Valve binary, and the user typing their own password and Steam Guard code into SteamCMD's prompt.
- **E4 (reference, outside vuretro, the user's own choice).** A CrossOver trial on this Mac, Steam only, to learn whether Steam's UI can work on macOS 26 and this M5 Pro at all. If CrossOver paints and Sikarugir does not, the gap is in CrossOver's newer, unpublished-in-Sikarugir changes. The user installs it; I do not.

## 6. Decision request (for the stakeholder; not decided here)

| Option | What it gives | Cost / risk | Fits rules |
|---|---|---|---|
| **A. Run experiment E1 (Steam on Sikarugir, scratch prefix)** | Learns whether any engine the app already has can show Steam's login. That is the only path that unlocks owned Windows-only Steam games **and** OnlineFix releases | About 1 h. Steam windows on screen. If it passes, a level-2 item follows (scope change, shared "Steam prefix" ADR, PFX-WINVER-1 first) | Yes (LGPL engine already fetched, Valve's signed installer, no cracks) |
| B. Steam for Mac for owned games with a Mac version; standalone-emulator releases for the rest (status quo) | Works today, with no app change | Does not cover Windows-only owned games (BBTAG) or OnlineFix | Yes |
| C. SteamCMD route (E3, then a feature) | Owned DRM-free Steam games, without the Steam UI | New fetched binary (ADR), credential prompt UI, works only for DRM-free games | Yes, with care (never store passwords) |
| D. CrossOver, used by the user outside vuretro (E4) | The most likely to work today (doc/knowledge) | Paid licence after the trial; outside the app | Yes for the user. vuretro cannot ship it |
| E. Park BBTAG-PLAY-1 | No cost | Steam-dependent games stay unplayable | Yes |

**Recommendation: A (E1) as primary, B as fallback.**
- E1 is cheap, uses only what is already on this Mac (no new download), and gives the one yes/no that decides whether Steam inside vuretro is feasible at all.
- If E1 fails, B is the honest answer for now, and D is a personal option for the user.

## 7. Not verified

- No web source was read today (no network). Every "doc/knowledge" item, including the Steam flag list, SteamCMD syntax, the Windows 7 end date, Whisky's status, CrossOver's Steam support and BBTAG/BBCF being Windows-only, needs a re-check.
- Steam was not run on Sikarugir, DXMT or any engine other than Staging 11.21. The `libglesv2` override, `-cef-disable-d3d11`, `-allosarches` and `-gamepadui` were not tried.
- Whether the black window would paint after a click or resize (no interaction so far).
- Whether BBTAG + OnlineFix starts with Steam running (Steam was never logged in).
- That a Steam-dependent game must share Steam's prefix (RULE-WINE-14) comes from knowledge, not a run.
- Whether SteamCMD for macOS runs on macOS 26 / M5 Pro.
- Porting Kit's Steam preset: read from its cached config only. Porting Kit is no longer installed here, and the preset was never run.
- All observations come from one Mac (M5 Pro, macOS 26).

## E1 results (2026-12-21)

Authorised by the stakeholder on 2026-12-21: "theo khuyến nghị, chạy E1 thử Steam trên Sikarugir". Run from 21:16 to 21:24 +07. Nothing was clicked or typed, and no credentials were used. No osascript was used.

### Set-up

- Before each launch, the open window titles were checked for call or screen-sharing apps (Zoom, Teams, Meet, FaceTime, Webex). None were found. Only the result was recorded, not the titles.
- Installer: downloaded again from `https://cdn.cloudflare.steamstatic.com/client/installer/SteamSetup.exe` into a new, empty scratch folder. It is 2,380,800 bytes, and its SHA-256 is `7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb`. That is the same file whose Valve Corp. signature was checked earlier, so it was not checked again.
- Test prefix: `~/Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir/`. It is new and lies outside the app's data folder. It was made with `wineboot -i`, then `winecfg /v win10` (`system.reg`: `ProductName "Microsoft Windows 10"`, `CurrentBuild 19043`). Its `z:` link was removed, to match the app's prefixes. The installer was copied into `C:\steamsetup\` and run with `/S`, which returned exit 0 at once.
- Engine: `<data>/native/engines/sikarugir-10.0/wswine.bundle` (`wine sikarugir 10.0 (revision 3)`). It was run where it is and not modified. The environment was the one the app gives this engine (`engines::env_for`, `machine_env`): `DYLD_FALLBACK_LIBRARY_PATH=<bundle>/lib:<bundle>/lib/external:/usr/lib`, `WINEMSYNC=1`, `ROSETTA_ADVERTISE_AVX=1`, `WINEDEBUG=-all`, `WINEDLLOVERRIDES=mscoree,mshtml=`.
- Two start-up failures, recorded because they matter for any instructions:
  - Without `DYLD_FALLBACK_LIBRARY_PATH`, `wineserver` fails: `dyld: Library not loaded: @rpath/libinotify.0.dylib`.
  - Started through `/usr/bin/nohup`, it fails the same way even with the variable set. macOS (SIP) removes `DYLD_*` variables when it runs a protected system binary. Started directly in the background, it works.

### Runs

| Run | Configuration | Result |
|---|---|---|
| 1 | Sikarugir 10.0, Windows 10, `steam.exe` with no flags, no extra overrides (first start, so the bootstrapper updated the client) | **The login form showed.** The bootstrapper first fetched `steam_client_win32` 1769731672, then (`Windows 10.0.19043.0`) `steam_client_win64` **1797451042**, the same build that was black on Staging. "Update complete" took about 70 s from launch. A "Sign in to Steam" window (700x440 points) appeared at about 21:21:00 with the full form: account name and password fields, "Remember me", a "Sign in" button, a live QR code and the "Help" and "Create account" links. A second capture, taken about 1 min later, showed a different QR code and a blinking text cursor in the account-name field. So the window keeps redrawing. |
| 1b (confirmation) | The same, after `wineserver -k`, started again | **The same form**, visible within 10 s and kept for 40 s (capture `run1b-a.png`). `console_log.txt`: `login window painted at +6357ms` |
| 2-5 | libglesv2/gameoverlayrenderer overrides, `-cef-disable-d3d11`/`-gamepadui`, DXMT copy, Staging + libglesv2 | **Not run.** Run 1 already showed a usable form, and the authorisation said to stop at the first success plus one confirmation run. No DXMT engine copy was made. |

Key log lines (prefix `C:\Program Files (x86)\Steam\logs\`):
- `webhelper.txt`: `Disabling GPU acceleration: Disabled/CommandLine`. On Staging it was `Disabled/RuntimeDetect`, after a GPU-process crash. This matches the engine's `kernelbase.dll` hack, which adds `--disable-gpu --in-process-gpu --no-sandbox` (RULE-WINE-10). No separate `--type=gpu-process` helper ran: the process list showed only the browser, network, storage and renderer helpers.
- `webhelper.txt`: `Browser requested transparent background, but it is not supported`. This line is the same as on Staging, so it is **not** what made Staging black.
- `cef_log.txt`: no GPU, EGL or ANGLE errors. There were only network noise lines (`WSALookupServiceBegin failed with: 8`), plus `Login: Failed to poll auth session. Result 2. Transport Error: 2` at 21:22:04.
- `steamui_login.txt`: `WaitingForCredentials`, then `Received logon failure response` at 21:22:03 with no input. Together with the cef line above, it looks like the QR code's auth-session poll timing out and refreshing. This is an inference, not checked.
- `steamsysinfo.txt`: `driver_id: k_EGpuDriverId_MoltenVK`.
- Wine output: none of interest. Logging was `WINEDEBUG=-all`, so DirectComposition fixmes were not logged and their presence was not checked.

Captures (window only, `screencapture -l`, no other content), in the session scratchpad: `/private/tmp/claude-501/s/037950122213/scratchpad/e1shots/run1-a.png`, `run1-b.png`, `run1b-a.png`. They show a live sign-in QR code. It expires within minutes and needs approval in the Steam mobile app. Do not copy these captures into the repository.

### Conclusion

- **On this Mac (M5 Pro, macOS 26), the Windows Steam client build 1797451042 shows a usable, redrawing "Sign in to Steam" form on the Sikarugir 10.0 engine, in a Windows 10 prefix, with no flags and no DLL overrides.** It worked twice out of two runs.
- On Wine Staging 11.21 the same build stayed black with the same Chromium switches given by hand (RULE-WINE-09 and 11). So the difference comes from the engine itself, not the switches. Which part of the engine (the window driver, layered windows, or where the GPU process runs) is still a **hypothesis**. Finding out would need Staging runs with debug channels, which were not done.
- Not shown: that a login succeeds, that the library or store pages draw after login, and that a game started next to Steam in this prefix finds it (E2, which needs its own approval).

### Rules (updates for `spec/domain-wine.md`)

- **RULE-WINE-20 (new): confirmed on this Mac, 2 runs, 2026-12-21.** The Windows Steam client (build 1797451042) shows its login form on Sikarugir 10.0 (revision 3) in a Windows 10 prefix, started as `steam.exe` with no flags. The engine's environment is `DYLD_FALLBACK_LIBRARY_PATH=<bundle>/lib:<bundle>/lib/external:/usr/lib`, `WINEMSYNC=1`. The web helper reports `Disabling GPU acceleration: Disabled/CommandLine`.
- **RULE-WINE-11 (revised):** On Staging 11.21 the same switches given by hand still leave the window black. So what makes Sikarugir work is in the engine, not in the Chromium switches. **Confirmed** that the two engines give different results on the same build. The mechanism is a **hypothesis**.
- **RULE-WINE-21 (new): confirmed on this Mac.** Started outside the app, the Sikarugir engine needs `DYLD_FALLBACK_LIBRARY_PATH` to point at its `lib` and `lib/external` folders, or `wineserver` fails on `libinotify.0.dylib`. Any launcher in `/usr/bin` (for example `nohup`) removes `DYLD_*` (SIP), with the same failure.
- **RULE-WINE-09 still holds for Staging 11.21.** The black window is specific to that engine, not to Wine on macOS in general.

### Data files (proposal; still not to be added)

- A Steam-client recipe is now backed by evidence that the login form appears: engine `sikarugir-10.0`, `win10`, program `C:\Program Files (x86)\Steam\steam.exe`, no flags, no overrides beyond the app's default `mscoree,mshtml=`.
- It still must not be added to `pc_games.json` or `game_fixes.json`. Store clients are a not-goal (RULE-WINE-18), and a Steam-client entry is a scope change for the stakeholder. Also, "plays a game" has not been shown: there has been no login and no E2.

### Cleanup

- Every run was stopped by the PID of `steam.exe` (47892, then 90905), then `wineserver -k` for the test prefix only, with Sikarugir's own `wineserver`. Nothing Wine- or Steam-related is still running. No `pkill` or `killall` was used.
- The test prefix is **kept** (2.2 GB) so the stakeholder can log in, if they choose to. The app's data folder was not modified.

### Not verified

- Logging in (by the stakeholder), Steam Guard, the library and store pages, downloads, and the overlay.
- Whether BBTAG with OnlineFix starts next to Steam in this prefix (E2, which needs its own approval).
- Whether the result holds for other Steam builds, after the next client update, or on another Mac.
- What in Sikarugir makes the difference (no Staging comparison with debug logging).
- Runs 2 to 5 of the plan (not needed after run 1 succeeded).

## E2 preparation (2026-12-21, nothing run)

Asked by the stakeholder on 2026-12-21: "theo khuyến nghị, tôi đăng nhập Steam rồi chạy E2". This step only prepares E2. No Wine, Steam or game was started.

- **Blocked: the game's archive is gone.** `~/Downloads/BlazBlue-Cross-Tag-Battle-AnkerGames.zip` does not exist any more. A search of `~/Downloads`, `~/Desktop`, `~/Documents`, `/Volumes` and Spotlight (`AnkerGames`, `BBTAG`, `*cross*tag*`) found no other copy of the archive or of the game folder. Only `~/Downloads/BlazBlue-Cross-Tag-Battle.torrent` (26 KB, a torrent file, not the game) is left. The app's import staging folder (`native/pc/.arc-*`) is gone too, and the app's BBTAG folder was removed earlier. Nothing was extracted.
- Tools checked, in case the archive comes back: `bsdtar` 3.5.3 (libarchive 3.7.4) lists zlib, liblzma and bz2lib but **not zstd**, so it probably cannot read the zstd entries (not tried, since the file is missing). `7zz` and `7z` are not installed. Nothing was installed.
- Free space: 451 GiB, enough for the about 25 GB game.
- Test prefix state: Steam is installed. `Steam/config` holds only `config.vdf`, so there is still no `loginusers.vdf`, meaning no login yet. Steam is not running.
- The E2 launch is prepared as a script that has **not been run**: `/private/tmp/claude-501/s/037950122213/scratchpad/e2/e2-launch.sh` (scratchpad, outside the repository). It uses the Sikarugir environment from E1 (RULE-WINE-21), `WINEPREFIX` = the test prefix, the game folder as the working folder, and `WINEDEBUG=err+all,+seh,+loaddll`, and it writes a scratch log. Before it launches, it stops if `BBTAG.exe` is missing, if `loginusers.vdf` has no `"MostRecent" "1"`, or if `steam.exe` is not running.
- Ways to get the game back (the stakeholder chooses; nothing is decided here): (a) re-import it through the app's wizard from a new copy of the archive, then make an APFS clone (`cp -c`) of the game folder into the test prefix; (b) put the archive back in `~/Downloads`, then extract it with a tool that reads zstd zip entries (none on this Mac now; adding one is the PM's call, PRO-22).
- Not verified: whether the d3d9 that Sikarugir uses in this prefix is wined3d or one the bundle supplies (the `loaddll` lines in E2 will show it).
