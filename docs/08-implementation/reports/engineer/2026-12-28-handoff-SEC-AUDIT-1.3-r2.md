---
id: HANDOFF-SEC-AUDIT-1.3-r2
status: draft
date: 2026-12-28
author-role: engineer
sources: docs/05-quality/reports/tester/2026-12-28-test-SEC-AUDIT-1.3-step1-r1.md; docs/03-design/SEC-AUDIT-1.3/tech-design.md (section 13, tests N23 to N29)
links: docs/08-implementation/reports/engineer/2026-12-28-handoff-SEC-AUDIT-1.3-r1.md; docs/04-wbs/context/SEC-AUDIT-1.3.md
---
Role: engineer

# Handoff: SEC-AUDIT-1.3 with 1.2, step 1, r2 (run E3b, an addendum to r1)
- Branch: `design/SEC-AUDIT-1.3`. Code head: `6b067fb` (after it only this report and the context note). `main` at `219bf81` is merged in. Run on: macOS (Darwin 27.2.0), Apple M5 Pro, x86_64 toolchain
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on a clean `git archive` of `6b067fb`: all green (section 3)
- Estimate and actual (PRO-37): 45/15 minutes. No child agents. Context note updated: yes

## 1. Fixed
| Defect | What | Tests |
|---|---|---|
| D1 | A file, or a link that leads nowhere, that was not read at the load is never written over. This ends only when we wrote the file ourselves or a load works | N23, N24 (`data_files.rs`, `store.rs`) |
| D2 | The restore reads the new settings first, marks the game folders if the link goes, and writes `library.json` and `settings.json` last, each by the safe write. No marks, no restore | N25, N26 (`kept_games.rs`) |
| D3 | Every Windows game of the linked folder must be in the list. Clean checks the whole folder before it deletes anything | N27 (`kept_games.rs`), N28 (`storage.rs`) |
| D4 | The message of the design, when the folder is there and the entry is not | N29 (`wine_installer.rs`) |

## 2. How to check
The commands of r1, section 2. Only the new tests: `cargo test --locked -p vuretro-library --test data_files --test kept_games`.

## 3. Self-check results (not a PASS confirmation)
On the clean extract of `6b067fb`:

| Check | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| clippy `-D warnings`, `vuretro-library` and `vuretro-runner`, all targets | clean |
| `cargo test --locked -p vuretro-library` | lib 758 passed, 21 ignored; `data_files` 25 passed, 1 ignored (the time budget); `kept_games` 16 passed; `macro_keys` 16 passed |
| `cargo test --locked -p vuretro-runner` | 73 passed, 2 ignored; 5 passed |
| `src-tauri`: `cargo check`; tests | ok; 41 passed |
| `src-tauri` clippy; npm | not run: no file changed there |

- **Seen failing first:** all 9 new tests (`ee7a3b2`). No older test was changed.
- **Broken on purpose:** 10 breaks of the new code, all caught.
- **The Tester's own file** (`tester.rs`, r1), put in for one run and taken out again: the cases on order of events, restore, rights, privacy and loads while saving, 9 of 9 green. Its kill and full-disk cases were not run.
- In one of the runs with a break, `the_region_reader_finds_a_file_this_process_only_maps` failed too. It is the unsteady test of TEST-STEAM-UNSTEADY-1 and was green in the other runs.

## 4. Beyond the letter of the design
- D1 also covers a damaged file that waits for its copy and is then gone.
- R15 also looks at the folder `native/pc` itself: if that cannot be changed, the last step would fail after everything else was deleted.
- Two entries of a backup can name `settings.json`, also in another spelling (`data/settings.json/.`): the last one counts, as before, and the marks look at that one.

## 5. Not verified
- Windows and Linux: the parts of R15 for them were not even compiled.
- A restore that is killed, or on a full disk: only a damaged entry was tried.
- The time budget was not measured again. Disk space now scans the linked folder each time; the cost on a large folder was not measured.
- If the last step of a restore fails, the library and the saves are the new ones and the settings the old ones. The safety zip holds the state of before.
- The app was not started and the real data folder was not opened. The rest of r1, section 5, holds.
