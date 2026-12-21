Role: domain-expert

---
id: DE-DIAG-BBTAG-2026-12-21
status: draft
date: 2026-12-21
author-role: domain-expert
sources: >
  ~/Library/Application Support/dev.vuvn.vuretro/native/pc/blazblue-cross-tag-battle/{profile.json,ready,wine-command.log,winetricks.out,prefix/winetricks.log,prefix/*.reg};
  ~/Library/Application Support/dev.vuvn.vuretro/logs/native.log; ~/Library/Application Support/dev.vuvn.vuretro/library.json;
  game folder prefix/drive_c/Program Files (x86)/BlazBlue Cross Tag Battle (file list, OnlineFix.ini, dlllist.txt, steam_appid.txt, PE imports/sections);
  native/pc/blazblue-centralfiction (comparison); crates/library/src/adapters/launcher.rs (spawn_native); crates/library/src/adapters/wine_installer.rs (spec, wine_debug, launch_line);
  crates/core/src/paths.rs (native_log); crates/library/data/pc_games.json; crates/library/data/game_fixes.json; docs/04-wbs/backlog.md (WIZ-ARCHIVE, BASE-RETRY, BASE-CABEXTRACT)
links: docs/04-wbs/backlog.md
---

# Diagnosis: BlazBlue Cross Tag Battle does not open (read-only)

Nothing was launched (no Wine, no winetricks, no game). All findings come from files on this Mac, read on 2026-12-21 after the stakeholder's attempts at 19:15-19:17 (+07).

## Summary

- **Install: fine.** Added from `~/Downloads/BlazBlue-Cross-Tag-Battle-AnkerGames.zip` as an already-installed folder (`preinstalled: true`). `ready` points at `C:\Program Files (x86)\BlazBlue Cross Tag Battle\BBTAG.exe`, which exists (8.9 MB, PE32 i386). Base runtimes `winetricks:corefonts` and `winetricks:vcrun2015` are recorded in `ready`; `winetricks.out` ends `=== ended: ok ===` (so the BASE-CABEXTRACT fix holds here).
- **Launch: the game process starts, the release's crack loads, then the process ends within about 5 s with no window.** `library.json`: `play_secs: 5`, `last_played` 19:17:02.
- **Most likely cause (hypothesis, strong): this release uses the OnlineFix crack, which uses the real Steam client (it runs the game as Spacewar, app 480). No Steam client is installed or running in the prefix, so `SteamAPI_Init` fails and BBTAG quits silently.** The same engine, renderer and window mode run BlazBlue Centralfiction (2 h played). That release uses a standalone Steam emulator (RUNE), which does not need Steam.
- Not the cause (checked): a wrong or missing exe, missing VC runtimes, the SteamStub DRM wrapper, the `winmm.dll` proxy not loading, the bitness, permissions or the one-game lock.

## Evidence (seen on this machine)

1. Profile (`native/pc/blazblue-cross-tag-battle/profile.json`): `"renderer": "wined3d"`, `"window": "zoom"`, no overrides or env. These match BBCF's profile exactly.
2. Game folder: `BBTAG.exe`, `OnlineFix.dll`, `OnlineFix.ini`, `winmm.dll` (proxy; strings `OnlineFix`, `onlinefix@onlinefix.me`), `dlllist.txt` = `OnlineFix.dll` / `StubDRM32.dll`, `steam_api.dll` (genuine Valve; strings `SteamAPI_IsSteamRunning() did not locate a running instance of Steam`, `Software\Valve\Steam\ActiveProcess`), `steam_appid.txt` = `702890`.
   `OnlineFix.ini`: `RealAppId=702890`, `FakeAppId=480`, `EmulateTicket=false`, `Language=russian`.
3. **OnlineFix did load**: `OnlineFix.ini` was rewritten at 19:16:18, 3 s after `ready` (19:16:15), and `drive_c/users/Public/Documents/OnlineFix/702890/{Saves,Stats}` was created at 19:16. Both folders are empty. So Wine loaded the native `winmm.dll` from the game folder without an override (this rules out the "winmm=n,b needed" theory for this engine). After that the game wrote nothing.
4. `logs/native.log` (stdout/stderr of the last launch, 19:17:03) holds only MoltenVK start-up lines, ending in `[mvk-info] Created VkInstance for Vulkan version 1.0.323 ...`. This is Wine's GPU enumeration, not the game's renderer. `WINEDEBUG` is `-all` by default (`wine_installer.rs` `spec`: `wine_debug("-all")`), so the log shows neither a Wine error nor the exit reason. **The log cannot name the failing line.**
5. Prefix registry: no `Valve`, `Steam` or `ActiveProcess` keys in `user.reg`/`system.reg`. No Steam client is installed in the prefix.
6. `BBTAG.exe` imports: `d3d9.dll`, `d3dx9_43.dll`, `X3DAudio1_7.dll`, `XINPUT1_3.dll`, `DINPUT8.dll`, `steam_api.dll`, `WINMM.dll`. **No `MSVCP140`/`VCRUNTIME140`** (the runtime is statically linked). It is **Direct3D 9, not D3D11**, so DXMT and D3DMetal do not apply. Wine provides built-in `d3dx9_43`, `x3daudio1_7` and `xinput1_3`.
7. PE sections of `BBTAG.exe`: `.text .rdata .data .gfids .tls .rsrc .reloc`. **No `.bind`**, so the SteamStub wrapper is already removed and `StubDRM32.dll` is not what stops it.
8. Comparison with BBCF (`native/pc/blazblue-centralfiction`): same `wined3d` + `zoom` profile and the same Wine Staging 11.21 engine. The crack is `steam_api.dll` + `steam_api.rne` + `steam_emu.ini` (RUNE emulator, writes `users/Public/Documents/Steam/RUNE/586140/*.ini`). `play_secs: 7312`. So D3D9 Arc System Works games run with this stack; the difference here is the Steam layer.
9. No Wine process is running now (`ps`), so the one-game lock is not involved.

## Cause

- **Confirmed (seen):** the exe is correct and present, the base runtimes are installed, the OnlineFix loader runs, the process exits after about 5 s, no Steam is in the prefix, and the game is D3D9.
- **Hypothesis (strong, not confirmed by a log):** `SteamAPI_Init` fails because no Steam client is running, and BBTAG then exits without a message. Basis: OnlineFix's design (it uses the real Steam client with app 480, and its releases tell the user to start Steam first). This comes from community and documentation knowledge, not from a run here. It also fits the Valve `steam_api.dll` strings and the empty Saves folder.
- **Alternative hypotheses, not excluded** (because `WINEDEBUG=-all`): a crash in wined3d's D3D9 device creation on this M5 Pro (less likely, since BBCF uses the same path), or a crash inside OnlineFix.dll under Wine.

## Proposed next steps (for the PM and the stakeholder; not decided here)

1. **Confirm first (level 0, needs a run the stakeholder allows):** one launch with `VURETRO_WINEDEBUG=err+all,+seh,+loaddll` (a supported knob, `wine_installer.rs` `wine_debug`), then read `logs/native.log`. Expected if the hypothesis holds: `steam_api.dll` and `OnlineFix.dll` loaded, no `err:seh`/`Unhandled exception`, process exit. A page fault in `d3d9`/`wined3d` would point to the renderer instead.
2. **Paths to make it play (the stakeholder chooses; I recommend b, then c):**
   - a. *User action*: install and log in to Steam for Windows inside this prefix, and keep it running. It is heavy and goes against "no manual config". Running the Steam client under Wine on macOS is unverified here.
   - b. *User action*: use a release of the game with a standalone Steam emulator (as the BBCF release has). vuretro ships no cracks, so the user brings it.
   - c. *In-app (level 1)*: detect an OnlineFix release (`OnlineFix.ini`/`OnlineFix.dll` next to the program; `archive/decide.rs` already knows the `onlinefix` token). Before or after a launch that ends within seconds, say plainly that "this release needs the Steam client running" instead of failing silently. A generic version is "the game closed after N s with no window", shown with the log path. This is the gap that made the problem invisible (log-on-exit). It needs a spec first (BA), so no code yet.
3. **Data files:** none proposed as a fix, because nothing was run. Candidates for later, each marked unverified:
   - `pc_games.json`: no recipe needed. Detection by the wizard already worked, and `wined3d` is already the profile's renderer. Add a recipe only after a confirmed run.
   - `game_fixes.json`: `OnlineFix.ini` `[Main] Language=russian` would make the game's text Russian. An ini fix (`Language=english`) is possible in the existing format, but which language to use is the user's choice. It also only matters once the game starts.

## Rules (proposed for docs/01-business-analysis/spec/domain-wine.md; that file does not exist yet)

- RULE-WINE-01: An OnlineFix release (`OnlineFix.dll` + `winmm.dll` proxy, `FakeAppId=480`) needs a running, logged-in Steam client. Without one the game may exit with no message. **Hypothesis** (community knowledge; this machine is consistent with it but has no log line).
- RULE-WINE-02: A Steam-emulator release (RUNE `steam_api.rne` + `steam_emu.ini`, Goldberg-style) needs no Steam client. **Confirmed (BBCF, 7312 s played on this Mac).**
- RULE-WINE-03: On Wine Staging 11.21 (this app's engine), a `winmm.dll` proxy in the game folder is loaded without a `winmm=n,b` override. **Confirmed (seen: OnlineFix wrote its ini and Documents folders on launch).**
- RULE-WINE-04: Arc System Works PC ports BBCF and BBTAG are 32-bit Direct3D 9 (`d3d9` + `d3dx9_43` imports), so use wined3d. DXMT and D3DMetal (D3D11/12) do not apply, and DXVK-d3d9 is known to fail on this GPU (memory note). **Confirmed for the imports (read from the PE); confirmed that BBCF plays on wined3d; BBTAG on wined3d unverified.**
- RULE-WINE-05: With the default `WINEDEBUG=-all`, `logs/native.log` cannot explain a silent exit. A diagnostic run needs `VURETRO_WINEDEBUG`. **Confirmed (seen: the log has only MoltenVK lines).**

## Not verified

- No launch was made. The exit reason is inferred, not read from a log.
- That OnlineFix needs Steam comes from documentation and community knowledge, not from a run here.
- Whether the Windows Steam client runs in this Wine prefix on macOS.
- Whether BBTAG renders correctly on wined3d on this M5 Pro once the Steam layer is satisfied.
- Whether `play_secs: 5` covers one launch or both (19:16:15 and 19:17:03); either way the runs were short.

## Confirming run (2026-12-21)

Authorised by the stakeholder on 2026-12-21 ("theo khuyến nghị, chạy game với log Wine bật"). One launch, at 19:24:41 (+07). It was not run through the app, because no CLI binary in the repo calls `wine_installer::prepare_with`. The command was rebuilt by hand from the code path `prepare_with` -> `Launch::of` -> `spec`, using this game's `profile.json` (`renderer: wined3d`, `window: zoom`, `engine: null`, no overrides or env) and `ready`:

- Engine: `engines::engine_for(None, Some("wined3d"))` = default, so `locate_wine` = `<data>/native/wine/Wine Staging.app/Contents/Resources/wine/bin/wine` (Wine Staging 11.21, x86_64). `engines::env_for` gives nothing for the app's own Wine.
- `window: zoom`, so the args are just the program. `game_windows.json` has no `BBTAG.exe` entry, so there are no extra args. There is no `explorer /desktop`.
- `machine_env`: none. The app runs natively (`sysctl.proc_translated` = 0), so there is no `ROSETTA_ADVERTISE_AVX`. The engine is not Sikarugir, so there is no `WINEMSYNC`.
- `game_fixes.json` has no entry for `BBTAG.exe`.

```
cd "<data>/native/pc/blazblue-cross-tag-battle/prefix/drive_c/Program Files (x86)/BlazBlue Cross Tag Battle"
WINEPREFIX="<data>/native/pc/blazblue-cross-tag-battle/prefix" \
WINEDLLOVERRIDES="mscoree,mshtml=" \
WINEDEBUG="err+all,+seh,+loaddll" \
"<data>/native/wine/Wine Staging.app/Contents/Resources/wine/bin/wine" 'C:\Program Files (x86)\BlazBlue Cross Tag Battle\BBTAG.exe'
```
(`<data>` = `~/Library/Application Support/dev.vuvn.vuretro`. The log went to a scratch file outside the repo, 667 lines. It was not written to `logs/native.log`.)

Result: the `wine` process ended on its own after about 4 s (exit status 9). No window was seen. Nothing had to be stopped, and no Wine process was left afterwards.

Key log lines (in order, thread `00f0` = BBTAG.exe):
```
trace:loaddll:build_module Loaded L"C:\\Program Files (x86)\\BlazBlue Cross Tag Battle\\steam_api.dll" at 7BC00000: native
trace:loaddll:build_module Loaded L"C:\\windows\\system32\\wined3d.dll" at 7A730000: builtin
trace:loaddll:build_module Loaded L"C:\\windows\\system32\\d3d9.dll" at 7AA10000: builtin
trace:loaddll:build_module Loaded L"C:\\Program Files (x86)\\BlazBlue Cross Tag Battle\\WINMM.dll" at 7A370000: native
trace:loaddll:build_module Loaded L"C:\\Program Files (x86)\\BlazBlue Cross Tag Battle\\OnlineFix.dll" at 799B0000: native
trace:loaddll:build_module Loaded L"C:\\Program Files (x86)\\BlazBlue Cross Tag Battle\\StubDRM32.dll" at 79990000: native
warn:seh:dispatch_exception "[S_API FAIL] SteamAPI_Init() failed\n"
trace:seh:dispatch_exception code=e06d7363 (EXCEPTION_WINE_CXX_EXCEPTION) flags=1 addr=7BC52E89
err:seh:NtRaiseException Unhandled exception code c0000409 flags 1 addr 0xa39f42
```
Reading: the crack chain loads completely (`WINMM.dll` proxy -> `OnlineFix.dll` -> `StubDRM32.dll`). Then Valve's `steam_api.dll` reports `SteamAPI_Init() failed`. BBTAG throws a C++ exception that nothing catches, and the runtime ends the process with `c0000409` (fail-fast, inside `BBTAG.exe` at 0xa39f42, which is in the exe's image at 0x00400000). There is no page fault and no error in `d3d9`/`wined3d`. The game never got as far as creating its D3D9 device, so the renderer was not tested. The other `seh` lines before this (`RPC_S_SERVER_UNAVAILABLE` in a 64-bit service, repeated `80000026` unwinds) are normal Wine start-up noise and are handled.

**Conclusion: confirmed.** The game exits because `SteamAPI_Init` fails. That matches the OnlineFix design, which needs a running Steam client. It is not a renderer, runtime or DLL-loading problem.

Updated rules (for `spec/domain-wine.md`):
- RULE-WINE-01 moves from hypothesis to **confirmed for BBTAG (log line `[S_API FAIL] SteamAPI_Init() failed` followed by unhandled `c0000409`, run 2026-12-21 on this Mac)**. That *every* OnlineFix release behaves this way is still community knowledge.
- RULE-WINE-03 (native `winmm.dll` proxy loaded with no override on Staging 11.21) is now also **confirmed by `loaddll`** (`WINMM.dll ... : native`).
- New, RULE-WINE-06: a game that exits within seconds with `c0000409` right after `[S_API FAIL] SteamAPI_Init() failed` is failing on its Steam layer, not on Wine. The marker string is `[S_API FAIL]`. **Confirmed (this run).**

Updated recommendation (the stakeholder chooses; not decided here). Unchanged in substance, now on evidence:
- b (recommended): use a release of BBTAG with a standalone Steam emulator, as with BBCF. This needs no Steam client and no app change.
- a: install and log in to Windows Steam in this prefix, and keep it running. This is still unverified on Wine/macOS and is heavy.
- c (in-app, level 1, needs a BA spec): when a PC game exits within seconds, look at the log for `[S_API FAIL]` (only visible with a debug channel on, or always if the app turns on a cheap `warn+seh` channel), or for `OnlineFix.dll` next to the program, and tell the person "this release needs the Steam client running". This closes the silent-failure gap.
- Data files: still nothing to add. No fix was run that makes the game play. A recipe or known fix would claim something unverified.

Not verified in this run:
- The run was the rebuilt command line, not a press of Play in the app. Any difference in how the app builds the command (for example, a step at Play time that changes the prefix) is not covered. From the code there should be none for this profile.
- BBTAG on wined3d past start-up: whether it renders and how fast.
- Whether Steam for Windows in the prefix, or another release, makes it play.
- The game's own start may have touched files it manages (`OnlineFix.ini` still shows mtime 19:16, so it was not rewritten in this run). I made no edits to the game folder, the ini or the prefix by hand.

## Steam client experiment (2026-12-21)

Authorised by the stakeholder on 2026-12-21 ("theo khuyến nghị, thử cài Steam vào bản sao"). **Not carried out: nothing was installed and Wine was not started.**

What happened (20:01-20:10 +07):
- The prefix to be copied, `native/pc/blazblue-cross-tag-battle/`, **no longer existed**. BBTAG had been removed from the library at about 20:00 (`roms/pc` has no BBTAG entry). At 20:01 the app began importing the same archive again: staging folder `native/pc/.arc-af4186b75148a798/`, `marker.json` archive = `~/Downloads/BlazBlue-Cross-Tag-Battle-AnkerGames.zip`, app 0.1.7. It reached 24 GB by 20:03 and had not grown by 20:09. No game folder, prefix or `ready` existed yet. I did not touch the staging folder.
- The Mac was in active use by the stakeholder (screen shared). Starting Wine or Steam windows then would have put them on a shared screen, so I stopped before any launch.

Done:
- Downloaded the official installer `https://cdn.cloudflare.steamstatic.com/client/installer/SteamSetup.exe` into its own empty scratch folder (outside the repo and the app's data folder). It was not run.
  - Size 2,380,800 bytes; SHA-256 `7d3654531c32d941b8cae81c4137fc542172bfa9635f169cb392f245a0a12bcb`; PE32 NSIS installer.
  - Authenticode, checked with OpenSSL (no osslsigncode on this Mac): signer `CN=Valve Corp., O=Valve Corp., L=Bellevue, ST=Washington, C=US`, issued by DigiCert Trusted G4 Code Signing RSA4096 SHA384 2021 CA1, chained to the DigiCert roots in `/etc/ssl/cert.pem`. The PKCS#7 signature verifies. The signed file digest (SHA-256 `8e745d8b...05bb99`) equals the digest computed over the file. The signer certificate expired on 2024-10-09. The countersigned signing time is 2024-05-20, and the chain verifies at that time. The RFC 3161 timestamp token itself was not checked separately.

Not verified (all of the experiment):
- Whether Steam for Windows installs, updates itself or shows a login window under Wine Staging 11.21 on this Mac, with or without the CEF flags.
- Whether BBTAG with OnlineFix starts while Steam runs in the prefix.
- RULE-WINE-01 stays as it is (confirmed for BBTAG that `SteamAPI_Init` fails; the remedy "run Steam" is a hypothesis).

To resume (the steps are unchanged): once the re-import has finished (`native/pc/blazblue-cross-tag-battle/ready` exists) and the screen is free, make an APFS clone of the new prefix outside the data folder and follow the authorised steps.
