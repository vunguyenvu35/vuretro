---
id: TD-PC-QUICKEXIT
status: implemented (merged 8cb013c, Tester PASS r2; not yet seen on a real game that quits)
date: 2026-12-23
author-role: ta
sources: >
  docs/01-business-analysis/spec/pc-quickexit.md (SPEC-PC-QUICKEXIT, approved 2026-12-21); docs/06-governance/decisions/CD-025.md;
  docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md (Q-03..Q-06, RULE-WINE-07..11);
  docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md (confirming run, evidence 4: the -all log of a failing launch);
  code read at head 077a178: crates/core/src/service.rs (Running 98, begin 2283, watch 2387, stop_game 2415, finish 2425, launch_pc 2001, NATIVE_GRACE 36);
  crates/core/src/ports.rs (Exit 160, GameProcess 167, NativeSpec 129); crates/core/src/paths.rs (native_log 127);
  crates/library/src/adapters/launcher.rs (Runner::poll 52, stop 76, wait 81, cleanup 99, spawn_native 188);
  crates/library/src/adapters/wine_installer.rs (wine_debug 340, spec 575: modes A/B/C, cwd = program_folder, stop = wineserver -k);
  crates/library/src/adapters/windows_pc.rs (cwd 193, 218); src-tauri/src/commands/launch.rs (watch, Prepared, launch_game);
  src-tauri/src/front.rs (raise_wine_game, Accessibility); src-tauri/src/main.rs 101-107 (stop keys);
  ui/src/lib/api.js 14, 200 (on, onGameExited); ui/src/App.svelte 39 (only listener of game-exited);
  crates/core/tests/service.rs (FakeProcess 350, with_launch_grace); crates/core/tests/architecture.rs;
  docs/02-architecture/INTERFACE-SPEC.md 2.4, 2.5; docs/02-architecture/adr/ADR-005 (precedent: additive pc-prepared payload);
  status set to implemented on 2026-12-23 (DOCREF-SAD-1) from git log of main (8cb013c on the first-parent line) and crates/core/src/quickexit.rs read at 82836a3; the design text is unchanged
links: PC-QUICKEXIT-1 (docs/04-wbs/backlog.md); docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md (Accepted 2026-12-21); docs/03-design/PC-QUICKEXIT-1/screen-spec.md (Designer, in parallel)
---
Role: ta

# Tech design: a Windows game that closes right after it starts is explained (PC-QUICKEXIT-1)

Level 2, light flow (CD-025). **Status (2026-12-23): implemented**, merged in 8cb013c (Tester PASS r2): `crates/core/src/quickexit.rs`, `Exit.code`, the `game-exited` payload; not yet seen on a real game that quits, macOS only. The "Not verified" list below is the one of the design and was written before the build. **Approved for build (2026-12-21):** the stakeholder (vuvn) answered the three decision points of section 9 with "theo khuyến nghị, duyệt hết" (relayed by the PM): D-1 = A (T = 15 s, strict), D-2 = A (keep `WINEDEBUG=-all`; the debug-channel spike is a separate New backlog item, logged by the PM), D-3 = ADR-007 option A accepted. INTERFACE-SPEC 2.4/2.5 and ARCHITECTURE.md 5.2 were updated on acceptance. Nothing here was built or run (see "Not verified"). Evidence labels: **read** (code or file read for this design), **DE** (the Domain expert's reports of 2026-12-21; their own label kept: confirmed (machine), confirmed (code), hypothesis), **opinion** (my judgement, no evidence).

## 0. Summary

- The layers stay. Detection runs in `core` (`App::watch`), at the one place that knows the game ended, how long it ran, whether the person asked it to stop, and (for a Windows game) its program folder. No Wine code changes: `wine_installer.rs` and the default `WINEDEBUG=-all` are untouched.
- Three internal contracts change, all additive: `ports::Exit` gets `code: Option<i32>`; `App::watch` returns an `Ended` value instead of `()`; `Running` remembers the program folder of a Windows game. One IPC contract changes: `game-exited` carries `{ quickExit: null | {...} }` instead of `null` (section 4). That is a change of an interface between modules, so it went through **ADR-007, accepted 2026-12-21 (option A)**.
- T = **15 s**, strict: a run of 14.999 s is a quick exit, 15.000 s is not. This changes the spec's proposed 10 s; confirmed by the stakeholder (D-1 = A, 2026-12-21). The build uses 15 s; REQ-QEXIT-01's number is the BA's to align (spec revision 2; at 2026-12-21 it still read "Proposed T = 10 s").
- Q-07: with `-all`, `[S_API FAIL]` does **not** reach `native.log` (DE, confirmed (machine) on BBTAG). REQ-QEXIT-05 stays an optional match; the default stays `-all` in this item. Turning on a debug channel by default is a separate item with a measurement spike (D-2 = A, 2026-12-21: logged as New by the PM, not part of this build).
- Q-08: a window cannot be used as evidence. Without Accessibility macOS can list on-screen windows by owner pid (hypothesis, not run), but in start modes B and C the Wine virtual desktop is itself a window that appears before and whether or not the game draws. So the rule is **on time alone** (REQ-QEXIT-17, second branch).

## 1. Components and where they live

| File | Change | Why there |
|---|---|---|
| `crates/core/src/quickexit.rs` (new) | Pure rules: threshold, cause, the log line; two small I/O helpers (list one folder's names, read the tail of a log) | Testable with numbers and fixture folders; `core` already uses `std::fs` (`service.rs` 175, 2100), and the architecture test is about crate dependencies, not I/O; no new dependency |
| `crates/core/src/ports.rs` | `Exit { success, code: Option<i32>, detail }` | The watcher needs the status without parsing text (section 6) |
| `crates/core/src/service.rs` | `Running.program_dir: Option<PathBuf>` (set by `launch_pc` from `NativeSpec::cwd`); `watch` keeps the run time, the stop flag and the exit code, runs the check before `finish`, returns `Ended`; `App::with_quick_exit_after(Duration)` builder for tests (like `with_launch_grace`) | The only place where all the facts meet |
| `crates/library/src/adapters/launcher.rs` | `Runner::poll` fills `code: status.code()` | The adapter that owns the `ExitStatus` |
| `src-tauri/src/commands/launch.rs` | `Exited` payload struct (like `Prepared`), built from `Ended`; `app.emit("game-exited", exited)`; the shown log path with the home folder as `~` | The shell owns the IPC shape and knows the home folder (`app.path().home_dir()`) |
| `ui/src/lib/api.js` | Doc comment of `onGameExited` with the payload shape. Inside Tauri the call is unchanged (`on` already passes `e.payload`); as built (8cb013c) outside Tauri it calls `mockGameExitedListen` of `ui/src/lib/mock.js`, which sends one quick-exit payload for the page hash `#quickexit=onlinefix\|steam\|unknown\|long` (INTERFACE-SPEC section 8; precedent `onPcArchiveProgress`) | The mock route is what the UI tests and ui-shots drive without a Wine game |
| `ui/src/App.svelte` | The existing listener reads `payload?.quickExit` and hands it to the message (Designer's component); everything it does today stays | The one listener of `game-exited` (read) |
| UI message component and its store field | As the Designer's screen spec says | Designer |
| `docs/02-architecture/INTERFACE-SPEC.md` 2.4, `ARCHITECTURE.md` | Updated by the TA after ADR-007 is accepted | |
| `docs/09-user-guide/TROUBLESHOOTING.md` | REQ-QEXIT-16 entry | Engineer writes, under REQ-QEXIT-12 |

Not touched: `wine_installer.rs`, `windows_pc.rs`, `engines.rs`, `front.rs`, the runner, `play`, settings, any stored file (`library.json` keeps `play_secs` exactly as today). Nothing is persisted about a quick exit: it lives in one event.

## 2. Data flow

```
launch_game (Tauri) -> prepare_pc -> App::launch_game -> launch_pc
   begin(spawn = { spec = installer.prepare_pc_game(); dir = spec.cwd; launcher.spawn_native(spec) })
   started = Instant::now()  (after spawn returns: setup time excluded, as the spec's "Run time")
   grace 0.6 s: an exit here keeps today's path (Ok(None) or Err(log tail)), REQ-QEXIT-14
   Running { program_dir: Some(dir), started, ... }
                                    |
watcher thread: App::watch(running)
   loop every 100 ms:
     if stop_requested.swap(false) { stopped = true; process.stop() }      <- user stop recorded here
     poll() -> Some(exit): ended_at = Instant::now(); code = exit.code; break
   process.wait()            (runs `wineserver -k`; the log's writers are gone after this)
   stopped |= stop_requested.swap(false)   (Stop pressed just as it ended: not flagged; clears a stale flag)
   run = ended_at - started
   if program_dir.is_some() && quickexit::is_quick(run, stopped, self.quick_exit):
        names  = quickexit::list_names(program_dir)          one read_dir, names only
        marker = quickexit::tail_has_marker(native_log)      last 2 MiB of the app's own log
        cause  = quickexit::cause(names, marker)
        append quickexit::log_line(run, code, &cause) + "\n" to native_log   (REQ-QEXIT-09)
        quick = Some(QuickExit { game: track, run_secs, cause, log: native_log })
   finish(running)           (frees the slot, adds play time: unchanged)
   return Ended { quick_exit: quick }
                                    |
launch.rs watch(): unregister stop keys; emit("game-exited", Exited::from(ended, home))
                                    |
App.svelte onGameExited(p): app.playing = null; refresh();   (as today)
                            if (p?.quickExit) show the message (Designer)
```

The check and the append run **before** `finish`, while the playing slot is still held: no other launch can call `spawn_native` (which recreates `native.log`) between the read and the append. Cost bound in section 7.

## 3. Where each fact is captured

| Fact | Captured where | Notes |
|---|---|---|
| Run time | `ended_at` taken in `watch` at the poll that returned `Some`, minus `Running.started` (set in `begin` after `spawn` returned) | Excludes setup (prepare is before `spawn`) and excludes the `wineserver -k` cleanup. Includes Wine's own start (2-4 s, DE). Play time in `finish` is left as it is (it includes cleanup), REQ-QEXIT-15 |
| Ended by the person | local `stopped` in `watch`: set when the loop consumes `stop_requested`, and once more after the loop | The Stop button and the stop keys both go through `stop_game` (read: `main.rs` 107). Quitting the app kills the watcher thread with the process: no event and nothing stored, so nothing shows at the next start (REQ-QEXIT-02, second case) |
| Exit code | `Exit.code` = `ExitStatus::code()` from `Runner::poll` | `None` on Unix when ended by a signal. Recorded only in the log line (section 6) |
| Windows game or not | `Running.program_dir.is_some()`, set only by `launch_pc` | libretro, native programs and the demo get `None` (REQ-QEXIT-13). On Windows `launch_pc` runs the game without Wine (`windows_pc.rs`, cwd set at 193/218), and the same rule applies: an OnlineFix game on Windows with no Steam quits the same way (opinion) |
| Program folder | `NativeSpec::cwd` from `wine_installer::spec` (`program_folder(root, program)`, or `root/game` when unknown) | Read in the `begin` spawn closure of `launch_pc`, as `zoom` is today |

## 4. Event contract (`game-exited`), accepted in ADR-007

Extend the payload of the existing event; no new event. Emitted by every watcher (libretro, native, demo, PC), exactly once per started game, after play time is stored (INTERFACE-SPEC 2.5 rule 2 unchanged).

Not a quick exit (every libretro, native and demo game; every PC game that ran 15 s or more, or was stopped):
```json
{ "quickExit": null }
```
A quick exit:
```json
{
  "quickExit": {
    "game": "/Users/me/Games/roms/pc/BBTAG.iso",
    "runSecs": 4,
    "cause": "onlineFix",
    "files": ["OnlineFix.dll", "OnlineFix.ini"],
    "log": "/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/native.log",
    "logShown": "~/Library/Application Support/dev.vuvn.vuretro/logs/native.log"
  }
}
```

| Field | Type | Meaning |
|---|---|---|
| `quickExit` | object or `null` | always present |
| `game` | string | the path the page passed to `launch_game` (the library key of the game), so the page can tie the message to that game |
| `runSecs` | integer, 0..14 | run time rounded down to whole seconds (the decision uses milliseconds) |
| `cause` | `"onlineFix"`, `"steamClient"` or `"unknown"` | one cause; `onlineFix` wins when both match (REQ-QEXIT-05) |
| `files` | string array | the matching names exactly as on disk, sorted, at most 4; empty unless `cause` is `onlineFix` |
| `log` | string | absolute path of `native.log` (exists: the append creates it if missing); for a reveal button (`api.reveal`) |
| `logShown` | string | the same path with the home folder replaced by `~` on macOS and Linux; equal to `log` on Windows or when the path is not under home |

Not in the payload on purpose: the exit code, the marker line, any log line (REQ-QEXIT-10: the page cannot show what it is not given).

Serde: `#[serde(rename_all = "camelCase")]`, `cause` as `#[serde(rename_all = "camelCase")]` unit enum, `quick_exit: Option<_>` serialised as `null` (no `skip_serializing_if`, so the key is always there).

Backward compatibility (REQ-QEXIT-15): the only listener (`App.svelte` 39) is `() => {...}` and ignores its argument; `api.js` `on` passes `e.payload`; outside Tauri `on` is a no-op. A listener written for `()` keeps working because it never read the payload. Precedent: ADR-005 made `pc-prepared` go from `()` to `{ baseStep }` the same way.

Alternatives considered (details in ADR-007): a new event `game-quick-exit` before `game-exited` (two events to order and correlate, the page's lock logic split); a query command `last_exit()` called on `game-exited` (a second round trip and state kept in `App` for a value used once).

## 5. The cause: what is read, when, and how

Runs only after a quick exit of a Windows game (never at launch, never for a normal run), on the watcher thread.

**OnlineFix files (REQ-QEXIT-04).** `list_names(dir)`: one `std::fs::read_dir(dir)` of the program folder, no recursion, entry names only. Entries whose `DirEntry::file_type()` is a directory are skipped (this reads the directory entry, it does not open the file). Names that are not valid UTF-8 are skipped. At most 4 096 entries are looked at (bound). No file is opened, read, run, copied or changed. Matching is against a fixed list compared with `eq_ignore_ascii_case`:

```rust
pub const ONLINEFIX_NAMES: &[&str] = &["OnlineFix.dll", "OnlineFix.ini"];
```

Deviation from the brief, on purpose: the brief said "names containing `OnlineFix`". The approved spec names the two files exactly, and the Domain expert says `OnlineFix.url` alone must not be a cause (it is only a web shortcut, RULE-WINE-11). A fixed list follows both. `OnlineFix64.dll` (DE: specific, documentation only, not seen on a release here) is a one-line addition once the BA revises REQ-QEXIT-04; the design does not add it by itself.

**Steam marker (REQ-QEXIT-05).** `tail_has_marker(native_log)`: reads at most the last 2 MiB of the app's own `native.log` (seek from the end; the log can be large when `VURETRO_WINEDEBUG` is set) and looks for the byte string `[S_API FAIL]`. With the default `-all` the line never comes (Q-07, section 8.1), so this matches only on a diagnostic run. Reading the log is reading a file the app wrote, not a game file.

**Precedence.** files found -> `onlineFix` (with `files`); else marker -> `steamClient`; else `unknown`. One cause, one message.

**The log line (REQ-QEXIT-09).** Appended (`OpenOptions::new().create(true).append(true)`) to `native.log` after `wineserver -k` has run, one line, prefixed so a reader tells it from Wine's output. Exact text, by cause:

```
[vuretro] The game closed by itself 4 s after it started (wine exit status 9). Likely cause: an OnlineFix release (OnlineFix.dll, OnlineFix.ini next to the game), which needs the Windows Steam client running.
[vuretro] The game closed by itself 4 s after it started (wine exit status 0). Likely cause: the game could not reach the Steam client ([S_API FAIL] in this log).
[vuretro] The game closed by itself 4 s after it started (wine exit status not known). No known cause.
```

"wine exit status" names whose status it is: in modes B and C it is `explorer`'s, not the game's (section 6). On Windows (no Wine) the word is "exit status". An error while appending is ignored (as built: `let _ = quickexit::append_line(...)`; `vuretro-core` has no logging dependency, so no `log::warn!`, and none is added for this): the message is still shown. No line is added for a run that is not a quick exit.

## 6. Exit status: the signal-9 trap and modes B/C

- `Runner::stop` runs `wineserver -k` then `child.kill()` (SIGKILL). On Unix that status has `code() == None` and prints as `signal: 9 (SIGKILL)`. A game that dies with `c0000409` in mode A exits with **code 9** (DE, confirmed (machine) on BBTAG). The two must never be confused: the design stores `ExitStatus::code()` as `Option<i32>`, never the `Display` text, and the person's stop is known from the `stopped` flag, never from the status. A unit test pins that `Exit { code: Some(9) }` with `stopped == false` is a quick exit and that a stopped run is not, whatever the code.
- Modes B and C (`explorer /desktop=...`): the status is explorer's, almost always 0 (DE, hypothesis, Wine source). Mode A: the low byte of the Windows exit code (DE, confirmed (machine) for one case). So the status is not a condition (REQ-QEXIT-03, kept as is: the evidence does not support narrowing it) and it is only written to the log, worded as "wine exit status".
- The `wine` loader may also end by a signal when `wineserver -k` from elsewhere ends the prefix (for example Wine's task manager): code `None`, `stopped` false, so it can be a quick exit; correct from the person's view (it closed without their pressing Stop in the app).

## 7. Performance budget

| Item | Budget | How measured |
|---|---|---|
| Work during the run | 0: no new polling, no new thread, no file access while the game runs | code review (the watch loop is unchanged apart from a local bool) |
| Check after a quick exit (list one folder + read up to 2 MiB of log + append one line) | under 20 ms on an Apple-silicon Mac for a folder of 2 000 entries and a 2 MiB log; under 100 ms on the slowest supported Mac | the Engineer times it once with `Instant` around the check on a fixture (a temp folder of 2 000 empty files, a 2 MiB log) and writes the number in the handoff; not asserted in CI (timing asserts are flaky) |
| Delay of `game-exited` and of the slot release | the same 20 ms, only after a quick exit; 0 for every other exit | as above |
| UI | one small object in one event; no effect on frame time | n/a |
| Memory | at most 2 MiB read buffer, freed at once | by construction |

## 8. Answers to the technical questions

### 8.1 Q-07: does `[S_API FAIL]` reach the log with `WINEDEBUG=-all`?

No. It is the game's `OutputDebugString`, which Wine prints as `warn:seh:dispatch_exception "..."` (DE, confirmed (machine), diagnostic run). The two launches by Play with `-all` left a `native.log` with only MoltenVK lines (DE diag, evidence 4), so with the default the marker is absent: confirmed for BBTAG. The cheapest channel that carries it is `warn+seh` (seen working); a narrower one may be `debugstr` (hypothesis, not tried). The cost of either is not measured: games that print many debug strings or raise many handled exceptions would write to `native.log` all the time, synchronously, with no size cap, on a path where frame rate already matters (NFS lag history). Design: REQ-QEXIT-05 stays an optional match; the OnlineFix file check (REQ-QEXIT-04) is the working minimum and covers BBTAG. Changing the default is a separate item, offered in section 9 (D-2).

### 8.2 Q-08: can the app know a window was shown without Accessibility?

Technically partly: `CGWindowListCopyWindowInfo` returns on-screen windows with their owner pid and bounds without Accessibility or Screen Recording (only titles are withheld) (hypothesis from Apple's documented behaviour, not run here). It is not usable as evidence: in modes B and C the Wine virtual desktop (`explorer /desktop=Game,...`) is a window shown whether or not the game ever draws; in mode A Wine can create windows before the game fails; it is macOS only; and it needs polling during the run. Decision: the time-only rule of REQ-QEXIT-17. A person who opens a game and closes it from inside within 15 s sees the message once (accepted by the spec).

### 8.3 Q-03: threshold T

T = 15 s, fixed in code (`quickexit::QUICK_EXIT = Duration::from_secs(15)`), strict `<`. Reasons: the one confirmed case is about 4 s (DE, confirmed (machine)); a failing start can take 10-20 s on a first run under Rosetta, a Wine prefix update after an engine change, or an Unreal or Unity game dying at renderer creation (DE, hypothesis); modes B and C add about 1 s; a false positive only costs an informational message (REQ-QEXIT-11), while a false negative is the silent failure this item removes. The spec proposed 10 s and says the TA fixes it; since the number changes, the stakeholder confirmed it (D-1 = A, 2026-12-21). The code has one constant.

### 8.4 Q-05 and the launcher hand-off

Out of scope (the PM logs it). For this design: in mode A a launcher that exits is seen as a quick exit and reported as one (REQ-QEXIT-06); in modes B and C a handed-off game keeps the desktop alive and the run is not short (DE, hypothesis). A leftover `Game` desktop in modes B/C may make `explorer` return at once and the app's `wineserver -k` then end the game (DE, hypothesis): that also shows as a quick exit, which is what the person saw.

## 9. Decisions for the stakeholder (through the PM)

Decided 2026-12-21 by the stakeholder (vuvn), "theo khuyến nghị, duyệt hết" (relayed by the PM):

| Decision | Chosen | What the build does |
|---|---|---|
| D-1 threshold | A: T = 15 s, strict (`run < 15 000 ms`) | `quickexit::QUICK_EXIT = Duration::from_secs(15)`; tests of section 10 row 1 as written |
| D-2 default log channel | A: keep `WINEDEBUG=-all` | `wine_installer.rs` untouched; REQ-QEXIT-05 matches only on a diagnostic run; the spike is a New backlog item (PM) |
| D-3 ADR-007 | option A accepted | `game-exited` payload exactly as section 4 |

The options as they were put:


**D-1: threshold T** (changes the number in REQ-QEXIT-01)

| Option | Effect | Pros | Cons |
|---|---|---|---|
| A. 15 s | start failures up to 15 s are explained | covers slow first starts and renderer crashes after a splash (DE); a false positive is only a message | a person who closes a game within 15 s on purpose sees the message once |
| B. 10 s (spec as written) | failures up to 10 s | fewer messages after a quick deliberate quit | misses failures that take 10-15 s (Rosetta first run, prefix update) |

Recommendation: A (the Domain expert's advice; the 10-20 s range is hypothesis, only the 4 s case is measured).

**D-2: should the log explain silent exits by default?** (not part of this item; only whether to log a follow-up)

| Option | Effect | Pros | Cons |
|---|---|---|---|
| A. Keep `-all`; REQ-QEXIT-05 matches only on a diagnostic run | as designed | no runner change, no risk to frame rate or log size | a Steam failure without OnlineFix files gets "no known cause" |
| B. Log a new item: a spike measures `warn+seh` and `debugstr` on 3-5 games (frame time, log growth per minute), then a default channel plus a size cap for `native.log` | the marker would show by default | the Steam cause named for any release; the log explains more | a change to every Windows game's runtime environment (stakeholder-visible, all platforms that run Wine); unmeasured cost; needs a log cap |

Recommendation: A now; B logged as New for the user to prioritise (opinion: one game seen; the file check already covers it).

**D-3: ADR-007** (the `game-exited` payload): accept option A as proposed, or not. Blocks the Engineer (process gate 2).

## 10. Test strategy

All automated, no Wine, no real game; deterministic (no sleeps longer than today's fake-process tests).

| # | Test | Where | Covers |
|---|---|---|---|
| 1 | `is_quick(run, stopped, T)`: 0 ms, 4 s, 14 999 ms quick; 15 000 ms, 16 s, 3600 s not; any run with `stopped = true` not | `quickexit.rs` unit | REQ-01, -02 |
| 2 | Status not a condition: code `Some(0)`, `Some(9)`, `None` all quick under T; `stopped` with code `None` (the SIGKILL case) not quick | `quickexit.rs` unit | REQ-03, section 6 |
| 3 | Fixture folders (temp dir, empty files created by the test; nothing put in the repo): `OnlineFix.dll`; `OnlineFix.ini`; `onlinefix.DLL`; both (one cause, both names, sorted); only `steam_api.dll` and `winmm.dll` (none); `OnlineFix.dll` in a sub-folder (none); `OnlineFix.url` alone (none); a directory named `OnlineFix.dll` (none); a folder that does not exist (none, no error) | `quickexit.rs` unit | REQ-04 |
| 4 | Marker: log fixture with `[S_API FAIL] SteamAPI_Init() failed` gives `steamClient`; only `[mvk-info]` lines give `unknown`; files plus marker give `onlineFix` once; marker before the last 2 MiB of a 3 MiB log is not found (bound) | `quickexit.rs` unit | REQ-05 |
| 5 | Log line text for the three causes and for code `None`; contains the seconds, the status and the cause | `quickexit.rs` unit | REQ-09 |
| 6 | Service, PC world (`pc_world`, `FakeNative` whose spec's `cwd` is a fixture folder, a temp data dir): a fake process that ends by itself gives `Ended.quick_exit` with `onlineFix`, and `native.log` ends with the line; the same with `with_quick_exit_after(Duration::ZERO)` gives `None` and the log is unchanged | `crates/core/tests/service.rs` | REQ-01, -09, -15 |
| 7 | Service: `stop_game()` then the watch ends: `quick_exit == None`; play time added as before; the slot is free | `service.rs` tests | REQ-02, -15 |
| 8 | Service: libretro game and native program that end at once: `None`; a launch that ends inside the grace keeps its current result | `service.rs` tests | REQ-13, -14 |
| 9 | Payload shape: `serde_json::to_string` of `Exited` for `None` is `{"quickExit":null}`, and for the BBTAG case equals the JSON of section 4 field by field; `logShown` with and without the home prefix | `launch.rs` unit (like `the_prepared_payload_is_camel_case`) | ADR-007, REQ-08 |
| 10 | Raw lines never reach the page: with a log fixture of `[mvk-info]`, `warn:seh`, `err:seh ... c0000409`, `[S_API FAIL]`, the serialised payload contains none of them | `launch.rs` or `service.rs` | REQ-10 |
| 11 | `Runner::poll` fills `code` (a real `sh -c 'exit 9'` child gives `Some(9)`; a killed child gives `None` on Unix) | `launcher.rs` unit (Unix only, `#[cfg(unix)]`) | section 6 |
| 12 | UI component test (Designer's component): given each payload, the text and `logShown` render, reachable by role or live region, no raw line, Play stays enabled; `{quickExit: null}` and `null` render nothing | ui tests | REQ-07, -08, -11 |

Needs a real machine (Tester or the stakeholder, not CI): BBTAG by Play on the Mac shows the OnlineFix message and `native.log` ends with the line; a game in mode B or C that fails fast (none known; skip if none); Stop pressed within 15 s shows nothing.

### Scope of checks (CD-006)

Changed: `crates/core` (ports, service, new module, tests), `crates/library` (launcher.rs), `src-tauri` (launch.rs), `ui` (App.svelte, api.js comment, the Designer's component), docs. Checks: `cargo fmt --all --check`; clippy and tests of `vuretro-core` and its direct dependents `vuretro-library`, `vuretro-play`, `vuretro-runner` (the `Exit` field is a compile-time change for every constructor); clippy and tests of `src-tauri` (separate workspace); the touched UI component tests and `npm run build`.

## 11. Risks

| Risk | Effect | Mitigation |
|---|---|---|
| A person quits a game within 15 s on purpose | message once | informational, dismissable (REQ-11); accepted in the spec |
| A failure after 15 s | still silent | out of reach by design; D-2 would add the log route |
| The next launch recreates `native.log` | the path in the message points to a newer log | the message says so (REQ-08); the check runs before the slot is freed, so no launch can race the append |
| A PC game that ends with status 0 inside the 0.6 s grace returns `Ok(None)`: no watcher, no `game-exited`, silent | pre-existing gap, not reachable with Wine in practice (Wine start takes seconds, DE) | not fixed here; the PM may log it |
| Exit inside the grace with a non-zero status rejects `launch_game` with the log tail (raw MoltenVK lines) | pre-existing, REQ-14 keeps it | not changed; noted for UI-LAUNCHCARD-TEXT |
| `Exit` gets a field | every constructor fails to compile until updated (2 in library, 5 in core tests) | compile-time only; listed in section 10 |
| OnlineFix names change in other releases | no cause named | the message still says the game closed; list extended by a spec revision |
| Very large log with a debug channel | marker missed if more than 2 MiB were written after it | optional cause; bound keeps the check cheap |

## 12. ADR

Needed: the `game-exited` payload is an IPC contract (process.md: a contract change between modules needs an ADR). `docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md`, **Accepted 2026-12-21** (option A); the Engineer may start. INTERFACE-SPEC 2.4 (the `game-exited` row) and 2.5, and ARCHITECTURE.md 5.2 (the Windows launch paragraph) were updated by the TA on acceptance; the Engineer updates `api.js` (doc comment) and `ui/src/lib/mock.js` so the mock can send both payload shapes (INTERFACE-SPEC section 8). No stored format, recipe, profile or dependency changes, so no version change.

## 13. For the Designer (what the UI receives)

The page gets, once per game, `{ quickExit: null }` or the object of section 4: `game`, `runSecs` (0-14), `cause` (`onlineFix`, `steamClient`, `unknown`), `files` (names as found, for the OnlineFix wording allowed by Q-02 = A), `log` (absolute, for `api.reveal`) and `logShown` (home as `~`). The message is shown when the event arrives (the app is in front: the game had no window); it must be cleared when another game starts. No exit code and no log line is given to the page.

## Not verified

- Nothing was built or run: no app, no tests, no Wine, no game. Line numbers are from head 077a178.
- That `CGWindowListCopyWindowInfo` works without permissions on this macOS version (Q-08); not needed by the design.
- Modes B and C exit status and desktop behaviour (DE hypotheses); no launcher game tried.
- The 20 ms budget is an estimate until the Engineer's measurement.
- That `debugstr` carries `OutputDebugString` text, and the cost of any debug channel (D-2).
- The Windows path (`windows_pc.rs`) for a quick exit: untested there, as is the whole Windows launch path (ARCHITECTURE.md).
