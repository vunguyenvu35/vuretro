Role: domain-expert

---
id: DE-2026-12-14-WIZ-ARCHIVE
status: draft
date: 2026-12-14
author-role: domain-expert
sources: docs/01-business-analysis/spec/wiz-archive.md (SPEC-WIZA draft); crates/library/src/adapters/wine_installer.rs (is_preinstalled, is_helper, in_installer_engine, rank_installed, copy_tree, unpack_into_game, install_into branch at ~2983, nobase at 2957); crates/library/src/adapters/installer_kind.rs; crates/library/data/pc_games.json, game_fixes.json; docs/09-user-guide/PC-INSTALL.md; `zipinfo` listing (names, sizes, dates only) of ~/Downloads/BlazBlue-Centralfiction-AnkerGames.zip
links: docs/01-business-analysis/spec/wiz-archive.md
---
# WIZ-ARCHIVE: domain rules, checked by the domain expert

## 0. How this was made, and what it is worth
Evidence labels: **seen** = observed on this machine in this session (only the zip listing and the code); **code** = read in the repo; **docs** = general knowledge of Wine, macOS and the repack scene, NOT seen on a real run here; **hypothesis** = needs a test. Nothing was run: no Wine, no game, no extraction, no file contents read. Only `zipinfo` names/sizes/dates of the BlazBlue zip. I did not list the second archive in Downloads (`N33d.f0r.5p33d-Th3.Run-unpackgames.com.7z`, a 7z, not named in the task): listing it would give a second real layout; I recommend the PM asks for it.

## 1. The real archive (seen)
18773 entries. The root is NOT one folder. Root level, in order of appearance:
- `AnkerGames - Free Pre-installed PC Games.url` (113 bytes, advert shortcut)
- `BlazBlue Centralfiction/` (the game)
- `Read Me.txt` (1919 bytes), `Run Me!.bat` (1371 bytes)

Inside the game folder: `BBCF.exe` (8.0 MB, the only .exe in the whole archive), `data/` (thousands of .pac), `Digital Extras/` (a PDF and mp3s), `steam_api.dll`, `steam_api.rne`, `steam_emu.ini` (a Steam emulator: the real dll kept as `.rne`). No `unins000.exe`, no `Redist`/`_CommonRedist`, no launcher, no `vcredist`. Entries are mostly zstd ("Unk:093" in this unzip) plus a few deflate.

Consequences for the spec: its fixture (`redist/vcredist_x64.exe`, `Launcher.exe` beside `BBCF.exe`) is invented, not this archive; and RULE-WIZA-07 ("one top folder") is false for it (see RULE-WIZA-07 below).

## 2. The five hypothesis rules and Q-04

### RULE-WIZA-01 (two shapes): CORRECTED (there are four, and the line is by content, not by shape names)
Confirmed: shapes (i) installer and (ii) installed folder exist; BlazBlue is (ii) (seen). Missing from the rule, from docs (not seen here, but the commonest repack forms):
- (iii) **disc image inside the archive**: scene releases (SKIDROW, CODEX, PLAZA, RELOADED and the like) usually come as an `.iso` (or `.bin/.cue`, `.mdf/.mds`) with `.nfo` and `file_id.diz`, often in split rar (`.part01.rar`, `.r00`), plus sometimes a `Crack`/`CODEX`/`SKIDROW` folder to copy over the install. The wizard already takes `.iso`, so an unpacked `.iso` should feed the existing disc flow. As written, REQ-WIZA-11 would say "No Windows program was found" for such an archive, which is wrong and blames the wrong thing.
- (iv) **repack installer with external data** (FitGirl, GOG offline): `setup.exe` plus `*.bin` data files that the installer must find beside it (FitGirl: `fg-*.bin`, `setup-*.bin`; GOG: `setup_<game>_<ver>_(<id>).exe` plus `-1.bin`). This is shape (i) but the whole folder must stay together; the code already does it (the installer's folder becomes drive `I:`).
Corrected text: "A Windows game archive holds one of: (i) an installer with its data beside it, (ii) an installed game folder, (iii) a disc image (.iso/.bin+.cue/.mdf) that holds either of those, (iv) an installer plus external .bin data. A single archive may also carry loose advert/readme files (.url, .txt, .nfo, .diz, .bat) and a `Crack`/`Fix`/`Update` folder that are neither." Status: confirmed for (i), (ii) (seen/code), docs for (iii), (iv).

### RULE-WIZA-03 (what is an installer): CORRECTED (the discriminators are the other way round for archives)
Code (confirmed by reading): `INSTALLER_NAMES` are six disc-root names; `installer_kind::detect` reads the first 16 MB for the strings `Setup Factory`/`irsetup.exe`, `Inno Setup`, `Nullsoft Install System`, `InstallShield`/`ISScript`, and `.msi` by the OLE header. Corrections:
1. `INSTALLER_NAMES` are for disc roots; in an archive the installer may be `setup_<game>_2.0.exe`, `<Game>-Setup.exe`, `install.exe` anywhere in depth 1-2. Use "stem contains setup/install" only as a hint, never as the proof; the proof is `detect()` returning not-Unknown (a header test).
2. `detect()` is a signature on file content, so it is the strongest test and it is cheap, but it reads 16 MB per candidate: fine for a handful, do it only on exes whose name or place looks like an installer, not on every exe of a 3000-file game.
3. `detect()` can wrongly flag a GAME exe as an installer: a game that embeds an NSIS/Inno self-updater or a store launcher can contain the strings `Nullsoft Install System` or `Inno Setup`... (hypothesis; not seen). Therefore the decision "installer" should require BOTH a kind from `detect()` AND that the exe is not the biggest program next to a pile of data (an installer rarely sits beside 18000 data files without `.bin` companions). Suggested rule: kind found, and (name says setup/install, or the folder has `.bin`/`.dat` payload siblings, or it is the only program at the top).
4. Presence of `unins000.exe` / `unins000.dat` / `unins000.msg` in a folder is a sign of an ALREADY INSTALLED Inno game (shape ii), not of an installer. Same for `goggame-*.info`, `goglog.ini` (GOG installed). docs, not seen here; strong signal.
Status: names and detect = confirmed (code); use on archives = corrected as above, hypothesis for points 3 (false positive) and 4 until a fixture of each is made.

### RULE-WIZA-05 (redistributable folders): CORRECTED (list changed; the principle is confirmed)
The principle is correct: redistributables are never the game, and under Wine they should not be run either (Wine has its own d3dx/vcrun/dotnet through winetricks; running Windows redistributables from `_CommonRedist` is unnecessary and often fails). Folder names seen in real releases (docs, not seen here except none were in BlazBlue):
- Steam rips: `_CommonRedist/` (with `vcredist/<year>/`, `DirectX/Jun2010/`, `DotNet/`, `PhysX/`), `Redist/`, `redist/`.
- Repacks/GOG: `__Installer`, `redist`, `_redist`, `Redist`, `CommonRedist`, `DirectX`, `DotNet`/`dotnet`, `vcredist`, `VC`, `PhysX`.
- Unreal Engine: `Engine/Extras/Redist/en-us/UE4PrereqSetup_x64.exe`, and `Engine/Binaries/ThirdParty/...`; `Engine/Binaries/Win64/CrashReportClient.exe`.
- Anti-cheat/crash: `EasyAntiCheat/` (`EasyAntiCheat_Setup.exe`), `BattlEye/`, `Crash`/`CrashReporter`.
- Scene extras: `Crack`, `CODEX`, `SKIDROW`, `PLAZA`, `RELOADED`, `HI2U`, `Fix`, `Update`, `Patch`, `OnlineFix`, `Digital Extras`/`Bonus`/`Soundtrack` (non-exe in BlazBlue, but may hold installers).
Correction to the proposal: remove **`Support`** (too generic: some games keep real code there; exclude by exe NAME, not by that folder name) and keep **`DirectX`** only when it holds `DXSETUP.exe`/`dxwebsetup.exe`. Recommend matching folder names case-insensitively on any path component (the code already does this for `Common Files`). Status: principle confirmed (docs+code logic); the folder list = docs, hypothesis until fixtures. Also missing from `is_helper`, hence proposed helper NAMES (docs; test each): `crashpad_handler`, `UnityCrashHandler32/64`, `CrashReportClient`, `CrashReporter`, `crashsender`, `BsSndRpt`, `dotnetfx*`, `NDP*`, `dxwebsetup`, `oalinst`, `PhysX*`, `vc_redist`, `xnafx*`, `EasyAntiCheat`, `BEService`, `BEClient`, `notification_helper`, `7z`, `unarc`. Why it matters: `UnityCrashHandler64.exe` (about 1 MB) is often larger than a small `Game.exe`, so "biggest" can pick it (docs, hypothesis; not run).

### RULE-WIZA-08 (name of the game): CONFIRMED with one correction
The release-group tail is real: the file is `BlazBlue-Centralfiction-AnkerGames.zip` (seen); the inner folder `BlazBlue Centralfiction` is the better name (seen). Correction: the proposal must also strip: tags such as `-AnkerGames`, `-unpackgames`, `-GOG`, `-GOG-Rip`, `-FitGirl`, `[FitGirl Repack]`, `v1.2.3`, `Build 12345`, `-Repack`, `-ElAmigos`, `-Portable`, `www.xxx.com` and site names with dots (the other real file here is `N33d.f0r.5p33d-Th3.Run-unpackgames.com.7z`, where dots stand for spaces and the real title is "Need for Speed: The Run", seen as a filename only). Use the folder name first; if the folder name is unhelpful (`Game`, `game`, `Files`, `Setup`, `Install`, a bare group name), fall back to the archive name with dots/underscores to spaces and the tails above removed; never an empty name. Also the name is used as a Windows directory name (`Program Files (x86)/<name>`): illegal characters are already replaced by `-` in code, but a trailing dot/space must also be dropped (docs; Wine tolerates it, Windows tools do not). Status: confirmed (seen for one archive) + corrected list.

### RULE-WIZA-13 (APFS clone / rename): CONFIRMED (docs + code), with two cautions
- `copy_prefix` comment in code says the prefix is copied as a copy-on-write clone where the disk can (APFS); that is `clonefile(2)`/`cp -c`: instant, no space, within one APFS volume, falls back to a real copy on HFS+/exFAT/NTFS/network volumes (docs; the fallback path is in the code: "could not copy the Windows of the engine" is the error). Not measured by me.
- `rename(2)` of a directory inside one volume is a metadata operation: no data copied, independent of size (docs, standard POSIX/APFS). Across volumes it fails with `EXDEV`; the code in `unpack_into_game` uses `std::fs::rename` with no copy fallback, so a data folder on a different volume than staging (or a symlinked `<data>`) gives a hard error, not a slow copy. Spec REQ-WIZA-40 compares device ids: good; add: "if they differ, tell the person the folder cannot be moved and fall back to staging beside the library, never to a copy of 17 GB without saying so".
- Caution 1: a clone is only space-free while untouched; a game that writes into its own folder is unaffected (only the prefix is cloned, not the game files).
- Caution 2: on the default case-INSENSITIVE APFS, two archive entries that differ only in case (`Data/x` and `data/x`) collide at extraction. Real repacks rarely have it, but the unpack must fail clearly or merge, not silently overwrite (hypothesis; not seen).

### RULE-WIZA-07 (not asked, but wrong for this archive): CORRECTED
Spec says archives usually hold one top folder and `unpack_into_game` drops it. Code (`unpack_into_game`): drops the top level only when the unpacked root has exactly ONE entry which is a directory. The BlazBlue archive has FOUR root entries (url, folder, txt, bat), seen. So with today's code the staged root is kept whole and the game ends up at `game/BlazBlue Centralfiction/BBCF.exe` with advert files beside it; and the `.bat` and `.url` count as "entries beside" for `is_preinstalled`. Corrected text: "The game's root is the single top-level folder AFTER ignoring loose non-program files at the archive root (`.url`, `.txt`, `.nfo`, `.diz`, `.bat`, `.sfv`, `.md5`, `.jpg`); if exactly one folder remains, its content is the game's files. If the exe's folder is shallower than that folder, use the exe's folder." The loose files are dropped (not copied into the game). Status: confirmed (seen + code). This is the most important correction in this report.

## 3. Q-04: ranking of exes in an installed folder
What the code does (confirmed by reading): `rank_installed` takes all exes not present before (so after the copy, every exe of the game), drops `Common Files`/`Installer`/`InstallShield*` folders, sorts into groups 0 (not a helper and name like the game), 1 (other non-helpers), 2 (helpers), biggest first in each group. "Name like" is a flat alphanumeric `contains` either way, against the NAME the person sees (not the folder).
Real problems (docs; none was run here):
1. **Acronym exes** do not match: `BBCF.exe` vs `BlazBlue Centralfiction` is group 1. Fine here because it is the only program (seen), but with any second non-helper exe the ranking falls to "biggest" (BBCF is 8 MB, seen).
2. **Launcher plus game**: "biggest" is unreliable both ways. CEF/Electron launchers (Paradox, Rockstar-style, some Ubisoft-style) are bigger than a small game exe; Unity and UE games have a small root exe. Under Wine launchers are also the likeliest to fail (embedded browser, .NET, store login). Recommend: demote any exe whose stem contains `launcher`, `launch`, `bootstrap`, `updater`, `patcher`, `autorun`, `config`, `settings`, `options`, `crash`, `report` to just above the helpers (group 1.5), do not exclude (a few games' only exe is "Launcher"). The name match must not rescue `FooLauncher.exe`: strip those words before comparing with the game's name.
3. **Unreal Engine 4/5 layout**: root `Game.exe` is a small stub (~100-500 KB) and the real program is `Game/Binaries/Win64/Game-Win64-Shipping.exe` (hundreds of MB). Both are legitimate to start under Wine (the stub starts the other), but "biggest" chooses the Shipping exe and "name like" chooses the stub. Hypothesis: prefer the root stub when present (it carries the intended working directory and arguments); a test on a real UE game is needed before this is a rule.
4. **32 vs 64-bit pairs**: `Game.exe` and `Game64.exe`/`Game_x64.exe`. Ranking picks the bigger, which is usually 64-bit; the app's Wine setup (WoW64 or not) decides if that runs. Unknown: needs the PM/engineer to say what the prefix supports.
5. **Depth**: prefer exes at depth 0-2 of the game root over deeper ones (tools in `Tools/`, `Editor/`, `Server/`, `Mods/` and `Binaries/` are often alternates). docs, hypothesis.
6. Tie-break: today equal sizes go to the name that sorts last (an arbitrary but deterministic rule in code); acceptable.
The spec's proposal "ask only if more than one non-helper program and none has a name like the game's": **partially confirmed**. It is the right default for BlazBlue (one exe). But with the fixes above, "asks when ambiguous" will trigger less often if the demotion list is in place; and Q-04 option A should count demoted exes as non-candidates. Also "no name match" is a weak test because of acronyms (item 1): suggest a third signal, the exe whose icon/ProductName from `pe_info::read` is like the game's (the engineer reads PE info already after choosing); unknown whether `pe_info` exposes ProductName: check with the engineer.

## 4. Installer archive vs installed-game archive (decision test)
Proposed order, from content (hypothesis; each step is cheap; none run):
1. Any `.iso/.mdf/.bin+.cue` at depth 0-2 and no program exe outside `Crack`-like folders: shape (iii) (disc image). New outcome, hand to the disc flow.
2. An exe for which `detect()` is not Unknown (and passes the guard in RULE-WIZA-03 point 3), or an `.msi`, at depth 0-2: installer (i)/(iv). If `unins000.*`, `goggame-*.info`, `steam_api*.dll` or `steam_appid.txt`/`steam_emu.ini` are ALSO in the same folder as a bigger exe: installed game (ii) wins (docs).
3. Else a non-helper exe with at least 2 siblings (today's `is_preinstalled`): installed game.
4. Else nothing usable.
Why not trust `is_preinstalled` alone (code): it tests only the exe's own folder, counts any two siblings (a `.url` and a `.txt` would do), and its helper words are only six (`setup, install, unins, update, patch, redist`), narrower than `is_helper` (15). Use `is_helper` plus the new helper names.

## 5. Common layouts seen or known (for the spec's fixtures and the user guide)
| Source | Layout | Evidence |
|---|---|---|
| AnkerGames (pre-installed) | root: `<site>.url`, `Read Me.txt`, `Run Me!.bat`, one game folder; game folder = installed files with Steam emulator (`steam_api.dll`, `steam_api.rne`, `steam_emu.ini`); `Digital Extras/` | seen (BlazBlue) |
| unpackgames | `.7z` named `<Title>-unpackgames.com.7z` (dots for spaces); contents not listed | file name seen only; layout unknown |
| GOG installed folder | game exe, `unins000.exe/.dat`, `goggame-<id>.info`, `goglog.ini`, `webcache.zip` | docs |
| GOG offline installer | `setup_<game>_<ver>_(<id>).exe` (Inno) + `-1.bin`.. | docs |
| FitGirl | `setup.exe` (Inno) + `fg-*.bin`, `MD5/`, `Redist`/`CommonRedist`, a `Verify BIN files before installation.bat`; installs slowly, needs RAM | docs |
| Steam rip | game exe, `steam_api(64).dll`, `steam_appid.txt`, `_CommonRedist/` | docs |
| Scene (SKIDROW etc.) | `.nfo`, `file_id.diz`, `.iso` in split rar, `Crack/` | docs |

Wine-side warnings for these (docs, not run here):
- A **genuine** `steam_api.dll` without an emulator needs the Steam client running; vuretro does not support the Steam client (PC-INSTALL: out of scope), so such a rip will exit with "Steam must be running". Emulator markers: `steam_emu.ini`, `steam_settings/`, `codex.ini`, `cream_api.ini`, `*.rne`, `OnlineFix*.dll`. Never promise the game runs from the markers alone.
- `Run Me!.bat` and every `.bat`/`.cmd`/`.url` in an archive: never run, never open. Contents are unknown (I did not read it, untrusted).
- **Missing runtimes in shape (ii)** (code, confirmed by reading line 2957): `install_game` gives every game the marks `installed` and `nobase`, and `nobase` skips `corefonts` and `vcrun2015` (PC-INSTALL line 41: "the installer brings what it needs"). For a pre-installed folder NO installer ran, so nothing brought the C++ runtime or DirectX 9 files that the skipped `_CommonRedist` would have. Hypothesis: many such games will fail on first run for a missing `vcruntime140`/`d3dx9_43`/`msvcp*`. BBCF in particular is an older Arc System Works DX9-era title (my knowledge, not checked). Open for the PM: should the preinstalled branch drop `nobase`? Unknown; needs one real run. I do not claim a fix.

## 6. Q-01 and Q-12 from the Wine side
**Q-01 (stage then move vs unpack straight into the final folder): from Wine, option A (stage, then rename) is sound.** Wine does not care how files reached `drive_c/Program Files (x86)/<name>`; a rename is not a copy and keeps the dll/exe intact. Cautions (all docs):
- The prefix must exist (the clone is instant on APFS) before the rename target exists, so the order is: clone prefix, rename the game folder in, then run `rank_installed` on it. Or keep files at `<id>/game` and link them as a drive (as the disc flow does with `link_dir`); both work under Wine, but a game installed under `C:\Program Files (x86)\<name>` is closest to what games expect (registry paths, relative `..` hops). A symlinked folder inside the prefix is hypothesis-risky (some games call `GetFinalPathName`); a plain rename avoids it.
- Option B (unpack straight into the final folder) is equal in disk peak and also fine for Wine, but needs the prefix before the person accepts; the spec's objection (writes before consent) stands.
- `copy_tree` (code, confirmed): copies file by file with `std::fs::copy`, does not preserve modified times or permissions on every OS call path (it uses `copy`, which keeps permissions but not times), follows symlinks through `is_dir()` (a link loop would recurse forever) and logs every 50 files. For a 17 GB, 18773-file game that is a long silent copy; spec's option A avoids it for archives. If it is kept for folders, add a symlink guard (note to the engineer, not a rule).
- The executable bit: zips from Windows carry no Unix mode, so extracted files may be 0644 and not executable. Wine starts PE files without the x bit (docs); I did not run it here, so it is a hypothesis to put in the first manual test. Archives are extracted by vuretro's own code, which does not set `com.apple.quarantine` (docs).
**Q-12 (unpack at choice vs at Install): the Wine side is neutral.** Nothing about Wine needs the outcome before the settings are typed; the name and renderer suggestion depend on the exe, which is known only after unpacking (`pe_info::suggest` reads the chosen program). So choosing at the time of picking (A) gives suggestions on a known exe; B would show defaults and change them after. That slightly favours A, with the list-based first guess (REQ-WIZA-10) catching early failures.

## 7. Missing rules (proposed IDs; all hypothesis unless said)
- RULE-WINE-AR-01: a disc image inside an archive is a valid game source and goes to the existing disc flow (see RULE-WIZA-01 (iii)). Docs.
- RULE-WINE-AR-02: loose root files (`.url`, `.txt`, `.nfo`, `.diz`, `.bat`, `.sfv`) are ignored for choosing the game root and are not copied (seen on BlazBlue).
- RULE-WINE-AR-03: never run or read a `.bat`, `.cmd`, `.url`, `.lnk`, `.vbs`, `.ps1` from an archive; and never run the `Crack`/`Fix` folder content (a scene "crack" is a replacement of the game's exe/dll, and an installer archive may hold a second copy of the game exe in it).
- RULE-WINE-AR-04: shape (ii) folders need their runtimes from vuretro (see section 5, `nobase`); open question.
- RULE-WINE-AR-05: do not run redistributables from `_CommonRedist`/`Redist` under Wine; use winetricks (already in the app) when a game asks. Docs.
- RULE-WINE-AR-06: a genuine Steam `steam_api.dll` rip does not run without Steam; an emulator marker is only a hint.
- RULE-WINE-AR-07: size of a pre-installed folder can include dozens of GB of non-game extras (`Digital Extras` here: a PDF and mp3s, seen); counting them in the space check is right (they are copied), but a later "slim" option is possible; out of scope.
- RULE-WINE-AR-08: names in archives are not NFC/ASCII; keep as is; case collisions on APFS must be an error, not an overwrite (hypothesis).

## 8. Proposed entries for the data files
`pc_games.json` holds recipes keyed by disc content; `game_fixes.json` holds a config patch with a "why" that is a run. I propose NO entry for BlazBlue (nothing was run; a recipe or fix would be invented). Candidates to add only after a run, as a list for the PM to schedule:
| Proposed | Evidence | Status |
|---|---|---|
| none for `pc_games.json` | no real run of BBCF or any archive game | -- |
| none for `game_fixes.json` | no observed fault | -- |
| helper names list (code, not data): add the names in RULE-WIZA-05 | docs | hypothesis, needs a fixture per name |
| a "program" hint for BBCF: `BBCF.exe` | seen (the only exe) | confirmed as the only choice; no recipe needed |

## 9. What I did not verify
- No Wine run, no game start, no extraction, no file content read (the `.bat`, `.txt`, `.url`, `.ini` were not opened).
- Layout of any other archive (unpackgames 7z, FitGirl, GOG, scene): from general knowledge only.
- `pe_info` ProductName availability; whether the prefix is WoW64; how `unrar`/`sevenz_rust2`/`zip` treat encrypted or symlink entries; the real size of a cloned prefix; whether `nobase` hurts BBCF; whether Wine needs the x bit on this build; the licence of `unrar`.
- Platform: macOS only; nothing was considered for Windows or Linux hosts.
