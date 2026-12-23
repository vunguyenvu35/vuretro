---
id: GLOSSARY
status: draft
date: 2026-12-23
author-role: ba
sources: docs/06-governance/decisions/CD-020.md (DOC-16.1); docs/02-architecture/ARCHITECTURE.md; docs/02-architecture/adr/ADR-002-native-games-on-home.md, docs/02-architecture/adr/ADR-004-archive-job-and-staging.md; docs/09-user-guide/USAGE.md, PC-INSTALL.md, NETPLAY.md; docs/01-business-analysis/spec/*.md (pc-tile-art, wiz-archive, ui-09-home, pc-game-removal, pc-game-window, torrent-download; base-runtimes-retry, keyfocus, play-lock, pc-quickexit, steam added 2026-12-23 by DOCREF-SRS-1; steam-engine-patch added 2026-12-23 by DOCREF-SRS-2); docs/06-governance/decisions/CD-027.md, CD-035.md; docs/02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md (sections 1, 2 and 5, C-01, C-02; DOCREF-SRS-2); code read-only (2026-12-15 only): crates/core/src/{model,registry,pcprofile,ports,protocol}.rs, crates/library/src/adapters/{pc_recipes,game_fixes}.rs, crates/core/data/systems.json
links: docs/README.md, docs/04-wbs/backlog.md (DOC-16.1, DOCREF-SRS-1, DOCREF-SRS-2), docs/06-governance/decisions/CD-020.md, docs/01-business-analysis/SRS.md, docs/01-business-analysis/USE-CASES.md
---
# vuretro glossary and domain model

Written to a tailored-light ISO/IEC/IEEE 29148 style (CD-020 Q2 = 1). Status: draft; only the stakeholder approves it. Everything here comes from the repository's documents and code, read only. Nothing was run. Terms of the specs base-runtimes-retry, keyfocus, play-lock, pc-quickexit and steam, and sections 5.4 and 5.5, were added on 2026-12-23 (DOCREF-SRS-1) from those specs only; no code was read for them. On 2026-12-23 (DOCREF-SRS-2) the terms of the draft spec steam-engine-patch were added from that spec only, and the entries "Engine" and "Fix" were corrected to the TA's ruling read from the code (DOCREF-ENGINE-FACTS-1, C-01 and C-02). Where a word is unclear or used in two ways, it is listed in section 6 and not decided here.

## 1. Purpose and scope
This page gives a new reader one place to look up the words used in vuretro's documents and code, and one picture of how the main things relate. It covers product and domain terms (games, systems, Windows games, the Home screen, settings). It does not repeat requirements; each entry links to where the term is specified or explained.

## 2. How to read it
- Section 4 is the glossary, in alphabetical order. "Used in" links to the document that explains the term most fully.
- Section 5 has the domain model (a relationship diagram) and two short flows: a console game and a Windows game, from import to play.
- Code names are in `code font`. A term followed by "(code)" exists as a type or file in the code; a term with no mark is a word used in the documents.
- Paths such as `native/pc/<id>` are inside the data directory (see "Data directory").

## 3. The product in four sentences
vuretro is a cross-platform retro gaming app. It plays console and arcade games through libretro cores, each game running in a separate process (the runner). On macOS it also runs Windows games through Wine, using a graphics renderer (wined3d, DXVK, DXMT or D3DMetal) chosen for the computer. It ships no ROMs, BIOS files or Apple Game Porting Toolkit: the person brings their own. Sources: [context](../00-overview/context.md), [ARCHITECTURE](../02-architecture/ARCHITECTURE.md), [USAGE](../09-user-guide/USAGE.md).

## 4. Glossary

| Term | Definition | Used in |
|---|---|---|
| Accessibility permission | The macOS permission (System Settings, Privacy and Security) that vuretro needs to enlarge a game's window in `zoom` mode; without it the window stays as the game made it. | [USAGE](../09-user-guide/USAGE.md) (PC games) |
| Adapter | The real implementation of a port (disk, processes, network); lives in `vuretro-library::adapters`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Layers) |
| Agreement | The wizard step where the person reads that running an installer runs unknown code, and ticks to go on; asked once per computer (`pc_install_agreed` in the settings). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (The wizard, Safety) |
| App tools folder | The app's own folder where it keeps the engine, winetricks and the helper tool `cabextract`; tools in it are given to winetricks only for its run, and nothing is installed system-wide. | [base-runtimes-retry](./spec/base-runtimes-retry.md) (Words, REQ-BASE-07, 10) |
| App | Two meanings: the whole product, and the Tauri shell (crate `vuretro-app`, `src-tauri/`). In the core, `App` (code) is the type that holds every use case. See section 6. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (The app) |
| Applies to | The box on Controls and on the Display, Gameplay and Sound tabs of Settings that chooses the scope being edited: All games, one system, or one game. | [USAGE](../09-user-guide/USAGE.md) (Settings and controls per system) |
| Archive | A `.zip`, `.7z` or `.rar` file. In the library import a disc inside it is unpacked for you; in the PC wizard it is unpacked into staging and classified. | [wiz-archive](./spec/wiz-archive.md), [USAGE](../09-user-guide/USAGE.md) |
| Archive job | The long, cancellable unpacking of an archive in the PC wizard, run in staging; one job at a time. | [ADR-004](../02-architecture/adr/ADR-004-archive-job-and-staging.md) |
| Base step (base runtimes) | Installing the Windows components `corefonts` and `vcrun2015` into a game's prefix before its first run (winetricks verbs; "Windows components" on screen). A verb that fails is recorded and not run again at the next start; the game starts without it. | [base-runtimes-retry](./spec/base-runtimes-retry.md) (Words, REQ-BASE-01) |
| Backup | One `.zip` of the person's settings, favorites, collections, play time, controls, macros, cheats, core options, per-system and per-game choices and DAT files; saves and covers are optional; games, BIOS and cores are never in it. | [USAGE](../09-user-guide/USAGE.md) (Backup, restore and export) |
| BIOS | A system's firmware file that some cores need (for example `neogeo.zip`). The person imports it; vuretro identifies it by MD5 and installs it under the right name in `system/`. | [USAGE](../09-user-guide/USAGE.md) (Add BIOS files) |
| Busy (playing) | A game is open or starting. While busy, every way to start another game is locked. Setting up without starting a game (Retry Windows components, an installer, the wizard install) is not busy in this sense; it has its own "already being set up" answer (`PC_BUSY`). | [play-lock](./spec/play-lock.md) (Words, REQ-LOCK-03) |
| cabextract | A small free program (GPL-2.0-or-later) that unpacks Microsoft `.cab` archives; winetricks needs it for `corefonts` and `vcrun2015`. When the Mac has none, the app fetches a pinned copy into its app tools folder and checks its SHA-256 before use. | [base-runtimes-retry](./spec/base-runtimes-retry.md) (Words, REQ-BASE-07, 09, 11) |
| Cheats | Cheat codes kept per game and included in a backup. | [USAGE](../09-user-guide/USAGE.md) (Backup) |
| cnc-ddraw | An open-source replacement for DirectDraw, fetched when a game is set up, that gives DirectDraw games an ordinary window with the Mac's title bar (`window: frame`). | [USAGE](../09-user-guide/USAGE.md) (PC games) |
| Coin | The arcade credit. Neo Geo and MAME games ignore Start until a coin is in (the Select button); the setting "Insert a coin when Start is pressed" does it for the person. System flag `coin_op` (code). | [USAGE](../09-user-guide/USAGE.md) (Arcade coins) |
| Collection | A name the person gives to a group of games (`tags` in `GameMeta`); listed in the sidebar and used as a filter. | [USAGE](../09-user-guide/USAGE.md) (Official names and collections) |
| Core (libretro core) | A third-party emulator library, loaded at run time, that runs one or more systems (for example `snes9x`). Downloaded the first time a game needs it. Not to be confused with the crate `vuretro-core` (section 6). | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md), [USAGE](../09-user-guide/USAGE.md) |
| Core option | A setting that a core announces for itself (for example Neo Geo mode); kept in `config/<core>.cfg`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Core options) |
| Cores & BIOS | The screen that lists each system's state (Ready, BIOS missing, Core missing, Off), installs cores, imports BIOS and switches a system on or off. | [USAGE](../09-user-guide/USAGE.md) |
| Cover | The picture shown for a game in the library: art the person chose or downloaded, or a preview. Art is opt-in (`fetch_art`). For PC tiles see "Tile art". | [USAGE](../09-user-guide/USAGE.md) (Play), [pc-tile-art](./spec/pc-tile-art.md) |
| CRT look, LCD look | A picture look: dark scanlines (CRT, for TV and arcade systems) or a pixel grid (LCD, for handhelds); the registry has a recommended `look` per system. | [USAGE](../09-user-guide/USAGE.md), [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (CRT and LCD looks on the GPU) |
| D3DMetal | Apple's Direct3D translation layer (Game Porting Toolkit). Never fetched or shipped; the person imports their own copy; Apple chips only. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Renderers) |
| DAT file | A No-Intro or Redump XML list; vuretro hashes games against it (CRC32) to show official names and mark duplicates. Not included. | [USAGE](../09-user-guide/USAGE.md) |
| Data directory | The one folder where vuretro keeps everything (`roms/`, `system/`, `saves/`, `covers/`, `config/`, `logs/`, `native/`); depends on the operating system. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Data directory), [USAGE](../09-user-guide/USAGE.md) |
| Dependency (Windows game) | A thing a game needs besides Wine, installed once into its prefix by `winetricks`. A closed list of four in the wizard: `vcrun2015`, `directx9`, `openal`, `lavfilters` (`DEPENDENCIES`, code). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Disc image | A copy of a game disc (`.iso`, `.cue` with `.bin`, `.chd`, `.m3u`). For Windows games only `.iso` is taken. | [USAGE](../09-user-guide/USAGE.md), [wiz-archive](./spec/wiz-archive.md) |
| Disc protection | Signs that a game checks its original disc (SafeDisc, SecuROM, StarForce). vuretro only reports it; it never bypasses it and never offers a crack. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Safety) |
| Dock values | The two per-program Wine settings (`ShowInDock` and `ShowTrayIcon`, both `n`, for `steam.exe`) that vuretro writes into the Steam prefix only, before every cold start of Steam; read only by the patched build, ignored by the stock engine. Specified in a draft spec; build in progress, not merged (STEAM-TRAY-1). | [steam-engine-patch](./spec/steam-engine-patch.md) (Words, REQ-STEAMPATCH-06) |
| DXMT | A renderer that draws Direct3D 10/11 over Metal. Apple chips, macOS 14 or later; needs an engine whose Wine exports what DXMT calls. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Renderers) |
| DXVK | A renderer that draws Direct3D over Vulkan (MoltenVK on a Mac). `dxvk` is for Direct3D 10/11; `dxvk9` for Direct3D 9. It cannot draw 10/11 on a Mac (no geometry shaders). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Renderers) |
| Ended by itself | A game's process ended and the person did not ask it to stop (no Stop, no stop keys, no Quit of the app). | [pc-quickexit](./spec/pc-quickexit.md) (Words) |
| Engine | For Windows games: a build of Wine, with its libraries, that runs a game. One the app provides or one the person adds; chosen per game in the profile (`PcEngine`, code). Not a game engine. The default, `default` (used when the profile names no engine): the Wine the app fetches, Wine Staging 11.21 from Gcenx, or a Wine already on the Mac, which is then used instead. Sikarugir's Wine 10.0, `sikarugir-10.0`, is fetched when a game needs it: a game whose profile asks for DXMT and names no engine (at Play; the wizard install itself runs on the default), and Steam, which always uses it whatever the default (REQ-STEAM-04). A named engine always wins. Source: the TA's ruling read from the code (Q-10 answered). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (What was built), [steam](./spec/steam.md) section 4, [TA ruling DOCREF-ENGINE-FACTS-1](../02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md) section 1 |
| Event (runner event) | One JSON line the runner writes: `ready`, `state`, `screenshot`, `progress`, `error`, `exit`. Defined once in `vuretro_core::protocol`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Runner reports) |
| Favorite | A flag on a game (`GameMeta.favorite`); the Library has a Favorites view. | [USAGE](../09-user-guide/USAGE.md) |
| Fix (game fix) | A known setting of one Windows game, written once into an `.ini`-like file the game keeps in the Windows user's Documents, to stop stutter under Rosetta. The list is `game_fixes.json`; a game not on it is left alone. Applied to Windows games of the library and the wizard (one prefix each), when the app runs translated by Rosetta; not to Steam games or native macOS games (and not on a Windows host). "The app runs translated" is read from vuretro's own process, not the game's Wine; whether that is right is the open defect DEF-014. Also `game_windows.json` lists games that want their own window. Source: the TA's ruling read from the code (Q-11 answered); REQ-STEAM-21 (fixes for Steam games) is not built. | `Fix` in `crates/library/src/adapters/game_fixes.rs`, [TA ruling DOCREF-ENGINE-FACTS-1](../02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md) section 2 |
| Front app | The macOS app that has the keyboard and is in front. On macOS 14 and later, switching it is cooperative: an app asks, and the app in front yields. | [keyfocus](./spec/keyfocus.md) (section 1, RULE-WINE-57) |
| Game window | The window of the runner that shows a running console game (OpenGL, or the basic minifb window). For a Windows game, the window Wine makes. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md), [pc-game-window](./spec/pc-game-window.md) |
| Generated tile art | The tile vuretro draws for a PC game that has no usable exe icon: system colour, title or initials, a gradient taken from the title. Same title, same art. | [pc-tile-art](./spec/pc-tile-art.md) |
| Hardware rendering, 3D system | A core that draws with OpenGL on the graphics card instead of handing over pixels (N64, PSP, GameCube, PS2, 3DS). These systems are off until the person turns them on after a check of the computer (`hardware` in the registry). | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md), [USAGE](../09-user-guide/USAGE.md) |
| Helper program | A program in a game's files that is not the game: an uninstaller, setup, redistributable, crash handler. Never picked as the game and never run from an archive. | [wiz-archive](./spec/wiz-archive.md) (RULE-WIZA-04, 05) |
| Hero | The large picture of the focused game on the Home screen. | [ui-09-home](./spec/ui-09-home.md) |
| Home | The full-window, gamepad-friendly screen vuretro opens on: one row of tiles, a hero and a big Play Game (or Resume) button. The Library is reached from it with `Esc`. | [ui-09-home](./spec/ui-09-home.md), [USAGE](../09-user-guide/USAGE.md) |
| Host access | A profile choice (`host_access`, default off): whether a Windows game sees the person's files through `Z:` and the user folders. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (What was built, Safety) |
| Import | Copying a game file or folder into vuretro's own library (the original is never changed). Contrast "Link". | [USAGE](../09-user-guide/USAGE.md) (Add games) |
| Installer (Windows) | A `setup.exe` or `.msi` that installs a Windows game. Kinds detected by signature, not by running: `setupfactory`, `installshield`, `inno`, `nsis`, `msi`, `unknown`; each has a silent-run rule. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Installers) |
| Known cause (quick exit) | A cause of a quick exit the app can name from evidence of that launch: `OnlineFix.dll` or `OnlineFix.ini` next to the program (the copy needs the Windows Steam client running), or the `[S_API FAIL]` marker in the log, which appears only on a diagnostic run. Otherwise the message says "no known cause" and does not guess. | [pc-quickexit](./spec/pc-quickexit.md) (Words, REQ-QEXIT-04, 05) |
| Launcher (port) | The port through which the core starts a game process (`Launcher`, `GameProcess`, code); implemented by `ProcessLauncher`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| libretro | The interface between a frontend (vuretro) and an emulator core. vuretro's `libretro-sys` crate holds only the parts it uses. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Crates) |
| Library | Three meanings: the person's collection of games; the Library screen (sidebar, grid or list); the crate `vuretro-library` (adapters, scanning, BIOS, import). See section 6. | [USAGE](../09-user-guide/USAGE.md), [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| Library entry | Not a code type. This page uses it for one game as the library lists it: a file on disk (`GameEntry`, code) plus what is remembered about it (`GameMeta`, code), shown to the UI as `GameView`. Native games are listed apart. See section 6. | `crates/core/src/model.rs` |
| Link (ROM folder) | Reading a folder of games in place, without copying (`rom_dir`). Linked games cannot be removed from vuretro. | [USAGE](../09-user-guide/USAGE.md) |
| Locked (control) | A control that would start another game while one is busy: it stays visible at its place, cannot start a game, and says why ("A is open", or "Starting A…"). How it looks is the Designer's. | [play-lock](./spec/play-lock.md) (Words, REQ-LOCK-01, 11) |
| Macro | One key or pad button that does more than one thing: a Combo, a Turbo or a Sequence; global or per game. A "Move" turns fighting-game notation into a sequence. | [USAGE](../09-user-guide/USAGE.md) (Macros), [MACROS](../09-user-guide/MACROS.md) |
| Main exe, program | The Windows program that Play starts for a game (`program` in the profile, a path on `C:`). | [pc-tile-art](./spec/pc-tile-art.md) (RULE-PCART-05, a hypothesis there) |
| Mark | A word kept in a game's `ready` file saying a step was done once (for example `rev-1`, `winetricks:vcrun2015`, `nobase`, a fix id), so it is not repeated. Since BASE-RETRY a mark can also record a failure (see "Recorded failure"); its exact form is in the data dictionary (TA). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (What vuretro has today), [base-runtimes-retry](./spec/base-runtimes-retry.md) (Words) |
| Native game | A game that is a program of its own, started as it is, with no core and no ROM (for example the Road Rash port); it keeps its own saves and controls. Listed in Settings as `native_games`. Not to be confused with the `native/` folder of the data directory, which also holds Windows games. | [USAGE](../09-user-guide/USAGE.md), [ADR-002](../02-architecture/adr/ADR-002-native-games-on-home.md) |
| Netplay, room | Planned playing together over a network by rollback (GGPO style); a room is 2 to 4 machines in one game. Plan only, no code yet. | [NETPLAY](../09-user-guide/NETPLAY.md) |
| Open (game), the open game | A game window or process started by vuretro is running (libretro, Windows, Steam, native or the demo). Only one game is open at a time. Steam running with no game is not an open game. | [play-lock](./spec/play-lock.md) (Words, REQ-LOCK-02), REQ-STEAM-17 |
| Open Steam | The action that starts Steam, or brings its window forward if it runs, without UI automation; the store, installs, updates, uninstalls and the account are handled in Steam's window. | [steam](./spec/steam.md) (REQ-STEAM-14) |
| Override (DLL) | An entry for `WINEDLLOVERRIDES` (for example `quartz=n,b`) that makes Wine use a library the game brings. A second, unrelated use: `config/overrides.json` holds per-system and per-game settings. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md), [USAGE](../09-user-guide/USAGE.md) |
| Patch (IPS, UPS, BPS) | A small file for a translation or ROM hack; applying it adds a patched copy beside the game and never changes the original. | [USAGE](../09-user-guide/USAGE.md) |
| Patched build (`winemac.so`) | Wine's macOS driver `winemac.so`, built by the project from the Wine 10.0 source plus a small vuretro patch (one Dock icon for Steam, no Steam menu-bar item), paired with one stock-engine pin and checked by SHA-256; built into the macOS app (decision D-QA). LGPL: its source and patch are published with it. Not the same as a ROM patch. Specified in a draft spec; build in progress, not merged (STEAM-TRAY-1). | [steam-engine-patch](./spec/steam-engine-patch.md) (Words, REQ-STEAMPATCH-13, 18) |
| `.pcgame` | A small JSON file `{ "id": "<id>" }` in the `pc` folder that stands for an installed Windows game in the library; the system `windows` accepts it as an extension. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (The library entry of an installed game) |
| PC (Windows) system | The registry system with id `windows`, runtime `wine`, folders `pc`, `windows`, `pc-games`, `windows-games`; extensions `iso`, `zip`, `7z`, `pcgame`. | `crates/core/data/systems.json`, [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Playing banner | The note that shows while a game is open: "Playing <title>" and, on its second line, only the stop keys ("⌘⌥Q stops it from anywhere" on macOS). Off Home, and on Home when the open game has no tile, it carries the view's one Stop button. | [play-lock](./spec/play-lock.md) (REQ-LOCK-05, 13) |
| Port (architecture) | A trait in `ports.rs` (`Store`, `Catalog`, `Locator`, `Launcher`, `NativeInstaller`, `Archive`, `Machine`, `ArtSource`, `CoreInstaller`) through which the core reaches the outside; tests use in-memory fakes. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Layers) |
| Prefix | A game's own Windows: the folder Wine keeps its registry, drives and installed files in, at `native/pc/<id>/prefix`. It also holds the game's saves, so removing the game deletes them. It keeps settings apart; it is not a sandbox. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md), [pc-game-removal](./spec/pc-game-removal.md) |
| Preview | A cover picture the app makes by running a game for a short while in the background, only for games on screen that have no picture. | [USAGE](../09-user-guide/USAGE.md) (Play) |
| Profile (PC profile) | The record of what the person chose for one Windows game: `profile.json` in the game's folder (`PcProfile`, code), layered over a recipe (recipe, then profile; a profile value wins). `ready` records what was done; the profile records what was chosen. Not the same as a macro profile (section 6). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (One record per game) |
| Quick exit | A PC game (Windows through Wine) that ended by itself with a run time under 15 s (strict, fixed in code). The app then shows one plain message with the log path, and a cause when one is known. | [pc-quickexit](./spec/pc-quickexit.md) (Words, REQ-QEXIT-01) |
| Rar feature | The Cargo feature `rar` is the single switch for rar support. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Archives in the PC wizard) |
| Ready (Steam) | Steam is running, logged in and able to start a game. How the app tells, without reading credentials, is the TA's (steam spec Q-14). Not the same as the "Ready" state of a system on Cores & BIOS (section 6). | [steam](./spec/steam.md) (Words, REQ-STEAM-09) |
| Recipe | An entry of `crates/library/data/pc_games.json` that says how to recognise a known Windows game's disc and what it needs (stubs, registry, winetricks, overrides, window, renderer, env...). A disc no recipe knows is tried as it is. Adding a game needs no code. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (What vuretro has today), `crates/library/src/adapters/pc_recipes.rs` |
| Recipe revision | A number in a recipe that changes when what is done to a game changes, so older set-ups are redone where it matters. | `Recipe.revision` (code) |
| Recorded failure | A mark in a game's `ready` file saying a base verb was tried and failed, so the next start does not run it again; cleared by "Retry Windows components" or, once, by an engine change. | [base-runtimes-retry](./spec/base-runtimes-retry.md) (Words, REQ-BASE-01, 03) |
| Remove Steam | One action that asks first (space freed; every game installed through Steam in vuretro is deleted too), then stops Steam and removes the whole Steam setup, login token included; play-time records stay. | [steam](./spec/steam.md) (REQ-STEAM-25) |
| Renderer | What draws Direct3D for a Windows game: `wined3d` (Wine's own, over OpenGL), `dxvk`, `dxvk9`, `dxmt` or `d3dmetal`. The app suggests one for the computer; the person may change it. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Renderers) |
| Retry Windows components | The item in a game's menu that clears the recorded failure of the base step and runs it again; before it runs, only that game's wineserver is stopped and only the retried verb's download cache is cleared. | [base-runtimes-retry](./spec/base-runtimes-retry.md) (REQ-BASE-03) |
| ROM | A game file of a cartridge or disc system. Never shipped; the person brings their own. | [USAGE](../09-user-guide/USAGE.md) |
| Rosetta | Apple's translation layer. Wine games on Apple Silicon need Rosetta 2; the process may run translated. | [USAGE](../09-user-guide/USAGE.md), [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Run time | For a PC game: the seconds from the start of the game's process (after the setup card ends) to the moment the app sees it ended; setup time is not part of it. | [pc-quickexit](./spec/pc-quickexit.md) (Words) |
| Runner | The separate process `vuretro-runner` that runs one game (core loading, window, audio, pads). If a core crashes, only the game is lost. It reports to the app by events. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Overview) |
| Runtime (system) | What runs a system when it is not a libretro core; today only `wine`. | `System.runtime` (code) |
| Save RAM | A game's battery save, `<rom>.srm`, written every 30 seconds and on exit. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (How a game runs) |
| Save state, slot | A snapshot of a running game (`<rom>.stateN`); numbered slots, shown with a thumbnail. A state belongs to the core that made it. Console games only. | [USAGE](../09-user-guide/USAGE.md) |
| Scale2x | A "smooth pixels" picture filter on the processor (also whole-number scaling and bilinear). | [USAGE](../09-user-guide/USAGE.md) |
| Settings scope | The three levels of game settings and key bindings: the game, then its system, then All games; the first that is set wins. | [USAGE](../09-user-guide/USAGE.md) (Settings and controls per system) |
| Shelf | The one horizontal row of tiles on Home. | [ui-09-home](./spec/ui-09-home.md) |
| Staging | The hidden working folder `native/pc/.arc-<job>/` (with `marker.json` and `content/`) where an archive is unpacked, on the same volume as the games so that placing a game is a rename. Leftovers are swept at start-up. Also `.iso-<id>` and `.del-<job>`. | [ADR-004](../02-architecture/adr/ADR-004-archive-job-and-staging.md), [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| Starting | Play was pressed and the answer has not come yet (core download, Windows setup card, "Starting", or waiting for Steam to be Ready). A starting game counts as busy and has no Stop; there is no cancel of a start. | [play-lock](./spec/play-lock.md) (Words, REQ-LOCK-03), REQ-STEAM-15 |
| Steam | Valve's Windows Steam client (`steam.exe` and its helpers), run under Wine by vuretro on macOS only. Not Steam for Mac, which vuretro never reads, writes or starts. Started when needed, kept in the background while vuretro is open, closed when vuretro quits. | [steam](./spec/steam.md) (Words, REQ-STEAM-01, 11, 26) |
| Steam engine copy | A vuretro-made copy of the stock engine in which only `winemac.so` is replaced by the patched build; used by vuretro's Steam only, made by itself (a clone, or no copy at all), never listed as an engine. The stored engine name of the Steam setup stays `sikarugir-10.0`. When it cannot be used, Steam runs on the stock engine. Specified in a draft spec; build in progress, not merged (STEAM-TRAY-1). | [steam-engine-patch](./spec/steam-engine-patch.md) (Words, REQ-STEAMPATCH-08, 09, 10) |
| Steam game | A game installed by Steam into the Steam setup, identified by its Steam app ID; listed under the Windows (PC) games with its Steam title, and started through Steam. | [steam](./spec/steam.md) (Words, REQ-STEAM-12, 15) |
| Steam prefix | vuretro's Wine prefix for Steam, part of the Steam setup; Steam games are installed and run in it. The only prefix the Dock values are written into. | [steam-engine-patch](./spec/steam-engine-patch.md) (Words), [steam](./spec/steam.md) (REQ-STEAM-04) |
| Steam setup | Everything vuretro creates to run Steam: the Wine prefix Steam is installed in (reports Windows 10, runs on Sikarugir 10.0), the client files Valve's installer and updater put there, and the games Steam installs into its own library folder in that prefix. One shared setup per Mac user, inside vuretro's data folder; where exactly is the TA's. | [steam](./spec/steam.md) (Words, REQ-STEAM-04, 10, 11) |
| Stock engine | The pinned Sikarugir 10.0 engine (`sikarugir-10.0`) as vuretro downloads it, unchanged. Regular PC games that use Sikarugir run on it; vuretro never writes into it. Contrast "Steam engine copy". | [steam-engine-patch](./spec/steam-engine-patch.md) (Words, REQ-STEAMPATCH-07) |
| Stop game | On Home, the pill of the open game: it reads "Stop game" and opens a confirm ("Stop A?", "Keep playing" / "Stop game") before stopping. Elsewhere Stop is the Playing banner's button, with no confirm; the stop keys stop at once everywhere. | [play-lock](./spec/play-lock.md) (REQ-LOCK-05, 11) |
| Stub | In a recipe, a stand-in file for a driver (for example `aweman32`, answering that there is no Sound Blaster AWE32 card). | `Stub` (code) |
| System | A game platform known to vuretro (id, name, default core and alternatives, extensions, folders, BIOS, look, hardware flag, runtime); data in `systems.json`. A system can be switched off. | [USAGE](../09-user-guide/USAGE.md), `crates/core/src/registry.rs` |
| Tauri | The desktop shell framework of the app (`src-tauri/`); its commands are thin glue over `App`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| Tile | A game's square picture on the Home shelf (the Library calls its own item a card). | [ui-09-home](./spec/ui-09-home.md), [pc-tile-art](./spec/pc-tile-art.md) |
| Tile art | The picture a PC game's tile shows when there is no manual cover: the exe icon, else generated tile art. Order: manual cover, exe icon, generated art. | [pc-tile-art](./spec/pc-tile-art.md) |
| Torrent download | A planned feature (not built; the engine ADR-003 is only Proposed), meant to be hidden until switched on, that would download from a magnet link or `.torrent` file and offers the result to import or to the wizard; vuretro ships no content or source list. | [torrent-download](./spec/torrent-download.md) |
| Trial (engine patch) | The run of ADR-012's exit criteria on the stakeholder's Mac, with the Steam engine copy: the team runs the commands, the stakeholder does the clicks and looks. Not a test of the app build. | [steam-engine-patch](./spec/steam-engine-patch.md) (Words, section 6.2) |
| Use case | One thing the core can do (import, remove, favorites, launch, covers), a method of `service::App`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| Window mode | How a Windows game's window is made: `frame` (own window with the Mac title bar, cnc-ddraw), `desktop` (Wine virtual desktop) or `zoom` (as big as the screen). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Windows version | The version of Windows that Wine reports to a game (for example `winxp`, `win10`); a profile choice. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Wine | The compatibility layer that runs Windows programs on macOS and Linux. Not a sandbox. On Windows vuretro does not use it. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| winetricks | A script that installs Windows libraries (verbs such as `vcrun2015`) into a prefix; the one on the computer is used. base-runtimes-retry says the app keeps winetricks in its own app tools folder; which is current is not settled here (Q-12). | [USAGE](../09-user-guide/USAGE.md) (PC games), [base-runtimes-retry](./spec/base-runtimes-retry.md) (Words) |
| Wizard (PC install wizard) | The step-by-step screen that adds a Windows game from an installer, a disc image or an archive, with the settings the game needs, then lists it in the library. Steps: Introduction, Agreement, Advanced, Requirements, Destination, Install and Configure, Summary. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (The wizard), [wiz-archive](./spec/wiz-archive.md) |
| Yield (activation) | On macOS 14 and later, the cooperative call by which the front app lets another app come to the front. When vuretro is in front and a Windows game is about to appear, vuretro yields to Wine (every Wine process is the app `org.winehq.wine`), so the game gets the keyboard without a click. Not UI automation. | [keyfocus](./spec/keyfocus.md) (REQ-KEYFOCUS-01..03, 06; RULE-KF-01); CD-035 |
| `Z:` drive | Wine's mapping of `/` into a game's Windows. Removed from a new prefix unless host access is on. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Safety) |

## 5. Domain model

### 5.1 Main concepts and their relations
Two relationship diagrams, split so that each stays readable (entity names are concepts, not code types; the code type is named in the glossary). Read a relation from the first entity to the second; the figures at the ends are the counts (`1`, `0..1`, `0..*`). Colour and shape: dark = a concept of vuretro, cylinder = data that is stored, green with a bar = third-party or downloaded.

![A System groups library entries, runs on an optional Core and may need BIOS files. A library entry is remembered by one GameMeta, shows one Cover, has save slots and can belong to collections. A native game also shows a cover. A settings scope (all games, one system or one game) applies to library entries.](../assets/diagrams/er-domain-console.svg)

*Figure 5.1a, the console side of the domain model. Source: `docs/assets/diagrams/er-domain-console.mjs`.*

![A library entry of a Windows game has one PC game folder. The folder holds a Wine prefix, has an optional PC profile of chosen settings, may match a known recipe, and gets fixes by program name. The profile uses an optional engine and renderer and needs dependencies. The folder may be made from an installer, which may come in an archive.](../assets/diagrams/er-domain-windows.svg)

*Figure 5.1b, the Windows side of the domain model (LIBRARY_ENTRY is the same concept as in 5.1a). Source: `docs/assets/diagrams/er-domain-windows.mjs`.*

Reading notes:
- `CORE` is optional for a system because the Windows system runs on Wine, not on a core (`runtime: wine`).
- `SAVE_SLOT` exists for console games only. Windows and native games have none (their saves live in the prefix or in the program).
- `COVER` for a PC game follows the order manual cover, exe icon, generated art.
- A Windows game's recipe is optional: a disc or installer that no recipe knows is tried as it is, and the profile holds the person's choices.
- A native game is its own list (`native_games` in the settings), shown beside library entries on Home (ADR-002) but not a library entry.
- `SETTINGS_SCOPE` is All games, one system or one game; the nearest one wins.

### 5.2 From import to play: a console game
![A person drops a file or folder, or links a ROM folder. The app detects the system by folder name, then by a one-system extension; an archive with no folder makes the person select the system first. The entry joins the library with its game record. BIOS files found among the files are installed, and a cover is chosen, downloaded or previewed. The next picture starts at Play.](../assets/diagrams/glossary-console-add.svg)

*Part 1 of 2. Source: `docs/assets/diagrams/glossary-console-add.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

![The person presses Play. If something blocks the game (BIOS missing, core missing, system off) the reason is shown and Play stays locked; if only the core is missing it is downloaded and the game continues. Otherwise the app starts the runner as a separate process, the runner loads the core, the game and the save RAM, reports ready and then progress every 30 seconds, and on exit the play time and last played are saved.](../assets/diagrams/glossary-console-play.svg)

*Part 2 of 2. Source: `docs/assets/diagrams/glossary-console-play.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

### 5.3 From import to play: a Windows game
![In the wizard the person chooses an installer, a disc image or an archive. For an archive the app reads the file list, checks free space, unpacks into staging and classifies the content; otherwise it detects the installer kind by signature. Then come the agreement, asked once per computer, and the Advanced step with Windows version, window mode, renderer, dependencies and engine. The next picture starts with the first fetch of Wine.](../assets/diagrams/glossary-windows-prepare.svg)

*Part 1 of 2. Source: `docs/assets/diagrams/glossary-windows-prepare.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

![On first use the app fetches Wine and makes a prefix. It runs the installer, silent if its kind allows, or copies the game folder; picks the program Play starts and reads it for disc-protection signs; and writes the profile, the ready file and the game entry. The game is then in the library with an exe icon or generated art. When the person presses Play, Wine starts the program with the chosen engine and renderer, known fixes are applied once, and play time is the process lifetime, approximate.](../assets/diagrams/glossary-windows-install-play.svg)

*Part 2 of 2. Source: `docs/assets/diagrams/glossary-windows-install-play.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*
A disc image put in the `pc` folder skips the wizard: the first Play sets the game up from the disc (using its recipe, if one matches) and later Plays start it at once.

### 5.4 The Steam setup (added 2026-12-23)
Written as a table, not yet drawn (Q-13). Concepts, not code types. Source: [steam](./spec/steam.md) sections 3, 5 and 9; the exact storage is the TA's (steam spec Q-09, Q-13).

| From | Relation | To | Count | Source |
|---|---|---|---|---|
| Mac user | has | Steam setup | 0..1 (one shared setup, D-Q01) | REQ-STEAM-10 |
| Steam setup | holds | Wine prefix (reports Windows 10) | 1 | REQ-STEAM-04 |
| Steam setup | runs on | Engine (Sikarugir 10.0, whatever the default engine) | 1 | REQ-STEAM-04 |
| Steam setup | holds | Steam client files (installed by Valve's installer, updated by Steam) | 1 | REQ-STEAM-02, 22 |
| Steam setup | holds, in Steam's library folder | Steam game | 0..* | Words; REQ-STEAM-12 |
| Steam game | is identified by | Steam app ID | 1 | Words |
| Steam game | is listed as | Library entry under PC (Windows), with its Steam title | 0..1 (not while partly installed; Steam tools never) | REQ-STEAM-12 |
| Steam game | keeps | Play time (stays after uninstall or Remove Steam) | 1 | REQ-STEAM-13, 25 |
| Steam setup | is separate from | Steam for Mac and its folder | never touched | REQ-STEAM-11 |

Reading notes:
- A Steam game lives in the Steam setup's prefix, where Steam installs it (steam spec Words), not in a game folder `native/pc/<id>/` of its own (steam spec section 9, point 2). That a game needing Steam must run in the same prefix as the running client is RULE-WINE-14 of the steam spec, a hypothesis there. How the library, covers and play time key a Steam game (by app ID rather than by path) is the TA's (steam spec section 9, point 3).
- Removing a Steam game is Steam's own uninstall; vuretro deletes nothing (REQ-STEAM-13). Remove Steam deletes the whole setup, its games included (REQ-STEAM-25).
- The draft spec [steam-engine-patch](./spec/steam-engine-patch.md) (build in progress, not merged) runs the Steam setup on the Steam engine copy rather than on the stock engine itself; the stored engine name stays `sikarugir-10.0`, so the "runs on" row above does not change (REQ-STEAMPATCH-09). Remove Steam then also removes the copy (REQ-STEAMPATCH-16).

States of Steam, as the steam spec names them (the spec has no state diagram; names beyond "Ready" are descriptive):
| State | Meaning | Source |
|---|---|---|
| Not set up | No Steam setup exists; the person sees one entry point only | REQ-STEAM-04; steam spec Q-18 |
| Setting up | "Set up Steam" is running; a second one is refused | REQ-STEAM-06 |
| Set up, not running | The setup exists; Steam is started only when needed (Play, Open Steam, Remove on a Steam game) | REQ-STEAM-26 |
| Running, not Ready | Steam runs but is not signed in, or is still starting | REQ-STEAM-15 |
| Ready | Running, logged in, able to start a game | Words; REQ-STEAM-09 |
Steam running in any state is not an open game (REQ-STEAM-17); it is closed when vuretro quits (REQ-STEAM-26).

### 5.5 The playing state of the app (added 2026-12-23)
One game at a time, for every kind of game (DR-LOCK-02). Source: [play-lock](./spec/play-lock.md) Words and REQ-LOCK-03, 06; [pc-quickexit](./spec/pc-quickexit.md) REQ-QEXIT-01; [steam](./spec/steam.md) REQ-STEAM-15, 17.

| From | Event | To | Notes |
|---|---|---|---|
| Idle (no game open) | Play pressed | Starting | Busy from the press; other games locked (REQ-LOCK-03) |
| Starting | The game's process runs (for Steam: the game, not Steam) | Open | No gap in the lock (REQ-LOCK-03, 11) |
| Starting | The launch fails, or Steam is not Ready in time | Idle | Lock lifts; the failure is shown (REQ-LOCK-06, REQ-STEAM-15) |
| Open | The game ends: closed, crashed, Stop, stop keys, or ended by itself (`game-exited`) | Idle | Lock lifts within 250 ms (REQ-LOCK-06) |
| Open | A PC game ended by itself with a run time under 15 s | Idle | Same as above, plus the quick-exit message (REQ-QEXIT-01, 07) |
Busy = Starting or Open. A Windows set-up that starts no game (Retry Windows components, an installer, the wizard install) is not part of this state (REQ-LOCK-03).

## 6. Words used in more than one way
| Word | Meanings found | Needs |
|---|---|---|
| core | libretro core (emulator); crate `vuretro-core` (domain, use cases, ports) | the reader to check the context; see Q-03 |
| profile | PC profile (`profile.json`); macro profiles per character in the macro guide; controls profiles | see Q-02 |
| library | collection of games; Library screen; crate `vuretro-library` | see Q-01 |
| app | the whole product; the Tauri shell; the `App` use-case type | see Q-03 |
| native | native game (own program); `native/` data folder; "native port" | see Q-04 |
| engine | Wine build for Windows games; never a game engine | none |
| cover, art, preview, tile art, thumbnail | pictures of a game at different layers (see the entries) | see Q-05 |
| Ready | a system's state on Cores & BIOS; Steam running and logged in ("Ready (Steam)") | always qualified when Steam is meant |
| busy | play-lock's "busy" (a game open or starting); `PC_BUSY`, the answer when a Windows game is already being set up | none; play-lock keeps them apart (REQ-LOCK-03) |
| setup, set up | the Steam setup (the whole Steam prefix and client); the setup card of a Windows game's first launch; the PC wizard install | the reader checks the context |
| open | the open game (running); "Open Steam" (start or bring Steam forward) | none |

## 7. Open questions for the PM
| ID | Question | Why it matters |
|---|---|---|
| Q-01 | Is "library entry" the project's own term for one game in the library, and which code type stands for it (`GameEntry`, `GameView`)? No document defines it. This page assumes the description in the glossary (hypothesis, source: documentation reading). | One agreed word for the concept the diagram calls LIBRARY_ENTRY. |
| Q-02 | Should the three uses of "profile" be renamed or always qualified (PC profile, macro profile, controls profile)? Decision for the stakeholder and TA, not the BA. | Avoids confusion in the SRS and the data dictionary (DOC-16 items). |
| Q-03 | Should "core" and "app" be written in full ("libretro core", "vuretro-core crate", "Tauri shell") in new documents? | Same. |
| Q-04 | Should `native/` (the data folder that also holds Windows games) and "native game" (a program of its own) be told apart in the user guide? | Source of confusion for new readers. |
| Q-05 | Is there an official order or naming for pictures (cover, preview, tile art, thumbnail)? Only the PC tile spec fixes an order. | UI spec and glossary. |
| Q-06 | USAGE says save states are `<game>.state1` to `.state4` in one place; ARCHITECTURE says `.state1` to `.state10`, and the game window says 10 slots. Which is current? Code observation (Tester): `SAVE_SLOTS = 10`, so 10 is what the app does; USAGE saying 4 is a documentation defect (backlog DOC-16-Q67). The user confirms the intended count. **Resolved 2026-12-15 (user decision): 10 slots; USAGE.md was corrected.** | Data dictionary and user guide. |
| Q-07 | USAGE says "Insert a coin when Start is pressed" is off by default (Settings text, Arcade coins) and also on by default (Neo Geo section). Which is current? (Observed conflict.) **Resolved 2026-12-15 (user decision): insert-coin is off by default; USAGE.md was corrected.** | User guide; defaults are a stakeholder matter. |
| Q-08 | Terms the BA did not research in depth because they are not in the sources read: cheats (stored where, how used), macro profiles, ScreenScraper account use, Scale2x vs bilinear details. Should the domain expert add them? | Completeness of the glossary. |
| Q-09 | Wine, macOS and game rules in this page (renderer limits on Apple chips, Rosetta, D3DMetal import, zoom permission) are copied from PC-INSTALL and USAGE; the domain expert did not re-check them for this page. Ask the domain expert through the PM? | Marked here as documentation, not confirmed. |
| Q-10 | Which engine is the app's default today: Sikarugir Wine 10.0 (this page, PC-INSTALL) or Wine Staging 11.21 (steam spec section 4)? Not decided here; the TA reads it from the code (DOCREF-ENGINE-FACTS-1 (a)); if it is a choice, it is the stakeholder's. Same as SRS OQ-10. **Answered 2026-12-23 (a fact read from the code, no stakeholder decision needed)** by the [TA ruling](../02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md) section 1: the default is Wine Staging 11.21 from Gcenx, or a Wine already on the Mac; Sikarugir 10.0 only for a DXMT-profile game with no engine at Play, and for Steam. Applied to "Engine" and UC-13 (DOCREF-SRS-2). | "Engine" entry; UC-13. |
| Q-11 | Which games does `game_fixes.json` apply to: Windows games (this page), native macOS games (pc-game-window REQ-WIN-12 note) or Wine games including Steam games (REQ-STEAM-21)? Not decided here (DOCREF-ENGINE-FACTS-1 (b)). Same as SRS OQ-11. **Answered 2026-12-23 (a fact read from the code)** by the [TA ruling](../02-architecture/reports/ta/2026-12-23-docref-engine-facts-1.md) section 2: Windows games of the library and the wizard, when the app runs translated; not Steam games, native macOS games or a Windows host. Applied to "Fix" and UC-13 (DOCREF-SRS-2). The Rosetta test itself is DEF-014. | "Fix" entry. |
| Q-12 | Is winetricks the one on the computer (USAGE) or the app's own copy in the app tools folder (base-runtimes-retry Words)? The TA confirms from the code; the user guide or this entry is then corrected. | "winetricks" entry; observation of the documents. |
| Q-13 | Sections 5.4 (Steam setup) and 5.5 (playing state) are tables. Should the Designer draw them in the style of figures 5.1a and 5.1b? A presentation choice. | Observation. |

## 8. What was not verified
- The diagrams are SVG files, rendered by the authors with headless Chrome. How GitHub displays them was not verified.
- Terms were taken from reading documents and code; no program was run. The code shape of a few terms (`PcEngine`, `PcProfile`, `Recipe`, `System`, `GameMeta`) was read, not exercised.
- Not every term in the code base is listed (for example internal archive types such as `Marker`, `Guard`, `ReportPolicy` are left to the data dictionary and design documents). The list covers terms a product reader meets.
- Links were written by hand; the Tester's round 3 (2026-12-15) found all 110 resolve. The links added on 2026-12-23 (DOCREF-SRS-1 and DOCREF-SRS-2) were not checked with `scripts/docs-linkcheck.mjs` by the BA (no command could be run); DOCREF-SRS-2 fixed the path the PM's run reported, by reading the checker's rules.
- The "Engine" and "Fix" corrections restate the TA's ruling; the BA did not read the code for them.
- The terms and sections 5.4 and 5.5 added on 2026-12-23 come only from the five specs and CD-027, CD-035; no code was read for them, and the state names of Steam other than "Ready" are descriptive, not the spec's or the code's.
- The terms of [steam-engine-patch](./spec/steam-engine-patch.md) (draft, on `main` since 0a05bdf) were taken from its section 3 "Words" and its requirements only; its build is in progress and not merged, so none of them describes the app on `main` yet.
- No reference source with a restricted licence was used; no clean-room entry is needed.
