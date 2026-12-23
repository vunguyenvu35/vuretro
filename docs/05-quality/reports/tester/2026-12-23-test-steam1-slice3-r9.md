---
id: TEST-STEAM-1-S3-r9
status: draft
date: 2026-12-23
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam3, head bffab5c (6a96615 red, 1d60646 code, bffab5c handoff r9), tested as a clean git archive extract;
  DE report 2026-12-23-steam-handoff-app-prefix.md section 7; tech design STEAM-1 "Revision 2026-12-23" (rulings 1-7) and section 9 budgets;
  the stakeholder's app bundle built from 1d60646 (x86_64), real Plays of Pentasma Free in the app prefix
links: STEAM-1; ADR-011; CD-006; CD-031; r8: 2026-12-23-test-steam1-slice3-r8.md
---
Role: tester

# Test report: STEAM-1 slice 3, Tester round r9 (the first-real-Play fix)
- Build tested (commit): bffab5c, a clean `git archive` extract. PRO-34: the worktree was clean and HEAD = bffab5c.
- Environment: macOS, Apple Silicon, one Mac.
  - Own cargo targets: `target-s3`, `target-s3-tauri`, `target-s3-rel` (release), and `target-mut9` for mutants.
  - The real Plays ran on the stakeholder's app bundle built from 1d60646. Product code is identical to bffab5c; the bundle is x86_64 under Rosetta.
  - I started, stopped or signalled nothing of Steam, the game or the app. I read `ps`, the tie (proc_pidinfo, read-only) and the app's logs.

## 1. Verdict: FAIL on one budget, everything else PASS. Not mergeable as is: stop-and-report under tech design 9
**The failing budget:**
- The app's in-game CPU was **1.07 % of one core** (0.64 s of CPU in 60 s, Play 3) against the budget of ≤ 1 % ("over 1 % of a core, that is stop-and-report", tech design 9).
- It is over by 0.07 points, in one 60 s window, on x86_64 under Rosetta. Tech design 9 asks for an arm64 re-run before stop-and-report. That was not possible here: there is no arm64 app build, and the game was closed.
- DEF-STEAM3-07 (minor) records it, with what would settle it.

**What passes:**
- The code conforms to rulings 1–6.
- The red-test list of ruling 7 is present.
- Every changed expected value is justified by the ruling.
- 5/5 mutants are killed.
- All scoped checks are green.
- On the real machine, Play started the game in every run I caught: 2 cold and 1 warm.
- Both real tests passed while the game ran.
- The warm probe is 9.7–10.1 ms against the 20 ms budget.
- No `Play failure tie:` line was written.
- No Steam ID or account name is in any of the app's logs.

The PM decides with the TA: accept a re-measurement (arm64, or a longer window), or treat 1.07 % as a stop.

## 2. Part A: code, tests, mutants, checks
Scope: `git diff --name-only 43f09ed..bffab5c` lists core `steam_play.rs`, the Steam adapter (`client, command, matching, mod, play, probe, real, tests, tie_macos`) and the handoff. There are no UI or src-tauri sources and no dependencies.

Checks:
- `cargo fmt --all --check`: run, ok. src-tauri fmt: run, ok.
- `cargo clippy --workspace --all-targets -- -D warnings`: run, ok.
- `cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner`: run, ok:
  - core: lib 129 (1 ignored), architecture 4, service 160;
  - library: lib 636 (18 ignored);
  - play: 107;
  - runner: 72 (1 ignored).
- src-tauri: `cargo clippy -D warnings`: run, ok. `cargo test`: run, ok, 20 passed.
- `real_probe_timing`, release, by exact name, default G-1 prefix with no Steam running: run, ok.
  - Cold 15.6 ms, with 1 hit and 1 partial walk.
  - Warm 9.3 ms (the partial walk finished from its cursor) and 8.0 ms (no walk).
- npm test, npm run build, ui-shots: skipped, no UI file changed (CD-006).
- Full suite: skipped, not asked.

The code against the rulings (read):
1. **Tie** (`matching.rs`).
   - `Verdict::{Ours, NotOurs, Walking{cursor, calls}}` per (PID, start time, server).
   - A budget or call cut keeps the cursor, and the cursor never moves back (`max(cursor)`).
   - "Not ours" is stored only after a complete walk or a failed call on a process at least 5 s old, or at the 65,536-call cap (`REGION_LIFETIME_CALLS`).
   - The per-walk 4096-call / 10 ms bound is gone.
   - `region_paths` resumes from the cursor and requires the address to increase.
   - Conforms. A younger process whose walk is complete is walked again from 0, as noted in the handoff.
2. **Order and budget.** Candidates are classified first and sorted Steam, Game, Helper, Other. "Other" is walked only with `others` (the probe's `any` and Play's `prefix_seen`) and only when nothing of rank < Other is tied. The `WALK_BUDGET` of 6 ms is shared by one look. Conforms.
3. **Spawned child.**
   - `start()` follows the child for `Silent` and `Plain` and detaches every other start.
   - `child_seen` counts it as Steam while `try_wait` says it runs and its start time has not changed. It fails closed when it cannot be asked.
   - It lives in memory only.
   - `probe()` and Play's `steam_running` count it.
   - Conforms.
   - Edge (observation): an Open Steam (`Plain`) pressed while Steam already runs is also followed, and detaches the earlier child. The ruling names `Plain`, and `prefix_seen` still covers the gap.
4. **EARLY_END** (`core::steam_play::wait_and_launch`).
   - Play waits while the child runs.
   - Otherwise it fails 10 s after the later of the last sighting (a tie, the prefix's wineserver, or the child) and the child's exit.
   - Without a child, the 10 s count from the start or the last sighting.
   - `READY` stays the bound, and a failed spawn is still `steamDidNotStart` at once.
   - Conforms.
5. **Failure line.**
   - `note_failure` writes `Play failure tie: …; spawned child alive: yes|no, exit code: n|none` on every failure except `cancelled`, including a refused folder and a missing engine.
   - The numbers are counted since this Play began.
   - The end line is now `Play end tie: …`.
   - Conforms.
6. **One environment, and uninstall.**
   - The builder sets the same environment for every `Action`, and `every_steam_command_carries_the_same_environment` covers all 10 Actions on 4 machine shapes.
   - Uninstall is `[steam.exe, "--", "steam://uninstall/<id>"]`.
   - Conforms.

Changed expected values (from the removed assertions in the diff): each one is on the handoff's list and follows from the ruling:
- the uninstall form;
- the storage-helper case, 35 calls / 2 walks before and 31 / 1 now, plus a new case for when nothing else is tied;
- the per-walk bound constants dropped, and "a walk past its bound … is not ours" replaced by the cursor, settled and lifetime-cap tests;
- the end-line format;
- the real tests looping until tied.

No other expected value changed.

Mutants (scratch copies, separate target, scoped Steam tests), 5/5 killed:
- **M1**, a bounded walk stored as "not ours": killed by
  - `a_bounded_walk_of_an_old_process_is_not_cached_and_resumes_from_its_cursor`,
  - `one_walk_budget_is_shared_per_probe_and_steam_is_walked_before_other`,
  - the lifetime-cap test.
- **M2**, the spawned child never followed: killed by
  - `a_play_whose_spawned_steam_lives_but_is_not_yet_tied_waits_for_it`,
  - `the_steam_the_app_started_counts_as_steam_while_it_lives_whatever_its_command_line`,
  - `a_spawned_steam_that_exits_with_nothing_left_did_not_start_ten_seconds_later`.
- **M3**, EARLY_END counted from the spawn: killed by 5 core `steam_play` tests and 2 adapter tests (self-update, child exit with the server alive, no child).
- **M4**, the environment differs on `AppLaunch`: killed by `every_steam_command_carries_the_same_environment` and the builder test.
- **M5**, uninstall without `--`: killed by `uninstall_hands_steam_its_uninstall_link_and_changes_no_file` and the builder test.

The first M4/M5 run reused M3's stale core artifacts, because the copies kept the old timestamps. I re-ran both with every source touched; the results above are the clean ones.

## 3. Part B: real Plays with the stakeholder (read-only)
**What I caught.** A `ps` watch every 5 s from 08:50:11 until the coordinator said the runs were done. It saw 3 Plays of Pentasma.exe in the app prefix:

| Play | Game PID, seen | Cold/warm | Started? | Observed |
|---|---|---|---|---|
| 1 | 97554, 08:51:49 | cold: no steam.exe at 08:51:33, Steam up 08:51:39, app 96498 | yes | game up about 15–20 s; app quit 08:52:09 |
| 2 | 99881, 08:52:40 | cold: the app restarted (99415), Steam up 08:52:35 | yes | game up about 50 s |
| 3 | 2769, 08:54:07 | warm: same Steam PID as Play 2 | yes | game up about 2 min 15 s |

The stakeholder reports 6 runs (3 cold, 3 warm) with no error shown and cold starts waiting about 10 s. The other 3 happened outside my watch: before 08:50:11, or after it as counted by the stakeholder. **Not caught by me: 3 of the 6 runs.**

Real tests (release, by exact name, `VURETRO_TEST_STEAM_PREFIX` = the app prefix, `VURETRO_TEST_GAME_DIR` = `…/steamapps/common/Pentasma Free`, found):
- **Play 2, game running, `real_tie_classifies_the_running_game`: ok.** Tied: Steam (steam.exe), Game (Pentasma.exe) and 5 Helpers. The first probe took 2.1 ms, and the next probe needed no walk.
- **Play 2, `real_probe_timing`: ok.** Cold 13.4 ms, warm 9.7 / 10.1 ms, 6 tied, 1 wineserver holding the prefix's directory.
- **Play 3, `real_tie_classifies_the_running_game`: ok.** Same picture: Steam, Game and 5 Helpers.
- **Play 1, both tests, run in the game's last seconds:**
  - `real_probe_timing` passed (warm 8.9 ms), but tied only 1 process.
  - `real_tie_classifies_the_running_game` failed on "steam.exe": only 2 Wine candidates were seen, and only an old `winedevice.exe` was tied.
  - The game was gone at 08:52:04 and the app quit at 08:52:09, so this was a shutdown in progress. Not counted as a product failure, but the cause is not established (section 6).

In-game CPU of the app (its CPU time from `ps` at the start and end, only while the game ran):
- **Play 3: 0.64 s in 60 s = 1.07 % of one core. Over the ≤ 1 % budget** (DEF-STEAM3-07).
- Play 2: a 20 s window that ended with the game's exit: 1.55 % including the end handling. The samples while the game ran were 0.0 %, 1.6 % and 0.0 %. Too short to judge.
- Play 1: not measured.

The app's `steam.log` after the runs (read):
- Play 2: `Play: 28 process probes, the slowest took 25 ms` and `Play end tie: 15 processes; walks: 3 tied, 0 partial (cursor), 1 not tied`.
- Play 3: `Play: app 1226360`, `… is running`, `68 process probes, the slowest took 36 ms` and the same `Play end tie:` numbers.
- `Play failure tie:` lines: 0, which matches "no error shown".
- Play 1's lines are not in the log, and neither is the `Play: app` line of either cold Play. A cold start empties `steam.log` ("its log starts empty") after Play has written its first line (section 6).
- Privacy, counts only:
  - SteamID64-like values: not found in steam.log or any other app log.
  - Account or persona name keys: not found.

## 4. Defects
- **New: DEF-STEAM3-07 (minor), in-game CPU 1.07 % > 1 %.** Report: `docs/05-quality/reports/tester/2026-12-23-DEF-STEAM3-07-in-game-cpu-over-budget.md`.
- Closed: the first real Play's "Steam did not start" while Steam ran (DE section 7). It did not recur in the 3 Plays caught, and per the stakeholder in none of the 6.

## 5. Not run, and why
- **3 of the stakeholder's 6 Plays:** outside my watch window.
- **CPU on Play 1, and over a full 60 s on Play 2:** the games were closed before then.
- **An arm64 re-measure of the CPU and the probe** (tech design 9's step before stop-and-report): there is no arm64 app build, and the game is closed now.
- **A real Steam self-update and a real failed Play:** none happened, so `Play failure tie:` was never seen in real use. It is covered by unit tests.
- **The idle-Steam budget** (≤ 0.1 %, 5 min): not asked this round, not run.
- **Other OS, Intel:** not run.

## 6. Observations and residual risks (for the TA/PM)
- **The cold start empties `steam.log` after Play has written to it.** The `Play: app` line of a cold Play is lost. So is everything a previous Play wrote, including a `Play failure tie:` line, once the next cold start happens. The ruling-5 diagnostics therefore survive only until the next cold start. Suggest: empty the log before writing the first Play line, or keep the previous Play's lines.
- **Play 1's failed tie while closing.** In a fresh process table, steam.exe and the game were not Wine candidates (`is_candidate` needs a Windows path as the first argument) in their last seconds. The cause is not established, and the product was not affected.
- A related risk: the app's persistent table reads the command line once (`OnlyIfNotSet`). A process first seen before Wine rewrites its arguments would stay a non-candidate. Ruling 3 covers this for the spawned Steam; for the game it would show as `gameDidNotStart`. This did not happen in the Plays caught.
- **The slowest in-app probe was 25 ms and 36 ms**, versus "≤ 20 ms each" in tech design 9. The warm probe measured by the test is about 10 ms; these slowest values are single spikes from a cold walk or machine load. The TA should say whether the budget means each probe or the warm probe.
- **Sign-in check while the child runs:** this is the Engineer's open question, waiting for the TA.
- **Stakeholder notes routed elsewhere:** the extra Steam Dock icon (STEAM-TRAY-1), and "Play Game" staying enabled while the game runs (sent to the Designer).
