---
id: TD-REN-04
status: draft
date: 2026-12-28
author-role: ta
sources: >
  docs/04-wbs/backlog.md (REN-04); docs/06-governance/decisions/CD-046.md; code of main at 23e969a, read only:
  crates/library/src/adapters/{wine_installer,gptk,launcher}.rs, crates/core/src/pcprofile.rs, crates/library/data/pc_games.json;
  branch design/PC-HANDOFF-1 (TD-PC-HANDOFF-1), read only. No app, engine or Wine was started, and no data folder was read
links: REN-04 (docs/04-wbs/backlog.md); docs/04-wbs/context/REN-04.md; PC-HANDOFF-1; SEC-AUDIT-1.3
---
Role: ta

# Tech design: changing the renderer puts Wine's own libraries back (REN-04)

## 1. Does the code do this? Yes, and there is a second fault

Confirmed by reading `wine_installer.rs` and `gptk.rs`. What a game then does was not seen.

| # | Fault | Where |
|---|---|---|
| F1 | A renderer's libraries are copied over Wine's in `system32` and `syswow64`. No code puts them back | `install_dxvk`, `gptk::install` |
| F2 | The mark in `ready` (`dxvk`, `dxvk9`, `dxmt`, `d3dmetal`) means "was copied once", and is never removed. Going **back** to a renderer therefore copies nothing | `apply_profile` |

What is in the game's Windows after a change:

| Change | Files left |
|---|---|
| DXMT, then Wine's own | DXMT's `d3d10core`, `d3d11`, `dxgi`, `winemetal` (the row's case) |
| DXVK, DXMT, then DXVK (F2) | DXMT's files, while the start says "DXVK" |
| D3DMetal, then any other | Apple's `d3d10`, `d3d10_1`, `d3d12`, `atidxx64`, `nvapi64`, `nvofapi64`, as far as the import had them |
| DXVK for Direct3D 9, then Wine's own | DXVK's `d3d9` |

No recipe we ship names a renderer, so only a renderer in a game's profile leads here (chosen by the person, or suggested at the install).

## 2. The rule

1. **The marks say what is in the Windows now.** It is settled when the renderer marks are exactly the wanted one (or none, for Wine's own) and there is no mark `renderer:changing`. Then nothing is done.
2. If not settled, at Play: write the old marks, the wanted mark and `renderer:changing` to `ready` first.
3. **Put back** every library name of all marked renderers, from the engine the game is about to use: `<engine>/lib/wine/x86_64-windows` to `system32`, `i386-windows` to `syswow64`. A name that engine folder does not have (`winemetal.dll`) is removed from the game's Windows. If the engine folder itself is missing, nothing is changed and the log says so.
4. Then fetch and copy the wanted renderer, if there is one.
5. All went well: keep only the wanted mark. Anything failed: the log says it, the marks stay as in 2, and the next Play tries again. The game still starts, as today.

**Games that are wrong today are cured at their next Play:** several marks, or one that is not wanted, is "not settled". No migration.

**Why the engine and not a backup copy:** games set up before this change have no backup, and a backup would be of the engine of that day. DXMT also changes the engine.

**What is removed or overwritten:** only the names in the three `dlls` lists and in `gptk::DLLS`, only in those two folders, and only when a mark says the app put that renderer there. No game file and no save.

## 3. What the person sees
Nothing new on the page. One line in the set-up log: `Putting back Wine's own Direct3D libraries (before: DXMT)`. Changing a renderer needs no reinstall and no step by hand.

## 4. Where it goes

| Place | Change |
|---|---|
| `wine_installer.rs`, new `settle_renderer(paths, env, wanted, ready, done, log)` | the rule. Returns whether `ready` changed |
| `prepare_with`, game already set up | calls it for **every** game, before `refresh`; today `apply_profile` runs only with a profile, so a game whose profile was reset would be missed |
| `prepare_with`, first set-up, and `install_into` | call it once `ready` exists. At the first set-up of a disc a failure still stops the set-up, as today |
| `apply_profile`, `apply_recipe` | their two renderer blocks each go: one place copies libraries |
| `install_dxvk`, `gptk::install` | copy to `<name>.vuretro-new` beside the target, then rename, so a cut copy never carries the real name |

- `launcher.rs`, `spec()`, the ports, the page and `Launch` do not change.
- Stored format: one new mark line in `ready`. Older versions ignore marks they do not know. **No ADR.**
- **Level: 1 proposed** (the row says 2): one adapter, no contract, nothing new to see. The PM decides.
- Performance: settled costs a comparison of strings. A change copies at most about 13 names in two folders; budget 1 s without the download, measured from the log times.
- Other systems: Linux uses the same paths. On Windows `prepare_with` returns before this code.

## 5. Tests
All with a made-up engine, releases and prefix in a temporary folder; each file holds a text that says whose it is. No network, no Wine.

**Must fail first (R1):** `going_back_to_dxvk_after_dxmt_puts_dxvk_in_again`: DXVK, DXMT, DXVK; `system32/d3d11.dll` and `dxgi.dll` hold DXVK's text and `winemetal.dll` is gone. **And R2:** DXMT, then Wine's own: all names hold the engine's text in both folders.

| ID | Case |
|---|---|
| R3 | D3DMetal, then DXVK: `nvapi64`, `atidxx64` gone when the engine has none; `d3d12` is the engine's |
| R4 | An old `ready` with marks `dxvk` and `dxmt`, wanted DXVK: cured, one mark left |
| R5 | Same renderer twice: the second time no file is written (file times) and `ready` is unchanged |
| R6 | The fetch fails after a change: Wine's own files are there, `renderer:changing` is kept, the next call finishes |
| R7 | `ready` with `renderer:changing` and the wanted mark (a crash): done again |
| R8 | The engine has no `x86_64-windows`: no file changes, the log says so |
| R9 | A profile that was reset (none), mark `dxmt`: put back |
| R10 | A file of another name in `system32`, and a game's own `d3d9.dll` in its folder, are not touched |
| R11 | No `syswow64`: only `system32` |

Checks: `cargo fmt --all --check`; clippy and tests of `vuretro-library` and its direct dependents.

**Real machine (no game needed):** the Engineer compares, in an engine and prefix of the team's own, `system32/dxgi.dll` and `syswow64/dxgi.dll` of a fresh prefix with the engine's files. They should be the same bytes (section 7). If not, stop and report before writing the code.

## 6. Order and runs

| Run | Who | Minutes | Content |
|---|---|---|---|
| 1 | Engineer | 45 | the comparison above; R1 and R2 committed failing; the rule; R3 to R11 |
| 2 | Tester | 35 | on a clean extract; tries to break rule 3 (other names, links, missing folders) |

A short spec entry by the BA goes first (15 min): rule 1 to 5 as requirements.

**Shared files:** only `wine_installer.rs` and `gptk.rs`.
- TD-PC-HANDOFF-1 changes `launcher.rs` and `adapters/steam/`, not the functions above. DATA-SAFE-SAVES-1 changes `ProcessLauncher::spawn`. **So REN-04 does not need to wait for either.** The plan's "same file" does not hold for this design.
- Never beside WIN-41 or WIZ-ARCHIVE step 2 (`wine_installer.rs`). WIZ-ARCHIVE-CRASH comes later, in `install_game_logged`.

## 7. Not verified, and choices
- That a fresh prefix holds the same bytes as the engine's folder: knowledge of Wine, not checked here.
- What each wrong mix does to a real game. DXMT's files may be read by Wine as its own kind and replaced by the engine's when loaded (a code comment on `dxmt_engine` says so); then the row's case may do no harm while F2 still starts DXVK without DXVK. D3DMetal was never tried with a real toolkit.
- A real game after the change: for the user's last try, optional (a Direct3D 11 game: DXMT, Wine's own, DXMT).
- A person can add `winetricks` verbs that replace the same names. Not covered.

Choices taken on recommendation, for the final review:

| # | Choice | Other way |
|---|---|---|
| 1 | Libraries come back from the engine, not from a backup | keep a backup from now on; does not cure today's games |
| 2 | If the new renderer cannot be fetched, the game starts with Wine's own and the log says so | refuse to start |

**Found, not part of this item:** `Ready::write` writes in place, so a crash in it can leave a game "not installed completely". The safe-file part of SEC-AUDIT-1.3 would cure it in one line.
