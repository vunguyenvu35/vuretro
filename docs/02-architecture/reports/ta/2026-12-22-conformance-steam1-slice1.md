---
id: TA-REVIEW-STEAM-1-S1
status: draft
date: 2026-12-22
author-role: ta
sources: >
  git -C .claude/worktrees/eng-steam1 diff c0e7190..a42c53a (branch feature/STEAM-1-slice1-setup, head a42c53a);
  docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice1.md and 2026-12-22-plan-STEAM-1-slice1.md (worktree);
  docs/03-design/STEAM-1/tech-design.md (main checkout, as read on 2026-12-22, including the "Revision 2026-12-22" rows D1, D3, D5);
  ADR-008, ADR-009; INTERFACE-SPEC 2.8; SECURITY-PRIVACY 7; DATA-DICTIONARY 12.6.
  Nothing was built or run for this review; code was read only.
links: STEAM-1 (docs/04-wbs/backlog.md); CD-029 (= B, merge only after G-1 items 1-2)
---
Role: ta

# Conformance review: STEAM-1 slice 1 (Setup + Open Steam), head a42c53a

This note lists deviations from the design and the contracts. It is not a PASS and not a merge decision (the Tester and the PM own those). Paths are relative to the worktree `.claude/worktrees/eng-steam1`.

Timing caveat: the tech design's "Revision 2026-12-22" (D1 cancel mid-download, D3 `state.json` first, D5 the exact guard rule) was written after the code was built. Another TA task is amending the design for D1/D3/D4/D5 now. Findings marked **(rev.)** are against that revision; the code matches the earlier text there. They stay must-fix, because the revision assigns D1, D3 and D5 to slice 1.

## Summary

| Area checked | Verdict |
|---|---|
| Ports and boundaries (core pure, port with defaults, adapter behind `SteamSys`, thin shell) | conforms. One added port method, accepted |
| Credential guard | case-insensitive: yes. Over-matches and lacks the D5 rules (must-fix, rev.) |
| Process-kill scope | conforms: no `pkill`, no PID kill in slice 1, `wineserver -k` only with the Steam `WINEPREFIX`, `child.kill()` only on the app's own timed-out child |
| Env / DYLD / no `/usr/bin` launcher | conforms (one builder, absolute engine `bin/wine`/`bin/wineserver`, `env_for` + `machine_env` + `WINEPREFIX` + `WINEDEBUG` + `WINEDLLOVERRIDES`; closed `SteamArg`, no `-login`) |
| Installer pin and 8 MiB cap | conforms (URL, pin and cap equal to ADR-009; cap enforced on the network read and on the saved copy; hash checked before any write to `drive_c/steamsetup`). Not cancellable mid-stream (must-fix, rev. D1) |
| Quit hook bound 35 s | does **not** conform: the worst case is about 47 s (must-fix) |
| `state.json` format | field names, types and atomic write conform. The "other version is never rewritten" rule can be broken (must-fix) |

## Must-fix

1. **The quit bound exceeds 35 s (ADR-008 line 34; tech design 4.5, 6.5).** `crates/library/src/adapters/steam/client.rs:82-91`: `-shutdown` is bounded by `shutdown_handoff` (10 s), the wait for `steam.exe` by `shutdown_steam` (20 s, plus up to one `poll` of 2 s overshoot in `wait_until`, `client.rs:36-47`), then `wineserver -k` is **also** bounded by `shutdown_handoff` (10 s, `client.rs:90`), then `wineserver -w` by 5 s. Worst case: 10 + 22 + 10 + 5 = 47 s, plus the probe time of each poll. Fix: give `wineserver -k` a small bound of its own and take it out of the 35 s (for example `-k` ≤ 2 s and the Steam wait cut so that the total ≤ 35 s), or end the steps at one overall deadline of 35 s. Also add a test with a recording runner that checks the sum of the bounds passed to `run`/`wait_until` is ≤ 35 s.

2. **A `state.json` of another version can be overwritten (DATA-DICTIONARY 12.6 "never deleted or rewritten"; tech design 2.2).** `crates/core/src/steam.rs:240-242` parses the whole v1 shape. A newer file that fails that shape (for example `"engine"` missing, `"done"` of another type, `"created"` as a string) gives `None`. `crates/library/src/adapters/steam/mod.rs:226-237` then treats it as "not set up" and starts a new `SetupRecord`. The first mark then rewrites the newer app's file (`write_record`, `mod.rs:190-195`). The test at `tests.rs:635` only covers a v2 file that happens to fit the v1 shape. Fix: read `version` on its own first (a lenient `{version: u32}` parse). Then version ≠ 1 → refuse `other` and touch nothing, and `status` → `incomplete`, as specified. A file that exists but cannot be parsed at all → refuse `other` too (or follow the D3 rule below), never overwrite. Add a test for a v2 file whose other fields do not fit v1.

3. **(rev. D3) Setup goes ahead into a `native/steam/` that has no `state.json` and other content.** `mod.rs:236` (`None => SetupRecord::new`) builds the prefix inside whatever folder is there. A later Remove Steam would then delete content that was not vuretro's (this was never possible before, because Remove refuses a folder without `state.json`). Tech design 2.2 (D3): if the folder holds nothing or only `state.json.tmp`, write `state.json` and go on; otherwise refuse `other`, log "a Steam folder that this app did not make is in the way: left as it is", and leave it byte-identical. Also `remove::check_removable` (`crates/library/src/adapters/steam/remove.rs:22-25`) must accept an empty folder or one holding only `state.json.tmp` (2.3 step 3).

4. **(rev. D3) `state.json` is first written after the `engine` step, not before it.** Marks are written in `run_plan` after each step (`core/src/steam.rs:326-327`), so the first write comes after `engine`. The invariant still holds: nothing is made in `native/steam/` before `state.json`, because the engine lives elsewhere. But design 2.2 and the test row "`state.json` first" (section 10: a setup failing at `engine` leaves a `state.json` and Remove succeeds) expect the write right after `space`. Fix: write the record with `done: []` once `space` passes (it costs one small write). Keep the D3 test as specified.

5. **(rev. D5) The credential guard over-matches and lacks three rules.** `crates/library/src/adapters/steam/guard.rs:17-35`:
   - It refuses the pair `steam` + `config|userdata|logs` **anywhere** in the path (`guard.rs:32-34`). A data folder under, say, `/Users/x/Steam/logs/...` would make `state.json` and `system.reg` unreadable. The status would then read `notSetUp` forever and `windows10` would always fail. A game installed under `steamapps/common/Steam/config/...` is also refused. D5 rule 4: folders are matched only relative to the Steam root passed in (`is_credential(path, steam_root)`), compared component by component.
   - It does not refuse a path with a `..` component (`Component::ParentDir` is filtered out silently, `guard.rs:19-23`), and it does not refuse a non-absolute path (D5 rule 2).
   - `read_text`/`read_bytes` (`guard.rs:38-58`) do not refuse a last component that is a symbolic link (`symlink_metadata` before opening, D5 rule 2).
   - `localconfig.vdf` is not in `NAMES` (`guard.rs:12`). Today it is caught only by the folder rule (D5 rule 3 lists it by name).

   Case folding (`to_lowercase` per component) already conforms. Exposure in slice 1 is low, because only `state.json`, `system.reg` and the saved installer copy are read. But slice 2's manifest reads go through this guard, and the design puts the guard in slice 1. The guard tests of section 10 (D5 row) should replace the current list at `tests.rs:970-1003`, including the allowed `/x/Steam/config/data` and `/x/Steam/logs/data` data folders and the symlink case.

6. **(rev. D1) Stop setup does not stop a download or a Wine step.** `cancel_steam_setup` is honoured between steps (`core/src/steam.rs:319-322`) and in the first-start wait (`setup.rs:205-207`) only:
   - the installer fetch reads the whole body in one `read_to_end` (`crates/library/src/adapters/steam/real.rs:103-124`), and `SteamSys::fetch` (`mod.rs:75`) has no cancel parameter;
   - the engine fetch (`real.rs:84-86` → `engines::locate_or_fetch`) has no cancel flag, so up to 219 MB plus unpacking runs on after Stop;
   - `SteamSys::run` (`real.rs:126-141`) does not look at the flag, so `winecfg`, the prefix and `/S` (up to 120 s) run on. A step killed by the quit hook's `wineserver -k` is reported as `installFailed`, not `cancelled`.

   Design 3.1/7.1 and the budget in section 9 call for: cancelled ≤ 1 s in a download or unpack and ≤ 2 s in a Wine step, a cancelled download reported as `cancelled` (never `engineDownload`/`installerDownload`), nothing partial left, and existing download callers unchanged. Note: INTERFACE-SPEC 2.8 still says "stops at the next step boundary". The code matches that wording, and the TA will bring INTERFACE-SPEC in line with the revision (the reply contract does not change).

## Should-fix

1. **A full process probe runs on the main thread at start.** `src-tauri/src/commands/steam.rs:119-122`: `watch()` calls `core.steam_status()` inside the Tauri `.setup` closure (`src-tauri/src/main.rs:125`). That is a full `sysinfo` refresh of every process with command line and environment, plus a `state.json` read. Tech design 4.4/9: "no Steam work on the main thread; one probe on a background thread ≤ 30 ms". Fix: ask only whether a host is plugged in (for example an `App::has_steam()` with no probe), and do the first probe inside the spawned thread.

2. **Probe cost and scope.** `real.rs:48-74` builds a new `System` and reads the command line **and the whole environment of every process** on each probe. That is every 10 s while Steam or setup runs, every 2 s inside waits, and at every quit. The budget (≤ 20 ms, idle ≤ 0.1 % of a core) is not measured. It also copies other apps' environments (which can hold tokens) into vuretro's memory. They are not logged, but there is no need to hold them. Suggested: keep one `System` in `RealSys` behind a mutex and use `UpdateKind::OnlyIfNotSet` for `cmd`/`environ` (they do not change for a live PID). Keep only the `WINEPREFIX` value in `ProcInfo` rather than every `NAME=value`. Filter to the current user's UID, as design 4.2 says. Measure the probe time once at R-3 and write it to `steam.log` (budget row 1).

3. **The quit hook does not wait for a running setup to let go.** `crates/core/src/service/steam.rs:103-108` sets the cancel flag and then shuts down at once. If the setup thread is about to start a Wine step (between the shutdown's first probe and its `wineserver -k`, or after it), that process can outlive the quit, since nothing waits for the `steam` claim to lift. Fix: after setting the flag, wait (inside the 35 s) for the claim to be released or for the step to end, then probe and shut down. With D1 done this is short.

4. **The supervisor's 60 s gap delays the first `settingUp`.** `commands/steam.rs:123-131`: the gap is chosen only when the state changes. From `notSetUp` (60 s) a started setup is noticed up to 60 s late. The dialog does not depend on it (it has `steam-setup-progress`), but INTERFACE-SPEC 2.8 says "probe every 10 s while Steam or setup runs". Fix: wake the thread when `setup_steam`/`open_steam` start (a `Condvar` or channel), or pick the gap each loop from `steam_claimed()` too.

5. **The prefix step runs with a partial environment.** `setup.rs:96-109` passes only `engines::env_for` to `make_prefix_at`, not `machine_env`, `WINEDEBUG=-all` or `WINEDLLOVERRIDES=mscoree,mshtml=` of the one builder (3.2). The template's `wineboot` comes from the shared `make_prefix` path, which design section 1 allows ("the template copy of `make_prefix`"). But a missing `WINEDEBUG` makes `steam-setup.log` noisy. Pass `command::build(...).env` (minus `WINEPREFIX`, which `make_prefix` sets) for consistency, or document the exception in a code comment.

6. **Doc comment misplaced.** `crates/library/src/adapters/wine_installer.rs:1529-1534`: `make_prefix_at` was inserted between `make_prefix`'s doc comment and `make_prefix`. `make_prefix_at` now carries both texts and `make_prefix` has none. Move the new function above the old comment.

7. **The source-scan test is narrow.** `tests.rs:1006-1029` looks for `fs::read(`, `fs::read_to_string(`, `File::open(` in `adapters/steam/*.rs` only. It misses `OpenOptions` with `.read(true)`, `fs::copy`, `BufReader::new(File::...)` written another way, and helpers outside the folder that take a Steam path (`storage::size_of` and `make_prefix_at` read no content today). Widen the patterns, and list the outside helpers the adapter calls in a comment the test pins.

## Accepted deviations (from the handoff, reviewed)

| # | Deviation | Ruling | Why |
|---|---|---|---|
| A1 | A running Steam is always `signedOut` in slice 1; `ready` is never reported | accepted | tech design 4.4 (revision): the signed-in check and the sign-in watch are slice 3; the dialog listening to `steam-state` is slice 1 and is present |
| A2 | `SteamHost::has_processes()` added (`crates/core/src/ports.rs`, default `false`) | accepted | internal Rust trait with a default body, additive; no IPC or stored-format change, so no ADR needed. The TA will add it to design 7.3 with the slice-2/3 methods |
| A3 | `steam_needs_shutdown` is also true while the `steam` claim is held (`service/steam.rs:95-99`) | accepted | implements 4.5 "a setup that runs is stopped"; see should-fix 3 for the wait |
| A4 | Open Steam returns once `steam.exe` is spawned; no `NSRunningApplication.activate` | accepted | 4.3 makes activation optional ("may"); no Accessibility, no osascript, as required |
| A5 | A `state.json` of another version makes setup refuse with `other` and stay untouched | accepted as the rule | consistent with DATA-DICTIONARY 12.6 (the design names no kind for it). The parse gap is must-fix 2 |
| A6 | Installer fetched by an adapter `fetch` of its own instead of `wine_installer::download_checked` | accepted | same pin list, 8 MiB cap (`take(max + 1)`, `real.rs:115-122`), HTTPS to the one ADR-009 host, the saved copy re-hashed; needs the chunked, cancellable form of must-fix 6 |
| A7 | Remove Steam reports refusals as `other` (`mod.rs:273-279`) | accepted | the kind list has no "refused" kind; the reason goes to `steam.log` |
| A8 | `steam_space` takes no claim | accepted | read-only walk |

## Checked and conforming (no action)

- Boundaries: `core::steam` does no I/O (`core_is_pure` is reported green); `SteamHost` defaults answer `notMac`/`unavailable` (`ports.rs`); the adapter is `cfg(target_os = "macos")` (`adapters/mod.rs`); `with_steam` is wired on macOS only (`main.rs:75-79`); the six commands and two events have the names and payload shapes of INTERFACE-SPEC 2.8 (`SteamIssue` camelCase with `log`/`logShown` as null when absent; `needed`/`free` skipped unless set).
- Command builder (`command.rs:72-130`): one function, absolute `bin/wine` / `bin/wineserver` of the engine, working folder as 3.2, closed `SteamArg` with no free text. Tests check that no program is under `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin` and that no argument contains `-login`.
- Kill scope: `wineserver -k/-w` are built with `WINEPREFIX` = the Steam prefix only (`command.rs:81,113-122`); the shutdown does nothing when the probe finds no process (`client.rs:71-74`); no `pkill`, `killall` or signal by PID anywhere in the diff.
- Installer: URL, pin `7d3654…2bcb` and cap 8 MiB equal ADR-009 (`mod.rs:34-41`). Verification happens before any write (`setup.rs:143-168`). The installer copy is deleted after `/S` (`setup.rs:178`). The hash goes only to `steam-setup.log`, never into a payload.
- `state.json` v1: fields `version`, `engine`, `done`, `installer_sha256`, `created`; unknown fields ignored (no `deny_unknown_fields`); written to `.tmp` and renamed (`mod.rs:190-195`); a missing file reads as `notSetUp`.
- Removal: exact path `native/steam`, not a link, `state.json` a real file (`remove.rs:11-27`); renamed to `.steam-del-<time>` and deleted on a thread; leftovers swept at setup and removal; `library.json` not touched; the storage item `steam` is not cleanable (`storage.rs`).
- Logs: `steam-setup.log` capped at 256 KiB, `steam.log` at 1 MiB and emptied when Steam starts (`log.rs`).
- Engine: only `SIKARUGIR`, never `engine_for`/`Settings` (`real.rs:80-86`, `command.rs:76-80`).

## For the Tester and G-1 (not findings; not verifiable by reading)

- Whether Tauri 2.12.6 sends `RunEvent::ExitRequested` for the macOS menu's Quit (`menu.rs:29`, `PredefinedMenuItem::quit`) and for Cmd+Q. If not, the hook never runs on the main quit path. Check at R-4 with Steam running: the process list after quit.
- Probe facts at G-1 B2: whether `sysinfo` returns `WINEPREFIX` in the environment of Sikarugir's Wine processes; whether `steamwebhelper.exe` appears by that name. The fallback (`probe.rs:22-23`, command line containing `<prefix>/`) also matches any process whose arguments merely name a path inside the prefix (for example a Terminal `ls`). That only makes `any` true (a harmless extra `wineserver -k` at quit) and kills nothing.

## Not verified

- Nothing was built, tested or run for this review. The findings come from reading the diff at a42c53a.
- The worst-case quit time is computed from the bounds in the code, not measured.
- The Tauri `ExitRequested` behaviour on macOS Quit/Cmd+Q is from memory of the framework, not checked in its source.
- The UI (Svelte components, mock routes, ui-shots) was read only for the IPC names and event names; visual conformance is the Designer's.

## r2 re-check (2026-12-22, code 8898cfa, handoff head 30d738e)

Read: `git -C .claude/worktrees/eng-steam1 diff a42c53a..8898cfa` and handoff r2 section 4. Nothing was built or run. Not a PASS.

### Must-fix of r1

| # | r1 finding | r2 | Where |
|---|---|---|---|
| 1 | quit bound about 47 s | **closed.** `wineserver -k` has its own 2 s bound; the Steam wait is `quit_steam_wait()` = 35 − (3 + 10 + 2 + 5) = 15 s; `wait_until` never sleeps past its end; a test pins the sum ≤ 35 s | `core/src/steam.rs` `limits` (`SHUTDOWN_KILL`, `SHUTDOWN_SETUP`, `QUIT`, `quit_steam_wait`); `steam/client.rs` `wait_until`, `shut_down`; `steam/mod.rs` `Timing::default` |
| 2 | newer `state.json` could be overwritten | **closed.** `stored_version` reads `version` on its own; another version, an unreadable file or a link → `NotOurs`: setup refuses `other`, status `incomplete`, file untouched; test with a v2 file of another shape | `core/src/steam.rs` `SetupRecord::stored_version`; `steam/mod.rs` `stored`, `record`, `setup` |
| 3 | setup into a foreign `native/steam/` | **closed.** `remove::folder_kind` (`Ours` / `Unfinished` / `Foreign`, names only); setup refuses `Foreign` (or a non-folder) with the specified log line; Remove accepts `Unfinished` | `steam/remove.rs`; `steam/mod.rs` `setup` |
| 4 | `state.json` written after `engine` | **closed.** written in the `space` step once space passes | `steam/setup.rs` `PlanStep::Space` |
| 5 | guard over-match and missing rules | **closed.** `is_credential(path, steam_root)`: case-folded components, `..` and relative paths refused, names incl. `localconfig.vdf` anywhere, folders only under the root (component prefix); the reader uses `symlink_metadata` and refuses a link or non-file before opening. Strict fallback (any `config`/`userdata`/`logs` component) only if the root itself is unusable: acceptable | `steam/guard.rs` |
| 6 | Stop did not cut downloads or Wine steps | **closed, with the deviations ruled below.** installer: 64 KiB chunk loop with cap and flag (`real.rs` `read_capped`); engine: `locate_or_fetch_stoppable` with the flag per 256 KiB chunk and on the unpack; Wine steps: `SteamSys::run(.., stop)` runs the Steam prefix's `wineserver -k`, waits ≤ 2 s, then kills the own child; every stop maps to `cancelled`; `locate_or_fetch` (existing callers) = the stoppable form with `None` | `steam/real.rs`, `steam/setup.rs`, `engines.rs` |

### Should-fix of r1

| # | r1 finding | r2 |
|---|---|---|
| 1 | probe on the main thread at start | closed: `watch` checks `App::has_steam()` (no probe); the first tick runs in the thread |
| 2 | probe cost, other apps' environments | closed: one kept `System`, `OnlyIfNotSet` for cmd/environ/user, only `WINEPREFIX=` kept (`only_prefix`), current-user filter (falls back to all processes if the own UID is unknown: acceptable). The ≤ 20 ms budget stays unmeasured (R-3) |
| 3 | quit did not wait for a running setup | closed: `steam_shutdown` waits up to `SHUTDOWN_SETUP` (3 s) for the claim, inside the 35 s |
| 4 | 60 s before `settingUp` is seen | closed: `WATCH` waker (Condvar) on `setup_steam`/`open_steam`; the gap is re-chosen every loop from the last state |
| 5 | prefix step env | closed: the builder's env minus `WINEPREFIX` |
| 6 | misplaced doc comment | closed |
| 7 | narrow source scan | closed: patterns widened (`fs::copy(`, `BufReader`, ...) and a test pins the helpers outside the steam folder |

### Deviations of handoff r2, ruled

| Deviation | Ruling | Reason / condition |
|---|---|---|
| Stop cannot cut the `prefix` step midway (≤ 2 s holds for `windows10`/`install`) | **accepted** | the copy takes seconds; the long case is the engine's first template build (`wineboot --init`, about 30 s, once per engine), which runs in the shared template prefix through the same path every Windows game uses; cutting it would mean changing `make_prefix` for all games. The page is not held (the dialog closes at once, T9) and `busy` covers a re-press. The flag is honoured when the step returns. Tech design 3.1, 7.1 and 9 amended |
| Unpacking stops by killing `tar` (its output is no longer copied to the log on that path) | **accepted** | the app's own child by its handle (no `pkill`), polled every 100 ms, same ≤ 1 s bound, work folder deleted as before; only the Steam setup uses the stoppable path, so other callers keep their logging. Small loss: a failed unpack during a Steam setup logs only "tar ended with …". Tech design 3.1 amended |
| `Timing::shutdown_steam` = 15 s, so quit totals 35 s | **accepted** | meets ADR-008; Remove Steam keeps 20 s / 10 s (nobody waits on a quit). Tech design 4.5 and 6.5 amended |
| INTERFACE-SPEC 2.8 still said "next step boundary" | **fixed by the TA**: the `cancel_steam_setup` row now gives the D1 bounds and the `prefix` exception; reply contract unchanged (`()`, then `setup_steam` rejects `cancelled`) |

New observations (should-fix, small; none blocks):

- `SteamSys::run` stop path (`steam/real.rs`): `wineserver -k` bounded 2 s plus the 2 s child wait can make a Wine-step stop take up to 4 s if `-k` itself hangs. Accepted and written into design 3.1 as "≤ 4 s if `-k` hangs"; no change needed.
- `engines::download_file` now deletes `dest` on a read error for the existing callers too (`copy_checked`). That is a behaviour change outside Steam, but a harmless one (the work folder is deleted by `fetch_sikarugir` anyway). The Tester may note it; no action.

### Docs changed by the TA in the main checkout (not committed)

- `docs/02-architecture/INTERFACE-SPEC.md` 2.8, row `cancel_steam_setup`.
- `docs/03-design/STEAM-1/tech-design.md`: 3.1 Cancel table (unpack row; Wine step split into `windows10`/`install` and `prefix`), 4.5 quit sequence (15 s, 2 s `-k`, 3 s setup let-go), 6.5 Shutdown row, 7.1 `cancel_steam_setup` row, 9 Stop setup row. This file also had uncommitted edits by another TA task; only these lines were touched.

### r2 conclusion

All six must-fix and all seven should-fix findings of r1 are resolved in 8898cfa, and the four r2 deviations are accepted. From the architecture side, nothing is open for slice 1. G-1 items 1-2 (CD-029) are still required. The open G-1/R-4 checks above still stand (Tauri `ExitRequested` on macOS Quit/Cmd+Q, the probe facts, the probe time). Not verified: nothing was run; the 35 s figure is the sum of the bounds in the code.
