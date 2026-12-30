# Plan: installing Windows games, step by step

Status: **built (all four phases), not yet used by real people.** The plan below was written first; what changed while building it is in [What was built](#what-was-built). The code was tested with a stand-in for Wine; the wizard was built but not yet clicked through with a real installer.

The way a Windows game gets into vuretro today is: put a disc image, a folder or an archive in the `pc` folder, press Play, wait. This plan adds what a person needs when the game comes as an **installer** (`setup.exe`), and a set of per-game settings, guided by a wizard in the style of Porting Kit's "New Custom Port".

## Contents

- [What was built](#what-was-built)
- [Goal and non-goals](#goal-and-non-goals)
- [What Porting Kit does](#what-porting-kit-does)
- [What vuretro has today](#what-vuretro-has-today)
- [Design](#design)
- [The wizard](#the-wizard)
- [Safety](#safety)
- [Steam](#steam)
- [Phases](#phases)
- [Where the changes go](#where-the-changes-go)
- [Testing](#testing)
- [Open questions](#open-questions)

## What was built

| Phase | Where |
|---|---|
| 1. Profile and advanced settings | `crates/core/src/pcprofile.rs` (the data and its rules), `adapters/pc_profile.rs` (the file, and putting it over a recipe), `apply_profile` and `apply_windows_version` in `wine_installer.rs` |
| 2. Install from an installer | `adapters/installer_kind.rs`, `adapters/pe_info.rs`, `install_game` and `sandbox_prefix` in `wine_installer.rs`; the `.pcgame` entry (the `windows` system takes `pcgame` as an extension) |
| 3. The wizard | `ui/src/lib/pcwizard.js` (steps and rules, with tests), `ui/src/components/PcWizard.svelte`, `src-tauri/src/commands/pc.rs`; entries in the library's right-click menus ("Add a Windows game from its installer…", "Windows settings…") |
| 4. Engines | `adapters/engines.rs`; `engine` in the profile; the Advanced step lists and adds them |

**Decisions taken for the open questions** (change them if they are wrong):

1. The library entry is a `.pcgame` file in the `pc` folder.
2. `Z:` and the user folders are removed from the Windows of a game installed this way (`host_access: false`, the default); a checkbox in the Advanced step turns it back on.
3. Engines: the one the app fetches, the engine of Porting Kit (Wine 10.0 of Sikarugir, `sikarugir-10.0`, fetched on the first use: the engine and the libraries of the Wineskin wrapper, both pinned with a SHA-256), plus builds a person **adds** (a folder with a Wine in it is linked into `<data>/native/engines/`). Nothing else is downloaded, so there is nothing to license or pin. Apple's D3DMetal can be used this way if the person has it.
4. The Agreement is asked once per computer (`pc_install_agreed` in the settings).
5. Dependencies are a closed list in the wizard (`DEPENDENCIES` in `pcprofile.rs`); a recipe may still name any verb of winetricks.
6. Phases 1 to 4 were all built, in that order.

**Differences from the plan above:**

- A game installed from an installer does **not** get `corefonts` and `vcrun2015` by itself (the mark `nobase` says so): the installer brings what it needs, and the person adds `vcrun2015` as a dependency if a game asks for it. It makes an install need no network.
- A program that imports `d3d8` or `d3d9` is suggested `window: zoom` (Direct3D games that take the whole display), `d3d10`/`d3d11` `zoom` with DXVK, `ddraw` `frame`. See `pe_info::suggest`.
- The wizard has seven steps: *Install* and *Configure* are one screen (the app does both in one go and shows the log). *Agreement* is skipped once agreed.
- A person can add engines and remove the links they added, never the folders they point to.
- Taking a Windows game out of the library (installed, disc image or archive) also deletes its folder `native/pc/<id>`: its Windows, its files and its marks (`remove_installed`; DEF-012). Before, only a game installed by vuretro lost its folder. The game's saves are inside that Windows, so the library asks first and says so (STO-18). A folder an earlier removal left behind is listed in Settings > Data > Disk space as "Left behind by a removed game" with a Clean button (only a direct child of `native/pc` that no library game uses, and nothing running from it). An install that was cut off when vuretro closed or crashed is listed there as "Installs that did not finish": vuretro holds a lock on the file `installing` in the game's folder while it installs, so a file that nobody holds means that the install is over (WIZ-ARCHIVE-CRASH). An install under the name of such a folder is refused, and the message names Disk space only when the folder is listed there. When that file cannot be made, the install does not start.

**Not done, or not verified:**

- No real installer was run through the wizard on a screen. The install code ran against a stand-in for Wine (a script that makes the folders and the program a real Wine and installer would), including the failure that takes everything back.
- `lavfilters` and `openal` are verbs of winetricks that were not run here.
- Windows (the system): `.pcgame` games need Wine, so they are for macOS and Linux; on Windows the wizard says to run the installer yourself.
- The CI of Windows had not run on this change when this was written.

## Goal and non-goals

**Goal.** A person with a Windows game they own (a disc image, or a `setup.exe` plus its files) can add it from a short wizard, choose the settings the game is known to need, watch it install, and see it in the library like any other game.

**Not goals.**

- Making Wine run what it cannot run. On 2026-11-30 two Need for Speed installs were set up correctly and still stopped inside Wine (a display mode of 640x480 that macOS lacks, then OpenGL errors in `wined3d`). A wizard does not change that. It only does the setting-up that a person does by hand today.
- Bypassing disc protection. If a game checks for the original disc (SafeDisc and the like), the wizard says so and stops. It never offers, bundles or applies a crack or a no-CD file.
- Game stores and their clients (EA App, Uplay, Origin). They need a client that runs for long, logins and anti-cheat: out of scope. Steam is supported on a Mac and has its own section, [Steam](#steam).
- Windows itself (`cfg!(windows)`): the app already runs the installer there. Nothing changes.

## What Porting Kit does

From its wizard and from a wrapper it made (read-only, 2026-11-30):

| Wizard step | What it asks or shows |
|---|---|
| Introduction | The notes of the port: read them first |
| Agreement | Terms, among them a **Security** clause: Wine can run malware, install only from reliable sources |
| Advanced Settings | **Engine** (a bundle of Wine and a graphics layer), **Operating system** (Windows 11 down to 2.0, XP among them), **Window driver** (Mac or XQuartz), **Dependencies** (LAV Filters, OpenAL, Big Fish Games, Origin, Uplay, Steam) |
| Requirements | What the person must have: "The *.exe file" |
| Destination | Where the game goes (`~/Applications/<name>.app`); do not use the computer while the wrapper is prepared |
| Installer picker | "Select the installer and its needed dependencies" |
| Preparation, Configure, Summary | The wrapper is made, set up, and summarised |

Underneath, all settings of a game are one record (`Info.plist`): the program to start, `WINEESYNC`, `WINEMSYNC`, DLL overrides, winetricks flags. The game's Windows is its own `prefix`, and cnc-ddraw sits beside games that draw with DirectDraw.

What vuretro should **not** copy: a whole Wine inside every game (about 1.7 GB each). vuretro keeps one Wine and a small record per game.

## What vuretro has today

- **Recipes** (`crates/library/data/pc_games.json`, read by `pc_recipes.rs`): how to recognise a disc and what it needs: `registry`, `stubs`, `winetricks`, `overrides`, `window` (`frame`, `desktop`, `zoom`), `renderer` (`wined3d`, `dxvk`), `screen`, `setup`, `installer`, `env`.
- **A game's folder**: `<data>/native/pc/<id>/` with `game/`, `prefix/`, `cdroot/` and a `ready` file (program, size, mode, then marks such as `rev-1` or `winetricks:vcrun2015`). `<id>` comes from the file name of the disc (`game_id`).
- **Setting a game up** (`prepare_with` in `wine_installer.rs`): environment, files, recipe, winetricks, gamepad setting. Always installs `corefonts` and `vcrun2015` (`BASE_VERBS`).
- **Running an installer of a disc** (`run_installer`): finds the installer on the disc, runs it in a window, compares the programs before and after (`programs_under`), picks the one the installer left (`choose_installed`) and writes `ready`. The UI has one button for it ("Run the disc's installer…").
- **Tools** (commit f293812): registry editor, Wine configuration, command prompt, task manager and the folders of a game's Windows, in the right-click menu.
- **What is missing**: an installer given on its own (no disc); the Windows version; choosing dependencies; a place that keeps the person's choices; any wizard.

## Design

### One record per game: the profile

A small JSON file `<data>/native/pc/<id>/profile.json`, written by the wizard and read when the game is set up. It layers on a recipe: **recipe < profile**, a profile value wins.

```json
{
  "name": "Yu-Gi-Oh! Power of Chaos",
  "windows": "winxp",
  "window": "frame",
  "renderer": "wined3d",
  "dependencies": ["openal"],
  "overrides": [],
  "env": {},
  "installer": { "file": "/Users/me/Downloads/setup.exe", "kind": "installshield" },
  "program": "C:\\Program Files (x86)\\KONAMI\\Game\\game.exe",
  "notes": ""
}
```

| Field | Meaning | Applied by |
|---|---|---|
| `windows` | The Windows version Wine reports: `win11`, `win10`, `win81`, `win8`, `win7`, `win2008r2`, `win2008`, `vista`, `win2003`, `winxp`, `win2k`, `winme`, `win98`, `win95`, `nt40`, as Wine accepts them | `HKCU\Software\Wine` value `Version`, once, then marked |
| `window`, `renderer`, `overrides`, `env` | As in a recipe | As today |
| `dependencies` | Names of presets, each a list of winetricks verbs (below) | `apply_winetricks`, once per verb |
| `installer` | The file the game was installed from and the kind of installer it is | The install step |
| `program` | The program Play starts | As `ready` has it today |

`ready` stays as it is (it is the record of what was *done*); `profile.json` is the record of what was *chosen*. A change of the profile that matters bumps a counter so that the game is set up again where needed (the idea of `revision` in recipes).

Dependency presets (`DEPENDENCIES` in code, a table, so one can be added with no new logic):

| Preset | winetricks verbs | Note |
|---|---|---|
| `vcrun2015` | `vcrun2015` | Already in `BASE_VERBS` |
| `openal` | `openal` | |
| `lavfilters` | `lavfilters` | To be checked against the pinned winetricks (`20240105`) |
| `directx9` | `d3dx9` | For games that ask for the DirectX 9 redistributable |

The clients of stores (Steam, Origin, Uplay) are not presets. Steam is set up from the **Add games** menu, not through this wizard: see [Steam](#steam).

### The library entry of an installed game

A game that was installed has no disc, and the library lists what is in the `pc` folder. Proposal: when the install ends, vuretro writes `<rom dir>/pc/<name>.pcgame`, a small JSON `{ "id": "<id>" }`. The system `windows` gets the extension `pcgame`; `game_id` takes the stem as before; `prepare_with` sees that the file is a `pcgame`, skips the copying (the files are in the prefix already) and goes on to the recipe and profile. Nothing else in scanning, covers, play time, favourites or removal has to change. Removing the entry removes its folder after asking.

Alternative considered: list installed games from `native/pc/*/profile.json` with no file in the `pc` folder. Rejected for now: the library, the cover fetcher and the playtime store all key on a path.

### Installers

### Archives (`.zip`, `.7z`, `.rar`) in the wizard

Spec: `docs/01-business-analysis/spec/wiz-archive.md` (SPEC-WIZA); screen texts: `docs/03-design/WIZ-ARCHIVE/screen-spec.md`.

**What you can choose.** The "Choose a file…" button takes an installer (`setup.exe` or `.msi`, with the files beside it), a disc image (`.iso`), or an archive (`.zip`, `.7z`, `.rar`). The Requirements step says: "vuretro unpacks an archive first and sets up what is inside." A console game in an archive still goes through Add games in the library.

**Disk space.** A big game needs free space of about the archive's unpacked size plus a margin (the larger of 5 % and 500 MB). If the size cannot be read, vuretro assumes about three times the archive's size and says so. If there is not enough, the wizard stops before unpacking: "Not enough free space. About N GB are needed, M GB are free on the volume. Free up some space and choose the file again." If the archive turns out bigger than its list says, or the disk fills up, unpacking stops and the partial files are deleted.

**The wait.** The wizard first reads the list of files, then unpacks, with a clock and a bar (bytes and files when known). From 2 GB up it shows: "This can take a long time for a big game. Do not close the app. You can cancel." The installer step can also look still while it works.

**Cancel.** The footer button reads "Cancel unpacking". It stops and deletes the partial files. For a `.zip` or `.7z` this takes a few seconds; for a `.rar` it can only stop between files, so a very large single file can take a moment ("Stopping… a rar archive can take a moment to stop."). From 2 GB up, Cancel asks first ("Stop unpacking?").

**What it finds.** After unpacking, the wizard shows one of these: an installer (it is run as for any installer), an installed game folder (added as a game, no installer is run), a disc image (added like an `.iso` you choose yourself), or, when it holds more than one thing that could be the game (an installer and an installed game, or several games), a question with a short list. The list has at most five rows, each with its path, what it is and its size, and the likeliest one is chosen already; choose with the mouse, the arrow keys or a gamepad, then press Next. "None of these" adds nothing and removes the unpacked files, and so does leaving the wizard or choosing another file. If you quit vuretro while the question is open, they are removed at the next start. The archive itself is kept; the Summary tells you where it is and that you can delete it. vuretro never deletes it.

**When something is wrong.** Nothing is changed and a message says why:
- the file cannot be read, "may be damaged or not finished downloading";
- it holds no Windows program (a console game is pointed to Add games);
- it is password protected, in several parts, or holds another archive: not supported yet;
- it has unsafe file names, or more than 500,000 files;
- it holds a disc image other than `.iso` (`.bin`/`.cue`, `.chd`, `.mdf`): convert it to `.iso` first;
- a game with the same name is already in the library: rename or remove it, then choose the file again;
- it unpacked but holds only setup helpers: nothing is added and the files are deleted.

**Known limits for now** (accepted by the stakeholder, 2026-12-14; spec section 9b):
- Closing the window or quitting with `⌘Q` during unpacking asks first. After a crash or a forced quit the partial files stay in a hidden folder `native/pc/.arc-<job>` (as big as what was unpacked) until vuretro starts again and removes them.
- One unpack or install at a time: a second one is refused with "Another install is still running".
- The first game added also downloads the Windows runtimes with winetricks, so it needs the network.
- A `.rar` can be cancelled only between files.
- Only tried on macOS; the Windows and Ubuntu builds were not tried.
- An installer or a disc image needs room for the installed copy too. The wizard warns ("Not much free space.") when what is left after unpacking is less than the unpacked size; you can go on or stop.

`run_installer` is split so it can start from a file that is **not** on a disc:

1. **Find out what the installer is.** Read the start of the file for a signature, not run it: `Inno Setup`, `Nullsoft`, `InstallShield`/`ISScript`, `Setup Factory`, `WiX`/MSI, else `unknown`. Seen on 2026-11-30: Need for Speed came as Setup Factory 9 (`irsetup.exe`), Yu-Gi-Oh! as InstallShield with an MSI.
2. **Pick how to run it**:

   | Kind | Run |
   |---|---|
   | `setupfactory` | As it is: it installed with no questions |
   | `installshield` (with MSI) | `setup.exe /s /v"/qn"` |
   | `inno` | `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART` |
   | `nsis` | `/S` |
   | `unknown` | In a window; the person follows it (what the disc flow does today) |

   If a silent run ends with nothing new installed, run it again in a window.
3. **Take what it leaves**: the same before and after comparison as today (`programs_under`, `choose_installed`). Several candidates: ask the person in the Summary step.
4. **Registry the installer did not write**: from the recipe and the profile.
5. **Look at the program**: read its headers (32 or 64 bit, which of `ddraw`, `d3d8`, `d3d9`, `d3d11` it imports) to suggest `window` and `renderer`, and look for the markers of disc protection (see [Safety](#safety)).

### Settings that depend on what the program imports

| The program imports | Suggest |
|---|---|
| `ddraw.dll` | `window: frame` (cnc-ddraw), as today |
| `d3d9.dll` and older | `renderer: wined3d` |
| `d3d10`/`d3d11` | `renderer: dxvk`, `window: zoom` (changed to fit the computer, below) |
| nothing known | the defaults of today |

These are only the first choice of the Advanced step; the person changes them.

### Renderers, and what the computer decides

A renderer is one of `wined3d` (Wine's own, over OpenGL), `dxvk` (Direct3D 10/11 over Vulkan and MoltenVK), `dxvk9` (Direct3D 9, the same way), `dxmt` (Direct3D 10/11 over Metal) and `d3dmetal` (Apple's Game Porting Toolkit).

The app reads the computer (`machine::graphics()`: the name of the GPU, from `system_profiler`). It does not trust the architecture of the app itself, which is `x86_64` when an Intel build runs on an Apple chip through Rosetta. The suggestion for a Direct3D 10/11 game is then:

| Computer | Suggested | Why |
|---|---|---|
| Apple chip (M1 and later) | `dxmt` | Metal directly; needs macOS 14 or later |
| Mac with an AMD or Intel GPU | `wined3d` | DXVK cannot make its Vulkan device there: MoltenVK answers `VK_ERROR_FEATURE_NOT_PRESENT` (no buffer robustness) |

When the suggestion is changed, the install says why. Direct3D 9 games stay on `wined3d`: DXMT has no Direct3D 9, and `dxvk9` failed on the one Mac with an AMD GPU that was tried.

Variables for the game's process, from the computer and the engine (a recipe's or profile's own `env` always wins): `ROSETTA_ADVERTISE_AVX=1` only on an Apple chip when the process really runs translated by Rosetta; `WINEMSYNC=1` only on an Apple chip with the engine of Sikarugir (CrossOver's Wine). The default Wine and engines added by hand do not get it: their support is not known.

**DXMT** (github.com/3Shain/dxmt, v0.80, the "builtin" build) is fetched and checked by SHA-256 like DXVK. Two things make it work, and the person does neither:
- Its DLLs are of the kind Wine loads from its own folders. In a game's Windows they only make Wine load its own `d3d11` (wined3d), and the game stops with "a DirectX 10 or better graphics card is required". So the app makes a copy of the engine once (a clone of the files, instant and free on APFS) and puts DXMT's DLLs and `winemetal.so` in the copy's own `lib/wine`. The engine that the app fetched is not changed.
- It needs `winemac.drv` to export symbols that only the Wine builds of CrossOver have ("Failed to create metal view, it seems like your Wine has no exported symbols needed by DXMT" with the Wine Staging the app fetches). A game that asks for DXMT and names no engine is therefore run by the engine of Sikarugir (Wine 10.0 built on CrossOver's), which the app fetches the first time.

Tried on an Apple M5 Pro with Need for Speed: Most Wanted (2012): DXMT's `d3d11`, `dxgi` and `winemetal` are loaded and the game starts past the Direct3D 10 check. Not measured for speed.

**DXVK** cannot draw Direct3D 10/11 on a Mac at all: MoltenVK has no geometry shaders (`geometryShader: 0`), and the games that check for Direct3D 10 stop. DXVK is still there for Direct3D 9 (`dxvk9`), and its release for 10/11 carries its own `dxgi.dll` (the Wine's DXGI does not give DXVK its adapters: "Adapter is not a DXVK adapter").

**D3DMetal** is never fetched or shipped (Apple's terms), but the person does not have to point to it when it is on the computer: before a game that needs it starts, the app looks for the toolkit where people keep it (an image mounted in `/Volumes`, or a `.dmg` named like Apple's in Downloads or on the Desktop) and imports it by itself. A Direct3D 12 program (`d3d12.dll`) on an Apple chip is suggested `d3dmetal` once the toolkit is there; without it, or on a computer without an Apple chip, no renderer is suggested and the install says why (nothing else draws Direct3D 12). Only when the toolkit is not found does the person choose it: in the Advanced step, with D3DMetal chosen, the app looks again and then offers **Import the .dmg…** or a folder. What the import does with the toolkit (the `.dmg` or its folder): the `.dmg` is mounted read-only, the Direct3D parts are copied into `<data>/native/gptk/lib` and the image is detached, and nothing in it is run. A game that asks for `d3dmetal` without the import, or on a computer without an Apple chip, is refused with the reason. **Not tried with a real Game Porting Toolkit** (the layout is taken from Apple's documentation, tests use a made-up folder).

## The wizard

Each step is one screen; the same words as Porting Kit's where they fit. Back and Cancel work at every step. The state of the wizard is one object, so the steps can be tested without a window.

| # | Step | Shows | Writes |
|---|---|---|---|
| 1 | Introduction | What will happen; the notes of the recipe if the game is known | |
| 2 | Agreement | The risk (below); a checkbox to go on | A mark in the settings, once per computer |
| 3 | Advanced | Windows version, window mode, renderer, dependencies (Engine appears in Phase 4) | `profile.json` fields |
| 4 | Requirements | What is needed: the installer file (and, if it is not beside it, the folder with its data); free disk space | `installer.file` |
| 5 | Destination | The name and the folder `native/pc/<id>/`; a warning that the app is busy while it installs | `name`, `<id>` |
| 6 | Install | Progress lines (the `pc-preparing` event of today); a window if the installer needs the person | the game's files |
| 7 | Configure | The recipe and the profile applied: Windows version, dependencies, registry | `ready` |
| 8 | Summary | The program chosen, what was set, notes (for example, disc protection found), **Play** and **Open tools** | `program`, the `.pcgame` entry |

Cancel during step 6 stops the installer (`wineserver -k`) and removes the half-made folder after asking.

The current button "Run the disc's installer…" stays; it opens the wizard at step 3 for a game that is already in the library.

### Guilty Gear -Strive- in a window (Mac)

The game starts in full screen until you choose otherwise, once: in the game, open its display settings, set the screen mode to **Windowed** and choose a size smaller than your screen, for example 1280 x 720. The game remembers it. From the next start its window has the title bar of the Mac, and vuretro puts it in the middle of the screen it opened on, a few seconds after it opens. If the window is too high to stand above the Dock, it is placed right below the menu bar, and its lower edge is behind the Dock: choose a smaller size, or let the Dock hide itself. With the Dock at the side, a window that is too wide stands at the other edge of the screen, partly behind the Dock. A window that does not fit below the menu bar is made as big as the screen instead.

To move the window, vuretro needs **Accessibility** (System Settings ▸ Privacy & Security). macOS asks for it; after you allow it, vuretro places the window from the next start. Without it the game works, and the window stays where the game opened it.

This works only for a copy you added to vuretro as a Windows game. If you start the game through Steam, vuretro does not move its window.

**Not yet checked on a real run.**

## Safety

- **Running an installer is running unknown code, and Wine is not a sandbox.** A game's `prefix` only keeps its settings apart: the program can still read and write the person's files. The Agreement step says so in plain words, modelled on the Security clause of Porting Kit, and the person must tick it.
- **`Z:` and the user folders.** Wine maps `Z:` to `/` and links the user folders of the prefix to the real ones. Proposal: take both out of a new prefix, and give the installer the folder it was started from as a drive. See [Open questions](#open-questions).
- **Disc protection.** After an install, the program is read (not run) for signs of protection: unusual section names, and strings such as `SafeDisc`, `SIntf`, `SecuROM`, `StarForce`. If found, the Summary says that this game checks the original disc, which an image or a folder cannot give, and that vuretro does not work around it. It is a message, not a block: the person may still press Play.
- **No cracks.** No recipe field, no preset and no step names a crack or replaces a game's program with another file. The `dlls` idea (files put beside a game, such as cnc-ddraw or a graphics shim) is a different feature, and is only added if a case that needs it comes, for a file the app itself ships and checks.
- **Downloads** (an engine in Phase 4, winetricks) are pinned with a SHA-256, as Wine and DXVK are today.

## Steam

On a Mac, vuretro can set up the Windows version of Steam and play the Windows games you install with it. This is for macOS only; vuretro for Windows and Linux shows nothing about Steam.

### Set up Steam and sign in

1. In the library, open the **Add games** menu, choose **Set up Steam…**, then press **Set up Steam**. There is nothing to choose.
2. vuretro gets what Steam needs, downloads Steam from Valve and starts it. This takes a few minutes and about 5 GB of free space, and more for games. You can close the box and keep using vuretro. If the setup stops or fails, choose **Set up Steam…** again: it picks up where it stopped.
3. Sign in in **Steam's own window**, with your account name and password, or by scanning the QR code with the Steam mobile app. If Steam asks for a code, it is in your email or in the Steam mobile app.

**What vuretro never sees.** vuretro never sees your password: it has no field for it, and it does not open the files where Steam keeps your sign-in. Those files are in vuretro's Steam folder on your Mac, and they are deleted when you remove Steam.

### Install, play and uninstall games

- **Install** a game in Steam's window (**Open Steam** in the Add games menu). When Steam has finished, the game appears in your library by itself under PC (Windows), marked "· Steam". While Steam is updating a game it says "Updating in Steam", and you can play it when the update has finished.
- **Play** it from the library like any other game. vuretro starts Steam first if it is not running, and a card tells you when you have to sign in. **Stop** ends the game; Steam stays open until you quit vuretro.
- **Uninstall one game** with **Uninstall in Steam…** in the game's menu, then confirm in Steam's window. The game leaves your library when Steam has removed it.

### See the space Steam takes, or remove it

**Settings ▸ Data ▸ Disk space** shows how much room Steam takes together with its games. **Remove Steam…** is in the same row. It asks first, closes Steam, then deletes Steam, every game it installed here **and the saves those games keep on this Mac**. A save that is only on this Mac is lost, and this cannot be undone. Your Steam account, the games you own and the play time in vuretro stay. You can set up Steam again at any time.

**A backup does not keep these saves.** **Back up…** in vuretro leaves out the saves of Steam games, also with **Saves and save states of console games** ticked. Before you remove Steam:

- Check in Steam that the game uses Steam Cloud and that its saves are there. Those stay online.
- If the game has no Steam Cloud, copy its save folder to a safe place first. Each game chooses where it saves, so vuretro cannot name the folder; it is somewhere in Steam's Windows, `native/steam/prefix/drive_c/` in the data folder (**File ▸ Show Data Folder**).

If something goes wrong, see [Troubleshooting, "Steam (Mac)"](TROUBLESHOOTING.md#steam-mac).

### Steam in the Dock and the menu bar

vuretro runs Steam with a small change to Wine's macOS part, made for vuretro's Steam only. It is set up automatically the first time Steam starts after the update; there is nothing to install or switch on, and nothing else on your Mac changes. Your other PC games are not affected.

- **One Steam icon in the Dock while a Steam window is shown or minimized, or Steam is hidden.** About two seconds after you close Steam's last window the icon goes, and Steam leaves the Cmd-Tab list; Steam itself keeps running. Before Steam shows a window (for example when Play starts Steam with a saved sign-in) there is no Steam icon. In rare cases macOS is slow to let the icon go and it takes up to about five seconds; if it is still there after that, click it once or switch to another app, and it goes.
- **No Steam item in the menu bar**, at any time, also while a game runs.
- **To open Steam**, also after you closed its window, use **Open Steam** in vuretro. Opening can take a minute or more; a card shows that Steam is opening until its window is there. While the Steam icon is in the Dock, you can click that instead.
- **To quit Steam**, use **Exit** in Steam's own window menu, or quit vuretro, which closes Steam too (this also stops a Steam game that is running).

If the changed part cannot be used (for example when vuretro's data folder is on a disk that is not APFS), Steam still starts as before, and vuretro tells you: "Steam is running without Vuretro's fix for the Dock and menu bar." That run shows two Steam icons in the Dock and the Steam menu-bar item, and vuretro tries again the next time Steam starts. If that menu then stays open, click an item in it (for example **Library**) to close it, or quit vuretro. If the message also says how to bring the fix back, finish your game, quit and reopen vuretro, then open Steam. If it does not, there is nothing you need to do; on a disk that is not APFS the message comes at every Steam start. The changed part is Wine code under the LGPL; its source is in the repository (see `THIRD-PARTY-NOTICES.md`).

### Known issue: Steam's Store shows "We are unable to reach the server"

**What you see.** Steam signs in, and Library, downloads and play work, but the **Store** and **Community** tabs show "We are unable to reach the server".

**Why.** Some networks (often the router's DNS) answer a dead address for Steam's store sites. This is the network, not Wine or vuretro.

**How to fix it.** On your Mac, open **System Settings → Network**, choose your connection, **Details… → DNS**, add `1.1.1.1` and `8.8.8.8`, then **OK**. Restart Steam. This changes DNS for the whole Mac; vuretro never changes it for you. Verified on one Mac and one network. Showing a hint for this inside vuretro is tracked as STEAM-DNS-1.

## Phases

Each phase can be merged and used alone.

| Phase | Adds | Done when |
|---|---|---|
| **1. Profile and advanced settings** | `profile.json`, `windows`, `dependencies` and their table; applying them in `prepare_with`; marks so each is done once | A profile with `"windows": "winxp"` gives a prefix whose `Version` is `winxp`; a dependency is installed once and not again; a recipe still works with no profile |
| **2. Install from an installer** | Installer kind detection, silent runs, the split of `run_installer`, the `.pcgame` entry, reading the program's headers and protection markers | A `setup.exe` of each kind in the table (a small test installer each) ends with the game in the library and the right program chosen; a failing installer leaves nothing behind |
| **3. The wizard** | The eight steps in the UI, over the commands of phases 1 and 2; the Agreement mark | All steps work against the mock API (`ui/src/lib/mock.js`) and against the real one; Cancel at every step leaves the library as it was |
| **4. Engines** | Several Wine builds (and, where it helps, a graphics layer with them), one per game in the profile, fetched and pinned | The Advanced step lists the engines; a game keeps using the engine it was set up with when a newer one is added |

Phase 4 depends on a decision about where engines come from (see the questions). Phases 1 to 3 do not.

## Where the changes go

Following the layers of [ARCHITECTURE.md](../02-architecture/ARCHITECTURE.md): `core` has the rules and the port, `library` runs Wine, the shell only passes arguments.

| Phase | `core` | `library` | `src-tauri` | `ui` |
|---|---|---|---|---|
| 1 | `NativeInstaller` gets the profile in (`prepare_pc_game` reads it) | New `pc_profile.rs` (read, write, merge with the recipe); `wine_installer.rs` applies `windows` and `dependencies` | | |
| 2 | Port: `install_pc_from(file)`; service method with `Busy::claim` | `installer_kind.rs` (signatures), `pe_info.rs` (imports, markers; `pe_icon.rs` already reads PE files); `run_installer` split | Commands `install_pc_game`, `pc_profile`, `set_pc_profile` | |
| 3 | | | | A `PcWizard.svelte` and a `pcwizard.svelte.js` state; entry points in the library menu and the Welcome screen |
| 4 | | `engines.rs` | Commands to list and fetch | Engine list in step 3 |

## Testing

- **Pure functions first**, with the tests of this repo in mind: the merge of recipe and profile, the table of dependencies, installer signatures (small files made in the test), the import reader (a tiny PE made in the test), the choice of silent flags, the wizard state machine.
- **Fake Wine.** `wine_installer.rs` is tested already with a stand-in program that records its arguments; the same for the silent runs and for the Windows version.
- **Real Wine tests** stay `#[ignore]`, run by hand like `prepares_the_real_game`, with a small installer of each kind.
- **UI.** The wizard works on `mock.js`; the checks of CI today (`vite build`, the JS tests) cover it, and a JS test covers the state machine.
- CI runs on three systems: anything that touches paths or `cfg!(windows)` is tested on all of them (a test of this kind failed on Windows on 2026-11-30 when it was written for macOS only).

## Open questions

*(Answered, for now, in [What was built](#what-was-built). Kept here with their reasons.)*

1. **The library entry** (`.pcgame` in the `pc` folder, or a list read from `native/pc/*/profile.json`): the plan takes the first for the least change. Is that right?
2. **`Z:` and the user folders**: remove both by default? Some installers look at `Z:` or at `Documents`; the person could be offered "let this game see my files" in the Advanced step.
3. **Engines and licences.** Apple's D3DMetal (in Game Porting Toolkit) has its own terms and cannot be shipped with the app. Options: only open-source builds (Wine, DXVK, DXMT); or let the person point the app at an engine they installed. Decided for D3DMetal: the person imports their own copy; the app never fetches it.
4. **Agreement once or each time.** Porting Kit asks every time. Proposal: once per computer, and a short reminder in step 4 of every install.
5. **Dependencies as a closed list or open verbs.** A closed list is safer; open winetricks verbs are more flexible. Proposal: closed list in the wizard, open `winetricks` still allowed in a recipe.
6. **Order.** Phase 1 first (small, useful by itself), or Phase 2 first (what people ask for)?
