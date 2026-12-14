---
id: TR-UI-PCART-BACKEND-R1
status: final
date: 2026-12-15
author-role: tester
sources: docs/08-implementation/reports/engineer/2026-12-14-handoff-ui-pcart-backend.md, docs/01-business-analysis/spec/pc-tile-art.md, docs/03-design/UI-PCART/tech-design.md (section 9, main checkout)
links: docs/04-wbs/backlog.md (UI-PCART)
---
Role: tester

# Test report: UI-PCART backend steps 1-3, round r1
Branch `ui-pcart-backend` (HEAD 925d0fe), 3 commits over main 100824d. **Verdict: PASS** for steps 1-3 as a backend. 0 defects (0 blocker, 0 major). The item as a whole is not tested or done: no UI, no real-app run, and REQ-PCART-13/15/24 (path/size)/26/28 are not implemented (step 4+ or a TA/BA ruling, below).

## Scope (CD-006)
`git diff --name-only main...HEAD`: `Cargo.lock`, `src-tauri/Cargo.lock`, `crates/core/src/paths.rs`, `crates/library/Cargo.toml`, `adapters/{mod,pc_art,wine_installer}.rs`, `pe_icon.rs`, two engineer docs. Rust only, so no npm, no ui tests. Crate changed: core, library; dependents: runner, src-tauri.

## Checks
| Check | Result |
|---|---|
| `cargo fmt --all --check` | run: clean |
| `cargo clippy --offline -p vuretro-core -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run: clean |
| `cargo test --offline -p vuretro-core -p vuretro-library -p vuretro-runner` | run: all pass (core 64+4+98, library 432 passed / 13 ignored, runner 72 passed / 1 ignored, doc-tests 0) |
| `cargo check --offline --manifest-path src-tauri/Cargo.toml` (target dir `.../tauri`) | run: ok |
| `cargo fmt --check` / clippy in src-tauri | skipped: no src-tauri source changed (only `Cargo.lock`); the check compiles it |
| Ignored real-exe test `the_real_programs_give_an_icon` (`-- --ignored --nocapture`) | run: BBCF.exe 128x128 (patched: false), NFS13.exe 256x256 (patched: false); read only (`std::fs::read`) |
| Other ignored tests (`the_real_program_gets_its_icon`: pre-existing, writes a copy; GGST exe test not found) | skipped: not part of this change / needs a file (`VURETRO_ROADRASH_EXE`) the change does not touch |
| src-tauri tests, ui tests, `npm run build`, `npm test` | skipped: no UI or src-tauri source changed (CD-006) |
| Extra: mutation fuzz of `extract_icon`, `is_app_patched`, `resource_window` (scratch crate in the session scratchpad, not in the repo) | run: 12,000 mutated copies of the real BBCF.exe and NFS13.exe (bytes flipped in memory, files untouched; head, tail, anywhere; 1/7 truncated) plus 3,000 random MZ-prefixed buffers, in debug (overflow checks on) and release: 0 panics; 8,081 mutants still gave an icon; about 5 ms per file in debug |
| Extra: read of the code for writes/runs | run (read): `pe_icon` extraction and `pc_art` read paths contain no `Command`/spawn and no write to the exe; the only writes are `keep()` (tmp file then rename, inside `covers/`) and the existing `replace_icon` path (patch step, unchanged purpose) |
| Not run, by design | no exe was run, no UI driven, no screenshot (no screen in steps 1-3, so the design gate has nothing to compare) |

Environment note (not a defect): the first `--ignored` run failed with E0599 `no method icon_file` twice, the "stale vuretro-core" of Engineer deviation 7. The shared `cargo-target/root` serves several worktrees; `touch crates/core/src/*.rs` fixed it and the test then passed. The main test run before it compiled fine. The PM should expect this when two worktrees use one target dir.

## Spec coverage (backend REQ/AT in scope)
| Item | Test evidence | Result |
|---|---|---|
| REQ-PCART-10 read only, never run/changed | `the_icon_of_the_small_program_is_read_without_changing_it`; code read: no spawn, no write to exe in read path; hooks run before `patch_program` | covered |
| REQ-PCART-11 biggest real icon | `the_biggest_icon_of_the_group_is_taken`, `only_small_icons...`, `at_the_same_size_the_deeper...`, PNG entry test | covered |
| REQ-PCART-12 no icon / damaged = no icon, no panic | `no_icon_or_not_a_program_is_an_error_not_a_panic`, `a_program_cut_at_any_length_never_panics`, corrupt PNG/DIB fall-back, my fuzz | covered |
| REQ-PCART-13 thresholds | only fully transparent entries skipped | partly (not implemented, Q-02 open; see deviation 5) |
| REQ-PCART-20 cache once | `a_kept_icon_is_shown_without_reading_the_program_again` (junk exe with older mtime is not parsed) | covered |
| REQ-PCART-21 pre-patch extraction | `the_icon_is_kept_before_the_recipe_patch_and_still_given_after_it` (recipe path via fake Wine). `run_installer` hook has no test of its own (one line, same call; read and found identical) | covered for recipe; run_installer by reading only |
| REQ-PCART-22/23 lazy, one failure does not stop the rest | `icon_for` is per game, returns Option, never errors; no loop exists yet (caller is step 4+) | not testable yet |
| REQ-PCART-24 refresh on change | mtime newer: `a_program_that_changed_gives_a_new_icon`; path/size not tracked | partly (deviation 3) |
| REQ-PCART-25 exe missing keeps cache | `a_program_that_is_gone_keeps_its_last_icon...` (cache not deleted; never seen = none) | covered |
| REQ-PCART-26 removal deletes cache | not implemented | not in steps 1-3 (handoff says so) |
| REQ-PCART-27 corrupt/half-written cache | `a_damaged_or_half_written_kept_icon_is_made_again_never_shown` (bad signature, cut in half); `keep()` writes tmp then renames | covered |
| REQ-PCART-28 size bound | PNG at most 512x512 RGBA by caps; not measured, no test | partly (S priority; unmeasured) |
| REQ-PCART-51/52 nothing leaves machine / not in repo | no network code in the diff; fixtures are synthetic | covered by reading |
| AT-PCART-01/03/04 (real games) | only BBCF and NFS13 icons read via the ignored test; GGST absent; no tile shown | partly: no UI, GGST not run |
| AT-PCART-11 fixtures | no icon, truncated, 32 px only, fully transparent, 256 px covered; flat-grey absent (REQ-PCART-13 not implemented) | partly |
| AT-PCART-06/08/09 | need the UI and a restart | not run |

## Hostile input (pe_icon)
Caps read in the code and checked by tests: file 96 MB, 8 groups, 16 entries, side 512, PNG limit 4 MB with the size checked before allocation, a looping or out-of-file resource directory refused, hostile counts refused quickly (`hostile_numbers_in_the_program_are_refused_quickly`, `a_resource_directory_that_loops_or_points_outside_is_refused`, `a_file_over_the_read_cap_is_refused`, over-96 MB windowed read with a sparse file). My fuzz found no panic, overflow or hang. Not tested: memory use under a crafted 4 MB PNG that decodes to the limit (bounded by the 4 MB limit by design), and a 32-bit target (usize overflow of `head`/`colors` offsets; the app targets 64-bit).

## Zero-byte cache and patched exe
- Zero-byte file = no icon: `a_program_without_an_icon_is_remembered_as_a_file_of_no_bytes` (not re-read while the exe is not newer, re-read when newer); `cached_icon` returns None for it.
- Patched exe never read for its picture: `is_app_patched` (a `.icon` section and a first group of one 256x256 32-bit icon) is tested positive and negative; `a_patched_program_with_nothing_kept_gives_no_icon_and_the_original_is_not_guessed`; after the patch the kept icon is still given. The exe bytes are read once to find out it is patched, never decoded for its picture. Accepted.
- Alpha fix: `a_32_bit_icon_keeps_its_alpha...` uses a round 128 px badge, 32-bit, mask all false, corners alpha 0: corner (0,0) alpha is 0 and the centre is the badge colour. The old rule would have made the corner opaque black. Covered. The fixture of the Engineer's own changed test (32-bit all-alpha-0 now uses the mask) is a fixture change, not an expected value of the spec; I judge it a fair correction (Windows rule).
- Ignored real-exe test reads only (`std::fs::read`), verified by reading.

## Engineer deviations 3-6: my view (I do not decide)
| # | Deviation | For steps 1-3 | Needs a ruling |
|---|---|---|---|
| 3 | cache valid by mtime only; REQ-PCART-24 names path, size, mtime | acceptable now: it is what the TA design says; a replaced exe with a preserved older mtime keeps the old icon (low likelihood, cosmetic) | TA/BA: confirm mtime-only satisfies REQ-PCART-24, or add size to the key (cheap: no extra read). The spec text and the design disagree |
| 4 | group rule: first group with a readable icon, not "largest icon" tie-break of the TA addendum | acceptable for steps 1-3 (BBCF gives 128 px, readable) | TA: say which rule is wanted; the addendum and the code differ |
| 5 | thresholds (REQ-13), 32 px floor, trim (REQ-15), size limit (REQ-28), removal (REQ-26), backup exclusion not done | acceptable: not in steps 1-3 scope per plan. REQ-13 is M and Q-02 (thresholds) is open | BA/Designer: Q-02 numbers before the step that implements REQ-13; PM: assign REQ-26 and backup exclusion (checked: not touched here) to a step so they are not lost; Engineer or TA: before UI step make sure "no icon below 32 px" is decided |
| 6 | Windows without Wine: `game_exe` reads only the Wine layout; `windows_pc` games get generated art | acceptable now (graceful: no icon, no error); unverified on Windows (CI is off) | TA/BA: REQ-PCART mentions all PC games; confirm Windows is out of scope for this item, or add a step; the PM should note it needs a Windows run |

## Other observations (not defects)
- `refresh` re-writes the exe from the disc and re-patches; the hook re-saves the original icon there: correct and intended; not tested through `refresh` directly (only `apply_recipe`).
- `windows_pc::prepare` may patch the icon without the pre-patch hook (Engineer's backlog note). If so, the kept icon is missing and `icon_for` will return none for an app-patched exe: generated art, not wrong, but the publisher icon is lost. Worth a backlog item; I did not verify.
- `icon_for` refreshes the mtime of a kept file for a patched exe so the exe is not re-read: fine, but an exe changed back by the user would not be noticed until its mtime passes the cache's (tied to deviation 3).

## What was not verified
No real window, no tile, no screenshot, no UI (design gate: nothing yet to compare). Lazy path not run in the real app or on the real library, only the two real exes through `pe_icon`. GGST (AT-PCART-03) exe absent. Time per exe and memory not measured beyond my fuzz timing. `run_installer` hook read only. Windows and Linux not run. Over-96 MB path only with a synthetic sparse file. REQ-PCART-22/23, 26, 28, 50 not testable at this step.

## Defects
None. No DEF file raised.
