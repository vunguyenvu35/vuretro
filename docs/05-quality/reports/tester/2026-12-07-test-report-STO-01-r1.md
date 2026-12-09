---
id: TEST-STO-01-r1
status: draft
date: 2026-12-07
author-role: tester
sources: git diff of the working tree, crates/core/src/storage.rs, crates/library/src/adapters/storage.rs, wine_installer.rs (prune_engine_copies), ui/src/components/Storage.svelte
links: docs/04-wbs/backlog.md (STO-01), DEF-001, DEF-002, DEF-003
---
# Test report — STO-01 r1
- Build tested (commit): 4240913 + uncommitted working tree   Date: 2026-12-07   Environment: macOS (Darwin 27.2.0), CXXFLAGS set for unrar_sys
## 1. Verdict: FAIL (DEF-001, major: Clean deletes the engine copy of a running game; the backlog criterion says those copies are not lost and only a sentence in the dialog protects them)
## 2. Figures
| Check | Result |
|---|---|
| `cargo fmt --check` (root, src-tauri) | clean |
| `cargo clippy --all-targets -- -D warnings` (root, src-tauri) | clean |
| `cargo test --workspace` | all suites ok: 40, 58, 4, 79, 183 (11 ignored), 107, 8, 72 (1 ignored), 15 passed; 0 failed |
| `cargo test` in src-tauri | 1 passed |
| `npm test` (ui) | 60 run, 60 passed |
| `npm run build` (ui) | ok |
| Scratch test (copy outside the repo) | 1 run, 1 passed |
## 3. Defects
- DEF-001 major: Clean removes the copies a running game uses.
- DEF-002 minor: engine folder named `wine` collides with the fetched `wine` row (duplicate Svelte key).
- DEF-003 minor: tests cover only `engine-copies`.
- Trivial, in DEF-002: bar width not clamped; total 0 with an item gives Infinity%.
## 4. Beyond the suite
- Criterion 1: read the report code: groups games, engines, cleanable, roms, cores, saves, other; sizes by blocks, symlinks skipped (no loops: tested with a symlink loop in a game, no hang); groups are disjoint (no double count); empty data folder gives total 0 and no rows. OK.
- Criterion 2: only the 3 exact names are cleaned; 12 refused names tried (`""`, `pc`, `../pc`, `engine-copies/`, ` logs`, `../../../work/reports`, `LOGS`, `native`, `engines`, `saves`, `roms`, `.`) all refused; `windows-templates`, `logs` (recreated empty) and `engine-copies` clean, and `pc/g/x` stays. If `engine-copies` is itself a symlink, only the link is removed (checked with rustc), the target stays. OK.
- Criterion 3 (prune): the existing test covers kept/orphan/stale/old-place/`dxmt-mine`. By reading: the keep list includes the default and Sikarugir engines; a real symlink named `dxmt-123` is not a dir for `DirEntry::file_type`, so it stays. Not run with a symlink case.
- Criterion 4: tests exist but partial (DEF-003).
- Real data folder read-only: layout matches (`native/engine-copies`, `templates`, `logs` exist, ~1 GB, 0.3 GB, 0.3 MB). Nothing there was changed.
- Logs: a game that is running keeps its open log file after Clean (unlinked); that log is lost until the next start. Minor, not filed.
- Confirm text and state after an error: `busy` is reset by `load()` after an error; the report is kept if the report call fails. OK. Hard links count twice (documented in the page text).
## 5. Not run, and why
- The page in the real app (Tauri window) and with the mock UI in a browser: no way to drive a window here; only build and unit tests. The layout, the bar, the confirm dialog were NOT seen.
- Clean while a real DXMT game runs (DEF-001 is from code reading, not from a game).
- Clean on a real, large data folder: deliberately not done (the user's data).
- Windows and Linux (`on_disk` uses file length there): not run; CI is the only check.
- No test of the symlink-named `dxmt-123` prune case.
## 6. Traceability
Covered: report by group with sizes (1), clean limited to the list and path tricks refused (2), prune keeps existing engines (3). Partly: tests (4). Not met as written: "the copies of a running game's engine are not lost" for the Clean button (DEF-001).
## 7. Residual risks and recommendations
- PM: decide whether the dialog text is enough for DEF-001 (then change the criterion) or the Clean must refuse while a game runs.
- Round r2 after DEF-001 to DEF-003; add the scratch cases to the repository tests.
