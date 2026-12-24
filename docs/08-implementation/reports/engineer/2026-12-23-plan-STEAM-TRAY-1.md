---
id: SDP-STEAM-TRAY-1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/03-design/STEAM-TRAY-1/tech-design.md (draft, main checkout); docs/01-business-analysis/spec/steam-engine-patch.md (draft); ADR-012 revision (b); CD-037; Q-A = R2 (stakeholder, 2026-12-23)
links: STEAM-TRAY-1; ADR-012; CD-037
---
Role: engineer

# Implementation plan — STEAM-TRAY-1 Steam on a patched copy of the Sikarugir engine   Branch: feature/STEAM-TRAY-1

Written while the work ran, in parallel with the trial (the stakeholder's instruction). The TA's design is the detailed plan. This file records only the order of work and the choices I made.

## 1. Scope: requirements, rules, ADRs, screens
- Tech design slices S1 (the copy) and S2 (Steam on the copy). S3 (docs) waits for the go.
- ADR-012 (Proposed, revision (b)) with D1 + P-a2 and constraint C-1. Q-A = R2: the binary is embedded with `include_bytes!`.
- No screen and no UI change.

## 2. Approach: modules touched; API, stored format or IPC changes
- `vendor/wine-winemac/` (new) and a `.gitignore` exception for its `winemac.so`.
- `engines.rs`: `WinemacPairing`, `STEAM_WINEMAC`, `PATCHED_WINEMAC` (macOS only).
- `steam/engine_copy.rs` (new): ensure, look, prune, remove, clonefile, `EngineChoice`.
- `steam/{mod,client,setup,play,real,command}.rs`: the resolver (`prefix_wine` / `engine_for`), the two `SetAppDefault` writes, the engine line in the log, the override, and the cleanup on Remove Steam.
- No IPC, `state.json`, settings or UI change. New data folder `native/steam-engine/` (TA design 3.1).

## 3. Order of work and estimate
1. Vendor the r2 artefacts (urgent).
2. Red tests U-01..U-22 with a compiling skeleton.
3. S1.
4. S2.
5. R-01..R-03 written as `#[ignore]` tests, not run.
6. Scoped checks, a clean extract, the handoff.

About one day.

## 4. Tests: existing ones to run, new ones to write first (red)
- New: U-01..U-22 (engines.rs, engine_copy.rs, steam/tests.rs). R-01..R-03 are `#[ignore]`.
- Existing: the whole `vuretro-library` suite, `vuretro-runner`, and `src-tauri`.

## 5. Risks, points needing a spike
- `clonefile` availability in the pinned `libc`: checked. It is present in 0.2.191; `CLONE_NOFOLLOW` is not, so it is defined locally.
- The source-scan tests of the Steam folder (no file reads outside the guard; an allowlist of helpers) constrain `engine_copy.rs`. Hashes are read through `guard::read_bytes`.

## 6. Handoff conditions
`git status --porcelain` empty; fmt, clippy `-D warnings` and tests green on a clean `git archive` extract; handoff report with the departures.
