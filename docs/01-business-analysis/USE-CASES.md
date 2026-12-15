---
id: USE-CASES
status: draft
date: 2026-12-15
author-role: ba
sources: docs/06-governance/decisions/CD-020.md (DOC-16.4); docs/01-business-analysis/GLOSSARY.md; docs/00-overview/CHARTER.md; docs/01-business-analysis/spec/*.md (9 specs); docs/09-user-guide/USAGE.md, PC-INSTALL.md, NETPLAY.md, MACROS.md (read, MACROS only by its description in USAGE)
links: docs/README.md, docs/04-wbs/backlog.md (DOC-16.4), docs/01-business-analysis/GLOSSARY.md, docs/00-overview/CHARTER.md
---
# vuretro use case catalogue

Written to a tailored-light ISO/IEC/IEEE 29148 style (CD-020). Status: draft; only the stakeholder approves it. It is made only from the repository's documents (user guide, specs, glossary, charter); no code was read for it and nothing was run. Where the documents do not say what happens, the text says "not documented" and the point is listed in section 6. Words are as in the [GLOSSARY](GLOSSARY.md).

## 1. Purpose and how to read it
This page answers "what can a person do with vuretro, and where is each thing specified?". Section 3 is the catalogue of all use cases with the requirement IDs that cover each. Section 4 gives a short template for the 12 most important ones. Section 5 lists use cases that have no requirement yet. A "REQ" cell that says "none" means no spec holds a numbered requirement for it; the behaviour is then only in a user guide (documentation, not a confirmed requirement).

Requirement ID prefixes: `REQ-WIZA` (wiz-archive), `REQ-WIN` (pc-game-window), `REQ-PCART` (pc-tile-art), `REQ-RM` and `REQ-LO` (pc-game-removal), `REQ-SET` (settings-layout), `REQ-TOR` (torrent-download), `REQ-UI40` (ui-40-home-system-filter), `UI-09-Rn` (ui-09-home), `DRG1..DRG29` (ui-09-home-shelf-drag; its own prefix, as written in that spec).

## 2. Actors and overview

### 2.1 Actors
| Actor | Kind | Description | Source |
|---|---|---|---|
| Player | primary | The one person who uses the app: adds games, plays, sets controls. The charter says it is first a personal tool of the stakeholder, designed so that others could use it without configuring anything. | CHARTER section 10, item 1 |
| Second player | primary (secondary role) | A person on the same computer (own pad or the keyboard's second layout) or, in planned netplay, on another machine. | USAGE "Two players"; NETPLAY |
| vuretro app | system | The Tauri shell and core use cases; starts the runner and the Wine processes. | GLOSSARY "App", "Runner" |
| libretro core / Wine engine | external software | A third-party emulator library, or a Wine build, that runs the game. | GLOSSARY |
| Core download source | external service (optional network) | Where cores are fetched (the first time a game needs one). | USAGE section 1; CHARTER section 9 |
| Cover art sources | external service (optional, opt-in) | libretro-thumbnails and ScreenScraper. | CHARTER section 9 |
| Engine and renderer hosts | external service (optional network) | Hosts of Wine, DXVK, DXMT, cnc-ddraw (fetched, checked by a fixed SHA-256). | USAGE "PC (Windows) games"; PC-INSTALL |
| Torrent peers | external (optional, planned feature, not built; to be hidden by default) | Other machines that serve a torrent the person asked for. | torrent-download section 1 |
| Netplay peer | external (planned) | Another machine in a room of 2 to 4. | NETPLAY section 1 |

### 2.2 Overview diagram
Four pictures, one per group of use cases (generated SVG, checked in a browser render by the Designer). Solid arrows: the actor starts the use case. Dashed: include, extend, hand over, or the use case may reach an external party.

![The player starts seven use cases: first run, add console games, add BIOS files, install a core, download by torrent (planned, not built), apply a patch, and add a native game from a folder. Installing a core may reach the core download source. Downloading by torrent is planned and not built; it would reach torrent peers and hand over to adding console games and to adding a Windows game from an archive, which is shown in another picture.](../assets/diagrams/use-cases-setup-console.svg)

*Picture 1 of 4. Source: `docs/assets/diagrams/use-cases-setup-console.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

![The player starts five use cases: Windows game from a disc image, from an archive, from an installer, play a Windows game, and change renderer, engine or fix. The archive use case includes the installer use case and, when a disc is found, extends to the disc image use case. The installer use case includes play, in the sense that the wizard ends by offering Play. Installing and playing may reach the engine and renderer hosts.](../assets/diagrams/use-cases-windows.svg)

*Picture 2 of 4. Source: `docs/assets/diagrams/use-cases-windows.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

![The player starts five use cases: macros, save and load a state, play a console game, set up controllers and netplay (planned). The second player takes part in playing a console game, setting up controllers and netplay. Playing includes installing a core and extends to adding BIOS files when a BIOS is missing; both are shown in other pictures. Netplay may reach a netplay peer.](../assets/diagrams/use-cases-play-console.svg)

*Picture 3 of 4. Source: `docs/assets/diagrams/use-cases-play-console.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

![The player starts six use cases: manage covers and art, browse Home and Library, remove a game and clean leftovers, settings per scope, backup restore and export, and official names and collections. Managing covers and art may reach the cover art sources.](../assets/diagrams/use-cases-library.svg)

*Picture 4 of 4. Source: `docs/assets/diagrams/use-cases-library.mjs`; style: [DIAGRAM-STYLE](../03-design/DIAGRAM-STYLE.md).*

Reading notes: "include" means the use case always uses the other; "extend" means it only does so in a case. In UC-09 the include of UC-12 is in the sense "the wizard ends by offering Play" (PC-INSTALL, Summary step), not that Play always starts. All edges between use cases come from the user guide's flows, not from a design document.

## 3. Catalogue
Status column: Built = described as built in the user guide; Planned = plan only, no code (a Planned use case may be designed to be off by default once built). "Built" is the guide's word, not a Tester result.

| ID | Name | Actor | Goal | Status | Linked requirement IDs |
|---|---|---|---|---|---|
| UC-01 | First run | Player | Open the app for the first time and know what to do (import games, add a Windows game, try the demo) | Built | UI-09-R7, UI-09-R35, UI-09-R80 |
| UC-02 | Add console games (import or link) | Player | Get game files into the library without changing the originals | Built | none (USAGE section 2; `Q-UC-01`) |
| UC-03 | Add BIOS files | Player | Make a system ready by importing the firmware it needs | Built | none (USAGE section 3) |
| UC-04 | Install a core | Player, app | Have the emulator a system needs, fetched once | Built | none (USAGE section 1, 3) |
| UC-05 | Play a console game | Player, Second player | Start a game and play it, quit with confirmation | Built | UI-09-R31..R33 (Play from Home); rest none |
| UC-06 | Save and load a state | Player | Keep and restore a snapshot of a running console game | Built | UI-09-R37, R39 (save-slot count on Home only); rest none |
| UC-07 | Set up controllers | Player, Second player | Choose devices per player, remap buttons, per system or game | Built | none (USAGE section 6, "Two players", "Settings and controls per system") |
| UC-08 | Make and use macros | Player | Make one key do a combo, turbo or sequence | Built | none (USAGE section 7; MACROS) |
| UC-09 | Add a Windows game from an installer | Player | Install a Windows game from `setup.exe` or `.msi` with the right settings | Built (not clicked through with a real installer, PC-INSTALL) | REQ-WIZA-01, 03, 58, 70, 71, 72; REQ-TOR-62..65 (installer from a download) |
| UC-10 | Add a Windows game from an archive | Player | Add a game that comes as `.zip`, `.7z` or `.rar` | Built (step 3b and later steps were still in work per spec 4.9; see Q-UC-02) | REQ-WIZA-01..04, 10..19, 20..24, 30..35, 40..46, 50..59, 60..62 |
| UC-11 | Add a Windows game from a disc image | Player | Add a game from an `.iso`, in the `pc` folder or through the wizard | Built | REQ-WIZA-11, 19 (an archive that holds a disc); otherwise none |
| UC-12 | Play a Windows game | Player | Start the game in a normal Mac window, stop it | Built | REQ-WIN-01..11 |
| UC-13 | Change the renderer, engine or a game's fix | Player, app | Switch what draws Direct3D or which Wine runs the game; let known fixes apply | Built (Advanced step, "Windows settings…") | none (PC-INSTALL "Renderers", "Engines"; `Q-UC-03`) |
| UC-14 | Manage covers and tile art | Player, app | Show a picture for every game; choose a cover by hand | Built (console covers), spec in review (PC tile art) | REQ-PCART-01..52; UI-09-R12, R22..R24 |
| UC-15 | Browse Home and Library | Player | Find a game: shelf, tabs, search, system filter, sidebar views | Built | UI-09-R9..R21, R41..R43; REQ-UI40-01..29; DRG1..DRG29 (shelf drag) |
| UC-16 | Remove a game and clean leftovers | Player | Delete a game's copy and, for Windows games, its Windows and saves, after a warning | Built | REQ-RM-01..08; REQ-LO-01..09 |
| UC-17 | Change settings for All games, a system or a game | Player | Tune display, gameplay, sound, per scope | Built | REQ-SET-01..24 |
| UC-18 | Back up, restore, export | Player | Move or protect settings and saves; export the game list | Built | REQ-SET-18 (Data tab behaves as today); rest none |
| UC-19 | Download by torrent | Player | Download from a magnet link or `.torrent` and hand the result to import or the wizard | Planned (no code; ADR-003 Proposed; to be off by default) | REQ-TOR-01..76 |
| UC-20 | Play together over a network (netplay) | Player, Second player | Two to four machines play one game with rollback | Planned (no code) | none; NETPLAY is a plan |
| UC-21 | Apply a patch | Player | Add a patched copy of a cartridge game (IPS, UPS, BPS) | Built | none (USAGE "Patches") |
| UC-22 | Add a native game | Player | List a program of its own (for example the Road Rash port) and start it | Built | none (USAGE "Native games"; ADR-002) |
| UC-23 | Official names and collections | Player | Show official titles from DAT files; group games in collections | Built | none (USAGE "Official names and collections") |

## 4. Use case templates
Each template: trigger, preconditions, main flow, alternative and error flows, postconditions, rules. A step quoted from a spec carries its REQ id. Anything marked `hypothesis` is not confirmed. Every flow was read from documents; none was run for this page.

### UC-01 First run
- Actor: Player. Trigger: the app is opened with no games.
- Preconditions: the app is installed or run from a checkout (`make dev`); the library is empty.
- Main flow: (1) vuretro opens on Home (UI-09-R7). (2) With no games at all Home shows a welcome screen with buttons to import games and to add a Windows game (UI-09-R35, R80; USAGE section 1). (3) The Player picks one: import (UC-02), Windows game (UC-09), or, on the Library's welcome screen, **Try the demo**. (4) The demo runs a built-in test program (a square moved with the arrow keys) to check video, sound and controls.
- Alternative flows: A1. The Player goes to the Library with `Esc` or the **‹ Library** button. A2. Cores are not yet present: they are fetched at the first Play (UC-04), or prepared offline with `make cores-offline`.
- Error flows: none documented.
- Postconditions: the Player is in Home or the Library; no setting is required before the first game.
- Rules: the app always opens on Home and does not remember the last screen (USAGE section 1). Principle: nothing is configured by hand (CHARTER section 1).
- Open: whether the first run asks anything else (permissions, data folder choice) is not documented (Q-UC-04). A guided "first-run setup" beyond the welcome screen is not in any spec; if the stakeholder means one, it needs a requirement.

### UC-02 Add console games and play (add part)
- Actor: Player. Trigger: drag and drop, File > Import Games / Import Folder, or Link ROM Folder.
- Preconditions: the Player owns the game files; vuretro ships none.
- Main flow: (1) The Player drops files or a folder, or picks them. Subfolders are searched. (2) vuretro decides the system: a folder named after a system wins; else an extension owned by one system; (3) each file is copied into vuretro's `roms/` (the original is never changed) and a library entry is made. (4) BIOS files found among the files are installed and said so. (5) A cover is made when the card is on screen and has none (UC-14). (6) The Player continues with UC-05.
- Alternative flows: A1. Link ROM Folder: games are read in place, not copied; they cannot be removed from vuretro. A2. A `.zip`, `.7z` or `.rar` holds a disc: it is unpacked for you; a `.cue` that names a different `.bin` is mended. A3. An archive of arcade or Neo Geo ROM sets is kept as it is. A4. A `.cue` or `.m3u` brings the files it points to.
- Error flows: E1. A `.zip` with no system folder and no selected system: "cannot tell which system"; the Player selects the system in the sidebar and imports again (USAGE section 10). E2. A `.cue`/`.m3u` refers to a missing file: the import is refused and nothing is copied. E3. A patch or file that does not fit: not applicable here (see UC-21).
- Postconditions: entries are in the library; originals untouched; `GameMeta` is created (GLOSSARY 5.2).
- Rules: for Windows games and `.iso` see UC-09..UC-11; a `.zip` of a Windows game goes to the wizard, not to Add games (REQ-WIZA-11, 60).
- Requirements: none numbered. Source: USAGE section 2, GLOSSARY 5.2.

### UC-05 Play a console game
- Actor: Player (and Second player). Trigger: Play, double-click, or Enter on a game; on Home, **Play Game** or Enter/Space/A on the focused tile (UI-09-R31..R33).
- Preconditions: the game is in the library; the system is on; its BIOS (if required) and core are present or fetchable.
- Main flow: (1) The Player presses Play. (2) If the core is missing, it is downloaded with a progress box (UC-04). (3) The app starts the runner as a separate process; the runner loads the core and the game and loads save RAM. (4) The game window opens; `Esc` asks "Quit the game?"; `Esc` again quits. (5) On exit, play time and last played are saved.
- Alternative flows: A1. Another game is open: "<game> is already open"; one game at a time. A2. "Carry on where I left off" is on: the game loads its last state at start and saves one at close. A3. A 3D system (N64, PSP, GameCube, PS2, 3DS): the system is off by default and the game stays locked in this version (USAGE "3D systems"; CHARTER section 3).
- Error flows: E1. **BIOS missing**, **Core missing** (no network), or **switched off**: Play is locked and the reason is shown (UC-03, UC-04, Cores & BIOS). E2. The game does not start: the end of `logs/runner.log` is shown. E3. The runner or core crashes: only that game is lost (GLOSSARY "Runner").
- Postconditions: play time and last played updated; save RAM written every 30 seconds and on exit.
- Rules: arcade games need a coin unless the "Insert a coin when Start is pressed" setting is on (Q-UC-05: its default is documented twice, differently; see GLOSSARY Q-07).
- Requirements: UI-09-R31..R33 for Play from Home; none for the runner flow (ARCHITECTURE "How a game runs").

### UC-06 Save and load a state
- Actor: Player. Trigger: `F5` save, `F7` load, `F6` next slot in the game window; or Select+R1/L1 and Select+D-pad on a pad; or the **State** menu.
- Preconditions: a console game is running on a core that supports save states.
- Main flow: (1) The Player presses save: a snapshot is written to the current slot with a thumbnail. (2) Later the Player presses load in the same slot: the game returns to that snapshot. (3) A short message in the title bar says what happened.
- Alternative flows: A1. The Player starts from a slot from the game's details. A2. "Carry on where I left off" saves and loads one state automatically (UC-05 A2). A3. Disc change `F11` for multi-disc games is a separate action.
- Error flows: E1. A state made by one core does not load in another (USAGE, "Sharper PlayStation"); the message wording for that case is not documented. E2. A core with no save-state support: "Carry on" needs one; the behaviour of F5 there is not documented.
- Postconditions: `<game>.stateN` exists in `saves/`.
- Rules: states are for console games only; Windows and native games have none (GLOSSARY "Save state, slot").
- Rules (slots): the code has 10 slots (`SAVE_SLOTS = 10`, observed by the Tester in `crates/core/src/model.rs` and `crates/runner/src/main.rs`); F6 moves to the next slot. USAGE.md still says 4 (documentation defect DOC-16-Q67).
- Open: none on the count; see Q-UC-06 (resolved by observation, awaiting the user's confirmation).
- Requirements: none; the Home progress panel shows the save-slot count (UI-09-R37, R39).

### UC-07 Set up a controller
- Actor: Player, Second player. Trigger: the Player opens **Controls**.
- Preconditions: a gamepad or keyboard; gamepads (Xbox, DualSense, Switch Pro and others) are detected automatically.
- Main flow: (1) The Player opens Controls. (2) Chooses the device of Player 1 and Player 2: Automatic, keyboard only, one named gamepad, or off. (3) Presses a button on a pad to see which row lights up. (4) Remaps a button with **+ Set** or **+ Add** and the key or button to bind; several keys may be bound to one action. (5) Changes save at once and apply the next time a game starts.
- Alternative flows: A1. **Swap players**. A2. Dead zone and "left stick acts as the D-pad". A3. Diagonal keys section for a keyboard without a numpad. A4. Bindings per system or per game with **Applies to** (order of use: game, system, general).
- Error flows: E1. `Esc`, `Tab`, `Backspace`, `P` and `F1`..`F12` are hotkeys and cannot be bound. E2. Gamepad not working: check Connected gamepads (USAGE section 10). E3. One gamepad cannot be two players.
- Postconditions: controls files updated under `config/controls/` (general, per system, per game).
- Requirements: none numbered. Source: USAGE section 6, "Two players", "Settings and controls per system".

### UC-08 Set up macros
- Actor: Player. Trigger: the Player opens **Macros**.
- Preconditions: none documented beyond a controller or keyboard.
- Main flow: (1) Choose a kind: Combo (buttons held together while the trigger is held), Turbo (2 to 30 taps per second), Sequence (steps held for some ms; **Record** captures a move). (2) Set the trigger key or button. (3) Choose global or one game. (4) The macro loads when a game starts and runs with the global ones.
- Alternative flows: A1. **+ Move**: type fighting-game notation (`236P`) and a trigger; the app builds the sequence; per-character profiles exist (MACROS).
- Error flows: not documented in USAGE; MACROS has a troubleshooting section that was not read for this page (Q-UC-07).
- Postconditions: macro stored in `config/`; applies at the next game start.
- Rules: macros do not reach Windows or native games.
- Requirements: none numbered.

### UC-09 Import a PC game via an installer
- Actor: Player. Trigger: "Add a Windows game from its installer…" (library menu, Welcome screen) or **Run the disc's installer…**.
- Preconditions: macOS (Windows games through Wine are macOS only, CHARTER section 10); Rosetta 2 on an Apple chip; network for the first Wine fetch (about 230 MB) and winetricks (PC-INSTALL).
- Main flow (the seven steps of the wizard): (1) Introduction. (2) Agreement: the Player ticks that running an installer runs unknown code; asked once per computer. (3) Advanced: Windows version, window mode, renderer, dependencies, engine, with suggestions from the program's imports. (4) Requirements: the Player picks the installer (`exe`, `msi`, `iso`, `zip`, `7z`, `rar`, REQ-WIZA-01). (5) Destination: name and folder; a game of that name already in the library stops the flow early (REQ-WIZA-17). (6) Install and Configure: Wine is fetched on first use, a prefix is made, the installer runs silently if its kind allows, else in a window; the base runtimes follow the rules of REQ-WIZA-58 for the "already installed" case. (7) Summary: the program Play starts, notes such as disc protection; **Play** and **Open tools**; a `.pcgame` entry and `profile.json` are written.
- Alternative flows: A1. The Agreement is skipped once given. A2. The "game is there already" branch (picked folder): checked before any copy (REQ-WIZA-70..72). A3. The installer came from a download: a warning appears each time (REQ-TOR-62, 63). A4. Several programs left behind: the person picks in the Summary.
- Error flows: E1. The installer fails or is cancelled: the half-made folder is removed, the library stays as it was. E2. Disc protection (SafeDisc, SecuROM, StarForce) is found: reported, never bypassed; Play is still allowed. E3. No game program in the folder: REQ-WIZA-70 message, nothing copied. E4. Windows build: Wine is not used; the wizard says to run the installer yourself (PC-INSTALL "Not done"). E5. First game also needs the network for winetricks (PC-INSTALL "Known limits").
- Postconditions: the game is listed under PC (Windows); its Windows is at `native/pc/<id>/prefix`; the tile shows the exe icon or generated art (UC-14).
- Rules: nothing runs without the Agreement; vuretro offers no crack; `Z:` and user folders are removed from a new prefix unless host access is on (PC-INSTALL "Safety").
- Not verified: not clicked through with a real installer on screen (PC-INSTALL status); Wine checked on one machine (CHARTER R-02).

### UC-10 Install from an archive (zip, 7z, rar)
- Actor: Player. Trigger: the Player picks or drops an archive in the wizard (REQ-WIZA-01, 03).
- Preconditions: as UC-09; free space of about the unpacked size plus a margin (the larger of 5 % and 500 MB, REQ-WIZA-30).
- Main flow: (1) vuretro reads the list of names and sizes only, nothing written (REQ-WIZA-10). (2) The free-space check passes (REQ-WIZA-30). (3) The archive is unpacked into hidden staging beside the library with a clock and, for 2 GB or more, the "can take a long time" text (REQ-WIZA-12, 20..22, 40). (4) vuretro decides from the real files: installer, installed game folder, disc image, or ask (REQ-WIZA-13, 14, 19). (5) The flow continues as UC-09 (installer), as a direct add (installed game, no installer run), or as UC-11 (disc). (6) The summary says where the archive is and that it can be deleted; vuretro never deletes it (REQ-WIZA-45, 46).
- Alternative flows: A1. Ambiguous content: one question with at most 5 candidates and "None of these" (REQ-WIZA-15). A2. Cancel at any time: staging and partial game are removed; zip and 7z stop within 5 seconds, rar between entries (REQ-WIZA-41).
- Error flows (nothing is written, staging removed, REQ-WIZA-42): E1. Not a readable archive (REQ-WIZA-04). E2. No Windows program, with a console hint (REQ-WIZA-11). E3. Not enough space (REQ-WIZA-30); size unknown: assumed three times the archive and said so (REQ-WIZA-32, hypothesis Q-02 of that spec). E4. Password protected, split, or nested archive: "not supported yet" (REQ-WIZA-51..53). E5. More than 500,000 entries (REQ-WIZA-59). E6. Unsafe names or links (REQ-WIZA-54). E7. Two names differing only in case (REQ-WIZA-56). E8. `.mdf`, `.cue`+`.bin`, `.chd` disc: "not supported yet" naming the format (REQ-WIZA-19). E9. Archive larger than declared or disk full during unpack (REQ-WIZA-33, 34). E10. Only helpers inside (REQ-WIZA-16).
- Postconditions: as UC-09, or the library and data folder are exactly as before; a crash can leave `.arc-<job>` until the next start cleans it (REQ-WIZA-43; PC-INSTALL "Known limits" says the clean-up step may not be shipped yet).
- Rules: `.bat`, `.cmd`, `.url`, `.lnk`, `.vbs`, `.ps1` are never run or read; scene folders (`Crack`, `Fix`...) never offered (REQ-WIZA-55). A console archive goes to Add games (UC-02).
- Open: which steps of the spec (4.9) are built at the time of reading is unclear (Q-UC-02).

### UC-11 Install from a disc image
- Actor: Player. Trigger: an `.iso` is put in a folder named `pc` or `windows` in the ROM folder (listed as PC (Windows)), or chosen in the wizard, or found inside an archive (REQ-WIZA-19).
- Preconditions: as UC-09.
- Main flow (folder route): (1) The Player presses Play on the listed disc. (2) The first Play fetches Wine, copies the whole disc, applies the matching recipe if one exists (stand-ins, registry, winetricks, overrides, window mode, renderer), starts the program named in `autorun.inf` or the only program. (3) Later Plays start it at once.
- Alternative flows: A1. A disc with several programs and no `autorun.inf`: the details show **Run the disc's installer…**; when closed, the program it left is what Play starts. A2. DirectDraw games open in a frame window by cnc-ddraw; if it cannot be fetched they run on a Wine desktop. A3. A known recipe (for example Road Rash) gives the game what it needs. A4. Windows: the image is mounted as a drive and the game runs as it is (written, not run on Windows, USAGE).
- Error flows: E1. A disc whose program cannot be told: it says so instead of guessing. E2. Only `.iso` is read; `.bin`+`.cue`, `.chd`, `.mdf` are "not supported yet" in the archive flow and need conversion (PC-INSTALL). E3. Disc protection: reported only.
- Postconditions: `native/pc/<id>/` holds `game/`, `prefix/`, `cdroot/` and the `ready` file; the game keeps working with no further set-up.
- Requirements: REQ-WIZA-11, 19 for the archive route; the folder route has none numbered.

### UC-12 Play a Windows game
- Actor: Player. Trigger: Play on a PC (Windows) entry.
- Preconditions: the game is set up (UC-09..UC-11).
- Main flow: (1) Wine starts the game's program with the chosen engine and renderer; known fixes are applied once. (2) The window opens with the Mac's title bar, centred and without jumping (REQ-WIN-01..03), at the configured size (REQ-WIN-04). (3) **Playing … Stop** shows in the corner; `Cmd+Option+Q` ends the game from any program (USAGE). (4) Closing the window asks the game to quit (REQ-WIN-05).
- Alternative flows: A1. `zoom` mode: the window is enlarged to the screen once open; needs the Accessibility permission, otherwise it stays as made. A2. Minimise or zoom buttons: REQ-WIN-06, 07 (zoom pending decision CD-014 Q2).
- Error flows: E1. A game Wine cannot run (display mode, OpenGL errors) stops inside Wine; this is outside what the app can fix (PC-INSTALL "Not goals"). E2. D3DMetal not imported: the game is refused with the reason.
- Postconditions: play time is the lifetime of the process, approximate (GLOSSARY section 5.3). No save states, rewind or macros reach the game.
- Requirements: REQ-WIN-01..11.

### UC-13 Switch the renderer, engine or a game fix
- Actor: Player (override); the app suggests automatically. Trigger: **Windows settings…** in a game's menu, or the Advanced step.
- Preconditions: a Windows game on macOS.
- Main flow: (1) The app has already suggested a renderer from the machine (Apple chip: `dxmt` for Direct3D 10/11; AMD or Intel Mac: `wined3d`; Direct3D 9: `wined3d`; Direct3D 12 on an Apple chip: `d3dmetal` once the toolkit is there) and a window mode from the program's imports. (2) The Player opens the Advanced settings, changes renderer (`wined3d`, `dxvk`, `dxvk9`, `dxmt`, `d3dmetal`), engine (the fetched Sikarugir Wine 10.0, or one added), Windows version, window mode, dependencies, and saves. (3) The choice is written to the game's `profile.json` and wins over the recipe. (4) Known fixes (`game_fixes.json`) are applied by the app, once, when the game's program is on the list; the Player does nothing for them.
- Alternative flows: A1. D3DMetal: the app looks for the toolkit and offers **Import the .dmg…**; vuretro never ships or fetches it. A2. A person adds an engine folder; removing the link never removes the folder.
- Error flows: E1. DXMT needs an engine whose Wine exports certain symbols; without it the game that asks for DXMT is run by the Sikarugir engine. E2. A renderer the computer cannot use (DXVK for 10/11 on a Mac; D3DMetal off an Apple chip) is refused or suggested away with the reason shown.
- Postconditions: the next Play uses the new profile; changes that matter bump a counter so the game is set up again where needed.
- Rules: automatic first, manual only as override (AGENT.md). Wine, macOS and game rules (renderer limits, Rosetta, D3DMetal) are documentation, not re-checked by the domain expert (GLOSSARY Q-09).
- Requirements: none numbered (Q-UC-03).

### UC-14 Manage covers and tile art
- Actor: Player (and the app). Trigger: a card or tile comes on screen, or **Set cover image…**.
- Preconditions: none.
- Main flow: (1) A game shows the picture it already has. (2) For a console game with none, a preview is made by running it briefly, only while its card is on screen. (3) Art from online sources is opt-in (`fetch_art`). (4) The Player may choose a picture by hand. (5) For a PC game the order is: manual cover, exe icon, generated art (REQ-PCART-01); no tile is ever empty (REQ-PCART-03).
- Alternative flows: A1. The exe has no usable icon: generated art, the same title giving the same art (REQ-PCART-12, 30..33). A2. Exe missing at display time: REQ-PCART-25. A3. Home hero uses only pictures vuretro already holds (UI-09-R23).
- Error flows: E1. A game with a missing BIOS or core gets no preview. E2. A corrupt cache file is regenerated (REQ-PCART-27).
- Postconditions: a manual cover is never replaced (REQ-PCART-02); removing a game removes its cached picture (REQ-PCART-26).
- Rules: nothing leaves the machine for PC icons (REQ-PCART-51); the exe is never modified (REQ-PCART-10).
- Requirements: REQ-PCART-01..52; UI-09-R12, R22..R24.
- Not verified: the PC tile art spec is in review; the console cover paths have no numbered requirement.

### UC-16 Remove a game and clean leftovers
- Actor: Player. Trigger: `Delete`, `⌫`, right-click **Remove from library…**, or **Clean** in Settings > Data > Disk space.
- Main flow: (1) The Player selects one or several games. (2) vuretro asks; for a Windows game the box says that its Windows, files and saves are deleted and it cannot be undone, and counts the Windows games among several (REQ-RM-05, 06). (3) On Remove, the copy, play history and preview go; for a Windows game its `native/pc/<id>` folder goes too (REQ-RM-01). The installer, archive or disc image added from is never touched.
- Alternative flows: A1. Cancel, `Esc` or a click outside does nothing (REQ-RM-07). A2. **Clean** on a folder "Left behind by a removed game" asks first and shows the size (REQ-LO-05).
- Error flows: E1. A linked-folder game cannot be removed from vuretro. E2. A delete failure is told in a message, not silent (REQ-RM-03, REQ-LO-08). E3. An unreadable linked folder: nothing is offered for cleaning (REQ-LO-03). E4. A hostile or odd name never deletes outside `native/pc` (REQ-RM-08, REQ-LO-06).
- Postconditions: entry gone; no leftover folder; the list is measured again.
- Requirements: REQ-RM-01..08; REQ-LO-01..09.

### UC-20 Netplay (planned)
- Status: plan only, no code (NETPLAY). The CHARTER says M5 items start only when Selected. Everything below is the plan's design intent, kept as `hypothesis` until a spec exists (Q-UC-08).
- Actors: Player (host), Second player (guest). Scope of v1 in the plan: 2 players on a LAN, 2D cores that pass a determinism check.
- Preconditions (plan): both machines have the same core, game (CRC), BIOS and options.
- Main flow (plan section 4): (1) The host opens a room with a PIN; the runner listens (TCP 7845, UDP 7846) and broadcasts the room. (2) The guest picks the room, enters the PIN. (3) The runners exchange a hello and check that core, game CRC, BIOS and options match. (4) The host sends its initial state; the guest loads it. (5) Both machines run the game and send only buttons; a wrong guess causes a rollback.
- Alternative flows: none documented for v1. Out of scope in v1: the Internet, 3 to 4 players, spectators, joining mid-game, 3D and PS1, pause, rewind, fast-forward and load state during play.
- Error flows (plan): E1. Mismatch at the check: the host rejects with a code and reason. Others (lost peer, desync) are in the plan's later sections, not read here.
- Postconditions: not specified.
- Requirements: none; the BA has not written a netplay spec.

### UC-17 Change settings for All games, a system or a game (short template)
- Actor: Player. Trigger: Settings (`Cmd+,`).
- Main flow: choose a tab (Display, Gameplay, Sound, Data, Shortcuts, Help); on the three game tabs choose **Applies to** (All games, a system or a game); change a value; it applies the next game start. The last tab is remembered (REQ-SET-01, 07, 13).
- Alternatives: **Use the recommended look** for a system; **Reset <tab> to defaults** (All games only, REQ-SET-10, 11); **Use general** removes an override.
- Errors: none documented beyond keeping the Data tab independent of game settings loading (REQ-SET-16).
- Postconditions: values in `config/overrides.json` and controls files. Order of use: game, system, All games.

### UC-18 Back up, restore and export (short template)
- Actor: Player. Trigger: Settings > Data, or **Data and backup…** in the Add games menu.
- Main flow: **Back up…** writes one `.zip` (settings, favorites, collections, play time, controls, macros, cheats, core options, per-scope choices, DAT files; saves on by default, covers off). **Restore…** shows what the file holds, asks, saves a `before-restore-<time>.zip` first, replaces, reloads the app. **Export…** writes the game list as CSV.
- Rules: games, BIOS and cores are never in a backup; restore writes only kinds a backup holds, inside the data folder.
- Errors: not documented (Q-UC-09).
- Requirements: REQ-SET-18 only.

## 5. Use cases without numbered requirements
UC-02, 03, 04, 05 (runner part), 06, 07, 08, 11 (folder route), 13, 18, 20, 21, 22, 23 have no `REQ` in the nine specs, so they cannot be traced for acceptance. They are described only by the user guide and ARCHITECTURE. Whether to write specs for them is for the stakeholder (Q-UC-10). Per the rule "no spec, no code", a change to any of these needs a spec first.

## 6. Open questions for the PM
| ID | Question | Source or reason |
|---|---|---|
| Q-UC-01 | Should a spec for console import (UC-02), play (UC-05) and save states (UC-06) be written, since the core features have no REQ? | Section 5; observation |
| Q-UC-02 | Which steps of wiz-archive (4.9: 1, 1b, 3a, 4a, 5a, 4b, 3b, 2, 5b) are built today? The catalogue marks UC-10 "Built" from PC-INSTALL, but the spec says the item is not done before 5b and PC-INSTALL lists limits. | wiz-archive 4.9; PC-INSTALL |
| Q-UC-03 | No requirement covers changing renderer or engine (UC-13) or the automatic suggestion table; only PC-INSTALL (documentation, one machine, R-02). Is a spec wanted, and should the domain expert confirm the rules? | AGENT.md (domain-expert); GLOSSARY Q-09 |
| Q-UC-04 | Is "first-run setup" meant as more than the welcome screen and the demo (for example a guided choice of systems or BIOS)? The documents show none. | USAGE section 1; hypothesis |
| Q-UC-05 | "Insert a coin when Start is pressed": off by default in one place and on by default in another. Which is current? | USAGE; same as GLOSSARY Q-07 |
| Q-UC-06 | Save slots: 4 or 10? Observed in code: 10 (`SAVE_SLOTS`); USAGE.md:226 says 4 and is wrong (backlog DOC-16-Q67). Answered by observation; the user confirms the intended count. | Code observation (Tester); GLOSSARY Q-06 |
| Q-UC-07 | MACROS.md was not read in depth (only its description in USAGE). Its flows and errors are missing from UC-08. | Scope of this pass |
| Q-UC-08 | Netplay: the main flow is a plan, not a decision; the error flows beyond a failed compatibility check were not read. Needs a spec before it is Selected. | NETPLAY; CHARTER section 10 item 3 |
| Q-UC-09 | Errors of backup and restore (a damaged zip, a backup from a newer version) are not documented. | USAGE |
| Q-UC-10 | Should use cases without REQ (section 5) be given specs, and in what order? Priority is the stakeholder's. | AGENT.md |
| Q-UC-11 | Use case UC-19 (torrent) is planned (not built) and to be hidden by default; should it appear in the catalogue overview for readers, or be marked as an optional module? Placed here for completeness, a presentation choice. | CD-012 Q5 |

No reference source with a restricted licence was used; no clean-room entry is needed.

## 7. What was not verified
- The overview is now four generated SVG pictures (rendered once in headless Chrome by the Designer, 2026-12-15); not checked on GitHub dark mode or in other renderers.
- No program was run and no code was read. Flows come from the user guide, the nine specs, the glossary and the charter; PC-INSTALL itself says the wizard was not clicked through with a real installer and Wine was tried on one machine. The Windows (system) path was written but not run on Windows.
- UC-09 "include UC-12" and the other diagram edges are the BA's reading of the guide, not a design statement.
- Links and requirement IDs were taken from grep of the specs and not checked with `scripts/docs-linkcheck.mjs`. ui-09-home and ui-09-home-shelf-drag use their own ID styles (`UI-09-Rn`, `DRG1..DRG29`), shown as written.
- Architecture: this page adds no behaviour and changes no architecture.
