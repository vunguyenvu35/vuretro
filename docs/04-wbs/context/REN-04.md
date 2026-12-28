---
id: CONTEXT-REN-04
status: draft
date: 2026-12-28
author-role: ta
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
- Libraries come back from the engine's `lib/wine/<arch>-windows`; marks mean "in there now"; `renderer:changing` covers a crash. No ADR; level 1 proposed.
- Does not need PC-HANDOFF-1 or DATA-SAFE-SAVES-1 first. Not beside WIN-41 or WIZ-ARCHIVE step 2.

## Commands and results
- none run (documents only)

## Do not read again
- `launcher.rs`, the Steam adapter: not involved.

## Left to do
- Spec entry, 15 min, BA. Code, 45 min, Engineer; first compare a fresh prefix with the engine's files (design, section 5). Test, 35 min, Tester.
