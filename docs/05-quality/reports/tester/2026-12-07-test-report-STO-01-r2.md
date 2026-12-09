---
id: TEST-STO-01-r2
status: draft
date: 2026-12-07
author-role: tester
sources: git diff of the working tree, crates/library/src/adapters/storage.rs, ui/src/components/Storage.svelte, handoff STO-01-r2
links: docs/04-wbs/backlog.md (STO-01), DEF-001..DEF-004
---
# Test report — STO-01 r2
- Build tested (commit): 4240913 + uncommitted working tree   Date: 2026-12-07   Environment: macOS (Darwin 27.2.0), CXXFLAGS set for unrar_sys
## 1. Verdict: PASS (DEF-001 major is fixed and checked with a real process; 0 blocker/major open; one new minor, DEF-004, and the page was not seen in a window)
## 2. Figures
| Check | Result |
|---|---|
| `cargo fmt --check` (root, src-tauri) | clean |
| `cargo clippy --all-targets -- -D warnings` (root, src-tauri) | clean |
| `cargo test --workspace --no-fail-fast` | 570 passed, 0 failed, 12 ignored (second run). First run: 1 failure in vuretro-runner `frontend::env_tests::other_threads_do_not_count_as_nested` (thread-timing test of untouched code); 4 further runs of the runner suite and the workspace passed. Flaky, not from this change. |
| `cargo test` in src-tauri | 1 passed |
| `cargo test -p vuretro-library storage` | 5 passed (was 1) |
| `npm test` | 60 run, 60 passed |
| `npm run build` | ok |
## 3. Defects
- DEF-001 (major): closed. `clean("engine-copies")` runs `copies_in_use` first and refuses; the new test starts a real `sh` with the folder in its command line, checks the refusal, that the copy stays, and that Clean works after the process ends. The Tauri command returns the `Err` string, `Storage.svelte` shows it with `toast(String(e), 'error')` and calls `load()`, so `busy` is reset and the list is re-read.
- DEF-002 (minor): closed. Fetched engine is "wine (fetched by the app)"; a test with `engines/wine` and `wine` gets two different labels; bar width is clamped to 0..100 and 0 when total is 0.
- DEF-003 (minor): closed. Tests now cover templates, logs (folder stays), nothing to clean, 7 refused names, empty data folder, two wine rows, running-program refusal. Not added: a symlink-loop test and a UI test (none exists in the repository for settings); accepted, since r1 checked the loop by hand.
- DEF-004 (minor, new): the check is a substring match (sibling `engine-copies-old`, or any program that only names the path, refuses; a failing `ps` lets the delete go on). See docs/05-quality/reports/tester/2026-12-07-DEF-004-sto-01.md.
## 4. Beyond the suite
- `ps -axo command=` prints the command line raw: a path with spaces (as in "Application Support") is found as is (checked with a real `sh` process). Sibling with the same prefix: also matched (DEF-004).
- `ps` is read in full once (not a tty, so not truncated on macOS); no shell is used, so the path cannot be injected.
- Automatic pruning (`prune_engine_copies`) untouched by this round (not in the diff).
- Refusal text goes to the UI as an error toast, not as a crash; after an error the page reloads.
- Helper processes I started were ended by their own pid only; nothing under ~/Library/Application Support/dev.vuvn.vuretro was touched.
## 5. Not run, and why
- The page in a window (Tauri or browser with the mock): I cannot drive a window; layout, bar, confirm and toast were not seen.
- Clean while a real DXMT game runs: the test uses an `sh` stand-in, and a real Wine command line was not inspected. If Wine is started with the copy only in an environment variable or a relative path, the check would miss it.
- Windows and Linux (file length for sizes; `/bin/ps` on Linux exists, Windows has none): CI only.
- Symlink-named `dxmt-123` prune case; a running game still loses its open log on "logs" Clean (known, not filed).
## 6. Traceability
Covered: report by group (1), clean limited to the list (2), running game's copies not lost for Clean and for pruning (3), tests for report and clean (4).
## 7. Residual risks and recommendations
- Fix DEF-004 (add `/` to the needle; decide the failing-`ps` case) in a later round; not blocking.
- The runner flaky test `other_threads_do_not_count_as_nested` deserves its own backlog row.
- Someone should look at the page in the real app before the item is closed.
