---
id: TEST-WIZ-ARCHIVE-S3A-r1
status: final
date: 2026-12-14
author-role: tester
sources: handoff and plan WIZ-ARCHIVE step 3a, tech-design 3a/11a, spec wiz-archive.md rev 3, ADR-004
links: docs/08-implementation/reports/engineer/2026-12-14-handoff-wiz-archive-step3a.md
---
Role: tester

# Test report: WIZ-ARCHIVE step 3a r1 (stoppable extraction + staging core)

**Verdict: PASS (headless, synthetic archives, macOS only), 0 blocker / 0 major / 0 minor defects found.** Several cases could not be run (rar, other OS, real 17 GB, case-sensitive volume); see "Not run". No DEF reports.

## Setup
- Branch `wiz-archive-step3a` head 328dbf2, merged in a scratch clone (`/private/tmp/claude-501/s/470997086627/scratchpad/t3a`) onto current main (8d759eb). The expected conflict was one `pub mod` line in `archive/mod.rs` (`decide` + `extract`/`fixtures`); resolved by keeping both. Branch and main were not altered; nothing pushed. CI is off: local checks only.
- Scope (`git diff --name-only`): core `pcprofile.rs`; library `Cargo.toml`, `adapters/storage.rs` (test only), `archive/{extract,fixtures,mod,staging}.rs`, `unpack.rs`; two engineer docs. Rust only: no npm, no UI shots (no screen).
- Diff read: `extract.rs` guard/copy loop, `staging.rs`, `unpack.rs` zip/7z paths read in full; the rar path only skimmed.

## Checks (CXXFLAGS set as in AGENT.md)
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| clippy -D warnings core+library+runner, all targets | run: clean |
| tests core 63+4, library 301 pass (12 ignored), runner 72 pass (1 ignored), core integration 92 | run: all pass, 0 failed |
| `cargo check -p vuretro-library --no-default-features` | run: pass |
| clippy `--no-default-features --all-targets -D warnings` (library) | run: clean on the clean merge |
| `unpack` tests with `--no-default-features` | run: 47 pass (rar off gives UnsupportedFormat) |
| `cargo check --manifest-path src-tauri/Cargo.toml --offline` | run: pass |
| npm / UI build, design-gate screenshots | skipped: no UI file changed |
| ignored speed measurement, full workspace suite | skipped: not a check; no "test all" requested |

## Own cases (8 tests in a throw-away `archive/tester_cases.rs` in the scratch clone only; not added to the branch; synthetic archives in temp dirs; nothing run from an archive; Downloads untouched)
| Case | Result |
|---|---|
| zip-slip: `../x`, `a/../../x`, `..\x`, `a/./../../x`, NUL in name | run: all `UnsafeName`, `good.txt` listed before them was NOT written (refused before any write), nothing outside `out/` |
| absolute names zip: `/abs/x`, `\abs\x`, `C:\x`, `C:/x` | run: all refused, nothing written |
| same set in 7z (6 names) | run: all refused, nothing written |
| symlink entry in zip then `lnk/evil.txt` | run: link skipped (counted 1), victim folder stays empty, no link created |
| same in 7z (attr word, unix mode) | run: link skipped (1), victim empty |
| link already in destination (`lnk` -> victim, entry `lnk/evil.txt`) | run: refused, victim empty |
| existing file-symlink / dangling symlink where a file entry goes | run: refused; target content unchanged, dangling target not created |
| case collision `A.txt`/`a.txt` | run: `NameCollision` (case-insensitive volume only) |
| duplicate name in zip (hand-made) | run: one file written, last content ("second") wins; zip reader merges, no overwrite on disk (deviation 4) |
| file `x` then `x/y.txt`; existing `good.txt` in dest | run: `NameCollision`, existing file intact |
| size limits: total 5 < 20; 19 vs 20 with margin 0/1; lying zip (5000 B, declared 10) | run: refused as `LargerThanDeclared` exactly at the limit; lying entry wrote 0 bytes |
| 500,000 cap: unit `check_entry_count` 500,000 ok, 500,001 / u64::MAX refused; real zip with 500,001 empty entries | run: `TooManyEntries(500001)` in 1.0 s, nothing extracted (dest folder itself is created empty before the check; harmless, staging removed by the caller) |
| disk full: writer returning ENOSPC (28) and, on macOS, EDQUOT (69) | run: both `DiskFull` |
| progress frequency, 2000 files | run: 1 report in 149 ms (the final one only; at most 4/s holds); the >4/s case on a fast disk is deviation 1 |
| cancel mid-way via progress callback after 50 of 2000 files, through `run_unpack` | run: `Cancelled` in 22 ms; no `.arc-*` left at once; `.del-*` removed by the background thread; parent empty afterwards |
| failed unpack (unsafe name) via `run_unpack` | run: staging removed at once, parent empty |
| `retire` then `delete_in_background`; `remove_now` with a link inside | run: link not followed, victim's file kept |
| `move_dir` with fake `Volumes` (1 vs 2, and unreadable device) | run: `CannotMove`, source tree identical, nothing at destination; same fake device: plain rename works |
| `staging_parent` with another volume | run: beside the destination, flag `true` |
| marker | run: `{"v":1,"job":"<16 hex>","started":<epoch s>,"archive":"<path>","app":"..."}`, folder `.arc-<job>/{marker.json,content/}` |

## Mutation checks (original tests of the branch only, scratch clone)
| Mutation | Result |
|---|---|
| M1 guard: symlink accepted as a folder (link check removed) | caught: `the_guard_refuses_a_link_where_a_folder_is_needed`, `nothing_is_written_through_a_link_that_is_already_there` fail |
| M2 `create_new(true)` -> `create(true).truncate(true)` | caught: 4 tests fail (open-only-when-empty, case collision, link, same name twice) |
| M3 `sweep_links` does not remove | caught: `the_sweep_removes_links...` fails |
| M4 "made in the meantime" branch loses its symlink re-check | NOT caught (all 104 pass). The branch is a race (folder appears between `symlink_metadata` and `create_dir`) and cannot be hit deterministically. Low risk: the later `open_new` uses `create_new` and the sweep runs after. Backlog note only. |

## Deviations 1-8 (and 9, E0d) of the handoff: acceptable or needs a decision (I list, I do not decide)
| # | Item | Assessment |
|---|---|---|
| 1 | REQ-24 "100 MB or 2 s" vs "at most 4/s" conflict; library may exceed 4/s above ~400 MB/s | Needs a BA ruling on the spec conflict. Meanwhile acceptable: the cap at the library level is not tested at speed; 4a's emitter must throttle (hand to TA/4a). |
| 2 | zip REQ-33 relies on the zip crate message text; a text change degrades to `Corrupt`, not to an overwrite | Acceptable (fail-safe, pinned by a test). Note for dependency upgrades. |
| 3 | rooted names refused, not made relative | Acceptable: REQ-54 allows "refused or skipped"; confirmed by my cases. |
| 4 | duplicate name in zip merged by the reader (last wins); 7z gives `NameCollision` | Acceptable against RULE-WIZA (no overwrite on disk). BA may confirm that "last entry wins" content is the wanted one. |
| 5 | `ArchiveIssue` in core; extra files `extract.rs`, `fixtures.rs`, test in `storage.rs` | Acceptable (no conflicts beyond the expected line). |
| 6 | staging beside a destination on another volume is outside `pc_dir`; the 3b sweep will not see it | **Needs TA decision** before 3b (sweep that volume too, or refuse). |
| 7 | library import wrapper no longer overwrites, skips links, refuses rooted names | Acceptable; the library import tests pass. |
| 8 | rar `EWrite` mapped to `Io`, not `DiskFull` | Needs a BA/TA call: REQ disk-full wants a clear message for rar too; cannot be verified here (no rar fixture). Low risk. |
| 9 | cancel budget 5 s (REQ-41) vs 1 s (11a text) | Spec/design inconsistency for BA/TA to align; measured 22 ms (mine), 27/64 ms (engineer). |
| E0d | storage report shows `.arc-*`, `.del-*` as unlabelled "games" rows (pinned by a test, per the handoff) | Needs a TA/Designer decision; belongs to WIZ-ARCHIVE-STORAGE or 3b. I only confirmed the pinned test passes. |

## Not run / not verified
- rar end to end (no fixture or writer): `rar_extract`, rar link/attr handling, rar cancel (REQ-41), rar protected. Only the pure `rar_before` tests ran.
- 7z encrypted and 7z/rar protected (error mappers only).
- Windows and Ubuntu (symlink tests are `cfg(unix)`; Windows `RealVolumes` is a stub). Case-sensitive volume branch of case collision (this Mac's temp volume is case-insensitive).
- Real 17 GB archive, 150 MB/s budget on a real disk, memory/peak disk, a really full disk (only failing-writer doubles), executable bit under Wine, real cross-volume mount (only the fake `Volumes`).
- Dependent crates beyond library/core/runner (src-tauri only `check`, not tests).
- Race branch M4.

## Backlog notes (out of scope, not fixed)
1. Add a deterministic test or accept the M4 gap (guard "made in the meantime" branch).
2. TA: 3b sweep must cover staging beside a destination on another volume (deviation 6).
3. BA: reconcile REQ-24 (100 MB / 2 s) with the 4/s cap, and REQ-41 5 s vs 11a 1 s.
4. WIZ-ARCHIVE-STORAGE: label or hide `.arc-*` / `.del-*` rows (E0d).
5. When a zip crate upgrade lands, re-run `a_zip_that_holds_more_than_its_headers_say_is_stopped` (text dependency).
