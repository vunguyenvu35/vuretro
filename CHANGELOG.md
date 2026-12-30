# Changelog

## Unreleased

### Fixed
- **PC games:** when vuretro closed or crashed during the install of a Windows game, what was installed so far stayed on the disk for ever. **Disk space** now lists it under **Installs that did not finish**, with its size and **Clean**, which asks first; the file or folder you installed from is not touched, and nothing is cleaned by itself. Clean refuses while the installer may still be running. An install that an earlier version of vuretro left behind is listed only once it is more than 24 hours old. Installing under the name of a listed install says that it did not finish; when it is not listed, the message says only that the folder is still there. When vuretro cannot write to its data folder, an install no longer starts, and the message says why (WIZ-ARCHIVE-CRASH). Checked with automated tests, and in headless Chrome with sample data; not yet tried with a real install.
- **PC games:** when you add **A game that is installed already** and its folder holds no game program, vuretro says so at once, before anything is fetched or copied; a folder that also holds vuretro's own files, such as your home folder, is refused, and links in the game's folder that lead to the folders around it are not copied (WIZ-ARCHIVE). Checked with automated tests and made-up files only; not yet tried with a real game.
- **PC games:** a game whose name holds a word like "patch" or "config" (Dispatch, Patchwork) is no longer taken for a setup helper. An archive that holds only such a game can be added; beside an installer or another game vuretro asks which one it is, unless the name of the archive tells; and for such a program in a folder with its data, **A game that is installed already** is chosen first (WIZ-ARCHIVE). Checked with automated tests and made-up files only; not yet tried with a real game.
- **PC install wizard:** when an archive holds more than one thing that could be the game, for example an installer and an installed game, the wizard now asks which one it is, with the likeliest one chosen already; before, it stopped with a message. Mouse, arrow keys and gamepad work in the list. **None of these**, choosing another file and leaving the wizard remove the unpacked files, and the window no longer stands still while they are deleted. When the size of an archive cannot be read, the size that is assumed now includes the spare room vuretro asks for; small files are shown in KB (WIZ-ARCHIVE). Checked with automated tests on made-up archives, and in headless Chrome with sample data and a made-up gamepad; not yet tried in the real app or with a real game archive.
- **Back up… and Restore…:** the shared memory cards of Dreamcast and PS2 are now in a backup, with the tick **Saves and save states of console games**. vuretro cannot start games of these two systems yet, so this keeps cards that you put there yourself. Before a restore, the question says that whole cards are replaced, also with saves made after the backup; a damaged card is not restored, and an old card that the copy made before the restore could not hold is kept in the `backups` folder. The page now says plainly that the saves of Windows, Steam and native games are not in a backup. What was left out, not restored or kept stays on the screen until you close it. While a game is open, no backup or restore begins, and no game starts until one is done. A backup with a card in it cannot be restored with an earlier version (BACKUP-SYSTEM-1, BACKUP-WORDS-1). Checked with automated tests on made-up cards, and in headless Chrome with sample data; not yet tried in the real app or with a real card.
- **Gamepad:** while a question or another dialog is open, the pad stays inside it: no direction moves to a button of the page behind it, and A never presses one (PAD-CONFIRM-BEHIND-1). Checked with a made-up gamepad in a browser, not yet with a real one.
- **Back up… and Restore…:** a folder or file that vuretro cannot read is no longer left out of a backup without a word. The rest is saved, and a message names what is not in it; if a file already has the chosen name, it stays, and the new backup goes beside it as "(not complete)". Before a restore, the question says what the backup lacks, and the restore is refused, with nothing changed, when it would replace something that could not be copied first. The copy made before a restore now also has your cover pictures when the backup has some (BACKUP-SAVES-SKIPPED-1). Checked with automated tests only; not yet tried in the real app or with a drive taken out.
- **Back up…:** a new backup never harms an older one of the same name. It is written beside it, read back, and only then takes its name; before, a full disk or a file that could not be read deleted the older backup. It needs room for both for a moment. When a backup fails, the message says why, what to do, and that the older backup is unchanged; when the copy before a restore cannot be made, it says that nothing was restored (BACKUP-OVERWRITE-1). Checked with automated tests only; not yet tried in the real app, on an external drive or a network drive.
- **PC games (Mac):** the window of Guilty Gear -Strive- goes to the middle of the display it opened on, between the menu bar and the Dock, a few seconds after it opens, also when it opens late (up to 10 minutes after the start). Choose **Windowed** once in the game's own display settings first, and allow Accessibility when macOS asks. A window too high to stand above the Dock is placed right below the menu bar; one that does not fit there is made as big as the screen, as before. If the game puts the window back, vuretro moves it once more and then leaves it. Other games are not changed (WIN-41). Checked with automated tests only; not yet checked on a real run.
- **Quitting (Mac):** Cmd+Q and **Quit Vuretro** in the menu now close vuretro's Steam too, as closing the window already did. While an archive of a Windows game is being unpacked, quitting or closing the window asks first; what an interrupted unpack left behind is removed at the next start, and an app update can be installed only when the unpack is done; **About** then says "Could not install", no longer "Could not check", when an update cannot be installed (WIZ-ARCHIVE). Checked with automated tests only; not yet tried in the real app.
- **Mega Drive, Master System and Game Gear:** games of these systems start again; before, the game closed at once, because its core says in a way that vuretro did not expect that a cartridge has no discs to change (GENESIS-CRASH-1). Checked with automated tests, and with one build of the real core and made-up games without a window; not yet tried in the real app or with a real game.
- **PC games (Mac):** after you start a Windows game, only a window that is proven to be that game's is brought to the front, centred or made as big as the screen; before, an open Steam window, or the window of another Windows game, could be taken for it. A console game no longer brings any Windows program to the front. When no window is proven to be the game's within a minute, the game runs on, its window may be behind vuretro (click its icon in the Dock), and `logs/native.log` says so (RAISE-WRONG-WINE-1). Checked with automated tests only; not yet tried with a real game or with Steam open.
- **PC games (Mac):** a Windows game that is started by its own launcher is no longer closed when the launcher ends. "Playing" stays on, Stop works, and the play time counts until the game itself ends; before, vuretro took the end of the launcher for the end of the game and stopped it. Crash reporters and other helpers that stay behind are waited for at most 5 seconds and then ended. A program that vuretro does not know keeps "Playing" on until it ends or you press Stop; only one that has hardly used the processor (under 1 % of one core) since the launcher ended, and was not seen with a window, is left alone, some 10 minutes after the launcher or the game ended: "Playing" goes off and the program is not closed. A game that has done more than that, or was seen with a window, is never let go, however long it is paused. An ordinary game ends as before, within a few hundredths of a second (PC-HANDOFF-1). Checked with automated tests, and with real Wine and small test programs in the place of the launcher and the game; not yet tried with a real launcher or a real game.
- **Console games, your saves:** what you save in a game is now in its file about 4 seconds later (before: up to 30 seconds), and the file is always whole: a crash or a full disk in the middle of a save leaves the old one. The save from the last two starts of a game is kept beside it (`<game>.srm.bak` and `.srm.bak2` in the `saves` folder), also when a game erases its save. When a save cannot be written, the title bar of the game says so until it works again. A save that is there but cannot be read now stops the start of the game with a message, instead of being replaced by an empty one (DATA-SAFE-SAVES-1). Some systems write their own save files (for example DS, Dreamcast, PS2, PSP and 3DS); those are not covered. Checked with automated tests and a made-up core only; not yet tried with a real game or in the real app.
- **Console games, Carry on where I left off:** it no longer brings back an older save. After a crash the game starts from its own last save, when it may have saved since, and the title bar says so; the older place is kept as `<game>.stateauto.old`. **Dreamcast and GameCube games no longer carry on,** because an old place could bring back old saves of other games too; their save slots still work (DATA-SAFE-SAVES-1). Checked with automated tests and a made-up core only.
- **PC games:** changing a game's renderer now takes effect fully at the next Play: Wine's own graphics files come back, going back to an earlier renderer works, and a game that has a mix from earlier changes is put right by itself. A file that vuretro did not put there is kept or left, never lost. When DXVK or another part cannot be added, a card says so after the game has ended and the next Play tries again; when DXMT cannot be set up, the message names it; `logs/renderer.log` tells what was changed (REN-04). Checked with automated tests on made-up files, and in headless Chrome with sample data; not yet tried with a real game or in the real app.
- **Library and settings:** vuretro now says so when its library or settings file was damaged or cannot be opened, and when your last changes are not saved, for example because the disk is full: a card says what is missing, why, and what to do, and **Show in folder** shows the copy that was kept. What could not be saved is tried again at your next change and once more when you close vuretro. A folder that you linked while the settings could not be saved no longer lets **Disk space** offer its Windows games, with their saves, for cleaning after a restart. Checked with automated tests, and in headless Chrome with sample data only; not yet seen in the real app.
- **Library and settings:** one damaged entry no longer makes the whole library or all settings read as empty: the rest is kept, and a copy of the damaged file goes to the `damaged` folder of the data folder before anything is written over it. A save is always whole: when it fails, the old file stays. A file that could not be read, or that was away when vuretro started, is not written over (SEC-AUDIT-1.3, SEC-AUDIT-1.2). A save that fails is so far told only in `logs/data.log`. Checked with automated tests on made-up data only; not yet tried in the real app.
- **PC games:** when a linked folder is unlinked or no longer known, **Disk space** no longer offers its Windows games, with their saves, for cleaning; **Clean** deletes a folder whole or not at all; restoring a backup changes the library and the settings last, and is refused when those games could not be protected first (SEC-AUDIT-1.3). Installing a game under the name of a folder that is still there is refused, and the message says where that folder is. Checked with automated tests only.
- **PC games:** **Disk space** no longer offers the folder of a Windows game, with its saves, for cleaning while any game folder cannot be read whole: a folder that macOS or its permissions keep closed, a drive that is not plugged in, a link that leads nowhere, or an empty linked folder; **Clean** refuses then too. The games come back by themselves when the folder can be read. `logs/data.log` says which folder or link it is; the page does not yet (SCAN-UNREADABLE-1). While it is so, folders that really were left behind are not offered either. Checked with automated tests on real folders and a small disk image only; not yet seen in the real app.
- **Steam (Mac):** after you press **Open Steam**, or **Uninstall in Steam**, a card now says that Steam is opening until Steam's window is there, says when it takes longer than usual, and says plainly when Steam did not open, with **Open Steam** to try again and the log when there is one; the sign-in window says the same (STEAM-STARTING-1). Before, nothing showed during that minute. Checked with automated tests, in headless Chrome with sample data, and with one real start of Steam outside the app; not yet seen in the real app.
- **Steam (Mac):** the first start of Steam, for example after an update of vuretro, no longer comes with a second Dock icon because Wine was slow to start: a setting that was not written in time is written again before Steam starts, about a second later, and `steam.log` names one that is still missing; the next start writes it (DEF-035). Checked with automated tests, and with real starts of Steam outside the app; not yet seen in the real app.
- **Steam (Mac):** when Steam has to run without vuretro's fix for the Dock and menu bar, a short notice now says so once, and how to bring the fix back (DEF-034). Checked with automated tests, and in headless Chrome with sample data only; not yet seen in the real app.
- **Steam (Mac):** a background process left over from an earlier Steam session no longer makes Steam run with two Dock icons and the menu-bar item: vuretro ends it before it starts Steam, and quitting vuretro or removing Steam leaves none behind. Other Windows games and apps are not touched. Pressing **Open Steam** again while Steam is still starting no longer starts it twice, and quitting in that moment stops the start, also during the setup. The first start after an update can take a few seconds longer (DEF-034). Checked with automated tests on a made-up process list and on two harmless test processes only; not yet tried with a real Steam or a real leftover.
- **PC games:** when a fault inside vuretro stops the setup of a Windows game after you press Play, or **Retry Windows components**, the "Setting the game up…" card now goes away and a plain message says to try again, instead of a card that stays and a technical message (PANIC-CARD-1). Checked with automated tests and a forced fault only; not yet seen in the real app or with a real game.
- **PC games:** when **Run the disc's installer…** fails because of a fault inside vuretro, the "Setting the game up…" card now goes away and a plain message says to run the installer again, instead of a card that stays and a technical message (DEF-033). Checked with automated tests and a forced fault only; not yet seen in the real app or with a real installer.
- **Console games:** Stop now closes the game the way closing its window does, instead of cutting it off: what you saved in the game up to that moment is kept, also on systems that write the save only when the game is closed (such as Neo Geo Pocket, Lynx and Saturn), the place to carry on from is saved if you switched that on, and the play time is counted to the end. A game that does not answer is ended after 3 seconds, one that cannot finish closing after 10; pressing Stop again changes nothing. Windows and Steam games stop as before (DATA-SAFE-SAVES-1, first part). Checked with automated tests and a made-up core without a window only; not yet tried with a real game or in the real app.
- **PC games:** a disc or disc image whose `autorun.inf` names its installer with a space after the equals sign (`open = setup.exe`) no longer makes the installer search fail, and an installer named in quotes is found (DEF-030). Checked with automated tests on made-up folders and disc images only; not yet tried with a real disc or in the real app.
- **Macros:** a long macro name with accented letters or emoji no longer stops all macros from being saved and loaded; a name keeps up to 60 characters, whatever the letters (DEF-029). Checked with automated tests on real files in a temporary folder only; not yet tried in the real app.
- **Macros:** Macros of games with a dot in their name (such as Dr. Mario) are now kept and shown. Macros made for such a game before this version have to be made again; some may show up under another game with a shorter name, where you can delete them. Macros of games with accented capitals in their name (such as POKÉMON) now play (DEF-024, DEF-025). Checked with automated tests on real files in a temporary folder only; not yet tried in the real app.
- **Steam (Mac):** vuretro's Steam now shows one icon in the Dock instead of two, only while Steam has a window (it goes about two seconds after you close the window, and stays while Steam is minimized or hidden), and no item in the menu bar, so its menu-bar menu that would not close is gone; open Steam with **Open Steam** and quit it from Steam's window menu or by quitting vuretro. It is set up by itself through a small change to Wine's Mac driver used only by vuretro's own copy of the engine for Steam; if that copy cannot be made, Steam runs as before. Checked with automated tests and, on one Mac with one Steam build, 32 scripted closes of Steam's window; in the packaged app on that Mac the user closed it with its own button three times and the icon went each time; minimizing, hiding, full screen and games are not yet checked with this build (STEAM-TRAY-1, STEAM-DOCK-2).
- **Steam (Mac):** **Open Steam** now lets Steam's window come in front of vuretro and take the keyboard on macOS 14 and later, also when Steam takes a while to start (up to a minute); if you go to another app in the meantime, nothing is taken from you (STEAM-DOCK-2). Checked with automated tests at code level only; not yet tried with Steam.
- **Library, Settings and Controls:** "Settings for this game" lists the settings of a console game again instead of being empty (DEF-015). Settings, key bindings, macros and cheats are no longer offered for Windows and Steam games, which they never reach; Controls and Macros say that Windows games use the controls set inside the game, and what was saved for one is kept (DEF-018, DEF-019). Checked with automated tests and in headless Chrome with sample data only; not yet seen in the real app or with a real Windows game.
- **Settings, Controls and Macros:** when the chosen game is removed from the library, the page goes back to All games (Every game on Macros) and saves nothing more for the removed game (DEF-021). Checked with automated tests and in headless Chrome with sample data and a simulated gamepad only; not yet seen in the real app.
- **Settings and Controls:** the pink light under the Display preview fades softly instead of starting with a hard line through the size label, and "Applies to" on Controls no longer sits against the text above it (DEF-RESHOOT-03, 04). Checked with automated tests and measured in headless Chrome with sample data only; not yet seen in the real app.
- **Settings:** the bar under the chosen tab has its full 2 px, switches, the preview and confirmation boxes no longer move when the system asks for reduced motion, and long folder names in Disk space end in "…" instead of running under the size (DEF-DSPEC-01, 02, 04). Checked with automated tests and measured in headless Chrome with sample data only; not yet seen in the real app.
- **PC games and Steam (Mac):** a Windows game or a Steam game opened from vuretro now takes keyboard input at once, without a click on its window, on macOS 14 and later (STEAM-KEYFOCUS-1). Checked with automated tests at code level only; not yet tried on a real game (the stakeholder checks it on a build from `main`).
- **App:** gamepad navigation, the game menu, cover updates and download progress work again; a missing import stopped them at start. Checked with automated tests and headless screenshots of the page with the mock and a fake gamepad only; not yet tried in the real app or with a real gamepad.
- **PC games (Mac):** making the Windows for an engine such as Sikarugir 10.0 now stops Wine's server with the engine's own libraries, waits up to 10 seconds for the new Windows to be saved, and a failed install log now also holds the output of that step. Checked with automated tests on fake engines only; the effect on the real Dragon Ball install is not yet verified (the cause is a hypothesis from otool and logs).
- **PC games:** when an installer crashes, the progress text now says "The installer crashed (exit status: N)" with the crash line from Wine's log, and the variable `VURETRO_WINEDEBUG` now also sets the Wine debug channels of installer runs (defaults unchanged), so the log can carry more detail; the installer's log file is written through one handle, so its two output streams no longer overwrite each other. Checked with automated tests only; no real installer or Wine run, and the Dragon Ball install failure is not yet explained.
- **PC games:** a failed game install now keeps a log (`install-*.log` in the logs folder) to show what went wrong, and a long installer is no longer cut off after 10 or 20 minutes: it is ended only when it stops making progress. Checked with automated tests only; no real Wine install was run, and the cause of the DRAGON BALL Sparking ZERO failure is not yet known.
- **PC games (Mac):** a Windows game that cannot get its components (fonts or runtimes) no longer retries them on every launch; the card now says why, the game starts without them, and **Retry Windows components** in the game's menu tries again; the helper tool they need is fetched automatically, with nothing to install. Checked with automated tests only; not yet tried on a real BlazBlue launch (the first launch fetches the tool; the macOS quarantine check of the downloaded tool and both CPU types are untested).
- **PC games, first launch:** the "Setting the game up…" card now shows a plain sentence instead of the raw winetricks output, no longer overflows its edge, and keeps its compact 350 px size. Tested headless with automated tests only: no screenshot was taken, the widths are derived from the CSS; not yet looked at on a real first launch.

### New
- **One game at a time:** from the press of Play until the game has ended, the other games are locked and say which game is open or starting, in the library, on Home, in the game menu, for native games and in the wizard. On Home the open game's button is **Stop game**, which asks first; pressing another game takes you to the open one. The app no longer forgets the open game when its page is loaded again, and a Windows game that is still being set up counts as starting (PLAY-LOCK-01). Checked with automated tests and in headless Chrome with sample data only; not yet seen in the real app, with a real game or with a real gamepad.
- **Steam (Mac):** Add games now has **Set up Steam…**: the app sets up the Windows Steam client by itself (engine, Windows version, the Steam installer from Valve), you sign in in Steam's own window, and the same row then reads **Open Steam**; Settings, Data shows the space Steam uses and has **Remove Steam…**. Not released yet: it ships together with the Steam library part (CD-032). Checked with automated tests and headless screenshots of the page with the mock; sign-in and Steam's window drawing were seen on one Mac (Sikarugir 10.0) in the team's test setup, not through the app's own button. Known gaps: while Steam runs, the app still shows it as stopped (fixed in a later part); Steam's menu-bar menu cannot be closed once opened (STEAM-TRAY-1); Steam's Store tab does not load on networks that block the Steam store.
- **Steam (Mac):** games installed through Steam now appear in the library under PC (Windows) with their Steam titles, are locked while Steam updates them, can be uninstalled in Steam from their menu, and new ones show up by themselves. Not released yet: it ships together with Play for Steam games (CD-032, CD-033). Checked with automated tests (on Steam files shaped like a real install) and headless screenshots of the page with the mock; not yet seen in the real app with a real Steam library. The guide (PC-INSTALL.md, "Steam") now says how to close Steam's menu-bar menu, which does not close on a click outside or Esc (STEAM-TRAY-1).
- **Steam (Mac):** a Steam game now starts from vuretro's own Play: the app starts Steam when it is not running and shows a wait card until the game opens, Stop ends the game while Steam stays open, and a Steam that is running is shown as running instead of stopped. Not released on its own: it ships together with the Steam library (CD-032). Checked with automated tests, headless screenshots with the mock, and three Plays of one real Steam game on one Mac, where the app used 0.87 % of one core while the game ran; other games and other Macs not tried.
- **PC games:** a Windows game that closes by itself within 15 seconds now shows a card that says so and why when the cause is recognisable (for example, an OnlineFix copy that needs the Windows Steam client running), with the path of its log (`logs/native.log`) and a Show in folder button. Checked with automated tests and headless screenshots of the page with the mock only; not yet seen on a real game that quits, nor in the app's own window, on one Mac only (Linux and Windows not run).
- **DRAGON BALL Sparking ZERO** (Windows, on a Mac) can now be started in Direct3D 11 mode (`-dx11`) as an EXPERIMENT, to be drawn by DXMT (set the renderer to DXMT in the game's settings), and the Play log now has one line saying which renderer and Wine arguments are used. Checked with automated tests only; the game was not run, so it is not known to work, and there is still no recipe for it.
- **PC games:** an install now says first which Wine engine it uses (the default, Wine 10.0 of Sikarugir, or the engine's name), so the install log shows it. Checked with automated tests only; no real install run. Installs still use the profile's engine, while Play may choose another (INST-ENGINE-1).
- **PC games:** they now show the game's own icon, or a generated tile in the game's colour, instead of one generic icon, in the grid, the list, the detail and the Continue card. Checked with automated tests only (headless); not yet seen on a real screen with real games.
- **PC install wizard:** it now accepts .zip, .7z and .rar archives: it unpacks them, checks the free space first, shows progress and has a Cancel button. Checked with automated tests on synthetic archives, on macOS only; not yet tried on a real game archive (the real BlazBlue run is still to come). rar was not tested end to end.
- **PC game archives:** unpacking is now one safe, stoppable routine for zip, 7z and rar: it can be cancelled, reports progress, refuses archives that are too big or have links or unsafe names, never overwrites a file, and works in a staging folder. Not yet visible in the wizard (a later step). Checked with automated tests on synthetic archives, on macOS only; rar was not tested end to end; not tried on the real 17 GB archive.
- **PC game archives:** an archive that holds the game folder beside loose notes or scene folders (readme, Crack, DirectX and the like) now unpacks as the game, with the notes and scene folders left out. Checked with automated tests on synthetic archives only; not tried on a real archive.
- **PC game archives:** before a big .zip is unpacked, the app now checks that the disk has room for it and says how much is needed and how much is free; the wizard no longer promises "a minute or two" and shows the size of a big archive and says it can take a long time. Checked with automated tests only; not tried with the real 17 GB archive or on a full disk.
- **PC game archives:** a .zip that uses zstd compression (for example BlazBlue Centralfiction from AnkerGames) can now be unpacked, like a normal zip. Checked with automated tests on macOS only; the real 17 GB archive and Windows and Ubuntu builds are not tried.
- **PC install wizard:** it now says that a .zip, .7z or .rar game is added with Add games in the library (the installer picker still lists only exe, msi and iso). Checked with automated tests only, not yet on a real screen.
- **Home:** a System button in the top bar ("System: All") narrows the shelf, the search and Continue to one system, such as PC (Windows) or Neo Geo; it works with mouse, keyboard and gamepad, lists only systems that have games, and is forgotten when the app closes. Checked with automated tests only, not yet on a real screen or with a real gamepad.
- **Home:** the selected game now sits in a fixed frame at the left of the shelf, also while you drag, and the whole Home is smaller to suit a desktop screen (text stays at least 14 px; 24 px body only at 1920x1080 and up). Checked with automated tests only, not yet on a real screen.
- **KC Ultimate Masters** (Windows, on a Mac) now opens directly in a titled 800x600 window (started with `-win`), centred by macOS, with one Dock icon instead of two and no virtual desktop. Its full screen mode cannot fill the display: the Mac has no 800x600 mode. The game still crashes now and then a few seconds after it starts (not fixed). Not yet checked in the app.
- **Guilty Gear -Strive-** (Windows, on a Mac) starts in a window of its own, not on a borderless desktop; pick Windowed once in the game's Display options. The list is `data/game_windows.json`; other games are not changed. Not yet checked on screen.
- **Native games** in the sidebar: games that are programs of their own (not run by a core) can be added from their folder, or found by themselves from a `game.json`, and started from the library.
- **Road Rash:** one button sets the native port up from your own PC disc: it fetches the source of the port, builds it on your computer, reads the game's data from the disc and adds the game with a cover. See Using vuretro.
- **PC (Windows)** system: put a Windows game's disc image in a `pc` folder and press Play. Wine is fetched the first time like a core (checked against a fixed SHA-256), the game is set up from your disc and runs in a window with the title bar and buttons of the Mac (cnc-ddraw, fetched and checked). Any disc is tried (best-effort, with a **Stop** button while it plays); Road Rash (1996) is known and set up for what it needs, with its Dock icon redrawn as a Mac icon (other games get the app icon with the PC badge when their program can be patched). On Windows the disc image is mounted and the game runs directly (not yet tried on Windows). What each game needs is in a data file of recipes (registry, stand-ins, libraries from `winetricks`, DXVK for Direct3D 10/11); a disc can be installed with **Run the disc's installer…**. A recipe can ask for its window to be zoomed to the screen (Accessibility permission, asked the first time). Wine's CD drive is `R:` (it gives `D:` to any disc mounted on the computer).
- **Windows games, by computer:** the app reads the graphics of the computer and suggests the renderer that can run on it (DXVK is not suggested on a Mac with an AMD or Intel GPU, where it cannot start; DXMT, Direct3D over Metal, is suggested on an Apple chip, run by an engine that can: the engine of Sikarugir, chosen by itself, with a copy that has DXMT in its own folders), and says why when it changes the suggestion. Also on an Apple chip: `ROSETTA_ADVERTISE_AVX` when run through Rosetta, and `WINEMSYNC` with the engine of Sikarugir. **D3DMetal:** a game can use the Game Porting Toolkit that you import yourself (not fetched or shipped by the app). A Direct3D 12 game is set to D3DMetal by itself, and the Game Porting Toolkit is looked for (Downloads, mounted images) and imported without being asked. DXMT and D3DMetal are not yet tried with a game.
- **Windows games, known fixes:** a data file (`data/game_fixes.json`) says what to set in a known game so that it runs well on a Mac that runs it through Rosetta; it is set once (the game's own settings are not touched again after that). Need for Speed: Most Wanted (2012) has its reverb turned off, which made its sound stutter like a scratched disc.
- **Disk space:** the copies of an engine that the app makes for DXMT are kept in a folder of their own (`engine-copies`, no longer listed among the engines you add) and are taken away by themselves when nothing uses them any more (the engine is gone, or DXMT was updated); one is made again in a moment when a game needs it.
- **Disk space** page in Settings: what each Windows game, engine, system, the cores and the saves take; what is made again (engine copies, Windows templates, logs) can be cleaned with one button, and the copies of an engine that a game is running from are never cleaned.

## 0.1.7

Help, About and Support in the app. Still an early release with unsigned packages.

| System | File |
|---|---|
| macOS (Apple Silicon and Intel) | `Vuretro_0.1.7_universal.dmg` |
| Windows | `Vuretro_0.1.7_x64-setup.exe` or `Vuretro_0.1.7_x64_en-US.msi` |
| Linux | `Vuretro_0.1.7_amd64.AppImage`, `.deb` or `.rpm` |

### New
- **Help ▸ About Vuretro** (also in Settings ▸ Help and support): the version, what Vuretro is, and links to GitHub, Report a bug, License and Ko-fi.
- **Help ▸ Support Vuretro…**: how to support the project on Ko-fi, and other ways to help. Vuretro is free; nothing in the app is locked behind a donation.
- The app opens only the project's own pages (its GitHub and Ko-fi). Any other address is refused.
- **For contributors:** issue forms for bug reports and feature requests (they ask for the version, system, game and `runner.log`, and tell people not to attach ROMs or BIOS files), a GitHub Sponsor button, and a Support section in the README.

## 0.1.6

Sharper and smoother pictures for 2D games. Still an early release with unsigned packages.

| System | File |
|---|---|
| macOS (Apple Silicon and Intel) | `Vuretro_0.1.6_universal.dmg` |
| Windows | `Vuretro_0.1.6_x64-setup.exe` or `Vuretro_0.1.6_x64_en-US.msi` |
| Linux | `Vuretro_0.1.6_amd64.AppImage`, `.deb` or `.rpm` |

### New
- **Smooth pixels (Scale2x):** a filter that doubles the picture and rounds the stairs on diagonal edges without blurring or adding colours, for 2D pixel art. Turn it on in Settings or with `Shift`+`F9` in a game; it can be set per system or per game and combines with the CRT scanlines and the LCD grid. It is skipped for tall, detailed pictures.
- **Recommended look:** pick a system in Settings and press **Use the recommended look**. It turns on whole-number scaling (sharp pixels) plus the LCD grid for handhelds (Game Boy family, Game Gear, Lynx, Neo Geo Pocket, WonderSwan, Nintendo DS) or CRT scanlines for TV and arcade systems. Nothing changes until you press it, only those settings are touched, and it can be undone.

### Fixes
- With **Whole-number scaling** on, turning Smooth pixels on could make the picture smaller (a window of 3× came out 2×). The picture now keeps the size it has without smoothing, and the scanlines and LCD grid keep their cells on the smoothed picture. At an odd size the smoothed pixels are 1 or 2 screen pixels wide in turn.

Earlier versions are listed below. How to use the app: [docs/09-user-guide/USAGE.md](docs/09-user-guide/USAGE.md).

## 0.1.5

More to play with and a few Neo Geo and arcade improvements. Still an early release with unsigned packages.

| System | File |
|---|---|
| macOS (Apple Silicon and Intel) | `Vuretro_0.1.5_universal.dmg` |
| Windows | `Vuretro_0.1.5_x64-setup.exe` or `Vuretro_0.1.5_x64_en-US.msi` |
| Linux | `Vuretro_0.1.5_amd64.AppImage`, `.deb` or `.rpm` |

### New
- **Arcade coins:** *Insert a coin when Start is pressed* (Settings, on by default). Neo Geo and MAME games ignore Start until a coin is in; now Start puts the coin in first and then starts the game. Off for consoles.
- **Neo Geo BIOS mode** is picked from your `neogeo.zip` (AES if it has the AES BIOS, otherwise the Universe BIOS), so the long system check is skipped.
- **Core options** now work for cores that announce their options only after a game is loaded (FBNeo had an empty screen), and show the values Vuretro really uses.
- **Speed:** hold `Tab` to fast-forward, `F1` to keep it on, `Shift`+`F1` for slow motion; the speed is set in Settings. Sound while fast-forwarding is optional.
- **Carry on where I left off:** the game is saved when you close it and loaded the next time (Settings).
- **Full screen** (macOS and Windows) and **whole-number scaling**; an **LCD pixel grid** next to the CRT scanlines.
- **Gamepad shortcuts:** hold Select and press another button to save, load, change slot, fast-forward, rewind, pause, take a screenshot or quit.
- **Gamepad vibration** (Windows and Linux).
- **ROM patches:** right-click a game, **Apply patch…** (IPS, UPS, BPS) adds a patched copy and leaves the original alone.
- **Library:** *Continue playing* and the details panel follow the chosen system. Previews are made only for the games on screen, a game keeps the picture it has, and closing a game keeps its last picture.
- **macOS:** the game window no longer shows a generic "exec" icon in the Dock.
- **Docs:** a section on how two people can play.

### Fixes
- The **Swap player 1 and 2** button on Controls lines up with the player cards.

Features from earlier versions are listed below. How to use the app: [docs/09-user-guide/USAGE.md](docs/09-user-guide/USAGE.md).

## 0.1.4

New since 0.1.3: backup and restore, a better choice of preview pictures, and a crash fix for the arcade core. Still an early release with unsigned packages.

| System | File |
|---|---|
| macOS (Apple Silicon and Intel) | `Vuretro_0.1.4_universal.dmg` |
| Windows | `Vuretro_0.1.4_x64-setup.exe` or `Vuretro_0.1.4_x64_en-US.msi` |
| Linux | `Vuretro_0.1.4_amd64.AppImage`, `.deb` or `.rpm` |

- **Backup and restore** (Settings): one zip with settings, favorites, collections, controls, cheats and optionally saves and cover pictures; restoring first saves a copy of the current state. **Export** the game list as CSV.
- Import: BIOS files found in an imported folder, or picked by mistake as a game, are now installed as BIOS.
- **Previews:** a game that did not start properly (corrupted picture, flat stripes, FBNeo's "romset is missing files for this version" error page, static) no longer gets that picture as its preview; it gets none, so the title shows instead. **Make all previews again…** (right-click in the library) redoes the existing ones.
- Cores that assume the frontend offers a log function no longer crash the runner (MAME 2003-Plus did).
- Fixes: list header overlapping game rows, readability of secondary text, text shown wrongly on Controls and the Install button.

## 0.1.3

Same features as 0.1.2 (see below); the app is now named **Vuretro** (capital V) in its window title, menu, Dock and installer file names. The 0.1.2 packages keep the old lower-case names.

| System | File |
|---|---|
| macOS (Apple Silicon and Intel) | `Vuretro_0.1.3_universal.dmg` |
| Windows | `Vuretro_0.1.3_x64-setup.exe` or `Vuretro_0.1.3_x64_en-US.msi` |
| Linux | `Vuretro_0.1.3_amd64.AppImage`, `.deb` or `.rpm` (package names may stay lower-case) |

Still an early release with unsigned packages; see the notes for 0.1.2 for what is and is not tried yet.

## 0.1.2

A big step from the first builds: many more systems, a core installer inside the app, and per-system and per-game settings. **This is an early release.** Only SNES and Game Boy Advance have been played, and only with test ROMs; the other systems are set up but not yet tried with real games. Packages are **not signed**, so macOS Gatekeeper and Windows SmartScreen will warn when you open them.

### Install

| System | File |
|---|---|
| macOS (Apple Silicon and Intel) | `vuretro_0.1.2_universal.dmg` |
| Windows | `vuretro_0.1.2_x64-setup.exe` or `vuretro_0.1.2_x64_en-US.msi` |
| Linux | `vuretro_0.1.2_amd64.AppImage`, `.deb` or `.rpm` |

On first start open **Cores & BIOS**, press **Install** on the systems you want, add the BIOS files they need, then **Import ROMs**. No terminal needed. Full guide: [docs/09-user-guide/USAGE.md](docs/09-user-guide/USAGE.md).

### New

**Systems**
- 21 systems are set up (was 4): NES, Game Boy, Game Boy Color, Genesis, Master System, Game Gear, PC Engine, Atari 2600/7800/Lynx, Neo Geo Pocket, WonderSwan, Virtual Boy, Sega 32X, Nintendo DS, Sega Saturn and arcade (MAME), besides Neo Geo, PlayStation, SNES and GBA.
- Systems can have more than one core; pick one per system on Cores & BIOS.
- Multi-disc games: press **F11** to change disc.
- N64, PSP, GameCube, PS2 and 3DS are listed behind a switch, **off by default**. The card shows whether your computer (memory and processor cores) is likely to cope, and asks before turning one on. **These games cannot be played yet**: the 3D renderer is not in this version.

**Playing**
- Save slots with a picture each; start a game from any slot in its details.
- Rewind (hold **Backspace**; switch it on in Settings).
- CRT scanlines (**F4**).
- Cheat codes per game, and a core options screen.
- The window title shows **(slow: about N fps)** when your computer cannot keep up with a game.
- Settings (window size, CRT, rewind) and key bindings can be set **per system and per game**, from the **Applies to** box on Settings and Controls.

**Library**
- Official game names and duplicate detection from No-Intro or Redump DAT files you add.
- Collections, shown in the sidebar.
- Cover art: your own images, or downloaded from libretro-thumbnails (off until you switch it on, because it sends game names to that server). ScreenScraper is supported if you have an account, but needs developer credentials the project does not have yet.
- The whole app can be driven with a gamepad.
- The sidebar can be resized by dragging its edge; slimmer scrollbars.

### Not yet
- 3D systems (see above), Sega CD, DOS and Amiga.
- Fullscreen and shaders (the window is still a simple one).
- Auto-update, signed installers, Flatpak.
- Rumble and rebinding the in-game hotkeys.

### Known limits
- Arcade games need a ROM set that matches the core's version, or they will not start.
- Saturn may be slow on the software cores.
- Light-gun games have no gun input.

Report problems with the text of `runner.log` from the vuretro data folder.

## 0.1.0 – 0.1.1

First builds, tagged while the release workflow was being set up. 0.1.1 is the first one with a macOS package.
