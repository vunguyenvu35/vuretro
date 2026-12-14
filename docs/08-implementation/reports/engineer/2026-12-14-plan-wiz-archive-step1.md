---
id: SDP-WIZ-ARCHIVE-S1
status: draft
date: 2026-12-14
author-role: engineer
sources: docs/03-design/WIZ-ARCHIVE/tech-design.md (sections 3.3, 4.1, 11 steps 0 and 1, 14); docs/01-business-analysis/spec/wiz-archive.md rev 3 (REQ-WIZA-20, 21, 30, 31, 32, 42 part); docs/03-design/WIZ-ARCHIVE/screen-spec.md (T70, T71, T72)
links: docs/02-architecture/adr/ADR-004-archive-job-and-staging.md
---
Role: engineer

# Implementation plan: WIZ-ARCHIVE steps 0 and 1 (ZIP-SPACE, ZIP-PROGRESS)   Branch: wiz-archive-step1
## 1. Scope
Step 0: spikes E0a to E0d (results in the handoff, no product code kept). Step 1: REQ-WIZA-20, 21, 30, 31, 32 (the figures part), the `game.unpacking` part of 42. Not in scope: steps 1b, 2 to 5, the wizard archive flow, `ArchiveIssue`, `Control`/cancel.
## 2. Approach (no API, stored format, IPC or dependency change beyond ADR-004)
- `crates/library/Cargo.toml`: `sysinfo` feature `disk` (ADR-004 E; no new package, check `Cargo.lock`).
- New `crates/library/src/archive/{mod,plan,staging}.rs`: `plan.rs` is pure (margin, `space_verdict`, `needed_size`/`assumed_size`, `unpack_text`, GB text); `staging.rs` holds only the `FreeSpace` trait, `volume_of` (longest prefix) and `SysinfoFreeSpace` in step 1.
- `unpack.rs`: `list(archive) -> Listing` (names + `Option<u64>` sizes); `names` becomes a wrapper.
- `wine_installer.rs`: `unpack_into_game_with(.., &dyn FreeSpace)`; `unpack_into_game` calls it with the real one. Check before anything is created; `game.unpacking` removed on every failure; log text from `unpack_text`; doc comment near 1602 reworded.
- UI (tech design step 1): `installWaitText(longWait)` in `pcwizard.js` (T70/T71), used by `PcWizard.svelte` in place of "This takes a few minutes". The size rule stays in Rust (`long_wait`); until step 4 supplies it the flag is false.
## 3. Order of work and estimate
Red tests commit (plan, space, list, unpack_into_game, UI text) then code commit. About one session.
## 4. Tests (first, red)
Pure tables for margin, verdict (17.6 vs 10.0, equality, zero, empty), assumed size, unpack text (0.5, exactly 2, 17.6 GB, no "minute"), `volume_of` (longest prefix, none); `list` sizes for zip/7z; `unpack_into_game` with a fake `FreeSpace` (message, nothing created, `game.unpacking` and `game` absent after failure, order); text search for "a minute or two" in `crates` and `ui/src`; JS table for `installWaitText`. Existing ZIP-ZSTD and wine_installer tests stay.
## 5. Risks, points needing a spike
Ambiguities found (decided in the least surprising way, flagged in the handoff): whether the "needed" figure shown includes the margin; "about 2 GB" vs "one decimal below 10 GB". macOS mount choice and `Disks` time: measured in a test.
## 6. Handoff conditions
fmt, clippy -D warnings, tests of vuretro-library and vuretro-runner, `cargo check` of src-tauri (offline), UI tests and `npm run build`; each run or skipped, with what was not verified.
