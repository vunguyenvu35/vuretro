---
id: CONTEXT-REN-04
status: draft
date: 2026-12-29
author-role: ta, ba, engineer
sources: docs/03-design/REN-04/tech-design.md
links: docs/04-wbs/backlog.md (REN-04)
---
Context note of REN-04 (process.md, PRO-37). At most 80 lines. Facts with their place, no conclusions about PASS.

## Read, and what it says (main at 23e969a; ta, 2026-12-28)
All in `crates/library/src/adapters/`.
- `wine_installer.rs:845` `install_dxvk`: copies over Wine's files; nothing puts them back. `gptk.rs` `install`: the same, `system32` only.
- `wine_installer.rs:998` `dxvk_for`: renderer to release and mark. `apply_profile` (about 2200) copies only when the mark is absent, and never removes a mark.
- `apply_recipe` (about 1864) also copies, and sets no mark. No recipe in `pc_games.json` names a renderer.
- `prepare_with` calls `apply_profile` only when the game has a profile.
- `resolve_wine`: DXMT runs from a copy of the engine with DXMT in `lib/wine/*`, so a change of renderer also changes the engine.
- `make_prefix`: a game's Windows is a copy of a template made once per engine.
- `launcher.rs` has nothing about renderers.

## Findings and decisions
- Two faults: nothing is put back; going back to an earlier renderer copies nothing.
- Libraries come back from the engine's `lib/wine/<arch>-windows`; marks only start the work; `renderer:changing` covers a crash. No ADR; level 1 proposed.
- Does not need PC-HANDOFF-1 or DATA-SAFE-SAVES-1 first. Not beside WIN-41 or WIZ-ARCHIVE step 2.

- Spec: `docs/01-business-analysis/spec/renderer-change.md`, REQ-REN-01 to 06, tests P1 to P6 to add (ba).
- A mark does not prove that a library is vuretro's own: `gptk.rs:364-368` copies only what the import has and only to `system32`; rule 2 writes the wanted mark before the copy; a file can be replaced later (ba, Q-01, by reading).
- Q-01 answered (ta, design rev 2, section 2a): bytes prove it (record in `ready`, releases on the disk, engine). Unknown files are kept beside or left. P1 to P6 accepted.
- Spec in line with revision 2; the firm limit holds in every row of table 2a, by reading (ba). New: P7 (link or folder, a row without a test), P8 and Q-03 (rule 3 drops the old marks also when putting back failed: the next Play would not finish it).
- Q-03 answered (ta, design rev 3, rule 3): an old mark goes only when each of its libraries is done; a link, folder or foreign library left on purpose is done. P7, P8 accepted; R17 tests the emptying of the log.
- The set-up lines at Play go only to the card (`src-tauri/src/commands/launch.rs`, `pc-preparing`), to no file: `logs/renderer.log` is new.

## Run 1 (engineer, 2026-12-29; code: `git log` of this branch)
- **Q-02:** new prefixes made in a scratch folder (console only, display drivers off), every library of the engine's folder that is also in the prefix compared by SHA-256: Sikarugir 10.0 `system32` 696 of 696 the same, `syswow64` 702 of 702; Staging 11.21 701 of 701 and 727 of 727. None differs, `dxgi.dll` included.
- **But** Sikarugir's `wine.inf` (lines 2164, 2165) also puts `atidxx64.dll` and `nvapi64.dll` in `system32`: 1032 bytes, "Wine placeholder DLL", not in the engine's folder. By table 2a they are unknown: kept beside at the first D3DMetal, not put back later. Nothing is lost.
- Sikarugir has its own `winemetal.dll` in both folders, so there it is put back, not removed.
- `renderer_files.rs`: `put_back`, `put_in`, `Record`, `record_lines`, `failure`; the callers give a `Folder` per kind (`library_folders` in `wine_installer.rs`).
- DXMT's engine copy has DXMT's `d3d11`, so Wine's own would be unknown at a first DXMT. `copied_engine` finds the engine it was copied from, and its libraries are known too (an addition to 2a).
- `keep` uses an earlier copy again when it has the same bytes: else each failed Play would add one.

## Run 2a (engineer, 2026-12-29)
- `ready` is written up to 4 times in a change: `renderer:changing`; the old marks and their record gone; the new mark and record; `changing` gone. When a write fails, it stops before the next copy.
- A copy killed in the middle is tested (a process of our own, killed while the unfinished file is there).
- With the engine's folder gone and another renderer chosen, nothing is put back but the new renderer is still copied (rule 3); criterion 04c says "no library is changed". Answered: rule 3 stands, 04c corrected.
- **Only DXVK starts with Wine's own when it cannot be had.** DXMT stops Play in `resolve_wine` (`dxmt_engine`, when its engine copy is not made yet), D3DMetal in `with_d3dmetal`; both give the person an error. Kept so (design, section 3).

## Run 2b (engineer, 2026-12-29)
- `change_renderer` (`settle_renderer` with the real `renderer_source`) is called at Play for every game, at the first set-up and at an install; always after `ready` is there and after `with_d3dmetal`. It drops the outcomes: 2c reads them there.
- `install_dxvk`, `gptk::install` and `install_unix_lib` are gone. `Ready::write` goes through `safe_file::replace`.
- T3 is `NO_DXMT`, said when `dxmt_engine` fails, and (2c) when DXMT is chosen and Sikarugir cannot be fetched.
- Tests: `DiscGame` is the whole way of Play with a made-up engine. `NO_RENDERER` refuses every fetch of a renderer in tests, and `auto_import` finds nothing in tests: neither the network nor the person's folders.

## Run 2c (engineer, 2026-12-29)
- The lines are constants in `wine_installer.rs`, exported from `adapters` as the `LINE_BASE_*` are: `LINE_DXVK_NOT_ADDED` (T1), `LINE_PARTS_NOT_CHANGED` (T2), `LINE_PARTS_LEFT` (T2b), compared whole; `LINE_PUTTING_BACK` (T4) is a beginning, ` (before: DXMT)` or ` (before: DXVK, DXMT)` follows. The rules stand above them.
- Order in one preparation: T4 (0 or 1), "Getting the renderer ..." (0 or 1), one of T1, T2, T2b (0 or 1), "Starting the game with the renderer: ..." (last).
- One Play prepares twice: `prepare_pc`, then `launch_pc` with a log that drops its lines. So a fetch that fails is tried twice, and `renderer.log` has two entries (accepted). T2b is said in the first.
- A link that was left is forgotten when that change could not be finished and another renderer is then chosen: `renderer:part-left` is written only at the end. Accepted as a limit.

## Run 2d (engineer, 2026-12-29): the page says it at the end (ADR-017, proposed)
- `launch.rs`: `prepare_step` holds T1, T2, T2b back (`HELD_BACK`); `graphics_of` chooses by the last preparation (`Running::setup_lines`); `Exited.graphics` is `{game, text}` or null, always there.
- `quickExit.js`: alone it is the card `{game, graphics}`; with a quick exit `alsoGraphics` adds the first sentence. `launchcard.js` has T4. The card itself is not changed.
- `gameExited.contract.json`, made by Rust: `nothing`, `dxvk`, `parts`, `partsLeft`, `dxvkAndQuickExit`. The mock's payloads are compared with it. `launch_game` needs a running app: its wiring is tested by its source only.
- `install_note`: at an install, D3DMetal that is not there gives the sentence of `gptk::check` in place of T2.

## Commands and results
- `src-tauri` is a workspace of its own: `cargo test --manifest-path src-tauri/Cargo.toml --bins commands::launch`; with `VURETRO_WRITE_CONTRACT=1` and the filter `game_exited_contract` it writes the contract.
- `cargo test -p vuretro-library --lib`; a made-up game for tests: `Renderers` in the tests of `wine_installer.rs`.

## Do not read again
- `launcher.rs`, the Steam adapter: not involved.

## Left to do (design rev 4, sections 2b and 6; ta, 2026-12-29)
- Read against the design: `renderer_files.rs` conforms to table 2a, except that `replace` deleted a plain file by its name; cured in run 2a.
- Placeholders: no special rule. The engine a copy was made from, and a kept copy used again: accepted.
- `install_unix_lib` writes over the plain engine's `winemetal.so` at an install, and is not needed: it goes in run 2b.
- The four questions after 2a are answered (ta, design rev 5, section 3): texts T1 to T4, not on the set-up card, which is gone at `pc-prepared` before anyone can read it.
- `dxmt_engine` gives only "download failed: ..." today: T3 names DXMT.
- Screen spec (designer): T1 and T2 on the message card after the game, T3 reworded. Q-04 answered (ta, design rev 6, section 3): `renderer:part-left` remembers a link or folder that was left; DXMT gets the same words. Q-05 confirmed by reading: a row of its own.
- 2e is done (`#quickexit=dxvk|parts` in `mock.js`, `runGraphicsParts` in `ui-shots.quickexit.mjs`, pictures in `docs/03-design/REN-04/real`). Handoff: `reports/engineer/2026-12-29-handoff-REN-04.md`.
- **Test r1: FAIL** (D1). Answered (ta, design rev 8, 2c): Wine's own comes only from the engine that DXMT's copy was made from; the mark `dxmt` is written before the fetch; a link in the place gives T2, not T1; `keep` makes its copy under `.vuretro-new` first. Games with no mark at all are a named limit. **Next: run 4, 40 min, Engineer (R31 to R35), then r2, 30 min, Tester.**
