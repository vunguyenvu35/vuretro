---
id: TROUBLESHOOTING
status: draft (not checked by the Tester)
date: 2026-12-15
author-role: engineer
sources: docs/02-architecture/DATA-DICTIONARY.md, docs/09-user-guide/USAGE.md, docs/09-user-guide/PC-INSTALL.md, docs/08-implementation/DEVELOPMENT.md, crates/core/src/paths.rs, crates/library/src/adapters/launcher.rs, ui/src/components/DownloadBanner.svelte
links: docs/04-wbs/backlog.md (DOC-16.10)
---

# Troubleshooting and operations

For people who play and for people who develop. Each claim names the file it comes from. What is not known is in "Open questions" at the end. This page is a draft (DOC-16.10): the Tester has not checked it.

## 1. Where things are

The data folder (`<data>`), from [DATA-DICTIONARY](../02-architecture/DATA-DICTIONARY.md) section 1 (`crates/library/src/adapters/dirs.rs`):

| OS | `<data>` |
|---|---|
| macOS | `~/Library/Application Support/dev.vuvn.vuretro` |
| Windows | `%APPDATA%\vuvn\vuretro\data` (derived from the `directories` convention, not run; Q-1 of the data dictionary) |
| Linux | `~/.local/share/vuretro`, or `$XDG_DATA_HOME/vuretro` (same status) |

In the app, **File ▸ Show Data Folder** and **Show BIOS Folder** open them ([USAGE](USAGE.md), section 9). Inside:

| Path | What |
|---|---|
| `settings.json`, `library.json` | app settings; per-game bookkeeping |
| `config/` | controls, macros, game settings, per-core options |
| `saves/` | saves of console games and save states (`<game>.state1` to `.state10`); every file is explained in section 3, "Saves of console games" |
| `roms/`, `system/` | imported games; BIOS files |
| `native/pc/<id>/` | one Windows game with its own Windows and its saves |
| `native/pc/<id>/winetricks.out` | log of the last Windows-component runs of that game (section 3) |
| `native/steam/` | Steam for Windows, the games it installed and the saves they keep on this Mac (Mac only) |
| `logs/runner.log`, `logs/native.log` | logs (below) |
| `logs/steam.log`, `logs/steam.log.1`, `logs/steam-setup.log` | logs of Steam (Mac only; below) |

## 2. Logs and how to read them

- `logs/runner.log`: the output of the last console game (the runner). The file is created again at every launch, so it only holds the last game (`launcher.rs`, `spawn`). When a game fails to start, the app shows the end of it ([USAGE](USAGE.md) section 10).
- `logs/native.log`: the same for the last Windows game started as a native program (`launcher.rs`, `spawn_native`; `Paths::native_log`). After a Windows game closed by itself right after it started, its last line starts with `[vuretro]` and says why (section 3, "A Windows game closes right after it starts").
- `logs/steam.log` (Mac only): what happened since Steam was last started from vuretro. `logs/steam.log.1` is the same for the run before.
- `logs/steam-setup.log` (Mac only): the steps of setting up Steam, and why one failed.
- Read them with any text editor; the last lines say why the game stopped.
- More detail for developers: start from a terminal with `RUST_LOG=debug` (or `RUST_LOG=trace` for environment calls a core makes that are not supported) ([DEVELOPMENT](../08-implementation/DEVELOPMENT.md), "Debugging"). `RUST_LOG=debug make demo` runs only the runner with the fake test core and a dummy ROM, so it cannot show a problem with your own game. For a real game, start the app from a terminal with the variable set, for example `RUST_LOG=debug make dev` (the app starts the runner without clearing its environment, so it inherits the variable; the debug lines then go to `logs/runner.log`; not verified by running it).
- Slow games: while a game runs the window title shows "(slow: about N fps)" if the computer cannot keep up ([USAGE](USAGE.md), "3D systems").

## 3. Common problems

| What you see | Cause | What to do | Source |
|---|---|---|---|
| "Setting the game up…" with a bar, a long time on the first Play of a Windows game | The first Play fetches Wine (about 230 MB) and sets the game up from the disc, including its Windows components (fonts and runtimes). This takes a few minutes | Wait; keep the network on. When every step worked, later launches do not repeat it. When a Windows component could not be added, the next steps in this guide apply | `DownloadBanner.svelte`; USAGE section on PC games; BASE-RETRY spec REQ-BASE-04 |
| A card "Some Windows components were not added" on a Windows game (Mac) | A Windows component (fonts or runtimes) failed. The reason is on the card: "A helper tool could not be downloaded. Check your connection." (no connection); "The helper tool we downloaded failed its safety check, so it was not used."; "A Windows component took too long and was stopped."; or "A Windows component could not be added." (the component itself failed; on Linux this is the only reason). The app fetches its helper tool by itself, so there is nothing to install: no manual install, no Homebrew | The game starts without those components. The usual cause on a first launch is no connection: connect, then use **Retry Windows components**. To try again, open the game's menu and choose **Retry Windows components**. It shows only while a failure is recorded, and is greyed while the game is being set up or runs. The card says "Trying the Windows components again. This can take a few minutes." and the game is not started afterwards. The card goes away by itself after about 12 seconds or with its X, and does not come back at the next launch; the menu item stays until a run succeeds. The log of the last runs is `<data>/native/pc/<game>/winetricks.out` (section 1): a plain text file, at most 256 KiB. Your home folder is shown as `~` and the app's data folder as `<data>`, and the app does not write its environment variables into it. It does hold the tool's own output (file names, download addresses), so look through it before you attach it to a public bug report (section 5) | `docs/03-design/BASE-RETRY/screen-spec.md` (S1, S4, S6 to S12); ADR-005; REQ-BASE-04 (not run on a real Mac) |
| Play is locked: "<game> is open", "Starting <game>…", or a message "Close it to play another game." | Only one game runs at a time | Close that game, or stop it with `⌘⌥Q` (`Ctrl+Alt+Q`), then start the other. While a game is starting, wait until it is open | `ui/src/lib/playLock.js`; USAGE section 4 |
| "BIOS missing: add it in Cores & BIOS" | The system needs a BIOS file you have not added | Add the file in **Cores & BIOS** or import it with your games (vuretro recognises BIOS files by content); `make check-bios DIR=<folder>` says what each file is. Some systems (PlayStation, GBA) work without one | USAGE section 10; DEVELOPMENT "Debugging" |
| "Core … not installed (install it in Cores & BIOS)" | The libretro core of that system is not there | **Install** on the system card, or `make cores` | USAGE section 10 |
| "… is switched off" | The system is turned off | Turn it on in **Cores & BIOS** | USAGE section 10 |
| "Game runner not found" | Development checkout without a built runner | `make build`, then restart the app | USAGE section 10 |
| A `.zip` is not added ("cannot tell which system") | The system cannot be guessed from the file | Select the system in the sidebar and import again, or put the file in a folder named after the system | USAGE section 10 |
| Game does not start, no message | Most often a missing BIOS or a damaged file | Read the end of `logs/runner.log` | USAGE section 10 |
| Gamepad not detected or wrong player | Another pad is Player 1/2, or the device is set to a different one | **Controls ▸ Connected gamepads**: press a button, its row lights up; set the device of each player or **Swap player 1 and 2**. Gamepads (Xbox, DualSense, Switch Pro and others) are detected automatically. Vibration does not work on macOS yet | USAGE "Gamepads" and "Controls" |
| Save states: where is my slot? | There are 10 slots, `F6` (or D-pad right/left on a pad) changes the slot, `F5` saves, `F7` loads | Back up `saves/` to keep progress | USAGE, shortcuts |
| Crackling sound or stutter | Frame pacing | Try **Smooth motion** in Settings; run with `RUST_LOG=debug` | USAGE section 10 |
| A Windows game window is too big, or has no title bar | Games that ask for the whole display are zoomed by the app, which needs **Accessibility** for Vuretro (System Settings ▸ Privacy & Security); until given, the window stays as the game made it | Allow Accessibility when macOS asks. For Guilty Gear -Strive-, choose Windowed once in the game: [how](PC-INSTALL.md#guilty-gear--strive--in-a-window-mac) | USAGE (PC games) |
| A Windows game runs but you do not see its window (Mac) | vuretro brings a window to the front only when it is sure that it is the game's. If it is not sure, or if you went to another program meanwhile, the window can stay behind | Click the game's icon in the Dock. If it happens at every start, look for "no window was proven to be this game's" in `logs/native.log` and report it (section 5) | `front.rs` |
| Windows game is very slow (Need for Speed: Most Wanted 2012 reported about 5 fps in vuretro on the owner's work Mac) | Not explained. DXMT loads and the game starts, but its speed was "not measured" in the repo | No fix known; report it (section 5) with the log. See Open questions | PC-INSTALL ("DXMT"); backlog GFX-09 (window only) |
| A Direct3D 10/11 game does not start on a Mac with an AMD or Intel GPU | DXVK cannot make its Vulkan device there (MoltenVK answers `VK_ERROR_FEATURE_NOT_PRESENT`); `dxvk9` failed on the one AMD Mac tried | The app chooses `wined3d` for such Macs automatically; the renderer can be changed in the game's details (override) | PC-INSTALL, renderer table |

### A Windows game closes right after it starts

From the PC-QUICKEXIT-1 spec (`docs/01-business-analysis/spec/pc-quickexit.md`) and its screen spec; not tried with a real game yet.

When a Windows game you started with Play ends by itself within 15 seconds, the app shows a card "<game> closed right after it started" (bottom right, or above Play on Home). It is information only: Play works at once, and the card goes with its X, Esc (or B on a pad), or when you start any game. It is not shown when you stopped the game yourself.

| What the card says | What it means | What to do |
|---|---|---|
| "OnlineFix files were found next to the game …" | The game's folder holds `OnlineFix.dll` or `OnlineFix.ini`. Such a copy needs a Windows Steam client running beside it. The Steam that vuretro sets up on a Mac does not help: it runs apart from your other Windows games and serves only the games installed in it | This copy cannot run here. A game that you bought on Steam can be installed through Steam ([PC-INSTALL, "Steam"](PC-INSTALL.md#steam)) |
| "It could not reach the Steam client." | The log of that launch holds the Steam API's failure line | This copy needs a Windows Steam client running beside it. The Steam that vuretro sets up on a Mac runs apart and serves only the games installed in it |
| "It ran for N seconds. No known cause was found …" | The app found nothing it knows | Read the log (below) |

The card gives the log of that launch, `<data>/logs/native.log`, with **Show in folder**. The next Windows game or native macOS program you start replaces that file, so copy it first if you want to keep it. Its last line, starting with `[vuretro]`, says how long the game ran, the exit status the app saw and the likely cause. By default Wine writes almost nothing to this log; for more detail start the app from a terminal with `VURETRO_WINEDEBUG` set (for example `VURETRO_WINEDEBUG=err+all,+seh`), which also lets the app see the Steam failure line. Sources: `crates/core/src/quickexit.rs`, `ui/src/lib/quickExit.js`, `crates/library/src/adapters/wine_installer.rs` (`VURETRO_WINEDEBUG`).

### Steam (Mac)

How to set up and use Steam is in [PC-INSTALL, "Steam"](PC-INSTALL.md#steam). When there is a log, the place of the log is shown under the message, with **Show in folder**. A wrong password or a Steam Guard problem is shown by Steam in its own window; vuretro adds nothing to it.

**While Steam is being set up**

| Message | What it means | What to do |
|---|---|---|
| "Steam could not be downloaded" | Steam's installer did not arrive from Valve | Check the internet connection, then press **Try again** |
| "The Steam installer did not pass the safety check" | The downloaded file was not what vuretro expects from Valve. It was not run, and it was deleted | Try again later. If it keeps happening, vuretro may need an update |
| "The Windows engine could not be downloaded" | The part that runs Windows programs did not arrive | Check the internet connection, then press **Try again** |
| "Steam closed right after it started" | Steam was installed, but ended at its first start | Press **Try again**; setup picks up where it stopped |
| "Steam’s window did not appear" | Steam started but showed no window in time | Press **Try again** |
| "Not enough free space" | The message says how much Steam needs and how much is free | Free some space, then press **Try again** |
| "Steam could not be installed" | Another step of the setup failed | Press **Try again**; setup picks up where it stopped |

**When you open Steam**

| Message | What it means | What to do |
|---|---|---|
| "Steam did not open": "Steam closed before its window appeared. Open Steam to try again." | Steam started and ended again | Press **Open Steam** |
| "Steam did not open": "Steam is running, but its window has not appeared. Open Steam to try again." | Steam runs, but you cannot see it yet | Press **Open Steam**. If that does not help, quit and reopen vuretro (finish your game first) |
| "Steam did not open": "Steam’s window did not appear, and Steam is closed now. Open Steam to try again." | Steam ran without showing its window, and has closed since | Press **Open Steam** |

**When you press Play on a Steam game**

| Message | What it means | What to do |
|---|---|---|
| "Steam was not signed in" | Steam waited for a sign-in, so the game did not start | Press **Open Steam**, sign in in Steam's window, then press Play again |
| "Steam did not start" | Steam closed or showed no window | Press Play to try again |
| "<game> did not start": "Steam did not start the game in time. …" | Steam is running but the game did not open. A download may still be running, or Steam has a question for you | Press **Open Steam** and look at its window |
| "Steam was not ready" | Steam did not get ready in time | Press **Open Steam** to see what it is doing, then press Play again |
| "<game> did not start": "Something went wrong while starting it through Steam. …" | vuretro found no reason it knows | Press Play to try again; if it stays, look at `logs/steam.log` |

If Steam works but its Store shows "We are unable to reach the server", see [the known issue in PC-INSTALL](PC-INSTALL.md#known-issue-steams-store-shows-we-are-unable-to-reach-the-server).

Sources: `ui/src/lib/steam.js` (`failure`), `ui/src/lib/steamOpening.js` (`failureCard`), `ui/src/lib/steamPlay.js` (`playFailure`). Read from the code; the messages were not brought up in the real app for this page.

### Archive install in the Windows-game wizard (`.zip`, `.7z`, `.rar`)

From [PC-INSTALL](PC-INSTALL.md), "Archives in the wizard". Nothing is changed when one of these appears:

| Message or situation | What to do |
|---|---|
| "Not enough free space. About N GB are needed, M GB are free on the volume. Free up some space and choose the file again." | Free space (the need is the unpacked size plus the larger of 5 % and 500 MB; three times the archive size when the size cannot be read) |
| The file "may be damaged or not finished downloading" | Download it again |
| Password protected, in several parts, or holds another archive | Not supported yet: unpack it yourself and choose the installer or `.iso` |
| Unsafe file names, or more than 500,000 files | Not supported |
| Holds a disc image other than `.iso` (`.bin`/`.cue`, `.chd`, `.mdf`) | Convert it to `.iso` first |
| A game with the same name is already in the library | Rename or remove it, then choose the file again |
| Holds only setup helpers | Nothing is added; the unpacked files are deleted |
| Holds no Windows program | A console game: use Add games in the library instead |
| "Stopping… a rar archive can take a moment to stop." | A `.rar` can be cancelled only between files; wait |
| A hidden folder `native/pc/.arc-<job>` remains after a crash or force-quit | Known limit, accepted 2026-12-14; the clean-up step is not built. Close the app, then **move the folder out of `native/pc/`** (it can be up to about 17.6 GB); delete it only when you are sure you do not need it |
| Ends with "not available in this build yet" when asked which program is the game | Known limit of this build |

Do not run two unpackings at once (PC-INSTALL, known limits).

### Saves of console games

For games that run in a core; Windows and native games keep their own saves. The files are in `saves/` (**File ▸ Show Data Folder**). `<game>` is the name of the game's file without its ending: `Zelda.sfc` has `Zelda.srm`.

| File | What it is |
|---|---|
| `<game>.srm` | the game's own save |
| `<game>.srm.bak` | the save as it was at the last start of the game after which something was saved |
| `<game>.srm.bak2` | an older one, from the start before that. It can be older still: a longer save stays here |
| `<game>.state1` to `.state10` | the save slots, each with a picture (`.png`) |
| `<game>.stateauto` | the place where you left the game, for **Carry on where I left off** |
| `<game>.stateauto.old` | an earlier place, set aside because the game saved after it, or may have |
| `<game>.stateauto.bak` | a place that the core did not accept, or that could not be read |

DS, Dreamcast, GameCube, PS2, PSP, 3DS, Neo Geo Pocket, Lynx, Neo Geo and arcade games write their own save files under other names, so there is no `.srm.bak` for them (which systems: [USAGE, "Your saves"](USAGE.md#your-saves)).

**What the messages mean**

| Message | What it means | What to do |
|---|---|---|
| "vuretro cannot open the saved game of <game>, so the game was not started. Nothing was changed. …" (when you press Play) | The save is there, but the computer does not let vuretro read it: no permission, a disk that is not connected, or a cloud service that has not fetched it. The message names the file | See "The game does not start because of its save" below |
| "the game's save could not be written: the disk is full" (title bar of the game) | What you saved is not in the file yet; the save from before is still there | Keep the game open, free some space. vuretro tries again every 30 seconds, and the text goes away when it worked |
| "the game's save could not be written: no permission" | The same; your account may not write the file or the folder | Keep the game open, and allow your account to write in `saves/` |
| "the game's save could not be written: …" with another reason | The same; the reason comes from the system | Keep the game open. If the text stays, save to a slot with `F5` as well, and report it (section 5) |
| "started from the game's own last save, not from where you left off" (title bar, for a moment) | The game did not close properly last time, or its save is newer than the place where you left it. On Dreamcast and GameCube: they never carry on | Nothing. Load your save in the game's menu. The older place is kept: see below |
| "carried on from where you left off" | The place where you left the game was loaded | Nothing |
| "could not carry on from the last game: starting over" | The core did not accept the place (often after a core was updated or changed), or it could not be read | Load your save in the game's menu. The place is kept as `<game>.stateauto.bak`; the core that made it may still load it |

In full screen you do not see the title bar. The text about a save that failed is still there when you leave full screen.

#### The game does not start because of its save

1. Look at the file that the message names. Connect the disk, let the cloud service finish, or allow your account to read the file (on a Mac: select it, **File ▸ Get Info**, **Sharing & Permissions**).
2. Press Play again. The game starts with your save.

To play without that save, move `<game>.srm` to another folder, and `<game>.stateauto` too if it is there. The game then starts new. The moved save is not changed, so you can put it back later. To use an earlier save instead, follow "Get an earlier save back" below.

To put the moved save back after you played without it:

1. Close the game.
2. Move the `<game>.srm` that is in `saves` now to a second folder, and the `<game>.stateauto` too if there is one. They are the new game; keep them if you may want it again. Do not leave the `.stateauto` there: a game that carries on goes on from it, and writes the save of the new game over the one you put back.
3. Move your `<game>.srm` back to `saves`, and its `<game>.stateauto` if you moved one.
4. Start the game and load the save in its menu.

#### Get an earlier save back

1. Close the game. Do not start it again before you are done: the earlier saves move on when a game is started and saved.
2. Open **File ▸ Show Data Folder**, then the folder `saves`.
3. Copy every file whose name begins with the name of the game to another folder. If something goes wrong, you can put them back.
4. Move `<game>.srm` out of `saves`. Move `<game>.stateauto` out too, if it is there: otherwise a game that carries on goes on from it, and brings the save back that you want to replace.
5. Rename `<game>.srm.bak` to `<game>.srm`.
6. Start the game and load the save in its menu.
7. If that is not the save you are looking for, close the game and do step 4 again: the try has made a new `<game>.srm`, and maybe a new `<game>.stateauto`. Then copy `<game>.srm.bak2` from the folder of step 3 to `saves`, rename it to `<game>.srm`, and start the game. Take it from that folder, because the one in `saves` may have been written over.

vuretro does not take an earlier save by itself, with one exception: when `<game>.srm` is completely empty (0 bytes). If neither file is the right one, look in your backups (**Settings ▸ Data ▸ Back up…** makes them; [USAGE](USAGE.md#backup-restore-and-export)).

#### Go back to an older place you left

`<game>.stateauto.old` is the place itself, not a save made in the game. It also holds the game's save of that moment, and loading it brings that older save back.

1. Close the game, and copy `<game>.srm` to another folder.
2. In `saves`, find a slot number that is free, for example 10: there is no `<game>.state10`.
3. Rename `<game>.stateauto.old` to `<game>.state10`.
4. Start the game, choose slot 10 (`F6` goes to the next slot, the title bar shows the number) and press `F7`.

On Dreamcast this also brings back the memory card of that moment, for all games.

Sources: `crates/library/src/saves.rs`, `crates/play/src/session.rs` (`carry_on`, `set_state_aside`, `autosave_sram`, `why_not_written`), `crates/runner/src/battery.rs`, `crates/runner/src/core.rs` (`carries_on`); [game-saves](../01-business-analysis/spec/game-saves.md). The messages are copied from the code; the steps to put a moved save back and to get an earlier save back were tried with a made-up core, with **Carry on where I left off** on; none was tried with a real game.

## 4. Reset safely

Your saves, games and BIOS live in `<data>`. **Do not delete the data folder**: it holds `saves/` and, for Windows games, each game's Windows with its saves (removing a Windows game deletes its saves; the box that asks says so and cannot be undone).

1. Quit vuretro.
2. Back up first: copy `<data>/saves/` somewhere else, and, if you put memory cards of Dreamcast or PS2 there, `<data>/system/dc/` and `<data>/system/pcsx2/memcards/` too. They hold the saves of console games only; those of Windows and Steam games are in `native/pc/` and `native/steam/`, and **Back up…** leaves them out too ([USAGE](USAGE.md#backup-restore-and-export)).
3. To reset one thing, **move it aside** (rename it, for example `settings.json` to `settings.json.old`) instead of deleting it:
   - `settings.json`: an unreadable or missing file gives the defaults, and the next save writes a new one (DATA-DICTIONARY section 2).
   - `config/controls.json`: general key bindings (section 6 of the data dictionary).
   - `config/overrides.json`, `config/game.json`: per-game and general game settings.
4. Start vuretro again. If all is well, you can delete the `.old` copy later; if not, put it back.

Easier, with no files: **Settings ▸ Reset <tab> to defaults** on the three tabs that have it (it leaves the other tabs alone; USAGE section 8). Generated files can be removed and the app makes them again (`runner/Vuretro.app`, `logs/*.log`, `demo.test`; DATA-DICTIONARY section 9), but the app also makes them from nothing, so there is rarely a reason to touch them.

## 5. How to report a bug

Use **Help ▸ Report an Issue…** in the app ([USAGE](USAGE.md) section 10). For a security problem use [SECURITY.md](../../SECURITY.md), not a public issue. Attach:

- what you did, what you expected and what happened (the exact message text);
- vuretro version, operating system and its version, Mac chip (Apple Silicon or Intel) or the GPU;
- the game, its system, and for a Windows game how you added it (disc image, installer, archive);
- the end of `logs/runner.log` (console game) or `logs/native.log` (Windows game), taken right after the failure, because the next launch replaces them;
- for a problem with Steam (Mac): the end of `logs/steam.log` (opening Steam, or Play on a Steam game; `logs/steam.log.1` if Steam was started again since) or `logs/steam-setup.log` (setting it up);
- for a "Some Windows components were not added" card, the game's `native/pc/<game>/winetricks.out`;
- for developers, for a game problem: `logs/runner.log` after starting the app with `RUST_LOG=debug make dev` (not verified by running it); `RUST_LOG=debug make demo` uses the fake core and does not show problems with your game.

Do not attach ROMs, BIOS files or anything with a password or token. Look through a log before sending it: paths contain your user name.

## Open questions

1. Windows and Linux data paths are taken from conventions, not from a run (DATA-DICTIONARY Q-1). The Windows data folder may differ from `%APPDATA%\dev.vuvn.vuretro` (used for one marker file only).
2. Whether `native.log` is written for every Windows game or only for native programs (as `spawn_native` suggests); Wine games may log elsewhere. Not checked.
3. The exact source line of the "already open" message was read from `crates/core/src/service.rs`, not from a running app.
4. The NFS slowness (about 5 fps) comes from the project's notes of the owner's work Mac; no measurement or fix is recorded in the repo. A future performance item should replace the row in section 3.
5. Whether the safe "move aside" reset of `settings.json` loses the ROM folder setting (it does hold it, per DEVELOPMENT) and how the app behaves after that on first start: not run.
6. The version number location for bug reports (About dialog) was not checked.
7. Diagrams that would help: a "where logs and data live per OS" diagram and a "game fails to start" decision flow (for the Designer).
8. Resolved 2026-12-15 (BASE-RETRY, REQ-BASE-04): the false first-launch promise is removed from section 3, and a row now covers the failure card, its reasons, `Retry Windows components` and `winetricks.out`. The words follow `docs/03-design/BASE-RETRY/screen-spec.md`. Still not checked: the text against a real Mac and the merged build (the Tester's PASS is pending); that `winetricks.out` replaces the home folder and data folder and omits the environment was taken from the tech design (D3), not from a run.
