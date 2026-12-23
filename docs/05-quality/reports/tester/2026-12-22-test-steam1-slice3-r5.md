---
id: TEST-STEAM-1-S3-r5
status: draft
date: 2026-12-22
author-role: tester
sources: >
  handoff docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice3.md, r5 section (head dc7e47c, code 20c044f, red c536e97, on top of 489f9b5);
  ADR docs/02-architecture/adr/ADR-011-steam-process-tie-by-wine-server-dir.md; tech design docs/03-design/STEAM-1/tech-design.md (sections 9 and "Revision 2026-12-22 (G-1 B2)");
  TA conformance docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice3.md (r4 addendum);
  the macOS SDK header <sys/proc_info.h>; the Domain expert's real-Steam results for r5 as relayed by the coordinator (G-1 results report, "Slice 3 r5 real check");
  rounds r1-r4 of this item (this folder)
links: STEAM-1; ADR-011; CD-030; CD-006
---
Role: tester

# Test report: STEAM-1 slice 3 (Play through Steam) r5 (mapped-region pass)
- Build tested: dc7e47c (code 20c044f). I tested a clean `git archive dc7e47c` extract (`steam-tests/out/x-dc7e47c`). The extra cases ran in a second copy (`out/x-dc7e47c-extra`), never in the worktree.
- Environment: macOS Darwin 27.2, one machine, debug builds.
  - Own cargo target folders (`target-s1`, `target-s1-tauri`; PRO-35/CD-031), `CXXFLAGS` set.
  - I started no Wine, Steam or game.
  - The only processes I started were short-lived `python3 -I` children that map a temp file and sleep 3 s. The test waited for each one; none is left (`pgrep` empty).
- Intake (PRO-34):
  - Worktree `git status` was empty at HEAD dc7e47c, and still was at the end.
  - Diff since r4: `crates/library/src/adapters/steam_play/{tie_macos,matching,mod,real,game,tests}.rs` and the handoff. No dependency or lock change.

## 1. Verdict: PASS (of dc7e47c)
0 blocker, 0 major, no new defect.
- Every point the PM asked me to test holds, under both the Engineer's tests and my 3 extra cases.
- The unsafe region walk matches `<sys/proc_info.h>`: I checked it by reading the header and by compiling C against it.
- The Domain expert ran the real-Steam ignored tests; I deliberately did not run them, as instructed. Their results are in section 5 and support the tie on a live Steam with Spacewar.

Condition (a merge item, not a defect; section 6): the probe timing target (at most 20 ms per probe) is not shown for the shipped build.
- The only measurement with Steam running is a debug build: 25.4 ms cold, 20.7 ms warm.
- Measure it in a release build before the slice 3 merge.

## 2. Checks (scoped, CD-006)
Rows matched: `crates/**/*.rs` (library). The direct dependents are runner and src-tauri. Core is not touched.

| Check | Result |
|---|---|
| `cargo fmt --all --check`; `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check` | run: clean |
| `cargo check --workspace --all-targets` | run: ok (only the known minifb C warning) |
| `cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings` | run: clean |
| `cargo test -p vuretro-library -p vuretro-runner` | run: library 551 pass (+18 ignored); runner 72 pass (+1 ignored). Same as the handoff. The flaky `other_threads_do_not_count_as_nested` passed first time |
| `cargo test -p vuretro-core --test architecture` | run: 4 pass |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`; `cargo test --manifest-path src-tauri/Cargo.toml` | run: clean; 14 pass |
| Engineer's macOS self-mapping test `the_region_reader_finds_a_file_this_process_only_maps` (a normal macOS test, run in the suite) | run: pass |
| Engineer's r5 region tests: `a_process_that_only_maps_its_server_files_is_tied_by_the_region_pass`, `the_region_pass_runs_only_for_an_untied_uncached_candidate`, `a_walk_past_its_bound_or_that_fails_is_not_ours`, `the_bounds_are_the_tech_designs`, `the_command_line_shape_seen_on_the_real_mac_is_the_game`, `the_follow_tells_steams_log_how_the_region_pass_went_in_numbers_only` | run: all pass |
| Struct sizes and the constant against the SDK: a C program compiled with clang against `<sys/proc_info.h>` (also builds for arm64) | run: `proc_regioninfo` 96 bytes, `proc_regionwithpathinfo` 1272, `vnode_fdinfowithpath` 1200, `vnode_info_path` 1176; offset of the path 248; `pri_address` at 80, `pri_size` at 88; `PROC_PIDREGIONPATHINFO` 8, `PROC_PIDFDVNODEPATHINFO` 2. These match the Rust `const` asserts and field order |
| My extra cases `tx5_*` (4.2), 3 runs | run: 3/3 pass each time |
| Ignored `real_tie_classifies_the_running_game`, `real_tie_with_regions_ties_the_mapping_only_webhelper`, `real_probe_timing`, `real_sysinfo_environ_has_wineprefix`, `real_tie_on_the_g1_prefix` | skipped by me: the PM's instruction (the Domain expert ran them against a live Steam with Spacewar). Their reported results are in section 5 |
| UI (`npm test`, `npm run build`), the screenshots and the design gate | skipped: no `ui/` file is changed in r5 |
| Full suite | skipped: the user has not asked "test all" (CD-006) |

## 3. Defects
None new. DEF-STEAM3-01..05 stay fixed: their tests are in the suite and pass.

## 4. What was tested
### 4.1 Unsafe code, read against `<sys/proc_info.h>` (`tie_macos.rs`)
- `ProcRegionInfo` and `ProcRegionWithPathInfo` are `repr(C)` with the SDK's field order and types. Compile-time asserts pin 96 and 1272 bytes, which equal the C sizes above. `PROC_PIDREGIONPATHINFO = 8` matches the header.
- Each call uses a zeroed buffer and passes its exact size. The result is used only when `proc_pidinfo` returns exactly that size; any other return ends the walk:
  - on the first call, the walk is Failed;
  - on a later call, the walk is Ended.
  Both count as "not tied".
- `path_of` checks for a NUL inside the buffer before it builds a `CStr`, so it never reads past the end. It takes only a non-empty UTF-8 path.
- The next address is `pri_address.saturating_add(pri_size)`, and it must be greater than the current one; otherwise the walk is Failed. The walk cannot loop or wrap.
- A PID that does not fit `c_int` is Failed before any call. Both bounds are checked before every call.
- No undefined behaviour found.

### 4.2 Extra cases (mine, in the extras copy only)
- `tx5_region_pass_rules`: a fake process table with 9 PIDs and a counting walk.
  - First probe: only untied candidates with no remembered verdict are walked (7 of 9). A descriptor tie and a non-candidate are not walked.
  - Stats are (walks 7, hits 1, call bound 2, time bound 1, failed 3); Ended counts as failed.
  - Warm probe one second later: only the young process whose not-ours could not yet be remembered is walked again. Every other PID, ours or not, is served from the cache, so no walk runs on a warm probe for a remembered PID.
  - Not ours after a failed or over-bound walk is remembered only once the process is at least 5 s old. Before that it is walked again; after that, never again.
  - A reused PID (new start time) that maps our server is walked again and is tied.
- `tx5_real_region_walk` (real macOS calls):
  - Own process, no hit: Ended in 1.6 to 2.4 ms, well inside 10 ms and 4096 calls.
  - The call bound (1 and 0) gives CallBound; a zero time bound gives TimeBound.
  - PIDs 1, 0, `u32::MAX` and `u32::MAX - 1` give Failed, never Hit.
  - A real child process maps a file under `.wine-501/server-1000011-26fec6b` through libc `mmap` and then closes its only descriptor:
    - the descriptor pass does not tie it;
    - the region walk hits in 0.06 to 1.0 ms;
    - a walk looking for another server's folder does not hit.
  - Note on my own fixture: my first version used Python's `mmap.mmap`, which keeps a duplicate of the descriptor, so the descriptor pass still tied the child. That was my fixture, not the product; with libc `mmap` the case is what it should be.
- `tx5_real_shape_game_and_steam`, with the real command-line shape `[<path with spaces>, ""]`:
  - `...\Spacewar\SteamworksExample.exe` is Game;
  - `steam.exe` is Steam;
  - `steamwebhelper.exe` is Helper;
  - `services.exe` is Other, though it is a candidate.

### 4.3 steam.log
The new line is "Play: region pass on {} processes: {} tied, {} over the call bound, {} over the time bound, {} not tied". Its five values are integers from `RegionStats`; no path, name or argument goes in. The Engineer's test checks this and passes.

## 5. Real Steam (run by the Domain expert, not by me; as relayed by the coordinator, code 20c044f, Spacewar running)
- `real_tie_classifies_the_running_game`: ok.
  - Game: `SteamWorksExample.exe` only. Steam: `steam.exe`.
  - Helper: 5 webhelpers, including the storage service that only maps the server files.
  - Other: steamservice, the overlay and the Wine services.
  - 16 processes tied. Cold 4.72 ms, warm 0.128 ms. 9 region walks, 9 hits, no bound hit.
- `real_tie_with_regions_ties_the_mapping_only_webhelper`: ok, 0.214 ms. This is the case r5 exists for, and it holds on the real Mac.
- `real_probe_timing`: ok, but 25.4 ms cold and 20.7 ms warm for 719 processes, in a debug build. The Domain expert says the sysinfo refresh dominates. Release was not measured.
- I have not seen these runs myself; I report them as given.

## 6. My view on the timing
- **What the target says.** The tech design (section 9) sets at most 20 ms per probe, one probe every 2 s, at most 1 % of one core.
- **How far over.** 20.7 ms warm is 3.5 % over the per-probe figure and about 1.04 % of a core; 25.4 ms cold happens once.
- **The tie is not the cost.** Its share is 0.13 ms warm and 4.7 ms cold; the rest is the sysinfo process-table refresh, which comes from slice 1. My r4 debug run of the same test gave 13.8 ms cold and 13.0 ms warm (710 processes, no Wine running). The difference is the machine's load and the Wine processes' command lines and environments, not r5.
- **Not a defect against slice 3 yet.** The target is for the app as shipped, which is a release build. The only figure over it is from a debug build, and it is over by a margin smaller than run-to-run noise.
- **It is a merge item.** Before the slice 3 merge, run `real_probe_timing` by exact name in a release build (`cargo test --release`) with Steam and a game running.
  - If release stays at or under 20 ms, close the item.
  - If release is over 20 ms, log it as a minor defect against seam 5, slice 1's process table. The fix is a persistent `System` refreshed only for the processes and fields needed, rather than a full refresh each probe. Owner: the TA's call. It does not block slice 3, because the cost does not come from slice 3's code.

## 7. Not verified
- Real Steam, the game and the release timing, by me: run only by the Domain expert, and only as relayed (section 5). The release build timing has not been measured by anyone.
- One machine, one macOS version; not on Intel or another macOS.
- A real game that is ours only through mapped regions, apart from the storage webhelper the Domain expert saw.
- The time bound on a real process: no real walk reached 10 ms, so TimeBound was hit only with a zero bound.
- The UI in r5: there is no UI change; r1-r3 covered it.
