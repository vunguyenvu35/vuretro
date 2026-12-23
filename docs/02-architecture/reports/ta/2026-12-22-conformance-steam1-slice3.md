---
id: TA-REVIEW-STEAM-1-S3
status: draft
date: 2026-12-22
author-role: ta
sources: >
  git -C .claude/worktrees/eng-steam3 diff c0e7190..61e1e1b (branch feature/STEAM-1-slice3-play, head 61e1e1b, code at 6f8e497);
  docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice3.md and 2026-12-22-plan-STEAM-1-slice3.md (worktree);
  docs/03-design/STEAM-1/tech-design.md (main checkout, incl. "Revision 2026-12-22": D4, 4.4 sign-in watch, 4.2 guard; 6.2-6.5, 7.1-7.3, 9);
  ADR-008, ADR-010; INTERFACE-SPEC 2.8; SECURITY-PRIVACY 7; TA-REVIEW-STEAM-1-S2 (seams 2, 4, 5 and M3);
  for the merge note: slice 1 at .claude/worktrees/eng-steam1 (head 1575244) and slice 2 at .claude/worktrees/eng-steam2 (head 358ea8e), read only.
  Nothing was built or run for this review; code was read only.
links: STEAM-1 (docs/04-wbs/backlog.md); CD-030; CD-033; TA-REVIEW-STEAM-1-S1; TA-REVIEW-STEAM-1-S2
---
Role: ta

# Conformance review: STEAM-1 slice 3 (Play through Steam)

This note lists where the code departs from the design and the contracts. It is not a PASS and not a merge decision; the Tester and the PM own those. Paths are relative to the worktree `.claude/worktrees/eng-steam3`. Line numbers are for `6f8e497` (the same as head `61e1e1b` for code).

## 1. Summary

| Area | Verdict |
|---|---|
| Contracts (INTERFACE-SPEC 2.8 `play_steam_game(key) -> Result<(), SteamIssue>`; `pc-preparing`/`pc-prepared`/`game-exited` reused; `game-exited` payload unchanged, ADR-007) | conform |
| `GameProcess::ran_for()` (TD 7.3): a default method, internal, no IPC | conform |
| Stored data (`library.json` `steam:<appid>` play time, no format change) | conform |
| Lock held from Play through every wait; released on every path | conform, with one gap on a panic (S5) |
| `ran_for` per D4 (`first_unseen - first_seen`, used for play time and the quick exit) | conform |
| Time limits per 6.5 (values) | conform. Two bounds still depend on slice 1's runner (30 s hand-off, 5 s `reg query`). `EARLY_END` behaves a little differently from 6.5 (S2) |
| Stop scope (game PIDs only, SIGTERM then SIGKILL after 3 s, re-checked, no `wineserver -k`) | conform, provided the process match is correct (M1, M2) |
| `ActiveUser` compared in memory, never logged | conform in this slice. **At merge** it depends on slice 1's runner not sending standard output to `steam.log` (R-row "commands") |
| Process match: cannot match Steam's own processes | **no**: Steam's own processes can be taken for the game in two cases (M1, M2) |
| Process match: cannot match other prefixes | `EnvPrefix` conforms. The `ServerCommandLine` fallback **does not** (M3) |
| Install folder canonicalised inside `drive_c` | conform (`..` refused, links resolved, strictly inside). The folder's shape is not checked (M2) |
| Backend refusal of `steam:` keys in `launch_game` (S2 review, M3 condition) | **missing** (M4) |
| Updating game refused in the backend (S2 seam 4) | conform: `busy` (`service/steam_play.rs:115-117`) |
| Pure core (`core_is_pure`) | conform: `steam_play.rs` and `service/steam_play.rs` do no I/O; the clock is a port |

## 2. Must-fix (before merge)

**M1. `steam_running()` / `signed_in()` on the host classify with an empty install folder, so in the Unix path form Steam is taken for "the game" (TD 4.2 step 1: both forms accepted).**
`SteamPlayAdapter::steam_running` and `signed_in` call `self.ops(Path::new(""))` (`crates/library/src/adapters/steam_play/mod.rs:216-222`). `MachineOps::kinds` then calls `classify(p, prefix, "")` (`mod.rs:87-94`), and `classify` tests `under(program, install_dir)` **before** it checks for `steam.exe` (`matching.rs:102-109`). With an empty `dir`, `under` builds the prefix `"/"` (`matching.rs:125`, `trimmed("") + "/"`). So **every** program in Unix form (`/…/drive_c/Program Files (x86)/Steam/steam.exe`) counts as `Kind::Game`, never `Kind::Steam`. The result: in the Unix form, the sign-in watch (`service/steam_play.rs:79-84`) sees "Steam not running" on its first tick and closes, and the setup dialog never moves to "ready" by itself (TD 4.4). Only the Windows form is tested (`tests.rs:369-385` uses `STEAM_WIN`). Which form Sikarugir shows is G-1 B2, still open.
Fix: give the probe a way to classify without a game (for example `classify(p, prefix, Option<&Path>)`, where `None` skips the game test), or test `steam.exe` before the game test. Add a test where Steam is in Unix form and there is no game.

**M2. An install folder that contains Steam's own programs makes Stop end Steam (TD 6.3, REQ-STEAM-19: "Stop ends only the game; Steam keeps running").**
`inside_prefix` (`mod.rs:174-189`) only requires the folder to be strictly inside `drive_c` after links and `..` are resolved. A `PlayGame.install_dir` of `drive_c/Program Files (x86)/Steam`, `drive_c/Program Files (x86)` or `drive_c/windows` passes. `classify` then tests the game first (`matching.rs:102`). So `steam.exe`, `steamwebhelper.exe` and `services.exe` become `Kind::Game`: the game counts as "alive" whenever Steam runs, and `stop()` (`game.rs:77-100`) sends SIGTERM and then SIGKILL to Steam.
Slice 2's reader produces only `<library>/steamapps/common/<one component>`. But `PlaySource` is a seam whose producer is not merged yet, and this is the only check standing between a wrong path and `kill`. Fix (cheap, defence in depth): in `inside_prefix`, after canonicalising, require that the last three components, case-folded, are `steamapps`, `common`, `<name>`, where `<name>` is one plain component. Add the test rows `drive_c/Program Files (x86)/Steam`, `drive_c/Program Files (x86)/Steam/steamapps/common` and `drive_c/windows` → refused, nothing started.

**M3. The `ServerCommandLine` fallback can match other prefixes and fails open (TD 4.2 fallback; TD 11 "Two Wine Steam clients ... none for us").**
`ServerCommandLine::of_prefix` (`matching.rs:68-86`) returns **every** process of the user once the prefix's `wineserver` is seen. After that, only the command line decides. In the Windows form, `C:\Program Files (x86)\Steam\steam.exe` and `C:\...\steamapps\common\<game>\` look the same in every Wine prefix. So with Porting Kit, CrossOver or Whisky running Steam or the same game:
- `steam_running` is true for the other Steam;
- the other prefix's copy of the game is "our game": it keeps our game alive, and **Stop signals it** (`game.rs:79-93`).

Two smaller points in the same place:
- the prefix test `match_indices` (`matching.rs:73-74`) also matches when the prefix path is the tail of a longer path (`/x/data/native/steam/prefix` inside `/y/x/data/native/steam/prefix`): check the character before the match too;
- `RealPlaySys::processes` keeps every process when the current user cannot be read (`real.rs:77`, `me.is_none() ||`): it should fail closed (no processes).

The fallback is not wired (`with_matcher` only, `mod.rs:156`; `EnvPrefix` is the default, `:149`), so this does not bite today. It is a must-fix because the handoff names it as the G-1 B2 switch: it must not be switched in as written. Condition for using it: a process is tied to our prefix only by positive evidence, either `WINEPREFIX` in its environment or a Unix-form program under `<prefix>/`. If neither is available (B2 shows Windows-form command lines and no readable environment), sysinfo's `cwd` under `<prefix>/` is a candidate, which G-1 B2 must confirm. A process tied by the Windows form alone may never be signalled. If G-1 B2 gives none of these, Play cannot follow the game safely, and that is a stop-and-report to the PM (TD 11 row 3), not a silent fallback. Add a test with a second prefix's Steam and game in Windows form, the fallback on: they are neither "Steam running" nor "the game", and Stop signals nothing.

**M4. `launch_game` still runs `detect_system` on a `steam:` key (S2 review M3: "slice 3 must route `steam:` keys away from `launch_game` in the backend too, not only in `api.js`").**
`App::launch_game` (`crates/core/src/service.rs:1615-1625`) is unchanged. Only the page routes (`ui/src/lib/steamPlay.js:24-26`). The page's test is the strict `^steam:[1-9]\d*$`, so `steam:abc`, or any caller other than `api.launchGame`, still reaches `detect_system` and gets the raw "unknown system for this file". Fix: at the top of `launch_game`, refuse every path for which `steam_library::is_key` (prefix test, slice 2) is true, before `detect_system`, the way `remove_one` does. Recommended: a plain `Err` text that tells the caller to use Play through Steam. No new IPC; the page never shows it, because it routes first. Add a core test: `launch_game("steam:570")` and `launch_game("steam:abc")` refuse and never reach the runner.

## 3. Rulings on the Engineer's seams (handoff section 5)

| # | Seam | Ruling | Condition at merge |
|---|---|---|---|
| 1 | `IssueKind`/`SteamIssue`/limits copied in `core::steam_play` (`steam_play.rs:45-100`, `:102-136`) | **Accepted on the branch; replaced at merge.** The copies match slice 1 field for field and in wire form (`{kind, needed?, free?, log, logShown}`; tests `steam_play.rs` `issues_serialise_as_the_contract_says` and `src-tauri/src/commands/steam_play.rs:50-78`) | Delete the copies and import `crate::steam::{IssueKind, SteamIssue}`. `PlayLimits::default()` reads `crate::steam::limits::{READY, SIGN_IN, GAME_START, EARLY_END}`. Add `POLL`, `FOLLOW_PROBE`, `END_DEBOUNCE` and `STOP_GRACE` to `core::steam::limits` (TD 6.5: "all live as constants in `core::steam`"). `PlayLimits` stays as the injectable bundle. Also delete `KEY_PREFIX`, `steam_key` and `parse_steam_key` (`steam_play.rs:27-43`) in favour of slice 2's `steam_library::{KEY_PREFIX, key, parse_key}` (same rules) |
| 2 | `SteamPlayHost` (`steam_play.rs:416-443`) instead of methods on `SteamHost` | **Accepted on the branch; one port at merge** (same reasoning as S2 ruling 1: one `Option` on `App`, one fake) | `SteamHost` gains `fn signed_in(&self) -> Option<bool> { None }` and `fn launch(&self, game: &SteamGame, stop: &AtomicBool, log: &dyn Fn(&str)) -> Result<Box<dyn GameProcess>, SteamIssue>` (default `notMac`). `can_play` and `game` are **not** added. The use case derives them: `can_play` from `status().state` (refuse `notSetUp`/`incomplete` → `notSetUp`; refuse the claim → `busy`), and `game` from `games()` filtered by `app_id`. `steam_running` comes from `status()` (`state` is `starting`/`signedOut`/`ready`). `PlayGame` is deleted for slice 2's `steam_library::SteamGame` (it has `install_dir` and `playable`). `App.steam_play` and `with_steam_play` are deleted; the use case reads `self.steam`. TD 7.3 had `launch(app_id, ...)`. Passing the already-checked game avoids a second manifest read, and I accept it; I (TA) will amend TD 7.3 to say so |
| 3 | `PendingSource` (`mod.rs:60-70`, plugged at `src-tauri/src/main.rs` `with_steam_play`) | **Accepted on the branch only; it must not reach `main`.** It makes every Play answer `notSetUp`, which is safe | Delete it, `PlaySource` and `SteamPlayAdapter` as a separate adapter. Slice 1's `SteamAdapter` implements `launch`, using `wait_and_launch` with a `LaunchOps` built on its own probe (`probe.rs`) and command builder. The game-following code (`SteamGameProcess`, `classify`, `ProcessMatch`) moves under `adapters/steam/` as `play.rs` and `matching.rs`. `main.rs` keeps only slice 1's `with_steam(SteamAdapter)` |
| 4 | `RealPlaySys::with_commands` / `CommandRunner` (`real.rs:17-56`) | **Accepted on the branch; replaced by slice 1's builder at merge.** Only the actions in `PlayCommand` exist, a closed set, and no `-login` can be built | `StartSilent` = `Action::Steam(SteamArg::Silent)` through slice 1's `spawn` (not waited for; its output to `steam.log` as for the other Steam starts). `AppLaunch(id)` = `Action::Steam(SteamArg::AppLaunch(id))`, **bounded 30 s**, and the hung process is killed (TD 6.2 c). `ActiveUser` = a new `Action::RegQueryActiveUser` (`wine reg query "HKCU\Software\Valve\Steam\ActiveProcess" /v ActiveUser`), **bounded 5 s**, killed when it hangs (TD 6.5). **Its standard output must go to a pipe read into memory and handed only to `parse_active_user`.** Slice 1's `start()` sends both output and errors to the log file (`eng-steam1/crates/library/src/adapters/steam/real.rs:31-51`). If the `reg query` went through it, the account ID would be in `steam.log`, against SECURITY-PRIVACY 7 and RULE-WINE-29. Its error output may go to `steam.log`. Add a test with a stub program standing in for `wine` (a fixture script, not Wine) that prints `ActiveUser REG_DWORD 0x00bc614e`: `steam.log` and the notes do not contain `bc614e`, and `signed_in() == Some(true)` |
| 5 | `ProcInfo` duplicated (`matching.rs:14-23`); `RealPlaySys::processes` (`real.rs:60-92`) | **Accepted on the branch; slice 1's `ProcInfo` and `RealSys::processes` at merge** | Slice 1's reader keeps one process table between probes (`OnlyIfNotSet`). From each environment it keeps only the `WINEPREFIX=` entry (`eng-steam1/.../real.rs:53-62, 90-120`). Slice 3's reader re-reads every process's whole environment on every probe (`UpdateKind::Always`) and keeps all of it in memory (`real.rs:68, 85-89`). That costs more (see section 5, budget) and holds other apps' secrets for no reason. Keep slice 1's. Make both fail closed when the current user is unknown (M3). **One matcher:** slice 1's `probe::belongs` (environment **or** any argument containing `<prefix>/`) and slice 3's `ProcessMatch` must be the same function. Then G-1 B2 switches the supervisor and Play together, under the rule of M3 |
| 6 | Claim name `"steam"` (`service/steam_play.rs:39-40`) | **Accepted** (same value as slice 1's `service::steam::CLAIM`) | Delete `SETUP_CLAIM`; make slice 1's `CLAIM` `pub(super)` and use it, or use slice 1's `steam_claimed()` |
| 7 | `open_sign_in_watch` (`service/steam_play.rs:61-64`) | **Accepted** | Slice 1's `App::setup_steam` calls it when `host.setup` returns `Ok` with `state == SignedOut`, and only then |
| 8 | `steam_sign_in_tick` (`service/steam_play.rs:70-85`) | **Accepted, with two conditions** | (a) **The `ready` must stick.** Slice 1's `steam_status()` calls `derive_state(..., signed_in = None)` (`eng-steam1/crates/core/src/steam.rs:380-401`), so a running Steam is always `signedOut`. Without a change, the tick after `WatchStep::Ready` derives `signedOut` again. `steam_tick` then emits `steam-state` `signedOut`, and the dialog falls back from "ready" to "sign in". At merge, `App` keeps one in-memory `bool` "signed in seen". The watch's `Ready` sets it, and so does a Play wait that sees signed in. It is cleared when the probe shows `steam.exe` gone. `steam_status` passes it as `signed_in` to `derive_state`. It holds only a yes/no, never the value (RULE-WINE-29), and it is never written. (b) The tick passes the supervisor's probe result (`steam_running`) in, instead of probing again (`service/steam_play.rs:81`). That is one probe per tick, not two. Slice 1's `watch` loop calls `steam_tick()` and then `steam_sign_in_tick()`, and on `Ready` emits `steam-state` with the fresh status |
| 9 | Uninstall `busy` (S2 seam 5) via `steam_game_open(key)` (`service/steam_play.rs:89-92`) | **Accepted** | Slice 2's `steam_uninstall_game` answers `busy` when `steam_game_open(key)`. **Also:** INTERFACE-SPEC 2.8 says `remove_steam` is refused (`busy`) "while setup runs or a Steam game is starting or running". Slice 1's `remove_steam` checks only the claim (`eng-steam1/crates/core/src/service/steam.rs`, `remove_steam`). Add `steam_game_in_slot() -> bool` (the `open` key is `Some` and `playing` is `Some`) and refuse `remove_steam` with `busy` on it. Without that, Remove Steam during a Play wait deletes the prefix that the waiting launch is probing |
| 10 | `steam.log` notes uncapped (`real.rs:124-135`) | **Accepted on the branch; slice 1's capped `adapters/steam/log.rs` at merge** | Every Play note goes through slice 1's log writer (the same file, the same cap). The note texts hold only the app's own words and the app ID (`mod.rs:231-234, 238, 248-251, 258-259`); keep it that way |

Spec gaps the Engineer raised (handoff 4). These are the Designer's to decide, not mine:
- `busy` now has three causes and only T14's wording ("Steam is being set up"), so a second Play while a game is open, or Play on a game that is updating, says the wrong thing (`ui/src/lib/steamPlay.js:96-97`). The backend kind stays `busy` (no new kind; S2 seam 4); the page cannot tell the three apart from the kind alone. If the Designer wants different wording, the cheapest contract-free way is for the page to decide from what it already knows: `steam.playable == false` means updating, and `app.playing` set means another game is open. A new `IssueKind` would be a contract change (ADR-010 amendment). I do not recommend one.
- L2 shown during a saved-login restore: G-1 B3, as the handoff says.

## 4. Checks asked for, verified by reading

| Point | Where | Result |
|---|---|---|
| Match by `WINEPREFIX` | `matching.rs:45-58`: exact compare after trimming `/`. A `prefix-old` and a Porting Kit prefix are not ours (`tests.rs:93-111`) | conform |
| Match by the wineserver fallback | `matching.rs:65-86` | **M3** |
| Steam's own processes never "the game" | `classify` tests the game first (`matching.rs:102`). That is safe only when the install folder is a real game folder and is not empty | **M1, M2** |
| Game folder boundary | trailing separator in both forms (`matching.rs:125, 134-137`). `dota 2 beta tools` is not `dota 2 beta`; an argument naming the folder is not the program (`tests.rs:75-90`) | conform |
| Wine loader detection | `program_of` takes the 2nd argument when the 1st's name **starts with** `wine` (`matching.rs:114-120`). A game program named `wine*.exe`, run directly, would be skipped | S3 |
| Stop: PIDs only, SIGTERM → 3 s → SIGKILL, re-checked, no `wineserver -k` | `game.rs:77-100`: SIGTERM to the fresh game PIDs; SIGKILL only to PIDs still listed in a fresh probe just before; `signal` by PID (`real.rs:106-118`), no `pkill`, no server command anywhere in the slice | conform (given M1-M3) |
| Install folder canonicalised inside `drive_c` | `mod.rs:174-189`: `..` refused before anything; both `drive_c` and the folder canonicalised; `strip_prefix` on the real paths; an empty rest refused; given back in the prefix's own form so process paths compare. Test `tests.rs:518-546`: nothing started when refused | conform. The shape is not checked (M2). A library inside the prefix but outside `drive_c` (another drive letter mapped inside the prefix) is refused here although slice 2 lists it; that is rare (it needs a library the person made by hand), and I accept it |
| Lock across every wait | `play_steam_game` → `begin(..., spawn = host.launch)` (`service/steam_play.rs:120-127`). The slot is taken in `begin` before `spawn` (`service.rs:2330-2339`); every wait of 6.2 a-d is inside `launch` (`steam_play.rs:192-270`). Service test `the_lock_is_held_from_play_through_the_wait_for_steam` | conform |
| Lock released on every path | spawn `Err` → `free` (`service.rs:2341-2346`); poll `Err` or an early end → `free` (`:2363-2377`); success → `watch` → `finish` (`:2462-2463, 2511-2512`); `cancelled` → spawn `Err`; slot taken → no `spawn`, nothing to free. Not covered: a panic inside `launch` (S5) | conform except S5 |
| `steam_watch.open` (the key in the slot) cleared on every path | set inside `spawn`, so only after the slot is taken (`service/steam_play.rs:121`); cleared in `finish` (`service.rs:2513`), on `Ok(None)` (`:134-136`) and on a launch error (`:139-143`). A `begin` failure after a successful spawn (poll `Err`, end with `success: false`) would leave it set. That cannot happen with `SteamGameProcess` (it never returns `Err` and always ends with `success: true`), and `steam_game_open` also requires `playing` to be `Some`. Clearing it whenever `begin` returns `Err` after `spawn` ran would be tidier | conform (S6) |
| Stop while waiting | `stop_game` sets the flag while the slot is held (`service.rs:2501-2507`); every wait and `nap` checks it each 100 ms (`steam_play.rs:201, 218, 250, 259, 273-281`) → `cancelled`, so the page shows nothing | conform |
| Time limits per 6.5 | `PlayLimits::default` 210/600/180/10 s, poll 2 s, follow 2 s, debounce 5 s, stop 3 s (`steam_play.rs:123-136`), test `the_limits_are_the_tech_designs`. The sign-in limit runs from the first "signed out" (`:226-230`), as in 6.2 b. Not here: the 30 s hand-off and 5 s `reg query` bounds (seam 4). `EARLY_END` (S2) | conform, with seam 4 and S2 |
| `ActiveUser` compared in memory, never logged | `parse_active_user` returns only `Option<bool>` (`registry.rs:8-20`); `MachineOps::signed_in` drops the text (`mod.rs:101-107`); `RealPlaySys::active_user` does not log (`real.rs:102-104`); test `the_sign_in_watch_checks_steam_and_the_sign_in_without_keeping_the_value` checks the notes | conform in this slice. At merge: seam 4 |
| `ran_for` per D4 | `Follow::observe` sets `first_unseen` at the first probe that sees none and clears it when a process is seen again (`steam_play.rs:318-327`); `ran_for = first_unseen.unwrap_or(last_seen) - first_seen` (`:338-342`); `first_seen` = the probe of step d (`:262-263`), on the same clock as the follower (`mod.rs:239-268`). Used by `quick_exit` (`service.rs:2478-2483`) and by `finish` for play time (`:2515-2518`, after `played_secs`, which a Steam game never reports). Stop: the probe in `stop()` sets `first_unseen` at the stop (`game.rs:95-99`). Tests: 1202 s, 6 s, 31 s, and the TD 10 example (16 s) | conform |
| Window not raised | the shell calls the same `watch` and never `front::raise_wine_game` (`src-tauri/src/commands/steam_play.rs:1-5, 41`) | conform (TD 6.4) |
| Non-macOS | `play_steam_game` is registered on every build; with no host it answers `notMac` (`service/steam_play.rs:103-106`; `main.rs` `with_steam_play` is a no-op off macOS) | conform (TD 7.1) |

## 5. Should-fix

- **S1. Probe cost.** `RealPlaySys::processes` builds a new `System` and reads every process's command line, environment and user on every call (`real.rs:62-70`). It runs every 2 s while a game plays, every 2 s during a wait, and **every 100 ms for up to 3 s during Stop** (`game.rs:85-89`). After Stop, `Follow::due` is always true (`steam_play.rs:313-315`), so a game that outlives SIGKILL (respawned by its launcher) is probed 10 times a second until it goes. TD 9's in-game budget is ≤ 20 ms per probe and ≤ 1 % of one core; a fresh full environment read of every process is the expensive part. Seam 5 (slice 1's persistent table) solves most of it. In Stop, refresh only the PIDs in `left`. After Stop, keep the `follow_probe` cadence once one probe after SIGKILL has been taken. Nobody has measured any of this; G-1 B2 / R-3 should time one probe on a real Mac.
- **S2. `EARLY_END` is two looks, not 10 s (TD 4.3, 6.5).** `wait_and_launch` gives up with `steamDidNotStart` after **two** probes in a row that do not see Steam, once 10 s have passed since the start (`steam_play.rs:233-237`). A Steam that was up and re-executes itself to update (6.5 allows 120 s for that inside `READY_LIMIT`) and leaves a gap longer than one poll (2-4 s) aborts Play. Follow 4.3 instead: a start fails when `steam.exe` is not seen within `EARLY_END` of the start. After it was seen, Play gives up only when it has been unseen for `EARLY_END` continuously. G-1 B3 measures the real gap during a self-update.
- **S3. Wine loader names.** Match the loader's file name exactly (`wine`, `wine64`, `wine-preloader`, `wine64-preloader`, `wineloader`) instead of `starts_with("wine")` (`matching.rs:116`).
- **S4. Failure details are dropped.** The text of a failed `start_steam` or `applaunch` (for example the `dyld` case of 4.3) is thrown away (`steam_play.rs:208-209, 254-255`). The page must not see it (REQ-STEAM-24), but TD 7.1 says the details go to `steam.log`. Note them through `sys.note` in the adapter, where `LaunchOps` is implemented (`mod.rs:108-113`), before mapping to the kind. They are the app's own error texts, not Steam output.
- **S5. A panic during the wait leaves the slot taken.** If `host.launch` panics, `begin` never frees `playing`. `blocking` turns the panic into `other` (`src-tauri/src/commands/steam_play.rs:39`), and every later Play answers `busy` until the app restarts. The same is true of `launch_game` today, but this path is long (up to 13 min) and runs much more code. A drop guard in `begin` that frees the slot unless it was handed to `Running` closes it for every game.
- **S6. Tidy the `open` key** on every `Err` after `spawn` ran (section 4), and pass the probe result to `steam_sign_in_tick` (seam 8 b).

## 6. Accepted deviations (no change asked)

- `Clock` is a port in `core::steam_play` (`steam_play.rs:138-171`) instead of the `with_launch_grace` pattern the TD names. It makes the wait and follow rules testable with no real sleeps; it keeps the core pure.
- `LaunchOps` (`steam_play.rs:174-186`) is an internal seam between the pure wait rules and the adapter. It is not a port of `App` and needs no ADR.
- `play_steam_game` returns `Result<Option<Running>, SteamIssue>`, and the shell calls `launch::watch` (`src-tauri/src/commands/launch.rs:95` made `pub(crate)`). This is the same flow as `launch_game`, with no new event.
- An unparsable key answers `other` (`service/steam_play.rs:102`). INTERFACE-SPEC gives no kind for it, and the page never sends one.
- Failures with nothing useful in the log (`cancelled`, `gameDidNotStart`, `notSignedIn`) carry no log path (`mod.rs:252-256`). That fits the screen spec's PF cards.
- The `ui/src/App.svelte` import fix is outside this item's scope. The Engineer declared it in the handoff; it is for the PM to log, as the handoff asks.

## 7. Merge reconciliation (CD-033: slice 1, then 2 and 3 back to back)

Order: slice 1 (after its PASS and G-1) → slice 2 (after its own reconciliation, TA-REVIEW-STEAM-1-S2 section 7) → slice 3. Slice 3 has been handed over, so do not rebase it. After slice 2 is on `main`, the Engineer merges `main` into `feature/STEAM-1-slice3-play` in one reconciliation commit, fixes M1-M4 in it or before it, and hands off again. The Tester then runs the scoped checks of all three slices' areas. Slice 2 and slice 3 are merged with no release between them (S2 review M3, option A; CD-033).

| Shared file / area | Reconciliation |
|---|---|
| `crates/core/src/steam_play.rs` | Keep `LINE_STEAM_*`, `PlayLimits` (defaults from `crate::steam::limits`), `Clock`/`SystemClock`, `LaunchOps`, `wait_and_launch`, `Follow`, `SignInWatch`/`WatchStep`. Delete `IssueKind`, `SteamIssue`, `KEY_PREFIX`, `steam_key`, `parse_steam_key`, `PlayGame` and `SteamPlayHost` (seams 1, 2). It may become `core::steam::play` or stay a sibling module; either way it does no I/O |
| `crates/core/src/steam.rs` (slice 1) | `limits`: add `POLL`, `FOLLOW_PROBE`, `END_DEBOUNCE`, `STOP_GRACE`. `derive_state` is unchanged; `steam_status` passes the in-memory "signed in seen" (seam 8 a) |
| `crates/core/src/ports.rs` | One `SteamHost`, made of slice 1's methods, slice 2's `games`/`games_stamp`/`uninstall` (S2 ruling 1), and slice 3's `signed_in` and `launch(&SteamGame, ...)`, every one with a default body. `GameProcess::ran_for` stays. Delete `SteamLibrary` (slice 2) |
| `crates/core/src/service.rs` | Keep `ran_for` in `quick_exit`/`finish` and `steam_watch.forget_open()` in `finish`. Delete the `steam_play` field (use slice 1's `steam`). Add the `launch_game` refusal of `is_key` paths (M4). Slice 2's `remove_one` refusal stays |
| `crates/core/src/service/steam_play.rs` | Uses `self.steam`, slice 1's `CLAIM`, `games()` → the game by `app_id`, `status()` → the `can_play` rules (seam 2). Adds `steam_game_in_slot()` (seam 9) and the "signed in seen" flag (seam 8 a). `steam_sign_in_tick(steam_running: bool)` (seam 8 b) |
| `crates/core/src/service/steam.rs` (slice 1) | `setup_steam` → `open_sign_in_watch()` on `Ok(signedOut)` (seam 7); `remove_steam` → `busy` when `steam_game_in_slot()` (seam 9); `steam_tick` → the probe result to `steam_sign_in_tick`, and on `Ready` the new status is returned so the shell emits it |
| `crates/core/src/service/steam_library.rs` (slice 2) | `steam_uninstall_game` → `busy` when `steam_game_open(key)` (seam 9); returns `SteamIssue` (S2 ruling 2) |
| `crates/core/tests/service.rs`, `tests/steam_play/service.rs` | One `FakeSteam` implementing `SteamHost` (slice 2's three methods and slice 3's `signed_in`/`launch`, the rest default). Add tests: M4; `remove_steam` busy during a Play wait; the `ready` stays `ready` on the next tick (seam 8 a) |
| `crates/library/src/adapters/mod.rs` | `pub mod steam` per S2 section 7 (ungated, macOS `cfg` inside). Delete `pub mod steam_play`; its game-following parts move to `adapters/steam/{matching.rs, play.rs}` (seam 3), macOS-gated with the other process code |
| `adapters/steam/probe.rs` (slice 1) | Uses the one `ProcessMatch`, so `belongs` and `EnvPrefix` become one rule (seam 5, M3). Uses `classify` with an optional game folder (M1) |
| `adapters/steam/real.rs` (slice 1) | Keep `RealSys::processes` (persistent table, `WINEPREFIX` only). Add `signal(pid, kill)` by PID. Add the `reg query` action with its standard output piped to memory, bounded 5 s, and `AppLaunch` bounded 30 s (seam 4); both fail closed on an unknown user (M3) |
| `adapters/steam/command.rs` (slice 1) | Add `Action::RegQueryActiveUser`; the "no `-login`" test covers it |
| `adapters/steam/log.rs` (slice 1) | Every Play note goes through it, capped (seam 10) |
| `adapters/steam/mod.rs` (slice 1) | `SteamAdapter` implements `launch` (`inside_prefix` with the M2 shape check, `wait_and_launch`, `SteamGameProcess`) and `signed_in`. `SteamStatus.games` = `games().len()` (S2 ruling 1) |
| `src-tauri/src/main.rs` | Delete `with_steam_play` / `PendingSource`. Register `play_steam_game` once next to slice 1's and slice 2's Steam commands. One `with_steam(SteamAdapter)` |
| `src-tauri/src/commands/steam_play.rs` | Delete its `for_page` for slice 1's `commands::steam::for_page`. Move its kind-name test into slice 1's payload test if one exists; otherwise keep it. `play_steam_game` may move into `commands/steam.rs` |
| `src-tauri/src/commands/steam.rs` (slice 1) | `watch` loop: `steam_tick`, then `steam_games_tick` (S2 ruling 3), then the sign-in tick; emit `steam-state` / `steam-games-changed` on change only |
| `ui/src/lib/api.js` | Keep **one** `openSteam` (slice 1's, slice 2's and slice 3's are the same call), slice 2's `withSteamLocks` on `overview`, `steamUninstallGame`, `onSteamGamesChanged`, and slice 3's `launchGame` routing and mock-aware `onPcPreparing`/`onPcPrepared` |
| `ui/src/lib/store.svelte.js`, `quickExit.js`, `QuickExitCard.svelte`, `DownloadBanner.svelte`, `App.svelte` | Union of the changes. `openSteamFromCard` and slice 1's menu Open Steam call the same `api.openSteam`. The toast for an `openSteam` failure (T10) is the same text in both |
| `ui/src/lib/mock.js` | Routes `#steam=`, `#steamgames`, `#steamplay=`, `#quickexit=steamgame` coexist. There is one `mock.open_steam`. The mock games of `#steamplay` should be the `#steamgames` list so the keys match |
| `package.json` (test list), `scripts/ui-shots.*` | Union of all three slices' entries |

Scoped checks after the reconciliation (CD-006, the Tester derives them from `git diff --name-only`): fmt (root and `src-tauri`); clippy and tests of `vuretro-core`, `vuretro-library` and their dependents (`vuretro-play`, `vuretro-runner`, `src-tauri`); the ignored 200-manifest timing test once; the touched UI tests; `npm run build`; the ui-shots of the three slices.

Before slice 3 merges, G-1 must still answer:
- B2: which matcher (under M3's rule) and which path form (M1);
- B0/B3: `ActiveUser` non-zero after sign-in; the gap during a self-update (S2);
- B4: `-applaunch` to a running and to a starting Steam; the game shows up under its install folder.

## Not verified

- Nothing was compiled, run or tested for this review. Every statement comes from reading `6f8e497`, and slices 1 (`1575244`) and 2 (`358ea8e`) as they stood in their worktrees on 2026-12-22. They may move before the merge; the reconciliation rows must be re-checked against what is on `main` then.
- M1 rests on my reading of `under("…", "")` producing the prefix `"/"`. A one-line test will confirm it.
- The probe cost (S1) and the Wine behaviours behind M1-M3, S2 (path forms, environment, self-update gap) are unmeasured; they are G-1 items.
- Whether SIGTERM ends a Wine game cleanly, and how Steam reacts when its game is ended that way, was not tried; R-3 on a real Mac covers it.
- I did not review the UI wording, the cards or the ui-shots against the screen spec; that is the Designer's and the Tester's work.

## r2 re-check (head `e8f0199`, code `64c26a2`; `git diff 61e1e1b..64c26a2`)

Read only; nothing built or run. Paths are relative to the worktree. This is not a PASS.

### Findings

| Finding | r2 change | Verdict |
|---|---|---|
| M1 empty install folder | `classify(p, prefix, Option<&Path>)`; `None` for the Steam-alone probe (`adapters/steam_play/mod.rs` `steam_running`/`signed_in` → `ops(None, …)`); `under` refuses an empty folder (`matching.rs:208-212`); test `steam_in_unix_form_with_no_game_is_steam` | **closed** |
| M2 folder shape / Steam as the game | `inside_prefix` requires the canonical path inside the prefix and the last three components `steamapps`/`common`/`<normal>` (case-folded) and returns it under the prefix's own form; `steam.exe` and `steamwebhelper.exe` are told by name before the game test (`matching.rs:177-184`); tests `an_install_folder_above_or_linked_to_steam_never_makes_steam_the_game`, `steam_and_its_ui_are_told_by_name_before_the_game_folder` | **closed** |
| M3 other prefixes | `ServerCommandLine` removed. `OurPrefix` (default) = `WINEPREFIX` exact or a Unix-form program under `<prefix>/` by whole components, case-folded (`matching.rs:43-102`); the Windows form alone never makes a process ours; `keep_user` fails closed (`real.rs:213-217`). Tests for another prefix's Steam and game in Windows form, a longer path ending in the prefix, and an unknown user | **closed**. Residual, accepted: a process of another prefix that runs a program from *our* prefix's folder in Unix form would count as ours; that needs someone to point another Wine at our files on purpose |
| M4 `launch_game` | refuses any path starting with `steam:` before `detect_system` (`crates/core/src/service.rs:1616-1619`); test `launch_game_refuses_a_steam_key_before_anything_runs` | **closed** |
| S1 probe cost | Stop re-reads only the signalled PIDs (`processes_of`, `real.rs:159-167`) and re-classifies them before SIGKILL; after Stop one look, then the 2 s cadence (`Follow::stop_look`, `steam_play.rs`) | **closed** for Stop. The steady probe still re-reads every process's whole environment (`real.rs:219-252`, `UpdateKind::Always`); that stays seam 5 (slice 1's persistent table, `WINEPREFIX` only) at merge. Unmeasured |
| S2 `EARLY_END` | never seen within 10 s of the start, or unseen 10 s in a row after it was seen (`steam_play.rs` `wait_and_launch`, `last_seen`) | **accepted**: it is the rule I asked for. TD 4.3 and 6.5 now state it. A self-update gap over 10 s would still abort: G-1 B3 |
| S3 loader names | exact list of five (`matching.rs:189-205`); test `a_game_program_named_wine_something_is_the_game` | **closed** |
| S4 failure details | start and hand-off error texts noted in `steam.log` (`mod.rs` `LaunchOps` impl), never in the issue | **closed** |
| S5 panic leaves the slot | drop guard `Slot` in the shared `begin` (`service.rs:2344-2355, 2412`), freeing on every exit unless handed over as `Running`; `Forget` guard in `play_steam_game` for the open key | **accepted** (choice to rule on). It changes no behaviour for other games: every former explicit `free` path is the same exit, now through `Drop`; the poisoned-lock case uses `into_inner`. Covered by `a_panic_in_the_wait_still_frees_the_playing_slot` and `a_panic_in_the_adapter_does_not_keep_the_lock_or_the_open_key`. The Tester should still run `vuretro-core`'s full service tests (it touches every launch) |
| S6 error after launch | `spawned` flag: no spawn → `busy` (slot taken); spawned and the launch's own issue → that issue; spawned with no issue (failed after it ran) → `other`; the open key is forgotten on each | **accepted** (choice to rule on). `other` is right: the page shows the generic card with the log, and `busy` would have been false |
| Seam 4 `reg query` | `RealPlaySys::with_reg_query(wine)`: standard output piped to memory and handed only to `parse_active_user`, errors to `steam.log`, bounded 5 s and killed; test with a stub script asserts `bc614e` is not in `steam.log` | **conform**, two conditions for the merge (S7 below) |
| Seam 8 sign-in | `steam_sign_in_tick(steam_running)` takes the supervisor's probe result; `signed_in_seen` (in-memory yes/no) set on `Ready` or a Play past the wait, cleared when Steam is not running; `steam_signed_in_seen()` for slice 1's `derive_state`; test `a_seen_sign_in_sticks_until_steam_is_gone` | **conform**; the slice 1 side (passing it to `derive_state`) stays a merge row |

### Choices ruled on

- **Install folders anywhere inside the prefix (not only `drive_c`), any `dosdevices/<x>:` that resolves inside the prefix, shape `steamapps/common/<name>`: accepted.** It matches slice 2's rule for library folders (TD 5.1: "anything that does not resolve inside the prefix is skipped"), so a listed game is now always playable. The safety that mattered is kept: the canonical path is inside the prefix, its shape is a game folder, Steam is told by name first, and the Windows-form drive mapping is used only for processes already tied to our prefix by M3's rule. Drives that lead out (Wine's default `z:` → `/`) are dropped (`matching.rs:122-134`, `mod.rs` `drives()`). TD 6.3 now says so. `drive_links` lists `dosdevices` names only; it opens no file, so the D5 guard is not involved.
- **S2 rule, S5 guard, S6 `other`:** accepted, as in the table.
- Name-first classification means a game whose own program is named `steam.exe` would never be followed (`gameDidNotStart`). Accepted: it is rare, and the other way round (Steam taken for a game) is the dangerous one.

### Should-fix (new)

- **S7. `reg query` reader and environment.**
  - (a) `reg_query` joins the reader thread without a bound (`real.rs:89-93, 109`). If a process started by the query, such as a `wineserver` it had to start, inherits the standard-output pipe, `read_to_string` waits until that process exits, and the 5 s bound does not hold. Today Steam is running whenever the query is asked, so its server already exists; the risk is low. Bound it: read through a channel with `recv_timeout` (the rest of the 5 s), or set the pipe non-inheritable for grandchildren.
  - (b) The query runs with only `WINEPREFIX` set (`real.rs:82`): no `WINEDEBUG=-all` and none of the engine's library paths. At merge it must go through slice 1's command builder (seam 4 stands), keeping r2's stdout-in-memory handling.
  - Both apply only once `with_reg_query` is wired; it is not wired in `main.rs`.

### Still open for the merge (unchanged from section 3 and 7)

- Seams 1, 2, 3, 5, 6, 7, 9 and 10 and the reconciliation table of section 7 stand.
- `PendingSource` must not reach `main`.
- `remove_steam` must answer `busy` while a Steam game holds the slot (seam 9).
- G-1 B0, B2, B3 and B4 are still unanswered. In particular B2 decides between `WINEPREFIX` and the Unix-form rule. If neither is readable, stop and report.

### Documents updated (main checkout, not committed)

- `docs/03-design/STEAM-1/tech-design.md`:
  - a revision row;
  - 4.2: the fallback is withdrawn and processes are matched by positive evidence only, with Steam told by name first;
  - 4.3 and 6.5: the exact `EARLY_END` rule;
  - 6.3: the folder shape and other drive letters;
  - 7.3: `launch(&SteamGame, …)` and `signed_in`, an internal port with no IPC change;
  - section 11 risk row 3.
- `docs/02-architecture/INTERFACE-SPEC.md` 2.8: `launch_game` refuses `steam:` paths with a plain error, with its signature and payload unchanged.
- No ADR changes: these are behaviours inside ADR-010's accepted contracts, plus the guard my slice 2 review asked for.

### Not verified (r2)

- Nothing compiled or run.
- The behaviour on a real Wine prefix is unknown: `dosdevices`, path forms, whether the environment can be read, and the `reg query` output.
- The probe cost is unmeasured.
- The UI changes (busy wording by cause, the wait card's press id, the fade-in) were not reviewed; they are the Designer's and the Tester's.

## r4 re-check: ADR-011 T1 (head `489f9b5`, code `84be693`; `git diff 70a899b..84be693`)

I read the code only and built nothing. Paths are relative to the worktree. This is not a PASS.

### Conformance to ADR-011 and the brief (tech design "Revision 2026-12-22 (G-1 B2)")

| Brief item | Where | Verdict |
|---|---|---|
| Candidates are processes whose first argument is `X:\`, optionally after a `"`. No environment is read | `matching.rs:43-49`. `real.rs` `read_processes` no longer calls `with_environ`; `ProcInfo` is `{pid, cmd, start_time}` | conform. Only this user's processes are kept, and none when the user is unknown (`keep_user`) |
| Server name `server-{dev:x}-{ino:x}`, `.wine-{uid}`, recomputed each probe | `matching.rs:70-107`; `tie_macos.rs:71-76` (`metadata` + `getuid`) | conform. The two components are compared in order, so `/tmp` and `/private/tmp` both work. The hex is lower case, as Wine writes it |
| Tie by descriptor paths, fail closed, cache per (PID, start time, server name), dropped when the PID is gone | `matching.rs:112-158` (`Tie::ours`); `tie_macos.rs:80-142` | conform, except departures 1 and 2, ruled below |
| Program path only, up to the first `.exe` followed by the end, a space or `"`, in either command-line shape | `matching.rs:54-66` | conform |
| `steam.exe` and `steamwebhelper.exe` by name first; game by the install folder's Windows forms; everything else other | `classify` (r4 `matching.rs`); tests for `SteamService.exe /installscript …`, `gameoverlayui64.exe` and `SteamWorksExample.exe` vs `SteamworksExample.exe` (handoff r4.1; `tests.rs`) | conform |
| One entry point (`tied`) shared by the Steam-alone probe, the waits, the follow and Stop; Stop re-ties and re-classifies before SIGKILL | `mod.rs::tied`; `game.rs` | conform. A reused PID has a new start time, so it misses the cache and is scanned again |
| `unsafe` confined to one macOS module; `libc` a direct dependency, macOS only | `tie_macos.rs`; `crates/library/Cargo.toml` `[target.'cfg(target_os = "macos")'.dependencies] libc = "0.2"`; the lock files only gain the dependency line (0.2.191 was already there) | conform (ADR-011) |
| Timing line in `steam.log`, numbers only | handoff r4.1 ("first process probe took N ms"; "K process probes, the slowest took N ms") | conform; no path or value is logged |

**Hand-made `vnode_fdinfowithpath`.** `tie_macos.rs:20-68` lays the struct out by hand. I checked every field against `<sys/proc_info.h>`:
- `proc_fileinfo` is 24 bytes;
- `vinfo_stat` is 136 bytes (dev, mode, nlink, ino, uid, gid, 8 time fields, size, blocks, blksize, flags, gen, rdev, qspare[2]);
- `vnode_info` is 152 bytes, with `vi_type`, `vi_pad` and `vi_fsid`;
- `vip_path` is 1024 bytes (`MAXPATHLEN`).

The total is 1200 bytes, which matches the compile-time check (`:68`). `PROC_PIDFDVNODEPATHINFO = 2` is right.

The reader is also defensive:
- it uses the result only when the call returns exactly 1200 bytes (`:126`);
- it requires a NUL inside the path buffer before using `CStr` (`:130-134`);
- it trims the descriptor list to what the kernel wrote (`:107`).

I accept the hand layout, on one condition: it is checked only on macOS. The `cfg` already ensures that.

### Rulings on the two departures

1. **Only vnode paths are read, not Unix sockets: accepted.** On the G-1 prefix, `steam.exe` and a `steamwebhelper.exe` show the server directory as 10 or more `tmpmap-*` regular files each, and their Unix sockets carry no path (`->0x…`). A socket reader would add `unsafe` code and find nothing. ADR-011 and the tech design are amended.
   - **Condition before merge.** `lsof` lists both open descriptors (numeric FD) and memory mappings (`txt`/`mem`) as REG, and the handoff did not record which these were. `PROC_PIDLISTFDS` sees only descriptors.
   - The self-test proves the FFI reads a held descriptor. It does not prove that a real Wine process holds `tmpmap-*` as descriptors.
   - Doc/knowledge, not checked: Wine keeps the fds of mapping handles in a client fd cache, which supports descriptors.
   - Run `real_tie_on_the_g1_prefix` once **with Steam and a game running** on the G-1 prefix (the stakeholder starts them). Record the FD column of `lsof -p` for one `tmpmap-*` line.
   - If the files are only mappings, add a mapped-region pass (`proc_pidinfo(PROC_PIDREGIONPATHINFO)`). That is an adapter change inside ADR-011, not a new ADR.
   - Either way the failure mode is safe: every process counts as "not ours", so Play ends with "game did not start" and Stop signals nothing. But Play would not work.
2. **"Not ours" cached only for a process at least 5 s old, "ours" at once: accepted.** A Wine process cannot change prefix, so an "ours" verdict can never become wrong while the PID and start time stay the same. A Wine process in its first milliseconds may not yet hold its server's files, and the 5 s rule re-asks it. The extra cost is a descriptor scan per probe, for 5 s, of each new Wine process of *another* prefix: small. The tech design is amended. `start_time` comes from sysinfo in seconds, so a PID reused within the same second could hit a stale verdict. That needs a PID wrap-around within one second: negligible.

### Performance

The probe took 15.3-16.3 ms for 675 processes (debug build, x86_64 toolchain, no Wine running). That is inside the 20 ms budget (TD 9) but close. One probe every 2 s in game is about 0.8 % of a core, against the 1 % budget. The `sysinfo` refresh dominates.
- A release build with the native arm64 toolchain should be faster. That is opinion, not measured.
- At the merge, seam 5 (slice 1's persistent process table, `OnlyIfNotSet` for command lines) also cuts the steady cost. It stays a merge condition.
- R-3 reads the new `steam.log` timing lines on a real Mac with Steam and a game running.

### Other

- The handoff reports that a test filter run ran two unrelated ignored tests. One downloaded the Sikarugir engine into a temp folder, which the test removed; the other stopped early. Nothing was left running. That is for the PM's records (AGENT.md: no downloaded program run without being told). Nothing ran here, but use exact test names for ignored real-machine tests from now on.
- Unchanged and still open for the merge: section 3 seams 1-3, 5-7, 9 and 10, and the section 7 table. Slice 1's `probe::belongs` takes `tied` and `classify` (ADR-011 merge order), which closes slice 1's "running Steam shows stopped" gap.

### Documents updated (main checkout, not committed)

- `docs/02-architecture/adr/ADR-011-steam-process-tie-by-wine-server-dir.md`: validation rows (descriptor type, FFI self-test, cost); a consequence on the two accepted adapter choices and the mapped-region remedy.
- `docs/03-design/STEAM-1/tech-design.md`, "Revision 2026-12-22 (G-1 B2)" item 2: vnode paths only, and the 5 s "not ours" rule.

### Not verified (r4)

- Nothing compiled or run by me.
- The tie has not been seen working on a running Wine process.
- Whether `tmpmap-*` are descriptors or mappings is not recorded.
- The cost in a release arm64 build, with Steam and a game running, is not measured.

## r4 addendum: rulings after the DE's real tie check (G-1 results, "ADR-011 tie check (2026-12-22)")

**What the check settles.**
- The descriptor tie works on a running Steam and game: 8 of 16 Wine programs are tied, including `steam.exe`, the webhelpers and the game (18 open `tmpmap-*` fds). The cold scan took 2.98 ms and the warm one 79 µs. That closes my r4 condition 1, "descriptors or mappings": both occur.
- One webhelper (the storage service) and Wine's 7 services hold the server files only as mappings. The command-line shape (`argv[0]` the unquoted path with spaces, `argv[1]` = `""`) is the one `program_of` already handles.
- The DE corrected G-1 section 3: `WINEPREFIX` is in the kernel data, and only `ps -E` hides it.

**Ruling 1: mapped-region pass, yes, inside ADR-011 (no new ADR).**
- **Why.** "Holds the server directory open" includes a mapping. Without the pass, the tie depends on every game keeping one fd open, which nobody has shown. A missed game means "game did not start" and no Stop, so it is a functional failure, not a safety one.
- **How.** The region pass runs only for a candidate that the descriptor pass did not tie and that is not cached. It walks the process's regions with `proc_pidinfo(pid, PROC_PIDREGIONPATHINFO, address, …)`. If the SDK header has the vnode-only flavour (`PROC_PIDREGIONPATHINFO2`), the Engineer checks it in `<sys/proc_info.h>` of the installed SDK and uses it, since it is fewer calls.
- **Stop rules.** The walk stops at the first path with the two components. It also stops after 4096 calls or 10 ms per process, or on the first failed call. A process past the bound is not ours, and the 5 s rule caches that.
- **Cost.** Once per new PID, through the cache. Nobody has measured it; it is to be measured (brief item 3).
- **Side effect.** Wine's own services become tied too. They classify as `Other`, so nothing changes for Play or Stop.

**Ruling 2: the `WINEPREFIX` environment read stays out.**
- T1 works on the real process. It reads no environment, and an environment can hold other apps' secrets; that is why it was dropped (ADR-011, SECURITY-PRIVACY 7).
- Whether `sysinfo` returns it is unverified. Bringing it back is a stakeholder decision. I would propose it only if T1 with regions misses a game or goes over budget on a real Mac, and then only the single `WINEPREFIX=` entry would be kept.
- This is recorded in ADR-011 "Conditions for revisiting". No decision request now.
- One side note. Slice 1's environment-based `belongs` *might* work after all, if `sysinfo` parses the environment. That would remove slice 1's "running Steam shows stopped" gap before the slice 3 merge. It is unverified and changes nothing: the merge replaces it with `tied` anyway.

**Updated (main checkout, not committed).**
- ADR-011: a correction in the Context; validation rows for the tie check and the command-line shape; the region-pass consequence; the revisit condition on `WINEPREFIX`.
- Tech design, G-1 B2 revision: item 2 gets the region pass, and a correction note.
- SAD 5.4: the G-1 sentence.

## r6 re-check (2026-12-23; head `402da04`, code `9fec8b4`; handoff r6)

I read the code and compiled and ran nothing. Paths are relative to `.claude/worktrees/eng-steam3`. The merges were merges, not rebases (`1d78f89`, `a10f9cc`, `9fec8b4`). This is not a PASS.

### Against section 3 (seams) and section 7 (reconciliation)

| Seam | Seen | Verdict |
|---|---|---|
| 1 Issues, limits, key | `core::steam_play` keeps only the pure rules. Issues come from `core::steam`, keys from `steam_library`. `limits` gains `POLL`, `FOLLOW_PROBE`, `END_DEBOUNCE`, `STOP_GRACE`, `HAND_OFF` (30 s) and `SIGN_IN_CHECK` (5 s) | conform |
| 2 One port | `SteamHost` has `signed_in` and `launch(&SteamGame, …)` with default bodies. `SteamPlayHost`, `PlayGame` and `App.steam_play` are gone (a grep finds no use). The use case derives "can play" from `status()` and the claim (`service/steam_play.rs:141-143`) and the game from `games()` | conform |
| 3 One adapter | `adapters/steam_play/` is gone. `adapters/steam/{matching,play,registry,tie_macos}.rs` are macOS-gated. `main.rs` has only `with_steam(SteamAdapter)` | conform |
| 4 Commands through slice 1's builder | `Silent` via `spawn`; `AppLaunch` via `run`, bounded 30 s; `RegQueryActiveUser` via `SteamSys::query`: stdout into memory, 5 s, killed when it hangs, stderr to `steam.log`, `WINEDEBUG=-all`, and the engine environment from the builder. The stub test shows the ID in neither log nor notes | conform |
| 5 Persistent narrow process table | `real.rs:62-65`: one table, command line and user `OnlyIfNotSet`, no environment (`ProcessRefreshKind::nothing()` with no `with_environ`; the handoff says this is tested). Fail closed when the user is unknown. A changed start time makes `sysinfo` 0.33 replace the entry; the Engineer read that in its source and I did not re-read it. The tie verdict is keyed by start time; the class is not cached. `probe::classify` uses the tie, which closes STEAM-STATE-1 (a running Steam showing `stopped`) | conform; the ruling of tech design 9 is met |
| 6 Claim | `steam_claimed()` (slice 1's `CLAIM`) | conform |
| 7 Sign-in watch | opened only on `Ok(signedOut)` | conform |
| 8 Sign-in tick and "ready" sticks | the tick takes the supervisor's own look; `steam_status` turns `signedOut` into `ready` while "signed in seen" (`service/steam.rs:51`), cleared when Steam is gone | conform |
| 9 Busy | `remove_steam` → `busy` on `steam_game_in_slot()` (`service/steam.rs:120`). `steam_uninstall_game` → `busy` on the claim or `steam_game_open(key)` (`service/steam_library.rs:51-53`) | conform |
| 10 Capped log | Play notes go through `SteamSys::note` (slice 1's `log::cap` + `log::line`) | conform |
| M4 `launch_game` refuses `steam:` | `service.rs:1644-1646` (`steam_library::is_key`) | conform |
| Source scan, subfolders (slice 2 S6 b) | `sources_under(root)`, with the temp-tree test that skips only `fixtures/` | conform. S6 (a), "test module last", is not mentioned in the handoff; it is still open as slice 2's should-fix |

### The Engineer's three choices

1. **A lone `wineserver` holding the prefix's server directory counts as "a process of the Steam prefix" (`probe.any`, for quit and Remove; `probe.rs:66-71`): accepted.**
   - A server left without clients is still our prefix's Windows. Quit and Remove should stop it before deleting the folder.
   - The shutdown is safe in that case: `shut_down` (`client.rs:86-118`) runs `steam.exe -shutdown` only when `steam.exe` was seen. With a lone server it runs only `wineserver -k` and then `-w`, both bounded and both for the Steam prefix only, so no Steam is started at quit.
   - The rule found no such server at G-1, so it is unverified. If it never matches, nothing is lost: the server ends by itself after its last client.
2. **`file_name` also splits on `/` (`matching.rs:307-312`): accepted.**
   - Windows accepts `/` in paths, and slice 1's fixture `Steam\bin/cef/...` shows mixed forms happen.
   - It only widens how `steam.exe` and `steamwebhelper.exe` are recognised by name. That is the safe direction: more of Steam's own processes are recognised as Steam, and none is taken for the game.
   - Only processes already tied, whose first argument starts with `X:\`, are classified, so a Mac program's Unix path never reaches this test.
3. **Play refuses `unavailable` as `notSetUp`; uninstall does not check `unavailable`: accepted.**
   - Real builds never reach it. Off macOS there is no host, so both answer `notMac` first. On macOS the real adapter never reports `unavailable`; only a fake or the port's default body does.
   - For symmetry the uninstall check could include `Unavailable`. That is optional, and the test fake would then need a status. No contract effect.

### INTERFACE-SPEC 2.8 (updated)

The `steam_uninstall_game` row now lists all of its refusals, which come before anything starts:
- `busy` while the setup runs, or while this game is starting or running;
- `notSetUp` when Steam is not set up or its setup is incomplete;
- `notInstalled` when Steam no longer lists the game;
- `steamDidNotStart`, with the log, when Steam cannot be started.

The command, its arguments and the `SteamIssue` kinds are unchanged; `busy` and `notSetUp` were already kinds. This documents behaviour and is not a contract change. The page's uninstall toast for `busy` is the Designer's (S2 review, ruling 2).

### x86_64 toolchain and the release budgets

Tech design 9 is now amended. This Mac's toolchain builds x86_64, which runs under Rosetta.
- A release x86_64 run that **meets** the budget counts, because a native arm64 build is not slower. That is my opinion: the probe's cost is mostly kernel calls, which Rosetta does not translate.
- A release x86_64 run that **misses** it is re-run with `--target aarch64-apple-darwin` before any stop-and-report.
- The budget is judged for the architecture the packaged app is built for. The PM records which one at the next release.

So the Engineer's note does not block anything. The required run still has not happened: release `real_probe_timing` with Steam and Spacewar running. The r6 baseline without Steam was 9.3 ms warm in release. That run, the in-game CPU check and `real_tie_classifies_the_running_game` with `VURETRO_TEST_GAME_DIR` still need the stakeholder to start Steam and the game. They are merge conditions (tech design 9; r4 addendum).

### Not verified

- Nothing compiled or run by me.
- The behaviour of `sysinfo` 0.33 on a reused PID; I did not re-read its source.
- The `npm test` hang on the Engineer's first run in the extract (cause unknown). The Tester should watch for it.
- Play through the real app, the real `reg query`, and the lone-wineserver rule on a real machine.

## r9 gaps (head bffab5c, 2026-12-23)

Role: ta. Read: handoff r9, "Spec gaps and risks" and the walk notes; checked against tech-design "Revision 2026-12-23" and the ADR-011 r4 choices. No code was run.

| # | Gap | Ruling | Why |
|---|---|---|---|
| 1 | The 5 s age also applies to a complete walk's "not ours" | **Accept** (conforms) | The ADR-011 r4 choice already required a process to have settled for 5 s before "not ours" is kept. My 2026-12-23 ruling added the failed-call case and did not lift that rule. A young process walked again from 0 is the safe side: it costs a few walks inside the shared 6 ms budget and the 65,536-call cap. No document change is needed. I will clarify the wording of ruling 1 in the tech design ("after a whole walk or a failed call, on a process at least 5 s old"). |
| 2 | The spawned child counts as Steam at once, so the sign-in check starts early and a cold Play may show "Waiting for Steam sign-in" before Steam has finished starting | **Accept for merge, conditional on the real cold run** | The check is a bounded `reg query` every 2 s and only reads `ActiveUser` presence, so the cost and privacy are unchanged. READY 210 s stays the bound, and the person is not asked to act wrongly: they will sign in when Steam's window shows. **Must-fix trigger:** if the cold run shows the sign-in line while no Steam window is on screen for more than about 10 s, or before Steam's own sign-in window appears, then show the sign-in wait only once Steam's UI (`steamwebhelper.exe`) is tied. Until then keep the "Steam is starting" line (L1). That is one condition in the wait's state machine, with a fake-probe test. Otherwise log it in the backlog as polish. |
| 3 | The prefix wineserver is seen only when it holds the server directory open; if it only uses it as its working folder, a self-update whose child exits could end in SteamDidNotStart after 10 s | **Accept for merge, conditional on evidence** | A self-update's restarted `steam.exe` is a Wine client. It holds the server directory open (its socket and lock live there), and the walk order Steam first means it is tied within one probe. The 10 s gap only fails if the restart takes more than 10 s with no Wine client alive. r8 saw the wineserver tied while Steam ran. **Must-fix trigger:** if any real run (cold, warm or a self-update) ends in SteamDidNotStart while Steam goes on to start, also tie a process whose current folder is the server directory: `proc_pidinfo(PROC_PIDVNODEPATHINFO = 9)`, `pvi_cdir`. That is one call per unclassified process in the same budget, under ADR-011's "descriptor paths only" scope, with a fixture test. No ADR change is needed: it is the same signal, the server directory. Otherwise backlog with that design. |
| 4 | A followed child still running at app quit is not reaped | **Accept** (no backlog) | The quit path (`steam_shutdown`) ends Steam within 35 s. At process exit the orphan is re-parented to launchd, which reaps it. No zombie outlives the app, and nothing is lost. |

Merge conditions are unchanged from the r6 re-check, plus triggers 2 and 3 above. The PM checks the stakeholder's cold and warm runs against them; a trigger hit sends the item back to the Engineer before merge. A pass gives the evidence recorded in the Tester's report. No new ADR is needed.

## r9 test result rulings (Tester FAIL on one budget, DEF-STEAM3-07, 2026-12-23)

Role: ta. Read: the Tester's r9 report and DEF-STEAM3-07; tech design 4.4 (`steam.log`), 6.2 and 9. No code was run.

| # | Finding | Ruling |
|---|---|---|
| 1 | In-game CPU 1.07 % of one core (warm, x86_64 Rosetta, 60 s), budget ≤ 1 % | **Fix before merge, then re-measure.** Section 9's rule would allow an arm64 re-run first, but the margin is too thin to rely on: about 10 ms every 2 s is already 0.5 %. Levers, in order (the Engineer does L1, and L2 if the shared look is not already one look per tick; L3 only if still needed): **L1, steady follow.** Once the game is tied and has been seen in 3 probes in a row, the 2 s follow probe stops doing a full `sysinfo` refresh. It checks only that the known game PIDs are still alive, with the same (PID, start time) identity, by `proc_pidinfo(PROC_PIDTBSDINFO)` or `kill(pid, 0)` plus the start time. A full probe runs every 10 s, so a relaunched or new game process is still caught. A full probe also runs at once when none of the known PIDs is alive, before the 5 s `END_DEBOUNCE` starts, so the end rule and `ran_for` (D4: ±2 s) are unchanged. **L2, one look per tick.** While Play follows a game, the supervisor's 10 s tick reuses the follow probe's last look instead of a probe of its own. **L3, a narrower refresh.** `sysinfo` refreshes only the processes, with command line `OnlyIfNotSet` (see item 4), with no CPU, memory, disk, environment or user data beyond what the tie needs. **Re-measure:** a release app bundle, warm Play, a **5 minute** window with the Tester's `ps -o time=` method. It passes at ≤ 1 %. If x86_64 misses, re-run on arm64 before any stop-and-report (section 9). Tests: a fake-probe test that the steady game makes no full refresh between the 10 s probes, and that a vanished PID triggers a full probe before the debounce. |
| 2 | Single in-app probes of 25 ms and 36 ms vs "≤ 20 ms each" | **The budget is the warm probe:** a probe with no new process to walk, measured by `real_probe_timing` in release (9.7 / 10.1 ms, met). A probe that first sees new processes may exceed 20 ms, but must stay at or under **50 ms**: the `sysinfo` refresh plus the 6 ms shared walk budget plus the first descriptor listing, with headroom for machine load. The binding numbers are the in-game ≤ 1 % and the idle ≤ 0.1 %. Keep the "slowest probe" in the `steam.log` stats line; a slowest probe over 50 ms in a Tester run is a defect. I have updated the wording in tech design 9. |
| 3 | A cold Steam start empties `steam.log` after Play wrote to it, and the previous Play's failure line is lost | **Must-fix before merge.** The ruling-5 failure line exists to survive until someone reads it. The fix: at a Steam start, **rotate** instead of truncating: rename `steam.log` to `steam.log.1`, replacing any older one, so each file is capped at 1 MiB and at most 2 MiB is used. Play writes its `Play: app …` line **after** the start (or writes it again after the start). The privacy rules are unchanged: the same content, Steam's output kept only for its first 15 s, no account values. Shown log paths for the page (`for_page`) use the current file only. Test: a fake start after a Play line keeps that line in either file, and a previous failure line survives one cold start. |
| 4 | The command line is read once (`OnlyIfNotSet`), so a process seen before Wine rewrites its argv may stay unrecognised and the game may read as "did not start" | **Fix before merge (small).** This is the same settle rule as the tie: a process **younger than 5 s** whose command line did not classify (empty, or the loader's own name, `wine`/`wine64`/`wine-preloader`/`start.exe`) has its command line read again at the next probe. The class is cached only from age 5 s, or at once on a positive match. The cost is one extra read per young unclassified process per probe, which is negligible. Test: a fake process whose argv changes from `wine64-preloader` to `C:\…\Pentasma.exe` within 5 s is classified as the game. |

The re-check after the fix covers L1 and L2, the rotation and the argv re-read. The Tester re-runs only the CPU window, one cold Play (the log keeps both Plays' lines) and the unit tests of `adapters/steam_play`. The other r9 results stand.
