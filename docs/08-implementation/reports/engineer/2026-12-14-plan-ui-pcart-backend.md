---
id: SDP-UI-PCART-BACKEND
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/UI-PCART/tech-design.md (sections 1-9, Engineer order steps 1-3), docs/01-business-analysis/spec/pc-tile-art.md, docs/06-governance/decisions/CD-019.md
links: docs/04-wbs/backlog.md (UI-PCART)
---
Role: engineer

# Implementation plan — UI-PCART steps 1-3 (backend only)   Branch: ui-pcart-backend
## 1. Scope: requirements, rules, ADRs, screens
REQ-PCART-10..13, 20, 21, 24, 25, 27 (the backend part). CD-019: `png` accepted in `crates/library`. No screen, no `ui/`, no ADR. Steps 4-6 (port, worker, commands, UI) are not in this branch.
## 2. Approach: modules touched; API, stored format or IPC changes (none without an Accepted ADR)
- Step 1 `crates/library/Cargo.toml` (+`png = "0.17"`, locked 0.17.16), `pe_icon.rs`: public `Image`, `extract_icon(&[u8])` (all groups, entries ordered by size then depth, first that decodes wins, PNG branch, caps: 96 MB, 8 groups, 16 entries, 512x512, PNG decoder limits), `is_app_patched(&[u8])` (the `.icon` section mark + one 256 px 32-bit entry), `resource_window`/`compact_resources` (read only headers and `.rsrc` for exes over the cap), `replace_icon` takes its source through `extract_icon`.
- Step 2 `adapters/pc_art.rs` (new), `adapters/mod.rs`, `core/src/paths.rs` (`icon_file`): `ExeSource`, `cached_icon`, `icon_for` (lazy), `cache_icon` (pre-patch, best effort). Cache `covers/<entry>.icon`, PNG at natural size, zero bytes = no icon, atomic write; valid when cache mtime >= exe mtime, or exe is app-patched and a cache exists; exe unreadable: keep the cache.
- Step 3 `wine_installer.rs`: `cache_icon` before `patch_program` in `apply_recipe` and `run_installer`. The cache key is `disc` (the library entry path, the same value `game_id` and the covers use) at both points; `apply_recipe` has no `disc`, so it gets one more parameter (its 2 callers pass it). A small `game_exe(paths, entry)` resolves the launched exe for the lazy path (the one place that knows `Ready`).
No stored format, IPC or API visible to the UI changes (new cache files only).
## 3. Order of work and estimate
Plan, red tests (commit), step 1, step 2, step 3, checks, handoff.
## 4. Tests: existing ones to run, new ones to write first (red)
Synthetic PE builder in the tests (BMP 4/8/24/32 + AND mask, PNG entry, several groups, no 256, truncated at every length, corrupt, huge dimensions, entry count, over the cap); `pc_art` with temp dirs (hit, mtime invalidation, negative cache, corrupt cache, exe missing, patched kept); the required pre-patch test (extract, patch, ask again: same bytes; patched and no cache: no icon). Optional `#[ignore]` test on three real exes, read-only. Existing: `cargo test -p vuretro-library`, `-p vuretro-core`.
## 5. Risks, points needing a spike
Time and memory on a real library not measured. Exe location on the Windows (no Wine) path not covered (returns none).
## 6. Handoff conditions
fmt, clippy -D warnings, tests of library and core, cargo check src-tauri; handoff report with deviations and what was not verified.
