---
id: HANDOFF-STEAM-1-S3-r10
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/01-business-analysis/spec/steam.md (REQ-STEAM-15..20, -26); docs/03-design/STEAM-1/tech-design.md (6, 6.5, 7, revision 2026-12-22: D4, 4.4 sign-in watch, 4.2 guard); docs/03-design/STEAM-1/screen-spec.md (2.7-2.9, 4.3, 4.4, 7, 9.1); docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice2.md (seams 4, 5, install_dir); ADR-010, ADR-007
links: plan docs/08-implementation/reports/engineer/2026-12-22-plan-STEAM-1-slice3.md; STEAM-1; r2 inputs: docs/03-design/reports/designer/2026-12-22-review-steam1-slice3.md, docs/02-architecture/reports/ta/2026-12-22-conformance-steam1-slice3.md, docs/05-quality/reports/tester/2026-12-22-DEF-STEAM3-01..04
---
Role: engineer

# Handoff — STEAM-1 slice 3 (Play through Steam) r10 (DEF-STEAM3-07 in-game CPU, steam.log rotation, argv re-read)
- Inputs: the Tester's r9 report and DEF-STEAM3-07; the TA's rulings "r9 gaps" and "r9 test result rulings" (conformance report, main checkout, not committed); tech design 4.4 and 9 (updated by the TA).
- Commits on top of `bffab5c`:
  - `90cba06`: red tests. They do not compile against the old code (`alive`, `ProcTable`, `look`, `ArgvRecheck`).
  - `bb3174a`: the code.
  - The head commit: this report.
- Measured before the change (read-only, release, a scratch binary linking the library with its own sysinfo features, single-threaded; nothing started; about 1,040 processes on this Mac):

  | Step | CPU per call |
  |---|---|
  | Full `sysinfo` refresh (command line and user `OnlyIfNotSet`) | 8.7 ms |
  | The same refresh with nothing read per process | 8.7 ms |
  | One supervisor `status()` | 9.4 ms |
  | Manifest stamp | ~0 ms |
  | Refresh of one PID | 0.02 ms |

  - In game before: the follow's full look every 2 s cost about 0.45 % of a core, and the supervisor's look every 10 s about 0.09 %. The rest of the Tester's 1.07 % is outside the Steam probe (not measured: the app's other threads, such as the gamepad thread).
  - L3 (a narrower refresh) would save nothing: the cost is the per-process listing, not the fields read. Not done.
  - The sign-in watch runs only after a setup that ended signed out, so it adds no `reg query` in game.
- What changed (TA rulings):
  1. **L1, steady follow.** Once 3 full looks in a row saw the game, the 2 s probe only checks the game's known (PID, start time) with `proc_pidinfo(PROC_PIDTBSDINFO)`, through the new `SteamSys::alive`. A full look still runs every 10 s, and at once when none of the known processes is alive, before the 5 s end debounce. The end rule and `ran_for` are unchanged. Expected in game: about 8.7 ms per 10 s plus about 5 x 0.02 ms, roughly 0.09 % of a core for the follow.
  2. **L2, one look per tick.** The follow leaves each full look in a shared slot. The supervisor's `status()` uses it when it is at most 12 s old, and the slot is cleared when the game ends or its process is dropped. `has_processes`, Remove and the quit path still take their own fresh look.
  3. **`steam.log` rotation.** At a Steam start, `steam.log` is capped at 1 MiB, then renamed to `steam.log.1` (replacing the older one), and a new `steam.log` is started. Play writes `Play: app <id>` again after it starts Steam. The page's log path is unchanged (the current file).
  4. **Command line re-read.** `matching::look` reads again, at the next look, the young (< 5 s) processes whose command line is empty or Wine's loader name (`wine`, `wine64`, `wine-preloader`, `wine64-preloader`, `start.exe`). `RealSys` uses it through `ProcTable` (sysinfo refresh of only those PIDs with `cmd: Always`).
  5. **Budget wording (ruling 2).** No code change. The slowest probe stays in the `steam.log` stats line; over 50 ms in a Tester run is a defect.
- Expected values changed by the ruling:
  - The long follow test now checks 590..=610 looks in total (full looks plus liveness checks), of which 115..=140 are full looks. Before, it checked 590..=610 full looks.
  - The Open Steam test also checks that the old log is in `steam.log.1`.
- Changes in `bb3174a` to tests I wrote this round, before any hand-off:
  - In the vanished-process test, the end time is now 33..37.5 s instead of 35..38.5 s. The end rule counts from the last look that saw the game (unchanged rule; my first bound was wrong).
  - New: a read-only test of `alive` on the test's own process.
- Self-check (not a PASS confirmation). Clean `git archive` extract of `bb3174a`, own targets `steam3` / `steam3-tauri`:
  - `cargo fmt --all --check`: ok. `cargo clippy --workspace --all-targets -- -D warnings`: ok.
  - `cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner`: ok.
    - core: 129 (1 ignored) + 4 + 160.
    - library: 643 (18 ignored).
    - play: 107.
    - runner: 72 (1 ignored).
  - `src-tauri`: fmt ok, clippy ok, 20 tests ok.
  - `real_probe_timing`, release, by exact name, G-1 prefix read-only, no Steam: ok.
    - 709 processes, 0 tied.
    - Cold 17.2 ms; warm 15.5 / 15.3 ms (limit 20).
    - Note: 16 Wine programs of other prefixes were on the machine. Each look spent its 6 ms walking "other" (partial each round), because nothing of Steam was tied. This continues until each such process is fully walked or reaches the 65,536-call cap. It happens only when Steam is not running (Steam tied: "other" is not walked), and the idle supervisor looks every 60 s.
  - Skipped: npm test/build and ui-shots (no UI file changed).
- App bundle, built from `bb3174a` (worktree clean), x86_64, same method as r8/r9:
  - Path: `/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/app-s3/release/bundle/macos/Vuretro.app`.
- Commands for the Tester:
```
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" CARGO_TARGET_DIR=<tester target>
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
(cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test)
cargo test -p vuretro-library --lib adapters::steam
cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::play::real_probe_timing
```
  Real runs, with the stakeholder:
  - The in-game CPU window: warm Play, 5 minutes, `ps -o time=`.
  - One cold Play: `steam.log` plus `steam.log.1` hold both Plays' lines.
- Not verified:
  - The in-game CPU after the change (no game was run).
  - A real game whose command line starts as Wine's loader.
  - The rotation on the app's real data folder.
  - An arm64 build.

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r9 (first real Play: "Steam did not start" while Steam ran)
- Inputs: DE report `docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-handoff-app-prefix.md` (sections 3, 7); TA ruling tech-design "Revision 2026-12-23" (items 1-7) and the ADR-011 note. I read both from the main checkout, where they are not committed yet.
- Commits on top of `43f09ed`:
  - `6a96615`: red tests. Like `f01b5b5`, they are red because they do not compile against the old API (new walk, child and look types).
  - `1d60646`: the code.
  - The head commit: this report.
- Expected values changed by the ruling, nothing else:
  - The Uninstall arguments are `[steam.exe, "--", "steam://uninstall/<id>"]` (builder test and uninstall test).
  - The bound tests now check `REGION_LIFETIME_CALLS` = 65,536 and `WALK_BUDGET` = 6 ms. The 4096-call / 10 ms per-walk bound is dropped.
  - "a walk past its bound is not ours" is replaced by the cursor, settled and lifetime-cap tests.
  - The storage-service test now expects "other" not to be walked once Steam's UI is tied (31 calls, 1 walk; before: 35 calls, 2 walks). A second case checks that "other" is walked when nothing else is tied.
  - The end-of-game line is now `Play end tie: N processes; walks: H tied, P partial (cursor), F not tied`.
  - The real-machine tests (ignored) loop the probe until Steam and the game are tied, then until a probe makes no walk.
- Changes in `1d60646` to tests I wrote this round, before any hand-off:
  - Two new "child exits" tests now say nobody is signed in. Without that, the default "signed in" let the game start.
  - One core bound was corrected from 40 s to 38 s: the last look that saw the prefix was at 28 s.
  - One type alias was added for clippy.
- What changed (by ruling):
  1. **Tie.** `Tie` keeps one entry per (PID, start time, server): `Ours`, `NotOurs`, or `Walking{cursor, calls}`.
     - A walk cut by the budget keeps its cursor and is not a verdict.
     - "Not ours" is kept only after a whole walk or a failed call on a process at least 5 s old, or at the lifetime cap of 65,536 calls.
     - A young process that ends its walk without a hit is walked again from 0. The ruling's text names the 5 s age only for a failed call; I applied it to a complete walk too, as before (r4).
     - `tie_macos::region_paths(pid, from, max_calls, budget, hit)` resumes from the cursor and requires the address to increase.
  2. **Walk order.** Processes are classified by program before the tie. Walk order: Steam, then the followed game, then Helper. "Other" is walked only when `others` is set (the probe's `any` and Play's `prefix_seen`) and nothing of Steam, the game or the UI is tied. All walks of one look share 6 ms.
  3. **Spawned child.** `SteamSys::spawn` returns a `Spawned` (pid, `try_wait`, `detach`).
     - `start()` follows the child only for `Silent` and `Plain`. Hand-offs are detached, and `AppLaunch`, `Shutdown` and `reg query` never go through `spawn` as Steam.
     - While the child runs with the same PID and start time (the start time is taken at the first look that lists it), it counts as Steam in `probe()` (`steam` and `any`) and in Play.
     - It is kept in memory only.
  4. **Did-not-start rule.** `core::steam_play` has a new `SteamChild` and two `LaunchOps` methods with default bodies, `child()` and `prefix_seen()`.
     - Play waits while the child runs.
     - Otherwise `steamDidNotStart` comes only after `EARLY_END` with nothing of the prefix seen (a tied process, the prefix's wineserver, or the child). The 10 s count starts at the later of the last sighting and the child's exit.
     - `READY` stays the bound (`notReady`). A failed spawn is still `steamDidNotStart` at once.
  5. **Failure line.** Every Play failure except `cancelled` writes one `steam.log` line with numbers only, counted since this Play began. This includes a refused folder and a missing engine. Example: `Play failure tie: N processes; walks: H tied, P partial (cursor), F not tied; spawned child alive: yes|no, exit code: <n>|none`.
  6. **One environment.** A test builds all 10 `Action`s on 4 machine shapes and asserts the same environment for each, and Steam's folder as the working folder for every Steam command. Uninstall uses the `--` form.
- Not changed: stored formats, INTERFACE-SPEC contracts, UI, src-tauri, dependencies.
- Self-check (not a PASS confirmation). Clean `git archive` extract of `1d60646`, own targets `steam3` / `steam3-tauri`:
  - `cargo fmt --all --check`: ok. `cargo clippy --workspace --all-targets -- -D warnings`: ok.
  - `cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner`: all ok.
    - core: 129 (1 ignored) + 4 + 160.
    - library: 636 (18 ignored).
    - play: 107.
    - runner: 72 (1 ignored).
  - `src-tauri`: `cargo fmt --check` ok, `cargo clippy --all-targets -- -D warnings` ok, `cargo test` 20 passed.
  - `cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::play::real_probe_timing`: ok. No Steam ran. The default G-1 prefix was read: stat only, nothing started.
    - 669 processes, 1 tied.
    - Cold probe 18.4 ms: 1 walk partial, 1 hit.
    - Warm probes 14.7 ms (the partial walk completed) and 8.4 ms (no walk).
    - The warm budget of 20 ms holds.
  - Skipped: npm test/build and ui-shots (no UI file changed).
- App bundle, built from `1d60646` (worktree clean), x86_64, same method as r8:
  - Path: `/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target/app-s3/release/bundle/macos/Vuretro.app`.
  - The sidecar was built with `cargo build --release -p vuretro-runner` and copied by hand to `src-tauri/binaries/vuretro-runner-x86_64-apple-darwin` (gitignored).
  - The app was built with `node_modules/.bin/tauri build --config src-tauri/tauri.bundle.conf.json --config '{"bundle":{"createUpdaterArtifacts":false}}' --bundles app`.
- Commands for the Tester (scoped, CD-006):
```
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" CARGO_TARGET_DIR=<tester target>
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
(cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test)
cargo test -p vuretro-core --lib steam_play
cargo test -p vuretro-library --lib adapters::steam
cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::play::real_probe_timing
```
  Real Play, run with the stakeholder (DE section 7, "What the Tester should check"):
  - Play cold (the app starts Steam) and warm, 3 times each.
  - Each time, check `steam.log`: on a failure, a `Play failure tie:` line; at the end of a game, `Play end tie:`.
  - With a game running, the r8 commands with `VURETRO_TEST_STEAM_PREFIX` / `VURETRO_TEST_GAME_DIR`.
- Spec gaps and risks for the TA/PM:
  - While the child runs it counts as Steam, so the sign-in check (`reg query`) starts at once. Steam writes `ActiveUser` only after about 50 s (G-1), so the page may show "Waiting for Steam sign-in" early during a cold start. This was already possible once Steam was tied early. Not changed; the TA should say whether that is acceptable.
  - "Nothing of the prefix" uses the wineserver only through its descriptors. In r6, with no Steam running, 0 wineservers were seen holding the directory; in r8, with Steam running, 1 was. If a wineserver holds the directory only as its working folder, it is not seen. Then (a) can fail 10 s after a self-update's child exits if nothing else is tied yet. Not verified on a real self-update.
  - When the adapter is dropped (app quit), a followed child that is still running is not reaped. This is harmless at exit; any child that ends earlier is reaped by `try_wait` at the next look.
- Not verified: no Play was run on a real Steam (cold or warm) and no real self-update was tried. The cursor walk was measured only on the G-1 prefix, with no Steam running. Not run on Intel or under another load.

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r8 (real tests on a chosen prefix)
- On top of `8da2a28`, one commit (test code and this report). No product code changed; no new dependency.
- `real_probe_timing` and `real_tie_classifies_the_running_game` take the prefix from `VURETRO_TEST_STEAM_PREFIX` when it is set and not empty; unset, they read the G-1 prefix as before. `real_probe_timing` fails when the variable names a missing folder, instead of quietly measuring the fake prefix. Other real tests (`g1()`, `real_tie_on_the_g1_prefix`) are unchanged.
- Self-check (not a PASS confirmation), worktree, own target `.claude/cargo-target/app-s3`:
  - `cargo fmt --all --check`: ok. `cargo clippy -p vuretro-library --all-targets -- -D warnings`: ok.
  - `cargo test -p vuretro-library --lib adapters::steam`: 116 passed, 5 ignored.
  - `cargo test --release -p vuretro-library --lib --no-run`: ok.
  - Read-only release runs. The app's Steam was already running in the app's prefix, without a game:
    - `real_probe_timing`, unset (G-1): **failed**, warm 21.9 ms > 20 ms. 1 tied, and each warm round hit the region time bound (`time_bound` 1 -> 2 -> 3). r6 measured 9.3 ms. Logged for the PM below.
    - `real_probe_timing`, app prefix: ok, warm 10.8 ms. 9 tied, 1 wineserver holding the directory.
    - `real_probe_timing`, missing folder: fails with "VURETRO_TEST_STEAM_PREFIX is not a folder" (as intended).
    - `real_tie_classifies_the_running_game`, app prefix: Steam and Helper were tied. It failed on "the game", as expected with no game running.
- For the PM (not fixed): with G-1 and its one Wine process, the warm probe walked regions again each round and hit the time bound. The r6 baseline did not. Cause not looked into; it may be the machine's load at the time.
- The Tester's commands while the stakeholder plays Spacewar through the app:
```
P="$HOME/Library/Application Support/dev.vuvn.vuretro/native/steam/prefix"
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" CARGO_TARGET_DIR=<tester target>
VURETRO_TEST_STEAM_PREFIX="$P" cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::play::real_probe_timing
VURETRO_TEST_STEAM_PREFIX="$P" VURETRO_TEST_GAME_DIR="$P/drive_c/Program Files (x86)/Steam/steamapps/common/Spacewar" cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::play::real_tie_classifies_the_running_game
```
- Not verified: both tests with Spacewar running (no game ran).

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r7 (DEF-STEAM3-06)
- Code commit checked: `c70f01a` (head = it plus this report). Since r6 (`402da04`): `0d9584c` red tests, `c70f01a` fix. `git status --porcelain` empty: yes. UI and ui-shots scripts only; no Rust changed.
- Cause, as the Tester read it: `isOpen` saw only `playingPath`/`preparingPath`, and `playSteam` set neither.
- Fix:
  - `steamGames.isOpen` is also true for `steamWait.path`, from the Play press until the wait ends.
  - On success, `playSteam` calls the new `steamPlay.steamOpened(app, game)`, which sets `playing`, `playingPath` (the key) and `playingNote`. `game-exited` already clears them.
  - Library (details button, "…" menu, Delete) and Home's "…" menu all read `isOpen`, so they follow.
  - The mock's `steam_uninstall_game` counts its calls (`window.__uninstallCalls`) for the ui-shots.
- Tests:
  - `steamPlay.test.js`: a page flow through `pressSteamPlay`. Open while waiting and after success, only that game, not after a failure. The Uninstall row is disabled via `gameMenuItems`. A wiring test checks the store, Library and Home.
  - New ui-shots scenarios, through the real Play click: `library:steam-open:wait`, `library:steam-open:playing`, `home:steam-open:wait`. Each checks Uninstall in Steam… is disabled (details, menu, Home menu), Delete twice says T5c, and 0 uninstall calls.
  - On the pre-fix code all three scenarios FAIL. Library: 2 calls and no T5c. Home: the row is enabled.
  - My own regex in the red commit was fixed in the fix commit: an `=>` inside the button broke `[^>]*`. The intent is unchanged.
- Self-check (not a PASS confirmation), clean `git archive c70f01a` extract (root `node_modules` linked to the main checkout's):
  - `npm test`: 739/739.
  - `npm run build`: ok.
  - `node scripts/ui-shots.mjs --item STEAM-1 <28 scenarios>`: 28/28 ok, no page error. The 28 are the 25 of r6 plus the three above.
  - Not run: cargo (no Rust changed, CD-006).
- Not verified: the real app (the stakeholder's run is pending).

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r6 (reconciled with slices 1 and 2, seams folded)
- Code commit checked: `9fec8b4` (head = it plus this report). `git status --porcelain` empty: yes. No new dependency; no stored format changed; contracts as INTERFACE-SPEC 2.8 / ADR-007, except the one addition asked for below (uninstall `busy`).
- Merge commits (no rebase): `1d78f89` slice 2 at `649aa9c` (with slice 1); `a10f9cc` slice 2's follow-up at `38e4dd0`; `9fec8b4` `main` at `d971e81`. Seam work: `f01b5b5` tests (red), `ab17ca8` code.

## r6.1 Seams folded (TA conformance slice 3, sections 3 and 7)
- 1: `core::steam_play` keeps only the lines, `PlayLimits`, `Clock`, `LaunchOps`, `wait_and_launch`, `Follow`, `SignInWatch`. Issues from `core::steam`; key from `steam_library::{key, parse_key, is_key}`. `core::steam::limits` gains `POLL`, `FOLLOW_PROBE`, `END_DEBOUNCE`, `STOP_GRACE`, and `HAND_OFF` (30 s) and `SIGN_IN_CHECK` (5 s), carried in `PlayLimits.hand_off` / `.sign_in_check`.
- 2: `SteamHost` gains `signed_in()` and `launch(&SteamGame, stop, log)` (defaults: `None` / `notMac`). `SteamPlayHost`, `PlayGame`, `App.steam_play`, `with_steam_play` deleted. The use case reads `status().state` (`notSetUp`/`incomplete`/`unavailable` -> `notSetUp`), the claim (`busy`), and the game from `games()`; `installed == false` -> `busy`.
- 3: `PendingSource`, `PlaySource`, `SteamPlayAdapter` deleted; `adapters/steam_play/` is gone. Under `adapters/steam/` (macOS): `matching.rs`, `play.rs` (launch, `SteamGameProcess`), `registry.rs`, `tie_macos.rs`. `SteamAdapter` implements `launch` and `signed_in`. `main.rs` has only `with_steam(SteamAdapter)`.
- 4: through slice 1's builder: `Steam(Silent)` via `spawn`; `Steam(AppLaunch(id))` via `run`, bounded 30 s; new `Action::RegQueryActiveUser` via new `SteamSys::query` = `real::run_query` (stdout piped into memory, 5 s, killed when it hangs; stderr to `steam.log`; `WINEDEBUG=-all` and the engine env from the builder). Stub test: `bc614e` in neither `steam.log` nor the notes, `signed_in() == Some(true)`.
- 5: one `ProcInfo {pid, cmd, start_time}`; `RealSys` keeps its one persistent table: `refresh_kind()` = cmd and user `OnlyIfNotSet`, environment `Never` (tested). It fails closed when the app's own user is unknown. On a start-time change `sysinfo` 0.33 replaces the entry, so the command line is read again (read in its source, `update_process`); the tie verdict is keyed by start time; the class is not cached. `probe::classify` uses the tie (`tied_to`), so a running Steam is `starting`/`signedOut`/`ready` (STEAM-STATE-1). `only_prefix` and the environment rule are gone.
- 6-9: `steam_claimed()` (slice 1's `CLAIM`). `setup_steam` opens the watch on `Ok(signedOut)` only. `steam_tick` feeds its own look to `steam_sign_in_tick` (running = starting/signedOut/ready; stopping/settingUp left alone) and reports `ready` at once. `steam_status` turns `signedOut` into `ready` while "signed in seen", and clears it once Steam is gone. `remove_steam` -> `busy` on `steam_game_in_slot()`; `steam_uninstall_game` -> `busy` on `steam_game_open(key)`.
- 10: Play notes go through `SteamSys::note`, whose default (the real one) is slice 1's `log::cap` + `log::line`.
- Page: `playSteam`'s `settingUp` = `steam.running || steam.status?.state === 'settingUp'`. F-2 (one Open Steam) was done in `1d78f89`.

## r6.2 Added on request
- Uninstall `busy` while the Steam setup runs (checked before anything else; it never starts `steam.exe`). Uninstall and Open Steam both answer `notSetUp` on `notSetUp` and `incomplete`. Test: `uninstall_and_open_steam_both_answer_not_set_up_on_an_incomplete_setup`. **For the TA:** INTERFACE-SPEC 2.8's `steam_uninstall_game` entry should list `busy` (setup running, or this game starting or running).
- DEF-STEAM2-02: `sources_under(root)`; the test `the_scan_finds_a_forbidden_read_in_a_subfolder_and_skips_only_fixtures` builds a temp tree (`deep/er/sneaky.rs` with `fs::read_to_string(`, `fixtures/data.rs` with `fs::read(`) and checks only the first is caught. My Play code passes the tightened scan; the pipe read uses `read(&mut buf)`, not `read_to_string`.
- Timing tests: `real_probe_timing` asserts the warm probe is at most 20 ms in release (60 ms in debug) and prints it.

## r6.3 Choices to rule on (TA)
- **The quit hook's `any` and a lone wineserver.** T1 ties Windows-form programs only. `probe::classify` also counts a `.../wineserver` whose descriptors hold the prefix's server directory. On the G-1 machine it found **0** such wineservers, so the rule may never match (unverified). A prefix where only the server is left then shows no process. The server ends by itself after its last client.
- `file_name` in `matching::classify` also splits on `/` (Windows accepts it). Slice 1's helper fixture `Steam\bin/cef/...steamwebhelper.exe` needs it.
- Play refuses `unavailable` as `notSetUp`; uninstall does not check `unavailable` (slice 2's fake host has no status).

## r6.4 Test expectations changed by the design (not to make code pass)
- Slice 1 `tests.rs`: the fake now has `server_dir`/`descriptor_paths`, and `steam_proc` marks another prefix's process by start time. The probe test was rewritten for the tie: the Unix-form row is gone and a blind prefix ties nothing. `only_the_wineprefix_of_a_process_environment_is_kept` was replaced by `a_look_at_the_processes_reads_no_environment_and_each_process_once`. The builder test lists `RegQueryActiveUser`.
- My Play tests moved into `adapters/steam/tests.rs` as `mod play` (only `tests.rs` is exempt from the scans). They use the fake `SteamSys`. `a_build_without_slices_1_and_2_is_never_set_up` became `without_the_engine_play_is_not_set_up_and_nothing_runs`. `real_sysinfo_environ_has_wineprefix` was deleted (it read other processes' environments; answered in r5).
- The new core tests were written together with the code and committed first (`f01b5b5`). I did not watch them fail before the code.

## r6.5 Self-check (not a PASS confirmation), clean `git archive 9fec8b4` extract, own targets
| Check | Result |
|---|---|
| `cargo fmt --all --check`; `cd src-tauri && cargo fmt --check` | ok |
| `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings` | ok |
| `cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner` | core 124 (1 ignored) + 4 + 160; library 626 (18 ignored); play 107; runner 72 (1 ignored): all ok |
| `cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test` | ok, 20 tests |
| `npm test` (root) | 736/736. The first run in the extract hung and was stopped (my process). Each file then passed alone, and a second full run passed in 3.7 s. Cause not found |
| `npm run build` | ok |
| `node scripts/ui-shots.mjs --item STEAM-1 home:open home:pad home:steam-game home:steam-updating home:steam-wait library:details:steam-game library:details:steam-updating library:menu:steam-game library:menu:steam-open library:menu:steam-setup library:menu:steam-updating library:quick-exit:steam library:quick-exit:steam-game library:steam-failed library:steam-wait:w1 library:steam-wait:w2 library:steam-wait:w3 settings:data:steam settings:data:steam-confirm steam:engine steam:failed steam:intro steam:ready steam:signin steam:working` | 25/25 ok, no page error |
| `cargo test --release -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam::tests::play::real_probe_timing` | **not the required run:** Steam had been closed in the G-1 prefix. Baseline: 672 processes, 1 tied (a Wine process of G-1 still runs, tied by the region pass), warm 9.3 ms, release, 0 wineservers tied |

Extract set-up: `git archive 9fec8b4 | tar -x -C <dir>`, with `<dir>/node_modules` linked to the main checkout's. Cargo prefix: `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" CARGO_TARGET_DIR=.claude/cargo-target/steam3` (`steam3-tauri` for src-tauri).

## r6.6 Not verified / waiting
- **Needs Steam and Spacewar running in the G-1 prefix** (the stakeholder starts them; I start nothing): the release `real_probe_timing` above, the in-game CPU (<= 1 % of a core), and `real_tie_classifies_the_running_game` with `VURETRO_TEST_GAME_DIR=<G-1 prefix>/drive_c/Program Files (x86)/Steam/steamapps/common/Spacewar` (`--exact adapters::steam::tests::play::real_tie_classifies_the_running_game`).
- Not tried for real: Play through the real app, the `reg query` against real Wine, `-applaunch` 30 s bound, the wineserver part of `any`, arm64 native toolchain (x86_64 here).

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r5 (mapped-region pass)
- Code commit checked: `20c044f` (head = it plus this report). Since r4 (`489f9b5`): `c536e97` red tests, `20c044f` code (and the timing test now uses the G-1 server when that prefix exists). `git status --porcelain` empty: yes. No new dependency.
- What changed (TA r4 addendum ruling 1; tech design G-1 B2 item 2):
  - `tie_macos::region_paths(pid, max_calls, max_time, hit)`: `proc_pidinfo(PROC_PIDREGIONPATHINFO = 8)` region by region from address 0. The SDK's `<sys/proc_info.h>` has no `PROC_PIDREGIONPATHINFO2`, so flavour 8 is used. `proc_regionwithpathinfo` is laid out by hand, with compile-time sizes of 96 and 1272. Each call must return exactly that size, the path needs a NUL, the next address must grow, and any failure ends the walk. It stops at the first hit.
  - `Tie::ours_with_regions`: walks a candidate only when its descriptors did not tie it and it has no verdict. Only a `Hit` ties it. Past 4096 calls or 10 ms (`REGION_MAX_CALLS`, `REGION_MAX_TIME`), or on a failure, the process is not ours (cached once it is 5 s old). `Tie::ours` (descriptors only) is kept for callers that pass no walk. `tied()` (Play, Stop, Steam-alone probe) uses the region pass.
  - `PlaySys::region_walk` (default: `Failed`). `Tie::region_stats()`.
  - `steam.log` line when the game ends: "Play: region pass on N processes: H tied, C over the call bound, T over the time bound, F not tied" (numbers only).
- Self-check (not a PASS confirmation), clean `git archive 20c044f` extract: fmt (root, src-tauri) ok; clippy -D warnings library + runner ok; tests library 551 (18 ignored), runner 72 (1 ignored); src-tauri clippy ok, tests 14.
- Real machine, read-only, ignored tests run **by exact name** (Steam running in the G-1 prefix, no game):
  - `the_region_reader_finds_a_file_this_process_only_maps` (a normal test on macOS) checks the layout. It maps a file under a `.wine-501/server-…` folder, closes the fd, and the walk hits.
  - `real_tie_with_regions_ties_the_mapping_only_webhelper`: the storage-service webhelper (PID 86016) is not tied by its descriptors; the region walk hits in 0.23 ms.
  - `real_probe_timing`: 676 processes, 14 Wine programs, all 14 tied (9 by the region pass, 0 over bounds). Cold probe with regions 14.6 ms, warm 10.7 ms, and no region walk on the warm probe. Debug build, x86_64 toolchain.
  - `real_sysinfo_environ_has_wineprefix`: "WINEPREFIX readable: yes" (14 of 14). Yes/no only; not used by the product (ADR-011 ruling 2 stands).
- **Not run: `real_tie_classifies_the_running_game`.** It needs a running game: the Domain expert would launch Spacewar, and the test runs with `VURETRO_TEST_GAME_DIR=<prefix>/drive_c/Program Files (x86)/Steam/steamapps/common/Spacewar`:
  `cargo test -p vuretro-library --lib -- --ignored --exact --nocapture adapters::steam_play::tests::real_tie_classifies_the_running_game`
- Not verified: a game tied only by mappings, the cost with many Wine processes, a release arm64 build.

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r4 (ADR-011 T1)
- Code commit checked: `84be693` (head = it plus this report). Since r3 (`70a899b`): `d9b2fa5` red tests, `84be693` code. `git status --porcelain` empty: yes.
- **New dependency of the item:** `libc = "0.2"` as a direct dependency of `vuretro-library`, macOS only (`[target.'cfg(target_os = "macos")'.dependencies]`). Already in both `Cargo.lock` files at 0.2.191; the only lock change is the `"libc"` line in `vuretro-library`'s dependency list.

## r4.1 What changed (tech design "Revision 2026-12-22 (G-1 B2)")
- `matching.rs`: `ProcInfo {pid, cmd, start_time}` (no environment). `is_candidate` (first argument `X:\`, maybe after `"`). `program_of` (first argument up to the first `.exe` followed by end, space or `"`; split or one-string command lines). `ServerDir::new(uid, dev, ino)` = `.wine-{uid}` / `server-{dev:x}-{ino:x}`, `held_by(paths)` by two consecutive path components. `Tie::ours(procs, server, descriptors, full, now)`: candidates only, fail closed, verdict kept per (PID, start time, server name), dropped when the PID is gone. `classify(p, drives, dir)`: program only, `steam.exe` / `steamwebhelper.exe` by name first, then the game by the install folder's Windows forms (case-insensitive), else other. `EnvPrefix`, `UnixProgram`, `OurPrefix` and the Wine-loader rule are removed.
- `tie_macos.rs` (macOS only, the one `unsafe` module): `server_dir(prefix)` (`stat` + `getuid`), `descriptor_paths(pid)` (`proc_pidinfo(PROC_PIDLISTFDS)`, then `proc_pidfdinfo(PROC_PIDFDVNODEPATHINFO)` per vnode descriptor; `vnode_fdinfowithpath` laid out by hand because `libc` lacks it, size checked at compile time = 1200).
- `PlaySys` gains `server_dir`, `descriptor_paths`, `now_secs` (defaults: none, fail closed). `mod.rs::tied(sys, tie, prefix, procs, full)` is the one entry point, used by the Steam-alone probe, the launch waits, the follow and Stop (Stop re-reads the signalled PIDs, re-ties and re-classifies them before SIGKILL). Exposed (`Tie`, `ServerDir`, `is_candidate`, `program_of`, `tied`) for slice 1's `probe::belongs` at the merge.
- `steam.log`: "Play: the first process probe took N ms" and, when the game ends, "Play: K process probes, the slowest took N ms" (numbers only).

## r4.2 Deviations to rule on (TA)
- **Sockets are not read.** `lsof -p` (read-only) on the G-1 prefix's running `steam.exe` (22115) and a `steamwebhelper.exe` (22212): the server directory appears only as regular files (`REG .../.wine-501/server-1000011-26fec6b/tmpmap-*`, 10+ each); the three Unix sockets show no path (`->0x...`). So only vnode paths are read. A process tied only by a socket would be "not ours". The game (Spacewar, 52626) ended before I could read it, so that the game holds `tmpmap-*` files too is G-1's statement, not my reading.
- **"Not ours" is cached only for a process older than 5 s**, so a Wine process that has not reached its server yet is asked again (ADR-011 remaining risk 1); "ours" is cached at once.

## r4.3 Self-check results (not a PASS confirmation)
Clean `git archive 84be693` extract: fmt (root, src-tauri) ok; clippy -D warnings library + runner ok; tests library 544 (15 ignored), runner 72 (1 ignored); src-tauri clippy ok, tests 14. Not run: core, play, UI (unchanged).
- Real machine, read-only: `the_descriptor_reader_lists_a_file_this_process_holds_open` (normal test, macOS) reads this test process's own descriptors and finds a held file under a `.wine-501/server-...` folder: the FFI layout works. `real_probe_timing` (ignored): 675 processes, one probe (sysinfo command lines and users, `stat`, tie) 16.3 ms cold and 15.3 ms warm, debug build, x86_64 toolchain on this Mac, no Wine program running; close to the 20 ms budget, almost all of it the `sysinfo` refresh. `real_tie_on_the_g1_prefix` (ignored): the G-1 Steam had stopped by the time it ran (0 Wine programs), so the tie was **not** exercised against a real Wine process; it now returns early when none runs.
- My error, for the record: one `cargo test ... real_ -- --ignored` filter also ran two unrelated ignored tests of the library: `fetches_the_real_engine_of_porting_kit` downloaded the Sikarugir engine into its own temp folder (removed by the test) and `stopping_the_real_game_ends_it` stopped at once on a missing `VURETRO_DATA` (nothing started). No Wine, Steam or game was started; nothing was left running or on disk. The two tests above were then run by exact name.
- Test expectations changed by ADR-011 (design change, not to make code pass): Unix-form and Wine-loader rows removed or now `Other`; the environment and Unix-program matching tests replaced by tie tests; `classify` takes drives instead of the prefix.
- Not verified: the tie on a running Steam and game (G-1 Steam was not running at test time); sockets; cost with many Wine processes; Sikarugir only.

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r3
- Code commit checked: `748c6c3` (head = it plus this report). Since r2 (`e8f0199`): `94eba4f` red test, `748c6c3` fix. `git status --porcelain` empty: yes.
- DEF-STEAM3-05 (TA S7, first half): `reg_query` read its output with no deadline after the query exited, so a child left holding the pipe stretched the bound (red test measured 8.09 s with the Tester's stub: answer printed, `sleep 8 &`, exit). Now the reader thread hands its text over a channel and one deadline covers the query and its output (`recv_timeout` of what is left); past it, nothing is answered and a note goes to `steam.log`. The leftover reader thread ends when that child closes the pipe. Test: `a_child_left_holding_the_output_does_not_stretch_the_sign_in_check` (1.5 s bound, must return under 2.5 s).
- The rest of S7 (go through slice 1's command builder) stays for the merge.
- Self-check (not a PASS confirmation), clean `git archive 748c6c3` extract: fmt (root, src-tauri) ok; clippy -D warnings library + runner ok; tests library 535 (13 ignored), runner 72 (1 ignored); src-tauri clippy ok, tests 14. Not run: core/play (unchanged, not dependents of library), UI (unchanged). Not verified against real Wine.

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r2
- Code commit checked: `64c26a2` (the head is that commit plus this report only). Commits since r1 (`61e1e1b`): `ca08c8b` red tests (design review, TA review), `2f8cdbe` red tests (Tester round 1), `be3bd32` backend, `1b537e6` page, `64c26a2` screenshots re-made.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on a clean `git archive 64c26a2` extract: all green (r2 section 3).

## r2.1 What changed
| Input | Change |
|---|---|
| Designer F-1, VST-47c/47d | `pressSteamPlay` (`ui/src/lib/steamPlay.js`): a press on the waited game does nothing (no call, no toast); the card has its press's `id`, only that press's answer ends it; another game's press never sets or clears it. `store.play` routes `steam:` keys to it |
| VST-47b | `busyToast`: T14 (setup), T14u (`steam.playable` false; also the fallback, then the library reloads through the existing `refresh()`), T14b (`app.playing` or another press pending). All `info` |
| VST-49b (F-3) | `.sw` fades in on opacity, 200 ms; `none` under reduced motion |
| VST-52b | already `Log`; tests added for PF2, PF4, PF5 with and without a log |
| TA M1 | `classify(p, prefix, Option<dir>)`: the Steam-alone probe has no game |
| TA M2, DEF-STEAM3-01 | install folder must resolve to `.../steamapps/common/<name>` inside the prefix; `steam.exe` and `steamwebhelper.exe` are told by name before the game folder |
| TA M3 | `ServerCommandLine` removed. `OurPrefix` (default) = `WINEPREFIX` exact, or a Unix-form program under `<prefix>/` by path components. Windows form alone is never ours. Unknown current user: no process kept (`keep_user`) |
| TA M4 | `App::launch_game` refuses any `steam:` path before `detect_system` |
| TA seam 8 | `steam_sign_in_tick(steam_running)` takes the supervisor's probe result; `steam_signed_in_seen()` (in memory, yes/no) set by `Ready` or a Play that passed the wait, cleared when Steam is not running |
| TA seam 4 | `RealPlaySys::with_reg_query(wine)`: stdout piped to memory, stderr to `steam.log`, bounded 5 s and killed. Tested with a stub shell script (no Wine). Not wired in `main.rs` (slice 1's builder at merge) |
| TA S1 | during Stop only the signalled PIDs are re-read (`processes_of`), and re-classified before SIGKILL; after Stop one look, then the 2 s cadence |
| TA S2 | Steam never seen within 10 s, or unseen 10 s in a row after it was seen → `steamDidNotStart` |
| TA S3, DEF-STEAM3-03 | loader names exact (`wine`, `wine64`, `wine-preloader`, `wine64-preloader`, `wineloader`) |
| TA S4 | failed start or hand-off text noted in `steam.log` |
| TA S5, DEF-STEAM3-04 | `begin` (shared) frees the slot with a drop guard on every exit, a panic included; `play_steam_game` forgets the open key the same way. Small and covered by two service tests |
| TA S6 | an error after the launch ran is `other` (was `busy`) and forgets the open key |
| DEF-STEAM3-02 | `Drives`: every `dosdevices/<x>:` that resolves strictly inside the prefix maps `X:\` to its folder; a drive that leads out is ignored. Install folders may be anywhere inside the prefix (not only `drive_c`) with the shape above |

## r2.2 Commands
As in section 2 below; ui-shots with the same six scenarios.

## r2.3 Self-check results (not a PASS confirmation)
Clean extract of `64c26a2`: fmt (root, src-tauri) ok; clippy -D warnings core/library/play/runner ok; tests core 103 (1 ignored) + architecture 4 + service 132, library 534 (13 ignored), play 107, runner 72 (1 ignored); src-tauri clippy ok, tests 14; `npm test` 691/691; `npm run build` ok. ui-shots, the six scenarios at 1280x800, in the worktree: all ok (PNGs re-made).

## r2.4 Notes
- Test expectations I changed, by ruling: `playFailure(busy)` with no context is now T14u + reload (screen spec 2.8 step 4, was T14); the store-source test now checks `pressSteamPlay`; `steam_sign_in_tick` takes the probe result (API, seam 8 b); the old `ServerCommandLine` test was replaced by the M3 test.
- The Tester's extra cases were adapted, two with a changed fixture: `tx_a_game_on_another_drive_letter_is_seen` had `D:\Games\...` for a `d:` that leads to `drive_c/Games` (that would be `drive_c/Games/Games`); mine uses `D:\steamapps\...` and checks the wrong one is `Other`. `tx_debounce_edges` with a 4.5 s gap can end on the 2 s probe grid (seen as 6 s with exact 0.1 s steps), which the design allows (error under one probe); mine uses 2.5 s. The Tester may want to recheck both.
- F-2 (Open Steam handler) waits for slice 1, as asked. `settingUp` on the page is a SEAM (`() => false`) until slice 1's `steam.svelte.js` is merged.
- Not verified: everything against Wine/Steam (G-1 B0, B2, B3, B4), whether `sysinfo` reads `WINEPREFIX` or which path form Wine shows, `dosdevices` on a real prefix, the `reg query` against real Wine.

---

# Handoff — STEAM-1 slice 3 (Play through Steam) r1
- Branch: `feature/STEAM-1-slice3-play` (from `c0e7190`; worktree `.claude/worktrees/eng-steam3`). Code commit checked: `6f8e497`; the head is that commit plus this report only (`git diff 6f8e497..HEAD --stat`: this file). Red tests: `e6034eb`. Environment: macOS (M-series), one machine.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Scoped checks on a clean `git archive 6f8e497` extract: all green, see section 3.

Not to be merged before gate G-1 and before slices 1 and 2 (CD-030).

## 1. Done
- Core (`crates/core/src/steam_play.rs`, pure): L1-L3 constants (screen spec text), `PlayLimits` (6.5 values), key `steam:<appid>`, `wait_and_launch` (start `-silent` if needed, Ready wait with sign-in, `-applaunch`, wait for the game; Stop waiting = `cancelled` within 0.1 s), `Follow` (probe ≤ every 2 s, end after 5 s unseen, `ran_for` = first unseen − first seen per revision D4), `SignInWatch` (4.4), port `SteamPlayHost`.
- `GameProcess::ran_for()` default `None`; `App::quick_exit` and `finish` use it when given (others unchanged).
- `App::play_steam_game` (`crates/core/src/service/steam_play.rs`): slot taken through the wait (REQ-STEAM-17), track = key, `program_dir` = install folder; refuses non-playable (updating) and slot-taken with `busy`; `steam_game_open(key)`; `open_sign_in_watch` / `steam_sign_in_tick`.
- Adapter (`crates/library/src/adapters/steam_play/`): `ProcessMatch` strategy (`EnvPrefix` primary, `ServerCommandLine` fallback for G-1 B2), classification in Windows and Unix forms, `parse_active_user` (bool only), `SteamGameProcess` (Stop = SIGTERM, SIGKILL after 3 s, game PIDs only, re-checked; no `wineserver -k`), install folder canonicalised and required strictly inside `prefix/drive_c` (no `..`, links resolved), `SteamPlayAdapter`. No file is opened by this slice (only the process list and the `reg query` output; `steam.log` is appended).
- Shell: command `play_steam_game(key)` (`src-tauri/src/commands/steam_play.rs`): L1-L3 as `pc-preparing`, `pc-prepared`, then the existing `watch` (no window raise). macOS plugs `SteamPlayAdapter` with `PendingSource`.
- UI: `api.launchGame` routes `steam:` keys; `SteamWaitCard` (W1-W3, 1 s delay, Library corner and Home slot); PF1-PF5 in the quick-exit card's place with the Open Steam row; T12-T14 toasts; QXS1/1b/1c + Open Steam for `steam:` quick exits; `DownloadBanner` leaves Steam lines to the wait card; mock route `#steamplay=w1|w2|w3|fast|issue-<kind>`, `#quickexit=steamgame`.
- ui-shots scenarios: `library:steam-wait:w1|w2|w3`, `home:steam-wait`, `library:steam-failed`, `library:quick-exit:steam-game` (measured checks VST-34/35/41/42/43/45/46/50/52); PNGs at 1280x800 in `docs/03-design/STEAM-1/real/`.

## 2. Commands
```
cd .claude/worktrees/eng-steam3
P=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo fmt --all --check && (cd src-tauri && cargo fmt --check)
CARGO_TARGET_DIR=$P/root cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings
CARGO_TARGET_DIR=$P/root cargo test -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner
(cd src-tauri && CARGO_TARGET_DIR=$P/tauri cargo clippy --all-targets -- -D warnings && CARGO_TARGET_DIR=$P/tauri cargo test)
node --test ui/src/lib/steamPlay.test.js ui/src/components/SteamWaitCard.render.test.js scripts/ui-shots.steamplay.test.mjs ui/src/lib/quickExit.test.js ui/src/components/QuickExitCard.render.test.js ui/src/lib/launchcard.test.js scripts/ui-shots.test.mjs
npm run build
node scripts/ui-shots.mjs --item STEAM-1 library:steam-wait:w1 library:steam-wait:w2 library:steam-wait:w3 home:steam-wait library:steam-failed library:quick-exit:steam-game
```

## 3. Self-check results (not a PASS confirmation)
On the clean extract of `6f8e497` (node_modules linked from the main checkout, nothing installed): fmt (root + src-tauri) ok; clippy -D warnings core/library/play/runner ok; tests: core 100 (1 ignored) + architecture 4 + service 125, library 520 (13 ignored), play 107, runner 72 (1 ignored); src-tauri clippy -D warnings ok, tests 14 ok; `npm test` 685/685 ok; `npm run build` ok. ui-shots 6 scenarios ok at 1280x800 in the worktree (UI unchanged since), and (scratchpad, not committed) at 720x800, 1000x640, Home 1920x1080.

## 4. Spec gaps (expected values not changed except where the design changed)
- `busy` on Play now has three causes (setup running, game updating, another game open), but the only string is T14 ("Steam is being set up…"). The page still shows T14 for every `busy`: **the Designer needs strings for "updating in Steam" and "another game is open"** (the same holds for slice 2's uninstall toast, TA row 2).
- My own tests changed by design rulings, not to make code pass: `ran_for` values (D4: 1200→1202, 4→6, 30→31; adapter band), and `other`→`busy` for updating / slot taken (TA conformance). The revision's tests (D4 example, sign-in watch, `busy`, install folder) were written in the same step as their code, not in a separate red commit.
- W2b is not built (reserved, no line sends it). PF log label is `Log` (SD20); the screen spec does not name one for PF.
- L2 may show while a saved login is still being restored (`ActiveUser` 0 during a tray start or self-update): G-1 B3 decides whether a grace is needed.

## 5. Not done, limits, not verified
- Seams for the merge: `IssueKind`/`SteamIssue`/limits → `core::steam` (slice 1); `SteamPlayHost` → `SteamHost`; `PendingSource` → slice 1/2 adapter (`can_play` from state, `game` from manifests); `RealPlaySys` commands (`-silent`, `-applaunch`, `reg query ActiveUser`) → slice 1's builder via `with_commands` (until then they answer "not wired"); `ProcInfo` → slice 1's; claim `"steam"` → slice 1's `CLAIM`; `setup_steam` must call `open_sign_in_watch()` on `signedOut`, `steam_tick` must call `steam_sign_in_tick()` and emit `steam-state` ready on `Ready`; slice 2's `steam_uninstall_game` must answer `busy` when `steam_game_open(key)`; `steam.log` notes are uncapped here (slice 1's capped log).
- Fixed in the path of this feature, for the PM to log: `ui/src/App.svelte` used `onPreparing`/`onPrepared` without importing them (since BASE-RETRY 8c236e1), so on `main` the page's `onMount` stops at that line (no setup card, covers, icons, menu listeners). The import is added on this branch; `main` still has the defect.
- Out of scope, for the PM to log: `vuretro-runner` test `frontend::env_tests::other_threads_do_not_count_as_nested` failed once on an earlier clean extract (98cc1ec) and passed 3 times in a row in the worktree (timing-dependent).
- Not verified: nothing was run against Wine or Steam. G-1 must confirm: B2 (whether `WINEPREFIX` shows in a process's environment through `sysinfo` on macOS; Windows vs Unix program path in command lines → `EnvPrefix` or `ServerCommandLine`), B0/B3 (`ActiveUser` non-zero after sign-in, time to Ready, behaviour during a tray start), B4 (`-applaunch` to a running and to a starting Steam; whether the game shows up under its install folder). `sysinfo` environment reading was compiled, not run against a Wine process. Pad, screen reader and reduced-motion not run.
