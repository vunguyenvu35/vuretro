---
id: TEST-STEAM-1-S3-r10
status: draft
date: 2026-12-23
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam3, head 7464f82 (90cba06 red, bb3174a code, 7464f82 handoff r10), tested as a clean git archive extract;
  TA conformance slice 3 "r9 gaps" and "r9 test result rulings"; tech design STEAM-1 4.4 and 9
links: STEAM-1; DEF-STEAM3-07; CD-006; CD-031; r9: 2026-12-23-test-steam1-slice3-r9.md
---
Role: tester

# Test report: STEAM-1 slice 3, Tester round r10 (DEF-STEAM3-07 fix, steam.log rotation, argv re-read)
- Build tested (commit): 7464f82, a clean `git archive` extract. PRO-34: the worktree was clean and HEAD = 7464f82.
- Environment: macOS, Apple Silicon, one Mac. Own cargo targets: `target-s3`, `target-s3-tauri`, `target-s3-rel`, and `target-mut10` for mutants. I started, stopped or signalled nothing.

## 1. Verdict: PASS. Slice 3 at 7464f82 may merge
0 blocker, 0 major, 0 open defects, and no case left unrun in the scope of r10. DEF-STEAM3-07 is closed by the 5-minute measurement.

**Part A passes:**
- the code matches the TA's four r9 test-result rulings;
- the changed expected values are justified;
- 4 of 4 mutants are killed;
- all scoped checks are green;
- `real_probe_timing` passes in release (warm 14.5 ms against 20 ms).

**Part B passes**, on the rebuilt bundle (built 09:13 from bb3174a, path `.claude/cargo-target/app-s3/release/bundle/macos/Vuretro.app`):
- **The 5-minute in-game CPU window** (TA ruling 1): **0.87 % of one core**, 2.61 s of CPU in 300 s, with the game alive throughout. Taken on the final run: app PID 61507 (started 18:03:03), game PID 61790. Budget ≤ 1 %, so it passes, and no per-thread sample was needed.
- **Three Plays started the game, with no `Play failure tie:` line.** The three were cold at 17:58, warm at 17:59, and the final one at 18:03. The final one was announced as warm, but the app was restarted, so it started Steam cold.
- **The rotation kept every run:**
  - `steam.log.1` holds the 17:58 and 17:59 Plays;
  - `steam.log` holds the 18:03 Play, starting with its `Play: app` line written again after Steam started.
- **Slowest probes:** 28, 20 and 32 ms, all within 50 ms.
- **Privacy:** no Steam ID and no account or persona name in either file (not found).

**Residual risk:** the margin is thin. After the first 40 s the steady rate was 0.92 % (2.40 s in 260 s), against about 0.4 % in the first 30 s. Over the 5 minutes the budget holds, but a heavier page or another app thread could push it over. Suggested for the backlog: a per-thread look at the app in game, to find the ~0.5 % outside the Steam probe that the Engineer suspects (gamepad and others).

## 2. Part A
Scope: `git diff --name-only bffab5c..7464f82` lists the Steam adapter (`client, log, matching, mod, play, real, tests, tie_macos`) and the handoff. There is no core, UI or src-tauri source change. I still ran the checks the coordinator asked for.

Checks:
- `cargo fmt --all --check`: run, ok. src-tauri fmt: run, ok.
- `cargo clippy --workspace --all-targets -- -D warnings`: run, ok.
- `cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner`: run, ok, 0 failed:
  - core: 129 (1 ignored) + 4 + 160;
  - library: 643 (18 ignored);
  - play: 107;
  - runner: 72 (1 ignored).
- src-tauri: `cargo clippy -D warnings`: run, ok. `cargo test`: run, ok, 20 passed.
- `real_probe_timing`, release, by exact name, default G-1 prefix, read-only: run, ok.
  - 686 processes, 0 tied.
  - Cold 15.1 ms; warm 14.5 / 14.2 ms, against a budget of 20 ms.
  - Each round spent its 6 ms walk budget on one partial walk of an "other" process. The old app's Steam runs in another prefix, and nothing of G-1 is tied, as the handoff notes.
- npm, ui-shots: skipped, no UI change (CD-006).
- Full suite: skipped, not asked.

The code against the TA's r9 test-result rulings (read):
1. **L1, the steady follow** (`play.rs`).
   - After `STEADY_AFTER` = 3 full looks in a row see the game, a probe checks only the known (PID, start time) pairs. It uses `SteamSys::alive`, one `proc_pidinfo(PROC_PIDTBSDINFO)` call comparing the start time.
   - A full look still runs every `FULL_EVERY` = 10 s, and at once when none of the known processes is alive, before the end debounce.
   - The end rule and `ran_for` are unchanged.
   - Conforms.
   - **L2, one look per tick** (`client.rs`): the follow leaves each full look in `shared_look`. `status()` uses it while it is at most 12 s old, and the slot is cleared at the game's end and on drop. Conforms.
2. **Budget wording.** No code change. The slowest probe stays on the `steam.log` stats line. To be checked against 50 ms in Part B.
3. **Rotation** (`log::rotate`).
   - At a Steam start: cap at 1 MiB, rename to `steam.log.1` (replacing the older file), then start a new file.
   - Play writes `Play: app <id>` again after it starts Steam.
   - Conforms.
4. **Command-line re-read** (`matching::look`, `ArgvRecheck`). Processes younger than 5 s whose command line is empty or Wine's loader name (`wine`, `wine64`, `wine-preloader`, `wine64-preloader`, `start.exe`) are read again at the next look, through sysinfo with `cmd: Always`. Conforms.

Changed expected values. Both removed assertions are on the handoff's list and follow from the rulings:
- The long follow test keeps 590..=610 looks in total (full looks plus liveness checks), and now also requires 115..=140 full looks.
- The old-log test now checks that the old run is in `steam.log.1`, not lost.

The Engineer's own new test, the vanished-process test with its end at 33..37.5 s, follows the unchanged end rule.

Mutants (scratch copies, every source touched, separate target, `adapters::steam` tests), 4 of 4 killed:
- **MA**, a full look every 2 s once steady: killed by `a_steady_game_gets_no_full_look_between_the_ten_second_probes` and `the_game_is_followed_by_its_own_processes_and_its_time_is_its_own`.
- **MB**, a vanished process does not trigger an immediate full look: killed by `a_vanished_game_process_gets_a_full_look_at_once_before_the_end_wait`.
- **MC**, `steam.log` emptied instead of rotated: killed by `a_cold_start_keeps_the_previous_log_and_its_failure_line_in_steam_log_1` and `open_steam_starts_it_with_a_fresh_log_or_hands_the_request_to_the_running_one`.
- **MD**, a young loader-named command line never read again: killed by `a_young_process_seen_as_wines_loader_is_read_again_and_becomes_the_game`.

## 3. Part B: real runs (read-only; I started, stopped or signalled nothing)
- **Earlier attempts (11:28–17:57):** no Play. The old r9 app (PID 99415, started 08:52) was the one running, and the Mac slept for most of that time. Those watch logs are kept, but they are superseded.
- **The run that counts:** a watch from 17:58:06, `ps` every 10 s. Log: `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/out/watch-r10c.log`.

| What | Seen |
|---|---|
| App | PID 54702, started 17:58:30, path = the rebuilt bundle; no `steam.exe` before it (cold) |
| Cold Play | Steam up by 17:58:47; game `Pentasma.exe` PID 55076 from about 17:58:46 to 17:59:15 (about 30 s); `steam.log`: `Play: app` at 1798023520, `is running` 7 s later |
| Warm Play | same Steam; game PID 55964 from about 17:59:18 to 18:00:33 (about 75 s) |
| CPU, warm (`ps -o time=`, app 54702) | 17:59:27–18:00:28: 0.47 s in 61 s = **0.77 %**; steady 17:59:37–18:00:28: 0.22 s in 51 s = **0.43 %** |
| CPU, cold | 10 s captured: 0.06 s = 0.60 % (too short to judge) |
| Per-thread sample | not taken: under budget |

The app's logs (read):
- **`steam.log`** (172 KB):
  - starts with the cold Play's `Play: app 1226360`, written again after Steam started;
  - cold Play: `14 process probes, the slowest took 28 ms` and `Play end tie: 17 processes; walks: 8 tied, 1 partial (cursor), 1 not tied`;
  - warm Play: `Play: app`, `is running`, `first process probe took 9 ms`, `36 process probes, the slowest took 20 ms` and `Play end tie: 18 processes; walks: 9 tied, 1 partial (cursor), 1 not tied`.
- **`steam.log.1`** (163 KB): the run before, which is the morning's r9 Plays with their `Play end tie:` lines. It ends with the cold Play's first `Play: app` line, written just before the rotation. **Both Plays' lines are kept, and the run before survives.**
- **Slowest probe:** 28 ms and 20 ms, both ≤ 50 ms (TA ruling 2).
- **`Play failure tie:` lines:** 0 in both files, which matches "no error shown".
- **Privacy, counts only:** SteamID64-like values not found and account or persona name keys not found, in both files.


**The final run (18:03–18:11), the 5-minute window.** Log: `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/out/cpu5-r10.log`.
- App PID 61507, started 18:03:03 from the rebuilt bundle. Before it there was no Steam, so the Play started Steam cold.
- Game `Pentasma.exe` PID 61790, seen at 18:03:21, ended at about 18:10:51 (about 7.5 min).
- The window ran from 18:03:36 (15 s after the game appeared) to 18:08:36, with the app's CPU time sampled every 10 s and the game alive at every sample:
  - 1.15 s at the start, 3.76 s at the end: **2.61 s in 300 s = 0.87 %**;
  - the rate was 0.40–0.43 % for the first 30 s, then 0.9–1.0 % per 10 s interval, which is 0.92 % from 40 s to 300 s.
- `steam.log`: `Play: app 1226360` (written again after the start), `is running`, `first process probe took 11 ms`, `220 process probes, the slowest took 32 ms` and `Play end tie: 18 processes; walks: 9 tied, 1 partial (cursor), 1 not tied`.
- `steam.log.1`, after this run's rotation: the 17:58 and 17:59 Plays with their end lines, and this Play's first line.
- 0 failure lines. SteamID64-like values not found; account or persona name keys not found.

## 4. Defects
- New: none.
- Closed: DEF-STEAM3-07 (in-game CPU): 0.87 % over a continuous 5-minute window in game, within the ≤ 1 % budget.

## 5. Not run, and why
- **An arm64 build:** none exists. The x86_64 run met the budget, which counts per tech design 9.
- **A real game whose command line starts as Wine's loader:** none was seen, so the re-read is covered by its unit test and mutant only.
- **A truly warm Play inside the 5-minute window:** the final run's app was restarted, so Steam started cold. The 17:59 warm Play (61 s) measured 0.77 %.
- **Idle-Steam budget (≤ 0.1 %):** not asked.
- **Other OS, Intel:** not run.

## 6. For the PM
- Slice 3 at 7464f82 has the Tester's PASS. All rounds' cases are run or closed.
- Backlog suggestion (not a merge condition): a per-thread look at the app's in-game CPU, given the thin margin (0.87 % average, about 0.92 % steady).
