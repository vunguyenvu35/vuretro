---
id: SDP-UI-PCART-4
status: draft
date: 2026-12-15
author-role: engineer
sources: docs/03-design/UI-PCART/tech-design.md (sections 9, 10), docs/01-business-analysis/spec/pc-tile-art.md, docs/03-design/UI-PCART/screen-spec.md (3.3)
links: 2026-12-15-handoff-ui-pcart-core-r1.md
---
Role: engineer

# Implementation plan — UI-PCART step 4 and 4a (core/store wiring, usability and trim)   Branch: ui-pcart-core
## 1. Scope
REQ-PCART-13 (usable icon), -15 (trim), -26 (remove the icon with the game), the backup exclusion, the tile icon through the core and Tauri API, and the read-only check of `windows_pc::prepare`. No `ui/`. No ADR.
## 2. Approach
- `crates/library/src/tile_icon.rs` (new, pure): `judge(Image) -> Option<Image>` with the numbers of screen-spec 3.3 (under 32 px; under 5 % with alpha >= 32; std dev < 8 in each of R, G, B; under 4 colours at 4 bits); trim to the alpha >= 32 box, centred in a square; no trim that leaves under 32 px. Called in `pc_art` for both `icon_for` and `cache_icon`, so the stored PNG is the decision (zero bytes = no icon).
- `crates/core/src/ports.rs`: port `PcArt { kept, make }`; `service.rs`: `with_pc_art`, `pc_icons` (kept only, `Some(None)` = no icon), `request_pc_icons` / `run_pc_icons` (same one-worker queue pattern as covers; Windows games only).
- `library`: `PcArtFiles` implements the port over `pc_art`; `JsonStore::remove_cover` also removes `.icon` (+`.icon.tmp`); `archive.rs` skips `*.icon` and `*.icon.tmp` in backups; `windows_pc` keeps the icon before the patch (it does patch: `mac_icon_for` is not limited to Wine).
- `src-tauri`: additive commands `get_pc_icons` (path -> data URL or null) and `generate_pc_icons` (events `icons-updated`, `icons-done`); `main.rs` registers them and `with_pc_art`. No IPC version change.
## 3. Order of work
Tests red (one commit), then `tile_icon`, `pc_art`, store, archive, windows_pc, core, tauri.
## 4. Tests
New: `tile_icon` (synthetic and real BBCF/NFS13, read only, skipped when absent), `pc_art` (unusable kept as no icon, trim, pre-patch judged, port), `store` (removal, previews keep icons), `archive` (backup leaves icons out), `windows_pc` (icon kept before patch), core service (kept vs unknown vs none, Windows only, replace request, removal). Existing run: library, core, runner, src-tauri.
## 5. Risks
Fixtures with 2 px or 2 colour icons became unusable by the spec rule: their input was changed (a usable 48 px fixture), expected values kept. Native games (`ExeSource::Host`) are not exposed through the API (no path key in the UI list).
## 6. Handoff conditions
fmt, clippy -D warnings (core, library, runner, src-tauri), tests of those crates, cargo check src-tauri; handoff report r1.
