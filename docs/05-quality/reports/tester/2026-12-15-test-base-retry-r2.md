Role: tester

# Test report: BASE-RETRY round r2

Verdict: **PASS** at head **9ea4864ced75ace7af2684fbbc43770fb466ef0f** (code ce951c3; later commits docs and a svelte-ignore comment). 0 blocker, 0 major, 2 minor (documentation wording, below). Round r1 (FAIL at f091d22): `2026-12-15-test-base-retry.md`.

## PRO-34
- `git status --porcelain` of the worktree: run, empty. HEAD = 9ea4864. Tested a fresh `git archive 9ea4864` in a new empty folder.
- Delta f091d22..9ea4864: `crates/core/tests/service.rs` (test + a "hold" fake), `wine_installer.rs` (one test), `DownloadBanner.svelte` (an a11y `svelte-ignore` comment only), handoff note. No product code changed.

## Defect re-checks
| Check | Result |
|---|---|
| DEF-01 mutant (`apply_profile` compares the number of marks) | run: new test `a_repeated_failure_with_the_same_number_of_marks_still_makes_ready_changed` FAILS (112 pass, 1 fail); passes on the real code. Closed |
| DEF-02 mutant (remove the `Busy::claim` branch in `retry_pc_base`) | run: new test `the_retry_is_refused_while_this_game_is_being_set_up_and_goes_through_after` FAILS. Closed |
| Flakiness of the new core test, unmutated code, from a copied test binary (nothing rebuilds under it) | run: 120 serial runs, 480 runs as 8 parallel loops of 60, and 15 runs of the whole `service` test file: 0 failures in 615 runs. Not reproduced. The test waits on a flag with a 5 s limit and the held set-up releases itself after 5 s; I read no race. Cannot prove the Engineer's two early failures were a rebuild by another process |
| DEF-03 THIRD-PARTY-NOTICES.md (REQ-BASE-11) | read (uncommitted, main checkout): row for cabextract 1.12 has name, version, licence wording (GPLv3 text, "2 or later" headers, LGPL 2.1 library files), source tarball and hashes, how obtained, release link; binary SHA-256 `6eae609f...093c` and 220,384 bytes equal the pin in `cabextract.rs`. README line 169 (committed already) carries the GPL note. ARCHITECTURE.md pinned-list row, ADR-006 (accepted, actual pins) and the ADR README agree. Pass |

## REQ-BASE-04 guide (docs/09-user-guide/TROUBLESHOOTING.md, uncommitted, read)
- Point 1 (the app fetches the tool by itself, nothing to install): present. Point 2 (card says why, game starts without, "Retry Windows components"): present, matches S1/S4/S6..S12, the item shown only while a failure is recorded and greyed while setting up or running (checked against `gameMenu.js` and `store`). Point 3 (log place `<data>/native/pc/<game>/winetricks.out`, also in the folder table and the bug-report list): present. Point 4 (the usual cause is no connection on first launch; connect and retry): only partly (the "no connection" reason is first in the list and "keep the network on" is said, but "usual cause" and "connect then retry" are not stated).
- Spec grep "after that it starts at once": one literal hit, in note 8 at the bottom, which says the promise was removed (not a promise). Grep for `brew install` / manual install: none; the row says "no manual install, no Homebrew".
- Minor M1: reword note 8 so the spec grep finds nothing. Minor M2: add the one sentence of point 4. Minor M3: the row says "most games do not need them", which no test or source supports; remove or source it. Also the notices, ARCHITECTURE and ADR-006 say the fetch code is "not merged yet": the PM should update that wording when merging.
- Log claims checked against code: the home folder shown as `~` and the data folder as `<data>`: `Redact` applies to the file and to the lines sent to the card; test `the_home_and_data_folders_are_not_in_the_log_nor_in_the_lines` passes and the redaction mutant was killed in r1. "The app does not write its environment variables": by reading `run_winetricks`/`append_run_log` the app writes only the header (date, verbs, engine key, app version), the tool's output and a footer; no `env` dump. No test asserts "no environment", so this is read, not run. The tool's own output can hold other text, which the guide says ("holds the tool's output... look through it"). 256 KiB cap: test + mutant, pass.

## Scoped checks on the 9ea4864 extract (PRO-32 prefix)
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| clippy -D warnings --all-targets: library, core, runner; src-tauri manifest | run: clean (both) |
| tests: library 491 (13 ignored as before), core 64+4+107, runner 72 (1 ignored), src-tauri 7 | run: all pass |
| `cargo check` src-tauri | run: clean |
| `npm test` | run: 633 pass, 0 fail |
| `npm run build` | run: built; the a11y warning on DownloadBanner is gone (other warnings pre-existing) |
| Full suite, Linux/Windows builds, svelte-check | skipped: not asked / no toolchain / not installed offline |

r1 results that still stand (product code unchanged since): the other mutants killed, the pin constants equal the published values, the no-network guarantee in tests, string table S1..S12, headless render measurements (VW-BR-10..16, 20, 21, 24, 25), mock path.

## Not verified
Real Wine, winetricks and cabextract; the real download and the hash against the real published file (not downloaded); BlazBlue on a Mac without cabextract, launched twice, and an offline first launch; Gatekeeper and both CPU slices; the 900 s limit on a real network; clean-Mac footprint (winetricks config folder); Windows and Linux builds and the `cfg(target_os = "macos")` pin on non-macOS (read only); real-window checks VW-BR-1..8 in a real menu, 12 s timer with hover/focus pause, Esc, click-through, overlap with Home's Play button (VW-BR-26), gamepad, reduced-motion setting, the menu item appearing after the status read; the guide against a real Mac. Known and not rated: retry when winetricks itself cannot be fetched clears the marks and records nothing (TA ruling 4); `run_winetricks` rereads the whole temp output every 100 ms with the cap applied at the end.
