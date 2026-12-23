---
id: TEST-STEAM-1-S3-r8
status: draft (waiting for the go for the real runs)
date: 2026-12-23
author-role: tester
sources: >
  worktree .claude/worktrees/eng-steam3, head 43f09ed (one test-only commit on 8da2a28), handoff r8;
  r7: 2026-12-23-test-steam1-slice3-r7.md; tech design section 9; ADR-011
links: STEAM-1; CD-006; CD-031
---
Role: tester

# Test report: STEAM-1 slice 3, Tester round r8 (real-Steam runs), part 1: before the go
- Build tested (commit): 43f09ed, a clean `git archive` extract (`out/x-43f09ed`). PRO-34: the worktree was clean and HEAD = 43f09ed.
- Environment: macOS, Apple Silicon, one Mac.
  - Release test binary built with my own target (CD-031): `target-s3-rel`, `cargo test --release -p vuretro-library --lib --no-run`, ok.
  - The stakeholder's app (built from 8da2a28, the same product code) runs as PID 79316, with Steam set up and signed in in its own prefix.
  - The machine was heavily loaded during the preparation: load average 35–39, about 38 % CPU idle.

## 1. Verdict: not yet given
The merge verdict waits for the real runs in part 2, after the coordinator's go.

## 2. Before the go
- **Diff 8da2a28..43f09ed:** run (read). Only `crates/library/src/adapters/steam/tests.rs` and the handoff changed.
  - The two real tests take the prefix from `VURETRO_TEST_STEAM_PREFIX`, and fall back to G-1.
  - The release budget is unchanged (20 ms; debug 3x), and so are the assertions.
  - One assertion was added: a named prefix that is missing fails instead of measuring the fake one.
  - No product code changed.
- **The Engineer's finding** ("time_bound 1 -> 2 -> 3, warm 21.9 ms on G-1"): looked into, by code reading and a read-only diagnostic.
  - The code (`matching.rs`, `Tie::ours_with_regions`) keeps the verdict of every walked candidate once the process is at least 5 s old (`SETTLED_SECS`), however the walk ended: hit, ended, call bound or time bound.
  - Only a candidate younger than 5 s is asked again on the next probe. That is by design: `a_process_too_young_to_have_reached_its_server_is_asked_again`.
  - So a settled process that hit the time bound is **not** re-walked.
  - The diagnostic was an extra ignored test in a scratch copy, run by exact name in release against G-1 with the variable unset, as the Engineer did. Nothing was started or signalled, and no path or value was printed. Results, 4 runs of cold/warm/warm:
    - The walk count did not change after the cold round in any run (22, 21, 21, 21). The warm rounds did no walk and no new time bound.
    - Warm probes: 15.4 / 114 ms, 10.3 / 9.9 ms, 15.2 / 12.7 ms, 13.2 / 12.3 ms.
    - The one 114 ms warm round had no walk, so it is the cost of reading about 710 processes on a loaded machine.
  - The candidates seen were the app prefix's Steam processes (steam, steamservice, up to 11 steamwebhelper, explorer, services, plugplay, rpcss, svchost, winedevice), plus the two stale G-1 winedevice processes. None is tied to G-1 by its descriptors, so each is walked once.
  - Steam keeps starting new steamwebhelper processes (ages 39, 59 and 79 s were seen). A webhelper younger than 5 s is walked in every one of the back-to-back rounds. This explains the Engineer's one extra time-bound walk per round. It is not a missing cache.
  - Classification: **not a defect**. The warm probe repeats a walk only for a process younger than 5 s, as designed.
  - Two observations go to the TA, not as defects:
    - (a) The 10 ms region time bound is checked between `proc_pidinfo` calls, so one slow call overruns it. Single walks of 25, 25 and 66 ms were measured under load. The bound is a soft one.
    - (b) The warm probe on a loaded machine is 10–15 ms, with spikes. That leaves little margin under the 20 ms release budget whatever the walk does.
- **Prepared commands**, run by exact name, never a broad `--ignored` filter. `P` = the app prefix (found); `<bin>` = the release test binary.
  - `VURETRO_TEST_STEAM_PREFIX="$P" <bin> --ignored --exact --nocapture adapters::steam::tests::play::real_probe_timing`
  - `VURETRO_TEST_STEAM_PREFIX="$P" VURETRO_TEST_GAME_DIR="$P/drive_c/Program Files (x86)/Steam/steamapps/common/<Portal's folder>" <bin> --ignored --exact --nocapture adapters::steam::tests::play::real_tie_classifies_the_running_game`. Portal's folder name is to be read from `steamapps/common` at the go; at preparation time the folder was empty.
  - In-game CPU of the app (PID 79316): its CPU time read through `ps` at the start and end of about 60 s, plus samples every 5 s. Pass when it averages at most 1 % of one core. Read only.
- **The game change:** Spacewar could not be installed in the app prefix, so the stakeholder installs Portal instead. At the go I will also record whether Play started the game at all: a Portal process tied to the app prefix.

## 3. Part 2: the real runs (after the go)
Not run yet: waiting for the coordinator's go.
