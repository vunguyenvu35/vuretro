Role: engineer

# Handoff: Sparking ZERO, try D3D11 + DXMT (experimental, nothing run)

Branch `engineer/sparking-dx11`, worktree `.claude/worktrees/sparking-dx11`, level 1. Head: see the last line of this file's commit message (hash given in the hand-back). Not a PASS confirmation.

## What changed
- `crates/library/data/game_windows.json`: entries for `SparkingZERO.exe` (launcher stub) and `SparkingZERO-Win64-Shipping.exe`, `args: ["-dx11"]`, `why` labelled EXPERIMENTAL / not run.
- `crates/library/data/game_desktops.json`: same two programs, so the game is never started framed (cnc-ddraw `ddraw=n,b` is dropped; meaningless for a 64-bit UE5 title).
- `wine_installer.rs`: new `start()` + `launch_line()`: one log line at Play, e.g. `Starting the game with the renderer: DXMT; Wine arguments: C:\...\SparkingZERO.exe -dx11`.
- No recipe in `pc_games.json` was added (nothing says it works). The renderer stays the person's choice in the game's settings.

## Findings (code)
- `args` of `game_windows.json` apply only in `spec()`'s own-window ("zoom") branch (not framed, program on that list), appended after the program. Framed and desktop branches ignore them; that is why the game is also put on `game_desktops.json` (forces non-framed) and `game_windows.json` (own window, args). Same path as Guilty Gear Strive (own window, DXMT, the person picks Windowed in the game).
- Matching is by file name of `ready.program` (the stub). Static check only (`strings`, nothing run): the stub is `BootstrapPackagedGame-Win64-Shipping`, imports `GetCommandLineW`, `CreateProcessW`; UE's bootstrap stub forwards its command line to the child. NOT verified that it does here. The Shipping exe entry covers the case where the stub is bypassed (or its program is switched to the Shipping exe).
- Renderer of an installed game: the PC game settings (`PcWizard.svelte` Direct3D select) writes `profile.renderer`; `with_profile` puts it over the recipe at Play, and `apply_profile` installs DXMT into the prefix once (mark). Not tried in the UI by me.
- `pe_info::fit_to` clearing the renderer to null only runs at install time (line ~4198), not at Play; whether it also overrides a later manual choice was not traced.

## Tests (written first, commit before the code)
- `the_launch_line_tells_the_renderer_and_the_arguments`
- `sparking_zero_is_started_with_dx11_in_a_window_of_its_own_even_if_set_up_framed` (stub and Shipping exe, no ddraw override, DXMT overrides present)

## Checks
- run: `cargo fmt --all --check` (ok); `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` (ok); `cargo test -p vuretro-library --lib` (504 passed) and `cargo test -p vuretro-runner` (72 passed); same library test on a clean `git archive` extract of the head (504 passed); `git status --porcelain` empty.
- skipped: src-tauri build/clippy (package not selectable with `-p` here; its API is untouched); UI tests/`npm run build` (UI untouched); full suite (not asked).
- not verified: any real launch; that the stub forwards `-dx11`; that the paks hold SM5 shaders; that DXMT draws UE5 at all.

## Steps for the stakeholder
1. Quit vuretro and reopen the rebuilt app (the data files are compiled in).
2. Open the game's settings, set Renderer (Direct3D) = DXMT, save. Press Play.
3. Good result: the log has `Starting the game with the renderer: DXMT; Wine arguments: ...SparkingZERO.exe -dx11`, no `d3d12.dll` load, no `loader_thunks.c ... vkQueueSubmit` assertion, a picture (pick Windowed in the game's options if it opens full screen).
4. If it fails, send `logs/native.log` and a run with `VURETRO_WINEDEBUG=err+all,+loaddll` (start the app with that variable set).
5. Fallback if UE reports a missing shader / SM5 / "shader platform" error: the paks lack the SM5 shaders for D3D11; this route is closed. Then D3D12 needs D3DMetal (the user imports Apple's Game Porting Toolkit) and `renderer: d3dmetal`; remove the two entries from both data files if D3D11 is a dead end.

## Backlog candidates for the PM
- Per-game launch args are honoured only in the own-window branch; make them apply in every branch (and a profile-level args override) so data entries need not steer the window mode.
- Settings could show the args and renderer the game will start with.
- A stale `ddraw.dll`/`ddraw.ini` was installed beside a 64-bit title: cnc-ddraw setup should skip 64-bit exes.
