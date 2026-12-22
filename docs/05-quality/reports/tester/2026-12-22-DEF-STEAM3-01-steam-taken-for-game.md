---
id: DEF-STEAM3-01
status: draft
date: 2026-12-22
author-role: tester
sources: tech design docs/03-design/STEAM-1/tech-design.md 4.2 step 1 ("a game (program under a known `steamapps\common\<installdir>\`)") and 6.3; crates/library/src/adapters/steam_play/{matching.rs,mod.rs} at 61e1e1b; slice 2 crates/library/src/adapters/steam/library.rs at 358ea8e (`inside`, `valid_install_dir`)
links: STEAM-1 slice 3; TEST-STEAM-1-S3-r1; test plan 3.3 F3
---
Role: tester

# DEF-STEAM3-01 — Steam's own processes count as the game when the resolved install folder contains Steam's folder, and Stop then signals them
- Severity: minor. It needs a link inside the prefix, and only Steam's processes in vuretro's own prefix are hit. The `..`, empty and absolute `installdir` cases are refused. Priority (PM): P2 (proposed: cheap to fix before merge)
- Commit: 61e1e1b (code 6f8e497)   Environment: macOS Darwin 27.2, fake machine (`FakeSys`), no Wine/Steam   Frequency: always for such a folder
- Found in: r1, extra cases `tx_steams_ui_is_never_the_game`, `tx_classify_order_with_a_folder_above_steam`, `tx_an_install_folder_above_steam_never_makes_steam_the_game`   Owner: Engineer   Status: new

## 1. Steps to reproduce
1. In the extract of 61e1e1b, add the extra tests below to `crates/library/src/adapters/steam_play/tests.rs`. The fakes are the Engineer's own, so this is a test-only change.
2. Case A: `PlayGame.install_dir = <prefix>/drive_c/Program Files (x86)/Steam/steamapps/common/bin`, where `canonical()` resolves it to `<prefix>/drive_c/Program Files (x86)/Steam/bin`. This is what happens when `steamapps/common` is a link to Steam's folder. Slice 2 follows such a `common` link when it stays inside the prefix, and accepts `installdir` `bin` as a plain name. Steam (pid 100), its UI (pid 101) and services (pid 102) run, and the user is signed in. Call `launch`, then `stop()` on the game it returns.
3. Case B: call `classify(steam.exe)` with `install_dir = <prefix>/drive_c/Program Files (x86)/Steam`.

## 2. Expected result
Tech design 4.2 says a game is a program under `steamapps\common\<installdir>\`, and Steam and its UI are classified as `steam.exe` and `steamwebhelper.exe`. Test plan F3 says the follow rule never treats Steam's own processes as the game. Expected: the launch is refused, or Steam's processes stay `Steam` and `Helper` and nothing of Steam's is signalled.

## 3. Actual result
- Case A: the launch is accepted at once, because Steam's UI is "the game". `stop()` sends `SIGTERM 101`. The calls are `["reg query", "-applaunch 570", "SIGTERM 101"]`.
- Case B: `steam.exe` is classified as `Game`. With such a folder, `steam_running()` never sees Steam, so Play starts a second `steam.exe -silent` and ends with `steamDidNotStart`. Steam itself was not signalled in my runs: `tx_an_install_folder_above_steam_never_makes_steam_the_game` passes for `drive_c/Program Files (x86)`, `.../Steam` and a link to `.../Steam`.
- Not reachable through traversal. The adapter refuses any `..` component, and slice 2 accepts only a plain `installdir`. This needs a link inside the prefix.

## 4. Failing test / test to add
`tx_steams_ui_is_never_the_game` and `tx_classify_order_with_a_folder_above_steam`, in the scratchpad extract `steam-tests/out/x-61e1e1b-extra` (tests.rs, end of the file). Add both to the adapter tests.

## 5. Notes on cause
`classify` checks "under the install folder" before the program name. `inside_prefix` only requires the resolved folder to be strictly inside `drive_c`, not under a `steamapps/common/` parent. Possible fixes, for the Engineer and TA to choose: classify `steam.exe` and `steamwebhelper.exe` by name first, or refuse a resolved folder whose parent is not `.../steamapps/common`, or both.
