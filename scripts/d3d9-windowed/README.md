# d3d9-windowed

A stand-in `d3d9.dll` for old 32-bit Direct3D 9 games that ask for a full-screen mode (640x480...)
that macOS does not have. It loads Wine's real `d3d9.dll` and makes every device (and every
`Reset`) a windowed one, so Wine never changes the display mode.

Why: NFS Underground 2 and Most Wanted (2005) start by asking for 640x480x32. Wine's Mac driver
answers `No matching mode found 640x480x32`, the game goes on with a null device and crashes.
With this DLL that message is gone and the game gets further (its log shows GL calls on the
new device).

## Use

```sh
brew install mingw-w64
scripts/d3d9-windowed/build.sh          # makes d3d9.dll next to d3d9.c (ignored by git)
```

Copy `d3d9.dll` into the folder of the game's `.exe` and start the game with
`WINEDLLOVERRIDES="d3d9=n,b"`.

## State (2026-11-30)

An experiment, not used by the app yet. Tried on a M1 Pro, one run each, judged from Wine's log
(nobody saw a picture):

| Wine | Game | Without the DLL | With the DLL |
|---|---|---|---|
| Game Porting Toolkit 3.0-3 (Wine 7.7 of CrossOver) | Underground 2 | `No matching mode found 640x480x32`, null page fault | no display-mode error; then `GL_INVALID_FRAMEBUFFER_OPERATION` ("FBO 0 is incomplete") and an assertion in Wine's `virtual.c` (`alloc_pages_vprot`) |
| same | Most Wanted | same as above | the same two errors as Underground 2 |
| Wine Staging 11.21 (what the app uses) | Underground 2 | crash in `wined3d` | `invalid frame` SEH error very early |

So the display mode is no longer the blocker. The errors that remain are the same for both games,
which points at Wine's windowed OpenGL path on macOS and not at the games. Not tried: whether the
errors come from the DLL forcing windowed mode, the `Reset` hook (never reached), other games.

The games also need things outside this DLL. Underground 2 wants a CD-ROM drive
(`HKLM\Software\Wine\Drives`) and values in
`HKLM\Software\Wow6432Node\EA GAMES\Need for Speed Underground 2` (`Install Dir`, `CD Drive`,
`StreamingInstall=0`, `NotFirstTime=1`).
