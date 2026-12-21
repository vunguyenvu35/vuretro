Role: domain-expert

---
id: DE-STEAM-ANSWERS-G1-2026-12-21
status: draft
date: 2026-12-21
author-role: domain-expert
sources: >
  docs/01-business-analysis/spec/steam.md (Q-19..Q-27, section 8 G-1, approved by the stakeholder with all recommendations, Q-08 = A);
  docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md (E1 results, E1 commands, E2 preparation);
  docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md (RULE-WINE-01..09, Staging black-window runs);
  docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md (RULE-WINE-07..11);
  docs/01-business-analysis/spec/pc-quickexit.md, docs/03-design/PC-QUICKEXIT-1/tech-design.md, docs/04-wbs/backlog.md (PFX-WINVER-1, STEAM-1), docs/06-governance/decisions/CD-027.md (who cites which RULE-WINE ID);
  read-only on this Mac, 2026-12-21: the E1 test prefix ~/Library/Application Support/dev.vuvn.vuretro-steamtest/e1-sikarugir
  (user.reg and system.reg Valve and steam:// keys; Steam/logs/{console_log,steamui_login,appinfo_log}.txt; du of the prefix, Steam, package, bin, windows; directory listings);
  the Sikarugir 10.0 (revision 3) engine bundle and the Wine Staging 11.21 engine in the app's data folder (file sizes; ASCII and UTF-16 strings of kernelbase.dll, advapi32.dll, ntdll.dll, ntdll.so, dcomp.dll, winemac.so, win32u.so, user32.dll; list of x86_64-windows modules).
  Not read: config/config.vdf, loginusers.vdf, local.vdf (credential and token files). No web source (no network in my sandbox).
  Items marked "documentation" are from my own knowledge of Valve Developer Community pages, Steamworks documentation, Wine source and community notes, not re-read today.
links: STEAM-1 (docs/04-wbs/backlog.md); SPEC-STEAM; CD-027; PC-HANDOFF-1; PFX-WINVER-1; DE-SPIKE-STEAM-2026-12-21; DE-DIAG-BBTAG-2026-12-21; DE-QEXIT-ANSWERS-2026-12-21
---

# STEAM-1: answers to Q-19..Q-27 and the plan for gate G-1

Nothing was launched for this report: no Wine, no Steam, no game. I only read files. The G-1 scripts are written in the scratchpad and have **not been run**.

Labels: **confirmed (read)** = seen in a file on this Mac today; **confirmed (E1)** = seen in the E1 runs; **documentation** = my knowledge of public sources, not re-read; **hypothesis** = not shown, with the run that would settle it.

State of the test prefix today (confirmed (read)): Steam is installed and **not logged in**. `config/` holds only `config.vdf`, there is no `steamapps/` folder, `ActiveProcess\ActiveUser` is `0`, and the newest log lines are from the E1 runs (21:22). The stakeholder has not yet logged in there.

## 1. Answers

### Q-19. Why does Sikarugir draw Steam when Staging does not? Can the app detect a black window?

**What differs between the two engines (confirmed (read)):**
- **DirectComposition.** Staging 11.21's `dcomp.dll` (118 KB) is a working compositor. Its strings include `Created a IDCompositionTarget %p from a shared visual handle`, `D2D1CreateDevice`, `D3DCompile` and `Failed to create a ID3D11Texture2D`. Sikarugir's `dcomp.dll` (53 KB) has only the exported names (`DCompositionCreateDevice`, `...2`, `...3`, `DCompositionCreateSurfaceHandle`) and no D3D or D2D code, so it is the old stub.
- **Command-line hack.** Sikarugir's `kernelbase.dll` appends ` --no-sandbox --in-process-gpu --disable-gpu` to `steamwebhelper.exe` (RULE-WINE-10 of the spike). Staging has no such table. On Staging the same switches given by hand left the window black, so the switches alone are not the cause (RULE-WINE-09 of the diagnosis).
- **Other CrossOver-type hacks in Sikarugir:**
  - `ntdll.dll` has CEF entries for old CEF versions (72, 85, 90). They do not cover Steam's current CEF (Chrome 126).
  - `advapi32.dll` has a Battle.net folder ACL hack.
  - `ntdll.so` has `CX_APPLEGPTK_LIBD3DSHARED_PATH`.
  - None of these names Steam, apart from the `kernelbase` table.

**Why Sikarugir draws (hypothesis, strong):** Steam's window composer uses DirectComposition when `DCompositionCreateDevice*` succeeds.
- On Staging 11.21 it succeeds. Steam then hands its frames to Wine's new compositor, whose output does not reach the macOS window, so the window is black. This fits the 25 `fixme:dcomp` lines and the "transparent background" line of the diagnosis.
- On Sikarugir the stub fails. Steam falls back to plain window drawing, which the macOS driver shows (the Staging splash, a plain window, also painted).
- How to settle it (one run, not part of G-1, only if the stakeholder wants Staging back for Steam): Staging 11.21 with `WINEDLLOVERRIDES="dcomp=d"` (dcomp disabled). If the form then draws, the cause is confirmed.

**Detecting a black window (confirmed (read)):** the app cannot tell from Steam's logs.
- `console_log.txt` says `STARTUP login window painted at +N ms` both on Sikarugir (+6357 and +7075 ms) and on Staging, where the window was black (+7.8 to 19.5 s, diagnosis).
- Telling black from drawn would need a capture of another program's window. That needs the Screen Recording permission and image analysis, which I do not recommend.

What the app can do:
1. **Prevent it.** Always run Steam on the pinned Sikarugir engine (REQ-STEAM-04). This is the real protection.
2. **Detect "no window / no progress"**:
   - `steam.exe` is not running after N s;
   - or `console_log.txt` has no `login window painted` line after a time limit (proposal: 120 s on the first start, which includes the about 70 s update seen in E1, and 45 s otherwise);
   - or Ready is not reached within the REQ-STEAM-15 time limit.
3. **Engine check (hypothesis, cheap):** before running Steam on an engine, check whether its `dcomp.dll` holds the compositor (the `IDCompositionTarget` string). If it does, treat Steam as "will draw black" unless `dcomp=d` was shown to work.

A truly black window can only be reported to the app by the person (Designer: a "Steam's window is empty" help line). The app cannot detect it.

### Q-20. Same prefix and wineserver (RULE-WINE-14) with a real game; E2

- Still a **hypothesis**. Supporting evidence (confirmed (read)): Steam writes its live state into the prefix's own registry, `HKCU\Software\Valve\Steam\ActiveProcess` (`pid`, `ActiveUser`, `SteamClientDll`, `SteamClientDll64`). A game's `steam_api` reads that key (the string is in BBTAG's `steam_api.dll`, diagnosis), and another prefix has another registry.
- G-1 settles it for a game installed by Steam (section 2, B2): the game starts, does not exit with `[S_API FAIL]`, and Steam's logs track it.
- E2 (imported copies, S3) is still **blocked**: the stakeholder deleted the archive. It is not part of G-1.

### Q-21. What is not a game, and which manifests mark a full install?

No `steamapps/` folder exists yet in the test prefix (confirmed (read)), so everything below is **documentation** until G-1 creates real manifests.

- Files:
  - `<library>/steamapps/appmanifest_<appid>.acf` (text VDF) holds `appid`, `name`, `installdir`, `StateFlags`, `SizeOnDisk`, `BytesToDownload` and `BytesDownloaded`.
  - The library list is `steamapps/libraryfolders.vdf` (newer clients also write `config/libraryfolders.vdf`). It has a `path` per library and an `apps` map of app ID to size.
- `StateFlags` bits:

  | Bit | Meaning |
  |---|---|
  | 1 | uninstalled |
  | 2 | update required |
  | 4 | **fully installed** |
  | 64 | app running |
  | 256 | update running |
  | 512 | update paused |
  | 1024 | update started |
  | 1048576 | downloading |
  | 2097152 | staging |
  | 4194304 | committing |

- Proposed rule:
  - **listed and playable** when `StateFlags & 4` and none of `2|256|512|1024|1048576|2097152|4194304` is set;
  - **listed, not playable yet** ("updating"), or hidden as the Designer chooses, when bit 4 and an update bit are set;
  - **not listed** without bit 4.
  - In practice a finished install is `StateFlags 4`, and `BytesDownloaded == BytesToDownload`.
- Not games, to hide (documentation):
  - **228980 Steamworks Common Redistributables**: installed with the first game on Windows, and it does get a manifest.
  - **250820 SteamVR**, and Steam's own **tool**-type apps (SDKs, dedicated servers, benchmark tools).
  - Proton, the Steam Linux Runtime and Steam Play tools (e.g. 1493710, 1070560, 1391110, 1628350) are Linux-only. A Windows client does not install them, but the denylist can include them at no cost.
- The reliable mark is the app **type** in Steam's `appcache/appinfo.vdf` (binary VDF): `game`, `demo`, `mod` = list; `tool`, `config`, `dlc`, `music`, `video` = hide; `application` (software) = Designer or stakeholder choice.
- Recommendation for the TA:
  - S1: the manifest rule above plus a small denylist (228980, 250820, and names matching `Redistributable`, `Dedicated Server`, `SDK`).
  - Later: the type from `appinfo.vdf`, if parsing the binary format is acceptable.
- G-1 will record the real manifests of the game and of 228980, if it appears (B0).

### Q-22. Overlay; controllers without Steam Input

- The overlay files are installed. `GameOverlayRenderer.dll` **and** `GameOverlayRenderer64.dll` are both present (confirmed (read)). The winetricks override disables only `gameoverlayrenderer` (the 32-bit name). For a 64-bit game it would also need `gameoverlayrenderer64` (confirmed (read) for the file names; effect not run).
- Recommendation (hypothesis): **do not disable it by default before G-1 shows a need.**
  - On Wine the overlay hooks D3D and Vulkan. It is known to cause crashes or black frames with some translation layers (documentation), but it is also what Steam uses for invites and Shift+Tab.
  - G-1 runs the game with Steam's defaults first. Only on a crash or black frame does a second run follow, with `WINEDLLOVERRIDES` adding `gameoverlayrenderer,gameoverlayrenderer64=d` on Steam's start. That run needs a new go-ahead.
  - The override goes on Steam's own environment, because games inherit it (hypothesis, checked in B3).
- Controllers (hypothesis): Wine's macOS bus (`winebus` over IOHID/SDL) gives games XInput and DirectInput devices without Steam. Steam Input may also see the same device through Wine's HID layer and remap it, which can give double input.
  - G-1 tries this only if the stakeholder has a controller connected, and says what was seen.
  - vuretro must not edit Steam's config to turn Steam Input off (it is Steam's setting; the person can change it in Steam).

### Q-23. `-silent` after a saved login; when can a game be started?

- `-silent` starts Steam to the tray with no main window (documentation). With "Remember me" ticked, the login is restored with no window. Without a saved login, the login window still appears.
- On Sikarugir: **not run**. G-1 B3 runs it.
- Times seen (confirmed (E1)):
  - the login window drew at +6.4 s and +7.1 s on a warm start;
  - the first start, with the client update, took about 70 s to the form.
- Ready after a saved login is not measured. G-1 B3 measures it from the launch until `ActiveUser` becomes non-zero.
- Proposed time limits until measured:
  - Ready: 90 s on a warm start;
  - plus 120 s when Steam updates itself (`bootstrap_log.txt` grows, or the window says "Updating").
- A game started before Ready: `-applaunch` given to a starting Steam is queued by Steam (documentation). G-1 B4 tests the one-press cold path (`-silent -applaunch`).

### Q-24. Space needed; threshold for REQ-STEAM-05

Measured on the test prefix (confirmed (read), `du`, before any login):

| Part | Size |
|---|---|
| Whole prefix | 2.2 GB |
| Steam folder | 1.8 GB |
| of which `bin` (CEF and the helpers) | 1.0 GB |
| of which `package` (the update archives Steam keeps) | 259 MB |
| of which `steamui` | 199 MB |
| `windows` folder | 317 MB |
| Installer | 2.3 MB |
| Sikarugir 10.0 engine (if it has to be fetched) | 957 MB |

- After login, `appcache`, `htmlcache` and the shader caches grow, by a few hundred MB as far as I know (documentation; G-1 measures it in B0 and at the end).
- Proposed threshold: **4 GB free** for the setup, **plus 1 GB** when the engine is not on the Mac yet (so 5 GB). That is about 1.8 times the measured footprint, which leaves room for the next client update, where the new package and the old files exist side by side.
- Games are not part of this figure: Steam checks space itself before each download.

### Q-25. Recognising kernel anti-cheat; telling the person

Markers in the game's folder, read without running anything (documentation):

| Anti-cheat | Files |
|---|---|
| EasyAntiCheat | `EasyAntiCheat/` folder, `EasyAntiCheat_EOS_Setup.exe` or `EasyAntiCheat_Setup.exe`, `start_protected_game.exe` |
| BattlEye | `BattlEye/` folder, `BEService*.exe`, `BEClient*.dll` |
| EA Javelin | `EAAntiCheat.GameServiceLauncher.exe` |
| nProtect | `GameGuard/` |
| Xigncode | `xigncode` |
| any kernel driver | a `*.sys` file in the game folder |

The `30-inspect-game.sh` script of G-1 already looks for these.

- None of these is expected to work under Wine on macOS: their Linux/Proton support is a Linux-native runtime that macOS lacks (documentation).
- **New finding (confirmed (read), effect not run):** Sikarugir's `kernelbase.dll` rewrites some launchers:
  - `\ELDEN RING\Game\start_protected_game.exe` -> `eldenring.exe`, and the same for ARMORED CORE VI;
  - it also rewrites the Baldur's Gate 3 launcher and The Witcher 3 paths.
  - So on this engine those two FromSoftware games start **without** EasyAntiCheat, in what the games treat as offline mode. This is the engine's own behaviour (CrossOver's), not something vuretro does.
  - It must not be described to the person as "anti-cheat works". The stakeholder may want to know it exists before such a game is ever tried.
- Telling the person: the decision is the stakeholder's (and the Designer's).
  - My recommendation: a one-line note on the game's page or before Play, such as "This game uses anti-cheat that may not run on a Mac", shown when a marker is found.
  - Do not block Play, because some games (such as the two above) run offline.

### Q-26. RULE-WINE numbering clash, and a clean numbering for `spec/domain-wine.md`

Who cites what today (confirmed (read)):
- Quick-exit 07..11 are cited by the approved and merged `spec/pc-quickexit.md` (about 15 places) and by `03-design/PC-QUICKEXIT-1/tech-design.md`.
- Diagnosis 07 and 08 are cited in `backlog.md` (PFX-WINVER-1). Diagnosis 07 and 09 and spike 11 are cited in the draft `spec/steam.md`.
- Spike 18 is cited in CD-027 and `backlog.md`.

Proposal: keep the quick-exit meaning of 07..11, because it is the most cited and sits in merged documents, and move the five clashing ones to new numbers.

| Final ID | Old ID (source) | Rule (short) | Status |
|---|---|---|---|
| RULE-WINE-01..06 | unchanged (diagnosis) | OnlineFix needs Steam; emulator releases; `winmm` proxy; ASW D3D9; `-all` log; `[S_API FAIL]` marker | as in the diagnosis and pc-quickexit |
| RULE-WINE-07..11 | unchanged (quick-exit answers) | exit status; explorer status; the launcher hand-off kills the game; `[S_API FAIL]` needs `seh`; OnlineFix names | as in pc-quickexit |
| RULE-WINE-12..21 | unchanged except 18 (spike) | winetricks steam verb; Porting Kit preset; same prefix; Windows 10; SteamCMD; no emulator; (18 below); sign-in not bypassable; Steam draws on Sikarugir; DYLD and SIP | as in the spike |
| **RULE-WINE-18 (revised)** | spike 18 | Steam, the Windows client under Wine, is supported (CD-027). Other store clients stay not-goals. Login happens only in Steam's window, and vuretro never handles credentials (D-LOGIN) | confirmed (decision) |
| **RULE-WINE-22** | diagnosis 07 | `vcrun2015` leaves the prefix on Windows 7 | confirmed (machine) |
| **RULE-WINE-23** | diagnosis 08 | app prefixes have no `Z:` | confirmed |
| **RULE-WINE-24** | diagnosis 09 | Steam's window is black on Staging 11.21 | confirmed (machine) |
| **RULE-WINE-25** | spike 10 | Sikarugir's `kernelbase` adds switches for `steamwebhelper` and other launchers | confirmed (read) |
| **RULE-WINE-26** | spike 11 (revised) | same switches on Staging, still black: the cause is in the engine | confirmed (difference); mechanism: RULE-WINE-27 |
| RULE-WINE-27..36 | new (this report) | section 3 | as marked |

The prefixed series RULE-WINE-T01..T11 (torrent) and RULE-WINE-AR-01..06 (archive) do not clash and stay as they are.

Edits this implies, for the owners (not done here):
- `spec/steam.md`: 07 (diag) -> 22, 09 (diag) -> 24, 11 (spike) -> 26.
- `backlog.md` PFX-WINVER-1: 07 -> 22, 08 -> 23.
- The Domain expert creates `spec/domain-wine.md` with this table.

### Q-27. SteamStub-wrapped owned games under a logged-in Steam

- **Hypothesis (documentation):** yes, in most cases.
  - SteamStub (a `.bind` section in the exe) checks ownership through the running client's `steamclient` in the same prefix. That is the same need as RULE-WINE-14, so started through `-applaunch` with Steam Ready there is no extra step.
  - Proton runs many such games, but Proton is not macOS.
  - Some SteamStub variants have anti-debug checks that have tripped on Wine in the past (documentation).
- G-1 B1 reads the game's exe sections (`pe_info.py`, read-only), so we learn whether the G-1 game is SteamStub-wrapped.
- A positive result covers SteamStub only if the game has `.bind`. If the stakeholder owns a second small SteamStub game, one extra launch settles it. That is optional and their choice.

## 2. Gate G-1: plan

### Phase A, the stakeholder (about 30-45 min, mostly download time)

The stakeholder does these steps themselves. Nobody else types, clicks or reads credentials.

1. Say "go" to the coordinator. I first run `00-precheck.sh` (no other Wine program running, no call or screen share, free space), then start Steam in the test prefix exactly as in E1 (`10-start-steam.sh A`, no flags). Alternative if the stakeholder prefers to start it: in Terminal, `zsh /private/tmp/claude-501/s/037950122213/scratchpad/g1/10-start-steam.sh A`. The scratchpad is cleared by a reboot, so this works only until then.
2. In the "Sign in to Steam" window, sign in with the **QR code** in the Steam mobile app (recommended: no password typed on the Mac), or with name, password and Steam Guard. Leave **"Remember me" ticked**: B3 and B4 need it.
3. Wait until Steam shows the Library or the Store. If the window is empty or black, say so and stop; do not type anything into it.
4. In Steam, install **one small game you own**:
   - Windows version; under about 3 GB;
   - no anti-cheat; no extra launcher or account (no EA, Ubisoft or Rockstar launcher);
   - ideally an older DirectX 9 or 11 game;
   - a free game counts if it has no anti-cheat.

   Keep Steam's default install folder. **Do not press Play in Steam.** The first start must be the measured one.
5. Leave Steam open and tell the coordinator "done", with the game's name. Mention whether a controller is connected (optional, Q-22).
6. In phase B, play the game for **3-5 minutes** when told. Then just leave it; I close it.

The stakeholder decides which game, whether to use QR or password, and whether to continue after any step. I recommend; I do not choose.

### Phase B, what I run after "done" (each step stops on an unexpected result and reports)

| Step | What | What is observed |
|---|---|---|
| B0 | `20-status.sh` | Ready signals: `steam.exe` present; `ActiveUser` non-zero, both through `wine reg query` and from `user.reg`, to see the disk flush lag (printed only as zero or non-zero, never the value); login state words in `steamui_login.txt`; count of `Logged On` lines in `connection_log.txt`. The game's and any tool's manifests (`StateFlags`, sizes) for Q-21. `du` of the prefix for Q-24. `50-capture.sh library steam`: one window-only capture of the library (**G-1 item 2**), kept in the scratchpad, never in the repository (it shows the account). |
| B1 | `30-inspect-game.sh <installdir>` | Game size, exes, `steam_api*.dll`, anti-cheat markers, `.bind` (SteamStub, Q-27), D3D imports (renderer choice, REQ-STEAM-21). Read-only. |
| B2 | `40-launch.sh B2 <appid> <installdir> applaunch` (Steam running as in phase A, `WINEDEBUG=-all`) | **G-1 item 4.** 1 Hz trace for 90 s: when the launcher process ends and with what status; when the game's process appears; its parent PID (is it a child of the running `steam.exe`?); Steam's `gameprocess_log.txt` and `content_log.txt` tails (PC-HANDOFF-1: the started process is not the game). `RunningAppID` and `ActiveProcess` through `20-status.sh` while the game runs (play-time signal). `50-capture.sh game <exe>`. The stakeholder plays 3-5 min. Then I stop the game by its PID, Steam stays. |
| B3 | Quit Steam with `steam.exe -shutdown`, then `WINEDEBUG='err+all,+loaddll,warn+seh' 10-start-steam.sh B3 -silent`, then `20-status.sh` every 5 s until Ready, then `40-launch.sh B3 <appid> <installdir> url` | Q-23: whether `-silent` shows no window with a saved login, and the time to Ready. Whether the game inherits Steam's `WINEDEBUG` (`loaddll` lines for the game's DLLs: which `d3d*`, `steam_api`, `GameOverlayRenderer64`). Whether the `steam://rungameid` form behaves like `-applaunch`. Short play, stop by PID. |
| B4 | `90-stop.sh` (Steam fully down), then `40-launch.sh B4 <appid> <installdir> cold` | The one-press path of REQ-STEAM-15: `steam.exe -silent -applaunch` with Steam not running. Is the launched process then the long-lived Steam (no hand-off), and how long until the game starts? Short check, stop by PID. |
| B5 | `90-stop.sh` | Steam's own `-shutdown` first, waiting up to 30 s; then TERM by PID for any `steam.exe` left; then `wineserver -k` with Sikarugir's `wineserver` for the **test prefix only**; then a list of what remains. No `pkill` or `killall`. Report what had to be forced (REQ-STEAM-26). |

- Optional and only with a new go-ahead: B2 again with the overlay disabled, if B2 crashed or showed black frames (Q-22).
- Not in G-1: E2 (no archive), Staging with `dcomp=d` (Q-19 proof).

G-1 **passes** when:
1. the login succeeded (A2);
2. the library window drew (B0 capture);
3. the game is installed (manifest `StateFlags 4`);
4. it started through `-applaunch` (B2) and ran for 3-5 minutes with the stakeholder playing.

Anything else goes back to the stakeholder (spec section 8).

### Scripts (prepared, not run; syntax checked with `zsh -n`; the PE reader was tried read-only on `steam.exe`)

Folder: `/private/tmp/claude-501/s/037950122213/scratchpad/g1/`, with the files `env.sh`, `00-precheck.sh`, `10-start-steam.sh`, `20-status.sh`, `30-inspect-game.sh`, `40-launch.sh`, `50-capture.sh`, `90-stop.sh`, `tools/pe_info.py`, `tools/winlist` (the E1 window lister, copied). Logs go to `g1/logs/`, captures to `g1/shots/`.

The scripts never read `config.vdf`, `loginusers.vdf` or `local.vdf`. Note: the E2 script prepared earlier reads `loginusers.vdf` to check the login. Replace that check with the `ActiveUser` probe before E2 is ever run.

## 3. New rules for `spec/domain-wine.md` (numbered per Q-26)

- **RULE-WINE-27**: Staging 11.21's `dcomp.dll` implements DirectComposition with D3D11 and D2D. Sikarugir 10.0's is a stub with exports only. **Confirmed (read).** That this is why Steam is black on Staging and draws on Sikarugir is a **hypothesis**; settled by one Staging run with `dcomp=d`.
- **RULE-WINE-28**: Steam's `console_log.txt` line `login window painted` is written even when the window is black. It is not a "visible" signal. **Confirmed (logs of both engines).**
- **RULE-WINE-29**: In the prefix registry, `HKCU\Software\Valve\Steam\ActiveProcess\ActiveUser` is `0` when Steam is not logged in. Its `pid` value stays after Steam is killed (`0x20` today with no Steam running), so `pid` is not a liveness signal. **Confirmed (read).** That `ActiveUser` turns non-zero after login, and back to 0 on logout or exit, is **documentation**, checked in G-1 B0. The value is the account's ID, an identifier, so it is used as a boolean only and is never logged.
- **RULE-WINE-30**: Wine writes the registry to the `.reg` files with a delay; a file read can lag the live value. `wine reg query` through the prefix's running wineserver is current. **Hypothesis (Wine source knowledge: periodic save of about 30 s, and on exit)**; G-1 B0 measures it.
- **RULE-WINE-31**: The Steam installer registers `steam://` and `steamlink://` in the prefix as `"C:\Program Files (x86)\Steam\steam.exe" -- "%1"`. **Confirmed (read).** That a second `steam.exe` hands its command to the running one and exits is **documentation**, checked in G-1 B2 and B3.
- **RULE-WINE-32**: A Steam game is complete when its `appmanifest_<appid>.acf` has `StateFlags` bit 4 and no update or download bit. App 228980 (Steamworks Common Redistributables) and tool-type apps are not games. **Documentation**; checked in G-1 B0.
- **RULE-WINE-33**: The Steam setup is 2.2 GB after the first client update, before login (Steam 1.8 GB of it), plus 0.96 GB for the Sikarugir engine if it is missing. **Confirmed (read, one prefix).** The 4 GB / 5 GB threshold is a proposal.
- **RULE-WINE-34**: Sikarugir's `kernelbase.dll` rewrites the EasyAntiCheat launchers of ELDEN RING and ARMORED CORE VI into the game's own exe, and rewrites the BG3 and Witcher 3 launcher paths. **Confirmed (read); effect not run.**
- **RULE-WINE-35**: Kernel anti-cheat is recognised by file markers in the game folder (EAC, BattlEye, EA Javelin, GameGuard, Xigncode, `*.sys`). **Documentation.**
- **RULE-WINE-36**: Steam installs both `GameOverlayRenderer.dll` and `GameOverlayRenderer64.dll`. An override meant to disable the overlay for 64-bit games must name `gameoverlayrenderer64`. **Confirmed (read) for the files; effect not run.**

## 4. Data files (proposals)

- `pc_games.json` and `game_fixes.json`: **nothing to add now.**
  - No game has been run through Steam yet.
  - The Steam client is not a game entry (the TA decides where Steam's engine, Windows 10 and flags live; REQ-STEAM-04 fixes them in the setup).
- After G-1 only, and with its evidence: a `game_fixes.json` entry for the G-1 game, only if it needed something (for example the overlay override). Its evidence is the B2 or B3 log and capture.

## 5. Not verified

- Nothing was run in this task. Every G-1 step, `-silent`, `-applaunch`, `steam://rungameid`, the hand-off and the Ready probes are not run.
- The cause of the black window on Staging (RULE-WINE-27) is a hypothesis; the `dcomp=d` run was not done.
- The manifest format, `StateFlags` bits, tool app IDs, anti-cheat markers, SteamStub behaviour, overlay risks, controller behaviour and the registry flush delay come from my knowledge and were not re-read: there was no network.
- Sizes come from one prefix before login; growth after login is not measured.
- The effect of Sikarugir's anti-cheat launcher rewrite was not run, and no such game is on this Mac.
- One Mac (M5 Pro, macOS 26), Steam build 1797451042.
