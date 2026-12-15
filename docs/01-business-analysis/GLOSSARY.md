---
id: GLOSSARY
status: draft
date: 2026-12-15
author-role: ba
sources: docs/06-governance/decisions/CD-020.md (DOC-16.1); docs/02-architecture/ARCHITECTURE.md; docs/02-architecture/adr/ADR-002-native-games-on-home.md, docs/02-architecture/adr/ADR-004-archive-job-and-staging.md; docs/09-user-guide/USAGE.md, PC-INSTALL.md, NETPLAY.md; docs/01-business-analysis/spec/*.md (pc-tile-art, wiz-archive, ui-09-home, pc-game-removal, pc-game-window, torrent-download); code read-only: crates/core/src/{model,registry,pcprofile,ports,protocol}.rs, crates/library/src/adapters/{pc_recipes,game_fixes}.rs, crates/core/data/systems.json
links: docs/README.md, docs/04-wbs/backlog.md (DOC-16.1), docs/06-governance/decisions/CD-020.md
---
# vuretro glossary and domain model

Written to a tailored-light ISO/IEC/IEEE 29148 style (CD-020 Q2 = 1). Status: draft; only the stakeholder approves it. Everything here comes from the repository's documents and code, read only. Nothing was run. Where a word is unclear or used in two ways, it is listed in section 6 and not decided here.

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
| App | Two meanings: the whole product, and the Tauri shell (crate `vuretro-app`, `src-tauri/`). In the core, `App` (code) is the type that holds every use case. See section 6. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (The app) |
| Applies to | The box on Controls and on the Display, Gameplay and Sound tabs of Settings that chooses the scope being edited: All games, one system, or one game. | [USAGE](../09-user-guide/USAGE.md) (Settings and controls per system) |
| Archive | A `.zip`, `.7z` or `.rar` file. In the library import a disc inside it is unpacked for you; in the PC wizard it is unpacked into staging and classified. | [wiz-archive](./spec/wiz-archive.md), [USAGE](../09-user-guide/USAGE.md) |
| Archive job | The long, cancellable unpacking of an archive in the PC wizard, run in staging; one job at a time. | [ADR-004](../02-architecture/adr/ADR-004-archive-job-and-staging.md) |
| Backup | One `.zip` of the person's settings, favorites, collections, play time, controls, macros, cheats, core options, per-system and per-game choices and DAT files; saves and covers are optional; games, BIOS and cores are never in it. | [USAGE](../09-user-guide/USAGE.md) (Backup, restore and export) |
| BIOS | A system's firmware file that some cores need (for example `neogeo.zip`). The person imports it; vuretro identifies it by MD5 and installs it under the right name in `system/`. | [USAGE](../09-user-guide/USAGE.md) (Add BIOS files) |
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
| DXMT | A renderer that draws Direct3D 10/11 over Metal. Apple chips, macOS 14 or later; needs an engine whose Wine exports what DXMT calls. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Renderers) |
| DXVK | A renderer that draws Direct3D over Vulkan (MoltenVK on a Mac). `dxvk` is for Direct3D 10/11; `dxvk9` for Direct3D 9. It cannot draw 10/11 on a Mac (no geometry shaders). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Renderers) |
| Engine | For Windows games: a build of Wine, with its libraries, that runs a game. One the app fetches (`default`, Sikarugir's Wine 10.0) or one the person adds; chosen per game in the profile (`PcEngine`, code). Not a game engine. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (What was built) |
| Event (runner event) | One JSON line the runner writes: `ready`, `state`, `screenshot`, `progress`, `error`, `exit`. Defined once in `vuretro_core::protocol`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Runner reports) |
| Favorite | A flag on a game (`GameMeta.favorite`); the Library has a Favorites view. | [USAGE](../09-user-guide/USAGE.md) |
| Fix (game fix) | A known setting of one Windows game, written once into an `.ini`-like file the game keeps in the Windows user's Documents, to stop stutter under Rosetta. The list is `game_fixes.json`; a game not on it is left alone. Also `game_windows.json` lists games that want their own window. | `Fix` in `crates/library/src/adapters/game_fixes.rs` |
| Game window | The window of the runner that shows a running console game (OpenGL, or the basic minifb window). For a Windows game, the window Wine makes. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md), [pc-game-window](./spec/pc-game-window.md) |
| Generated tile art | The tile vuretro draws for a PC game that has no usable exe icon: system colour, title or initials, a gradient taken from the title. Same title, same art. | [pc-tile-art](./spec/pc-tile-art.md) |
| Hardware rendering, 3D system | A core that draws with OpenGL on the graphics card instead of handing over pixels (N64, PSP, GameCube, PS2, 3DS). These systems are off until the person turns them on after a check of the computer (`hardware` in the registry). | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md), [USAGE](../09-user-guide/USAGE.md) |
| Helper program | A program in a game's files that is not the game: an uninstaller, setup, redistributable, crash handler. Never picked as the game and never run from an archive. | [wiz-archive](./spec/wiz-archive.md) (RULE-WIZA-04, 05) |
| Hero | The large picture of the focused game on the Home screen. | [ui-09-home](./spec/ui-09-home.md) |
| Home | The full-window, gamepad-friendly screen vuretro opens on: one row of tiles, a hero and a big Play Game (or Resume) button. The Library is reached from it with `Esc`. | [ui-09-home](./spec/ui-09-home.md), [USAGE](../09-user-guide/USAGE.md) |
| Host access | A profile choice (`host_access`, default off): whether a Windows game sees the person's files through `Z:` and the user folders. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (What was built, Safety) |
| Import | Copying a game file or folder into vuretro's own library (the original is never changed). Contrast "Link". | [USAGE](../09-user-guide/USAGE.md) (Add games) |
| Installer (Windows) | A `setup.exe` or `.msi` that installs a Windows game. Kinds detected by signature, not by running: `setupfactory`, `installshield`, `inno`, `nsis`, `msi`, `unknown`; each has a silent-run rule. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Installers) |
| Launcher (port) | The port through which the core starts a game process (`Launcher`, `GameProcess`, code); implemented by `ProcessLauncher`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| libretro | The interface between a frontend (vuretro) and an emulator core. vuretro's `libretro-sys` crate holds only the parts it uses. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Crates) |
| Library | Three meanings: the person's collection of games; the Library screen (sidebar, grid or list); the crate `vuretro-library` (adapters, scanning, BIOS, import). See section 6. | [USAGE](../09-user-guide/USAGE.md), [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| Library entry | Not a code type. This page uses it for one game as the library lists it: a file on disk (`GameEntry`, code) plus what is remembered about it (`GameMeta`, code), shown to the UI as `GameView`. Native games are listed apart. See section 6. | `crates/core/src/model.rs` |
| Link (ROM folder) | Reading a folder of games in place, without copying (`rom_dir`). Linked games cannot be removed from vuretro. | [USAGE](../09-user-guide/USAGE.md) |
| Macro | One key or pad button that does more than one thing: a Combo, a Turbo or a Sequence; global or per game. A "Move" turns fighting-game notation into a sequence. | [USAGE](../09-user-guide/USAGE.md) (Macros), [MACROS](../09-user-guide/MACROS.md) |
| Main exe, program | The Windows program that Play starts for a game (`program` in the profile, a path on `C:`). | [pc-tile-art](./spec/pc-tile-art.md) (RULE-PCART-05, a hypothesis there) |
| Mark | A word kept in a game's `ready` file saying a step was done once (for example `rev-1`, `winetricks:vcrun2015`, `nobase`, a fix id), so it is not repeated. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (What vuretro has today) |
| Native game | A game that is a program of its own, started as it is, with no core and no ROM (for example the Road Rash port); it keeps its own saves and controls. Listed in Settings as `native_games`. Not to be confused with the `native/` folder of the data directory, which also holds Windows games. | [USAGE](../09-user-guide/USAGE.md), [ADR-002](../02-architecture/adr/ADR-002-native-games-on-home.md) |
| Netplay, room | Planned playing together over a network by rollback (GGPO style); a room is 2 to 4 machines in one game. Plan only, no code yet. | [NETPLAY](../09-user-guide/NETPLAY.md) |
| Override (DLL) | An entry for `WINEDLLOVERRIDES` (for example `quartz=n,b`) that makes Wine use a library the game brings. A second, unrelated use: `config/overrides.json` holds per-system and per-game settings. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md), [USAGE](../09-user-guide/USAGE.md) |
| Patch (IPS, UPS, BPS) | A small file for a translation or ROM hack; applying it adds a patched copy beside the game and never changes the original. | [USAGE](../09-user-guide/USAGE.md) |
| `.pcgame` | A small JSON file `{ "id": "<id>" }` in the `pc` folder that stands for an installed Windows game in the library; the system `windows` accepts it as an extension. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (The library entry of an installed game) |
| PC (Windows) system | The registry system with id `windows`, runtime `wine`, folders `pc`, `windows`, `pc-games`, `windows-games`; extensions `iso`, `zip`, `7z`, `pcgame`. | `crates/core/data/systems.json`, [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Port (architecture) | A trait in `ports.rs` (`Store`, `Catalog`, `Locator`, `Launcher`, `NativeInstaller`, `Archive`, `Machine`, `ArtSource`, `CoreInstaller`) through which the core reaches the outside; tests use in-memory fakes. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Layers) |
| Prefix | A game's own Windows: the folder Wine keeps its registry, drives and installed files in, at `native/pc/<id>/prefix`. It also holds the game's saves, so removing the game deletes them. It keeps settings apart; it is not a sandbox. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md), [pc-game-removal](./spec/pc-game-removal.md) |
| Preview | A cover picture the app makes by running a game for a short while in the background, only for games on screen that have no picture. | [USAGE](../09-user-guide/USAGE.md) (Play) |
| Profile (PC profile) | The record of what the person chose for one Windows game: `profile.json` in the game's folder (`PcProfile`, code), layered over a recipe (recipe, then profile; a profile value wins). `ready` records what was done; the profile records what was chosen. Not the same as a macro profile (section 6). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (One record per game) |
| Rar feature | The Cargo feature `rar` is the single switch for rar support. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Archives in the PC wizard) |
| Recipe | An entry of `crates/library/data/pc_games.json` that says how to recognise a known Windows game's disc and what it needs (stubs, registry, winetricks, overrides, window, renderer, env...). A disc no recipe knows is tried as it is. Adding a game needs no code. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (What vuretro has today), `crates/library/src/adapters/pc_recipes.rs` |
| Recipe revision | A number in a recipe that changes when what is done to a game changes, so older set-ups are redone where it matters. | `Recipe.revision` (code) |
| Renderer | What draws Direct3D for a Windows game: `wined3d` (Wine's own, over OpenGL), `dxvk`, `dxvk9`, `dxmt` or `d3dmetal`. The app suggests one for the computer; the person may change it. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (Renderers) |
| ROM | A game file of a cartridge or disc system. Never shipped; the person brings their own. | [USAGE](../09-user-guide/USAGE.md) |
| Rosetta | Apple's translation layer. Wine games on Apple Silicon need Rosetta 2; the process may run translated. | [USAGE](../09-user-guide/USAGE.md), [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Runner | The separate process `vuretro-runner` that runs one game (core loading, window, audio, pads). If a core crashes, only the game is lost. It reports to the app by events. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (Overview) |
| Runtime (system) | What runs a system when it is not a libretro core; today only `wine`. | `System.runtime` (code) |
| Save RAM | A game's battery save, `<rom>.srm`, written every 30 seconds and on exit. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) (How a game runs) |
| Save state, slot | A snapshot of a running game (`<rom>.stateN`); numbered slots, shown with a thumbnail. A state belongs to the core that made it. Console games only. | [USAGE](../09-user-guide/USAGE.md) |
| Scale2x | A "smooth pixels" picture filter on the processor (also whole-number scaling and bilinear). | [USAGE](../09-user-guide/USAGE.md) |
| Settings scope | The three levels of game settings and key bindings: the game, then its system, then All games; the first that is set wins. | [USAGE](../09-user-guide/USAGE.md) (Settings and controls per system) |
| Shelf | The one horizontal row of tiles on Home. | [ui-09-home](./spec/ui-09-home.md) |
| Staging | The hidden working folder `native/pc/.arc-<job>/` (with `marker.json` and `content/`) where an archive is unpacked, on the same volume as the games so that placing a game is a rename. Leftovers are swept at start-up. Also `.iso-<id>` and `.del-<job>`. | [ADR-004](../02-architecture/adr/ADR-004-archive-job-and-staging.md), [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| Stub | In a recipe, a stand-in file for a driver (for example `aweman32`, answering that there is no Sound Blaster AWE32 card). | `Stub` (code) |
| System | A game platform known to vuretro (id, name, default core and alternatives, extensions, folders, BIOS, look, hardware flag, runtime); data in `systems.json`. A system can be switched off. | [USAGE](../09-user-guide/USAGE.md), `crates/core/src/registry.rs` |
| Tauri | The desktop shell framework of the app (`src-tauri/`); its commands are thin glue over `App`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| Tile | A game's square picture on the Home shelf (the Library calls its own item a card). | [ui-09-home](./spec/ui-09-home.md), [pc-tile-art](./spec/pc-tile-art.md) |
| Tile art | The picture a PC game's tile shows when there is no manual cover: the exe icon, else generated tile art. Order: manual cover, exe icon, generated art. | [pc-tile-art](./spec/pc-tile-art.md) |
| Torrent download | A planned feature (not built; the engine ADR-003 is only Proposed), meant to be hidden until switched on, that would download from a magnet link or `.torrent` file and offers the result to import or to the wizard; vuretro ships no content or source list. | [torrent-download](./spec/torrent-download.md) |
| Use case | One thing the core can do (import, remove, favorites, launch, covers), a method of `service::App`. | [ARCHITECTURE](../02-architecture/ARCHITECTURE.md) |
| Window mode | How a Windows game's window is made: `frame` (own window with the Mac title bar, cnc-ddraw), `desktop` (Wine virtual desktop) or `zoom` (as big as the screen). | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Windows version | The version of Windows that Wine reports to a game (for example `winxp`, `win10`); a profile choice. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| Wine | The compatibility layer that runs Windows programs on macOS and Linux. Not a sandbox. On Windows vuretro does not use it. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) |
| winetricks | A script that installs Windows libraries (verbs such as `vcrun2015`) into a prefix; the one on the computer is used. | [USAGE](../09-user-guide/USAGE.md) (PC games) |
| Wizard (PC install wizard) | The step-by-step screen that adds a Windows game from an installer, a disc image or an archive, with the settings the game needs, then lists it in the library. Steps: Introduction, Agreement, Advanced, Requirements, Destination, Install and Configure, Summary. | [PC-INSTALL](../09-user-guide/PC-INSTALL.md) (The wizard), [wiz-archive](./spec/wiz-archive.md) |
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

## 8. What was not verified
- The diagrams are SVG files, rendered by the authors with headless Chrome. How GitHub displays them was not verified.
- Terms were taken from reading documents and code; no program was run. The code shape of a few terms (`PcEngine`, `PcProfile`, `Recipe`, `System`, `GameMeta`) was read, not exercised.
- Not every term in the code base is listed (for example internal archive types such as `Marker`, `Guard`, `ReportPolicy` are left to the data dictionary and design documents). The list covers terms a product reader meets.
- Links were written by hand; the Tester's round 3 (2026-12-15) found all 110 resolve.
- No reference source with a restricted licence was used; no clean-room entry is needed.
